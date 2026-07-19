@echo off
cd /d C:\projects\OpenAmity
cargo check 2>&1
echo EXIT_CODE=%ERRORLEVEL%
