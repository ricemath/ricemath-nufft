function test_shapes()
    % TEST_SHAPES Octave tests of the wrappers with slice and buffer arguments.
    %
    %   Run with test test_shapes. Each expected value is the hex of the IEEE 754
    %   bits from one run of the Rust function through the C ABI; a vector is
    %   written as re, im, re, im, ... and a variance as re, im and covariance.
    %
    %   Copyright (c) 2026 Kevin J. Rice

end

%!shared p, s, sd, sp, sz, sp2, sp3, m4, t, p2, p3, m6, m8, sb, t2, mb
%! p = [0.5; 1.0; -0.7];
%! s = [1+2i; 3-1i; 0.5+0.25i];
%! sd = 0.01 + 0.02i; sp = 0.001; sz = 0; sp2 = [0.001 0.002]; sp3 = [0.001 0.002 0.003];
%! m4 = [1+1i; 2; 0.5-1i; 1i]; t = [0.1; 0.2];
%! p2 = [0.5 0.1; 1.0 -0.4; -0.7 0.9]; p3 = [p2, [0.3; -0.2; 0.6]];
%! m6 = [1+1i; 2; 0.5-1i; 1i; -1; 0.25i]; m8 = [m6; 1; 2i];
%! sb = [s; 0.25-1i; 2; 1i]; t2 = [0.1 0.2; 0.3 -0.1];
%! mb = [m4; 1i; -2; 0.5+0.5i; 3];

