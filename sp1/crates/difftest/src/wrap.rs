//! A root's Groth16 proof from its compressed proof, outside the prover: SP1's shrink and wrap
//! provers on the CPU, then SP1's Groth16 prover, with the witness that SP1's own Groth16 step
//! (`run_groth16` of `sp1-prover`'s recursion worker) builds. The proof is checked like every
//! other one, by SP1's verifier and by the model of SP1's Solidity verifier, so a witness built
//! otherwise than SP1's would not pass.
use crate::zk::ProofFile;
use anyhow::Result;

#[cfg(feature = "groth16")]
pub async fn groth16(root: &ProofFile, file: ProofFile) -> Result<Result<ProofFile, String>> {
    use sp1_prover::worker::{SP1LocalNodeBuilder, cpu_worker_builder};
    use sp1_sdk::{ProofFromNetwork, SP1Proof, SP1ProofWithPublicValues};

    let compressed = SP1ProofWithPublicValues::load(&root.proof)?;
    let node = SP1LocalNodeBuilder::from_worker_client_builder(cpu_worker_builder())
        .build()
        .await?;
    let wrap = match node.shrink_wrap(&compressed.proof).await {
        Ok(wrap) => wrap,
        Err(error) => return Ok(Err(format!("shrink and wrap: {error:#}"))),
    };
    // Its memory is not needed for Groth16 proving.
    drop(node);
    let build_dir =
        sp1_prover::build::try_build_groth16_artifacts_dir(&wrap.vk, &wrap.proof).await?;
    let proof = match tokio::task::spawn_blocking(move || prove(wrap, &build_dir)).await? {
        Ok(proof) => proof,
        Err(error) => return Ok(Err(format!("{error:#}"))),
    };
    let proof: SP1ProofWithPublicValues = ProofFromNetwork {
        proof: SP1Proof::Groth16(proof),
        public_values: compressed.public_values,
        sp1_version: compressed.sp1_version,
    }
    .into();
    // Into the cache only once complete.
    let partial = file.proof.with_extension("partial");
    proof.save(&partial)?;
    std::fs::copy(&root.vk, &file.vk)?;
    std::fs::rename(&partial, &file.proof)?;
    Ok(Ok(file))
}

/// SP1's Groth16 step on a wrap proof: the public inputs from the wrap proof's public values,
/// the witness, the proof, and gnark's own verification of it.
#[cfg(feature = "groth16")]
fn prove(
    wrap: sp1_hypercube::SP1WrapProof<
        sp1_primitives::SP1OuterGlobalContext,
        sp1_hypercube::SP1PcsProofOuter,
    >,
    build_dir: &std::path::Path,
) -> Result<sp1_recursion_gnark_ffi::Groth16Bn254Proof> {
    use anyhow::anyhow;
    use slop_algebra::{AbstractField as _, PrimeField as _, PrimeField32 as _};
    use slop_bn254::Bn254Fr;
    use sp1_hypercube::{SP1WrapProof, koalabears_to_bn254};
    use sp1_primitives::SP1Field;
    use sp1_recursion_circuit::{
        machine::SP1ShapedWitnessValues,
        utils::{koalabear_bytes_to_bn254, koalabears_proof_nonce_to_bn254, words_to_bytes},
        witness::{OuterWitness, Witnessable as _},
    };
    use sp1_recursion_executor::RecursionPublicValues;
    use sp1_recursion_gnark_ffi::Groth16Bn254Prover;
    use std::borrow::Borrow as _;

    let SP1WrapProof { vk, proof } = wrap;
    let input = SP1ShapedWitnessValues {
        vks_and_proofs: vec![(vk, proof.clone())],
        is_complete: true,
    };
    let pv: &RecursionPublicValues<SP1Field> = proof.public_values.as_slice().borrow();
    let vkey_hash = koalabears_to_bn254(&pv.sp1_vk_digest);
    let digest: [SP1Field; 32] = words_to_bytes(&pv.committed_value_digest)
        .try_into()
        .map_err(|_| anyhow!("the committed value digest is not 32 bytes"))?;
    let committed_values_digest = koalabear_bytes_to_bn254(&digest);
    let exit_code = Bn254Fr::from_canonical_u32(pv.exit_code.as_canonical_u32());
    let proof_nonce = koalabears_proof_nonce_to_bn254(&pv.proof_nonce);
    let vk_root = koalabears_to_bn254(&pv.vk_root);
    let mut witness = OuterWitness::default();
    input.write(&mut witness);
    witness.write_committed_values_digest(committed_values_digest);
    witness.write_vkey_hash(vkey_hash);
    witness.write_exit_code(exit_code);
    witness.write_vk_root(vk_root);
    witness.write_proof_nonce(proof_nonce);
    let prover = Groth16Bn254Prover::new();
    let proof = prover.prove(witness, build_dir);
    prover.verify(
        &proof,
        &vkey_hash.as_canonical_biguint(),
        &committed_values_digest.as_canonical_biguint(),
        &exit_code.as_canonical_biguint(),
        &vk_root.as_canonical_biguint(),
        &proof_nonce.as_canonical_biguint(),
        build_dir,
    )?;
    Ok(proof)
}

/// Without the `groth16` feature the tool refuses Groth16 roots before it proves anything.
#[cfg(not(feature = "groth16"))]
#[allow(clippy::unused_async)]
pub async fn groth16(_root: &ProofFile, _file: ProofFile) -> Result<Result<ProofFile, String>> {
    anyhow::bail!("built without the `groth16` feature")
}
