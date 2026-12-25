Plan: make python/tests import helper as plain module, add gate step running wheels.yml test cmd in fresh venv with built wheel, fix workflow names.
00:20 edited test_fixtures import, platform-wheels replay->unittest discover (test_replay.py absent). next: gate wheel step, run it.
