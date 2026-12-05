# The command or the environment ($part: cmd or env) that AWS's init starts in an enclave, one entry
# per line, as init reads them, from the configuration of the image that the enclave holds (the
# `config` of a Docker or OCI image's configuration), which jq reads with --slurp: the file must
# hold one JSON value. init starts the command as root, in /, with no entrypoint, whatever the
# configuration says: an image that names an entrypoint, another user or another directory, or
# whose command or environment has an entry that is not one line of text, is refused. Only null
# stands for an absent setting.
if length != 1 then error("the image's configuration is not one JSON value") else .[0] end
| (.config | if . == null then {} else . end) as $config
| ($config.Cmd | if . == null then [] else . end) as $cmd
| ($config.Env | if . == null then [] else . end) as $env
| if $config.Entrypoint | . != null and . != [] then
    error("the image has an entrypoint: give its command as Cmd alone")
  elif ($cmd | type) != "array" or ($env | type) != "array" then
    error("the image's command or environment is not a list")
  elif $cmd == [] then
    error("the image has no command (Cmd)")
  elif $config.User | . != null and (IN("", "0", "root", "0:0", "root:root") | not) then
    error("the image runs as a user other than root")
  elif $config.WorkingDir | . != null and (IN("", "/") | not) then
    error("the image runs in a directory other than /")
  elif any($cmd[], $env[]; type != "string" or (explode | any(. == 10 or . == 0))) then
    error("the image's command or environment has an entry that is not one line of text")
  elif $part == "cmd" then
    $cmd[]
  elif $part == "env" then
    $env[]
  else
    error("$part must be cmd or env")
  end
