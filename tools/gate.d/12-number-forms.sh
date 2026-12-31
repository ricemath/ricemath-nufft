step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
step "C number forms: generated exports and coverage"
python3 -I tools/gen_capi.py --check
cargo test --offline --locked $J -p ricemath-nufft-capi --test number_forms
