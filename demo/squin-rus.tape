# Record the repeat-until-success kernel, its compilation to ppvm, and a ppvm run.
# The hidden setup makes `cat` an alias of bat with the Kirin syntax in .bat/, so the kernel shows in color.
Output squin-rus.mp4
Output squin-rus.gif

Set Shell bash
Set FontSize 16
Set Width 1500
Set Height 1080
Set Padding 28
Set Theme "Catppuccin Mocha"
Set TypingSpeed 40ms
Set CursorBlink false

Hide
Type "cd /Users/ntornow/bloqade/bloqade-circuit/demo && export PATH=/Users/ntornow/bloqade/bloqade-circuit/target/release/examples:/tmp/ppvm-cli-target/release:/nix/store/416d0mi8dallq0ghjhjz0wgihlzys5mb-bat-0.26.1/bin:$PATH && export BAT_CONFIG_DIR=$PWD/.bat BAT_CACHE_PATH=$PWD/.bat/cache && export BAT_THEME='Catppuccin Mocha' BAT_STYLE=plain BAT_PAGING=never && alias cat=bat && export PS1='\[\e[1;38;5;117m\]squin\[\e[0m\] \$ ' && rm -f inject.sst && clear"
Enter
Sleep 500ms
Show

Type "cat rz_injection.kirin"
Sleep 400ms
Enter
Sleep 12s

Hide
Type "clear"
Enter
Show
Type "emit rz_injection.kirin --sst inject.sst"
Sleep 400ms
Enter
Sleep 2s
Type "head -n 42 inject.sst"
Sleep 400ms
Enter
Sleep 10s

Hide
Type "clear"
Enter
Show
Type "ppvm run inject.sst --shots 10 --seed 3"
Sleep 400ms
Enter
Sleep 6s
