#!/bin/bash
if [ ! -d "$1/.git" ]; then
    # Perform the action you want here
    echo "No .git folder found in $1, running custom action..."
    # Add your custom action here
else
    echo "Git repository detected in $1, skipping..."
fi
