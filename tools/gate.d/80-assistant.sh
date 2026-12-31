# The descriptions for assistants: an entry for each function, true examples, a word search that finds them.
step "assistant descriptions: self-test and check"
PYTHONPATH="$PWD/python" RICEMATH_NUFFT_LIB="$PWD/target/release/libricemath_nufft_capi.so" python3 tools/check_assistant.py pyrmathnufft --self-test
PYTHONPATH="$PWD/python" RICEMATH_NUFFT_LIB="$PWD/target/release/libricemath_nufft_capi.so" python3 tools/check_assistant.py pyrmathnufft
