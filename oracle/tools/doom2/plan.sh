#!/bin/bash
# plan.sh PART NAME: print one plan of oracle/doom2/plans_partPART.txt
awk -v n="== $2" '$0 == n { on = 1; f = 1; next } /^== / { on = 0 } on; END { exit !f }' "$(dirname "$0")/../../doom2/plans_part$1.txt"
