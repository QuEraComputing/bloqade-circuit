# Record a tour of squin on Kirin Rust: graph kernels, the dialect, the rewrites and ppvm.
Output squin-tour.mp4
Output squin-tour.gif

Set Shell bash
Set FontSize 16
Set Width 1500
Set Height 1080
Set Padding 28
Set Theme "Catppuccin Mocha"
Set TypingSpeed 28ms
Set CursorBlink false

Hide
Type "cd /Users/ntornow/bloqade/bloqade-circuit/demo && export PATH=/Users/ntornow/bloqade/bloqade-circuit/target/release/examples:/tmp/ppvm-cli-target/release:$PATH && export PS1='\[\e[1;38;5;117m\]squin\[\e[0m\] \$ ' && rm -f correct.sst inject.sst && clear"
Enter
Sleep 500ms
Show

Type "# squin on Kirin Rust: linear wires, graph kernels, rewrites and ppvm"
Enter
Sleep 1.5s
Type "# 1. A measure-and-correct kernel, first as you would write it in Python squin"
Enter
Sleep 800ms
Type "tour show correct.py"
Enter
Sleep 6s
Type "clear"
Enter
Type "# the same kernel in the squin dialect: one graph, with the arms of the if as graphs"
Enter
Sleep 800ms
Type "tour kernel correct.kirin"
Enter
Sleep 10s
Type "clear"
Enter

Type "# 2. Rewrites: cancel inverse pairs, merge rotations, fold phases across a cx"
Enter
Sleep 800ms
Type "tour show optimize.py"
Enter
Sleep 7s
Type "clear"
Enter
Type "tour optimize optimize.kirin"
Enter
Sleep 8s
Type "clear"
Enter
Type "tour show optimized.py"
Enter
Sleep 6s
Type "clear"
Enter

Type "# 3. ppvm emission: each statement marks its first instruction with a comment"
Enter
Sleep 800ms
Type "tour emit correct.kirin correct.sst"
Enter
Sleep 9s
Type "ppvm run correct.sst --shots 8 --seed 1"
Enter
Sleep 3s
Type "# each shot prints a, then b: the correction flips b back to 0 whenever a reads 1"
Enter
Sleep 4s
Type "clear"
Enter

Type "# 4. Repeat until success: inject rz(theta), and double the angle after each failure"
Enter
Sleep 800ms
Type "tour show rz_injection.py"
Enter
Sleep 8s
Type "clear"
Enter
Type "tour kernel rz_injection.kirin"
Enter
Sleep 8s
Type "clear"
Enter
Type "tour emit rz_injection.kirin inject.sst"
Enter
Sleep 9s
Type "ppvm run inject.sst --shots 10 --seed 3"
Enter
Sleep 3s
Type "# the tries end at the first 0, and the data qubit reads 0 on every shot"
Enter
Sleep 4s
Type "clear"
Enter

Type "# graph kernels, the squin dialect, Kirin rewrites and ppvm emission, all on Kirin Rust"
Enter
Sleep 4s
