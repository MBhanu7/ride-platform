which htop || (sudo apt-get update && sudo apt-get install -y htop)
htop

mutantdino.resourcemonitor

git add .
git commit -m "chore: bootstrap 6-module rust workspace with health check"
git push -u origin main

cargo run -p server
curl -i http://localhost:8080/health
