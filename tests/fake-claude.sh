#!/bin/bash
# Fake Claude Code: imitates the stream-json output of `claude -p`. Use it in Settings › Claude Code path to test without spending usage.
if [ "$1" = "--version" ]; then echo "2.1.334 (Claude Code)"; exit 0; fi
printf '%s\n' "$@" > /tmp/fake_args.txt
cat > /tmp/fake_stdin.txt
pwd > /tmp/fake_cwd.txt
for a in "$@"; do :; done
echo '{"type":"system","subtype":"init","model":"claude-sonnet-5-5"}'
for w in "The Calvin cycle " "takes place in the **stroma** " "of the chloroplast [F1, p. 1]." "\n\n\`\`\`followups\nWhat is the light phase?\n\`\`\`"; do
  printf '{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"%s"}}}\n' "$w"; sleep 0.3; done
echo '{"type":"assistant","message":{"content":[{"type":"text","text":"(complete)"}]}}'
echo '{"type":"result","subtype":"success","is_error":false,"result":"The Calvin cycle takes place in the **stroma** of the chloroplast [F1, p. 1].\n\n```followups\nWhat is the light phase?\n```"}'
