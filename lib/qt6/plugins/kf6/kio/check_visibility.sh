#!/bin/bash

TARGET="$1"

if [[ -d "$TARGET/.git" ]]; then
    # .git exists, show options for Git2
    kdialog --msgbox "Git2 action triggered for: $TARGET"
    # Replace above line with the actual Git2 script
    /path/to/git2_script.sh "$TARGET"
else
    # .git does not exist, show options for Git1
    kdialog --msgbox "Git1 action triggered for: $TARGET"
    # Replace above line with the actual Git1 script
    /path/to/git1_script.sh "$TARGET"
fi