%!function h = bits(x)
%!  if isstruct(x)
%!    h = [bits(x.re) bits(x.im) bits(x.covariance)];
%!    return
%!  end
%!  parts = reshape([real(x(:).');  imag(x(:).')], 1, []);
%!  if isreal(x)
%!    parts = double(x(:).');
%!  end
%!  b = typecast(parts, 'uint64');
%!  h = '';
%!  for k = 1:numel(b)
%!    h = [h dec2hex(b(k), 16)]; %#ok<AGROW>
%!  end
%!endfunction

%!test
%! % nudft1_direct: bits of the Rust result for one valid input.
%! a = ricemath.nufft.nudft1_direct(p, s, 1, 4);
%! got = bits(a);
%! want = ['BFB88B1A02B46238' 'BFF8992BAC835ED7' '4006B2A8EA6EB495' 'BFF469169079E0B6'  ...
%!         '4012000000000000' '3FF4000000000000' '4007658CC4F67B4A' '401059E90888EF0B'];
%! assert(got, want);

%!test
%! % nudft1_direct_u: bits of the Rust result for one valid input.
%! [a, b] = ricemath.nufft.nudft1_direct_u(p, s, sd, sp, 1, 4);
%! got = [bits(a) bits(b)];
%! want = ['BFB88B1A02B46238' 'BFF8992BAC835ED7' '4006B2A8EA6EB495' 'BFF469169079E0B6'  ...
%!         '4012000000000000' '3FF4000000000000' '4007658CC4F67B4A' '401059E90888EF0B'  ...
%!         '3F519B00AA11DCB2' '3F47800451164DBD' '3F33A92A30553262' '3F476C6B3AE3EA5B'  ...
%!         '3F3FE56B08961037' '3F4A27587FA5211C' '3F53A92A30553262' '3F4A3AF195D7847E'  ...
%!         'BF09BF1E892FCD73' '3F1E136841A0F9B8' '0000000000000000' 'BF1F4EDBA404F2A0'];
%! assert(got, want);

%!test
%! % nudft2_direct: bits of the Rust result for one valid input.
%! a = ricemath.nufft.nudft2_direct(p, m4, 1);
%! got = bits(a);
%! want = ['400942961C53E2C8' 'BFF61E7676A1C780' '3FF3B76FA7C47DB7' 'C00BBEA2C9362025'  ...
%!         '3FFDBC160F22A4D0' '4001AB67FCDD61F2'];
%! assert(got, want);

%!test
%! % nufft1: bits of the Rust result for one valid input.
%! a = ricemath.nufft.nufft1(p, s, 1, 1e-9, 4);
%! got = bits(a);
%! want = ['BFB88B1A02B462E1' 'BFF8992BAC835F27' '4006B2A8EA6EB47C' 'BFF469169079E0BF'  ...
%!         '4011FFFFFFFFFFFF' '3FF3FFFFFFFFFFFF' '4007658CC4F67B45' '401059E90888EF10'];
%! assert(got, want);

%!test
%! % nufft2: bits of the Rust result for one valid input.
%! a = ricemath.nufft.nufft2(p, m4, 1, 1e-9);
%! got = bits(a);
%! want = ['400942961C53E2C2' 'BFF61E7676A1C77B' '3FF3B76FA7C47DB6' 'C00BBEA2C9362032'  ...
%!         '3FFDBC160F22A4C5' '4001AB67FCDD61E2'];
%! assert(got, want);

%!test
%! % nufft1_u: bits of the Rust result for one valid input.
%! [a, b] = ricemath.nufft.nufft1_u(p, s, sd, sp, 1, 1e-9, 4);
%! got = [bits(a) bits(b)];
%! want = ['BFB88B1A02B462E1' 'BFF8992BAC835F27' '4006B2A8EA6EB47C' 'BFF469169079E0BF'  ...
%!         '4011FFFFFFFFFFFF' '3FF3FFFFFFFFFFFF' '4007658CC4F67B45' '401059E90888EF10'  ...
%!         '3F519B00AA11DCB0' '3F47800451164DC0' '3F33A92A30553263' '3F476C6B3AE3EA5E'  ...
%!         '3F3FE56B08961040' '3F4A27587FA52117' '3F53A92A30553261' '3F4A3AF195D78479'  ...
%!         'BF09BF1E892FCDF0' '3F1E136841A0F9E1' '0000000000000000' 'BF1F4EDBA404F2C6'];
%! assert(got, want);

%!test
%! % nufft2_u: bits of the Rust result for one valid input.
%! [a, b] = ricemath.nufft.nufft2_u(p, m4, sd, sp, 1, 1e-9);
%! got = [bits(a) bits(b)];
%! want = ['400942961C53E2C2' 'BFF61E7676A1C77B' '3FF3B76FA7C47DB6' 'C00BBEA2C9362032'  ...
%!         '3FFDBC160F22A4C5' '4001AB67FCDD61E2' '3F48C820A6EB8EE2' '3F51F7AC9234E42D'  ...
%!         '3F4F13907ECF74A6' '3F54E2450FAE9B72' '3F4EA81D1D08A204' '3F515EDA9157F495'  ...
%!         '3F2379A6350E2184' 'BF1A0AE689F26391' 'BF093C978E7D7CCA'];
%! assert(got, want);

%!test
%! % nufft1_2d: bits of the Rust result for one valid input.
%! a = ricemath.nufft.nufft1_2d(p2, s, [2 3], 1, 1e-9);
%! got = bits(a);
%! want = ['40119F6C08B6C771' 'BFF499D070AB4605' '4006B2A8EA6EB474' 'BFF469169079E0A8'  ...
%!         '3FEEB72461C31D0E' 'BFF2E5E421A64193' '40136A6721429041' '3FFE6AF0349D0956'  ...
%!         '4011FFFFFFFFFFF7' '3FF4000000000002' '400A45C93BBD1839' '3FE185DEF8F87751'];
%! assert(got, want);

%!test
%! % nufft1_2d_u: bits of the Rust result for one valid input.
%! [a, b] = ricemath.nufft.nufft1_2d_u(p2, s, sd, sp2, [2 3], 1, 1e-9);
%! got = [bits(a) bits(b)];
%! want = ['40119F6C08B6C771' 'BFF499D070AB4605' '4006B2A8EA6EB474' 'BFF469169079E0A8'  ...
%!         '3FEEB72461C31D0E' 'BFF2E5E421A64193' '40136A6721429041' '3FFE6AF0349D0956'  ...
%!         '4011FFFFFFFFFFF7' '3FF4000000000002' '400A45C93BBD1839' '3FE185DEF8F87751'  ...
%!         '3F41B926434E7497' '3F47800451164DC0' '3F50569505E9F149' '3F41EF4753ABD58C'  ...
%!         '3F33A92A3055326C' '3F42A289205743AB' '3F50F801F6835EE6' '3F4A27587FA52117'  ...
%!         '3F42FC0024814FD1' '3F509CB7C26175FA' '3F53A92A3055325F' '3F504316DC0BBEEA'  ...
%!         '3F37025FA9F42297' '3F1E136841A0F9C9' '3F23548C7A3BE285' '3F0DAD25BBB27C0F'  ...
%!         '0000000000000000' 'BF0D031494EEDE8C'];
%! assert(got, want);

%!test
%! % nufft2_2d: bits of the Rust result for one valid input.
%! a = ricemath.nufft.nufft2_2d(p2, m6, [2 3], 1, 1e-9);
%! got = bits(a);
%! want = ['4002543C30C473ED' 'BFE23EDB39BC4B1B' '3FD1CB9DE849D8AC' 'BFEDE02BB643BAA8'  ...
%!         '400A3F42E4A5C5B0' '400B01B3E561B562'];
%! assert(got, want);

%!test
%! % nufft2_2d_u: bits of the Rust result for one valid input.
%! [a, b] = ricemath.nufft.nufft2_2d_u(p2, m6, sd, sp2, [2 3], 1, 1e-9);
%! got = [bits(a) bits(b)];
%! want = ['4002543C30C473ED' 'BFE23EDB39BC4B1B' '3FD1CB9DE849D8AC' 'BFEDE02BB643BAA8'  ...
%!         '400A3F42E4A5C5B0' '400B01B3E561B562' '3F4B708748D0AA1E' '3F55623BCDCDAC73'  ...
%!         '3F5726D880BC3DB2' '3F620B3306BCA8EE' '3F5C438BA8651384' '3F5A755AB35EBBB3'  ...
%!         '3F3810B216ED51F6' '3F34D87021EB0A6C' 'BF188AA2F01EEECD'];
%! assert(got, want);

%!test
%! % nufft1_3d: bits of the Rust result for one valid input.
%! a = ricemath.nufft.nufft1_3d(p3, s, [2 2 2], 1, 1e-9);
%! got = bits(a);
%! want = ['40145BDFC5468664' 'BFFD05D58D4C1DA9' '40119F6C08B6C771' 'BFF499D070AB45F6'  ...
%!         '400FD05610BF8359' 'BFFDFC1BC0B5D003' '4006B2A8EA6EB476' 'BFF469169079E095'  ...
%!         '401419E573299AF3' '3FFD719761587A24' '40136A672142903E' '3FFE6AF0349D0960'  ...
%!         '4014F4CFEAE59BB1' '3FF27B5152DB9406' '4011FFFFFFFFFFF6' '3FF400000000000F'];
%! assert(got, want);

%!test
%! % nufft1_3d_u: bits of the Rust result for one valid input.
%! [a, b] = ricemath.nufft.nufft1_3d_u(p3, s, sd, sp3,[2 2 2], 1, 1e-9);
%! got = [bits(a) bits(b)];
%! want = ['40145BDFC5468664' 'BFFD05D58D4C1DA9' '40119F6C08B6C771' 'BFF499D070AB45F6'  ...
%!         '400FD05610BF8359' 'BFFDFC1BC0B5D003' '4006B2A8EA6EB476' 'BFF469169079E095'  ...
%!         '401419E573299AF3' '3FFD719761587A24' '40136A672142903E' '3FFE6AF0349D0960'  ...
%!         '4014F4CFEAE59BB1' '3FF27B5152DB9406' '4011FFFFFFFFFFF6' '3FF400000000000F'  ...
%!         '3F4886EAB2757DB8' '3F41B926434E7498' '3F46E2550A6B1E5F' '3F47800451164DBF'  ...
%!         '3F498E313366A201' '3F41EF4753ABD58B' '3F3E0D1ADD9F5B65' '3F33A92A3055326D'  ...
%!         '3F4FA64D94F9ACA2' '3F50F801F6835EE5' '3F4F4915DD6A4870' '3F4A27587FA52118'  ...
%!         '3F4E1E93BC221777' '3F509CB7C26175FA' '3F535235108FA41E' '3F53A92A3055325F'  ...
%!         '3F3E2AF509F72A52' '3F37025FA9F42297' '3F3339B9AFB8A218' '3F1E136841A0F9D5'  ...
%!         'BF13D782EC991CF4' '3F0DAD25BBB27C08' '3F244B89D4052CFC' '0000000000000000'];
%! assert(got, want);

%!test
%! % nufft2_3d: bits of the Rust result for one valid input.
%! a = ricemath.nufft.nufft2_3d(p3, m8, [2 2 2], 1, 1e-9);
%! got = bits(a);
%! want = ['4009CD579C33D570' '3FEBF689FD96F994' '400BED8EE323605C' '3FE80CD6FEFFF6F9'  ...
%!         '40111C68E630D98C' '3FFFD720FC776B8B'];
%! assert(got, want);

%!test
%! % nufft2_3d_u: bits of the Rust result for one valid input.
%! [a, b] = ricemath.nufft.nufft2_3d_u(p3, m8, sd, sp3,[2 2 2], 1, 1e-9);
%! got = [bits(a) bits(b)];
%! want = ['4009CD579C33D570' '3FEBF689FD96F994' '400BED8EE323605C' '3FE80CD6FEFFF6F9'  ...
%!         '40111C68E630D98C' '3FFFD720FC776B8B' '3F56D280D455D408' '3F582134A7D4557D'  ...
%!         '3F5B79E958F4E8D1' '3F65CD06CCF2FF77' '3F651F17AA4FDB9A' '3F6420A1DECF76C1'  ...
%!         '3F4A62E8B8268754' '3F3042B1CC4C8889' '3F36766A1A827051'];
%! assert(got, want);

%!test
%! % nufft1_batch: bits of the Rust result for one valid input.
%! a = ricemath.nufft.nufft1_batch(p, sb, 2, 1, 1e-9, 0, 4);
%! got = bits(a);
%! want = ['BFB88B1A02B462E1' 'BFF8992BAC835F27' '4006B2A8EA6EB47C' 'BFF469169079E0BF'  ...
%!         '4011FFFFFFFFFFFF' '3FF3FFFFFFFFFFFF' '4007658CC4F67B45' '401059E90888EF10'  ...
%!         'C004316FB06D0788' 'C00331C306857730' '3FC692DDF6553EC8' 'BFFEA60BF02BAD30'  ...
%!         '4001FFFFFFFFFFFF' 'BCABCC966A900637' '4003639F311B2236' '3FFB0A7A3C6FCD77'];
%! assert(got, want);

%!test
%! % nufft1_batch_fft: bits of the Rust result for one valid input.
%! a = ricemath.nufft.nufft1_batch(p, sb, 2, 1, 1e-9, 1, 4);
%! got = bits(a);
%! want = ['4011FFFFFFFFFFFF' '3FF3FFFFFFFFFFFF' '4007658CC4F67B45' '401059E90888EF10'  ...
%!         'BFB88B1A02B462E1' 'BFF8992BAC835F27' '4006B2A8EA6EB47C' 'BFF469169079E0BF'  ...
%!         '4001FFFFFFFFFFFF' 'BCABCC966A900637' '4003639F311B2236' '3FFB0A7A3C6FCD77'  ...
%!         'C004316FB06D0788' 'C00331C306857730' '3FC692DDF6553EC8' 'BFFEA60BF02BAD30'];
%! assert(got, want);

%!test
%! % nufft2_batch: bits of the Rust result for one valid input.
%! a = ricemath.nufft.nufft2_batch(p, mb, 2, 1, 1e-9, 0);
%! got = bits(a);
%! want = ['400942961C53E2C2' 'BFF61E7676A1C77B' '3FF3B76FA7C47DB6' 'C00BBEA2C9362032'  ...
%!         '3FFDBC160F22A4C5' '4001AB67FCDD61E2' '4001C09F2559228C' '400B7FDB4C9C253F'  ...
%!         '3FFF318F7D435D6F' '40112A3273F070FD' '3FD1E190E6B57930' 'C00468B247D66AA5'];
%! assert(got, want);

%!test
%! % nufft1_batch_u: bits of the Rust result for one valid input.
%! [a, b] = ricemath.nufft.nufft1_batch_u(p, sb, sd, sz, 2, 1, 1e-9, 0, 4);
%! got = [bits(a) bits(b)];
%! want = ['BFB88B1A02B462E1' 'BFF8992BAC835F27' '4006B2A8EA6EB47C' 'BFF469169079E0BF'  ...
%!         '4011FFFFFFFFFFFF' '3FF3FFFFFFFFFFFF' '4007658CC4F67B45' '401059E90888EF10'  ...
%!         'C004316FB06D0788' 'C00331C306857730' '3FC692DDF6553EC8' 'BFFEA60BF02BAD30'  ...
%!         '4001FFFFFFFFFFFF' 'BCABCC966A900637' '4003639F311B2236' '3FFB0A7A3C6FCD77'  ...
%!         '3F513B93B635C88C' '3F47215D36019E06' '3F33A92A30553263' '3F47215D36019E06'  ...
%!         '3F3D5F8418D2D9BA' '3F4A058C42D35FEE' '3F53A92A30553261' '3F4A058C42D35FEE'  ...
%!         'BEFCB425C61E7782' '3F1E17F339A75FD5' '0000000000000000' 'BF1E17F339A75FD4'];
%! assert(got, want);

%!test
%! % nufft2_batch_u: bits of the Rust result for one valid input.
%! [a, b] = ricemath.nufft.nufft2_batch_u(p, mb, sd, sz, 2, 1, 1e-9, 0);
%! got = [bits(a) bits(b)];
%! want = ['400942961C53E2C2' 'BFF61E7676A1C77B' '3FF3B76FA7C47DB6' 'C00BBEA2C9362032'  ...
%!         '3FFDBC160F22A4C5' '4001AB67FCDD61E2' '4001C09F2559228C' '400B7FDB4C9C253F'  ...
%!         '3FFF318F7D435D6F' '40112A3273F070FD' '3FD1E190E6B57930' 'C00468B247D66AA5'  ...
%!         '3F48963C450E491D' '3F51940780E26689' '3F4ED02BA9C65038' '3F54797D835C2F6A'  ...
%!         '3F4E61284A01DADE' '3F515C85D1002BDC' '3F21E0A4D02BA54E' 'BF1DC2392E1CD197'  ...
%!         'BF0A5833C7842D33'];
%! assert(got, want);

%!test
%! % nufft3_scratch_len_1d: bits of the Rust result for one valid input.
%! a = ricemath.nufft.nufft3_scratch_len_1d(p, t, 1e-9);
%! got = bits(a);
%! want = ['4072900000000000'];
%! assert(got, want);

%!test
%! % nufft3_1d: bits of the Rust result for one valid input.
%! a = ricemath.nufft.nufft3_1d(p, s, t, 1, 1e-9);
%! got = bits(a);
%! want = ['4011FFE5891C904F' '3FF90FF129F034E8' '4011DB574A488ABC' '3FFE2315AFACED44'];
%! assert(got, want);

%!test
%! % nufft3_1d_u: bits of the Rust result for one valid input.
%! [a, b] = ricemath.nufft.nufft3_1d_u(p, s, sd, sp, t, 1, 1e-9);
%! got = [bits(a) bits(b)];
%! want = ['4011FFE5891C904F' '3FF90FF129F034E8' '4011DB574A488ABC' '3FFE2315AFACED44'  ...
%!         '3F340150D6F03AA8' '3F35070B32F8CBE1' '3F5393C4F15C6414' '3F5354439A641B11'  ...
%!         'BEF90009B60DA57C' 'BF0886F3B1936664'];
%! assert(got, want);

%!test
%! % nufft3_2d: bits of the Rust result for one valid input.
%! a = ricemath.nufft.nufft3_2d(p2, s, t2, 1, 1e-9);
%! got = bits(a);
%! want = ['401162EA7236142F' '3FF6DB9F9D0DFA12' '4011B29D8E3B248D' '4002266968654696'];
%! assert(got, want);

%!test
%! % nufft3_2d_u: bits of the Rust result for one valid input.
%! [a, b] = ricemath.nufft.nufft3_2d_u(p2, s, sd, sp2, t2, 1, 1e-9);
%! got = [bits(a) bits(b)];
%! want = ['401162EA7236142F' '3FF6DB9F9D0DFA12' '4011B29D8E3B248D' '4002266968654696'  ...
%!         '3F340F667C665DF6' '3F37FC504019F549' '3F539A8632DE177C' '3F529CBA17396298'  ...
%!         'BF0F32EC6AAEEAB7' 'BF0AE5A8EF74E1AE'];
%! assert(got, want);

%!test
%! % An empty vector is allowed: nudft1_direct gives zeros for 3 modes.
%! a = ricemath.nufft.nudft1_direct(zeros(0, 1), zeros(0, 1), 1, 3);
%! got = bits(a);
%! want = ['0000000000000000' '0000000000000000' '0000000000000000'];
%! assert(got, want);

%!test
%! % A bad length throws ricemath:nufft:length in a function of each kind.
%! calls = {@() ricemath.nufft.nudft1_direct(p, s(1:2), 1, 4), ...
%!          @() ricemath.nufft.nufft1_batch(p, sb(1:5), 2, 1, 1e-9, 0, 4), ...
%!          @() ricemath.nufft.nufft2_batch(p, mb(1:7), 2, 1, 1e-9, 0), ...
%!          @() ricemath.nufft.nufft1_batch_u(p, sb(1:5), sd, sz, 2, 1, 1e-9, 0, 4), ...
%!          @() ricemath.nufft.nufft2_batch_u(p, mb(1:7), sd, sz, 2, 1, 1e-9, 0), ...
%!          @() ricemath.nufft.nufft1_2d(p2, s(1:2), [2 3], 1, 1e-9), ...
%!          @() ricemath.nufft.nufft3_1d(p, s(1:2), t, 1, 1e-9)};
%! for k = 1:numel(calls)
%!   id = '';
%!   try
%!     calls{k}();
%!   catch err
%!     id = err.identifier;
%!   end
%!   assert(id, 'ricemath:nufft:length');
%! end

%!test
%! % A zero count throws ricemath:nufft:invalid_input.
%! id = '';
%! try
%!   ricemath.nufft.nufft1_batch(p, sb, 0, 1, 1e-9, 0, 4);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:nufft:invalid_input');

%!test
%! % Each vector of a batch has the bits of the single call.
%! a = ricemath.nufft.nufft1_batch(p, sb, 2, 1, 1e-9, 0, 4);
%! assert(bits(a(1:4)), bits(ricemath.nufft.nufft1(p, sb(1:3), 1, 1e-9, 4)));
%! assert(bits(a(5:8)), bits(ricemath.nufft.nufft1(p, sb(4:6), 1, 1e-9, 4)));
%! b = ricemath.nufft.nufft2_batch(p, mb, 2, 1, 1e-9, 0);
%! assert(bits(b(4:6)), bits(ricemath.nufft.nufft2(p, mb(5:8), 1, 1e-9)));

