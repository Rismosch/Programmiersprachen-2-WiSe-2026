#!/usr/bin/env bash
set -euo pipefail

# run twice to resolve references
ASSIGNMENT="solution08.tex"
pdflatex -interaction=nonstopmode -shell-escape $ASSIGNMENT
pdflatex -interaction=nonstopmode -shell-escape $ASSIGNMENT