# zsh 的启动环境：记录启动目录，恢复用户的 `ZDOTDIR` 并读取用户的 `.zshenv`。
# 交互式 shell 从 `ecode.zsh` 安装命令块钩子，后续配置仍按用户的 `ZDOTDIR` 读取。
# ecode 通过 `ZDOTDIR` 指向本文件所在目录，启动前按需生成。

builtin typeset -g _ecode_dir=${${(%):-%x}:A:h}
# 记录启动目录，用户配置中的 `cd` 不改变项目环境的选择。
builtin typeset -g _ecode_python_root=$PWD
# `ECODE_PYTHON=0` 时不加载启动目录中的 Python 环境：用户没有允许这个目录。
builtin typeset -g _ecode_python=${ECODE_PYTHON-1}
# 用户为项目选择的环境的目录；为空时找启动目录中的环境。
builtin typeset -g _ecode_python_env=${ECODE_PYTHON_ENV-}
builtin unset ECODE_PYTHON ECODE_PYTHON_ENV
# `ECODE_PROMPT=0` 时保留默认提示符，由 `terminal.prompt` 控制。
builtin typeset -g _ecode_prompt=${ECODE_PROMPT-1}
builtin unset ECODE_PROMPT
# 命令行报告附带的随机数，保存在未导出的变量中，供 OSC 133 验证。
builtin typeset -g _ecode_nonce=${ECODE_NONCE-}
builtin typeset -g _ecode_remote_open=${ECODE_REMOTE_OPEN-}
builtin unset ECODE_NONCE ECODE_REMOTE_OPEN
if [[ -n ${ECODE_ZDOTDIR+x} ]]; then
  builtin export ZDOTDIR=$ECODE_ZDOTDIR
  builtin unset ECODE_ZDOTDIR
else
  builtin unset ZDOTDIR
fi

{
  [[ -f ${ZDOTDIR:-$HOME}/.zshenv ]] && builtin source -- "${ZDOTDIR:-$HOME}/.zshenv"
} always {
  [[ -o interactive ]] && builtin source -- "$_ecode_dir/ecode.zsh"
  builtin unset _ecode_dir _ecode_remote_open
}
