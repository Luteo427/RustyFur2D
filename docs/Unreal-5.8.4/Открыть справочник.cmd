@echo off
py -X utf8 "%~dp0search.py"
if errorlevel 1 pause
