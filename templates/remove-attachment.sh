
# The attachment is withdrawn once the units are down, so none states it again. A machine that names no account
# service passes. The token goes to the request on standard input and never stands in a command line.
ACCOUNTS="${BMO_DATA_DIR:-$HOME/.local/share/bmo/data}/env/web.env"
if [ -f "$ACCOUNTS" ]; then
  step "attachment" "sed -n 's/^WEB_TOKEN=\(.*\)/header = \"Authorization: Bearer \1\"/p' '$ACCOUNTS' | curl -fsS --noproxy '*' -K - -X DELETE \"\$(sed -n 's/^WEB_ADDRESS=//p' '$ACCOUNTS')/attachments/@@namespace@@\""
fi
