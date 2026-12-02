# deduxit © Fabian Lukas Grubmüller 2026
# Licensed under the EUPL

# Loads the completion script `deduxit.elv` of the working directory and
# asks its completer what follows `deduxit prove`. The script sets
# `edit:completion:arg-completer`, and `edit:` exists only in an
# interactive shell, so a namespace of the two names it uses stands in.
var completion: = (ns [&arg-completer=[&]])
var edit: = (ns [&completion:=$completion: &complex-candidate~={|text &display=''| put $text }])
eval (slurp < deduxit.elv) &ns=(ns [&edit:=$edit:])
var offered = [($completion:arg-completer[deduxit] deduxit prove '')]
if (not (has-value $offered linear)) {
  fail 'prove does not offer linear: '(to-string $offered)
}
