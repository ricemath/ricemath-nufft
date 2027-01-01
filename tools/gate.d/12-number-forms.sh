step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
step "C number forms: generated exports and coverage"
python3 -I tools/gen_capi.py --check
cargo test --offline --locked $J -p ricemath-nufft-capi --test number_forms
cargo build --offline --locked $J --release -p ricemath-nufft-capi
gcc -std=c99 -Wall -Wextra -Werror -I capi/include capi/tests/number_forms.c target/release/libricemath_nufft_capi.a -ldl -lpthread -lm -o target/release/c-number-forms
target/release/c-number-forms

<<<<<<< HEAD
step "Python number forms: generated dispatch"
python3 -I tools/gen_python_forms.py --check
=======
step "JavaScript number forms: generated methods and coverage"
python3 -I tools/gen_wasm_number_forms.py --check
node wasm/tests/number-forms.mjs
>>>>>>> origin/dev-001
