# Restore the original dotfile location before loading the user's environment.
if [[ -n ${KITSU_ZDOTDIR+x} ]]; then
  export ZDOTDIR=$KITSU_ZDOTDIR
  unset KITSU_ZDOTDIR
else
  unset ZDOTDIR
fi
if [[ -r ${ZDOTDIR:-$HOME}/.zshenv ]]; then
  source "${ZDOTDIR:-$HOME}/.zshenv"
fi

# Install after the normal login startup files have set up their prompt.
function _kitsu_prompt {
  local rc=$?
  emulate -L zsh
  local mark layout git_mode path_mode host_mode glyph head tail directory ref
  if [[ -r "$KITSU_PREFS" ]]; then
    IFS=' ' read -r mark layout git_mode path_mode host_mode < "$KITSU_PREFS"
  fi
  case $mark in
    mac) glyph='' ;;
    user) glyph=$'\ue833' ;;
    bolt) glyph=$'\ue834' ;;
    none) glyph='' ;;
    *) glyph=$'\ue830' ;;
  esac
  [[ -n $glyph ]] && glyph="%F{11}$glyph  %f"
  head="${glyph}%B%F{11}%n%f%b"
  [[ $host_mode != off ]] && head+='%F{8}@%f%B%F{13}%m%f%b'
  directory='%~'
  [[ $path_mode == short ]] && directory='%1~'
  (( COLUMNS < 76 )) && directory='%1~'
  if (( COLUMNS < 45 )); then head="$glyph"; else head+='  '; fi
  [[ $mark != none ]] && head+=$'%F{14}\ue831  '
  head+="%B%F{14}${directory}%f%b"
  if [[ $git_mode != off && -n ${commands[git]} ]]; then
    ref=$(command git symbolic-ref -q --short HEAD 2>/dev/null || command git rev-parse --short HEAD 2>/dev/null)
    if [[ -n $ref ]]; then
      # Branch names are data. Only a conservative set of characters can enter PS1.
      ref=${ref//[^[:alnum:]._\/-]/_}
      head+='  %F{10}'
      [[ $mark != none ]] && head+=$'\ue832  '
      head+="${ref}%f"
    fi
  fi
  tail=$'%B%F{4}❯%f%b '
  ((rc)) && tail="%F{1}$rc ❯%f "
  if [[ $layout == single ]]; then
    PROMPT="$head  $tail"
  else
    PROMPT=$'%F{8}╭─%f '"$head"$'\n%F{8}╰─%f '"$tail"
  fi
  RPROMPT=''
  print -rn -- $'\e]133;A\a'
  return 0
}
typeset -ga precmd_functions
precmd_functions+=(_kitsu_prompt)
