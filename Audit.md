0-SHELL – FUNCTIONAL AUDIT SCRIPT
=================================

Legend:
- HOST$  = your normal terminal (bash/zsh/PowerShell/WSL)
- $      = inside your Rust shell (zero_shell)

Project directory: 0-shell
Binary: cargo run  (starts zero_shell)

------------------------------------------------------------
1) Open a terminal and run the project.
   Can you confirm that the project runs and displays a unix shell?
------------------------------------------------------------

HOST$ cd 0-shell
HOST$ cargo run

(Expected inside project:)
$        <- prompt appears (your unix-like shell)


------------------------------------------------------------
2) Open a terminal and run the project.
   Can you confirm that this interpreter displays at least a simple $
   and waits for you to type a command?
------------------------------------------------------------

HOST$ cd 0-shell
HOST$ cargo run

(Then just look:)

$        <- it prints "$" and waits, nothing else happens until you type.


------------------------------------------------------------
3) Try to run a command of your choice.
   Can you confirm that the interpreter only validates the command
   if you press enter?
------------------------------------------------------------

(Inside zero_shell – type but DO NOT press Enter yet:)
$ echo test123

(Expected: nothing happens yet.)

Now press Enter:

(Expected:)
test123


------------------------------------------------------------
4) Try to run the command exit.
   Can you confirm that the interpreter terminates properly and
   gives back the parent's shell?
------------------------------------------------------------

(Inside zero_shell:)
$ exit

(Expected:)
Back to HOST shell prompt, e.g.
HOST$


------------------------------------------------------------
5) Try to run the command:  echo "something!" .
   Do the same in your computer terminal.
   Can you confirm that the displayed message of the project is
   exactly the same as the computer terminal?
------------------------------------------------------------

In HOST terminal:
HOST$ echo "something!"

Inside zero_shell:
HOST$ cd 0-shell
HOST$ cargo run
$ echo "something!"

(Expected in BOTH:)
something!


------------------------------------------------------------
6) Try to run the command:  echo something else  (without double quotes).
   Do the same in your computer terminal.
   Can you confirm that the displayed message of the project is
   exactly the same as the computer terminal?
------------------------------------------------------------

HOST terminal:
HOST$ echo something else

zero_shell:
$ echo something else

(Expected in BOTH:)
something else


------------------------------------------------------------
7) Try to run the command pwd.
   Can you confirm that the interpreter displayed the current path?
------------------------------------------------------------

Inside zero_shell (started from 0-shell directory):

$ pwd

(Expected:)
Something like:
/full/path/to/0-shell


------------------------------------------------------------
8) Try to open the project and create a parent folder with two children
   folders using the command mkdir. Then enter the parent folder and do pwd.
   Can you confirm that the interpreter displayed the current path?
------------------------------------------------------------

From 0-shell root, inside zero_shell:

$ mkdir parent
$ mkdir parent/child1
$ mkdir parent/child2
$ cd parent
$ pwd

(Expected:)
Path ending with /parent
e.g. /full/path/to/0-shell/parent


------------------------------------------------------------
9) Try to enter a directory of your choice by using the command:
   cd dir/of/your/choice.
   Can you confirm that the interpreter took you to the correct path?
   Use pwd to confirm.
------------------------------------------------------------

Example: go to src

(From 0-shell root inside zero_shell:)
$ cd src
$ pwd

Compare with HOST terminal:

HOST$ cd 0-shell/src
HOST$ pwd

(Expected:) both show the same directory path.


------------------------------------------------------------
10) Try to run only the command cd.
    Can you confirm that the interpreter took you to the users home folder?
    Use pwd to confirm.
------------------------------------------------------------

Inside zero_shell:

$ cd
$ pwd

In HOST shell:

HOST$ echo "$HOME"

(Expected:) zero_shell pwd == HOST $HOME path.


------------------------------------------------------------
11) Try to run the command ls in a directory at your choice.
    Do the same in your computer terminal.
    Can you confirm that the output is similar in the project and
    in your computer terminal?
------------------------------------------------------------

Choose directory (example: project root).

HOST shell:
HOST$ cd 0-shell
HOST$ ls

zero_shell:
$ ls

(Expected:) Same entries (files and directories names match;
order may be similar).


------------------------------------------------------------
12) Try to run the command ls -l -a -F in a directory at your choice.
    Do the same in your computer terminal.
    Can you confirm that the output is similar in the project and
    in your computer terminal?
------------------------------------------------------------

HOST shell:
HOST$ cd 0-shell
HOST$ ls -l -a -F

zero_shell:
$ ls -l -a -F

(Expected:) Similar long listing:
- same entries
- directories with /
- executables with *
- symlinks with @
(minor formatting differences are okay).


------------------------------------------------------------
13) Try to run the commands:
    mkdir new_folder1
    mkdir new_folder2
    in a directory of your choice.
    Can you confirm that the directories new_folder1 and new_folder2 were created?
------------------------------------------------------------

Inside zero_shell (in some directory, e.g. project root):

$ mkdir new_folder1
$ mkdir new_folder2
$ ls

(Expected:) you see new_folder1 and new_folder2 in the listing.


------------------------------------------------------------
14) Create a document inside the new_folder1 called new_doc.txt
    with some random text inside.
    Try to run the command:
    cp new_doc.txt ../new_folder2
    to copy the document to the folder new_folder2.
    Can you confirm that the document new_doc.txt is inside the new_folder2?
------------------------------------------------------------

Because zero_shell has no ">" redirection, use HOST shell to create the file:

HOST$ cd 0-shell/new_folder1
HOST$ echo "random text" > new_doc.txt
HOST$ cd ..
HOST$ cargo run

Now inside zero_shell:

$ ls
(Expected: new_folder1  new_folder2)

$ cd new_folder1
$ ls
(Expected: new_doc.txt)

Copy file to new_folder2:

$ cp new_doc.txt ../new_folder2
$ cd ..
$ ls new_folder2

(Expected:) new_doc.txt is listed inside new_folder2.


------------------------------------------------------------
15) Try to run the command:
    cat new_folder1/new_doc.txt
    Do the same in your computer terminal.
    Can you confirm that the output is the same in the project and
    in your computer terminal?
------------------------------------------------------------

HOST shell:
HOST$ cd 0-shell
HOST$ cat new_folder1/new_doc.txt

zero_shell:
$ cat new_folder1/new_doc.txt

(Expected:) same text printed in both (e.g. "random text").


------------------------------------------------------------
16) Try to run the commands:
    mv new_folder2 new_folder1
    to move the directory new_folder2 inside of the directory new_folder1.
    Can you confirm that the directory new_folder2 is inside of the directory new_folder1?
------------------------------------------------------------

Inside zero_shell (from directory that contains both folders):

$ ls
(Expected: new_folder1  new_folder2)

$ mv new_folder2 new_folder1
$ ls
(Expected: only new_folder1 now)

$ ls new_folder1
(Expected: new_folder2 and new_doc.txt inside it, e.g.
 new_folder2
 new_doc.txt
)


------------------------------------------------------------
17) Try to run the command:
    rm -r new_folder1
    to remove what was created above.
    Can you confirm that the directory new_folder1 was removed?
------------------------------------------------------------

Inside zero_shell (parent dir of new_folder1):

$ rm -r new_folder1
$ ls

(Expected:) new_folder1 (and its contents) no longer appear.
End of functional tests.
