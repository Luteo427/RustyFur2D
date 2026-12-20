# Записи 707001–708000

[По модулям](README.md) · [Предыдущий том](symbols-0707.md) · [Следующий том](symbols-0709.md)

<a id="sym-707001"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2308 · function

```
void cv::v_load_deinterleave(const unsigned * ptr,v_uint32x4 & a,v_uint32x4 & b,v_uint32x4 & c,v_uint32x4 & d)
```

AST · строки 2308–2316

```
2310 Объявляет — v_uint32x4 s0(_mm_loadu_si128((const __m128i*)ptr));
2311 Объявляет — v_uint32x4 s1(_mm_loadu_si128((const __m128i*)(ptr + 4)));
2312 Объявляет — v_uint32x4 s2(_mm_loadu_si128((const __m128i*)(ptr + 8)));
2313 Объявляет — v_uint32x4 s3(_mm_loadu_si128((const __m128i*)(ptr + 12)));
2315 Вызывает v_transpose4x4(s0, s1, s2, s3, a, b, c, d)
```

<a id="sym-707002"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2318 · function

```
void cv::v_load_deinterleave(const float * ptr,v_float32x4 & a,v_float32x4 & b)
```

AST · строки 2318–2325

```
2320 Объявляет — __m128 u0 = _mm_loadu_ps(ptr);
2321 Объявляет — __m128 u1 = _mm_loadu_ps((ptr + 4));
2323 Записывает в a.val значение _mm_shuffle_ps(u0, u1, _MM_SHUFFLE(2, 0, 2, 0))
2324 Записывает в b.val значение _mm_shuffle_ps(u0, u1, _MM_SHUFFLE(3, 1, 3, 1))
```

<a id="sym-707003"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2327 · function

```
void cv::v_load_deinterleave(const float * ptr,v_float32x4 & a,v_float32x4 & b,v_float32x4 & c)
```

AST · строки 2327–2342

```
2329 Объявляет — __m128 t0 = _mm_loadu_ps(ptr + 0);
2330 Объявляет — __m128 t1 = _mm_loadu_ps(ptr + 4);
2331 Объявляет — __m128 t2 = _mm_loadu_ps(ptr + 8);
2333 Объявляет — __m128 at12 = _mm_shuffle_ps(t1, t2, _MM_SHUFFLE(0, 1, 0, 2));
2334 Записывает в a.val значение _mm_shuffle_ps(t0, at12, _MM_SHUFFLE(2, 0, 3, 0))
2336 Объявляет — __m128 bt01 = _mm_shuffle_ps(t0, t1, _MM_SHUFFLE(0, 0, 0, 1));
2337 Объявляет — __m128 bt12 = _mm_shuffle_ps(t1, t2, _MM_SHUFFLE(0, 2, 0, 3));
2338 Записывает в b.val значение _mm_shuffle_ps(bt01, bt12, _MM_SHUFFLE(2, 0, 2, 0))
2340 Объявляет — __m128 ct01 = _mm_shuffle_ps(t0, t1, _MM_SHUFFLE(0, 1, 0, 2));
2341 Записывает в c.val значение _mm_shuffle_ps(ct01, t2, _MM_SHUFFLE(3, 0, 2, 0))
```

<a id="sym-707004"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2344 · function

```
void cv::v_load_deinterleave(const float * ptr,v_float32x4 & a,v_float32x4 & b,v_float32x4 & c,v_float32x4 & d)
```

AST · строки 2344–2358

```
2346 Объявляет — __m128 t0 = _mm_loadu_ps(ptr + 0);
2347 Объявляет — __m128 t1 = _mm_loadu_ps(ptr + 4);
2348 Объявляет — __m128 t2 = _mm_loadu_ps(ptr + 8);
2349 Объявляет — __m128 t3 = _mm_loadu_ps(ptr + 12);
2350 Объявляет — __m128 t02lo = _mm_unpacklo_ps(t0, t2);
2351 Объявляет — __m128 t13lo = _mm_unpacklo_ps(t1, t3);
2352 Объявляет — __m128 t02hi = _mm_unpackhi_ps(t0, t2);
2353 Объявляет — __m128 t13hi = _mm_unpackhi_ps(t1, t3);
2354 Записывает в a.val значение _mm_unpacklo_ps(t02lo, t13lo)
2355 Записывает в b.val значение _mm_unpackhi_ps(t02lo, t13lo)
2356 Записывает в c.val значение _mm_unpacklo_ps(t02hi, t13hi)
2357 Записывает в d.val значение _mm_unpackhi_ps(t02hi, t13hi)
```

<a id="sym-707005"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2360 · function

```
void cv::v_load_deinterleave(const uint64 * ptr,v_uint64x2 & a,v_uint64x2 & b)
```

AST · строки 2360–2367

```
2362 Объявляет — __m128i t0 = _mm_loadu_si128((const __m128i*)ptr);
2363 Объявляет — __m128i t1 = _mm_loadu_si128((const __m128i*)(ptr + 2));
2365 Записывает в a значение v_uint64x2(_mm_unpacklo_epi64(t0, t1))
2366 Записывает в b значение v_uint64x2(_mm_unpackhi_epi64(t0, t1))
```

<a id="sym-707006"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2369 · function

```
void cv::v_load_deinterleave(const uint64 * ptr,v_uint64x2 & a,v_uint64x2 & b,v_uint64x2 & c)
```

AST · строки 2369–2380

```
2371 Объявляет — __m128i t0 = _mm_loadu_si128((const __m128i*)ptr);
2372 Объявляет — __m128i t1 = _mm_loadu_si128((const __m128i*)(ptr + 2));
2373 Объявляет — __m128i t2 = _mm_loadu_si128((const __m128i*)(ptr + 4));
2375 Записывает в t1 значение _mm_shuffle_epi32(t1, 0x4e)
2377 Записывает в a значение v_uint64x2(_mm_unpacklo_epi64(t0, t1))
2378 Записывает в b значение v_uint64x2(_mm_unpacklo_epi64(_mm_unpackhi_epi64(t0, t0), t2))
2379 Записывает в c значение v_uint64x2(_mm_unpackhi_epi64(t1, t2))
```

<a id="sym-707007"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2382 · function

```
void cv::v_load_deinterleave(const uint64 * ptr,v_uint64x2 & a,v_uint64x2 & b,v_uint64x2 & c,v_uint64x2 & d)
```

AST · строки 2382–2394

```
2385 Объявляет — __m128i t0 = _mm_loadu_si128((const __m128i*)ptr);
2386 Объявляет — __m128i t1 = _mm_loadu_si128((const __m128i*)(ptr + 2));
2387 Объявляет — __m128i t2 = _mm_loadu_si128((const __m128i*)(ptr + 4));
2388 Объявляет — __m128i t3 = _mm_loadu_si128((const __m128i*)(ptr + 6));
2390 Записывает в a значение v_uint64x2(_mm_unpacklo_epi64(t0, t2))
2391 Записывает в b значение v_uint64x2(_mm_unpackhi_epi64(t0, t2))
2392 Записывает в c значение v_uint64x2(_mm_unpacklo_epi64(t1, t3))
2393 Записывает в d значение v_uint64x2(_mm_unpackhi_epi64(t1, t3))
```

<a id="sym-707008"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2398 · function

```
void cv::v_store_interleave(uchar * ptr,const v_uint8x16 & a,const v_uint8x16 & b,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2398–2419

```
2401 Объявляет — __m128i v0 = _mm_unpacklo_epi8(a.val, b.val);
2402 Объявляет — __m128i v1 = _mm_unpackhi_epi8(a.val, b.val);
2404 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2406   Вызывает _mm_stream_si128((__m128i*)(ptr), v0)
2407   Вызывает _mm_stream_si128((__m128i*)(ptr + 16), v1)
2409 Иначе
2409   Если ( mode == hal::STORE_ALIGNED )
2411     Вызывает _mm_store_si128((__m128i*)(ptr), v0)
2412     Вызывает _mm_store_si128((__m128i*)(ptr + 16), v1)
2414   Иначе
2416     Вызывает _mm_storeu_si128((__m128i*)(ptr), v0)
2417     Вызывает _mm_storeu_si128((__m128i*)(ptr + 16), v1)
```

<a id="sym-707009"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2421 · function

```
void cv::v_store_interleave(uchar * ptr,const v_uint8x16 & a,const v_uint8x16 & b,const v_uint8x16 & c,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2421–2511

```
2424 Ветка препроцессора — #if CV_SSE4_1
2425   Объявляет — const __m128i sh_a = _mm_setr_epi8(0, 11, 6, 1, 12, 7, 2, 13, 8, 3, 14, 9, 4, 15, 10, 5);
2426   Объявляет — const __m128i sh_b = _mm_setr_epi8(5, 0, 11, 6, 1, 12, 7, 2, 13, 8, 3, 14, 9, 4, 15, 10);
2427   Объявляет — const __m128i sh_c = _mm_setr_epi8(10, 5, 0, 11, 6, 1, 12, 7, 2, 13, 8, 3, 14, 9, 4, 15);
2428   Объявляет — __m128i a0 = _mm_shuffle_epi8(a.val, sh_a);
2429   Объявляет — __m128i b0 = _mm_shuffle_epi8(b.val, sh_b);
2430   Объявляет — __m128i c0 = _mm_shuffle_epi8(c.val, sh_c);
2432   Объявляет — const __m128i m0 = _mm_setr_epi8(0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0);
2433   Объявляет — const __m128i m1 = _mm_setr_epi8(0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0, 0);
2434   Объявляет — __m128i v0 = _mm_blendv_epi8(_mm_blendv_epi8(a0, b0, m1), c0, m0);
2435   Объявляет — __m128i v1 = _mm_blendv_epi8(_mm_blendv_epi8(b0, c0, m1), a0, m0);
2436   Объявляет — __m128i v2 = _mm_blendv_epi8(_mm_blendv_epi8(c0, a0, m1), b0, m0);
2437   Ветка препроцессора — #elif CV_SSSE3
2438     Объявляет — const __m128i m0 = _mm_setr_epi8(0, 6, 11, 1, 7, 12, 2, 8, 13, 3, 9, 14, 4, 10, 15, 5);
2439     Объявляет — const __m128i m1 = _mm_setr_epi8(5, 11, 0, 6, 12, 1, 7, 13, 2, 8, 14, 3, 9, 15, 4, 10);
2440     Объявляет — const __m128i m2 = _mm_setr_epi8(10, 0, 5, 11, 1, 6, 12, 2, 7, 13, 3, 8, 14, 4, 9, 15);
2442     Объявляет — __m128i t0 = _mm_alignr_epi8(b.val, _mm_slli_si128(a.val, 10), 5);
2443     Записывает в t0 значение _mm_alignr_epi8(c.val, t0, 5)
2444     Объявляет — __m128i v0 = _mm_shuffle_epi8(t0, m0);
2446     Объявляет — __m128i t1 = _mm_alignr_epi8(_mm_srli_si128(b.val, 5), _mm_slli_si128(a.val, 5), 6);
2447     Записывает в t1 значение _mm_alignr_epi8(_mm_srli_si128(c.val, 5), t1, 5)
2448     Объявляет — __m128i v1 = _mm_shuffle_epi8(t1, m1);
2450     Объявляет — __m128i t2 = _mm_alignr_epi8(_mm_srli_si128(c.val, 10), b.val, 11);
2451     Записывает в t2 значение _mm_alignr_epi8(t2, a.val, 11)
2452     Объявляет — __m128i v2 = _mm_shuffle_epi8(t2, m2);
2453     Ветка препроцессора — #else
2454       Объявляет — __m128i z = _mm_setzero_si128();
2455       Объявляет — __m128i ab0 = _mm_unpacklo_epi8(a.val, b.val);
2456       Объявляет — __m128i ab1 = _mm_unpackhi_epi8(a.val, b.val);
2457       Объявляет — __m128i c0 = _mm_unpacklo_epi8(c.val, z);
2458       Объявляет — __m128i c1 = _mm_unpackhi_epi8(c.val, z);
2460       Объявляет — __m128i p00 = _mm_unpacklo_epi16(ab0, c0);
2461       Объявляет — __m128i p01 = _mm_unpackhi_epi16(ab0, c0);
2462       Объявляет — __m128i p02 = _mm_unpacklo_epi16(ab1, c1);
2463       Объявляет — __m128i p03 = _mm_unpackhi_epi16(ab1, c1);
2465       Объявляет — __m128i p10 = _mm_unpacklo_epi32(p00, p01);
2466       Объявляет — __m128i p11 = _mm_unpackhi_epi32(p00, p01);
2467       Объявляет — __m128i p12 = _mm_unpacklo_epi32(p02, p03);
2468       Объявляет — __m128i p13 = _mm_unpackhi_epi32(p02, p03);
2470       Объявляет — __m128i p20 = _mm_unpacklo_epi64(p10, p11);
2471       Объявляет — __m128i p21 = _mm_unpackhi_epi64(p10, p11);
2472       Объявляет — __m128i p22 = _mm_unpacklo_epi64(p12, p13);
2473       Объявляет — __m128i p23 = _mm_unpackhi_epi64(p12, p13);
2475       Записывает в p20 значение _mm_slli_si128(p20, 1)
2476       Записывает в p22 значение _mm_slli_si128(p22, 1)
2478       Объявляет — __m128i p30 = _mm_slli_epi64(_mm_unpacklo_epi32(p20, p21), 8);
2479       Объявляет — __m128i p31 = _mm_srli_epi64(_mm_unpackhi_epi32(p20, p21), 8);
2480       Объявляет — __m128i p32 = _mm_slli_epi64(_mm_unpacklo_epi32(p22, p23), 8);
2481       Объявляет — __m128i p33 = _mm_srli_epi64(_mm_unpackhi_epi32(p22, p23), 8);
2483       Объявляет — __m128i p40 = _mm_unpacklo_epi64(p30, p31);
2484       Объявляет — __m128i p41 = _mm_unpackhi_epi64(p30, p31);
2485       Объявляет — __m128i p42 = _mm_unpacklo_epi64(p32, p33);
2486       Объявляет — __m128i p43 = _mm_unpackhi_epi64(p32, p33);
2488       Объявляет — __m128i v0 = _mm_or_si128(_mm_srli_si128(p40, 2), _mm_slli_si128(p41, 10));
2489       Объявляет — __m128i v1 = _mm_or_si128(_mm_srli_si128(p41, 6), _mm_slli_si128(p42, 6));
2490       Объявляет — __m128i v2 = _mm_or_si128(_mm_srli_si128(p42, 10), _mm_slli_si128(p43, 2));
2493 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2495   Вызывает _mm_stream_si128((__m128i*)(ptr), v0)
2496   Вызывает _mm_stream_si128((__m128i*)(ptr + 16), v1)
2497   Вызывает _mm_stream_si128((__m128i*)(ptr + 32), v2)
2499 Иначе
2499   Если ( mode == hal::STORE_ALIGNED )
2501     Вызывает _mm_store_si128((__m128i*)(ptr), v0)
2502     Вызывает _mm_store_si128((__m128i*)(ptr + 16), v1)
2503     Вызывает _mm_store_si128((__m128i*)(ptr + 32), v2)
2505   Иначе
2507     Вызывает _mm_storeu_si128((__m128i*)(ptr), v0)
2508     Вызывает _mm_storeu_si128((__m128i*)(ptr + 16), v1)
2509     Вызывает _mm_storeu_si128((__m128i*)(ptr + 32), v2)
```

<a id="sym-707010"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2513 · function

```
void cv::v_store_interleave(uchar * ptr,const v_uint8x16 & a,const v_uint8x16 & b,const v_uint8x16 & c,const v_uint8x16 & d,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2513–2552

```
2521 Объявляет — __m128i u0 = _mm_unpacklo_epi8(a.val, c.val);
2522 Объявляет — __m128i u1 = _mm_unpackhi_epi8(a.val, c.val);
2523 Объявляет — __m128i u2 = _mm_unpacklo_epi8(b.val, d.val);
2524 Объявляет — __m128i u3 = _mm_unpackhi_epi8(b.val, d.val);
2526 Объявляет — __m128i v0 = _mm_unpacklo_epi8(u0, u2);
2527 Объявляет — __m128i v1 = _mm_unpackhi_epi8(u0, u2);
2528 Объявляет — __m128i v2 = _mm_unpacklo_epi8(u1, u3);
2529 Объявляет — __m128i v3 = _mm_unpackhi_epi8(u1, u3);
2531 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2533   Вызывает _mm_stream_si128((__m128i*)(ptr), v0)
2534   Вызывает _mm_stream_si128((__m128i*)(ptr + 16), v1)
2535   Вызывает _mm_stream_si128((__m128i*)(ptr + 32), v2)
2536   Вызывает _mm_stream_si128((__m128i*)(ptr + 48), v3)
2538 Иначе
2538   Если ( mode == hal::STORE_ALIGNED )
2540     Вызывает _mm_store_si128((__m128i*)(ptr), v0)
2541     Вызывает _mm_store_si128((__m128i*)(ptr + 16), v1)
2542     Вызывает _mm_store_si128((__m128i*)(ptr + 32), v2)
2543     Вызывает _mm_store_si128((__m128i*)(ptr + 48), v3)
2545   Иначе
2547     Вызывает _mm_storeu_si128((__m128i*)(ptr), v0)
2548     Вызывает _mm_storeu_si128((__m128i*)(ptr + 16), v1)
2549     Вызывает _mm_storeu_si128((__m128i*)(ptr + 32), v2)
2550     Вызывает _mm_storeu_si128((__m128i*)(ptr + 48), v3)
```

<a id="sym-707011"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2554 · function

```
void cv::v_store_interleave(ushort * ptr,const v_uint16x8 & a,const v_uint16x8 & b,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2554–2575

```
2557 Объявляет — __m128i v0 = _mm_unpacklo_epi16(a.val, b.val);
2558 Объявляет — __m128i v1 = _mm_unpackhi_epi16(a.val, b.val);
2560 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2562   Вызывает _mm_stream_si128((__m128i*)(ptr), v0)
2563   Вызывает _mm_stream_si128((__m128i*)(ptr + 8), v1)
2565 Иначе
2565   Если ( mode == hal::STORE_ALIGNED )
2567     Вызывает _mm_store_si128((__m128i*)(ptr), v0)
2568     Вызывает _mm_store_si128((__m128i*)(ptr + 8), v1)
2570   Иначе
2572     Вызывает _mm_storeu_si128((__m128i*)(ptr), v0)
2573     Вызывает _mm_storeu_si128((__m128i*)(ptr + 8), v1)
```

<a id="sym-707012"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2577 · function

```
void cv::v_store_interleave(ushort * ptr,const v_uint16x8 & a,const v_uint16x8 & b,const v_uint16x8 & c,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2577–2639

```
2581 Ветка препроцессора — #if CV_SSE4_1
2582   Объявляет — const __m128i sh_a = _mm_setr_epi8(0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15, 4, 5, 10, 11);
2583   Объявляет — const __m128i sh_b = _mm_setr_epi8(10, 11, 0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15, 4, 5);
2584   Объявляет — const __m128i sh_c = _mm_setr_epi8(4, 5, 10, 11, 0, 1, 6, 7, 12, 13, 2, 3, 8, 9, 14, 15);
2585   Объявляет — __m128i a0 = _mm_shuffle_epi8(a.val, sh_a);
2586   Объявляет — __m128i b0 = _mm_shuffle_epi8(b.val, sh_b);
2587   Объявляет — __m128i c0 = _mm_shuffle_epi8(c.val, sh_c);
2589   Объявляет — __m128i v0 = _mm_blend_epi16(_mm_blend_epi16(a0, b0, 0x92), c0, 0x24);
2590   Объявляет — __m128i v1 = _mm_blend_epi16(_mm_blend_epi16(c0, a0, 0x92), b0, 0x24);
2591   Объявляет — __m128i v2 = _mm_blend_epi16(_mm_blend_epi16(b0, c0, 0x92), a0, 0x24);
2592   Ветка препроцессора — #else
2593     Объявляет — __m128i z = _mm_setzero_si128();
2594     Объявляет — __m128i ab0 = _mm_unpacklo_epi16(a.val, b.val);
2595     Объявляет — __m128i ab1 = _mm_unpackhi_epi16(a.val, b.val);
2596     Объявляет — __m128i c0 = _mm_unpacklo_epi16(c.val, z);
2597     Объявляет — __m128i c1 = _mm_unpackhi_epi16(c.val, z);
2599     Объявляет — __m128i p10 = _mm_unpacklo_epi32(ab0, c0);
2600     Объявляет — __m128i p11 = _mm_unpackhi_epi32(ab0, c0);
2601     Объявляет — __m128i p12 = _mm_unpacklo_epi32(ab1, c1);
2602     Объявляет — __m128i p13 = _mm_unpackhi_epi32(ab1, c1);
2604     Объявляет — __m128i p20 = _mm_unpacklo_epi64(p10, p11);
2605     Объявляет — __m128i p21 = _mm_unpackhi_epi64(p10, p11);
2606     Объявляет — __m128i p22 = _mm_unpacklo_epi64(p12, p13);
2607     Объявляет — __m128i p23 = _mm_unpackhi_epi64(p12, p13);
2609     Записывает в p20 значение _mm_slli_si128(p20, 2)
2610     Записывает в p22 значение _mm_slli_si128(p22, 2)
2612     Объявляет — __m128i p30 = _mm_unpacklo_epi64(p20, p21);
2613     Объявляет — __m128i p31 = _mm_unpackhi_epi64(p20, p21);
2614     Объявляет — __m128i p32 = _mm_unpacklo_epi64(p22, p23);
2615     Объявляет — __m128i p33 = _mm_unpackhi_epi64(p22, p23);
2617     Объявляет — __m128i v0 = _mm_or_si128(_mm_srli_si128(p30, 2), _mm_slli_si128(p31, 10));
2618     Объявляет — __m128i v1 = _mm_or_si128(_mm_srli_si128(p31, 6), _mm_slli_si128(p32, 6));
2619     Объявляет — __m128i v2 = _mm_or_si128(_mm_srli_si128(p32, 10), _mm_slli_si128(p33, 2));
2621 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2623   Вызывает _mm_stream_si128((__m128i*)(ptr), v0)
2624   Вызывает _mm_stream_si128((__m128i*)(ptr + 8), v1)
2625   Вызывает _mm_stream_si128((__m128i*)(ptr + 16), v2)
2627 Иначе
2627   Если ( mode == hal::STORE_ALIGNED )
2629     Вызывает _mm_store_si128((__m128i*)(ptr), v0)
2630     Вызывает _mm_store_si128((__m128i*)(ptr + 8), v1)
2631     Вызывает _mm_store_si128((__m128i*)(ptr + 16), v2)
2633   Иначе
2635     Вызывает _mm_storeu_si128((__m128i*)(ptr), v0)
2636     Вызывает _mm_storeu_si128((__m128i*)(ptr + 8), v1)
2637     Вызывает _mm_storeu_si128((__m128i*)(ptr + 16), v2)
```

<a id="sym-707013"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2641 · function

```
void cv::v_store_interleave(ushort * ptr,const v_uint16x8 & a,const v_uint16x8 & b,const v_uint16x8 & c,const v_uint16x8 & d,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2641–2680

```
2649 Объявляет — __m128i u0 = _mm_unpacklo_epi16(a.val, c.val);
2650 Объявляет — __m128i u1 = _mm_unpackhi_epi16(a.val, c.val);
2651 Объявляет — __m128i u2 = _mm_unpacklo_epi16(b.val, d.val);
2652 Объявляет — __m128i u3 = _mm_unpackhi_epi16(b.val, d.val);
2654 Объявляет — __m128i v0 = _mm_unpacklo_epi16(u0, u2);
2655 Объявляет — __m128i v1 = _mm_unpackhi_epi16(u0, u2);
2656 Объявляет — __m128i v2 = _mm_unpacklo_epi16(u1, u3);
2657 Объявляет — __m128i v3 = _mm_unpackhi_epi16(u1, u3);
2659 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2661   Вызывает _mm_stream_si128((__m128i*)(ptr), v0)
2662   Вызывает _mm_stream_si128((__m128i*)(ptr + 8), v1)
2663   Вызывает _mm_stream_si128((__m128i*)(ptr + 16), v2)
2664   Вызывает _mm_stream_si128((__m128i*)(ptr + 24), v3)
2666 Иначе
2666   Если ( mode == hal::STORE_ALIGNED )
2668     Вызывает _mm_store_si128((__m128i*)(ptr), v0)
2669     Вызывает _mm_store_si128((__m128i*)(ptr + 8), v1)
2670     Вызывает _mm_store_si128((__m128i*)(ptr + 16), v2)
2671     Вызывает _mm_store_si128((__m128i*)(ptr + 24), v3)
2673   Иначе
2675     Вызывает _mm_storeu_si128((__m128i*)(ptr), v0)
2676     Вызывает _mm_storeu_si128((__m128i*)(ptr + 8), v1)
2677     Вызывает _mm_storeu_si128((__m128i*)(ptr + 16), v2)
2678     Вызывает _mm_storeu_si128((__m128i*)(ptr + 24), v3)
```

<a id="sym-707014"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2682 · function

```
void cv::v_store_interleave(unsigned * ptr,const v_uint32x4 & a,const v_uint32x4 & b,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2682–2703

```
2685 Объявляет — __m128i v0 = _mm_unpacklo_epi32(a.val, b.val);
2686 Объявляет — __m128i v1 = _mm_unpackhi_epi32(a.val, b.val);
2688 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2690   Вызывает _mm_stream_si128((__m128i*)(ptr), v0)
2691   Вызывает _mm_stream_si128((__m128i*)(ptr + 4), v1)
2693 Иначе
2693   Если ( mode == hal::STORE_ALIGNED )
2695     Вызывает _mm_store_si128((__m128i*)(ptr), v0)
2696     Вызывает _mm_store_si128((__m128i*)(ptr + 4), v1)
2698   Иначе
2700     Вызывает _mm_storeu_si128((__m128i*)(ptr), v0)
2701     Вызывает _mm_storeu_si128((__m128i*)(ptr + 4), v1)
```

<a id="sym-707015"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2705 · function

```
void cv::v_store_interleave(unsigned * ptr,const v_uint32x4 & a,const v_uint32x4 & b,const v_uint32x4 & c,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2705–2733

```
2708 Объявляет — v_uint32x4 z = v_setzero_u32(), u0, u1, u2, u3;
2709 Вызывает v_transpose4x4(a, b, c, z, u0, u1, u2, u3)
2711 Объявляет — __m128i v0 = _mm_or_si128(u0.val, _mm_slli_si128(u1.val, 12));
2712 Объявляет — __m128i v1 = _mm_or_si128(_mm_srli_si128(u1.val, 4), _mm_slli_si128(u2.val, 8));
2713 Объявляет — __m128i v2 = _mm_or_si128(_mm_srli_si128(u2.val, 8), _mm_slli_si128(u3.val, 4));
2715 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2717   Вызывает _mm_stream_si128((__m128i*)(ptr), v0)
2718   Вызывает _mm_stream_si128((__m128i*)(ptr + 4), v1)
2719   Вызывает _mm_stream_si128((__m128i*)(ptr + 8), v2)
2721 Иначе
2721   Если ( mode == hal::STORE_ALIGNED )
2723     Вызывает _mm_store_si128((__m128i*)(ptr), v0)
2724     Вызывает _mm_store_si128((__m128i*)(ptr + 4), v1)
2725     Вызывает _mm_store_si128((__m128i*)(ptr + 8), v2)
2727   Иначе
2729     Вызывает _mm_storeu_si128((__m128i*)(ptr), v0)
2730     Вызывает _mm_storeu_si128((__m128i*)(ptr + 4), v1)
2731     Вызывает _mm_storeu_si128((__m128i*)(ptr + 8), v2)
```

<a id="sym-707016"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2735 · function

```
void cv::v_store_interleave(unsigned * ptr,const v_uint32x4 & a,const v_uint32x4 & b,const v_uint32x4 & c,const v_uint32x4 & d,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2735–2763

```
2739 Объявляет — v_uint32x4 v0, v1, v2, v3;
2740 Вызывает v_transpose4x4(a, b, c, d, v0, v1, v2, v3)
2742 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2744   Вызывает _mm_stream_si128((__m128i*)(ptr), v0.val)
2745   Вызывает _mm_stream_si128((__m128i*)(ptr + 4), v1.val)
2746   Вызывает _mm_stream_si128((__m128i*)(ptr + 8), v2.val)
2747   Вызывает _mm_stream_si128((__m128i*)(ptr + 12), v3.val)
2749 Иначе
2749   Если ( mode == hal::STORE_ALIGNED )
2751     Вызывает _mm_store_si128((__m128i*)(ptr), v0.val)
2752     Вызывает _mm_store_si128((__m128i*)(ptr + 4), v1.val)
2753     Вызывает _mm_store_si128((__m128i*)(ptr + 8), v2.val)
2754     Вызывает _mm_store_si128((__m128i*)(ptr + 12), v3.val)
2756   Иначе
2758     Вызывает _mm_storeu_si128((__m128i*)(ptr), v0.val)
2759     Вызывает _mm_storeu_si128((__m128i*)(ptr + 4), v1.val)
2760     Вызывает _mm_storeu_si128((__m128i*)(ptr + 8), v2.val)
2761     Вызывает _mm_storeu_si128((__m128i*)(ptr + 12), v3.val)
```

<a id="sym-707017"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2766 · function

```
void cv::v_store_interleave(float * ptr,const v_float32x4 & a,const v_float32x4 & b,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2766–2787

```
2769 Объявляет — __m128 v0 = _mm_unpacklo_ps(a.val, b.val);
2770 Объявляет — __m128 v1 = _mm_unpackhi_ps(a.val, b.val);
2772 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2774   Вызывает _mm_stream_ps(ptr, v0)
2775   Вызывает _mm_stream_ps(ptr + 4, v1)
2777 Иначе
2777   Если ( mode == hal::STORE_ALIGNED )
2779     Вызывает _mm_store_ps(ptr, v0)
2780     Вызывает _mm_store_ps(ptr + 4, v1)
2782   Иначе
2784     Вызывает _mm_storeu_ps(ptr, v0)
2785     Вызывает _mm_storeu_ps(ptr + 4, v1)
```

<a id="sym-707018"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2789 · function

```
void cv::v_store_interleave(float * ptr,const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2789–2820

```
2792 Объявляет — __m128 u0 = _mm_shuffle_ps(a.val, b.val, _MM_SHUFFLE(0, 0, 0, 0));
2793 Объявляет — __m128 u1 = _mm_shuffle_ps(c.val, a.val, _MM_SHUFFLE(1, 1, 0, 0));
2794 Объявляет — __m128 v0 = _mm_shuffle_ps(u0, u1, _MM_SHUFFLE(2, 0, 2, 0));
2795 Объявляет — __m128 u2 = _mm_shuffle_ps(b.val, c.val, _MM_SHUFFLE(1, 1, 1, 1));
2796 Объявляет — __m128 u3 = _mm_shuffle_ps(a.val, b.val, _MM_SHUFFLE(2, 2, 2, 2));
2797 Объявляет — __m128 v1 = _mm_shuffle_ps(u2, u3, _MM_SHUFFLE(2, 0, 2, 0));
2798 Объявляет — __m128 u4 = _mm_shuffle_ps(c.val, a.val, _MM_SHUFFLE(3, 3, 2, 2));
2799 Объявляет — __m128 u5 = _mm_shuffle_ps(b.val, c.val, _MM_SHUFFLE(3, 3, 3, 3));
2800 Объявляет — __m128 v2 = _mm_shuffle_ps(u4, u5, _MM_SHUFFLE(2, 0, 2, 0));
2802 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2804   Вызывает _mm_stream_ps(ptr, v0)
2805   Вызывает _mm_stream_ps(ptr + 4, v1)
2806   Вызывает _mm_stream_ps(ptr + 8, v2)
2808 Иначе
2808   Если ( mode == hal::STORE_ALIGNED )
2810     Вызывает _mm_store_ps(ptr, v0)
2811     Вызывает _mm_store_ps(ptr + 4, v1)
2812     Вызывает _mm_store_ps(ptr + 8, v2)
2814   Иначе
2816     Вызывает _mm_storeu_ps(ptr, v0)
2817     Вызывает _mm_storeu_ps(ptr + 4, v1)
2818     Вызывает _mm_storeu_ps(ptr + 8, v2)
```

<a id="sym-707019"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2822 · function

```
void cv::v_store_interleave(float * ptr,const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c,const v_float32x4 & d,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2822–2856

```
2826 Объявляет — __m128 u0 = _mm_unpacklo_ps(a.val, c.val);
2827 Объявляет — __m128 u1 = _mm_unpacklo_ps(b.val, d.val);
2828 Объявляет — __m128 u2 = _mm_unpackhi_ps(a.val, c.val);
2829 Объявляет — __m128 u3 = _mm_unpackhi_ps(b.val, d.val);
2830 Объявляет — __m128 v0 = _mm_unpacklo_ps(u0, u1);
2831 Объявляет — __m128 v2 = _mm_unpacklo_ps(u2, u3);
2832 Объявляет — __m128 v1 = _mm_unpackhi_ps(u0, u1);
2833 Объявляет — __m128 v3 = _mm_unpackhi_ps(u2, u3);
2835 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2837   Вызывает _mm_stream_ps(ptr, v0)
2838   Вызывает _mm_stream_ps(ptr + 4, v1)
2839   Вызывает _mm_stream_ps(ptr + 8, v2)
2840   Вызывает _mm_stream_ps(ptr + 12, v3)
2842 Иначе
2842   Если ( mode == hal::STORE_ALIGNED )
2844     Вызывает _mm_store_ps(ptr, v0)
2845     Вызывает _mm_store_ps(ptr + 4, v1)
2846     Вызывает _mm_store_ps(ptr + 8, v2)
2847     Вызывает _mm_store_ps(ptr + 12, v3)
2849   Иначе
2851     Вызывает _mm_storeu_ps(ptr, v0)
2852     Вызывает _mm_storeu_ps(ptr + 4, v1)
2853     Вызывает _mm_storeu_ps(ptr + 8, v2)
2854     Вызывает _mm_storeu_ps(ptr + 12, v3)
```

<a id="sym-707020"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2858 · function

```
void cv::v_store_interleave(uint64 * ptr,const v_uint64x2 & a,const v_uint64x2 & b,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2858–2879

```
2861 Объявляет — __m128i v0 = _mm_unpacklo_epi64(a.val, b.val);
2862 Объявляет — __m128i v1 = _mm_unpackhi_epi64(a.val, b.val);
2864 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2866   Вызывает _mm_stream_si128((__m128i*)(ptr), v0)
2867   Вызывает _mm_stream_si128((__m128i*)(ptr + 2), v1)
2869 Иначе
2869   Если ( mode == hal::STORE_ALIGNED )
2871     Вызывает _mm_store_si128((__m128i*)(ptr), v0)
2872     Вызывает _mm_store_si128((__m128i*)(ptr + 2), v1)
2874   Иначе
2876     Вызывает _mm_storeu_si128((__m128i*)(ptr), v0)
2877     Вызывает _mm_storeu_si128((__m128i*)(ptr + 2), v1)
```

<a id="sym-707021"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2881 · function

```
void cv::v_store_interleave(uint64 * ptr,const v_uint64x2 & a,const v_uint64x2 & b,const v_uint64x2 & c,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2881–2906

```
2884 Объявляет — __m128i v0 = _mm_unpacklo_epi64(a.val, b.val);
2885 Объявляет — __m128i v1 = _mm_unpacklo_epi64(c.val, _mm_unpackhi_epi64(a.val, a.val));
2886 Объявляет — __m128i v2 = _mm_unpackhi_epi64(b.val, c.val);
2888 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2890   Вызывает _mm_stream_si128((__m128i*)(ptr), v0)
2891   Вызывает _mm_stream_si128((__m128i*)(ptr + 2), v1)
2892   Вызывает _mm_stream_si128((__m128i*)(ptr + 4), v2)
2894 Иначе
2894   Если ( mode == hal::STORE_ALIGNED )
2896     Вызывает _mm_store_si128((__m128i*)(ptr), v0)
2897     Вызывает _mm_store_si128((__m128i*)(ptr + 2), v1)
2898     Вызывает _mm_store_si128((__m128i*)(ptr + 4), v2)
2900   Иначе
2902     Вызывает _mm_storeu_si128((__m128i*)(ptr), v0)
2903     Вызывает _mm_storeu_si128((__m128i*)(ptr + 2), v1)
2904     Вызывает _mm_storeu_si128((__m128i*)(ptr + 4), v2)
```

<a id="sym-707022"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2908 · function

```
void cv::v_store_interleave(uint64 * ptr,const v_uint64x2 & a,const v_uint64x2 & b,const v_uint64x2 & c,const v_uint64x2 & d,hal::StoreMode mode=hal::STORE_UNALIGNED)
```

AST · строки 2908–2938

```
2912 Объявляет — __m128i v0 = _mm_unpacklo_epi64(a.val, b.val);
2913 Объявляет — __m128i v1 = _mm_unpacklo_epi64(c.val, d.val);
2914 Объявляет — __m128i v2 = _mm_unpackhi_epi64(a.val, b.val);
2915 Объявляет — __m128i v3 = _mm_unpackhi_epi64(c.val, d.val);
2917 Если ( mode == hal::STORE_ALIGNED_NOCACHE )
2919   Вызывает _mm_stream_si128((__m128i*)(ptr), v0)
2920   Вызывает _mm_stream_si128((__m128i*)(ptr + 2), v1)
2921   Вызывает _mm_stream_si128((__m128i*)(ptr + 4), v2)
2922   Вызывает _mm_stream_si128((__m128i*)(ptr + 6), v3)
2924 Иначе
2924   Если ( mode == hal::STORE_ALIGNED )
2926     Вызывает _mm_store_si128((__m128i*)(ptr), v0)
2927     Вызывает _mm_store_si128((__m128i*)(ptr + 2), v1)
2928     Вызывает _mm_store_si128((__m128i*)(ptr + 4), v2)
2929     Вызывает _mm_store_si128((__m128i*)(ptr + 6), v3)
2931   Иначе
2933     Вызывает _mm_storeu_si128((__m128i*)(ptr), v0)
2934     Вызывает _mm_storeu_si128((__m128i*)(ptr + 2), v1)
2935     Вызывает _mm_storeu_si128((__m128i*)(ptr + 4), v2)
2936     Вызывает _mm_storeu_si128((__m128i*)(ptr + 6), v3)
```

<a id="sym-707023"></a>

## cv::OPENCV_HAL_IMPL_SSE_LOADSTORE_INTERLEAVE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 2991 · function

```
cv::OPENCV_HAL_IMPL_SSE_LOADSTORE_INTERLEAVE(v_int8x16,schar,s8,v_uint8x16,uchar,u8)
```

Границы Ctags · строки 2991–3000

```
2999 Возвращает v_float32x4(_mm_cvtepi32_ps(a.val))
```

<a id="sym-707024"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3002 · function

```
v_float32x4 cv::v_cvt_f32(const v_float64x2 & a)
```

AST · строки 3002–3005

```
3004 Возвращает v_float32x4(_mm_cvtpd_ps(a.val))
```

<a id="sym-707025"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3007 · function

```
v_float32x4 cv::v_cvt_f32(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 3007–3010

```
3009 Возвращает v_float32x4(_mm_movelh_ps(_mm_cvtpd_ps(a.val), _mm_cvtpd_ps(b.val)))
```

<a id="sym-707026"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3012 · function

```
v_float64x2 cv::v_cvt_f64(const v_int32x4 & a)
```

AST · строки 3012–3015

```
3014 Возвращает v_float64x2(_mm_cvtepi32_pd(a.val))
```

<a id="sym-707027"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3017 · function

```
v_float64x2 cv::v_cvt_f64_high(const v_int32x4 & a)
```

AST · строки 3017–3020

```
3019 Возвращает v_float64x2(_mm_cvtepi32_pd(_mm_srli_si128(a.val,8)))
```

<a id="sym-707028"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3022 · function

```
v_float64x2 cv::v_cvt_f64(const v_float32x4 & a)
```

AST · строки 3022–3025

```
3024 Возвращает v_float64x2(_mm_cvtps_pd(a.val))
```

<a id="sym-707029"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3027 · function

```
v_float64x2 cv::v_cvt_f64_high(const v_float32x4 & a)
```

AST · строки 3027–3030

```
3029 Возвращает v_float64x2(_mm_cvtps_pd(_mm_movehl_ps(a.val, a.val)))
```

<a id="sym-707030"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3033 · function

```
v_float64x2 cv::v_cvt_f64(const v_int64x2 & v)
```

AST · строки 3033–3056

```
3036 Объявляет — __m128i magic_i_hi32 = _mm_set1_epi64x(0x4530000080000000);
3037 Объявляет — __m128i magic_i_all = _mm_set1_epi64x(0x4530000080100000);
3038 Объявляет — __m128d magic_d_all = _mm_castsi128_pd(magic_i_all);
3040 Ветка препроцессора — #if CV_SSE4_1
3041   Объявляет — __m128i magic_i_lo = _mm_set1_epi64x(0x4330000000000000);
3042   Объявляет — __m128i v_lo = _mm_blend_epi16(v.val, magic_i_lo, 0xcc);
3043   Ветка препроцессора — #else
3044     Объявляет — __m128i magic_i_lo = _mm_set1_epi32(0x43300000);
3045     Объявляет — __m128i v_lo = _mm_unpacklo_epi32(_mm_shuffle_epi32(v.val, _MM_SHUFFLE(0, 0, 2, 0)), magic_i_lo);
3048 Объявляет — __m128i v_hi = _mm_srli_epi64(v.val, 32);
3050 Записывает в v_hi значение _mm_xor_si128(v_hi, magic_i_hi32)
3052 Объявляет — __m128d v_hi_dbl = _mm_sub_pd(_mm_castsi128_pd(v_hi), magic_d_all);
3054 Объявляет — __m128d result = _mm_add_pd(v_hi_dbl, _mm_castsi128_pd(v_lo));
3055 Возвращает v_float64x2(result)
```

<a id="sym-707031"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3060 · function

```
v_int8x16 cv::v_lut(const schar * tab,const int * idx)
```

AST · строки 3060–3071

```
3062 Ветка препроцессора — #if defined(_MSC_VER)
3063   Возвращает v_int8x16(_mm_setr_epi8(tab[idx[0]], tab[idx[1]], tab[idx[ 2]], tab[idx[ 3]], tab[idx[ 4]], tab[idx[ 5]], tab[idx[ 6]], tab[idx[ 7]], tab[idx[8]], tab[idx[9]], tab[idx[10]], tab[idx[11]], tab[idx[12]], tab[idx[13]], tab[idx[14]], tab[idx[15]]))
3065   Ветка препроцессора — #else
3066     Возвращает v_int8x16(_mm_setr_epi64( _mm_setr_pi8(tab[idx[0]], tab[idx[1]], tab[idx[ 2]], tab[idx[ 3]], tab[idx[ 4]], tab[idx[ 5]], tab[idx[ 6]], tab[idx[ 7]]), _mm_setr_pi8(tab[idx[8]], tab[idx[9]], tab[idx[10]], tab[idx[11]], tab[idx[12]], tab[idx[13]], tab[idx[14]], tab[idx[15]]) ))
```

<a id="sym-707032"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3072 · function

```
v_int8x16 cv::v_lut_pairs(const schar * tab,const int * idx)
```

AST · строки 3072–3083

```
3074 Ветка препроцессора — #if defined(_MSC_VER)
3075   Возвращает v_int8x16(_mm_setr_epi16(*(const short*)(tab + idx[0]), *(const short*)(tab + idx[1]), *(const short*)(tab + idx[2]), *(const short*)(tab + idx[3]), *(const short*)(tab + idx[4]), *(const short*)(tab + idx[5]), *(const short*)(tab + idx[6]), *(const short*)(tab + idx[7])))
3077   Ветка препроцессора — #else
3078     Возвращает v_int8x16(_mm_setr_epi64( _mm_setr_pi16(*(const short*)(tab + idx[0]), *(const short*)(tab + idx[1]), *(const short*)(tab + idx[2]), *(const short*)(tab + idx[3])), _mm_setr_pi16(*(const short*)(tab + idx[4]), *(const short*)(tab + idx[5]), *(const short*)(tab + idx[6]), *(const short*)(tab + idx[7])) ))
```

<a id="sym-707033"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3084 · function

```
v_int8x16 cv::v_lut_quads(const schar * tab,const int * idx)
```

AST · строки 3084–3095

```
3086 Ветка препроцессора — #if defined(_MSC_VER)
3087   Возвращает v_int8x16(_mm_setr_epi32(*(const int*)(tab + idx[0]), *(const int*)(tab + idx[1]), *(const int*)(tab + idx[2]), *(const int*)(tab + idx[3])))
3089   Ветка препроцессора — #else
3090     Возвращает v_int8x16(_mm_setr_epi64( _mm_setr_pi32(*(const int*)(tab + idx[0]), *(const int*)(tab + idx[1])), _mm_setr_pi32(*(const int*)(tab + idx[2]), *(const int*)(tab + idx[3])) ))
```

<a id="sym-707034"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3096 · function

```
v_uint8x16 cv::v_lut(const uchar * tab,const int * idx)
```

AST · строки 3096–3096

```
3096 Возвращает v_reinterpret_as_u8(v_lut((const schar *)tab, idx))
```

<a id="sym-707035"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3097 · function

```
v_uint8x16 cv::v_lut_pairs(const uchar * tab,const int * idx)
```

AST · строки 3097–3097

```
3097 Возвращает v_reinterpret_as_u8(v_lut_pairs((const schar *)tab, idx))
```

<a id="sym-707036"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3098 · function

```
v_uint8x16 cv::v_lut_quads(const uchar * tab,const int * idx)
```

AST · строки 3098–3098

```
3098 Возвращает v_reinterpret_as_u8(v_lut_quads((const schar *)tab, idx))
```

<a id="sym-707037"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3100 · function

```
v_int16x8 cv::v_lut(const short * tab,const int * idx)
```

AST · строки 3100–3111

```
3102 Ветка препроцессора — #if defined(_MSC_VER)
3103   Возвращает v_int16x8(_mm_setr_epi16(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]], tab[idx[4]], tab[idx[5]], tab[idx[6]], tab[idx[7]]))
3105   Ветка препроцессора — #else
3106     Возвращает v_int16x8(_mm_setr_epi64( _mm_setr_pi16(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]]), _mm_setr_pi16(tab[idx[4]], tab[idx[5]], tab[idx[6]], tab[idx[7]]) ))
```

<a id="sym-707038"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3112 · function

```
v_int16x8 cv::v_lut_pairs(const short * tab,const int * idx)
```

AST · строки 3112–3123

```
3114 Ветка препроцессора — #if defined(_MSC_VER)
3115   Возвращает v_int16x8(_mm_setr_epi32(*(const int*)(tab + idx[0]), *(const int*)(tab + idx[1]), *(const int*)(tab + idx[2]), *(const int*)(tab + idx[3])))
3117   Ветка препроцессора — #else
3118     Возвращает v_int16x8(_mm_setr_epi64( _mm_setr_pi32(*(const int*)(tab + idx[0]), *(const int*)(tab + idx[1])), _mm_setr_pi32(*(const int*)(tab + idx[2]), *(const int*)(tab + idx[3])) ))
```

<a id="sym-707039"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3124 · function

```
v_int16x8 cv::v_lut_quads(const short * tab,const int * idx)
```

AST · строки 3124–3127

```
3126 Возвращает v_int16x8(_mm_set_epi64x(*(const int64_t*)(tab + idx[1]), *(const int64_t*)(tab + idx[0])))
```

<a id="sym-707040"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3128 · function

```
v_uint16x8 cv::v_lut(const ushort * tab,const int * idx)
```

AST · строки 3128–3128

```
3128 Возвращает v_reinterpret_as_u16(v_lut((const short *)tab, idx))
```

<a id="sym-707041"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3129 · function

```
v_uint16x8 cv::v_lut_pairs(const ushort * tab,const int * idx)
```

AST · строки 3129–3129

```
3129 Возвращает v_reinterpret_as_u16(v_lut_pairs((const short *)tab, idx))
```

<a id="sym-707042"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3130 · function

```
v_uint16x8 cv::v_lut_quads(const ushort * tab,const int * idx)
```

AST · строки 3130–3130

```
3130 Возвращает v_reinterpret_as_u16(v_lut_quads((const short *)tab, idx))
```

<a id="sym-707043"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3132 · function

```
v_int32x4 cv::v_lut(const int * tab,const int * idx)
```

AST · строки 3132–3143

```
3134 Ветка препроцессора — #if defined(_MSC_VER)
3135   Возвращает v_int32x4(_mm_setr_epi32(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]]))
3137   Ветка препроцессора — #else
3138     Возвращает v_int32x4(_mm_setr_epi64( _mm_setr_pi32(tab[idx[0]], tab[idx[1]]), _mm_setr_pi32(tab[idx[2]], tab[idx[3]]) ))
```

<a id="sym-707044"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3144 · function

```
v_int32x4 cv::v_lut_pairs(const int * tab,const int * idx)
```

AST · строки 3144–3147

```
3146 Возвращает v_int32x4(_mm_set_epi64x(*(const int64_t*)(tab + idx[1]), *(const int64_t*)(tab + idx[0])))
```

<a id="sym-707045"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3148 · function

```
v_int32x4 cv::v_lut_quads(const int * tab,const int * idx)
```

AST · строки 3148–3151

```
3150 Возвращает v_int32x4(_mm_loadu_si128((const __m128i*)(tab + idx[0])))
```

<a id="sym-707046"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3152 · function

```
v_uint32x4 cv::v_lut(const unsigned * tab,const int * idx)
```

AST · строки 3152–3152

```
3152 Возвращает v_reinterpret_as_u32(v_lut((const int *)tab, idx))
```

<a id="sym-707047"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3153 · function

```
v_uint32x4 cv::v_lut_pairs(const unsigned * tab,const int * idx)
```

AST · строки 3153–3153

```
3153 Возвращает v_reinterpret_as_u32(v_lut_pairs((const int *)tab, idx))
```

<a id="sym-707048"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3154 · function

```
v_uint32x4 cv::v_lut_quads(const unsigned * tab,const int * idx)
```

AST · строки 3154–3154

```
3154 Возвращает v_reinterpret_as_u32(v_lut_quads((const int *)tab, idx))
```

<a id="sym-707049"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3156 · function

```
v_int64x2 cv::v_lut(const int64_t * tab,const int * idx)
```

AST · строки 3156–3159

```
3158 Возвращает v_int64x2(_mm_set_epi64x(tab[idx[1]], tab[idx[0]]))
```

<a id="sym-707050"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3160 · function

```
v_int64x2 cv::v_lut_pairs(const int64_t * tab,const int * idx)
```

AST · строки 3160–3163

```
3162 Возвращает v_int64x2(_mm_loadu_si128((const __m128i*)(tab + idx[0])))
```

<a id="sym-707051"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3164 · function

```
v_uint64x2 cv::v_lut(const uint64_t * tab,const int * idx)
```

AST · строки 3164–3164

```
3164 Возвращает v_reinterpret_as_u64(v_lut((const int64_t *)tab, idx))
```

<a id="sym-707052"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3165 · function

```
v_uint64x2 cv::v_lut_pairs(const uint64_t * tab,const int * idx)
```

AST · строки 3165–3165

```
3165 Возвращает v_reinterpret_as_u64(v_lut_pairs((const int64_t *)tab, idx))
```

<a id="sym-707053"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3167 · function

```
v_float32x4 cv::v_lut(const float * tab,const int * idx)
```

AST · строки 3167–3170

```
3169 Возвращает v_float32x4(_mm_setr_ps(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]]))
```

<a id="sym-707054"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3171 · function

```
v_float32x4 cv::v_lut_pairs(const float * tab,const int * idx)
```

AST · строки 3171–3171

```
3171 Возвращает v_reinterpret_as_f32(v_lut_pairs((const int *)tab, idx))
```

<a id="sym-707055"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3172 · function

```
v_float32x4 cv::v_lut_quads(const float * tab,const int * idx)
```

AST · строки 3172–3172

```
3172 Возвращает v_reinterpret_as_f32(v_lut_quads((const int *)tab, idx))
```

<a id="sym-707056"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3174 · function

```
v_float64x2 cv::v_lut(const double * tab,const int * idx)
```

AST · строки 3174–3177

```
3176 Возвращает v_float64x2(_mm_setr_pd(tab[idx[0]], tab[idx[1]]))
```

<a id="sym-707057"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3178 · function

```
v_float64x2 cv::v_lut_pairs(const double * tab,const int * idx)
```

AST · строки 3178–3178

```
3178 Возвращает v_float64x2(_mm_castsi128_pd(_mm_loadu_si128((const __m128i*)(tab + idx[0]))))
```

<a id="sym-707058"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3180 · function

```
v_int32x4 cv::v_lut(const int * tab,const v_int32x4 & idxvec)
```

AST с фрагментами · строки 3180–3185

```
3182 Объявляет — int CV_DECL_ALIGNED(32)
3182 Операция — idx[4]
3183 Вызывает v_store_aligned(idx, idxvec)
3184 Возвращает v_int32x4(_mm_setr_epi32(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]]))
```

<a id="sym-707059"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3187 · function

```
v_uint32x4 cv::v_lut(const unsigned * tab,const v_int32x4 & idxvec)
```

AST · строки 3187–3190

```
3189 Возвращает v_reinterpret_as_u32(v_lut((const int *)tab, idxvec))
```

<a id="sym-707060"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3192 · function

```
v_float32x4 cv::v_lut(const float * tab,const v_int32x4 & idxvec)
```

AST с фрагментами · строки 3192–3197

```
3194 Объявляет — int CV_DECL_ALIGNED(32)
3194 Операция — idx[4]
3195 Вызывает v_store_aligned(idx, idxvec)
3196 Возвращает v_float32x4(_mm_setr_ps(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]]))
```

<a id="sym-707061"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3199 · function

```
v_float64x2 cv::v_lut(const double * tab,const v_int32x4 & idxvec)
```

AST · строки 3199–3204

```
3201 Объявляет — int idx[2];
3202 Вызывает v_store_low(idx, idxvec)
3203 Возвращает v_float64x2(_mm_setr_pd(tab[idx[0]], tab[idx[1]]))
```

<a id="sym-707062"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3212 · function

```
void cv::v_lut_deinterleave(const float * tab,const v_int32x4 & idxvec,v_float32x4 & x,v_float32x4 & y)
```

AST с фрагментами · строки 3212–3225

```
3214 Объявляет — int CV_DECL_ALIGNED(32)
3214 Операция — idx[4]
3215 Вызывает v_store_aligned(idx, idxvec)
3216 Объявляет — __m128 z = _mm_setzero_ps();
3217 Объявляет — __m128 xy01 = _mm_loadl_pi(z, (__m64*)(tab + idx[0]));
3218 Объявляет — __m128 xy23 = _mm_loadl_pi(z, (__m64*)(tab + idx[2]));
3219 Записывает в xy01 значение _mm_loadh_pi(xy01, (__m64*)(tab + idx[1]))
3220 Записывает в xy23 значение _mm_loadh_pi(xy23, (__m64*)(tab + idx[3]))
3221 Объявляет — __m128 xxyy02 = _mm_unpacklo_ps(xy01, xy23);
3222 Объявляет — __m128 xxyy13 = _mm_unpackhi_ps(xy01, xy23);
3223 Записывает в x значение v_float32x4(_mm_unpacklo_ps(xxyy02, xxyy13))
3224 Записывает в y значение v_float32x4(_mm_unpackhi_ps(xxyy02, xxyy13))
```

<a id="sym-707063"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3227 · function

```
void cv::v_lut_deinterleave(const double * tab,const v_int32x4 & idxvec,v_float64x2 & x,v_float64x2 & y)
```

AST · строки 3227–3235

```
3229 Объявляет — int idx[2];
3230 Вызывает v_store_low(idx, idxvec)
3231 Объявляет — __m128d xy0 = _mm_loadu_pd(tab + idx[0]);
3232 Объявляет — __m128d xy1 = _mm_loadu_pd(tab + idx[1]);
3233 Записывает в x значение v_float64x2(_mm_unpacklo_pd(xy0, xy1))
3234 Записывает в y значение v_float64x2(_mm_unpackhi_pd(xy0, xy1))
```

<a id="sym-707064"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3237 · function

```
v_int8x16 cv::v_interleave_pairs(const v_int8x16 & vec)
```

AST · строки 3237–3247

```
3239 Ветка препроцессора — #if CV_SSSE3
3240   Возвращает v_int8x16(_mm_shuffle_epi8(vec.val, _mm_set_epi64x(0x0f0d0e0c0b090a08, 0x0705060403010200)))
3241   Ветка препроцессора — #else
3242     Объявляет — __m128i a = _mm_shufflelo_epi16(vec.val, _MM_SHUFFLE(3, 1, 2, 0));
3243     Записывает в a значение _mm_shufflehi_epi16(a, _MM_SHUFFLE(3, 1, 2, 0))
3244     Записывает в a значение _mm_shuffle_epi32(a, _MM_SHUFFLE(3, 1, 2, 0))
3245     Возвращает v_int8x16(_mm_unpacklo_epi8(a, _mm_unpackhi_epi64(a, a)))
```

<a id="sym-707065"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3248 · function

```
v_uint8x16 cv::v_interleave_pairs(const v_uint8x16 & vec)
```

AST · строки 3248–3248

```
3248 Возвращает v_reinterpret_as_u8(v_interleave_pairs(v_reinterpret_as_s8(vec)))
```

<a id="sym-707066"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3249 · function

```
v_int8x16 cv::v_interleave_quads(const v_int8x16 & vec)
```

AST · строки 3249–3257

```
3251 Ветка препроцессора — #if CV_SSSE3
3252   Возвращает v_int8x16(_mm_shuffle_epi8(vec.val, _mm_set_epi64x(0x0f0b0e0a0d090c08, 0x0703060205010400)))
3253   Ветка препроцессора — #else
3254     Объявляет — __m128i a = _mm_shuffle_epi32(vec.val, _MM_SHUFFLE(3, 1, 2, 0));
3255     Возвращает v_int8x16(_mm_unpacklo_epi8(a, _mm_unpackhi_epi64(a, a)))
```

<a id="sym-707067"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3258 · function

```
v_uint8x16 cv::v_interleave_quads(const v_uint8x16 & vec)
```

AST · строки 3258–3258

```
3258 Возвращает v_reinterpret_as_u8(v_interleave_quads(v_reinterpret_as_s8(vec)))
```

<a id="sym-707068"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3260 · function

```
v_int16x8 cv::v_interleave_pairs(const v_int16x8 & vec)
```

AST · строки 3260–3268

```
3262 Ветка препроцессора — #if CV_SSSE3
3263   Возвращает v_int16x8(_mm_shuffle_epi8(vec.val, _mm_set_epi64x(0x0f0e0b0a0d0c0908, 0x0706030205040100)))
3264   Ветка препроцессора — #else
3265     Объявляет — __m128i a = _mm_shufflelo_epi16(vec.val, _MM_SHUFFLE(3, 1, 2, 0));
3266     Возвращает v_int16x8(_mm_shufflehi_epi16(a, _MM_SHUFFLE(3, 1, 2, 0)))
```

<a id="sym-707069"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3269 · function

```
v_uint16x8 cv::v_interleave_pairs(const v_uint16x8 & vec)
```

AST · строки 3269–3269

```
3269 Возвращает v_reinterpret_as_u16(v_interleave_pairs(v_reinterpret_as_s16(vec)))
```

<a id="sym-707070"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3270 · function

```
v_int16x8 cv::v_interleave_quads(const v_int16x8 & vec)
```

AST · строки 3270–3277

```
3272 Ветка препроцессора — #if CV_SSSE3
3273   Возвращает v_int16x8(_mm_shuffle_epi8(vec.val, _mm_set_epi64x(0x0f0e07060d0c0504, 0x0b0a030209080100)))
3274   Ветка препроцессора — #else
3275     Возвращает v_int16x8(_mm_unpacklo_epi16(vec.val, _mm_unpackhi_epi64(vec.val, vec.val)))
```

<a id="sym-707071"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3278 · function

```
v_uint16x8 cv::v_interleave_quads(const v_uint16x8 & vec)
```

AST · строки 3278–3278

```
3278 Возвращает v_reinterpret_as_u16(v_interleave_quads(v_reinterpret_as_s16(vec)))
```

<a id="sym-707072"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3280 · function

```
v_int32x4 cv::v_interleave_pairs(const v_int32x4 & vec)
```

AST · строки 3280–3283

```
3282 Возвращает v_int32x4(_mm_shuffle_epi32(vec.val, _MM_SHUFFLE(3, 1, 2, 0)))
```

<a id="sym-707073"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3284 · function

```
v_uint32x4 cv::v_interleave_pairs(const v_uint32x4 & vec)
```

AST · строки 3284–3284

```
3284 Возвращает v_reinterpret_as_u32(v_interleave_pairs(v_reinterpret_as_s32(vec)))
```

<a id="sym-707074"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3285 · function

```
v_float32x4 cv::v_interleave_pairs(const v_float32x4 & vec)
```

AST · строки 3285–3285

```
3285 Возвращает v_reinterpret_as_f32(v_interleave_pairs(v_reinterpret_as_s32(vec)))
```

<a id="sym-707075"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3287 · function

```
v_int8x16 cv::v_pack_triplets(const v_int8x16 & vec)
```

AST · строки 3287–3296

```
3289 Ветка препроцессора — #if CV_SSSE3
3290   Возвращает v_int8x16(_mm_shuffle_epi8(vec.val, _mm_set_epi64x(0xffffff0f0e0d0c0a, 0x0908060504020100)))
3291   Ветка препроцессора — #else
3292     Объявляет — __m128i mask = _mm_set1_epi64x(0x00000000FFFFFFFF);
3293     Объявляет — __m128i a = _mm_srli_si128(_mm_or_si128(_mm_andnot_si128(mask, vec.val), _mm_and_si128(mask, _mm_sll_epi32(vec.val, _mm_set_epi64x(0, 8)))), 1);
3294     Возвращает v_int8x16(_mm_srli_si128(_mm_shufflelo_epi16(a, _MM_SHUFFLE(2, 1, 0, 3)), 2))
```

<a id="sym-707076"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3297 · function

```
v_uint8x16 cv::v_pack_triplets(const v_uint8x16 & vec)
```

AST · строки 3297–3297

```
3297 Возвращает v_reinterpret_as_u8(v_pack_triplets(v_reinterpret_as_s8(vec)))
```

<a id="sym-707077"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3299 · function

```
v_int16x8 cv::v_pack_triplets(const v_int16x8 & vec)
```

AST · строки 3299–3306

```
3301 Ветка препроцессора — #if CV_SSSE3
3302   Возвращает v_int16x8(_mm_shuffle_epi8(vec.val, _mm_set_epi64x(0xffff0f0e0d0c0b0a, 0x0908050403020100)))
3303   Ветка препроцессора — #else
3304     Возвращает v_int16x8(_mm_srli_si128(_mm_shufflelo_epi16(vec.val, _MM_SHUFFLE(2, 1, 0, 3)), 2))
```

<a id="sym-707078"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3307 · function

```
v_uint16x8 cv::v_pack_triplets(const v_uint16x8 & vec)
```

AST · строки 3307–3307

```
3307 Возвращает v_reinterpret_as_u16(v_pack_triplets(v_reinterpret_as_s16(vec)))
```

<a id="sym-707079"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3309 · function

```
v_int32x4 cv::v_pack_triplets(const v_int32x4 & vec)
```

AST · строки 3309–3309

```
3309 Возвращает vec
```

<a id="sym-707080"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3310 · function

```
v_uint32x4 cv::v_pack_triplets(const v_uint32x4 & vec)
```

AST · строки 3310–3310

```
3310 Возвращает vec
```

<a id="sym-707081"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3311 · function

```
v_float32x4 cv::v_pack_triplets(const v_float32x4 & vec)
```

AST · строки 3311–3311

```
3311 Возвращает vec
```

<a id="sym-707082"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3314 · function

```
uchar cv::v_extract_n(const v_uint8x16 & v)
```

AST · строки 3314–3321

```
3316 Ветка препроцессора — #if CV_SSE4_1
3317   Возвращает (uchar)_mm_extract_epi8(v.val, i)
3318   Ветка препроцессора — #else
3319     Возвращает v_rotate_right<i>(v).get0()
```

<a id="sym-707083"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3324 · function

```
schar cv::v_extract_n(const v_int8x16 & v)
```

AST · строки 3324–3327

```
3326 Возвращает (schar)v_extract_n<i>(v_reinterpret_as_u8(v))
```

<a id="sym-707084"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3330 · function

```
ushort cv::v_extract_n(const v_uint16x8 & v)
```

AST · строки 3330–3333

```
3332 Возвращает (ushort)_mm_extract_epi16(v.val, i)
```

<a id="sym-707085"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3336 · function

```
short cv::v_extract_n(const v_int16x8 & v)
```

AST · строки 3336–3339

```
3338 Возвращает (short)v_extract_n<i>(v_reinterpret_as_u16(v))
```

<a id="sym-707086"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3342 · function

```
uint cv::v_extract_n(const v_uint32x4 & v)
```

AST · строки 3342–3349

```
3344 Ветка препроцессора — #if CV_SSE4_1
3345   Возвращает (uint)_mm_extract_epi32(v.val, i)
3346   Ветка препроцессора — #else
3347     Возвращает v_rotate_right<i>(v).get0()
```

<a id="sym-707087"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3352 · function

```
int cv::v_extract_n(const v_int32x4 & v)
```

AST · строки 3352–3355

```
3354 Возвращает (int)v_extract_n<i>(v_reinterpret_as_u32(v))
```

<a id="sym-707088"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3358 · function

```
uint64 cv::v_extract_n(const v_uint64x2 & v)
```

AST · строки 3358–3365

```
3360 Ветка препроцессора — #ifdef CV__SIMD_NATIVE_mm_extract_epi64
3361   Возвращает (uint64)_v128_extract_epi64<i>(v.val)
3362   Ветка препроцессора — #else
3363     Возвращает v_rotate_right<i>(v).get0()
```

<a id="sym-707089"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3368 · function

```
int64 cv::v_extract_n(const v_int64x2 & v)
```

AST · строки 3368–3371

```
3370 Возвращает (int64)v_extract_n<i>(v_reinterpret_as_u64(v))
```

<a id="sym-707090"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3374 · function

```
float cv::v_extract_n(const v_float32x4 & v)
```

AST · строки 3374–3379

```
3376 Объявляет — union { uint iv; float fv; } d;
3377 Записывает в d.iv значение v_extract_n<i>(v_reinterpret_as_u32(v))
3378 Возвращает d.fv
```

<a id="sym-707091"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3382 · function

```
double cv::v_extract_n(const v_float64x2 & v)
```

AST · строки 3382–3387

```
3384 Объявляет — union { uint64 iv; double dv; } d;
3385 Записывает в d.iv значение v_extract_n<i>(v_reinterpret_as_u64(v))
3386 Возвращает d.dv
```

<a id="sym-707092"></a>

## cv::v_broadcast_element

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3390 · function

```
v_int32x4 cv::v_broadcast_element(const v_int32x4 & v)
```

AST · строки 3390–3393

```
3392 Возвращает v_int32x4(_mm_shuffle_epi32(v.val, _MM_SHUFFLE(i,i,i,i)))
```

<a id="sym-707093"></a>

## cv::v_broadcast_element

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3396 · function

```
v_uint32x4 cv::v_broadcast_element(const v_uint32x4 & v)
```

AST · строки 3396–3399

```
3398 Возвращает v_uint32x4(_mm_shuffle_epi32(v.val, _MM_SHUFFLE(i,i,i,i)))
```

<a id="sym-707094"></a>

## cv::v_broadcast_element

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3402 · function

```
v_float32x4 cv::v_broadcast_element(const v_float32x4 & v)
```

AST · строки 3402–3405

```
3404 Возвращает v_float32x4(_mm_shuffle_ps(v.val, v.val, _MM_SHUFFLE((char)i,(char)i,(char)i,(char)i)))
```

<a id="sym-707095"></a>

## cv::v_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3409 · function

```
v_float32x4 cv::v_load_expand(const float16_t * ptr)
```

AST · строки 3409–3427

```
3411 Ветка препроцессора — #if CV_FP16
3412   Возвращает v_float32x4(_mm_cvtph_ps(_mm_loadu_si128((const __m128i*)ptr)))
3413   Ветка препроцессора — #else
3414     Объявляет — const __m128i z = _mm_setzero_si128(), delta = _mm_set1_epi32(0x38000000);
3415     Объявляет — const __m128i signmask = _mm_set1_epi32(0x80000000), maxexp = _mm_set1_epi32(0x7c000000);
3416     Объявляет — const __m128 deltaf = _mm_castsi128_ps(_mm_set1_epi32(0x38800000));
3417     Объявляет — __m128i bits = _mm_unpacklo_epi16(z, _mm_loadl_epi64((const __m128i*)ptr));
3418     Объявляет — __m128i e = _mm_and_si128(bits, maxexp), sign = _mm_and_si128(bits, signmask);
3419     Объявляет — __m128i t = _mm_add_epi32(_mm_srli_epi32(_mm_xor_si128(bits, sign), 3), delta);
3420     Объявляет — __m128i zt = _mm_castps_si128(_mm_sub_ps(_mm_castsi128_ps(_mm_add_epi32(t, _mm_set1_epi32(1 << 23))), deltaf));
3422     Записывает в t значение _mm_add_epi32(t, _mm_and_si128(delta, _mm_cmpeq_epi32(maxexp, e)))
3423     Объявляет — __m128i zmask = _mm_cmpeq_epi32(e, z);
3424     Объявляет — __m128i ft = v_select_si128(zmask, zt, t);
3425     Возвращает v_float32x4(_mm_castsi128_ps(_mm_or_si128(ft, sign)))
```

<a id="sym-707096"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3429 · function

```
void cv::v_pack_store(float16_t * ptr,const v_float32x4 & v)
```

AST · строки 3429–3457

```
3431 Ветка препроцессора — #if CV_FP16
3432   Объявляет — __m128i fp16_value = _mm_cvtps_ph(v.val, 0);
3433   Вызывает _mm_storel_epi64((__m128i*)ptr, fp16_value)
3434   Ветка препроцессора — #else
3435     Объявляет — const __m128i signmask = _mm_set1_epi32(0x80000000);
3436     Объявляет — const __m128i rval = _mm_set1_epi32(0x3f000000);
3438     Объявляет — __m128i t = _mm_castps_si128(v.val);
3439     Объявляет — __m128i sign = _mm_srai_epi32(_mm_and_si128(t, signmask), 16);
3440     Записывает в t значение _mm_andnot_si128(signmask, t)
3442     Объявляет — __m128i finitemask = _mm_cmpgt_epi32(_mm_set1_epi32(0x47800000), t);
3443     Объявляет — __m128i isnan = _mm_cmpgt_epi32(t, _mm_set1_epi32(0x7f800000));
3444     Объявляет — __m128i naninf = v_select_si128(isnan, _mm_set1_epi32(0x7e00), _mm_set1_epi32(0x7c00));
3445     Объявляет — __m128i tinymask = _mm_cmpgt_epi32(_mm_set1_epi32(0x38800000), t);
3446     Объявляет — __m128i tt = _mm_castps_si128(_mm_add_ps(_mm_castsi128_ps(t), _mm_castsi128_ps(rval)));
3447     Записывает в tt значение _mm_sub_epi32(tt, rval)
3448     Объявляет — __m128i odd = _mm_and_si128(_mm_srli_epi32(t, 13), _mm_set1_epi32(1));
3449     Объявляет — __m128i nt = _mm_add_epi32(t, _mm_set1_epi32(0xc8000fff));
3450     Записывает в nt значение _mm_srli_epi32(_mm_add_epi32(nt, odd), 13)
3451     Записывает в t значение v_select_si128(tinymask, tt, nt)
3452     Записывает в t значение v_select_si128(finitemask, t, naninf)
3453     Записывает в t значение _mm_or_si128(t, sign)
3454     Записывает в t значение _mm_packs_epi32(t, t)
3455     Вызывает _mm_storel_epi64((__m128i*)ptr, t)
```

<a id="sym-707097"></a>

## cv::v_cleanup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse.hpp, строка 3459 · function

```
void cv::v_cleanup()
```

AST · строки 3459–3459

```
3459 Пустое тело функции.
```

<a id="sym-707098"></a>

## cv::_v128_comgt_epu32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 31 · function

```
CV_CPU_OPTIMIZATION_HAL_NAMESPACE_BEGIN __m128i cv::_v128_comgt_epu32(const __m128i & a,const __m128i & b)
```

AST · строки 31–35

```
33 Объявляет — const __m128i delta = _mm_set1_epi32((int)0x80000000);
34 Возвращает _mm_cmpgt_epi32(_mm_xor_si128(a, delta), _mm_xor_si128(b, delta))
```

<a id="sym-707099"></a>

## cv::_v128_blendv_epi8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 46 · function

```
__m128i cv::_v128_blendv_epi8(const __m128i & a,const __m128i & b,const __m128i & mask)
```

AST · строки 46–47

```
47 Возвращает _mm_xor_si128(a, _mm_and_si128(_mm_xor_si128(b, a), mask))
```

<a id="sym-707100"></a>

## cv::_v128_cvtepu8_epi16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 51 · function

```
__m128i cv::_v128_cvtepu8_epi16(const __m128i & a)
```

AST · строки 51–55

```
53 Объявляет — const __m128i z = _mm_setzero_si128();
54 Возвращает _mm_unpacklo_epi8(a, z)
```

<a id="sym-707101"></a>

## cv::_v128_cvtepi8_epi16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 56 · function

```
__m128i cv::_v128_cvtepi8_epi16(const __m128i & a)
```

AST · строки 56–57

```
57 Возвращает _mm_srai_epi16(_mm_unpacklo_epi8(a, a), 8)
```

<a id="sym-707102"></a>

## cv::_v128_cvtepu8_epi32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 59 · function

```
__m128i cv::_v128_cvtepu8_epi32(const __m128i & a)
```

AST · строки 59–63

```
61 Объявляет — const __m128i z = _mm_setzero_si128();
62 Возвращает _mm_unpacklo_epi16(_mm_unpacklo_epi8(a, z), z)
```

<a id="sym-707103"></a>

## cv::_v128_cvtepi8_epi32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 64 · function

```
__m128i cv::_v128_cvtepi8_epi32(const __m128i & a)
```

AST · строки 64–69

```
66 Объявляет — __m128i r = _mm_unpacklo_epi8(a, a);
67 Записывает в r значение _mm_unpacklo_epi8(r, r)
68 Возвращает _mm_srai_epi32(r, 24)
```

<a id="sym-707104"></a>

## cv::_v128_cvtepu16_epi32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 71 · function

```
__m128i cv::_v128_cvtepu16_epi32(const __m128i & a)
```

AST · строки 71–75

```
73 Объявляет — const __m128i z = _mm_setzero_si128();
74 Возвращает _mm_unpacklo_epi16(a, z)
```

<a id="sym-707105"></a>

## cv::_v128_cvtepi16_epi32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 76 · function

```
__m128i cv::_v128_cvtepi16_epi32(const __m128i & a)
```

AST · строки 76–77

```
77 Возвращает _mm_srai_epi32(_mm_unpacklo_epi16(a, a), 16)
```

<a id="sym-707106"></a>

## cv::_v128_cvtepu32_epi64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 79 · function

```
__m128i cv::_v128_cvtepu32_epi64(const __m128i & a)
```

AST · строки 79–83

```
81 Объявляет — const __m128i z = _mm_setzero_si128();
82 Возвращает _mm_unpacklo_epi32(a, z)
```

<a id="sym-707107"></a>

## cv::_v128_cvtepi32_epi64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 84 · function

```
__m128i cv::_v128_cvtepi32_epi64(const __m128i & a)
```

AST · строки 84–85

```
85 Возвращает _mm_unpacklo_epi32(a, _mm_srai_epi32(a, 31))
```

<a id="sym-707108"></a>

## cv::_v128_mullo_epi32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 88 · function

```
__m128i cv::_v128_mullo_epi32(const __m128i & a,const __m128i & b)
```

AST · строки 88–95

```
90 Объявляет — __m128i c0 = _mm_mul_epu32(a, b);
91 Объявляет — __m128i c1 = _mm_mul_epu32(_mm_srli_epi64(a, 32), _mm_srli_epi64(b, 32));
92 Объявляет — __m128i d0 = _mm_unpacklo_epi32(c0, c1);
93 Объявляет — __m128i d1 = _mm_unpackhi_epi32(c0, c1);
94 Возвращает _mm_unpacklo_epi64(d0, d1)
```

<a id="sym-707109"></a>

## cv::_v128_min_epu32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 98 · function

```
__m128i cv::_v128_min_epu32(const __m128i & a,const __m128i & b)
```

AST · строки 98–99

```
99 Возвращает _v128_blendv_epi8(a, b, _v128_comgt_epu32(a, b))
```

<a id="sym-707110"></a>

## cv::OPENCV_HAL_SSE_WRAP_1

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 103 · function

```
cv::OPENCV_HAL_SSE_WRAP_1(cvtepu8_epi16,__m128i)
```

Границы Ctags · строки 103–124

```
122 Объявляет — const __m128i z = _mm_setzero_si128();
123 Возвращает _mm_unpackhi_epi8(a, z)
```

<a id="sym-707111"></a>

## cv::_v128_cvtepi8_epi16_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 125 · function

```
__m128i cv::_v128_cvtepi8_epi16_high(const __m128i & a)
```

AST · строки 125–126

```
126 Возвращает _mm_srai_epi16(_mm_unpackhi_epi8(a, a), 8)
```

<a id="sym-707112"></a>

## cv::_v128_cvtepu16_epi32_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 128 · function

```
__m128i cv::_v128_cvtepu16_epi32_high(const __m128i & a)
```

AST · строки 128–132

```
130 Объявляет — const __m128i z = _mm_setzero_si128();
131 Возвращает _mm_unpackhi_epi16(a, z)
```

<a id="sym-707113"></a>

## cv::_v128_cvtepi16_epi32_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 133 · function

```
__m128i cv::_v128_cvtepi16_epi32_high(const __m128i & a)
```

AST · строки 133–134

```
134 Возвращает _mm_srai_epi32(_mm_unpackhi_epi16(a, a), 16)
```

<a id="sym-707114"></a>

## cv::_v128_cvtepu32_epi64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 136 · function

```
__m128i cv::_v128_cvtepu32_epi64_high(const __m128i & a)
```

AST · строки 136–140

```
138 Объявляет — const __m128i z = _mm_setzero_si128();
139 Возвращает _mm_unpackhi_epi32(a, z)
```

<a id="sym-707115"></a>

## cv::_v128_cvtepi32_epi64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 141 · function

```
__m128i cv::_v128_cvtepi32_epi64_high(const __m128i & a)
```

AST · строки 141–142

```
142 Возвращает _mm_unpackhi_epi32(a, _mm_srai_epi32(a, 31))
```

<a id="sym-707116"></a>

## cv::_v128_packs_epu32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 145 · function

```
__m128i cv::_v128_packs_epu32(const __m128i & a,const __m128i & b)
```

AST · строки 145–159

```
147 Объявляет — const __m128i m = _mm_set1_epi32(65535);
148 Объявляет — __m128i am = _v128_min_epu32(a, m);
149 Объявляет — __m128i bm = _v128_min_epu32(b, m);
150 Ветка препроцессора — #if CV_SSE4_1
151   Возвращает _mm_packus_epi32(am, bm)
152   Ветка препроцессора — #else
153     Объявляет — const __m128i d = _mm_set1_epi32(32768), nd = _mm_set1_epi16(-32768);
154     Записывает в am значение _mm_sub_epi32(am, d)
155     Записывает в bm значение _mm_sub_epi32(bm, d)
156     Записывает в am значение _mm_packs_epi32(am, bm)
157     Возвращает _mm_sub_epi16(am, nd)
```

<a id="sym-707117"></a>

## cv::_v128_extract_epi64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_sse_em.hpp, строка 162 · function

```
int64 cv::_v128_extract_epi64(const __m128i & a)
```

AST с фрагментами · строки 162–172

```
164 Ветка препроцессора — #if defined(CV__SIMD_HAVE_mm_extract_epi64) || (CV_SSE4_1 && (defined(__x86_64__)/*GCC*/ || defined(_M_X64)/*MSVC*/))
165   Операция — #define CV__SIMD_NATIVE_mm_extract_epi64 1
166   Возвращает _mm_extract_epi64(a, i)
167   Ветка препроцессора — #else
168     Вызывает CV_DECL_ALIGNED(16)
168     Объявляет — int64 tmp[2];
169     Вызывает _mm_store_si128((__m128i*)tmp, a)
170     Возвращает tmp[i]
```

<a id="sym-707118"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 29 · function

```
cv::v_uint8x16::v_uint8x16(const vec_uchar16 & v)
```

AST · строки 29–30

```
29 Инициализирует — : val(v)
30 Пустое тело функции.
```

<a id="sym-707119"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 31 · function

```
cv::v_uint8x16::v_uint8x16()
```

AST · строки 31–32

```
32 Пустое тело функции.
```

<a id="sym-707120"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 33 · function

```
cv::v_uint8x16::v_uint8x16(vec_bchar16 v)
```

AST · строки 33–34

```
33 Инициализирует — : val(vec_uchar16_c(v))
34 Пустое тело функции.
```

<a id="sym-707121"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 35 · function

```
cv::v_uint8x16::v_uint8x16(uchar v0,uchar v1,uchar v2,uchar v3,uchar v4,uchar v5,uchar v6,uchar v7,uchar v8,uchar v9,uchar v10,uchar v11,uchar v12,uchar v13,uchar v14,uchar v15)
```

AST · строки 35–38

```
37 Инициализирует — : val(vec_uchar16_set(v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15))
38 Пустое тело функции.
```

<a id="sym-707122"></a>

## cv::v_uint8x16::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 40 · function

```
v_uint8x16 cv::v_uint8x16::zero()
```

Возвращает результат v_uint8x16 с аргументами vec_uchar16_z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает v_uint8x16(vec_uchar16_z)
```

<a id="sym-707123"></a>

## cv::v_uint8x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 42 · function

```
uchar cv::v_uint8x16::get0() const
```

Возвращает результат vec_extract с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–43

```
43 Возвращает vec_extract(val, 0)
```

<a id="sym-707124"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 52 · function

```
cv::v_int8x16::v_int8x16(const vec_char16 & v)
```

AST · строки 52–53

```
52 Инициализирует — : val(v)
53 Пустое тело функции.
```

<a id="sym-707125"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 54 · function

```
cv::v_int8x16::v_int8x16()
```

AST · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-707126"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 56 · function

```
cv::v_int8x16::v_int8x16(vec_bchar16 v)
```

AST · строки 56–57

```
56 Инициализирует — : val(vec_char16_c(v))
57 Пустое тело функции.
```

<a id="sym-707127"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 58 · function

```
cv::v_int8x16::v_int8x16(schar v0,schar v1,schar v2,schar v3,schar v4,schar v5,schar v6,schar v7,schar v8,schar v9,schar v10,schar v11,schar v12,schar v13,schar v14,schar v15)
```

AST · строки 58–61

```
60 Инициализирует — : val(vec_char16_set(v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15))
61 Пустое тело функции.
```

<a id="sym-707128"></a>

## cv::v_int8x16::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 63 · function

```
v_int8x16 cv::v_int8x16::zero()
```

Возвращает результат v_int8x16 с аргументами vec_char16_z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает v_int8x16(vec_char16_z)
```

<a id="sym-707129"></a>

## cv::v_int8x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 65 · function

```
schar cv::v_int8x16::get0() const
```

Возвращает результат vec_extract с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–66

```
66 Возвращает vec_extract(val, 0)
```

<a id="sym-707130"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 75 · function

```
cv::v_uint16x8::v_uint16x8(const vec_ushort8 & v)
```

AST · строки 75–76

```
75 Инициализирует — : val(v)
76 Пустое тело функции.
```

<a id="sym-707131"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 77 · function

```
cv::v_uint16x8::v_uint16x8()
```

AST · строки 77–78

```
78 Пустое тело функции.
```

<a id="sym-707132"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 79 · function

```
cv::v_uint16x8::v_uint16x8(vec_bshort8 v)
```

AST · строки 79–80

```
79 Инициализирует — : val(vec_ushort8_c(v))
80 Пустое тело функции.
```

<a id="sym-707133"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 81 · function

```
cv::v_uint16x8::v_uint16x8(ushort v0,ushort v1,ushort v2,ushort v3,ushort v4,ushort v5,ushort v6,ushort v7)
```

AST · строки 81–83

```
82 Инициализирует — : val(vec_ushort8_set(v0, v1, v2, v3, v4, v5, v6, v7))
83 Пустое тело функции.
```

<a id="sym-707134"></a>

## cv::v_uint16x8::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 85 · function

```
v_uint16x8 cv::v_uint16x8::zero()
```

Возвращает результат v_uint16x8 с аргументами vec_ushort8_z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает v_uint16x8(vec_ushort8_z)
```

<a id="sym-707135"></a>

## cv::v_uint16x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 87 · function

```
ushort cv::v_uint16x8::get0() const
```

Возвращает результат vec_extract с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–88

```
88 Возвращает vec_extract(val, 0)
```

<a id="sym-707136"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 97 · function

```
cv::v_int16x8::v_int16x8(const vec_short8 & v)
```

AST · строки 97–98

```
97 Инициализирует — : val(v)
98 Пустое тело функции.
```

<a id="sym-707137"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 99 · function

```
cv::v_int16x8::v_int16x8()
```

AST · строки 99–100

```
100 Пустое тело функции.
```

<a id="sym-707138"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 101 · function

```
cv::v_int16x8::v_int16x8(vec_bshort8 v)
```

AST · строки 101–102

```
101 Инициализирует — : val(vec_short8_c(v))
102 Пустое тело функции.
```

<a id="sym-707139"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 103 · function

```
cv::v_int16x8::v_int16x8(short v0,short v1,short v2,short v3,short v4,short v5,short v6,short v7)
```

AST · строки 103–105

```
104 Инициализирует — : val(vec_short8_set(v0, v1, v2, v3, v4, v5, v6, v7))
105 Пустое тело функции.
```

<a id="sym-707140"></a>

## cv::v_int16x8::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 107 · function

```
v_int16x8 cv::v_int16x8::zero()
```

Возвращает результат v_int16x8 с аргументами vec_short8_z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает v_int16x8(vec_short8_z)
```

<a id="sym-707141"></a>

## cv::v_int16x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 109 · function

```
short cv::v_int16x8::get0() const
```

Возвращает результат vec_extract с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–110

```
110 Возвращает vec_extract(val, 0)
```

<a id="sym-707142"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 119 · function

```
cv::v_uint32x4::v_uint32x4(const vec_uint4 & v)
```

AST · строки 119–120

```
119 Инициализирует — : val(v)
120 Пустое тело функции.
```

<a id="sym-707143"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 121 · function

```
cv::v_uint32x4::v_uint32x4()
```

AST · строки 121–122

```
122 Пустое тело функции.
```

<a id="sym-707144"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 123 · function

```
cv::v_uint32x4::v_uint32x4(vec_bint4 v)
```

AST · строки 123–124

```
123 Инициализирует — : val(vec_uint4_c(v))
124 Пустое тело функции.
```

<a id="sym-707145"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 125 · function

```
cv::v_uint32x4::v_uint32x4(unsigned v0,unsigned v1,unsigned v2,unsigned v3)
```

AST · строки 125–126

```
125 Инициализирует — : val(vec_uint4_set(v0, v1, v2, v3))
126 Пустое тело функции.
```

<a id="sym-707146"></a>

## cv::v_uint32x4::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 128 · function

```
v_uint32x4 cv::v_uint32x4::zero()
```

Возвращает результат v_uint32x4 с аргументами vec_uint4_z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает v_uint32x4(vec_uint4_z)
```

<a id="sym-707147"></a>

## cv::v_uint32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 130 · function

```
uint cv::v_uint32x4::get0() const
```

Возвращает результат vec_extract с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–131

```
131 Возвращает vec_extract(val, 0)
```

<a id="sym-707148"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 140 · function

```
cv::v_int32x4::v_int32x4(const vec_int4 & v)
```

AST · строки 140–141

```
140 Инициализирует — : val(v)
141 Пустое тело функции.
```

<a id="sym-707149"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 142 · function

```
cv::v_int32x4::v_int32x4()
```

AST · строки 142–143

```
143 Пустое тело функции.
```

<a id="sym-707150"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 144 · function

```
cv::v_int32x4::v_int32x4(vec_bint4 v)
```

AST · строки 144–145

```
144 Инициализирует — : val(vec_int4_c(v))
145 Пустое тело функции.
```

<a id="sym-707151"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 146 · function

```
cv::v_int32x4::v_int32x4(int v0,int v1,int v2,int v3)
```

AST · строки 146–147

```
146 Инициализирует — : val(vec_int4_set(v0, v1, v2, v3))
147 Пустое тело функции.
```

<a id="sym-707152"></a>

## cv::v_int32x4::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 149 · function

```
v_int32x4 cv::v_int32x4::zero()
```

Возвращает результат v_int32x4 с аргументами vec_int4_z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает v_int32x4(vec_int4_z)
```

<a id="sym-707153"></a>

## cv::v_int32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 151 · function

```
int cv::v_int32x4::get0() const
```

Возвращает результат vec_extract с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–152

```
152 Возвращает vec_extract(val, 0)
```

<a id="sym-707154"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 161 · function

```
cv::v_float32x4::v_float32x4(const vec_float4 & v)
```

AST · строки 161–162

```
161 Инициализирует — : val(v)
162 Пустое тело функции.
```

<a id="sym-707155"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 163 · function

```
cv::v_float32x4::v_float32x4()
```

AST · строки 163–164

```
164 Пустое тело функции.
```

<a id="sym-707156"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 165 · function

```
cv::v_float32x4::v_float32x4(vec_bint4 v)
```

AST · строки 165–166

```
165 Инициализирует — : val(vec_float4_c(v))
166 Пустое тело функции.
```

<a id="sym-707157"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 167 · function

```
cv::v_float32x4::v_float32x4(float v0,float v1,float v2,float v3)
```

AST · строки 167–168

```
167 Инициализирует — : val(vec_float4_set(v0, v1, v2, v3))
168 Пустое тело функции.
```

<a id="sym-707158"></a>

## cv::v_float32x4::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 170 · function

```
v_float32x4 cv::v_float32x4::zero()
```

Возвращает результат v_float32x4 с аргументами vec_float4_z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает v_float32x4(vec_float4_z)
```

<a id="sym-707159"></a>

## cv::v_float32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 172 · function

```
float cv::v_float32x4::get0() const
```

Возвращает результат vec_extract с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–173

```
173 Возвращает vec_extract(val, 0)
```

<a id="sym-707160"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 182 · function

```
cv::v_uint64x2::v_uint64x2(const vec_udword2 & v)
```

AST · строки 182–183

```
182 Инициализирует — : val(v)
183 Пустое тело функции.
```

<a id="sym-707161"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 184 · function

```
cv::v_uint64x2::v_uint64x2()
```

AST · строки 184–185

```
185 Пустое тело функции.
```

<a id="sym-707162"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 186 · function

```
cv::v_uint64x2::v_uint64x2(vec_bdword2 v)
```

AST · строки 186–187

```
186 Инициализирует — : val(vec_udword2_c(v))
187 Пустое тело функции.
```

<a id="sym-707163"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 188 · function

```
cv::v_uint64x2::v_uint64x2(uint64 v0,uint64 v1)
```

AST · строки 188–189

```
188 Инициализирует — : val(vec_udword2_set(v0, v1))
189 Пустое тело функции.
```

<a id="sym-707164"></a>

## cv::v_uint64x2::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 191 · function

```
v_uint64x2 cv::v_uint64x2::zero()
```

Возвращает результат v_uint64x2 с аргументами vec_udword2_z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает v_uint64x2(vec_udword2_z)
```

<a id="sym-707165"></a>

## cv::v_uint64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 193 · function

```
uint64 cv::v_uint64x2::get0() const
```

Возвращает результат vec_extract с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–194

```
194 Возвращает vec_extract(val, 0)
```

<a id="sym-707166"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 203 · function

```
cv::v_int64x2::v_int64x2(const vec_dword2 & v)
```

AST · строки 203–204

```
203 Инициализирует — : val(v)
204 Пустое тело функции.
```

<a id="sym-707167"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 205 · function

```
cv::v_int64x2::v_int64x2()
```

AST · строки 205–206

```
206 Пустое тело функции.
```

<a id="sym-707168"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 207 · function

```
cv::v_int64x2::v_int64x2(vec_bdword2 v)
```

AST · строки 207–208

```
207 Инициализирует — : val(vec_dword2_c(v))
208 Пустое тело функции.
```

<a id="sym-707169"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 209 · function

```
cv::v_int64x2::v_int64x2(int64 v0,int64 v1)
```

AST · строки 209–210

```
209 Инициализирует — : val(vec_dword2_set(v0, v1))
210 Пустое тело функции.
```

<a id="sym-707170"></a>

## cv::v_int64x2::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 212 · function

```
v_int64x2 cv::v_int64x2::zero()
```

Возвращает результат v_int64x2 с аргументами vec_dword2_z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает v_int64x2(vec_dword2_z)
```

<a id="sym-707171"></a>

## cv::v_int64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 214 · function

```
int64 cv::v_int64x2::get0() const
```

Возвращает результат vec_extract с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–215

```
215 Возвращает vec_extract(val, 0)
```

<a id="sym-707172"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 224 · function

```
cv::v_float64x2::v_float64x2(const vec_double2 & v)
```

AST · строки 224–225

```
224 Инициализирует — : val(v)
225 Пустое тело функции.
```

<a id="sym-707173"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 226 · function

```
cv::v_float64x2::v_float64x2()
```

AST · строки 226–227

```
227 Пустое тело функции.
```

<a id="sym-707174"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 228 · function

```
cv::v_float64x2::v_float64x2(vec_bdword2 v)
```

AST · строки 228–229

```
228 Инициализирует — : val(vec_double2_c(v))
229 Пустое тело функции.
```

<a id="sym-707175"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 230 · function

```
cv::v_float64x2::v_float64x2(double v0,double v1)
```

AST · строки 230–231

```
230 Инициализирует — : val(vec_double2_set(v0, v1))
231 Пустое тело функции.
```

<a id="sym-707176"></a>

## cv::v_float64x2::zero

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 233 · function

```
v_float64x2 cv::v_float64x2::zero()
```

Возвращает результат v_float64x2 с аргументами vec_double2_z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает v_float64x2(vec_double2_z)
```

<a id="sym-707177"></a>

## cv::v_float64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 235 · function

```
double cv::v_float64x2::get0() const
```

Возвращает результат vec_extract с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–236

```
236 Возвращает vec_extract(val, 0)
```

<a id="sym-707178"></a>

## cv::OPENCV_HAL_IMPL_VSX_EXTRACT_N

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 242 · function

```
cv::OPENCV_HAL_IMPL_VSX_EXTRACT_N(v_uint8x16,uchar)
```

Границы Ctags · строки 242–397

```
391 Объявляет — vec_uchar16 pmu = {8, 12, 12, 12, 9, 12, 12, 12, 10, 12, 12, 12, 11, 12, 12, 12};
392 Объявляет — vec_uchar16 out;
394 Вызывает _LXSIWZX(out, ptr, vec_uchar16)
395 Записывает в out значение vec_perm(out, out, pmu)
396 Возвращает v_uint32x4((vec_uint4)out)
```

<a id="sym-707179"></a>

## cv::v_load_expand_q

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 399 · function

```
v_int32x4 cv::v_load_expand_q(const schar * ptr)
```

AST · строки 399–409

```
401 Объявляет — vec_char16 out;
402 Объявляет — vec_short8 outs;
403 Объявляет — vec_int4 outw;
405 Вызывает _LXSIWZX(out, ptr, vec_char16)
406 Записывает в outs значение vec_unpackl(out)
407 Записывает в outw значение vec_unpackh(outs)
408 Возвращает v_int32x4(outw)
```

<a id="sym-707180"></a>

## cv::OPENCV_HAL_IMPL_VSX_PACK

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 436 · function

```
cv::OPENCV_HAL_IMPL_VSX_PACK(v_uint8x16,uchar,v_uint16x8,unsigned short,unsigned short,vec_sr,vec_packs,vec_adds,pack)
```

Границы Ctags · строки 436–464

```
462 Объявляет — vec_uchar16 ab = vec_pack(a.val, b.val);
463 Возвращает v_uint8x16(ab)
```

<a id="sym-707181"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 466 · function

```
v_uint8x16 cv::v_pack_b(const v_uint32x4 & a,const v_uint32x4 & b,const v_uint32x4 & c,const v_uint32x4 & d)
```

AST · строки 466–472

```
469 Объявляет — vec_ushort8 ab = vec_pack(a.val, b.val);
470 Объявляет — vec_ushort8 cd = vec_pack(c.val, d.val);
471 Возвращает v_uint8x16(vec_pack(ab, cd))
```

<a id="sym-707182"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 474 · function

```
v_uint8x16 cv::v_pack_b(const v_uint64x2 & a,const v_uint64x2 & b,const v_uint64x2 & c,const v_uint64x2 & d,const v_uint64x2 & e,const v_uint64x2 & f,const v_uint64x2 & g,const v_uint64x2 & h)
```

AST · строки 474–486

```
478 Объявляет — vec_uint4 ab = vec_pack(a.val, b.val);
479 Объявляет — vec_uint4 cd = vec_pack(c.val, d.val);
480 Объявляет — vec_uint4 ef = vec_pack(e.val, f.val);
481 Объявляет — vec_uint4 gh = vec_pack(g.val, h.val);
483 Объявляет — vec_ushort8 abcd = vec_pack(ab, cd);
484 Объявляет — vec_ushort8 efgh = vec_pack(ef, gh);
485 Возвращает v_uint8x16(vec_pack(abcd, efgh))
```

<a id="sym-707183"></a>

## cv::v_zip

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 490 · function

```
void cv::v_zip(const _Tpvec & a0,const _Tpvec & a1,_Tpvec & b0,_Tpvec & b1)
```

AST · строки 490–494

```
492 Записывает в b0.val значение vec_mergeh(a0.val, a1.val)
493 Записывает в b1.val значение vec_mergel(a0.val, a1.val)
```

<a id="sym-707184"></a>

## cv::v_combine_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 497 · function

```
_Tpvec cv::v_combine_high(const _Tpvec & a,const _Tpvec & b)
```

AST · строки 497–498

```
498 Возвращает _Tpvec(vec_mergesql(a.val, b.val))
```

<a id="sym-707185"></a>

## cv::v_combine_low

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 501 · function

```
_Tpvec cv::v_combine_low(const _Tpvec & a,const _Tpvec & b)
```

AST · строки 501–502

```
502 Возвращает _Tpvec(vec_mergesqh(a.val, b.val))
```

<a id="sym-707186"></a>

## cv::v_recombine

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 505 · function

```
void cv::v_recombine(const _Tpvec & a,const _Tpvec & b,_Tpvec & c,_Tpvec & d)
```

AST · строки 505–509

```
507 Записывает в c.val значение vec_mergesqh(a.val, b.val)
508 Записывает в d.val значение vec_mergesql(a.val, b.val)
```

<a id="sym-707187"></a>

## cv::OPENCV_HAL_IMPL_VSX_MUL_SAT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 559 · function

```
cv::OPENCV_HAL_IMPL_VSX_MUL_SAT(v_int8x16,v_int16x8)
```

Границы Ctags · строки 559–570

```
567 Объявляет — Twvec p0 = Twvec(vec_mule(a.val, b.val));
568 Объявляет — Twvec p1 = Twvec(vec_mulo(a.val, b.val));
569 Вызывает v_zip(p0, p1, c, d)
```

<a id="sym-707188"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 572 · function

```
v_int16x8 cv::v_mul_hi(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 572–578

```
574 Объявляет — vec_int4 p0 = vec_mule(a.val, b.val);
575 Объявляет — vec_int4 p1 = vec_mulo(a.val, b.val);
576 Объявляет — static const vec_uchar16 perm = {2, 3, 18, 19, 6, 7, 22, 23, 10, 11, 26, 27, 14, 15, 30, 31};
577 Возвращает v_int16x8(vec_perm(vec_short8_c(p0), vec_short8_c(p1), perm))
```

<a id="sym-707189"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 579 · function

```
v_uint16x8 cv::v_mul_hi(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 579–585

```
581 Объявляет — vec_uint4 p0 = vec_mule(a.val, b.val);
582 Объявляет — vec_uint4 p1 = vec_mulo(a.val, b.val);
583 Объявляет — static const vec_uchar16 perm = {2, 3, 18, 19, 6, 7, 22, 23, 10, 11, 26, 27, 14, 15, 30, 31};
584 Возвращает v_uint16x8(vec_perm(vec_ushort8_c(p0), vec_ushort8_c(p1), perm))
```

<a id="sym-707190"></a>

## cv::OPENCV_HAL_IMPL_VSX_BIN_FUNC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 593 · function

```
cv::OPENCV_HAL_IMPL_VSX_BIN_FUNC(v_add_wrap,vec_add)
```

Границы Ctags · строки 593–678

```
678 Возвращает v_float32x4(vec_cmpeq(a.val, a.val))
```

<a id="sym-707191"></a>

## cv::v_not_nan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 679 · function

```
v_float64x2 cv::v_not_nan(const v_float64x2 & a)
```

AST · строки 679–680

```
680 Возвращает v_float64x2(vec_cmpeq(a.val, a.val))
```

<a id="sym-707192"></a>

## cv::OPENCV_HAL_IMPL_VSX_BIN_FUNC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 683 · function

```
cv::OPENCV_HAL_IMPL_VSX_BIN_FUNC(v_min,vec_min)
```

Границы Ctags · строки 683–723

```
715 Операция — enum { CV_SHIFT = 16 - imm * (sizeof(typename _Tpvec::lane_type)) }
716 Если (CV_SHIFT == 16)
717   Возвращает a
718 Ветка препроцессора — #ifdef __IBMCPP__
719   Возвращает _Tpvec(vec_sld(b.val, a.val, CV_SHIFT & 15))
720   Ветка препроцессора — #else
721     Возвращает _Tpvec(vec_sld(b.val, a.val, CV_SHIFT))
```

<a id="sym-707193"></a>

## cv::v_rotate_left

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 726 · function

```
_Tpvec cv::v_rotate_left(const _Tpvec & a,const _Tpvec & b)
```

AST · строки 726–732

```
728 Операция — enum { CV_SHIFT = imm * (sizeof(typename _Tpvec::lane_type)) }
729 Если (CV_SHIFT == 16)
730   Возвращает b
731 Возвращает _Tpvec(vec_sld(a.val, b.val, CV_SHIFT))
```

<a id="sym-707194"></a>

## cv::OPENCV_IMPL_VSX_ROTATE_64_2RG_LR

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 748 · function

```
v_float64x2 cv::OPENCV_IMPL_VSX_ROTATE_64_2RG_LR(v_uint64x2)
```

Границы Ctags · строки 748–757

```
754 Объявляет — static const vec_uchar16 perm = {15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0};
755 Объявляет — vec_uchar16 vec = (vec_uchar16)a.val;
756 Возвращает v_uint8x16(vec_perm(vec, vec, perm))
```

<a id="sym-707195"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 759 · function

```
v_int8x16 cv::v_reverse(const v_int8x16 & a)
```

AST · строки 759–760

```
760 Возвращает v_reinterpret_as_s8(v_reverse(v_reinterpret_as_u8(a)))
```

<a id="sym-707196"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 762 · function

```
v_uint16x8 cv::v_reverse(const v_uint16x8 & a)
```

AST · строки 762–767

```
764 Объявляет — static const vec_uchar16 perm = {14, 15, 12, 13, 10, 11, 8, 9, 6, 7, 4, 5, 2, 3, 0, 1};
765 Объявляет — vec_uchar16 vec = (vec_uchar16)a.val;
766 Возвращает v_reinterpret_as_u16(v_uint8x16(vec_perm(vec, vec, perm)))
```

<a id="sym-707197"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 769 · function

```
v_int16x8 cv::v_reverse(const v_int16x8 & a)
```

AST · строки 769–770

```
770 Возвращает v_reinterpret_as_s16(v_reverse(v_reinterpret_as_u16(a)))
```

<a id="sym-707198"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 772 · function

```
v_uint32x4 cv::v_reverse(const v_uint32x4 & a)
```

AST · строки 772–777

```
774 Объявляет — static const vec_uchar16 perm = {12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3};
775 Объявляет — vec_uchar16 vec = (vec_uchar16)a.val;
776 Возвращает v_reinterpret_as_u32(v_uint8x16(vec_perm(vec, vec, perm)))
```

<a id="sym-707199"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 779 · function

```
v_int32x4 cv::v_reverse(const v_int32x4 & a)
```

AST · строки 779–780

```
780 Возвращает v_reinterpret_as_s32(v_reverse(v_reinterpret_as_u32(a)))
```

<a id="sym-707200"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 782 · function

```
v_float32x4 cv::v_reverse(const v_float32x4 & a)
```

AST · строки 782–783

```
783 Возвращает v_reinterpret_as_f32(v_reverse(v_reinterpret_as_u32(a)))
```

<a id="sym-707201"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 785 · function

```
v_uint64x2 cv::v_reverse(const v_uint64x2 & a)
```

AST · строки 785–790

```
787 Объявляет — static const vec_uchar16 perm = {8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7};
788 Объявляет — vec_uchar16 vec = (vec_uchar16)a.val;
789 Возвращает v_reinterpret_as_u64(v_uint8x16(vec_perm(vec, vec, perm)))
```

<a id="sym-707202"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 792 · function

```
v_int64x2 cv::v_reverse(const v_int64x2 & a)
```

AST · строки 792–793

```
793 Возвращает v_reinterpret_as_s64(v_reverse(v_reinterpret_as_u64(a)))
```

<a id="sym-707203"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 795 · function

```
v_float64x2 cv::v_reverse(const v_float64x2 & a)
```

AST · строки 795–796

```
796 Возвращает v_reinterpret_as_f64(v_reverse(v_reinterpret_as_u64(a)))
```

<a id="sym-707204"></a>

## cv::v_extract

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 800 · function

```
_Tpvec cv::v_extract(const _Tpvec & a,const _Tpvec & b)
```

AST · строки 800–801

```
801 Возвращает v_rotate_right<s>(a, b)
```

<a id="sym-707205"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 806 · function

```
uint cv::v_reduce_sum(const v_uint8x16 & a)
```

AST · строки 806–811

```
808 Объявляет — const vec_uint4 zero4 = vec_uint4_z;
809 Объявляет — vec_uint4 sum4 = vec_sum4s(a.val, zero4);
810 Возвращает (uint)vec_extract(vec_sums(vec_int4_c(sum4), vec_int4_c(zero4)), 3)
```

<a id="sym-707206"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 812 · function

```
int cv::v_reduce_sum(const v_int8x16 & a)
```

AST · строки 812–817

```
814 Объявляет — const vec_int4 zero4 = vec_int4_z;
815 Объявляет — vec_int4 sum4 = vec_sum4s(a.val, zero4);
816 Возвращает (int)vec_extract(vec_sums(sum4, zero4), 3)
```

<a id="sym-707207"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 818 · function

```
int cv::v_reduce_sum(const v_int16x8 & a)
```

AST · строки 818–822

```
820 Объявляет — const vec_int4 zero = vec_int4_z;
821 Возвращает saturate_cast<int>(vec_extract(vec_sums(vec_sum4s(a.val, zero), zero), 3))
```

<a id="sym-707208"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 823 · function

```
uint cv::v_reduce_sum(const v_uint16x8 & a)
```

AST · строки 823–827

```
825 Объявляет — const vec_int4 v4 = vec_int4_c(vec_unpackhu(vec_adds(a.val, vec_sld(a.val, a.val, 8))));
826 Возвращает saturate_cast<uint>(vec_extract(vec_sums(v4, vec_int4_z), 3))
```

<a id="sym-707209"></a>

## cv::OPENCV_HAL_IMPL_VSX_REDUCE_OP_4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 835 · function

```
cv::OPENCV_HAL_IMPL_VSX_REDUCE_OP_4(v_uint32x4,vec_uint4,uint,sum,vec_add)
```

Границы Ctags · строки 835–848

```
847 Возвращает vec_extract(vec_add(a.val, vec_permi(a.val, a.val, 3)), 0)
```

<a id="sym-707210"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 849 · function

```
int64 cv::v_reduce_sum(const v_int64x2 & a)
```

AST · строки 849–852

```
851 Возвращает vec_extract(vec_add(a.val, vec_permi(a.val, a.val, 3)), 0)
```

<a id="sym-707211"></a>

## cv::v_reduce_sum

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 853 · function

```
double cv::v_reduce_sum(const v_float64x2 & a)
```

AST · строки 853–856

```
855 Возвращает vec_extract(vec_add(a.val, vec_permi(a.val, a.val, 3)), 0)
```

<a id="sym-707212"></a>

## cv::OPENCV_HAL_IMPL_VSX_REDUCE_OP_8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 865 · function

```
cv::OPENCV_HAL_IMPL_VSX_REDUCE_OP_8(v_uint16x8,vec_ushort8,ushort,max,vec_max)
```

Границы Ctags · строки 865–892

```
886 Объявляет — vec_float4 ac = vec_add(vec_mergel(a.val, c.val), vec_mergeh(a.val, c.val));
887 Записывает в ac значение vec_add(ac, vec_sld(ac, ac, 8))
889 Объявляет — vec_float4 bd = vec_add(vec_mergel(b.val, d.val), vec_mergeh(b.val, d.val));
890 Записывает в bd значение vec_add(bd, vec_sld(bd, bd, 8))
891 Возвращает v_float32x4(vec_mergeh(ac, bd))
```

<a id="sym-707213"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 894 · function

```
unsigned cv::v_reduce_sad(const v_uint8x16 & a,const v_uint8x16 & b)
```

AST · строки 894–899

```
896 Объявляет — const vec_uint4 zero4 = vec_uint4_z;
897 Объявляет — vec_uint4 sum4 = vec_sum4s(vec_absd(a.val, b.val), zero4);
898 Возвращает (unsigned)vec_extract(vec_sums(vec_int4_c(sum4), vec_int4_c(zero4)), 3)
```

<a id="sym-707214"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 900 · function

```
unsigned cv::v_reduce_sad(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 900–906

```
902 Объявляет — const vec_int4 zero4 = vec_int4_z;
903 Объявляет — vec_char16 ad = vec_abss(vec_subs(a.val, b.val));
904 Объявляет — vec_int4 sum4 = vec_sum4s(ad, zero4);
905 Возвращает (unsigned)vec_extract(vec_sums(sum4, zero4), 3)
```

<a id="sym-707215"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 907 · function

```
unsigned cv::v_reduce_sad(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST с фрагментами · строки 907–912

```
909 Объявляет — vec_ushort8 ad = vec_absd(a.val, b.val);
910 Обновляет VSX_UNUSED(vec_int4) операцией sum = с vec_sums(vec_int4_c(vec_unpackhu(ad)) + vec_int4_c(vec_unpacklu(ad)), vec_int4_z)
911 Возвращает (unsigned)vec_extract(sum, 3)
```

<a id="sym-707216"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 913 · function

```
unsigned cv::v_reduce_sad(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 913–919

```
915 Объявляет — const vec_int4 zero4 = vec_int4_z;
916 Объявляет — vec_short8 ad = vec_abss(vec_subs(a.val, b.val));
917 Объявляет — vec_int4 sum4 = vec_sum4s(ad, zero4);
918 Возвращает (unsigned)vec_extract(vec_sums(sum4, zero4), 3)
```

<a id="sym-707217"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 920 · function

```
unsigned cv::v_reduce_sad(const v_uint32x4 & a,const v_uint32x4 & b)
```

AST · строки 920–925

```
922 Объявляет — const vec_uint4 ad = vec_absd(a.val, b.val);
923 Объявляет — const vec_uint4 rd = vec_add(ad, vec_sld(ad, ad, 8));
924 Возвращает vec_extract(vec_add(rd, vec_sld(rd, rd, 4)), 0)
```

<a id="sym-707218"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 926 · function

```
unsigned cv::v_reduce_sad(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 926–930

```
928 Объявляет — vec_int4 ad = vec_abss(vec_sub(a.val, b.val));
929 Возвращает (unsigned)vec_extract(vec_sums(ad, vec_int4_z), 3)
```

<a id="sym-707219"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 931 · function

```
float cv::v_reduce_sad(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 931–936

```
933 Объявляет — const vec_float4 ad = vec_abs(vec_sub(a.val, b.val));
934 Объявляет — const vec_float4 rd = vec_add(ad, vec_sld(ad, ad, 8));
935 Возвращает vec_extract(vec_add(rd, vec_sld(rd, rd, 4)), 0)
```

<a id="sym-707220"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 939 · function

```
v_uint8x16 cv::v_popcount(const v_uint8x16 & a)
```

AST · строки 939–940

```
940 Возвращает v_uint8x16(vec_popcntu(a.val))
```

<a id="sym-707221"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 941 · function

```
v_uint8x16 cv::v_popcount(const v_int8x16 & a)
```

AST · строки 941–942

```
942 Возвращает v_uint8x16(vec_popcntu(a.val))
```

<a id="sym-707222"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 943 · function

```
v_uint16x8 cv::v_popcount(const v_uint16x8 & a)
```

AST · строки 943–944

```
944 Возвращает v_uint16x8(vec_popcntu(a.val))
```

<a id="sym-707223"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 945 · function

```
v_uint16x8 cv::v_popcount(const v_int16x8 & a)
```

AST · строки 945–946

```
946 Возвращает v_uint16x8(vec_popcntu(a.val))
```

<a id="sym-707224"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 947 · function

```
v_uint32x4 cv::v_popcount(const v_uint32x4 & a)
```

AST · строки 947–948

```
948 Возвращает v_uint32x4(vec_popcntu(a.val))
```

<a id="sym-707225"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 949 · function

```
v_uint32x4 cv::v_popcount(const v_int32x4 & a)
```

AST · строки 949–950

```
950 Возвращает v_uint32x4(vec_popcntu(a.val))
```

<a id="sym-707226"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 951 · function

```
v_uint64x2 cv::v_popcount(const v_uint64x2 & a)
```

AST · строки 951–952

```
952 Возвращает v_uint64x2(vec_popcntu(a.val))
```

<a id="sym-707227"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 953 · function

```
v_uint64x2 cv::v_popcount(const v_int64x2 & a)
```

AST · строки 953–954

```
954 Возвращает v_uint64x2(vec_popcntu(a.val))
```

<a id="sym-707228"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 957 · function

```
int cv::v_signmask(const v_uint8x16 & a)
```

AST · строки 957–961

```
959 Объявляет — static const vec_uchar16 qperm = {120, 112, 104, 96, 88, 80, 72, 64, 56, 48, 40, 32, 24, 16, 8, 0};
960 Возвращает vec_extract((vec_int4)vec_vbpermq(v_reinterpret_as_u8(a).val, qperm), 2)
```

<a id="sym-707229"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 962 · function

```
int cv::v_signmask(const v_int8x16 & a)
```

AST · строки 962–963

```
963 Возвращает v_signmask(v_reinterpret_as_u8(a))
```

<a id="sym-707230"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 965 · function

```
int cv::v_signmask(const v_int16x8 & a)
```

AST · строки 965–969

```
967 Объявляет — static const vec_uchar16 qperm = {112, 96, 80, 64, 48, 32, 16, 0, 128, 128, 128, 128, 128, 128, 128, 128};
968 Возвращает vec_extract((vec_int4)vec_vbpermq(v_reinterpret_as_u8(a).val, qperm), 2)
```

<a id="sym-707231"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 970 · function

```
int cv::v_signmask(const v_uint16x8 & a)
```

AST · строки 970–971

```
971 Возвращает v_signmask(v_reinterpret_as_s16(a))
```

<a id="sym-707232"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 973 · function

```
int cv::v_signmask(const v_int32x4 & a)
```

AST · строки 973–977

```
975 Объявляет — static const vec_uchar16 qperm = {96, 64, 32, 0, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128, 128};
976 Возвращает vec_extract((vec_int4)vec_vbpermq(v_reinterpret_as_u8(a).val, qperm), 2)
```

<a id="sym-707233"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 978 · function

```
int cv::v_signmask(const v_uint32x4 & a)
```

AST · строки 978–979

```
979 Возвращает v_signmask(v_reinterpret_as_s32(a))
```

<a id="sym-707234"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 980 · function

```
int cv::v_signmask(const v_float32x4 & a)
```

AST · строки 980–981

```
981 Возвращает v_signmask(v_reinterpret_as_s32(a))
```

<a id="sym-707235"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 983 · function

```
int cv::v_signmask(const v_int64x2 & a)
```

AST с фрагментами · строки 983–987

```
985 Фрагмент с неоднозначным синтаксисом — VSX_UNUSED(const vec_dword2)
985 Записывает в sv значение vec_sr(a.val, vec_udword2_sp(63))
986 Возвращает (int)vec_extract(sv, 0) | (int)vec_extract(sv, 1) << 1
```

<a id="sym-707236"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 988 · function

```
int cv::v_signmask(const v_uint64x2 & a)
```

AST · строки 988–989

```
989 Возвращает v_signmask(v_reinterpret_as_s64(a))
```

<a id="sym-707237"></a>

## cv::v_signmask

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 990 · function

```
int cv::v_signmask(const v_float64x2 & a)
```

AST · строки 990–991

```
991 Возвращает v_signmask(v_reinterpret_as_s64(a))
```

<a id="sym-707238"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 993 · function

```
int cv::v_scan_forward(const v_int8x16 & a)
```

AST · строки 993–993

```
993 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-707239"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 994 · function

```
int cv::v_scan_forward(const v_uint8x16 & a)
```

AST · строки 994–994

```
994 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-707240"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 995 · function

```
int cv::v_scan_forward(const v_int16x8 & a)
```

AST · строки 995–995

```
995 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-707241"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 996 · function

```
int cv::v_scan_forward(const v_uint16x8 & a)
```

AST · строки 996–996

```
996 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-707242"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 997 · function

```
int cv::v_scan_forward(const v_int32x4 & a)
```

AST · строки 997–997

```
997 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-707243"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 998 · function

```
int cv::v_scan_forward(const v_uint32x4 & a)
```

AST · строки 998–998

```
998 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-707244"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 999 · function

```
int cv::v_scan_forward(const v_float32x4 & a)
```

AST · строки 999–999

```
999 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-707245"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1000 · function

```
int cv::v_scan_forward(const v_int64x2 & a)
```

AST · строки 1000–1000

```
1000 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-707246"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1001 · function

```
int cv::v_scan_forward(const v_uint64x2 & a)
```

AST · строки 1001–1001

```
1001 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-707247"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1002 · function

```
int cv::v_scan_forward(const v_float64x2 & a)
```

AST · строки 1002–1002

```
1002 Возвращает trailingZeros32(v_signmask(a))
```

<a id="sym-707248"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1005 · function

```
bool cv::v_check_all(const _Tpvec & a)
```

AST · строки 1005–1006

```
1006 Возвращает vec_all_lt(a.val, _Tpvec::zero().val)
```

<a id="sym-707249"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1007 · function

```
bool cv::v_check_all(const v_uint8x16 & a)
```

AST · строки 1007–1008

```
1008 Возвращает v_check_all(v_reinterpret_as_s8(a))
```

<a id="sym-707250"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1009 · function

```
bool cv::v_check_all(const v_uint16x8 & a)
```

AST · строки 1009–1010

```
1010 Возвращает v_check_all(v_reinterpret_as_s16(a))
```

<a id="sym-707251"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1011 · function

```
bool cv::v_check_all(const v_uint32x4 & a)
```

AST · строки 1011–1012

```
1012 Возвращает v_check_all(v_reinterpret_as_s32(a))
```

<a id="sym-707252"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1013 · function

```
bool cv::v_check_all(const v_uint64x2 & a)
```

AST · строки 1013–1014

```
1014 Возвращает v_check_all(v_reinterpret_as_s64(a))
```

<a id="sym-707253"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1015 · function

```
bool cv::v_check_all(const v_float32x4 & a)
```

AST · строки 1015–1016

```
1016 Возвращает v_check_all(v_reinterpret_as_s32(a))
```

<a id="sym-707254"></a>

## cv::v_check_all

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1017 · function

```
bool cv::v_check_all(const v_float64x2 & a)
```

AST · строки 1017–1018

```
1018 Возвращает v_check_all(v_reinterpret_as_s64(a))
```

<a id="sym-707255"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1021 · function

```
bool cv::v_check_any(const _Tpvec & a)
```

AST · строки 1021–1022

```
1022 Возвращает vec_any_lt(a.val, _Tpvec::zero().val)
```

<a id="sym-707256"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1023 · function

```
bool cv::v_check_any(const v_uint8x16 & a)
```

AST · строки 1023–1024

```
1024 Возвращает v_check_any(v_reinterpret_as_s8(a))
```

<a id="sym-707257"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1025 · function

```
bool cv::v_check_any(const v_uint16x8 & a)
```

AST · строки 1025–1026

```
1026 Возвращает v_check_any(v_reinterpret_as_s16(a))
```

<a id="sym-707258"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1027 · function

```
bool cv::v_check_any(const v_uint32x4 & a)
```

AST · строки 1027–1028

```
1028 Возвращает v_check_any(v_reinterpret_as_s32(a))
```

<a id="sym-707259"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1029 · function

```
bool cv::v_check_any(const v_uint64x2 & a)
```

AST · строки 1029–1030

```
1030 Возвращает v_check_any(v_reinterpret_as_s64(a))
```

<a id="sym-707260"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1031 · function

```
bool cv::v_check_any(const v_float32x4 & a)
```

AST · строки 1031–1032

```
1032 Возвращает v_check_any(v_reinterpret_as_s32(a))
```

<a id="sym-707261"></a>

## cv::v_check_any

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1033 · function

```
bool cv::v_check_any(const v_float64x2 & a)
```

AST · строки 1033–1034

```
1034 Возвращает v_check_any(v_reinterpret_as_s64(a))
```

<a id="sym-707262"></a>

## cv::v_sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1039 · function

```
v_float32x4 cv::v_sqrt(const v_float32x4 & x)
```

AST · строки 1039–1040

```
1040 Возвращает v_float32x4(vec_sqrt(x.val))
```

<a id="sym-707263"></a>

## cv::v_sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1041 · function

```
v_float64x2 cv::v_sqrt(const v_float64x2 & x)
```

AST · строки 1041–1042

```
1042 Возвращает v_float64x2(vec_sqrt(x.val))
```

<a id="sym-707264"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1044 · function

```
v_float32x4 cv::v_invsqrt(const v_float32x4 & x)
```

AST · строки 1044–1045

```
1045 Возвращает v_float32x4(vec_rsqrt(x.val))
```

<a id="sym-707265"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1046 · function

```
v_float64x2 cv::v_invsqrt(const v_float64x2 & x)
```

AST · строки 1046–1047

```
1047 Возвращает v_float64x2(vec_rsqrt(x.val))
```

<a id="sym-707266"></a>

## cv::OPENCV_HAL_IMPL_VSX_MULADD

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1060 · function

```
v_float32x4 cv::OPENCV_HAL_IMPL_VSX_MULADD(v_float64x2)
```

Границы Ctags · строки 1060–1063

```
1063 Возвращает a * b + c
```

<a id="sym-707267"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1068 · function

```
v_uint8x16 cv::v_abs(const v_int8x16 & x)
```

AST · строки 1068–1069

```
1069 Возвращает v_uint8x16(vec_uchar16_c(vec_abs(x.val)))
```

<a id="sym-707268"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1071 · function

```
v_uint16x8 cv::v_abs(const v_int16x8 & x)
```

AST · строки 1071–1072

```
1072 Возвращает v_uint16x8(vec_ushort8_c(vec_abs(x.val)))
```

<a id="sym-707269"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1074 · function

```
v_uint32x4 cv::v_abs(const v_int32x4 & x)
```

AST · строки 1074–1075

```
1075 Возвращает v_uint32x4(vec_uint4_c(vec_abs(x.val)))
```

<a id="sym-707270"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1077 · function

```
v_float32x4 cv::v_abs(const v_float32x4 & x)
```

AST · строки 1077–1078

```
1078 Возвращает v_float32x4(vec_abs(x.val))
```

<a id="sym-707271"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1080 · function

```
v_float64x2 cv::v_abs(const v_float64x2 & x)
```

AST · строки 1080–1081

```
1081 Возвращает v_float64x2(vec_abs(x.val))
```

<a id="sym-707272"></a>

## cv::OPENCV_HAL_IMPL_VSX_BIN_FUNC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1085 · function

```
cv::OPENCV_HAL_IMPL_VSX_BIN_FUNC(v_absdiff,vec_absd)
```

Границы Ctags · строки 1085–1088

```
1088 Возвращает v_reinterpret_as_u8(v_sub_wrap(v_max(a, b), v_min(a, b)))
```

<a id="sym-707273"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1089 · function

```
v_uint16x8 cv::v_absdiff(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1089–1090

```
1090 Возвращает v_reinterpret_as_u16(v_sub_wrap(v_max(a, b), v_min(a, b)))
```

<a id="sym-707274"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1091 · function

```
v_uint32x4 cv::v_absdiff(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 1091–1092

```
1092 Возвращает v_reinterpret_as_u32(v_max(a, b) - v_min(a, b))
```

<a id="sym-707275"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1094 · function

```
v_float32x4 cv::v_absdiff(const v_float32x4 & a,const v_float32x4 & b)
```

Возвращает результат v_abs с аргументами a - b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1094–1095

```
1095 Возвращает v_abs(a - b)
```

<a id="sym-707276"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1096 · function

```
v_float64x2 cv::v_absdiff(const v_float64x2 & a,const v_float64x2 & b)
```

Возвращает результат v_abs с аргументами a - b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1096–1097

```
1097 Возвращает v_abs(a - b)
```

<a id="sym-707277"></a>

## cv::v_absdiffs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1100 · function

```
v_int8x16 cv::v_absdiffs(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 1100–1101

```
1101 Возвращает v_int8x16(vec_abss(vec_subs(a.val, b.val)))
```

<a id="sym-707278"></a>

## cv::v_absdiffs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1102 · function

```
v_int16x8 cv::v_absdiffs(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1102–1103

```
1103 Возвращает v_int16x8(vec_abss(vec_subs(a.val, b.val)))
```

<a id="sym-707279"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1108 · function

```
v_int32x4 cv::v_round(const v_float32x4 & a)
```

AST · строки 1108–1109

```
1109 Возвращает v_int32x4(vec_cts(vec_rint(a.val)))
```

<a id="sym-707280"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1111 · function

```
v_int32x4 cv::v_round(const v_float64x2 & a)
```

AST · строки 1111–1112

```
1112 Возвращает v_int32x4(vec_mergesqo(vec_ctso(vec_rint(a.val)), vec_int4_z))
```

<a id="sym-707281"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1114 · function

```
v_int32x4 cv::v_round(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1114–1115

```
1115 Возвращает v_int32x4(vec_mergesqo(vec_ctso(vec_rint(a.val)), vec_ctso(vec_rint(b.val))))
```

<a id="sym-707282"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1117 · function

```
v_int32x4 cv::v_floor(const v_float32x4 & a)
```

AST · строки 1117–1118

```
1118 Возвращает v_int32x4(vec_cts(vec_floor(a.val)))
```

<a id="sym-707283"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1120 · function

```
v_int32x4 cv::v_floor(const v_float64x2 & a)
```

AST · строки 1120–1121

```
1121 Возвращает v_int32x4(vec_mergesqo(vec_ctso(vec_floor(a.val)), vec_int4_z))
```

<a id="sym-707284"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1123 · function

```
v_int32x4 cv::v_ceil(const v_float32x4 & a)
```

AST · строки 1123–1124

```
1124 Возвращает v_int32x4(vec_cts(vec_ceil(a.val)))
```

<a id="sym-707285"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1126 · function

```
v_int32x4 cv::v_ceil(const v_float64x2 & a)
```

AST · строки 1126–1127

```
1127 Возвращает v_int32x4(vec_mergesqo(vec_ctso(vec_ceil(a.val)), vec_int4_z))
```

<a id="sym-707286"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1129 · function

```
v_int32x4 cv::v_trunc(const v_float32x4 & a)
```

AST · строки 1129–1130

```
1130 Возвращает v_int32x4(vec_cts(a.val))
```

<a id="sym-707287"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1132 · function

```
v_int32x4 cv::v_trunc(const v_float64x2 & a)
```

AST · строки 1132–1133

```
1133 Возвращает v_int32x4(vec_mergesqo(vec_ctso(a.val), vec_int4_z))
```

<a id="sym-707288"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1136 · function

```
v_float32x4 cv::v_cvt_f32(const v_int32x4 & a)
```

AST · строки 1136–1137

```
1137 Возвращает v_float32x4(vec_ctf(a.val))
```

<a id="sym-707289"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1139 · function

```
v_float32x4 cv::v_cvt_f32(const v_float64x2 & a)
```

AST · строки 1139–1140

```
1140 Возвращает v_float32x4(vec_mergesqo(vec_cvfo(a.val), vec_float4_z))
```

<a id="sym-707290"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1142 · function

```
v_float32x4 cv::v_cvt_f32(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1142–1143

```
1143 Возвращает v_float32x4(vec_mergesqo(vec_cvfo(a.val), vec_cvfo(b.val)))
```

<a id="sym-707291"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1145 · function

```
v_float64x2 cv::v_cvt_f64(const v_int32x4 & a)
```

AST · строки 1145–1146

```
1146 Возвращает v_float64x2(vec_ctdo(vec_mergeh(a.val, a.val)))
```

<a id="sym-707292"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1148 · function

```
v_float64x2 cv::v_cvt_f64_high(const v_int32x4 & a)
```

AST · строки 1148–1149

```
1149 Возвращает v_float64x2(vec_ctdo(vec_mergel(a.val, a.val)))
```

<a id="sym-707293"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1151 · function

```
v_float64x2 cv::v_cvt_f64(const v_float32x4 & a)
```

AST · строки 1151–1152

```
1152 Возвращает v_float64x2(vec_cvfo(vec_mergeh(a.val, a.val)))
```

<a id="sym-707294"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1154 · function

```
v_float64x2 cv::v_cvt_f64_high(const v_float32x4 & a)
```

AST · строки 1154–1155

```
1155 Возвращает v_float64x2(vec_cvfo(vec_mergel(a.val, a.val)))
```

<a id="sym-707295"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1157 · function

```
v_float64x2 cv::v_cvt_f64(const v_int64x2 & a)
```

AST · строки 1157–1158

```
1158 Возвращает v_float64x2(vec_ctd(a.val))
```

<a id="sym-707296"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1162 · function

```
v_int8x16 cv::v_lut(const schar * tab,const int * idx)
```

Возвращает результат v_int8x16 с аргументами tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]], tab[idx[4]], tab[idx[5]], tab[idx[6]], tab[idx[7]], tab[idx[8]], tab[idx[9]], tab[idx[10]], tab[idx[11]], tab[idx[12]], tab[idx[13]], tab[idx[14]], tab[idx[15]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1162–1166

```
1164 Возвращает v_int8x16(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]], tab[idx[4]], tab[idx[5]], tab[idx[6]], tab[idx[7]], tab[idx[8]], tab[idx[9]], tab[idx[10]], tab[idx[11]], tab[idx[12]], tab[idx[13]], tab[idx[14]], tab[idx[15]])
```

<a id="sym-707297"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1167 · function

```
v_int8x16 cv::v_lut_pairs(const schar * tab,const int * idx)
```

AST · строки 1167–1171

```
1169 Возвращает v_reinterpret_as_s8(v_int16x8(*(const short*)(tab+idx[0]), *(const short*)(tab+idx[1]), *(const short*)(tab+idx[2]), *(const short*)(tab+idx[3]), *(const short*)(tab+idx[4]), *(const short*)(tab+idx[5]), *(const short*)(tab+idx[6]), *(const short*)(tab+idx[7])))
```

<a id="sym-707298"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1172 · function

```
v_int8x16 cv::v_lut_quads(const schar * tab,const int * idx)
```

AST · строки 1172–1175

```
1174 Возвращает v_reinterpret_as_s8(v_int32x4(*(const int*)(tab+idx[0]), *(const int*)(tab+idx[1]), *(const int*)(tab+idx[2]), *(const int*)(tab+idx[3])))
```

<a id="sym-707299"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1176 · function

```
v_uint8x16 cv::v_lut(const uchar * tab,const int * idx)
```

AST · строки 1176–1176

```
1176 Возвращает v_reinterpret_as_u8(v_lut((const schar*)tab, idx))
```

<a id="sym-707300"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1177 · function

```
v_uint8x16 cv::v_lut_pairs(const uchar * tab,const int * idx)
```

AST · строки 1177–1177

```
1177 Возвращает v_reinterpret_as_u8(v_lut_pairs((const schar*)tab, idx))
```

<a id="sym-707301"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1178 · function

```
v_uint8x16 cv::v_lut_quads(const uchar * tab,const int * idx)
```

AST · строки 1178–1178

```
1178 Возвращает v_reinterpret_as_u8(v_lut_quads((const schar*)tab, idx))
```

<a id="sym-707302"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1180 · function

```
v_int16x8 cv::v_lut(const short * tab,const int * idx)
```

Возвращает результат v_int16x8 с аргументами tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]], tab[idx[4]], tab[idx[5]], tab[idx[6]], tab[idx[7]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1180–1183

```
1182 Возвращает v_int16x8(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]], tab[idx[4]], tab[idx[5]], tab[idx[6]], tab[idx[7]])
```

<a id="sym-707303"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1184 · function

```
v_int16x8 cv::v_lut_pairs(const short * tab,const int * idx)
```

AST · строки 1184–1187

```
1186 Возвращает v_reinterpret_as_s16(v_int32x4(*(const int*)(tab + idx[0]), *(const int*)(tab + idx[1]), *(const int*)(tab + idx[2]), *(const int*)(tab + idx[3])))
```

<a id="sym-707304"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1188 · function

```
v_int16x8 cv::v_lut_quads(const short * tab,const int * idx)
```

AST · строки 1188–1191

```
1190 Возвращает v_reinterpret_as_s16(v_int64x2(*(const int64*)(tab + idx[0]), *(const int64*)(tab + idx[1])))
```

<a id="sym-707305"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1192 · function

```
v_uint16x8 cv::v_lut(const ushort * tab,const int * idx)
```

AST · строки 1192–1192

```
1192 Возвращает v_reinterpret_as_u16(v_lut((const short*)tab, idx))
```

<a id="sym-707306"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1193 · function

```
v_uint16x8 cv::v_lut_pairs(const ushort * tab,const int * idx)
```

AST · строки 1193–1193

```
1193 Возвращает v_reinterpret_as_u16(v_lut_pairs((const short*)tab, idx))
```

<a id="sym-707307"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1194 · function

```
v_uint16x8 cv::v_lut_quads(const ushort * tab,const int * idx)
```

AST · строки 1194–1194

```
1194 Возвращает v_reinterpret_as_u16(v_lut_quads((const short*)tab, idx))
```

<a id="sym-707308"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1196 · function

```
v_int32x4 cv::v_lut(const int * tab,const int * idx)
```

Возвращает результат v_int32x4 с аргументами tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1196–1199

```
1198 Возвращает v_int32x4(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]])
```

<a id="sym-707309"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1200 · function

```
v_int32x4 cv::v_lut_pairs(const int * tab,const int * idx)
```

AST · строки 1200–1203

```
1202 Возвращает v_reinterpret_as_s32(v_int64x2(*(const int64*)(tab + idx[0]), *(const int64*)(tab + idx[1])))
```

<a id="sym-707310"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1204 · function

```
v_int32x4 cv::v_lut_quads(const int * tab,const int * idx)
```

AST · строки 1204–1207

```
1206 Возвращает v_int32x4(vsx_ld(0, tab + idx[0]))
```

<a id="sym-707311"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1208 · function

```
v_uint32x4 cv::v_lut(const unsigned * tab,const int * idx)
```

AST · строки 1208–1208

```
1208 Возвращает v_reinterpret_as_u32(v_lut((const int*)tab, idx))
```

<a id="sym-707312"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1209 · function

```
v_uint32x4 cv::v_lut_pairs(const unsigned * tab,const int * idx)
```

AST · строки 1209–1209

```
1209 Возвращает v_reinterpret_as_u32(v_lut_pairs((const int*)tab, idx))
```

<a id="sym-707313"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1210 · function

```
v_uint32x4 cv::v_lut_quads(const unsigned * tab,const int * idx)
```

AST · строки 1210–1210

```
1210 Возвращает v_reinterpret_as_u32(v_lut_quads((const int*)tab, idx))
```

<a id="sym-707314"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1212 · function

```
v_int64x2 cv::v_lut(const int64_t * tab,const int * idx)
```

Возвращает результат v_int64x2 с аргументами tab[idx[0]], tab[idx[1]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1212–1215

```
1214 Возвращает v_int64x2(tab[idx[0]], tab[idx[1]])
```

<a id="sym-707315"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1216 · function

```
v_int64x2 cv::v_lut_pairs(const int64_t * tab,const int * idx)
```

AST · строки 1216–1219

```
1218 Возвращает v_int64x2(vsx_ld2(0, tab + idx[0]))
```

<a id="sym-707316"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1220 · function

```
v_uint64x2 cv::v_lut(const uint64_t * tab,const int * idx)
```

AST · строки 1220–1220

```
1220 Возвращает v_reinterpret_as_u64(v_lut((const int64_t *)tab, idx))
```

<a id="sym-707317"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1221 · function

```
v_uint64x2 cv::v_lut_pairs(const uint64_t * tab,const int * idx)
```

AST · строки 1221–1221

```
1221 Возвращает v_reinterpret_as_u64(v_lut_pairs((const int64_t *)tab, idx))
```

<a id="sym-707318"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1223 · function

```
v_float32x4 cv::v_lut(const float * tab,const int * idx)
```

Возвращает результат v_float32x4 с аргументами tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1223–1226

```
1225 Возвращает v_float32x4(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]])
```

<a id="sym-707319"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1227 · function

```
v_float32x4 cv::v_lut_pairs(const float * tab,const int * idx)
```

AST · строки 1227–1227

```
1227 Возвращает v_reinterpret_as_f32(v_lut_pairs((const int*)tab, idx))
```

<a id="sym-707320"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1228 · function

```
v_float32x4 cv::v_lut_quads(const float * tab,const int * idx)
```

Возвращает результат v_load с аргументами tab + *idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1228–1228

```
1228 Возвращает v_load(tab + *idx)
```

<a id="sym-707321"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1230 · function

```
v_float64x2 cv::v_lut(const double * tab,const int * idx)
```

Возвращает результат v_float64x2 с аргументами tab[idx[0]], tab[idx[1]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1230–1233

```
1232 Возвращает v_float64x2(tab[idx[0]], tab[idx[1]])
```

<a id="sym-707322"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1234 · function

```
v_float64x2 cv::v_lut_pairs(const double * tab,const int * idx)
```

Возвращает результат v_load с аргументами tab + *idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1234–1234

```
1234 Возвращает v_load(tab + *idx)
```

<a id="sym-707323"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1236 · function

```
v_int32x4 cv::v_lut(const int * tab,const v_int32x4 & idxvec)
```

AST · строки 1236–1245

```
1238 Объявляет — const int idx[4] = { vec_extract(idxvec.val, 0), vec_extract(idxvec.val, 1), vec_extract(idxvec.val, 2), vec_extract(idxvec.val, 3) };
1244 Возвращает v_int32x4(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]])
```

<a id="sym-707324"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1247 · function

```
v_uint32x4 cv::v_lut(const unsigned * tab,const v_int32x4 & idxvec)
```

AST · строки 1247–1256

```
1249 Объявляет — const int idx[4] = { vec_extract(idxvec.val, 0), vec_extract(idxvec.val, 1), vec_extract(idxvec.val, 2), vec_extract(idxvec.val, 3) };
1255 Возвращает v_uint32x4(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]])
```

<a id="sym-707325"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1258 · function

```
v_float32x4 cv::v_lut(const float * tab,const v_int32x4 & idxvec)
```

AST · строки 1258–1267

```
1260 Объявляет — const int idx[4] = { vec_extract(idxvec.val, 0), vec_extract(idxvec.val, 1), vec_extract(idxvec.val, 2), vec_extract(idxvec.val, 3) };
1266 Возвращает v_float32x4(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]])
```

<a id="sym-707326"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1269 · function

```
v_float64x2 cv::v_lut(const double * tab,const v_int32x4 & idxvec)
```

AST · строки 1269–1276

```
1271 Объявляет — const int idx[2] = { vec_extract(idxvec.val, 0), vec_extract(idxvec.val, 1) };
1275 Возвращает v_float64x2(tab[idx[0]], tab[idx[1]])
```

<a id="sym-707327"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1278 · function

```
void cv::v_lut_deinterleave(const float * tab,const v_int32x4 & idxvec,v_float32x4 & x,v_float32x4 & y)
```

AST · строки 1278–1288

```
1280 Объявляет — vec_float4 xy0 = vec_ld_l8(tab + vec_extract(idxvec.val, 0));
1281 Объявляет — vec_float4 xy1 = vec_ld_l8(tab + vec_extract(idxvec.val, 1));
1282 Объявляет — vec_float4 xy2 = vec_ld_l8(tab + vec_extract(idxvec.val, 2));
1283 Объявляет — vec_float4 xy3 = vec_ld_l8(tab + vec_extract(idxvec.val, 3));
1284 Объявляет — vec_float4 xy02 = vec_mergeh(xy0, xy2);
1285 Объявляет — vec_float4 xy13 = vec_mergeh(xy1, xy3);
1286 Записывает в x.val значение vec_mergeh(xy02, xy13)
1287 Записывает в y.val значение vec_mergel(xy02, xy13)
```

<a id="sym-707328"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1289 · function

```
void cv::v_lut_deinterleave(const double * tab,const v_int32x4 & idxvec,v_float64x2 & x,v_float64x2 & y)
```

AST · строки 1289–1295

```
1291 Объявляет — vec_double2 xy0 = vsx_ld(vec_extract(idxvec.val, 0), tab);
1292 Объявляет — vec_double2 xy1 = vsx_ld(vec_extract(idxvec.val, 1), tab);
1293 Записывает в x.val значение vec_mergeh(xy0, xy1)
1294 Записывает в y.val значение vec_mergel(xy0, xy1)
```

<a id="sym-707329"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1297 · function

```
v_int8x16 cv::v_interleave_pairs(const v_int8x16 & vec)
```

AST · строки 1297–1301

```
1299 Объявляет — static const vec_uchar16 perm = {0, 2, 1, 3, 4, 6, 5, 7, 8, 10, 9, 11, 12, 14, 13, 15};
1300 Возвращает v_int8x16(vec_perm(vec.val, vec.val, perm))
```

<a id="sym-707330"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1302 · function

```
v_uint8x16 cv::v_interleave_pairs(const v_uint8x16 & vec)
```

AST · строки 1302–1303

```
1303 Возвращает v_reinterpret_as_u8(v_interleave_pairs(v_reinterpret_as_s8(vec)))
```

<a id="sym-707331"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1305 · function

```
v_int8x16 cv::v_interleave_quads(const v_int8x16 & vec)
```

AST · строки 1305–1309

```
1307 Объявляет — static const vec_uchar16 perm = {0, 4, 1, 5, 2, 6, 3, 7, 8, 12, 9, 13, 10, 14, 11, 15};
1308 Возвращает v_int8x16(vec_perm(vec.val, vec.val, perm))
```

<a id="sym-707332"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1310 · function

```
v_uint8x16 cv::v_interleave_quads(const v_uint8x16 & vec)
```

AST · строки 1310–1311

```
1311 Возвращает v_reinterpret_as_u8(v_interleave_quads(v_reinterpret_as_s8(vec)))
```

<a id="sym-707333"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1313 · function

```
v_int16x8 cv::v_interleave_pairs(const v_int16x8 & vec)
```

AST · строки 1313–1317

```
1315 Объявляет — static const vec_uchar16 perm = {0,1, 4,5, 2,3, 6,7, 8,9, 12,13, 10,11, 14,15};
1316 Возвращает v_int16x8(vec_perm(vec.val, vec.val, perm))
```

<a id="sym-707334"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1318 · function

```
v_uint16x8 cv::v_interleave_pairs(const v_uint16x8 & vec)
```

AST · строки 1318–1319

```
1319 Возвращает v_reinterpret_as_u16(v_interleave_pairs(v_reinterpret_as_s16(vec)))
```

<a id="sym-707335"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1321 · function

```
v_int16x8 cv::v_interleave_quads(const v_int16x8 & vec)
```

AST · строки 1321–1325

```
1323 Объявляет — static const vec_uchar16 perm = {0,1, 8,9, 2,3, 10,11, 4,5, 12,13, 6,7, 14,15};
1324 Возвращает v_int16x8(vec_perm(vec.val, vec.val, perm))
```

<a id="sym-707336"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1326 · function

```
v_uint16x8 cv::v_interleave_quads(const v_uint16x8 & vec)
```

AST · строки 1326–1327

```
1327 Возвращает v_reinterpret_as_u16(v_interleave_quads(v_reinterpret_as_s16(vec)))
```

<a id="sym-707337"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1329 · function

```
v_int32x4 cv::v_interleave_pairs(const v_int32x4 & vec)
```

AST · строки 1329–1333

```
1331 Объявляет — static const vec_uchar16 perm = {0,1,2,3, 8,9,10,11, 4,5,6,7, 12,13,14,15};
1332 Возвращает v_int32x4(vec_perm(vec.val, vec.val, perm))
```

<a id="sym-707338"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1334 · function

```
v_uint32x4 cv::v_interleave_pairs(const v_uint32x4 & vec)
```

AST · строки 1334–1335

```
1335 Возвращает v_reinterpret_as_u32(v_interleave_pairs(v_reinterpret_as_s32(vec)))
```

<a id="sym-707339"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1336 · function

```
v_float32x4 cv::v_interleave_pairs(const v_float32x4 & vec)
```

AST · строки 1336–1337

```
1337 Возвращает v_reinterpret_as_f32(v_interleave_pairs(v_reinterpret_as_s32(vec)))
```

<a id="sym-707340"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1339 · function

```
v_int8x16 cv::v_pack_triplets(const v_int8x16 & vec)
```

AST · строки 1339–1343

```
1341 Объявляет — static const vec_uchar16 perm = {0, 1, 2, 4, 5, 6, 8, 9, 10, 12, 13, 14, 15, 15, 15, 15};
1342 Возвращает v_int8x16(vec_perm(vec.val, vec.val, perm))
```

<a id="sym-707341"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1344 · function

```
v_uint8x16 cv::v_pack_triplets(const v_uint8x16 & vec)
```

AST · строки 1344–1345

```
1345 Возвращает v_reinterpret_as_u8(v_pack_triplets(v_reinterpret_as_s8(vec)))
```

<a id="sym-707342"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1347 · function

```
v_int16x8 cv::v_pack_triplets(const v_int16x8 & vec)
```

AST · строки 1347–1351

```
1349 Объявляет — static const vec_uchar16 perm = {0,1, 2,3, 4,5, 8,9, 10,11, 12,13, 14,15, 14,15};
1350 Возвращает v_int16x8(vec_perm(vec.val, vec.val, perm))
```

<a id="sym-707343"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1352 · function

```
v_uint16x8 cv::v_pack_triplets(const v_uint16x8 & vec)
```

AST · строки 1352–1353

```
1353 Возвращает v_reinterpret_as_u16(v_pack_triplets(v_reinterpret_as_s16(vec)))
```

<a id="sym-707344"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1355 · function

```
v_int32x4 cv::v_pack_triplets(const v_int32x4 & vec)
```

AST · строки 1355–1356

```
1356 Возвращает vec
```

<a id="sym-707345"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1357 · function

```
v_uint32x4 cv::v_pack_triplets(const v_uint32x4 & vec)
```

AST · строки 1357–1358

```
1358 Возвращает vec
```

<a id="sym-707346"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1359 · function

```
v_float32x4 cv::v_pack_triplets(const v_float32x4 & vec)
```

AST · строки 1359–1360

```
1360 Возвращает vec
```

<a id="sym-707347"></a>

## cv::v_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1364 · function

```
v_float32x4 cv::v_load_expand(const float16_t * ptr)
```

AST · строки 1364–1389

```
1366 Объявляет — vec_ushort8 vf16 = vec_ld_l8((const ushort*)ptr);
1367 Ветка препроцессора — #if CV_VSX3 && defined(vec_extract_fp_from_shorth)
1368   Возвращает v_float32x4(vec_extract_fp_from_shorth(vf16))
1369   Ветка препроцессора — #elif CV_VSX3 && !defined(CV_COMPILER_VSX_BROKEN_ASM)
1370     Объявляет — vec_float4 vf32;
1371     Операция — __asm__ __volatile__ ("xvcvhpsp %x0,%x1" : "=wa" (vf32) : "wa" (vec_mergeh(vf16, vf16)))
1372     Возвращает v_float32x4(vf32)
1373     Ветка препроцессора — #else
1374       Объявляет — const vec_int4 z = vec_int4_z, delta = vec_int4_sp(0x38000000);
1375       Объявляет — const vec_int4 signmask = vec_int4_sp(0x80000000);
1376       Объявляет — const vec_int4 maxexp = vec_int4_sp(0x7c000000);
1377       Объявляет — const vec_float4 deltaf = vec_float4_c(vec_int4_sp(0x38800000));
1379       Объявляет — vec_int4 bits = vec_int4_c(vec_mergeh(vec_short8_c(z), vec_short8_c(vf16)));
1380       Объявляет — vec_int4 e = vec_and(bits, maxexp), sign = vec_and(bits, signmask);
1381       Объявляет — vec_int4 t = vec_add(vec_sr(vec_xor(bits, sign), vec_uint4_sp(3)), delta);
1382       Объявляет — vec_int4 zt = vec_int4_c(vec_sub(vec_float4_c(vec_add(t, vec_int4_sp(1 << 23))), deltaf));
1384       Записывает в t значение vec_add(t, vec_and(delta, vec_cmpeq(maxexp, e)))
1385       Объявляет — vec_bint4 zmask = vec_cmpeq(e, z);
1386       Объявляет — vec_int4 ft = vec_sel(t, zt, zmask);
1387       Возвращает v_float32x4(vec_float4_c(vec_or(ft, sign)))
```

<a id="sym-707348"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1391 · function

```
void cv::v_pack_store(float16_t * ptr,const v_float32x4 & v)
```

AST · строки 1391–1420

```
1394 Ветка препроцессора — #if CV_VSX3 && !defined(CV_COMPILER_VSX_BROKEN_ASM)
1395   Объявляет — vec_ushort8 vf16;
1396   Операция — __asm__ __volatile__ ("xvcvsphp %x0,%x1" : "=wa" (vf16) : "wa" (v.val))
1397   Вызывает vec_st_l8(vec_mergesqe(vf16, vf16), ptr)
1398   Ветка препроцессора — #else
1399     Объявляет — const vec_int4 signmask = vec_int4_sp(0x80000000);
1400     Объявляет — const vec_int4 rval = vec_int4_sp(0x3f000000);
1402     Объявляет — vec_int4 t = vec_int4_c(v.val);
1403     Объявляет — vec_int4 sign = vec_sra(vec_and(t, signmask), vec_uint4_sp(16));
1404     Записывает в t значение vec_and(vec_nor(signmask, signmask), t)
1406     Объявляет — vec_bint4 finitemask = vec_cmpgt(vec_int4_sp(0x47800000), t);
1407     Объявляет — vec_bint4 isnan = vec_cmpgt(t, vec_int4_sp(0x7f800000));
1408     Объявляет — vec_int4 naninf = vec_sel(vec_int4_sp(0x7c00), vec_int4_sp(0x7e00), isnan);
1409     Объявляет — vec_bint4 tinymask = vec_cmpgt(vec_int4_sp(0x38800000), t);
1410     Объявляет — vec_int4 tt = vec_int4_c(vec_add(vec_float4_c(t), vec_float4_c(rval)));
1411     Записывает в tt значение vec_sub(tt, rval)
1412     Объявляет — vec_int4 odd = vec_and(vec_sr(t, vec_uint4_sp(13)), vec_int4_sp(1));
1413     Объявляет — vec_int4 nt = vec_add(t, vec_int4_sp(0xc8000fff));
1414     Записывает в nt значение vec_sr(vec_add(nt, odd), vec_uint4_sp(13))
1415     Записывает в t значение vec_sel(nt, tt, tinymask)
1416     Записывает в t значение vec_sel(naninf, t, finitemask)
1417     Записывает в t значение vec_or(t, sign)
1418     Вызывает vec_st_l8(vec_packs(t, t), ptr)
```

<a id="sym-707349"></a>

## cv::v_cleanup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1422 · function

```
void cv::v_cleanup()
```

AST · строки 1422–1422

```
1422 Пустое тело функции.
```

<a id="sym-707350"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1432 · function

```
v_int32x4 cv::v_dotprod(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1432–1433

```
1433 Возвращает v_int32x4(vec_msum(a.val, b.val, vec_int4_z))
```

<a id="sym-707351"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1434 · function

```
v_int32x4 cv::v_dotprod(const v_int16x8 & a,const v_int16x8 & b,const v_int32x4 & c)
```

AST · строки 1434–1435

```
1435 Возвращает v_int32x4(vec_msum(a.val, b.val, c.val))
```

<a id="sym-707352"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1438 · function

```
v_int64x2 cv::v_dotprod(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 1438–1443

```
1440 Объявляет — vec_dword2 even = vec_mule(a.val, b.val);
1441 Объявляет — vec_dword2 odd = vec_mulo(a.val, b.val);
1442 Возвращает v_int64x2(vec_add(even, odd))
```

<a id="sym-707353"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1444 · function

```
v_int64x2 cv::v_dotprod(const v_int32x4 & a,const v_int32x4 & b,const v_int64x2 & c)
```

AST · строки 1444–1445

```
1445 Возвращает v_dotprod(a, b) + c
```

<a id="sym-707354"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1448 · function

```
v_uint32x4 cv::v_dotprod_expand(const v_uint8x16 & a,const v_uint8x16 & b,const v_uint32x4 & c)
```

AST · строки 1448–1449

```
1449 Возвращает v_uint32x4(vec_msum(a.val, b.val, c.val))
```

<a id="sym-707355"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1450 · function

```
v_uint32x4 cv::v_dotprod_expand(const v_uint8x16 & a,const v_uint8x16 & b)
```

AST · строки 1450–1451

```
1451 Возвращает v_uint32x4(vec_msum(a.val, b.val, vec_uint4_z))
```

<a id="sym-707356"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1453 · function

```
v_int32x4 cv::v_dotprod_expand(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 1453–1461

```
1455 Объявляет — const vec_ushort8 eight = vec_ushort8_sp(8);
1456 Объявляет — vec_short8 a0 = vec_sra((vec_short8)vec_sld(a.val, a.val, 1), eight);
1457 Объявляет — vec_short8 a1 = vec_sra((vec_short8)a.val, eight);
1458 Объявляет — vec_short8 b0 = vec_sra((vec_short8)vec_sld(b.val, b.val, 1), eight);
1459 Объявляет — vec_short8 b1 = vec_sra((vec_short8)b.val, eight);
1460 Возвращает v_int32x4(vec_msum(a0, b0, vec_msum(a1, b1, vec_int4_z)))
```

<a id="sym-707357"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1463 · function

```
v_int32x4 cv::v_dotprod_expand(const v_int8x16 & a,const v_int8x16 & b,const v_int32x4 & c)
```

AST · строки 1463–1471

```
1465 Объявляет — const vec_ushort8 eight = vec_ushort8_sp(8);
1466 Объявляет — vec_short8 a0 = vec_sra((vec_short8)vec_sld(a.val, a.val, 1), eight);
1467 Объявляет — vec_short8 a1 = vec_sra((vec_short8)a.val, eight);
1468 Объявляет — vec_short8 b0 = vec_sra((vec_short8)vec_sld(b.val, b.val, 1), eight);
1469 Объявляет — vec_short8 b1 = vec_sra((vec_short8)b.val, eight);
1470 Возвращает v_int32x4(vec_msum(a0, b0, vec_msum(a1, b1, c.val)))
```

<a id="sym-707358"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1474 · function

```
v_uint64x2 cv::v_dotprod_expand(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 1474–1486

```
1476 Объявляет — const vec_uint4 zero = vec_uint4_z;
1477 Объявляет — vec_uint4 even = vec_mule(a.val, b.val);
1478 Объявляет — vec_uint4 odd = vec_mulo(a.val, b.val);
1479 Объявляет — vec_udword2 e0 = (vec_udword2)vec_mergee(even, zero);
1480 Объявляет — vec_udword2 e1 = (vec_udword2)vec_mergeo(even, zero);
1481 Объявляет — vec_udword2 o0 = (vec_udword2)vec_mergee(odd, zero);
1482 Объявляет — vec_udword2 o1 = (vec_udword2)vec_mergeo(odd, zero);
1483 Объявляет — vec_udword2 s0 = vec_add(e0, o0);
1484 Объявляет — vec_udword2 s1 = vec_add(e1, o1);
1485 Возвращает v_uint64x2(vec_add(s0, s1))
```

<a id="sym-707359"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1487 · function

```
v_uint64x2 cv::v_dotprod_expand(const v_uint16x8 & a,const v_uint16x8 & b,const v_uint64x2 & c)
```

AST · строки 1487–1488

```
1488 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-707360"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1490 · function

```
v_int64x2 cv::v_dotprod_expand(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1490–1496

```
1492 Объявляет — v_int32x4 prod = v_dotprod(a, b);
1493 Объявляет — v_int64x2 c, d;
1494 Вызывает v_expand(prod, c, d)
1495 Возвращает v_int64x2(vec_add(vec_mergeh(c.val, d.val), vec_mergel(c.val, d.val)))
```

<a id="sym-707361"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1497 · function

```
v_int64x2 cv::v_dotprod_expand(const v_int16x8 & a,const v_int16x8 & b,const v_int64x2 & c)
```

AST · строки 1497–1498

```
1498 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-707362"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1501 · function

```
v_float64x2 cv::v_dotprod_expand(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 1501–1502

```
1502 Возвращает v_cvt_f64(v_dotprod(a, b))
```

<a id="sym-707363"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1503 · function

```
v_float64x2 cv::v_dotprod_expand(const v_int32x4 & a,const v_int32x4 & b,const v_float64x2 & c)
```

AST · строки 1503–1504

```
1504 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-707364"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1509 · function

```
v_int32x4 cv::v_dotprod_fast(const v_int16x8 & a,const v_int16x8 & b)
```

Возвращает результат v_dotprod с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1509–1510

```
1510 Возвращает v_dotprod(a, b)
```

<a id="sym-707365"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1511 · function

```
v_int32x4 cv::v_dotprod_fast(const v_int16x8 & a,const v_int16x8 & b,const v_int32x4 & c)
```

AST · строки 1511–1512

```
1512 Возвращает v_int32x4(vec_msum(a.val, b.val, vec_int4_z)) + c
```

<a id="sym-707366"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1514 · function

```
v_int64x2 cv::v_dotprod_fast(const v_int32x4 & a,const v_int32x4 & b)
```

Возвращает результат v_dotprod с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1514–1515

```
1515 Возвращает v_dotprod(a, b)
```

<a id="sym-707367"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1516 · function

```
v_int64x2 cv::v_dotprod_fast(const v_int32x4 & a,const v_int32x4 & b,const v_int64x2 & c)
```

Возвращает результат v_dotprod с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1516–1517

```
1517 Возвращает v_dotprod(a, b, c)
```

<a id="sym-707368"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1520 · function

```
v_uint32x4 cv::v_dotprod_expand_fast(const v_uint8x16 & a,const v_uint8x16 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1520–1521

```
1521 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-707369"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1522 · function

```
v_uint32x4 cv::v_dotprod_expand_fast(const v_uint8x16 & a,const v_uint8x16 & b,const v_uint32x4 & c)
```

AST · строки 1522–1523

```
1523 Возвращает v_uint32x4(vec_msum(a.val, b.val, vec_uint4_z)) + c
```

<a id="sym-707370"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1525 · function

```
v_int32x4 cv::v_dotprod_expand_fast(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 1525–1532

```
1527 Объявляет — vec_short8 a0 = vec_unpackh(a.val);
1528 Объявляет — vec_short8 a1 = vec_unpackl(a.val);
1529 Объявляет — vec_short8 b0 = vec_unpackh(b.val);
1530 Объявляет — vec_short8 b1 = vec_unpackl(b.val);
1531 Возвращает v_int32x4(vec_msum(a0, b0, vec_msum(a1, b1, vec_int4_z)))
```

<a id="sym-707371"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1533 · function

```
v_int32x4 cv::v_dotprod_expand_fast(const v_int8x16 & a,const v_int8x16 & b,const v_int32x4 & c)
```

AST · строки 1533–1534

```
1534 Возвращает v_dotprod_expand_fast(a, b) + c
```

<a id="sym-707372"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1537 · function

```
v_uint64x2 cv::v_dotprod_expand_fast(const v_uint16x8 & a,const v_uint16x8 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1537–1538

```
1538 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-707373"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1539 · function

```
v_uint64x2 cv::v_dotprod_expand_fast(const v_uint16x8 & a,const v_uint16x8 & b,const v_uint64x2 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1539–1540

```
1540 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-707374"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1542 · function

```
v_int64x2 cv::v_dotprod_expand_fast(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1542–1548

```
1544 Объявляет — v_int32x4 prod = v_dotprod(a, b);
1545 Объявляет — v_int64x2 c, d;
1546 Вызывает v_expand(prod, c, d)
1547 Возвращает c + d
```

<a id="sym-707375"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1549 · function

```
v_int64x2 cv::v_dotprod_expand_fast(const v_int16x8 & a,const v_int16x8 & b,const v_int64x2 & c)
```

AST · строки 1549–1550

```
1550 Возвращает v_dotprod_expand_fast(a, b) + c
```

<a id="sym-707376"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1553 · function

```
v_float64x2 cv::v_dotprod_expand_fast(const v_int32x4 & a,const v_int32x4 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1553–1554

```
1554 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-707377"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1555 · function

```
v_float64x2 cv::v_dotprod_expand_fast(const v_int32x4 & a,const v_int32x4 & b,const v_float64x2 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1555–1556

```
1556 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-707378"></a>

## cv::v_matmul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1558 · function

```
v_float32x4 cv::v_matmul(const v_float32x4 & v,const v_float32x4 & m0,const v_float32x4 & m1,const v_float32x4 & m2,const v_float32x4 & m3)
```

AST с фрагментами · строки 1558–1567

```
1562 Объявляет — const vec_float4 v0 = vec_splat(v.val, 0);
1563 Объявляет — const vec_float4 v1 = vec_splat(v.val, 1);
1564 Объявляет — const vec_float4 v2 = vec_splat(v.val, 2);
1565 Фрагмент с неоднозначным синтаксисом — VSX_UNUSED(const vec_float4)
1565 Записывает в v3 значение vec_splat(v.val, 3)
1566 Возвращает v_float32x4(vec_madd(v0, m0.val, vec_madd(v1, m1.val, vec_madd(v2, m2.val, vec_mul(v3, m3.val)))))
```

<a id="sym-707379"></a>

## cv::v_matmuladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1569 · function

```
v_float32x4 cv::v_matmuladd(const v_float32x4 & v,const v_float32x4 & m0,const v_float32x4 & m1,const v_float32x4 & m2,const v_float32x4 & a)
```

AST · строки 1569–1577

```
1573 Объявляет — const vec_float4 v0 = vec_splat(v.val, 0);
1574 Объявляет — const vec_float4 v1 = vec_splat(v.val, 1);
1575 Объявляет — const vec_float4 v2 = vec_splat(v.val, 2);
1576 Возвращает v_float32x4(vec_madd(v0, m0.val, vec_madd(v1, m1.val, vec_madd(v2, m2.val, a.val))))
```

<a id="sym-707380"></a>

## cv::OPENCV_HAL_IMPL_VSX_TRANSPOSE4x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_vsx.hpp, строка 1593 · function

```
cv::OPENCV_HAL_IMPL_VSX_TRANSPOSE4x4(v_uint32x4,vec_uint4)
```

Границы Ctags · строки 1593–1599

```
1599 Возвращает Tvec(vec_splat(v.val, i))
```

<a id="sym-707381"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 44 · function

```
cv::v_uint8x16::v_uint8x16()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-707382"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 45 · function

```
cv::v_uint8x16::v_uint8x16(v128_t v)
```

AST · строки 45–45

```
45 Инициализирует — : val(v)
45 Пустое тело функции.
```

<a id="sym-707383"></a>

## cv::v_uint8x16::v_uint8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 46 · function

```
cv::v_uint8x16::v_uint8x16(uchar v0,uchar v1,uchar v2,uchar v3,uchar v4,uchar v5,uchar v6,uchar v7,uchar v8,uchar v9,uchar v10,uchar v11,uchar v12,uchar v13,uchar v14,uchar v15)
```

AST · строки 46–51

```
49 Объявляет — uchar v[] = {v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15};
50 Записывает в val значение wasm_v128_load(v)
```

<a id="sym-707384"></a>

## cv::v_uint8x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 53 · function

```
uchar cv::v_uint8x16::get0() const
```

AST · строки 53–56

```
55 Возвращает (uchar)wasm_i8x16_extract_lane(val, 0)
```

<a id="sym-707385"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 67 · function

```
cv::v_int8x16::v_int8x16()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-707386"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 68 · function

```
cv::v_int8x16::v_int8x16(v128_t v)
```

AST · строки 68–68

```
68 Инициализирует — : val(v)
68 Пустое тело функции.
```

<a id="sym-707387"></a>

## cv::v_int8x16::v_int8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 69 · function

```
cv::v_int8x16::v_int8x16(schar v0,schar v1,schar v2,schar v3,schar v4,schar v5,schar v6,schar v7,schar v8,schar v9,schar v10,schar v11,schar v12,schar v13,schar v14,schar v15)
```

AST · строки 69–74

```
72 Объявляет — schar v[] = {v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15};
73 Записывает в val значение wasm_v128_load(v)
```

<a id="sym-707388"></a>

## cv::v_int8x16::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 76 · function

```
schar cv::v_int8x16::get0() const
```

Возвращает результат wasm_i8x16_extract_lane с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает wasm_i8x16_extract_lane(val, 0)
```

<a id="sym-707389"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 90 · function

```
cv::v_uint16x8::v_uint16x8()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-707390"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 91 · function

```
cv::v_uint16x8::v_uint16x8(v128_t v)
```

AST · строки 91–91

```
91 Инициализирует — : val(v)
91 Пустое тело функции.
```

<a id="sym-707391"></a>

## cv::v_uint16x8::v_uint16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 92 · function

```
cv::v_uint16x8::v_uint16x8(ushort v0,ushort v1,ushort v2,ushort v3,ushort v4,ushort v5,ushort v6,ushort v7)
```

AST · строки 92–96

```
94 Объявляет — ushort v[] = {v0, v1, v2, v3, v4, v5, v6, v7};
95 Записывает в val значение wasm_v128_load(v)
```

<a id="sym-707392"></a>

## cv::v_uint16x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 98 · function

```
ushort cv::v_uint16x8::get0() const
```

AST · строки 98–101

```
100 Возвращает (ushort)wasm_i16x8_extract_lane(val, 0)
```

<a id="sym-707393"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 112 · function

```
cv::v_int16x8::v_int16x8()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-707394"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 113 · function

```
cv::v_int16x8::v_int16x8(v128_t v)
```

AST · строки 113–113

```
113 Инициализирует — : val(v)
113 Пустое тело функции.
```

<a id="sym-707395"></a>

## cv::v_int16x8::v_int16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 114 · function

```
cv::v_int16x8::v_int16x8(short v0,short v1,short v2,short v3,short v4,short v5,short v6,short v7)
```

AST · строки 114–118

```
116 Объявляет — short v[] = {v0, v1, v2, v3, v4, v5, v6, v7};
117 Записывает в val значение wasm_v128_load(v)
```

<a id="sym-707396"></a>

## cv::v_int16x8::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 120 · function

```
short cv::v_int16x8::get0() const
```

Возвращает результат wasm_i16x8_extract_lane с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает wasm_i16x8_extract_lane(val, 0)
```

<a id="sym-707397"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 134 · function

```
cv::v_uint32x4::v_uint32x4()
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-707398"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 135 · function

```
cv::v_uint32x4::v_uint32x4(v128_t v)
```

AST · строки 135–135

```
135 Инициализирует — : val(v)
135 Пустое тело функции.
```

<a id="sym-707399"></a>

## cv::v_uint32x4::v_uint32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 136 · function

```
cv::v_uint32x4::v_uint32x4(unsigned v0,unsigned v1,unsigned v2,unsigned v3)
```

AST · строки 136–140

```
138 Объявляет — unsigned v[] = {v0, v1, v2, v3};
139 Записывает в val значение wasm_v128_load(v)
```

<a id="sym-707400"></a>

## cv::v_uint32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 142 · function

```
unsigned cv::v_uint32x4::get0() const
```

AST · строки 142–145

```
144 Возвращает (unsigned)wasm_i32x4_extract_lane(val, 0)
```

<a id="sym-707401"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 156 · function

```
cv::v_int32x4::v_int32x4()
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-707402"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 157 · function

```
cv::v_int32x4::v_int32x4(v128_t v)
```

AST · строки 157–157

```
157 Инициализирует — : val(v)
157 Пустое тело функции.
```

<a id="sym-707403"></a>

## cv::v_int32x4::v_int32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 158 · function

```
cv::v_int32x4::v_int32x4(int v0,int v1,int v2,int v3)
```

AST · строки 158–162

```
160 Объявляет — int v[] = {v0, v1, v2, v3};
161 Записывает в val значение wasm_v128_load(v)
```

<a id="sym-707404"></a>

## cv::v_int32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 164 · function

```
int cv::v_int32x4::get0() const
```

Возвращает результат wasm_i32x4_extract_lane с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает wasm_i32x4_extract_lane(val, 0)
```

<a id="sym-707405"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 178 · function

```
cv::v_float32x4::v_float32x4()
```

AST · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-707406"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 179 · function

```
cv::v_float32x4::v_float32x4(v128_t v)
```

AST · строки 179–179

```
179 Инициализирует — : val(v)
179 Пустое тело функции.
```

<a id="sym-707407"></a>

## cv::v_float32x4::v_float32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 180 · function

```
cv::v_float32x4::v_float32x4(float v0,float v1,float v2,float v3)
```

AST · строки 180–184

```
182 Объявляет — float v[] = {v0, v1, v2, v3};
183 Записывает в val значение wasm_v128_load(v)
```

<a id="sym-707408"></a>

## cv::v_float32x4::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 186 · function

```
float cv::v_float32x4::get0() const
```

Возвращает результат wasm_f32x4_extract_lane с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает wasm_f32x4_extract_lane(val, 0)
```

<a id="sym-707409"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 200 · function

```
cv::v_uint64x2::v_uint64x2()
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-707410"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 201 · function

```
cv::v_uint64x2::v_uint64x2(v128_t v)
```

AST · строки 201–201

```
201 Инициализирует — : val(v)
201 Пустое тело функции.
```

<a id="sym-707411"></a>

## cv::v_uint64x2::v_uint64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 202 · function

```
cv::v_uint64x2::v_uint64x2(uint64 v0,uint64 v1)
```

AST · строки 202–206

```
204 Объявляет — uint64 v[] = {v0, v1};
205 Записывает в val значение wasm_v128_load(v)
```

<a id="sym-707412"></a>

## cv::v_uint64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 208 · function

```
uint64 cv::v_uint64x2::get0() const
```

AST · строки 208–211

```
210 Возвращает (uint64)wasm_i64x2_extract_lane(val, 0)
```

<a id="sym-707413"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 222 · function

```
cv::v_int64x2::v_int64x2()
```

AST · строки 222–222

```
222 Пустое тело функции.
```

<a id="sym-707414"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 223 · function

```
cv::v_int64x2::v_int64x2(v128_t v)
```

AST · строки 223–223

```
223 Инициализирует — : val(v)
223 Пустое тело функции.
```

<a id="sym-707415"></a>

## cv::v_int64x2::v_int64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 224 · function

```
cv::v_int64x2::v_int64x2(int64 v0,int64 v1)
```

AST · строки 224–228

```
226 Объявляет — int64 v[] = {v0, v1};
227 Записывает в val значение wasm_v128_load(v)
```

<a id="sym-707416"></a>

## cv::v_int64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 230 · function

```
int64 cv::v_int64x2::get0() const
```

Возвращает результат wasm_i64x2_extract_lane с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает wasm_i64x2_extract_lane(val, 0)
```

<a id="sym-707417"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 244 · function

```
cv::v_float64x2::v_float64x2()
```

AST · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-707418"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 245 · function

```
cv::v_float64x2::v_float64x2(v128_t v)
```

AST · строки 245–245

```
245 Инициализирует — : val(v)
245 Пустое тело функции.
```

<a id="sym-707419"></a>

## cv::v_float64x2::v_float64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 246 · function

```
cv::v_float64x2::v_float64x2(double v0,double v1)
```

AST · строки 246–250

```
248 Объявляет — double v[] = {v0, v1};
249 Записывает в val значение wasm_v128_load(v)
```

<a id="sym-707420"></a>

## cv::v_float64x2::get0

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 252 · function

```
double cv::v_float64x2::get0() const
```

Возвращает результат wasm_f64x2_extract_lane с аргументами val, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает wasm_f64x2_extract_lane(val, 0)
```

<a id="sym-707421"></a>

## cv::__anondf2899f30b11::OPENCV_HAL_IMPL_REINTERPRET_INT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 264 · prototype

```
cv::__anondf2899f30b11::OPENCV_HAL_IMPL_REINTERPRET_INT(uchar,schar)
```

[Одноимённые определения макроса](macros.md#macro-1606)

<a id="sym-707422"></a>

## cv::wasm_unpacklo_i8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 296 · function

```
v128_t cv::wasm_unpacklo_i8x16(v128_t a,v128_t b)
```

Возвращает результат wasm_v8x16_shuffle с аргументами a, b, 0,16,1,17,2,18,3,19,4,20,5,21,6,22,7,23. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–298

```
297 Возвращает wasm_v8x16_shuffle(a, b, 0,16,1,17,2,18,3,19,4,20,5,21,6,22,7,23)
```

<a id="sym-707423"></a>

## cv::wasm_unpacklo_i16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 300 · function

```
v128_t cv::wasm_unpacklo_i16x8(v128_t a,v128_t b)
```

Возвращает результат wasm_v8x16_shuffle с аргументами a, b, 0,1,16,17,2,3,18,19,4,5,20,21,6,7,22,23. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–302

```
301 Возвращает wasm_v8x16_shuffle(a, b, 0,1,16,17,2,3,18,19,4,5,20,21,6,7,22,23)
```

<a id="sym-707424"></a>

## cv::wasm_unpacklo_i32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 304 · function

```
v128_t cv::wasm_unpacklo_i32x4(v128_t a,v128_t b)
```

Возвращает результат wasm_v8x16_shuffle с аргументами a, b, 0,1,2,3,16,17,18,19,4,5,6,7,20,21,22,23. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–306

```
305 Возвращает wasm_v8x16_shuffle(a, b, 0,1,2,3,16,17,18,19,4,5,6,7,20,21,22,23)
```

<a id="sym-707425"></a>

## cv::wasm_unpacklo_i64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 308 · function

```
v128_t cv::wasm_unpacklo_i64x2(v128_t a,v128_t b)
```

Возвращает результат wasm_v8x16_shuffle с аргументами a, b, 0,1,2,3,4,5,6,7,16,17,18,19,20,21,22,23. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–310

```
309 Возвращает wasm_v8x16_shuffle(a, b, 0,1,2,3,4,5,6,7,16,17,18,19,20,21,22,23)
```

<a id="sym-707426"></a>

## cv::wasm_unpackhi_i8x16

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 312 · function

```
v128_t cv::wasm_unpackhi_i8x16(v128_t a,v128_t b)
```

Возвращает результат wasm_v8x16_shuffle с аргументами a, b, 8,24,9,25,10,26,11,27,12,28,13,29,14,30,15,31. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–314

```
313 Возвращает wasm_v8x16_shuffle(a, b, 8,24,9,25,10,26,11,27,12,28,13,29,14,30,15,31)
```

<a id="sym-707427"></a>

## cv::wasm_unpackhi_i16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 316 · function

```
v128_t cv::wasm_unpackhi_i16x8(v128_t a,v128_t b)
```

Возвращает результат wasm_v8x16_shuffle с аргументами a, b, 8,9,24,25,10,11,26,27,12,13,28,29,14,15,30,31. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–318

```
317 Возвращает wasm_v8x16_shuffle(a, b, 8,9,24,25,10,11,26,27,12,13,28,29,14,15,30,31)
```

<a id="sym-707428"></a>

## cv::wasm_unpackhi_i32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 320 · function

```
v128_t cv::wasm_unpackhi_i32x4(v128_t a,v128_t b)
```

Возвращает результат wasm_v8x16_shuffle с аргументами a, b, 8,9,10,11,24,25,26,27,12,13,14,15,28,29,30,31. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–322

```
321 Возвращает wasm_v8x16_shuffle(a, b, 8,9,10,11,24,25,26,27,12,13,14,15,28,29,30,31)
```

<a id="sym-707429"></a>

## cv::wasm_unpackhi_i64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 324 · function

```
v128_t cv::wasm_unpackhi_i64x2(v128_t a,v128_t b)
```

Возвращает результат wasm_v8x16_shuffle с аргументами a, b, 8,9,10,11,12,13,14,15,24,25,26,27,28,29,30,31. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–326

```
325 Возвращает wasm_v8x16_shuffle(a, b, 8,9,10,11,12,13,14,15,24,25,26,27,28,29,30,31)
```

<a id="sym-707430"></a>

## cv::v128_cvtu8x16_i16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 330 · function

```
v128_t cv::v128_cvtu8x16_i16x8(const v128_t & a)
```

AST · строки 330–334

```
332 Объявляет — const v128_t z = wasm_i8x16_splat(0);
333 Возвращает wasm_unpacklo_i8x16(a, z)
```

<a id="sym-707431"></a>

## cv::v128_cvti8x16_i16x8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 335 · function

```
v128_t cv::v128_cvti8x16_i16x8(const v128_t & a)
```

AST · строки 335–336

```
336 Возвращает wasm_i16x8_shr(wasm_unpacklo_i8x16(a, a), 8)
```

<a id="sym-707432"></a>

## cv::v128_cvtu8x16_i32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 338 · function

```
v128_t cv::v128_cvtu8x16_i32x4(const v128_t & a)
```

AST · строки 338–342

```
340 Объявляет — const v128_t z = wasm_i8x16_splat(0);
341 Возвращает wasm_unpacklo_i16x8(wasm_unpacklo_i8x16(a, z), z)
```

<a id="sym-707433"></a>

## cv::v128_cvti8x16_i32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 343 · function

```
v128_t cv::v128_cvti8x16_i32x4(const v128_t & a)
```

AST · строки 343–348

```
345 Объявляет — v128_t r = wasm_unpacklo_i8x16(a, a);
346 Записывает в r значение wasm_unpacklo_i8x16(r, r)
347 Возвращает wasm_i32x4_shr(r, 24)
```

<a id="sym-707434"></a>

## cv::v128_cvtu16x8_i32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 350 · function

```
v128_t cv::v128_cvtu16x8_i32x4(const v128_t & a)
```

AST · строки 350–354

```
352 Объявляет — const v128_t z = wasm_i8x16_splat(0);
353 Возвращает wasm_unpacklo_i16x8(a, z)
```

<a id="sym-707435"></a>

## cv::v128_cvti16x8_i32x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 355 · function

```
v128_t cv::v128_cvti16x8_i32x4(const v128_t & a)
```

AST · строки 355–356

```
356 Возвращает wasm_i32x4_shr(wasm_unpacklo_i16x8(a, a), 16)
```

<a id="sym-707436"></a>

## cv::v128_cvtu32x4_i64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 358 · function

```
v128_t cv::v128_cvtu32x4_i64x2(const v128_t & a)
```

AST · строки 358–362

```
360 Объявляет — const v128_t z = wasm_i8x16_splat(0);
361 Возвращает wasm_unpacklo_i32x4(a, z)
```

<a id="sym-707437"></a>

## cv::v128_cvti32x4_i64x2

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 363 · function

```
v128_t cv::v128_cvti32x4_i64x2(const v128_t & a)
```

AST · строки 363–364

```
364 Возвращает wasm_unpacklo_i32x4(a, wasm_i32x4_shr(a, 31))
```

<a id="sym-707438"></a>

## cv::v128_cvtu8x16_i16x8_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 367 · function

```
v128_t cv::v128_cvtu8x16_i16x8_high(const v128_t & a)
```

AST · строки 367–371

```
369 Объявляет — const v128_t z = wasm_i8x16_splat(0);
370 Возвращает wasm_unpackhi_i8x16(a, z)
```

<a id="sym-707439"></a>

## cv::v128_cvti8x16_i16x8_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 372 · function

```
v128_t cv::v128_cvti8x16_i16x8_high(const v128_t & a)
```

AST · строки 372–373

```
373 Возвращает wasm_i16x8_shr(wasm_unpackhi_i8x16(a, a), 8)
```

<a id="sym-707440"></a>

## cv::v128_cvtu16x8_i32x4_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 375 · function

```
v128_t cv::v128_cvtu16x8_i32x4_high(const v128_t & a)
```

AST · строки 375–379

```
377 Объявляет — const v128_t z = wasm_i8x16_splat(0);
378 Возвращает wasm_unpackhi_i16x8(a, z)
```

<a id="sym-707441"></a>

## cv::v128_cvti16x8_i32x4_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 380 · function

```
v128_t cv::v128_cvti16x8_i32x4_high(const v128_t & a)
```

AST · строки 380–381

```
381 Возвращает wasm_i32x4_shr(wasm_unpackhi_i16x8(a, a), 16)
```

<a id="sym-707442"></a>

## cv::v128_cvtu32x4_i64x2_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 383 · function

```
v128_t cv::v128_cvtu32x4_i64x2_high(const v128_t & a)
```

AST · строки 383–387

```
385 Объявляет — const v128_t z = wasm_i8x16_splat(0);
386 Возвращает wasm_unpackhi_i32x4(a, z)
```

<a id="sym-707443"></a>

## cv::v128_cvti32x4_i64x2_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 388 · function

```
v128_t cv::v128_cvti32x4_i64x2_high(const v128_t & a)
```

AST · строки 388–389

```
389 Возвращает wasm_unpackhi_i32x4(a, wasm_i32x4_shr(a, 31))
```

<a id="sym-707444"></a>

## cv::OPENCV_HAL_IMPL_WASM_INITVEC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 397 · function

```
cv::OPENCV_HAL_IMPL_WASM_INITVEC(v_uint8x16,uchar,u8,i8x16,schar)
```

Границы Ctags · строки 397–415

```
411 Объявляет — v128_t maxval = wasm_i16x8_splat(255);
412 Объявляет — v128_t a1 = wasm_v128_bitselect(maxval, a.val, wasm_u16x8_gt(a.val, maxval));
413 Объявляет — v128_t b1 = wasm_v128_bitselect(maxval, b.val, wasm_u16x8_gt(b.val, maxval));
414 Возвращает v_uint8x16(wasm_v8x16_shuffle(a1, b1, 0,2,4,6,8,10,12,14,16,18,20,22,24,26,28,30))
```

<a id="sym-707445"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 416 · function

```
v_int8x16 cv::v_pack(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 416–425

```
418 Объявляет — v128_t maxval = wasm_i16x8_splat(127);
419 Объявляет — v128_t minval = wasm_i16x8_splat(-128);
420 Объявляет — v128_t a1 = wasm_v128_bitselect(maxval, a.val, wasm_i16x8_gt(a.val, maxval));
421 Объявляет — v128_t b1 = wasm_v128_bitselect(maxval, b.val, wasm_i16x8_gt(b.val, maxval));
422 Объявляет — v128_t a2 = wasm_v128_bitselect(minval, a1, wasm_i16x8_lt(a1, minval));
423 Объявляет — v128_t b2 = wasm_v128_bitselect(minval, b1, wasm_i16x8_lt(b1, minval));
424 Возвращает v_int8x16(wasm_v8x16_shuffle(a2, b2, 0,2,4,6,8,10,12,14,16,18,20,22,24,26,28,30))
```

<a id="sym-707446"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 426 · function

```
v_uint16x8 cv::v_pack(const v_uint32x4 & a,const v_uint32x4 & b)
```

AST · строки 426–432

```
428 Объявляет — v128_t maxval = wasm_i32x4_splat(65535);
429 Объявляет — v128_t a1 = wasm_v128_bitselect(maxval, a.val, wasm_u32x4_gt(a.val, maxval));
430 Объявляет — v128_t b1 = wasm_v128_bitselect(maxval, b.val, wasm_u32x4_gt(b.val, maxval));
431 Возвращает v_uint16x8(wasm_v8x16_shuffle(a1, b1, 0,1,4,5,8,9,12,13,16,17,20,21,24,25,28,29))
```

<a id="sym-707447"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 433 · function

```
v_int16x8 cv::v_pack(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 433–442

```
435 Объявляет — v128_t maxval = wasm_i32x4_splat(32767);
436 Объявляет — v128_t minval = wasm_i32x4_splat(-32768);
437 Объявляет — v128_t a1 = wasm_v128_bitselect(maxval, a.val, wasm_i32x4_gt(a.val, maxval));
438 Объявляет — v128_t b1 = wasm_v128_bitselect(maxval, b.val, wasm_i32x4_gt(b.val, maxval));
439 Объявляет — v128_t a2 = wasm_v128_bitselect(minval, a1, wasm_i32x4_lt(a1, minval));
440 Объявляет — v128_t b2 = wasm_v128_bitselect(minval, b1, wasm_i32x4_lt(b1, minval));
441 Возвращает v_int16x8(wasm_v8x16_shuffle(a2, b2, 0,1,4,5,8,9,12,13,16,17,20,21,24,25,28,29))
```

<a id="sym-707448"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 443 · function

```
v_uint32x4 cv::v_pack(const v_uint64x2 & a,const v_uint64x2 & b)
```

AST · строки 443–446

```
445 Возвращает v_uint32x4(wasm_v8x16_shuffle(a.val, b.val, 0,1,2,3,8,9,10,11,16,17,18,19,24,25,26,27))
```

<a id="sym-707449"></a>

## cv::v_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 447 · function

```
v_int32x4 cv::v_pack(const v_int64x2 & a,const v_int64x2 & b)
```

AST · строки 447–450

```
449 Возвращает v_int32x4(wasm_v8x16_shuffle(a.val, b.val, 0,1,2,3,8,9,10,11,16,17,18,19,24,25,26,27))
```

<a id="sym-707450"></a>

## cv::v_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 451 · function

```
v_uint8x16 cv::v_pack_u(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 451–460

```
453 Объявляет — v128_t maxval = wasm_i16x8_splat(255);
454 Объявляет — v128_t minval = wasm_i16x8_splat(0);
455 Объявляет — v128_t a1 = wasm_v128_bitselect(maxval, a.val, wasm_i16x8_gt(a.val, maxval));
456 Объявляет — v128_t b1 = wasm_v128_bitselect(maxval, b.val, wasm_i16x8_gt(b.val, maxval));
457 Объявляет — v128_t a2 = wasm_v128_bitselect(minval, a1, wasm_i16x8_lt(a1, minval));
458 Объявляет — v128_t b2 = wasm_v128_bitselect(minval, b1, wasm_i16x8_lt(b1, minval));
459 Возвращает v_uint8x16(wasm_v8x16_shuffle(a2, b2, 0,2,4,6,8,10,12,14,16,18,20,22,24,26,28,30))
```

<a id="sym-707451"></a>

## cv::v_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 461 · function

```
v_uint16x8 cv::v_pack_u(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 461–470

```
463 Объявляет — v128_t maxval = wasm_i32x4_splat(65535);
464 Объявляет — v128_t minval = wasm_i32x4_splat(0);
465 Объявляет — v128_t a1 = wasm_v128_bitselect(maxval, a.val, wasm_i32x4_gt(a.val, maxval));
466 Объявляет — v128_t b1 = wasm_v128_bitselect(maxval, b.val, wasm_i32x4_gt(b.val, maxval));
467 Объявляет — v128_t a2 = wasm_v128_bitselect(minval, a1, wasm_i32x4_lt(a1, minval));
468 Объявляет — v128_t b2 = wasm_v128_bitselect(minval, b1, wasm_i32x4_lt(b1, minval));
469 Возвращает v_uint16x8(wasm_v8x16_shuffle(a2, b2, 0,1,4,5,8,9,12,13,16,17,20,21,24,25,28,29))
```

<a id="sym-707452"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 473 · function

```
v_uint8x16 cv::v_rshr_pack(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 473–482

```
475 Объявляет — v128_t delta = wasm_i16x8_splat(((short)1 << (n-1)));
476 Объявляет — v128_t a1 = wasm_u16x8_shr(wasm_i16x8_add(a.val, delta), n);
477 Объявляет — v128_t b1 = wasm_u16x8_shr(wasm_i16x8_add(b.val, delta), n);
478 Объявляет — v128_t maxval = wasm_i16x8_splat(255);
479 Объявляет — v128_t a2 = wasm_v128_bitselect(maxval, a1, wasm_u16x8_gt(a1, maxval));
480 Объявляет — v128_t b2 = wasm_v128_bitselect(maxval, b1, wasm_u16x8_gt(b1, maxval));
481 Возвращает v_uint8x16(wasm_v8x16_shuffle(a2, b2, 0,2,4,6,8,10,12,14,16,18,20,22,24,26,28,30))
```

<a id="sym-707453"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 484 · function

```
v_int8x16 cv::v_rshr_pack(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 484–496

```
486 Объявляет — v128_t delta = wasm_i16x8_splat(((short)1 << (n-1)));
487 Объявляет — v128_t a1 = wasm_i16x8_shr(wasm_i16x8_add(a.val, delta), n);
488 Объявляет — v128_t b1 = wasm_i16x8_shr(wasm_i16x8_add(b.val, delta), n);
489 Объявляет — v128_t maxval = wasm_i16x8_splat(127);
490 Объявляет — v128_t minval = wasm_i16x8_splat(-128);
491 Объявляет — v128_t a2 = wasm_v128_bitselect(maxval, a1, wasm_i16x8_gt(a1, maxval));
492 Объявляет — v128_t b2 = wasm_v128_bitselect(maxval, b1, wasm_i16x8_gt(b1, maxval));
493 Объявляет — v128_t a3 = wasm_v128_bitselect(minval, a2, wasm_i16x8_lt(a1, minval));
494 Объявляет — v128_t b3 = wasm_v128_bitselect(minval, b2, wasm_i16x8_lt(b1, minval));
495 Возвращает v_int8x16(wasm_v8x16_shuffle(a3, b3, 0,2,4,6,8,10,12,14,16,18,20,22,24,26,28,30))
```

<a id="sym-707454"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 498 · function

```
v_uint16x8 cv::v_rshr_pack(const v_uint32x4 & a,const v_uint32x4 & b)
```

AST · строки 498–507

```
500 Объявляет — v128_t delta = wasm_i32x4_splat(((int)1 << (n-1)));
501 Объявляет — v128_t a1 = wasm_u32x4_shr(wasm_i32x4_add(a.val, delta), n);
502 Объявляет — v128_t b1 = wasm_u32x4_shr(wasm_i32x4_add(b.val, delta), n);
503 Объявляет — v128_t maxval = wasm_i32x4_splat(65535);
504 Объявляет — v128_t a2 = wasm_v128_bitselect(maxval, a1, wasm_u32x4_gt(a1, maxval));
505 Объявляет — v128_t b2 = wasm_v128_bitselect(maxval, b1, wasm_u32x4_gt(b1, maxval));
506 Возвращает v_uint16x8(wasm_v8x16_shuffle(a2, b2, 0,1,4,5,8,9,12,13,16,17,20,21,24,25,28,29))
```

<a id="sym-707455"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 509 · function

```
v_int16x8 cv::v_rshr_pack(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 509–521

```
511 Объявляет — v128_t delta = wasm_i32x4_splat(((int)1 << (n-1)));
512 Объявляет — v128_t a1 = wasm_i32x4_shr(wasm_i32x4_add(a.val, delta), n);
513 Объявляет — v128_t b1 = wasm_i32x4_shr(wasm_i32x4_add(b.val, delta), n);
514 Объявляет — v128_t maxval = wasm_i32x4_splat(32767);
515 Объявляет — v128_t minval = wasm_i16x8_splat(-32768);
516 Объявляет — v128_t a2 = wasm_v128_bitselect(maxval, a1, wasm_i32x4_gt(a1, maxval));
517 Объявляет — v128_t b2 = wasm_v128_bitselect(maxval, b1, wasm_i32x4_gt(b1, maxval));
518 Объявляет — v128_t a3 = wasm_v128_bitselect(minval, a2, wasm_i32x4_lt(a1, minval));
519 Объявляет — v128_t b3 = wasm_v128_bitselect(minval, b2, wasm_i32x4_lt(b1, minval));
520 Возвращает v_int16x8(wasm_v8x16_shuffle(a3, b3, 0,1,4,5,8,9,12,13,16,17,20,21,24,25,28,29))
```

<a id="sym-707456"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 523 · function

```
v_uint32x4 cv::v_rshr_pack(const v_uint64x2 & a,const v_uint64x2 & b)
```

AST · строки 523–529

```
525 Объявляет — v128_t delta = wasm_i64x2_splat(((int64)1 << (n-1)));
526 Объявляет — v128_t a1 = wasm_u64x2_shr(wasm_i64x2_add(a.val, delta), n);
527 Объявляет — v128_t b1 = wasm_u64x2_shr(wasm_i64x2_add(b.val, delta), n);
528 Возвращает v_uint32x4(wasm_v8x16_shuffle(a1, b1, 0,1,2,3,8,9,10,11,16,17,18,19,24,25,26,27))
```

<a id="sym-707457"></a>

## cv::v_rshr_pack

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 531 · function

```
v_int32x4 cv::v_rshr_pack(const v_int64x2 & a,const v_int64x2 & b)
```

AST · строки 531–537

```
533 Объявляет — v128_t delta = wasm_i64x2_splat(((int64)1 << (n-1)));
534 Объявляет — v128_t a1 = wasm_i64x2_shr(wasm_i64x2_add(a.val, delta), n);
535 Объявляет — v128_t b1 = wasm_i64x2_shr(wasm_i64x2_add(b.val, delta), n);
536 Возвращает v_int32x4(wasm_v8x16_shuffle(a1, b1, 0,1,2,3,8,9,10,11,16,17,18,19,24,25,26,27))
```

<a id="sym-707458"></a>

## cv::v_rshr_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 539 · function

```
v_uint8x16 cv::v_rshr_pack_u(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 539–551

```
541 Объявляет — v128_t delta = wasm_i16x8_splat(((short)1 << (n-1)));
542 Объявляет — v128_t a1 = wasm_i16x8_shr(wasm_i16x8_add(a.val, delta), n);
543 Объявляет — v128_t b1 = wasm_i16x8_shr(wasm_i16x8_add(b.val, delta), n);
544 Объявляет — v128_t maxval = wasm_i16x8_splat(255);
545 Объявляет — v128_t minval = wasm_i16x8_splat(0);
546 Объявляет — v128_t a2 = wasm_v128_bitselect(maxval, a1, wasm_i16x8_gt(a1, maxval));
547 Объявляет — v128_t b2 = wasm_v128_bitselect(maxval, b1, wasm_i16x8_gt(b1, maxval));
548 Объявляет — v128_t a3 = wasm_v128_bitselect(minval, a2, wasm_i16x8_lt(a1, minval));
549 Объявляет — v128_t b3 = wasm_v128_bitselect(minval, b2, wasm_i16x8_lt(b1, minval));
550 Возвращает v_uint8x16(wasm_v8x16_shuffle(a3, b3, 0,2,4,6,8,10,12,14,16,18,20,22,24,26,28,30))
```

<a id="sym-707459"></a>

## cv::v_rshr_pack_u

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 553 · function

```
v_uint16x8 cv::v_rshr_pack_u(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 553–565

```
555 Объявляет — v128_t delta = wasm_i32x4_splat(((int)1 << (n-1)));
556 Объявляет — v128_t a1 = wasm_i32x4_shr(wasm_i32x4_add(a.val, delta), n);
557 Объявляет — v128_t b1 = wasm_i32x4_shr(wasm_i32x4_add(b.val, delta), n);
558 Объявляет — v128_t maxval = wasm_i32x4_splat(65535);
559 Объявляет — v128_t minval = wasm_i16x8_splat(0);
560 Объявляет — v128_t a2 = wasm_v128_bitselect(maxval, a1, wasm_i32x4_gt(a1, maxval));
561 Объявляет — v128_t b2 = wasm_v128_bitselect(maxval, b1, wasm_i32x4_gt(b1, maxval));
562 Объявляет — v128_t a3 = wasm_v128_bitselect(minval, a2, wasm_i32x4_lt(a1, minval));
563 Объявляет — v128_t b3 = wasm_v128_bitselect(minval, b2, wasm_i32x4_lt(b1, minval));
564 Возвращает v_uint16x8(wasm_v8x16_shuffle(a3, b3, 0,1,4,5,8,9,12,13,16,17,20,21,24,25,28,29))
```

<a id="sym-707460"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 567 · function

```
void cv::v_pack_store(uchar * ptr,const v_uint16x8 & a)
```

AST · строки 567–577

```
569 Объявляет — v128_t maxval = wasm_i16x8_splat(255);
570 Объявляет — v128_t a1 = wasm_v128_bitselect(maxval, a.val, wasm_u16x8_gt(a.val, maxval));
571 Объявляет — v128_t r = wasm_v8x16_shuffle(a1, a1, 0,2,4,6,8,10,12,14,0,2,4,6,8,10,12,14);
572 Объявляет — uchar t_ptr[16];
573 Вызывает wasm_v128_store(t_ptr, r)
574 Цикл — for (int i=0; i<8; ++i)
575   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707461"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 578 · function

```
void cv::v_pack_store(schar * ptr,const v_int16x8 & a)
```

AST · строки 578–590

```
580 Объявляет — v128_t maxval = wasm_i16x8_splat(127);
581 Объявляет — v128_t minval = wasm_i16x8_splat(-128);
582 Объявляет — v128_t a1 = wasm_v128_bitselect(maxval, a.val, wasm_i16x8_gt(a.val, maxval));
583 Объявляет — v128_t a2 = wasm_v128_bitselect(minval, a1, wasm_i16x8_lt(a1, minval));
584 Объявляет — v128_t r = wasm_v8x16_shuffle(a2, a2, 0,2,4,6,8,10,12,14,0,2,4,6,8,10,12,14);
585 Объявляет — schar t_ptr[16];
586 Вызывает wasm_v128_store(t_ptr, r)
587 Цикл — for (int i=0; i<8; ++i)
588   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707462"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 591 · function

```
void cv::v_pack_store(ushort * ptr,const v_uint32x4 & a)
```

AST · строки 591–601

```
593 Объявляет — v128_t maxval = wasm_i32x4_splat(65535);
594 Объявляет — v128_t a1 = wasm_v128_bitselect(maxval, a.val, wasm_u32x4_gt(a.val, maxval));
595 Объявляет — v128_t r = wasm_v8x16_shuffle(a1, a1, 0,1,4,5,8,9,12,13,0,1,4,5,8,9,12,13);
596 Объявляет — ushort t_ptr[8];
597 Вызывает wasm_v128_store(t_ptr, r)
598 Цикл — for (int i=0; i<4; ++i)
599   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707463"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 602 · function

```
void cv::v_pack_store(short * ptr,const v_int32x4 & a)
```

AST · строки 602–614

```
604 Объявляет — v128_t maxval = wasm_i32x4_splat(32767);
605 Объявляет — v128_t minval = wasm_i32x4_splat(-32768);
606 Объявляет — v128_t a1 = wasm_v128_bitselect(maxval, a.val, wasm_i32x4_gt(a.val, maxval));
607 Объявляет — v128_t a2 = wasm_v128_bitselect(minval, a1, wasm_i32x4_lt(a1, minval));
608 Объявляет — v128_t r = wasm_v8x16_shuffle(a2, a2, 0,1,4,5,8,9,12,13,0,1,4,5,8,9,12,13);
609 Объявляет — short t_ptr[8];
610 Вызывает wasm_v128_store(t_ptr, r)
611 Цикл — for (int i=0; i<4; ++i)
612   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707464"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 615 · function

```
void cv::v_pack_store(unsigned * ptr,const v_uint64x2 & a)
```

AST · строки 615–623

```
617 Объявляет — v128_t r = wasm_v8x16_shuffle(a.val, a.val, 0,1,2,3,8,9,10,11,0,1,2,3,8,9,10,11);
618 Объявляет — unsigned t_ptr[4];
619 Вызывает wasm_v128_store(t_ptr, r)
620 Цикл — for (int i=0; i<2; ++i)
621   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707465"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 624 · function

```
void cv::v_pack_store(int * ptr,const v_int64x2 & a)
```

AST · строки 624–632

```
626 Объявляет — v128_t r = wasm_v8x16_shuffle(a.val, a.val, 0,1,2,3,8,9,10,11,0,1,2,3,8,9,10,11);
627 Объявляет — int t_ptr[4];
628 Вызывает wasm_v128_store(t_ptr, r)
629 Цикл — for (int i=0; i<2; ++i)
630   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707466"></a>

## cv::v_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 633 · function

```
void cv::v_pack_u_store(uchar * ptr,const v_int16x8 & a)
```

AST · строки 633–645

```
635 Объявляет — v128_t maxval = wasm_i16x8_splat(255);
636 Объявляет — v128_t minval = wasm_i16x8_splat(0);
637 Объявляет — v128_t a1 = wasm_v128_bitselect(maxval, a.val, wasm_i16x8_gt(a.val, maxval));
638 Объявляет — v128_t a2 = wasm_v128_bitselect(minval, a1, wasm_i16x8_lt(a1, minval));
639 Объявляет — v128_t r = wasm_v8x16_shuffle(a2, a2, 0,2,4,6,8,10,12,14,0,2,4,6,8,10,12,14);
640 Объявляет — uchar t_ptr[16];
641 Вызывает wasm_v128_store(t_ptr, r)
642 Цикл — for (int i=0; i<8; ++i)
643   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707467"></a>

## cv::v_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 646 · function

```
void cv::v_pack_u_store(ushort * ptr,const v_int32x4 & a)
```

AST · строки 646–658

```
648 Объявляет — v128_t maxval = wasm_i32x4_splat(65535);
649 Объявляет — v128_t minval = wasm_i32x4_splat(0);
650 Объявляет — v128_t a1 = wasm_v128_bitselect(maxval, a.val, wasm_i32x4_gt(a.val, maxval));
651 Объявляет — v128_t a2 = wasm_v128_bitselect(minval, a1, wasm_i32x4_lt(a1, minval));
652 Объявляет — v128_t r = wasm_v8x16_shuffle(a2, a2, 0,1,4,5,8,9,12,13,0,1,4,5,8,9,12,13);
653 Объявляет — ushort t_ptr[8];
654 Вызывает wasm_v128_store(t_ptr, r)
655 Цикл — for (int i=0; i<4; ++i)
656   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707468"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 661 · function

```
void cv::v_rshr_pack_store(uchar * ptr,const v_uint16x8 & a)
```

AST · строки 661–673

```
663 Объявляет — v128_t delta = wasm_i16x8_splat((short)(1 << (n-1)));
664 Объявляет — v128_t a1 = wasm_u16x8_shr(wasm_i16x8_add(a.val, delta), n);
665 Объявляет — v128_t maxval = wasm_i16x8_splat(255);
666 Объявляет — v128_t a2 = wasm_v128_bitselect(maxval, a1, wasm_u16x8_gt(a1, maxval));
667 Объявляет — v128_t r = wasm_v8x16_shuffle(a2, a2, 0,2,4,6,8,10,12,14,0,2,4,6,8,10,12,14);
668 Объявляет — uchar t_ptr[16];
669 Вызывает wasm_v128_store(t_ptr, r)
670 Цикл — for (int i=0; i<8; ++i)
671   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707469"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 675 · function

```
void cv::v_rshr_pack_store(schar * ptr,const v_int16x8 & a)
```

AST · строки 675–689

```
677 Объявляет — v128_t delta = wasm_i16x8_splat(((short)1 << (n-1)));
678 Объявляет — v128_t a1 = wasm_i16x8_shr(wasm_i16x8_add(a.val, delta), n);
679 Объявляет — v128_t maxval = wasm_i16x8_splat(127);
680 Объявляет — v128_t minval = wasm_i16x8_splat(-128);
681 Объявляет — v128_t a2 = wasm_v128_bitselect(maxval, a1, wasm_i16x8_gt(a1, maxval));
682 Объявляет — v128_t a3 = wasm_v128_bitselect(minval, a2, wasm_i16x8_lt(a1, minval));
683 Объявляет — v128_t r = wasm_v8x16_shuffle(a3, a3, 0,2,4,6,8,10,12,14,0,2,4,6,8,10,12,14);
684 Объявляет — schar t_ptr[16];
685 Вызывает wasm_v128_store(t_ptr, r)
686 Цикл — for (int i=0; i<8; ++i)
687   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707470"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 691 · function

```
void cv::v_rshr_pack_store(ushort * ptr,const v_uint32x4 & a)
```

AST · строки 691–703

```
693 Объявляет — v128_t delta = wasm_i32x4_splat(((int)1 << (n-1)));
694 Объявляет — v128_t a1 = wasm_u32x4_shr(wasm_i32x4_add(a.val, delta), n);
695 Объявляет — v128_t maxval = wasm_i32x4_splat(65535);
696 Объявляет — v128_t a2 = wasm_v128_bitselect(maxval, a1, wasm_u32x4_gt(a1, maxval));
697 Объявляет — v128_t r = wasm_v8x16_shuffle(a2, a2, 0,1,4,5,8,9,12,13,0,1,4,5,8,9,12,13);
698 Объявляет — ushort t_ptr[8];
699 Вызывает wasm_v128_store(t_ptr, r)
700 Цикл — for (int i=0; i<4; ++i)
701   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707471"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 705 · function

```
void cv::v_rshr_pack_store(short * ptr,const v_int32x4 & a)
```

AST · строки 705–719

```
707 Объявляет — v128_t delta = wasm_i32x4_splat(((int)1 << (n-1)));
708 Объявляет — v128_t a1 = wasm_i32x4_shr(wasm_i32x4_add(a.val, delta), n);
709 Объявляет — v128_t maxval = wasm_i32x4_splat(32767);
710 Объявляет — v128_t minval = wasm_i32x4_splat(-32768);
711 Объявляет — v128_t a2 = wasm_v128_bitselect(maxval, a1, wasm_i32x4_gt(a1, maxval));
712 Объявляет — v128_t a3 = wasm_v128_bitselect(minval, a2, wasm_i32x4_lt(a1, minval));
713 Объявляет — v128_t r = wasm_v8x16_shuffle(a3, a3, 0,1,4,5,8,9,12,13,0,1,4,5,8,9,12,13);
714 Объявляет — short t_ptr[8];
715 Вызывает wasm_v128_store(t_ptr, r)
716 Цикл — for (int i=0; i<4; ++i)
717   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707472"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 721 · function

```
void cv::v_rshr_pack_store(unsigned * ptr,const v_uint64x2 & a)
```

AST · строки 721–731

```
723 Объявляет — v128_t delta = wasm_i64x2_splat(((int64)1 << (n-1)));
724 Объявляет — v128_t a1 = wasm_u64x2_shr(wasm_i64x2_add(a.val, delta), n);
725 Объявляет — v128_t r = wasm_v8x16_shuffle(a1, a1, 0,1,2,3,8,9,10,11,0,1,2,3,8,9,10,11);
726 Объявляет — unsigned t_ptr[4];
727 Вызывает wasm_v128_store(t_ptr, r)
728 Цикл — for (int i=0; i<2; ++i)
729   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707473"></a>

## cv::v_rshr_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 733 · function

```
void cv::v_rshr_pack_store(int * ptr,const v_int64x2 & a)
```

AST · строки 733–743

```
735 Объявляет — v128_t delta = wasm_i64x2_splat(((int64)1 << (n-1)));
736 Объявляет — v128_t a1 = wasm_i64x2_shr(wasm_i64x2_add(a.val, delta), n);
737 Объявляет — v128_t r = wasm_v8x16_shuffle(a1, a1, 0,1,2,3,8,9,10,11,0,1,2,3,8,9,10,11);
738 Объявляет — int t_ptr[4];
739 Вызывает wasm_v128_store(t_ptr, r)
740 Цикл — for (int i=0; i<2; ++i)
741   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707474"></a>

## cv::v_rshr_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 745 · function

```
void cv::v_rshr_pack_u_store(uchar * ptr,const v_int16x8 & a)
```

AST · строки 745–759

```
747 Объявляет — v128_t delta = wasm_i16x8_splat(((short)1 << (n-1)));
748 Объявляет — v128_t a1 = wasm_i16x8_shr(wasm_i16x8_add(a.val, delta), n);
749 Объявляет — v128_t maxval = wasm_i16x8_splat(255);
750 Объявляет — v128_t minval = wasm_i16x8_splat(0);
751 Объявляет — v128_t a2 = wasm_v128_bitselect(maxval, a1, wasm_i16x8_gt(a1, maxval));
752 Объявляет — v128_t a3 = wasm_v128_bitselect(minval, a2, wasm_i16x8_lt(a1, minval));
753 Объявляет — v128_t r = wasm_v8x16_shuffle(a3, a3, 0,2,4,6,8,10,12,14,0,2,4,6,8,10,12,14);
754 Объявляет — uchar t_ptr[16];
755 Вызывает wasm_v128_store(t_ptr, r)
756 Цикл — for (int i=0; i<8; ++i)
757   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707475"></a>

## cv::v_rshr_pack_u_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 761 · function

```
void cv::v_rshr_pack_u_store(ushort * ptr,const v_int32x4 & a)
```

AST · строки 761–775

```
763 Объявляет — v128_t delta = wasm_i32x4_splat(((int)1 << (n-1)));
764 Объявляет — v128_t a1 = wasm_i32x4_shr(wasm_i32x4_add(a.val, delta), n);
765 Объявляет — v128_t maxval = wasm_i32x4_splat(65535);
766 Объявляет — v128_t minval = wasm_i32x4_splat(0);
767 Объявляет — v128_t a2 = wasm_v128_bitselect(maxval, a1, wasm_i32x4_gt(a1, maxval));
768 Объявляет — v128_t a3 = wasm_v128_bitselect(minval, a2, wasm_i32x4_lt(a1, minval));
769 Объявляет — v128_t r = wasm_v8x16_shuffle(a3, a3, 0,1,4,5,8,9,12,13,0,1,4,5,8,9,12,13);
770 Объявляет — ushort t_ptr[8];
771 Вызывает wasm_v128_store(t_ptr, r)
772 Цикл — for (int i=0; i<4; ++i)
773   Записывает в ptr[i] значение t_ptr[i]
```

<a id="sym-707476"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 777 · function

```
v_uint8x16 cv::v_pack_b(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 777–783

```
779 Объявляет — v128_t maxval = wasm_i16x8_splat(255);
780 Объявляет — v128_t a1 = wasm_v128_bitselect(maxval, a.val, wasm_u16x8_gt(a.val, maxval));
781 Объявляет — v128_t b1 = wasm_v128_bitselect(maxval, b.val, wasm_u16x8_gt(b.val, maxval));
782 Возвращает v_uint8x16(wasm_v8x16_shuffle(a1, b1, 0,2,4,6,8,10,12,14,16,18,20,22,24,26,28,30))
```

<a id="sym-707477"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 785 · function

```
v_uint8x16 cv::v_pack_b(const v_uint32x4 & a,const v_uint32x4 & b,const v_uint32x4 & c,const v_uint32x4 & d)
```

AST · строки 785–796

```
788 Объявляет — v128_t maxval = wasm_i32x4_splat(255);
789 Объявляет — v128_t a1 = wasm_v128_bitselect(maxval, a.val, wasm_u32x4_gt(a.val, maxval));
790 Объявляет — v128_t b1 = wasm_v128_bitselect(maxval, b.val, wasm_u32x4_gt(b.val, maxval));
791 Объявляет — v128_t c1 = wasm_v128_bitselect(maxval, c.val, wasm_u32x4_gt(c.val, maxval));
792 Объявляет — v128_t d1 = wasm_v128_bitselect(maxval, d.val, wasm_u32x4_gt(d.val, maxval));
793 Объявляет — v128_t ab = wasm_v8x16_shuffle(a1, b1, 0,4,8,12,16,20,24,28,0,4,8,12,16,20,24,28);
794 Объявляет — v128_t cd = wasm_v8x16_shuffle(c1, d1, 0,4,8,12,16,20,24,28,0,4,8,12,16,20,24,28);
795 Возвращает v_uint8x16(wasm_v8x16_shuffle(ab, cd, 0,1,2,3,4,5,6,7,16,17,18,19,20,21,22,23))
```

<a id="sym-707478"></a>

## cv::v_pack_b

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 798 · function

```
v_uint8x16 cv::v_pack_b(const v_uint64x2 & a,const v_uint64x2 & b,const v_uint64x2 & c,const v_uint64x2 & d,const v_uint64x2 & e,const v_uint64x2 & f,const v_uint64x2 & g,const v_uint64x2 & h)
```

AST · строки 798–818

```
802 Объявляет — v128_t maxval = wasm_i32x4_splat(255);
803 Объявляет — v128_t a1 = wasm_v128_bitselect(maxval, a.val, ((__u64x2)(a.val) > (__u64x2)maxval));
804 Объявляет — v128_t b1 = wasm_v128_bitselect(maxval, b.val, ((__u64x2)(b.val) > (__u64x2)maxval));
805 Объявляет — v128_t c1 = wasm_v128_bitselect(maxval, c.val, ((__u64x2)(c.val) > (__u64x2)maxval));
806 Объявляет — v128_t d1 = wasm_v128_bitselect(maxval, d.val, ((__u64x2)(d.val) > (__u64x2)maxval));
807 Объявляет — v128_t e1 = wasm_v128_bitselect(maxval, e.val, ((__u64x2)(e.val) > (__u64x2)maxval));
808 Объявляет — v128_t f1 = wasm_v128_bitselect(maxval, f.val, ((__u64x2)(f.val) > (__u64x2)maxval));
809 Объявляет — v128_t g1 = wasm_v128_bitselect(maxval, g.val, ((__u64x2)(g.val) > (__u64x2)maxval));
810 Объявляет — v128_t h1 = wasm_v128_bitselect(maxval, h.val, ((__u64x2)(h.val) > (__u64x2)maxval));
811 Объявляет — v128_t ab = wasm_v8x16_shuffle(a1, b1, 0,8,16,24,0,8,16,24,0,8,16,24,0,8,16,24);
812 Объявляет — v128_t cd = wasm_v8x16_shuffle(c1, d1, 0,8,16,24,0,8,16,24,0,8,16,24,0,8,16,24);
813 Объявляет — v128_t ef = wasm_v8x16_shuffle(e1, f1, 0,8,16,24,0,8,16,24,0,8,16,24,0,8,16,24);
814 Объявляет — v128_t gh = wasm_v8x16_shuffle(g1, h1, 0,8,16,24,0,8,16,24,0,8,16,24,0,8,16,24);
815 Объявляет — v128_t abcd = wasm_v8x16_shuffle(ab, cd, 0,1,2,3,16,17,18,19,0,1,2,3,16,17,18,19);
816 Объявляет — v128_t efgh = wasm_v8x16_shuffle(ef, gh, 0,1,2,3,16,17,18,19,0,1,2,3,16,17,18,19);
817 Возвращает v_uint8x16(wasm_v8x16_shuffle(abcd, efgh, 0,1,2,3,4,5,6,7,16,17,18,19,20,21,22,23))
```

<a id="sym-707479"></a>

## cv::v_matmul

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 820 · function

```
v_float32x4 cv::v_matmul(const v_float32x4 & v,const v_float32x4 & m0,const v_float32x4 & m1,const v_float32x4 & m2,const v_float32x4 & m3)
```

AST · строки 820–834

```
824 Объявляет — v128_t v0 = wasm_f32x4_splat(wasm_f32x4_extract_lane(v.val, 0));
825 Объявляет — v128_t v1 = wasm_f32x4_splat(wasm_f32x4_extract_lane(v.val, 1));
826 Объявляет — v128_t v2 = wasm_f32x4_splat(wasm_f32x4_extract_lane(v.val, 2));
827 Объявляет — v128_t v3 = wasm_f32x4_splat(wasm_f32x4_extract_lane(v.val, 3));
828 Записывает в v0 значение wasm_f32x4_mul(v0, m0.val)
829 Записывает в v1 значение wasm_f32x4_mul(v1, m1.val)
830 Записывает в v2 значение wasm_f32x4_mul(v2, m2.val)
831 Записывает в v3 значение wasm_f32x4_mul(v3, m3.val)
833 Возвращает v_float32x4(wasm_f32x4_add(wasm_f32x4_add(v0, v1), wasm_f32x4_add(v2, v3)))
```

<a id="sym-707480"></a>

## cv::v_matmuladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 836 · function

```
v_float32x4 cv::v_matmuladd(const v_float32x4 & v,const v_float32x4 & m0,const v_float32x4 & m1,const v_float32x4 & m2,const v_float32x4 & a)
```

AST · строки 836–848

```
840 Объявляет — v128_t v0 = wasm_f32x4_splat(wasm_f32x4_extract_lane(v.val, 0));
841 Объявляет — v128_t v1 = wasm_f32x4_splat(wasm_f32x4_extract_lane(v.val, 1));
842 Объявляет — v128_t v2 = wasm_f32x4_splat(wasm_f32x4_extract_lane(v.val, 2));
843 Записывает в v0 значение wasm_f32x4_mul(v0, m0.val)
844 Записывает в v1 значение wasm_f32x4_mul(v1, m1.val)
845 Записывает в v2 значение wasm_f32x4_mul(v2, m2.val)
847 Возвращает v_float32x4(wasm_f32x4_add(wasm_f32x4_add(v0, v1), wasm_f32x4_add(v2, a.val)))
```

<a id="sym-707481"></a>

## cv::OPENCV_HAL_IMPL_WASM_MUL_SAT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 899 · function

```
cv::OPENCV_HAL_IMPL_WASM_MUL_SAT(v_uint8x16,v_uint16x8)
```

Границы Ctags · строки 899–913

```
908 Объявляет — v_uint16x8 a0, a1, b0, b1;
909 Вызывает v_expand(a, a0, a1)
910 Вызывает v_expand(b, b0, b1)
911 Записывает в c значение v_mul_wrap(a0, b0)
912 Записывает в d значение v_mul_wrap(a1, b1)
```

<a id="sym-707482"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 915 · function

```
void cv::v_mul_expand(const v_int8x16 & a,const v_int8x16 & b,v_int16x8 & c,v_int16x8 & d)
```

AST · строки 915–923

```
918 Объявляет — v_int16x8 a0, a1, b0, b1;
919 Вызывает v_expand(a, a0, a1)
920 Вызывает v_expand(b, b0, b1)
921 Записывает в c значение v_mul_wrap(a0, b0)
922 Записывает в d значение v_mul_wrap(a1, b1)
```

<a id="sym-707483"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 925 · function

```
void cv::v_mul_expand(const v_int16x8 & a,const v_int16x8 & b,v_int32x4 & c,v_int32x4 & d)
```

AST · строки 925–933

```
928 Объявляет — v_int32x4 a0, a1, b0, b1;
929 Вызывает v_expand(a, a0, a1)
930 Вызывает v_expand(b, b0, b1)
931 Записывает в c.val значение wasm_i32x4_mul(a0.val, b0.val)
932 Записывает в d.val значение wasm_i32x4_mul(a1.val, b1.val)
```

<a id="sym-707484"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 935 · function

```
void cv::v_mul_expand(const v_uint16x8 & a,const v_uint16x8 & b,v_uint32x4 & c,v_uint32x4 & d)
```

AST · строки 935–943

```
938 Объявляет — v_uint32x4 a0, a1, b0, b1;
939 Вызывает v_expand(a, a0, a1)
940 Вызывает v_expand(b, b0, b1)
941 Записывает в c.val значение wasm_i32x4_mul(a0.val, b0.val)
942 Записывает в d.val значение wasm_i32x4_mul(a1.val, b1.val)
```

<a id="sym-707485"></a>

## cv::v_mul_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 945 · function

```
void cv::v_mul_expand(const v_uint32x4 & a,const v_uint32x4 & b,v_uint64x2 & c,v_uint64x2 & d)
```

AST · строки 945–953

```
948 Объявляет — v_uint64x2 a0, a1, b0, b1;
949 Вызывает v_expand(a, a0, a1)
950 Вызывает v_expand(b, b0, b1)
951 Записывает в c.val значение ((__u64x2)(a0.val) * (__u64x2)(b0.val))
952 Записывает в d.val значение ((__u64x2)(a1.val) * (__u64x2)(b1.val))
```

<a id="sym-707486"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 955 · function

```
v_int16x8 cv::v_mul_hi(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 955–963

```
957 Объявляет — v_int32x4 a0, a1, b0, b1;
958 Вызывает v_expand(a, a0, a1)
959 Вызывает v_expand(b, b0, b1)
960 Объявляет — v128_t c = wasm_i32x4_mul(a0.val, b0.val);
961 Объявляет — v128_t d = wasm_i32x4_mul(a1.val, b1.val);
962 Возвращает v_int16x8(wasm_v8x16_shuffle(c, d, 2,3,6,7,10,11,14,15,18,19,22,23,26,27,30,31))
```

<a id="sym-707487"></a>

## cv::v_mul_hi

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 964 · function

```
v_uint16x8 cv::v_mul_hi(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 964–972

```
966 Объявляет — v_uint32x4 a0, a1, b0, b1;
967 Вызывает v_expand(a, a0, a1)
968 Вызывает v_expand(b, b0, b1)
969 Объявляет — v128_t c = wasm_i32x4_mul(a0.val, b0.val);
970 Объявляет — v128_t d = wasm_i32x4_mul(a1.val, b1.val);
971 Возвращает v_uint16x8(wasm_v8x16_shuffle(c, d, 2,3,6,7,10,11,14,15,18,19,22,23,26,27,30,31))
```

<a id="sym-707488"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 976 · function

```
v_int32x4 cv::v_dotprod(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 976–985

```
978 Объявляет — v128_t a0 = wasm_i32x4_shr(wasm_i32x4_shl(a.val, 16), 16);
979 Объявляет — v128_t a1 = wasm_i32x4_shr(a.val, 16);
980 Объявляет — v128_t b0 = wasm_i32x4_shr(wasm_i32x4_shl(b.val, 16), 16);
981 Объявляет — v128_t b1 = wasm_i32x4_shr(b.val, 16);
982 Объявляет — v128_t c = wasm_i32x4_mul(a0, b0);
983 Объявляет — v128_t d = wasm_i32x4_mul(a1, b1);
984 Возвращает v_int32x4(wasm_i32x4_add(c, d))
```

<a id="sym-707489"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 987 · function

```
v_int32x4 cv::v_dotprod(const v_int16x8 & a,const v_int16x8 & b,const v_int32x4 & c)
```

AST · строки 987–988

```
988 Возвращает v_dotprod(a, b) + c
```

<a id="sym-707490"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 990 · function

```
v_int64x2 cv::v_dotprod(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 990–999

```
992 Объявляет — v128_t a0 = wasm_i64x2_shr(wasm_i64x2_shl(a.val, 32), 32);
993 Объявляет — v128_t a1 = wasm_i64x2_shr(a.val, 32);
994 Объявляет — v128_t b0 = wasm_i64x2_shr(wasm_i64x2_shl(b.val, 32), 32);
995 Объявляет — v128_t b1 = wasm_i64x2_shr(b.val, 32);
996 Объявляет — v128_t c = (v128_t)((__i64x2)a0 * (__i64x2)b0);
997 Объявляет — v128_t d = (v128_t)((__i64x2)a1 * (__i64x2)b1);
998 Возвращает v_int64x2(wasm_i64x2_add(c, d))
```

<a id="sym-707491"></a>

## cv::v_dotprod

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1000 · function

```
v_int64x2 cv::v_dotprod(const v_int32x4 & a,const v_int32x4 & b,const v_int64x2 & c)
```

AST · строки 1000–1003

```
1002 Возвращает v_dotprod(a, b) + c
```

<a id="sym-707492"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1006 · function

```
v_uint32x4 cv::v_dotprod_expand(const v_uint8x16 & a,const v_uint8x16 & b)
```

AST · строки 1006–1016

```
1008 Объявляет — v128_t a0 = wasm_u16x8_shr(wasm_i16x8_shl(a.val, 8), 8);
1009 Объявляет — v128_t a1 = wasm_u16x8_shr(a.val, 8);
1010 Объявляет — v128_t b0 = wasm_u16x8_shr(wasm_i16x8_shl(b.val, 8), 8);
1011 Объявляет — v128_t b1 = wasm_u16x8_shr(b.val, 8);
1012 Возвращает v_uint32x4(( v_dotprod(v_int16x8(a0), v_int16x8(b0)) + v_dotprod(v_int16x8(a1), v_int16x8(b1))).val )
```

<a id="sym-707493"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1017 · function

```
v_uint32x4 cv::v_dotprod_expand(const v_uint8x16 & a,const v_uint8x16 & b,const v_uint32x4 & c)
```

AST · строки 1017–1018

```
1018 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-707494"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1020 · function

```
v_int32x4 cv::v_dotprod_expand(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 1020–1030

```
1022 Объявляет — v128_t a0 = wasm_i16x8_shr(wasm_i16x8_shl(a.val, 8), 8);
1023 Объявляет — v128_t a1 = wasm_i16x8_shr(a.val, 8);
1024 Объявляет — v128_t b0 = wasm_i16x8_shr(wasm_i16x8_shl(b.val, 8), 8);
1025 Объявляет — v128_t b1 = wasm_i16x8_shr(b.val, 8);
1026 Возвращает v_int32x4( v_dotprod(v_int16x8(a0), v_int16x8(b0)) + v_dotprod(v_int16x8(a1), v_int16x8(b1)) )
```

<a id="sym-707495"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1031 · function

```
v_int32x4 cv::v_dotprod_expand(const v_int8x16 & a,const v_int8x16 & b,const v_int32x4 & c)
```

AST · строки 1031–1032

```
1032 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-707496"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1035 · function

```
v_uint64x2 cv::v_dotprod_expand(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 1035–1045

```
1037 Объявляет — v128_t a0 = wasm_u32x4_shr(wasm_i32x4_shl(a.val, 16), 16);
1038 Объявляет — v128_t a1 = wasm_u32x4_shr(a.val, 16);
1039 Объявляет — v128_t b0 = wasm_u32x4_shr(wasm_i32x4_shl(b.val, 16), 16);
1040 Объявляет — v128_t b1 = wasm_u32x4_shr(b.val, 16);
1041 Возвращает v_uint64x2(( v_dotprod(v_int32x4(a0), v_int32x4(b0)) + v_dotprod(v_int32x4(a1), v_int32x4(b1))).val )
```

<a id="sym-707497"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1046 · function

```
v_uint64x2 cv::v_dotprod_expand(const v_uint16x8 & a,const v_uint16x8 & b,const v_uint64x2 & c)
```

AST · строки 1046–1047

```
1047 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-707498"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1049 · function

```
v_int64x2 cv::v_dotprod_expand(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1049–1059

```
1051 Объявляет — v128_t a0 = wasm_i32x4_shr(wasm_i32x4_shl(a.val, 16), 16);
1052 Объявляет — v128_t a1 = wasm_i32x4_shr(a.val, 16);
1053 Объявляет — v128_t b0 = wasm_i32x4_shr(wasm_i32x4_shl(b.val, 16), 16);
1054 Объявляет — v128_t b1 = wasm_i32x4_shr(b.val, 16);
1055 Возвращает v_int64x2(( v_dotprod(v_int32x4(a0), v_int32x4(b0)) + v_dotprod(v_int32x4(a1), v_int32x4(b1))) )
```

<a id="sym-707499"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1061 · function

```
v_int64x2 cv::v_dotprod_expand(const v_int16x8 & a,const v_int16x8 & b,const v_int64x2 & c)
```

AST · строки 1061–1062

```
1062 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-707500"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1065 · function

```
v_float64x2 cv::v_dotprod_expand(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 1065–1066

```
1066 Возвращает v_cvt_f64(v_dotprod(a, b))
```

<a id="sym-707501"></a>

## cv::v_dotprod_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1067 · function

```
v_float64x2 cv::v_dotprod_expand(const v_int32x4 & a,const v_int32x4 & b,const v_float64x2 & c)
```

AST · строки 1067–1068

```
1068 Возвращает v_dotprod_expand(a, b) + c
```

<a id="sym-707502"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1073 · function

```
v_int32x4 cv::v_dotprod_fast(const v_int16x8 & a,const v_int16x8 & b)
```

Возвращает результат v_dotprod с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1073–1074

```
1074 Возвращает v_dotprod(a, b)
```

<a id="sym-707503"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1075 · function

```
v_int32x4 cv::v_dotprod_fast(const v_int16x8 & a,const v_int16x8 & b,const v_int32x4 & c)
```

Возвращает результат v_dotprod с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1075–1076

```
1076 Возвращает v_dotprod(a, b, c)
```

<a id="sym-707504"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1079 · function

```
v_int64x2 cv::v_dotprod_fast(const v_int32x4 & a,const v_int32x4 & b)
```

Возвращает результат v_dotprod с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1079–1080

```
1080 Возвращает v_dotprod(a, b)
```

<a id="sym-707505"></a>

## cv::v_dotprod_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1081 · function

```
v_int64x2 cv::v_dotprod_fast(const v_int32x4 & a,const v_int32x4 & b,const v_int64x2 & c)
```

Возвращает результат v_dotprod с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1081–1082

```
1082 Возвращает v_dotprod(a, b, c)
```

<a id="sym-707506"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1085 · function

```
v_uint32x4 cv::v_dotprod_expand_fast(const v_uint8x16 & a,const v_uint8x16 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1085–1086

```
1086 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-707507"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1087 · function

```
v_uint32x4 cv::v_dotprod_expand_fast(const v_uint8x16 & a,const v_uint8x16 & b,const v_uint32x4 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1087–1088

```
1088 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-707508"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1089 · function

```
v_int32x4 cv::v_dotprod_expand_fast(const v_int8x16 & a,const v_int8x16 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1089–1090

```
1090 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-707509"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1091 · function

```
v_int32x4 cv::v_dotprod_expand_fast(const v_int8x16 & a,const v_int8x16 & b,const v_int32x4 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1091–1092

```
1092 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-707510"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1095 · function

```
v_uint64x2 cv::v_dotprod_expand_fast(const v_uint16x8 & a,const v_uint16x8 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1095–1096

```
1096 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-707511"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1097 · function

```
v_uint64x2 cv::v_dotprod_expand_fast(const v_uint16x8 & a,const v_uint16x8 & b,const v_uint64x2 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1097–1098

```
1098 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-707512"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1099 · function

```
v_int64x2 cv::v_dotprod_expand_fast(const v_int16x8 & a,const v_int16x8 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1099–1100

```
1100 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-707513"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1101 · function

```
v_int64x2 cv::v_dotprod_expand_fast(const v_int16x8 & a,const v_int16x8 & b,const v_int64x2 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1101–1102

```
1102 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-707514"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1105 · function

```
v_float64x2 cv::v_dotprod_expand_fast(const v_int32x4 & a,const v_int32x4 & b)
```

Возвращает результат v_dotprod_expand с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1105–1106

```
1106 Возвращает v_dotprod_expand(a, b)
```

<a id="sym-707515"></a>

## cv::v_dotprod_expand_fast

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1107 · function

```
v_float64x2 cv::v_dotprod_expand_fast(const v_int32x4 & a,const v_int32x4 & b,const v_float64x2 & c)
```

Возвращает результат v_dotprod_expand с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1107–1108

```
1108 Возвращает v_dotprod_expand(a, b, c)
```

<a id="sym-707516"></a>

## cv::OPENCV_HAL_IMPL_WASM_LOGIC_OP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1120 · function

```
v_uint8x16 cv::OPENCV_HAL_IMPL_WASM_LOGIC_OP(v_int8x16)
```

Границы Ctags · строки 1120–1133

```
1132 Возвращает v_float32x4(wasm_f32x4_sqrt(x.val))
```

<a id="sym-707517"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1135 · function

```
v_float32x4 cv::v_invsqrt(const v_float32x4 & x)
```

AST · строки 1135–1139

```
1137 Объявляет — const v128_t _1_0 = wasm_f32x4_splat(1.0);
1138 Возвращает v_float32x4(wasm_f32x4_div(_1_0, wasm_f32x4_sqrt(x.val)))
```

<a id="sym-707518"></a>

## cv::v_sqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1141 · function

```
v_float64x2 cv::v_sqrt(const v_float64x2 & x)
```

AST · строки 1141–1144

```
1143 Возвращает v_float64x2(wasm_f64x2_sqrt(x.val))
```

<a id="sym-707519"></a>

## cv::v_invsqrt

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1146 · function

```
v_float64x2 cv::v_invsqrt(const v_float64x2 & x)
```

AST · строки 1146–1150

```
1148 Объявляет — const v128_t _1_0 = wasm_f64x2_splat(1.0);
1149 Возвращает v_float64x2(wasm_f64x2_div(_1_0, wasm_f64x2_sqrt(x.val)))
```

<a id="sym-707520"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1164 · function

```
cv::v_abs(const v_float32x4 & x)
```

AST · строки 1164–1165

```
1165 Возвращает v_float32x4(wasm_f32x4_abs(x.val))
```

<a id="sym-707521"></a>

## cv::v_abs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1166 · function

```
v_float64x2 cv::v_abs(const v_float64x2 & x)
```

AST · строки 1166–1169

```
1168 Возвращает v_float64x2(wasm_f64x2_abs(x.val))
```

<a id="sym-707522"></a>

## cv::OPENCV_HAL_IMPL_WASM_BIN_FUNC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1179 · function

```
cv::OPENCV_HAL_IMPL_WASM_BIN_FUNC(v_float32x4,v_min,wasm_f32x4_min)
```

Границы Ctags · строки 1179–1253

```
1250 Объявляет — v128_t z = wasm_i32x4_splat(0x7fffffff);
1251 Объявляет — v128_t t = wasm_i32x4_splat(0x7f800000);
1252 Возвращает v_float32x4(wasm_u32x4_lt(wasm_v128_and(a.val, z), t))
```

<a id="sym-707523"></a>

## cv::v_not_nan

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1254 · function

```
v_float64x2 cv::v_not_nan(const v_float64x2 & a)
```

AST · строки 1254–1259

```
1256 Объявляет — v128_t z = wasm_i64x2_splat(0x7fffffffffffffff);
1257 Объявляет — v128_t t = wasm_i64x2_splat(0x7ff0000000000000);
1258 Возвращает v_float64x2((__u64x2)(wasm_v128_and(a.val, z)) < (__u64x2)t)
```

<a id="sym-707524"></a>

## cv::OPENCV_HAL_IMPL_WASM_BIN_FUNC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1261 · function

```
cv::OPENCV_HAL_IMPL_WASM_BIN_FUNC(v_uint8x16,v_add_wrap,wasm_i8x16_add)
```

Границы Ctags · строки 1261–1280

```
1274 Объявляет — uchar a_[16], b_[16];
1275 Вызывает wasm_v128_store(a_, a.val)
1276 Вызывает wasm_v128_store(b_, b.val)
1277 Цикл — for (int i = 0; i < 16; i++)
1278   Записывает в a_[i] значение (uchar)(a_[i] * b_[i])
1279 Возвращает v_uint8x16(wasm_v128_load(a_))
```

<a id="sym-707525"></a>

## cv::v_mul_wrap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1281 · function

```
v_int8x16 cv::v_mul_wrap(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 1281–1289

```
1283 Объявляет — schar a_[16], b_[16];
1284 Вызывает wasm_v128_store(a_, a.val)
1285 Вызывает wasm_v128_store(b_, b.val)
1286 Цикл — for (int i = 0; i < 16; i++)
1287   Записывает в a_[i] значение (schar)(a_[i] * b_[i])
1288 Возвращает v_int8x16(wasm_v128_load(a_))
```

<a id="sym-707526"></a>

## cv::OPENCV_HAL_IMPL_WASM_BIN_FUNC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1294 · function

```
cv::OPENCV_HAL_IMPL_WASM_BIN_FUNC(v_uint16x8,v_mul_wrap,wasm_i16x8_mul)
```

Возвращает результат v_add_wrap с аргументами a - b, b - a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1294–1301

```
1301 Возвращает v_add_wrap(a - b, b - a)
```

<a id="sym-707527"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1302 · function

```
v_uint16x8 cv::v_absdiff(const v_uint16x8 & a,const v_uint16x8 & b)
```

Возвращает результат v_add_wrap с аргументами a - b, b - a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1302–1303

```
1303 Возвращает v_add_wrap(a - b, b - a)
```

<a id="sym-707528"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1304 · function

```
v_uint32x4 cv::v_absdiff(const v_uint32x4 & a,const v_uint32x4 & b)
```

AST · строки 1304–1305

```
1305 Возвращает v_max(a, b) - v_min(a, b)
```

<a id="sym-707529"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1307 · function

```
v_uint8x16 cv::v_absdiff(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 1307–1312

```
1309 Объявляет — v_int8x16 d = v_sub_wrap(a, b);
1310 Объявляет — v_int8x16 m = a < b;
1311 Возвращает v_reinterpret_as_u8(v_sub_wrap(d ^ m, m))
```

<a id="sym-707530"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1313 · function

```
v_uint16x8 cv::v_absdiff(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1313–1316

```
1315 Возвращает v_reinterpret_as_u16(v_sub_wrap(v_max(a, b), v_min(a, b)))
```

<a id="sym-707531"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1317 · function

```
v_uint32x4 cv::v_absdiff(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 1317–1322

```
1319 Объявляет — v_int32x4 d = a - b;
1320 Объявляет — v_int32x4 m = a < b;
1321 Возвращает v_reinterpret_as_u32((d ^ m) - m)
```

<a id="sym-707532"></a>

## cv::v_absdiffs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1325 · function

```
v_int8x16 cv::v_absdiffs(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 1325–1330

```
1327 Объявляет — v_int8x16 d = a - b;
1328 Объявляет — v_int8x16 m = a < b;
1329 Возвращает (d ^ m) - m
```

<a id="sym-707533"></a>

## cv::v_absdiffs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1331 · function

```
v_int16x8 cv::v_absdiffs(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1331–1332

```
1332 Возвращает v_max(a, b) - v_min(a, b)
```

<a id="sym-707534"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1335 · function

```
v_int32x4 cv::v_fma(const v_int32x4 & a,const v_int32x4 & b,const v_int32x4 & c)
```

AST · строки 1335–1338

```
1337 Возвращает a * b + c
```

<a id="sym-707535"></a>

## cv::v_muladd

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1340 · function

```
v_int32x4 cv::v_muladd(const v_int32x4 & a,const v_int32x4 & b,const v_int32x4 & c)
```

Возвращает результат v_fma с аргументами a, b, c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1340–1343

```
1342 Возвращает v_fma(a, b, c)
```

<a id="sym-707536"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1345 · function

```
v_float32x4 cv::v_fma(const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c)
```

AST · строки 1345–1348

```
1347 Возвращает a * b + c
```

<a id="sym-707537"></a>

## cv::v_fma

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1350 · function

```
v_float64x2 cv::v_fma(const v_float64x2 & a,const v_float64x2 & b,const v_float64x2 & c)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENCV_HAL_INTRIN_WASM_HPP
```

AST · строки 1350–1353

```
1352 Возвращает a * b + c
```

<a id="sym-707538"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1355 · function

```
v_float32x4 cv::v_absdiff(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 1355–1359

```
1357 Объявляет — v128_t absmask_vec = wasm_i32x4_splat(0x7fffffff);
1358 Возвращает v_float32x4(wasm_v128_and(wasm_f32x4_sub(a.val, b.val), absmask_vec))
```

<a id="sym-707539"></a>

## cv::v_absdiff

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1360 · function

```
v_float64x2 cv::v_absdiff(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 1360–1364

```
1362 Объявляет — v128_t absmask_vec = wasm_u64x2_shr(wasm_i32x4_splat(-1), 1);
1363 Возвращает v_float64x2(wasm_v128_and(wasm_f64x2_sub(a.val, b.val), absmask_vec))
```

<a id="sym-707540"></a>

## cv::hal_wasm_internal::v_wasm_palignr_u8_class::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1446 · function

```
v128_t cv::hal_wasm_internal::v_wasm_palignr_u8_class::operator ()(const v128_t & a,const v128_t &) const
```

AST · строки 1446–1449

```
1448 Возвращает a
```

<a id="sym-707541"></a>

## cv::hal_wasm_internal::v_wasm_palignr_u8_class::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1456 · function

```
v128_t cv::hal_wasm_internal::v_wasm_palignr_u8_class::operator ()(const v128_t &,const v128_t & b) const
```

AST · строки 1456–1459

```
1458 Возвращает b
```

<a id="sym-707542"></a>

## cv::hal_wasm_internal::v_wasm_palignr_u8_class::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1466 · function

```
v128_t cv::hal_wasm_internal::v_wasm_palignr_u8_class::operator ()(const v128_t & a,const v128_t & b) const
```

AST · строки 1466–1474

```
1468 Операция — enum { imm2 = (sizeof(v128_t) - imm) }
1469 Возвращает wasm_v8x16_shuffle(a, b, imm, imm+1, imm+2, imm+3, imm+4, imm+5, imm+6, imm+7, imm+8, imm+9, imm+10, imm+11, imm+12, imm+13, imm+14, imm+15)
```

<a id="sym-707543"></a>

## cv::hal_wasm_internal::v_wasm_palignr_u8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1478 · function

```
v128_t cv::hal_wasm_internal::v_wasm_palignr_u8(const v128_t & a,const v128_t & b)
```

AST · строки 1478–1482

```
1480 Вызывает CV_StaticAssert((imm >= 0) && (imm <= 16), "Invalid imm for v_wasm_palignr_u8.")
1481 Возвращает v_wasm_palignr_u8_class<imm>()(a, b)
```

<a id="sym-707544"></a>

## cv::v_rotate_right

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1486 · function

```
_Tpvec cv::v_rotate_right(const _Tpvec & a)
```

AST · строки 1486–1492

```
1488 Объявляет — using namespace hal_wasm_internal;
1489 Операция — enum { imm2 = (imm * sizeof(typename _Tpvec::lane_type)) }
1490 Объявляет — v128_t z = wasm_i8x16_splat(0);
1491 Возвращает _Tpvec(v_wasm_palignr_u8<imm2>(a.val, z))
```

<a id="sym-707545"></a>

## cv::v_rotate_left

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1495 · function

```
_Tpvec cv::v_rotate_left(const _Tpvec & a)
```

AST · строки 1495–1501

```
1497 Объявляет — using namespace hal_wasm_internal;
1498 Операция — enum { imm2 = ((_Tpvec::nlanes - imm) * sizeof(typename _Tpvec::lane_type)) }
1499 Объявляет — v128_t z = wasm_i8x16_splat(0);
1500 Возвращает _Tpvec(v_wasm_palignr_u8<imm2>(z, a.val))
```

<a id="sym-707546"></a>

## cv::v_rotate_right

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1504 · function

```
_Tpvec cv::v_rotate_right(const _Tpvec & a,const _Tpvec & b)
```

AST · строки 1504–1509

```
1506 Объявляет — using namespace hal_wasm_internal;
1507 Операция — enum { imm2 = (imm * sizeof(typename _Tpvec::lane_type)) }
1508 Возвращает _Tpvec(v_wasm_palignr_u8<imm2>(a.val, b.val))
```

<a id="sym-707547"></a>

## cv::v_rotate_left

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1512 · function

```
_Tpvec cv::v_rotate_left(const _Tpvec & a,const _Tpvec & b)
```

AST · строки 1512–1517

```
1514 Объявляет — using namespace hal_wasm_internal;
1515 Операция — enum { imm2 = ((_Tpvec::nlanes - imm) * sizeof(typename _Tpvec::lane_type)) }
1516 Возвращает _Tpvec(v_wasm_palignr_u8<imm2>(b.val, a.val))
```

<a id="sym-707548"></a>

## cv::OPENCV_HAL_IMPL_WASM_LOADSTORE_INT_OP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1566 · function

```
cv::OPENCV_HAL_IMPL_WASM_LOADSTORE_INT_OP(v_uint8x16,uchar)
```

Границы Ctags · строки 1566–1580

```
1580 Возвращает v_uint8x16(wasm_v8x16_shuffle(a.val, a.val, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0))
```

<a id="sym-707549"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1582 · function

```
v_int8x16 cv::v_reverse(const v_int8x16 & a)
```

AST · строки 1582–1583

```
1583 Возвращает v_reinterpret_as_s8(v_reverse(v_reinterpret_as_u8(a)))
```

<a id="sym-707550"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1585 · function

```
v_uint16x8 cv::v_reverse(const v_uint16x8 & a)
```

AST · строки 1585–1586

```
1586 Возвращает v_uint16x8(wasm_v8x16_shuffle(a.val, a.val, 14, 15, 12, 13, 10, 11, 8, 9, 6, 7, 4, 5, 2, 3, 0, 1))
```

<a id="sym-707551"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1588 · function

```
v_int16x8 cv::v_reverse(const v_int16x8 & a)
```

AST · строки 1588–1589

```
1589 Возвращает v_reinterpret_as_s16(v_reverse(v_reinterpret_as_u16(a)))
```

<a id="sym-707552"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1591 · function

```
v_uint32x4 cv::v_reverse(const v_uint32x4 & a)
```

AST · строки 1591–1592

```
1592 Возвращает v_uint32x4(wasm_v8x16_shuffle(a.val, a.val, 12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3))
```

<a id="sym-707553"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1594 · function

```
v_int32x4 cv::v_reverse(const v_int32x4 & a)
```

AST · строки 1594–1595

```
1595 Возвращает v_reinterpret_as_s32(v_reverse(v_reinterpret_as_u32(a)))
```

<a id="sym-707554"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1597 · function

```
v_float32x4 cv::v_reverse(const v_float32x4 & a)
```

AST · строки 1597–1598

```
1598 Возвращает v_reinterpret_as_f32(v_reverse(v_reinterpret_as_u32(a)))
```

<a id="sym-707555"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1600 · function

```
v_uint64x2 cv::v_reverse(const v_uint64x2 & a)
```

AST · строки 1600–1601

```
1601 Возвращает v_uint64x2(wasm_v8x16_shuffle(a.val, a.val, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7))
```

<a id="sym-707556"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1603 · function

```
v_int64x2 cv::v_reverse(const v_int64x2 & a)
```

AST · строки 1603–1604

```
1604 Возвращает v_reinterpret_as_s64(v_reverse(v_reinterpret_as_u64(a)))
```

<a id="sym-707557"></a>

## cv::v_reverse

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1606 · function

```
v_float64x2 cv::v_reverse(const v_float64x2 & a)
```

AST · строки 1606–1607

```
1607 Возвращает v_reinterpret_as_f64(v_reverse(v_reinterpret_as_u64(a)))
```

<a id="sym-707558"></a>

## cv::OPENCV_HAL_IMPL_WASM_REDUCE_OP_4_SUM

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1619 · function

```
cv::OPENCV_HAL_IMPL_WASM_REDUCE_OP_4_SUM(v_uint32x4,unsigned,v128_t,i32x4,i32x4)
```

Границы Ctags · строки 1619–1660

```
1657 Объявляет — v128_t ac = wasm_f32x4_add(wasm_unpacklo_i32x4(a.val, c.val), wasm_unpackhi_i32x4(a.val, c.val));
1658 Объявляет — v128_t bd = wasm_f32x4_add(wasm_unpacklo_i32x4(b.val, d.val), wasm_unpackhi_i32x4(b.val, d.val));
1659 Возвращает v_float32x4(wasm_f32x4_add(wasm_unpacklo_i32x4(ac, bd), wasm_unpackhi_i32x4(ac, bd)))
```

<a id="sym-707559"></a>

## cv::OPENCV_HAL_IMPL_WASM_REDUCE_OP

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1674 · function

```
cv::OPENCV_HAL_IMPL_WASM_REDUCE_OP(v_uint8x16,uchar,max,std::max)
```

Границы Ctags · строки 1674–1697

```
1691 Объявляет — v_uint16x8 l16, h16;
1692 Объявляет — v_uint32x4 l16_l32, l16_h32, h16_l32, h16_h32;
1693 Вызывает v_expand(v_absdiff(a, b), l16, h16)
1694 Вызывает v_expand(l16, l16_l32, l16_h32)
1695 Вызывает v_expand(h16, h16_l32, h16_h32)
1696 Возвращает v_reduce_sum(l16_l32+l16_h32+h16_l32+h16_h32)
```

<a id="sym-707560"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1698 · function

```
unsigned cv::v_reduce_sad(const v_int8x16 & a,const v_int8x16 & b)
```

AST · строки 1698–1706

```
1700 Объявляет — v_uint16x8 l16, h16;
1701 Объявляет — v_uint32x4 l16_l32, l16_h32, h16_l32, h16_h32;
1702 Вызывает v_expand(v_absdiff(a, b), l16, h16)
1703 Вызывает v_expand(l16, l16_l32, l16_h32)
1704 Вызывает v_expand(h16, h16_l32, h16_h32)
1705 Возвращает v_reduce_sum(l16_l32+l16_h32+h16_l32+h16_h32)
```

<a id="sym-707561"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1707 · function

```
unsigned cv::v_reduce_sad(const v_uint16x8 & a,const v_uint16x8 & b)
```

AST · строки 1707–1712

```
1709 Объявляет — v_uint32x4 l, h;
1710 Вызывает v_expand(v_absdiff(a, b), l, h)
1711 Возвращает v_reduce_sum(l + h)
```

<a id="sym-707562"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1713 · function

```
unsigned cv::v_reduce_sad(const v_int16x8 & a,const v_int16x8 & b)
```

AST · строки 1713–1718

```
1715 Объявляет — v_uint32x4 l, h;
1716 Вызывает v_expand(v_absdiff(a, b), l, h)
1717 Возвращает v_reduce_sum(l + h)
```

<a id="sym-707563"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1719 · function

```
unsigned cv::v_reduce_sad(const v_uint32x4 & a,const v_uint32x4 & b)
```

AST · строки 1719–1722

```
1721 Возвращает v_reduce_sum(v_absdiff(a, b))
```

<a id="sym-707564"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1723 · function

```
unsigned cv::v_reduce_sad(const v_int32x4 & a,const v_int32x4 & b)
```

AST · строки 1723–1726

```
1725 Возвращает v_reduce_sum(v_absdiff(a, b))
```

<a id="sym-707565"></a>

## cv::v_reduce_sad

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1727 · function

```
float cv::v_reduce_sad(const v_float32x4 & a,const v_float32x4 & b)
```

AST · строки 1727–1730

```
1729 Возвращает v_reduce_sum(v_absdiff(a, b))
```

<a id="sym-707566"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1732 · function

```
v_uint8x16 cv::v_popcount(const v_uint8x16 & a)
```

AST · строки 1732–1742

```
1734 Объявляет — v128_t m1 = wasm_i32x4_splat(0x55555555);
1735 Объявляет — v128_t m2 = wasm_i32x4_splat(0x33333333);
1736 Объявляет — v128_t m4 = wasm_i32x4_splat(0x0f0f0f0f);
1737 Объявляет — v128_t p = a.val;
1738 Записывает в p значение wasm_i32x4_add(wasm_v128_and(wasm_u32x4_shr(p, 1), m1), wasm_v128_and(p, m1))
1739 Записывает в p значение wasm_i32x4_add(wasm_v128_and(wasm_u32x4_shr(p, 2), m2), wasm_v128_and(p, m2))
1740 Записывает в p значение wasm_i32x4_add(wasm_v128_and(wasm_u32x4_shr(p, 4), m4), wasm_v128_and(p, m4))
1741 Возвращает v_uint8x16(p)
```

<a id="sym-707567"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1743 · function

```
v_uint16x8 cv::v_popcount(const v_uint16x8 & a)
```

AST · строки 1743–1748

```
1745 Объявляет — v_uint8x16 p = v_popcount(v_reinterpret_as_u8(a));
1746 Обновляет p операцией += с v_rotate_right<1>(p)
1747 Возвращает v_reinterpret_as_u16(p) & v_setall_u16(0x00ff)
```

<a id="sym-707568"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1749 · function

```
v_uint32x4 cv::v_popcount(const v_uint32x4 & a)
```

AST · строки 1749–1755

```
1751 Объявляет — v_uint8x16 p = v_popcount(v_reinterpret_as_u8(a));
1752 Обновляет p операцией += с v_rotate_right<1>(p)
1753 Обновляет p операцией += с v_rotate_right<2>(p)
1754 Возвращает v_reinterpret_as_u32(p) & v_setall_u32(0x000000ff)
```

<a id="sym-707569"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1756 · function

```
v_uint64x2 cv::v_popcount(const v_uint64x2 & a)
```

AST · строки 1756–1763

```
1758 Объявляет — uint64 a_[2], b_[2] = { 0 };
1759 Вызывает wasm_v128_store(a_, a.val)
1760 Цикл — for (int i = 0; i < 16; i++)
1761   Обновляет b_[i / 8] операцией += с popCountTable[((uint8_t*)a_)[i]]
1762 Возвращает v_uint64x2(wasm_v128_load(b_))
```

<a id="sym-707570"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1764 · function

```
v_uint8x16 cv::v_popcount(const v_int8x16 & a)
```

AST · строки 1764–1765

```
1765 Возвращает v_popcount(v_reinterpret_as_u8(a))
```

<a id="sym-707571"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1766 · function

```
v_uint16x8 cv::v_popcount(const v_int16x8 & a)
```

AST · строки 1766–1767

```
1767 Возвращает v_popcount(v_reinterpret_as_u16(a))
```

<a id="sym-707572"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1768 · function

```
v_uint32x4 cv::v_popcount(const v_int32x4 & a)
```

AST · строки 1768–1769

```
1769 Возвращает v_popcount(v_reinterpret_as_u32(a))
```

<a id="sym-707573"></a>

## cv::v_popcount

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1770 · function

```
v_uint64x2 cv::v_popcount(const v_int64x2 & a)
```

AST · строки 1770–1771

```
1771 Возвращает v_popcount(v_reinterpret_as_u64(a))
```

<a id="sym-707574"></a>

## cv::OPENCV_HAL_IMPL_WASM_CHECK_SIGNS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1788 · function

```
cv::OPENCV_HAL_IMPL_WASM_CHECK_SIGNS(v_uint8x16,i8x16,schar)
```

Границы Ctags · строки 1788–1817

```
1817 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a)))
```

<a id="sym-707575"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1818 · function

```
int cv::v_scan_forward(const v_uint8x16 & a)
```

AST · строки 1818–1818

```
1818 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a)))
```

<a id="sym-707576"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1819 · function

```
int cv::v_scan_forward(const v_int16x8 & a)
```

AST · строки 1819–1819

```
1819 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 2
```

<a id="sym-707577"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1820 · function

```
int cv::v_scan_forward(const v_uint16x8 & a)
```

AST · строки 1820–1820

```
1820 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 2
```

<a id="sym-707578"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1821 · function

```
int cv::v_scan_forward(const v_int32x4 & a)
```

AST · строки 1821–1821

```
1821 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 4
```

<a id="sym-707579"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1822 · function

```
int cv::v_scan_forward(const v_uint32x4 & a)
```

AST · строки 1822–1822

```
1822 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 4
```

<a id="sym-707580"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1823 · function

```
int cv::v_scan_forward(const v_float32x4 & a)
```

AST · строки 1823–1823

```
1823 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 4
```

<a id="sym-707581"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1824 · function

```
int cv::v_scan_forward(const v_int64x2 & a)
```

AST · строки 1824–1824

```
1824 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 8
```

<a id="sym-707582"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1825 · function

```
int cv::v_scan_forward(const v_uint64x2 & a)
```

AST · строки 1825–1825

```
1825 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 8
```

<a id="sym-707583"></a>

## cv::v_scan_forward

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1826 · function

```
int cv::v_scan_forward(const v_float64x2 & a)
```

AST · строки 1826–1826

```
1826 Возвращает trailingZeros32(v_signmask(v_reinterpret_as_s8(a))) / 8
```

<a id="sym-707584"></a>

## cv::OPENCV_HAL_IMPL_WASM_SELECT

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1835 · function

```
v_uint8x16 cv::OPENCV_HAL_IMPL_WASM_SELECT(v_int8x16)
```

Границы Ctags · строки 1835–1911

```
1910 Возвращает v_rotate_right<s>(a, b)
```

<a id="sym-707585"></a>

## cv::v_round

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1913 · function

```
v_int32x4 cv::v_round(const v_float32x4 & a)
```

AST · строки 1913–1917

```
1915 Объявляет — v128_t h = wasm_f32x4_splat(0.5);
1916 Возвращает v_int32x4(wasm_i32x4_trunc_saturate_f32x4(wasm_f32x4_add(a.val, h)))
```

<a id="sym-707586"></a>

## cv::v_floor

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1919 · function

```
v_int32x4 cv::v_floor(const v_float32x4 & a)
```

AST · строки 1919–1924

```
1921 Объявляет — v128_t a1 = wasm_i32x4_trunc_saturate_f32x4(a.val);
1922 Объявляет — v128_t mask = wasm_f32x4_lt(a.val, wasm_f32x4_convert_i32x4(a1));
1923 Возвращает v_int32x4(wasm_i32x4_add(a1, mask))
```

<a id="sym-707587"></a>

## cv::v_ceil

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1926 · function

```
v_int32x4 cv::v_ceil(const v_float32x4 & a)
```

AST · строки 1926–1931

```
1928 Объявляет — v128_t a1 = wasm_i32x4_trunc_saturate_f32x4(a.val);
1929 Объявляет — v128_t mask = wasm_f32x4_gt(a.val, wasm_f32x4_convert_i32x4(a1));
1930 Возвращает v_int32x4(wasm_i32x4_sub(a1, mask))
```

<a id="sym-707588"></a>

## cv::v_trunc

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1933 · function

```
v_int32x4 cv::v_trunc(const v_float32x4 & a)
```

AST · строки 1933–1934

```
1934 Возвращает v_int32x4(wasm_i32x4_trunc_saturate_f32x4(a.val))
```

<a id="sym-707589"></a>

## cv::OPENCV_HAL_IMPL_WASM_MATH_FUNC

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1949 · function

```
cv::OPENCV_HAL_IMPL_WASM_MATH_FUNC(v_round,cvRound)
```

Границы Ctags · строки 1949–1965

```
1956 Объявляет — double a_[2], b_[2];
1957 Вызывает wasm_v128_store(a_, a.val)
1958 Вызывает wasm_v128_store(b_, b.val)
1959 Объявляет — int c_[4];
1960 Записывает в c_[0] значение cvRound(a_[0])
1961 Записывает в c_[1] значение cvRound(a_[1])
1962 Записывает в c_[2] значение cvRound(b_[0])
1963 Записывает в c_[3] значение cvRound(b_[1])
1964 Возвращает v_int32x4(wasm_v128_load(c_))
```

<a id="sym-707590"></a>

## cv::OPENCV_HAL_IMPL_WASM_TRANSPOSE4x4

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1984 · function

```
cv::OPENCV_HAL_IMPL_WASM_TRANSPOSE4x4(v_uint32x4,i32x4)
```

Границы Ctags · строки 1984–1996

```
1991 Объявляет — v128_t t00 = wasm_v128_load(ptr);
1992 Объявляет — v128_t t01 = wasm_v128_load(ptr + 16);
1994 Записывает в a.val значение wasm_v8x16_shuffle(t00, t01, 0,2,4,6,8,10,12,14,16,18,20,22,24,26,28,30)
1995 Записывает в b.val значение wasm_v8x16_shuffle(t00, t01, 1,3,5,7,9,11,13,15,17,19,21,23,25,27,29,31)
```

<a id="sym-707591"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 1998 · function

```
void cv::v_load_deinterleave(const uchar * ptr,v_uint8x16 & a,v_uint8x16 & b,v_uint8x16 & c)
```

AST · строки 1998–2011

```
2000 Объявляет — v128_t t00 = wasm_v128_load(ptr);
2001 Объявляет — v128_t t01 = wasm_v128_load(ptr + 16);
2002 Объявляет — v128_t t02 = wasm_v128_load(ptr + 32);
2004 Объявляет — v128_t t10 = wasm_v8x16_shuffle(t00, t01, 0,3,6,9,12,15,18,21,24,27,30,1,2,4,5,7);
2005 Объявляет — v128_t t11 = wasm_v8x16_shuffle(t00, t01, 1,4,7,10,13,16,19,22,25,28,31,0,2,3,5,6);
2006 Объявляет — v128_t t12 = wasm_v8x16_shuffle(t00, t01, 2,5,8,11,14,17,20,23,26,29,0,1,3,4,6,7);
2008 Записывает в a.val значение wasm_v8x16_shuffle(t10, t02, 0,1,2,3,4,5,6,7,8,9,10,17,20,23,26,29)
2009 Записывает в b.val значение wasm_v8x16_shuffle(t11, t02, 0,1,2,3,4,5,6,7,8,9,10,18,21,24,27,30)
2010 Записывает в c.val значение wasm_v8x16_shuffle(t12, t02, 0,1,2,3,4,5,6,7,8,9,16,19,22,25,28,31)
```

<a id="sym-707592"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2013 · function

```
void cv::v_load_deinterleave(const uchar * ptr,v_uint8x16 & a,v_uint8x16 & b,v_uint8x16 & c,v_uint8x16 & d)
```

AST · строки 2013–2029

```
2015 Объявляет — v128_t u0 = wasm_v128_load(ptr);
2016 Объявляет — v128_t u1 = wasm_v128_load(ptr + 16);
2017 Объявляет — v128_t u2 = wasm_v128_load(ptr + 32);
2018 Объявляет — v128_t u3 = wasm_v128_load(ptr + 48);
2020 Объявляет — v128_t v0 = wasm_v8x16_shuffle(u0, u1, 0,4,8,12,16,20,24,28,1,5,9,13,17,21,25,29);
2021 Объявляет — v128_t v1 = wasm_v8x16_shuffle(u2, u3, 0,4,8,12,16,20,24,28,1,5,9,13,17,21,25,29);
2022 Объявляет — v128_t v2 = wasm_v8x16_shuffle(u0, u1, 2,6,10,14,18,22,26,30,3,7,11,15,19,23,27,31);
2023 Объявляет — v128_t v3 = wasm_v8x16_shuffle(u2, u3, 2,6,10,14,18,22,26,30,3,7,11,15,19,23,27,31);
2025 Записывает в a.val значение wasm_v8x16_shuffle(v0, v1, 0,1,2,3,4,5,6,7,16,17,18,19,20,21,22,23)
2026 Записывает в b.val значение wasm_v8x16_shuffle(v0, v1, 8,9,10,11,12,13,14,15,24,25,26,27,28,29,30,31)
2027 Записывает в c.val значение wasm_v8x16_shuffle(v2, v3, 0,1,2,3,4,5,6,7,16,17,18,19,20,21,22,23)
2028 Записывает в d.val значение wasm_v8x16_shuffle(v2, v3, 8,9,10,11,12,13,14,15,24,25,26,27,28,29,30,31)
```

<a id="sym-707593"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2031 · function

```
void cv::v_load_deinterleave(const ushort * ptr,v_uint16x8 & a,v_uint16x8 & b)
```

AST · строки 2031–2038

```
2033 Объявляет — v128_t v0 = wasm_v128_load(ptr);
2034 Объявляет — v128_t v1 = wasm_v128_load(ptr + 8);
2036 Записывает в a.val значение wasm_v8x16_shuffle(v0, v1, 0,1,4,5,8,9,12,13,16,17,20,21,24,25,28,29)
2037 Записывает в b.val значение wasm_v8x16_shuffle(v0, v1, 2,3,6,7,10,11,14,15,18,19,22,23,26,27,30,31)
```

<a id="sym-707594"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2040 · function

```
void cv::v_load_deinterleave(const ushort * ptr,v_uint16x8 & a,v_uint16x8 & b,v_uint16x8 & c)
```

AST · строки 2040–2053

```
2042 Объявляет — v128_t t00 = wasm_v128_load(ptr);
2043 Объявляет — v128_t t01 = wasm_v128_load(ptr + 8);
2044 Объявляет — v128_t t02 = wasm_v128_load(ptr + 16);
2046 Объявляет — v128_t t10 = wasm_v8x16_shuffle(t00, t01, 0,1,6,7,12,13,18,19,24,25,30,31,2,3,4,5);
2047 Объявляет — v128_t t11 = wasm_v8x16_shuffle(t00, t01, 2,3,8,9,14,15,20,21,26,27,0,1,4,5,6,7);
2048 Объявляет — v128_t t12 = wasm_v8x16_shuffle(t00, t01, 4,5,10,11,16,17,22,23,28,29,0,1,2,3,6,7);
2050 Записывает в a.val значение wasm_v8x16_shuffle(t10, t02, 0,1,2,3,4,5,6,7,8,9,10,11,20,21,26,27)
2051 Записывает в b.val значение wasm_v8x16_shuffle(t11, t02, 0,1,2,3,4,5,6,7,8,9,16,17,22,23,28,29)
2052 Записывает в c.val значение wasm_v8x16_shuffle(t12, t02, 0,1,2,3,4,5,6,7,8,9,18,19,24,25,30,31)
```

<a id="sym-707595"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2055 · function

```
void cv::v_load_deinterleave(const ushort * ptr,v_uint16x8 & a,v_uint16x8 & b,v_uint16x8 & c,v_uint16x8 & d)
```

AST · строки 2055–2071

```
2057 Объявляет — v128_t u0 = wasm_v128_load(ptr);
2058 Объявляет — v128_t u1 = wasm_v128_load(ptr + 8);
2059 Объявляет — v128_t u2 = wasm_v128_load(ptr + 16);
2060 Объявляет — v128_t u3 = wasm_v128_load(ptr + 24);
2062 Объявляет — v128_t v0 = wasm_v8x16_shuffle(u0, u1, 0,1,8,9,16,17,24,25,2,3,10,11,18,19,26,27);
2063 Объявляет — v128_t v1 = wasm_v8x16_shuffle(u2, u3, 0,1,8,9,16,17,24,25,2,3,10,11,18,19,26,27);
2064 Объявляет — v128_t v2 = wasm_v8x16_shuffle(u0, u1, 4,5,12,13,20,21,28,29,6,7,14,15,22,23,30,31);
2065 Объявляет — v128_t v3 = wasm_v8x16_shuffle(u2, u3, 4,5,12,13,20,21,28,29,6,7,14,15,22,23,30,31);
2067 Записывает в a.val значение wasm_v8x16_shuffle(v0, v1, 0,1,2,3,4,5,6,7,16,17,18,19,20,21,22,23)
2068 Записывает в b.val значение wasm_v8x16_shuffle(v0, v1, 8,9,10,11,12,13,14,15,24,25,26,27,28,29,30,31)
2069 Записывает в c.val значение wasm_v8x16_shuffle(v2, v3, 0,1,2,3,4,5,6,7,16,17,18,19,20,21,22,23)
2070 Записывает в d.val значение wasm_v8x16_shuffle(v2, v3, 8,9,10,11,12,13,14,15,24,25,26,27,28,29,30,31)
```

<a id="sym-707596"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2073 · function

```
void cv::v_load_deinterleave(const unsigned * ptr,v_uint32x4 & a,v_uint32x4 & b)
```

AST · строки 2073–2080

```
2075 Объявляет — v128_t v0 = wasm_v128_load(ptr);
2076 Объявляет — v128_t v1 = wasm_v128_load(ptr + 4);
2078 Записывает в a.val значение wasm_v8x16_shuffle(v0, v1, 0,1,2,3,8,9,10,11,16,17,18,19,24,25,26,27)
2079 Записывает в b.val значение wasm_v8x16_shuffle(v0, v1, 4,5,6,7,12,13,14,15,20,21,22,23,28,29,30,31)
```

<a id="sym-707597"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2082 · function

```
void cv::v_load_deinterleave(const unsigned * ptr,v_uint32x4 & a,v_uint32x4 & b,v_uint32x4 & c)
```

AST · строки 2082–2095

```
2084 Объявляет — v128_t t00 = wasm_v128_load(ptr);
2085 Объявляет — v128_t t01 = wasm_v128_load(ptr + 4);
2086 Объявляет — v128_t t02 = wasm_v128_load(ptr + 8);
2088 Объявляет — v128_t t10 = wasm_v8x16_shuffle(t00, t01, 0,1,2,3,12,13,14,15,24,25,26,27,4,5,6,7);
2089 Объявляет — v128_t t11 = wasm_v8x16_shuffle(t00, t01, 4,5,6,7,16,17,18,19,28,29,30,31,0,1,2,3);
2090 Объявляет — v128_t t12 = wasm_v8x16_shuffle(t00, t01, 8,9,10,11,20,21,22,23,0,1,2,3,4,5,6,7);
2092 Записывает в a.val значение wasm_v8x16_shuffle(t10, t02, 0,1,2,3,4,5,6,7,8,9,10,11,20,21,22,23)
2093 Записывает в b.val значение wasm_v8x16_shuffle(t11, t02, 0,1,2,3,4,5,6,7,8,9,10,11,24,25,26,27)
2094 Записывает в c.val значение wasm_v8x16_shuffle(t12, t02, 0,1,2,3,4,5,6,7,16,17,18,19,28,29,30,31)
```

<a id="sym-707598"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2097 · function

```
void cv::v_load_deinterleave(const unsigned * ptr,v_uint32x4 & a,v_uint32x4 & b,v_uint32x4 & c,v_uint32x4 & d)
```

AST · строки 2097–2105

```
2099 Объявляет — v_uint32x4 s0(wasm_v128_load(ptr));
2100 Объявляет — v_uint32x4 s1(wasm_v128_load(ptr + 4));
2101 Объявляет — v_uint32x4 s2(wasm_v128_load(ptr + 8));
2102 Объявляет — v_uint32x4 s3(wasm_v128_load(ptr + 12));
2104 Вызывает v_transpose4x4(s0, s1, s2, s3, a, b, c, d)
```

<a id="sym-707599"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2107 · function

```
void cv::v_load_deinterleave(const float * ptr,v_float32x4 & a,v_float32x4 & b)
```

AST · строки 2107–2114

```
2109 Объявляет — v128_t v0 = wasm_v128_load(ptr);
2110 Объявляет — v128_t v1 = wasm_v128_load((ptr + 4));
2112 Записывает в a.val значение wasm_v8x16_shuffle(v0, v1, 0,1,2,3,8,9,10,11,16,17,18,19,24,25,26,27)
2113 Записывает в b.val значение wasm_v8x16_shuffle(v0, v1, 4,5,6,7,12,13,14,15,20,21,22,23,28,29,30,31)
```

<a id="sym-707600"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2116 · function

```
void cv::v_load_deinterleave(const float * ptr,v_float32x4 & a,v_float32x4 & b,v_float32x4 & c)
```

AST · строки 2116–2129

```
2118 Объявляет — v128_t t00 = wasm_v128_load(ptr);
2119 Объявляет — v128_t t01 = wasm_v128_load(ptr + 4);
2120 Объявляет — v128_t t02 = wasm_v128_load(ptr + 8);
2122 Объявляет — v128_t t10 = wasm_v8x16_shuffle(t00, t01, 0,1,2,3,12,13,14,15,24,25,26,27,4,5,6,7);
2123 Объявляет — v128_t t11 = wasm_v8x16_shuffle(t00, t01, 4,5,6,7,16,17,18,19,28,29,30,31,0,1,2,3);
2124 Объявляет — v128_t t12 = wasm_v8x16_shuffle(t00, t01, 8,9,10,11,20,21,22,23,0,1,2,3,4,5,6,7);
2126 Записывает в a.val значение wasm_v8x16_shuffle(t10, t02, 0,1,2,3,4,5,6,7,8,9,10,11,20,21,22,23)
2127 Записывает в b.val значение wasm_v8x16_shuffle(t11, t02, 0,1,2,3,4,5,6,7,8,9,10,11,24,25,26,27)
2128 Записывает в c.val значение wasm_v8x16_shuffle(t12, t02, 0,1,2,3,4,5,6,7,16,17,18,19,28,29,30,31)
```

<a id="sym-707601"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2131 · function

```
void cv::v_load_deinterleave(const float * ptr,v_float32x4 & a,v_float32x4 & b,v_float32x4 & c,v_float32x4 & d)
```

AST · строки 2131–2139

```
2133 Объявляет — v_float32x4 s0(wasm_v128_load(ptr));
2134 Объявляет — v_float32x4 s1(wasm_v128_load(ptr + 4));
2135 Объявляет — v_float32x4 s2(wasm_v128_load(ptr + 8));
2136 Объявляет — v_float32x4 s3(wasm_v128_load(ptr + 12));
2138 Вызывает v_transpose4x4(s0, s1, s2, s3, a, b, c, d)
```

<a id="sym-707602"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2141 · function

```
void cv::v_load_deinterleave(const uint64 * ptr,v_uint64x2 & a,v_uint64x2 & b)
```

AST · строки 2141–2148

```
2143 Объявляет — v128_t t0 = wasm_v128_load(ptr);
2144 Объявляет — v128_t t1 = wasm_v128_load(ptr + 2);
2146 Записывает в a.val значение wasm_unpacklo_i64x2(t0, t1)
2147 Записывает в b.val значение wasm_unpackhi_i64x2(t0, t1)
```

<a id="sym-707603"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2150 · function

```
void cv::v_load_deinterleave(const uint64 * ptr,v_uint64x2 & a,v_uint64x2 & b,v_uint64x2 & c)
```

AST · строки 2150–2159

```
2152 Объявляет — v128_t t0 = wasm_v128_load(ptr);
2153 Объявляет — v128_t t1 = wasm_v128_load(ptr + 2);
2154 Объявляет — v128_t t2 = wasm_v128_load(ptr + 4);
2156 Записывает в a.val значение wasm_v8x16_shuffle(t0, t1, 0,1,2,3,4,5,6,7,24,25,26,27,28,29,30,31)
2157 Записывает в b.val значение wasm_v8x16_shuffle(t0, t2, 8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23)
2158 Записывает в c.val значение wasm_v8x16_shuffle(t1, t2, 0,1,2,3,4,5,6,7,24,25,26,27,28,29,30,31)
```

<a id="sym-707604"></a>

## cv::v_load_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2161 · function

```
void cv::v_load_deinterleave(const uint64 * ptr,v_uint64x2 & a,v_uint64x2 & b,v_uint64x2 & c,v_uint64x2 & d)
```

AST · строки 2161–2173

```
2164 Объявляет — v128_t t0 = wasm_v128_load(ptr);
2165 Объявляет — v128_t t1 = wasm_v128_load(ptr + 2);
2166 Объявляет — v128_t t2 = wasm_v128_load(ptr + 4);
2167 Объявляет — v128_t t3 = wasm_v128_load(ptr + 6);
2169 Записывает в a.val значение wasm_unpacklo_i64x2(t0, t2)
2170 Записывает в b.val значение wasm_unpackhi_i64x2(t0, t2)
2171 Записывает в c.val значение wasm_unpacklo_i64x2(t1, t3)
2172 Записывает в d.val значение wasm_unpackhi_i64x2(t1, t3)
```

<a id="sym-707605"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2177 · function

```
void cv::v_store_interleave(uchar * ptr,const v_uint8x16 & a,const v_uint8x16 & b,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2177–2185

```
2180 Объявляет — v128_t v0 = wasm_unpacklo_i8x16(a.val, b.val);
2181 Объявляет — v128_t v1 = wasm_unpackhi_i8x16(a.val, b.val);
2183 Вызывает wasm_v128_store(ptr, v0)
2184 Вызывает wasm_v128_store(ptr + 16, v1)
```

<a id="sym-707606"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2187 · function

```
void cv::v_store_interleave(uchar * ptr,const v_uint8x16 & a,const v_uint8x16 & b,const v_uint8x16 & c,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2187–2201

```
2190 Объявляет — v128_t t00 = wasm_v8x16_shuffle(a.val, b.val, 0,16,0,1,17,0,2,18,0,3,19,0,4,20,0,5);
2191 Объявляет — v128_t t01 = wasm_v8x16_shuffle(a.val, b.val, 21,0,6,22,0,7,23,0,8,24,0,9,25,0,10,26);
2192 Объявляет — v128_t t02 = wasm_v8x16_shuffle(a.val, b.val, 0,11,27,0,12,28,0,13,29,0,14,30,0,15,31,0);
2194 Объявляет — v128_t t10 = wasm_v8x16_shuffle(t00, c.val, 0,1,16,3,4,17,6,7,18,9,10,19,12,13,20,15);
2195 Объявляет — v128_t t11 = wasm_v8x16_shuffle(t01, c.val, 0,21,2,3,22,5,6,23,8,9,24,11,12,25,14,15);
2196 Объявляет — v128_t t12 = wasm_v8x16_shuffle(t02, c.val, 26,1,2,27,4,5,28,7,8,29,10,11,30,13,14,31);
2198 Вызывает wasm_v128_store(ptr, t10)
2199 Вызывает wasm_v128_store(ptr + 16, t11)
2200 Вызывает wasm_v128_store(ptr + 32, t12)
```

<a id="sym-707607"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2203 · function

```
void cv::v_store_interleave(uchar * ptr,const v_uint8x16 & a,const v_uint8x16 & b,const v_uint8x16 & c,const v_uint8x16 & d,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2203–2225

```
2211 Объявляет — v128_t u0 = wasm_unpacklo_i8x16(a.val, c.val);
2212 Объявляет — v128_t u1 = wasm_unpackhi_i8x16(a.val, c.val);
2213 Объявляет — v128_t u2 = wasm_unpacklo_i8x16(b.val, d.val);
2214 Объявляет — v128_t u3 = wasm_unpackhi_i8x16(b.val, d.val);
2216 Объявляет — v128_t v0 = wasm_unpacklo_i8x16(u0, u2);
2217 Объявляет — v128_t v1 = wasm_unpackhi_i8x16(u0, u2);
2218 Объявляет — v128_t v2 = wasm_unpacklo_i8x16(u1, u3);
2219 Объявляет — v128_t v3 = wasm_unpackhi_i8x16(u1, u3);
2221 Вызывает wasm_v128_store(ptr, v0)
2222 Вызывает wasm_v128_store(ptr + 16, v1)
2223 Вызывает wasm_v128_store(ptr + 32, v2)
2224 Вызывает wasm_v128_store(ptr + 48, v3)
```

<a id="sym-707608"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2227 · function

```
void cv::v_store_interleave(ushort * ptr,const v_uint16x8 & a,const v_uint16x8 & b,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2227–2235

```
2230 Объявляет — v128_t v0 = wasm_unpacklo_i16x8(a.val, b.val);
2231 Объявляет — v128_t v1 = wasm_unpackhi_i16x8(a.val, b.val);
2233 Вызывает wasm_v128_store(ptr, v0)
2234 Вызывает wasm_v128_store(ptr + 8, v1)
```

<a id="sym-707609"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2237 · function

```
void cv::v_store_interleave(ushort * ptr,const v_uint16x8 & a,const v_uint16x8 & b,const v_uint16x8 & c,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2237–2252

```
2241 Объявляет — v128_t t00 = wasm_v8x16_shuffle(a.val, b.val, 0,1,16,17,0,0,2,3,18,19,0,0,4,5,20,21);
2242 Объявляет — v128_t t01 = wasm_v8x16_shuffle(a.val, b.val, 0,0,6,7,22,23,0,0,8,9,24,25,0,0,10,11);
2243 Объявляет — v128_t t02 = wasm_v8x16_shuffle(a.val, b.val, 26,27,0,0,12,13,28,29,0,0,14,15,30,31,0,0);
2245 Объявляет — v128_t t10 = wasm_v8x16_shuffle(t00, c.val, 0,1,2,3,16,17,6,7,8,9,18,19,12,13,14,15);
2246 Объявляет — v128_t t11 = wasm_v8x16_shuffle(t01, c.val, 20,21,2,3,4,5,22,23,8,9,10,11,24,25,14,15);
2247 Объявляет — v128_t t12 = wasm_v8x16_shuffle(t02, c.val, 0,1,26,27,4,5,6,7,28,29,10,11,12,13,30,31);
2249 Вызывает wasm_v128_store(ptr, t10)
2250 Вызывает wasm_v128_store(ptr + 8, t11)
2251 Вызывает wasm_v128_store(ptr + 16, t12)
```

<a id="sym-707610"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2254 · function

```
void cv::v_store_interleave(ushort * ptr,const v_uint16x8 & a,const v_uint16x8 & b,const v_uint16x8 & c,const v_uint16x8 & d,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2254–2276

```
2262 Объявляет — v128_t u0 = wasm_unpacklo_i16x8(a.val, c.val);
2263 Объявляет — v128_t u1 = wasm_unpackhi_i16x8(a.val, c.val);
2264 Объявляет — v128_t u2 = wasm_unpacklo_i16x8(b.val, d.val);
2265 Объявляет — v128_t u3 = wasm_unpackhi_i16x8(b.val, d.val);
2267 Объявляет — v128_t v0 = wasm_unpacklo_i16x8(u0, u2);
2268 Объявляет — v128_t v1 = wasm_unpackhi_i16x8(u0, u2);
2269 Объявляет — v128_t v2 = wasm_unpacklo_i16x8(u1, u3);
2270 Объявляет — v128_t v3 = wasm_unpackhi_i16x8(u1, u3);
2272 Вызывает wasm_v128_store(ptr, v0)
2273 Вызывает wasm_v128_store(ptr + 8, v1)
2274 Вызывает wasm_v128_store(ptr + 16, v2)
2275 Вызывает wasm_v128_store(ptr + 24, v3)
```

<a id="sym-707611"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2278 · function

```
void cv::v_store_interleave(unsigned * ptr,const v_uint32x4 & a,const v_uint32x4 & b,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2278–2286

```
2281 Объявляет — v128_t v0 = wasm_unpacklo_i32x4(a.val, b.val);
2282 Объявляет — v128_t v1 = wasm_unpackhi_i32x4(a.val, b.val);
2284 Вызывает wasm_v128_store(ptr, v0)
2285 Вызывает wasm_v128_store(ptr + 4, v1)
```

<a id="sym-707612"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2288 · function

```
void cv::v_store_interleave(unsigned * ptr,const v_uint32x4 & a,const v_uint32x4 & b,const v_uint32x4 & c,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2288–2302

```
2291 Объявляет — v128_t t00 = wasm_v8x16_shuffle(a.val, b.val, 0,1,2,3,16,17,18,19,0,0,0,0,4,5,6,7);
2292 Объявляет — v128_t t01 = wasm_v8x16_shuffle(a.val, b.val, 20,21,22,23,0,0,0,0,8,9,10,11,24,25,26,27);
2293 Объявляет — v128_t t02 = wasm_v8x16_shuffle(a.val, b.val, 0,0,0,0,12,13,14,15,28,29,30,31,0,0,0,0);
2295 Объявляет — v128_t t10 = wasm_v8x16_shuffle(t00, c.val, 0,1,2,3,4,5,6,7,16,17,18,19,12,13,14,15);
2296 Объявляет — v128_t t11 = wasm_v8x16_shuffle(t01, c.val, 0,1,2,3,20,21,22,23,8,9,10,11,12,13,14,15);
2297 Объявляет — v128_t t12 = wasm_v8x16_shuffle(t02, c.val, 24,25,26,27,4,5,6,7,8,9,10,11,28,29,30,31);
2299 Вызывает wasm_v128_store(ptr, t10)
2300 Вызывает wasm_v128_store(ptr + 4, t11)
2301 Вызывает wasm_v128_store(ptr + 8, t12)
```

<a id="sym-707613"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2304 · function

```
void cv::v_store_interleave(unsigned * ptr,const v_uint32x4 & a,const v_uint32x4 & b,const v_uint32x4 & c,const v_uint32x4 & d,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2304–2315

```
2308 Объявляет — v_uint32x4 v0, v1, v2, v3;
2309 Вызывает v_transpose4x4(a, b, c, d, v0, v1, v2, v3)
2311 Вызывает wasm_v128_store(ptr, v0.val)
2312 Вызывает wasm_v128_store(ptr + 4, v1.val)
2313 Вызывает wasm_v128_store(ptr + 8, v2.val)
2314 Вызывает wasm_v128_store(ptr + 12, v3.val)
```

<a id="sym-707614"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2318 · function

```
void cv::v_store_interleave(float * ptr,const v_float32x4 & a,const v_float32x4 & b,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2318–2326

```
2321 Объявляет — v128_t v0 = wasm_unpacklo_i32x4(a.val, b.val);
2322 Объявляет — v128_t v1 = wasm_unpackhi_i32x4(a.val, b.val);
2324 Вызывает wasm_v128_store(ptr, v0)
2325 Вызывает wasm_v128_store(ptr + 4, v1)
```

<a id="sym-707615"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2328 · function

```
void cv::v_store_interleave(float * ptr,const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2328–2342

```
2331 Объявляет — v128_t t00 = wasm_v8x16_shuffle(a.val, b.val, 0,1,2,3,16,17,18,19,0,0,0,0,4,5,6,7);
2332 Объявляет — v128_t t01 = wasm_v8x16_shuffle(a.val, b.val, 20,21,22,23,0,0,0,0,8,9,10,11,24,25,26,27);
2333 Объявляет — v128_t t02 = wasm_v8x16_shuffle(a.val, b.val, 0,0,0,0,12,13,14,15,28,29,30,31,0,0,0,0);
2335 Объявляет — v128_t t10 = wasm_v8x16_shuffle(t00, c.val, 0,1,2,3,4,5,6,7,16,17,18,19,12,13,14,15);
2336 Объявляет — v128_t t11 = wasm_v8x16_shuffle(t01, c.val, 0,1,2,3,20,21,22,23,8,9,10,11,12,13,14,15);
2337 Объявляет — v128_t t12 = wasm_v8x16_shuffle(t02, c.val, 24,25,26,27,4,5,6,7,8,9,10,11,28,29,30,31);
2339 Вызывает wasm_v128_store(ptr, t10)
2340 Вызывает wasm_v128_store(ptr + 4, t11)
2341 Вызывает wasm_v128_store(ptr + 8, t12)
```

<a id="sym-707616"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2344 · function

```
void cv::v_store_interleave(float * ptr,const v_float32x4 & a,const v_float32x4 & b,const v_float32x4 & c,const v_float32x4 & d,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2344–2355

```
2348 Объявляет — v_float32x4 v0, v1, v2, v3;
2349 Вызывает v_transpose4x4(a, b, c, d, v0, v1, v2, v3)
2351 Вызывает wasm_v128_store(ptr, v0.val)
2352 Вызывает wasm_v128_store(ptr + 4, v1.val)
2353 Вызывает wasm_v128_store(ptr + 8, v2.val)
2354 Вызывает wasm_v128_store(ptr + 12, v3.val)
```

<a id="sym-707617"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2357 · function

```
void cv::v_store_interleave(uint64 * ptr,const v_uint64x2 & a,const v_uint64x2 & b,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2357–2365

```
2360 Объявляет — v128_t v0 = wasm_unpacklo_i64x2(a.val, b.val);
2361 Объявляет — v128_t v1 = wasm_unpackhi_i64x2(a.val, b.val);
2363 Вызывает wasm_v128_store(ptr, v0)
2364 Вызывает wasm_v128_store(ptr + 2, v1)
```

<a id="sym-707618"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2367 · function

```
void cv::v_store_interleave(uint64 * ptr,const v_uint64x2 & a,const v_uint64x2 & b,const v_uint64x2 & c,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2367–2377

```
2370 Объявляет — v128_t v0 = wasm_v8x16_shuffle(a.val, b.val, 0,1,2,3,4,5,6,7,16,17,18,19,20,21,22,23);
2371 Объявляет — v128_t v1 = wasm_v8x16_shuffle(a.val, c.val, 16,17,18,19,20,21,22,23,8,9,10,11,12,13,14,15);
2372 Объявляет — v128_t v2 = wasm_v8x16_shuffle(b.val, c.val, 8,9,10,11,12,13,14,15,24,25,26,27,28,29,30,31);
2374 Вызывает wasm_v128_store(ptr, v0)
2375 Вызывает wasm_v128_store(ptr + 2, v1)
2376 Вызывает wasm_v128_store(ptr + 4, v2)
```

<a id="sym-707619"></a>

## cv::v_store_interleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2379 · function

```
void cv::v_store_interleave(uint64 * ptr,const v_uint64x2 & a,const v_uint64x2 & b,const v_uint64x2 & c,const v_uint64x2 & d,hal::StoreMode=hal::STORE_UNALIGNED)
```

AST · строки 2379–2392

```
2383 Объявляет — v128_t v0 = wasm_unpacklo_i64x2(a.val, b.val);
2384 Объявляет — v128_t v1 = wasm_unpacklo_i64x2(c.val, d.val);
2385 Объявляет — v128_t v2 = wasm_unpackhi_i64x2(a.val, b.val);
2386 Объявляет — v128_t v3 = wasm_unpackhi_i64x2(c.val, d.val);
2388 Вызывает wasm_v128_store(ptr, v0)
2389 Вызывает wasm_v128_store(ptr + 2, v1)
2390 Вызывает wasm_v128_store(ptr + 4, v2)
2391 Вызывает wasm_v128_store(ptr + 6, v3)
```

<a id="sym-707620"></a>

## cv::OPENCV_HAL_IMPL_WASM_LOADSTORE_INTERLEAVE

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2445 · function

```
cv::OPENCV_HAL_IMPL_WASM_LOADSTORE_INTERLEAVE(v_int8x16,schar,s8,v_uint8x16,uchar,u8)
```

Границы Ctags · строки 2445–2454

```
2453 Возвращает v_float32x4(wasm_f32x4_convert_i32x4(a.val))
```

<a id="sym-707621"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2456 · function

```
v_float32x4 cv::v_cvt_f32(const v_float64x2 & a)
```

AST · строки 2456–2466

```
2458 Объявляет — double a_[2];
2459 Вызывает wasm_v128_store(a_, a.val)
2460 Объявляет — float c_[4];
2461 Записывает в c_[0] значение (float)(a_[0])
2462 Записывает в c_[1] значение (float)(a_[1])
2463 Записывает в c_[2] значение 0
2464 Записывает в c_[3] значение 0
2465 Возвращает v_float32x4(wasm_v128_load(c_))
```

<a id="sym-707622"></a>

## cv::v_cvt_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2468 · function

```
v_float32x4 cv::v_cvt_f32(const v_float64x2 & a,const v_float64x2 & b)
```

AST · строки 2468–2479

```
2470 Объявляет — double a_[2], b_[2];
2471 Вызывает wasm_v128_store(a_, a.val)
2472 Вызывает wasm_v128_store(b_, b.val)
2473 Объявляет — float c_[4];
2474 Записывает в c_[0] значение (float)(a_[0])
2475 Записывает в c_[1] значение (float)(a_[1])
2476 Записывает в c_[2] значение (float)(b_[0])
2477 Записывает в c_[3] значение (float)(b_[1])
2478 Возвращает v_float32x4(wasm_v128_load(c_))
```

<a id="sym-707623"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2481 · function

```
v_float64x2 cv::v_cvt_f64(const v_int32x4 & a)
```

AST · строки 2481–2494

```
2483 Ветка препроцессора — #ifdef __wasm_unimplemented_simd128__
2484   Объявляет — v128_t p = v128_cvti32x4_i64x2(a.val);
2485   Возвращает v_float64x2(wasm_f64x2_convert_i64x2(p))
2486   Ветка препроцессора — #else
2487     Объявляет — int a_[4];
2488     Вызывает wasm_v128_store(a_, a.val)
2489     Объявляет — double c_[2];
2490     Записывает в c_[0] значение (double)(a_[0])
2491     Записывает в c_[1] значение (double)(a_[1])
2492     Возвращает v_float64x2(wasm_v128_load(c_))
```

<a id="sym-707624"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2496 · function

```
v_float64x2 cv::v_cvt_f64_high(const v_int32x4 & a)
```

AST · строки 2496–2509

```
2498 Ветка препроцессора — #ifdef __wasm_unimplemented_simd128__
2499   Объявляет — v128_t p = v128_cvti32x4_i64x2_high(a.val);
2500   Возвращает v_float64x2(wasm_f64x2_convert_i64x2(p))
2501   Ветка препроцессора — #else
2502     Объявляет — int a_[4];
2503     Вызывает wasm_v128_store(a_, a.val)
2504     Объявляет — double c_[2];
2505     Записывает в c_[0] значение (double)(a_[2])
2506     Записывает в c_[1] значение (double)(a_[3])
2507     Возвращает v_float64x2(wasm_v128_load(c_))
```

<a id="sym-707625"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2511 · function

```
v_float64x2 cv::v_cvt_f64(const v_float32x4 & a)
```

AST · строки 2511–2519

```
2513 Объявляет — float a_[4];
2514 Вызывает wasm_v128_store(a_, a.val)
2515 Объявляет — double c_[2];
2516 Записывает в c_[0] значение (double)(a_[0])
2517 Записывает в c_[1] значение (double)(a_[1])
2518 Возвращает v_float64x2(wasm_v128_load(c_))
```

<a id="sym-707626"></a>

## cv::v_cvt_f64_high

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2521 · function

```
v_float64x2 cv::v_cvt_f64_high(const v_float32x4 & a)
```

AST · строки 2521–2529

```
2523 Объявляет — float a_[4];
2524 Вызывает wasm_v128_store(a_, a.val)
2525 Объявляет — double c_[2];
2526 Записывает в c_[0] значение (double)(a_[2])
2527 Записывает в c_[1] значение (double)(a_[3])
2528 Возвращает v_float64x2(wasm_v128_load(c_))
```

<a id="sym-707627"></a>

## cv::v_cvt_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2531 · function

```
v_float64x2 cv::v_cvt_f64(const v_int64x2 & a)
```

AST · строки 2531–2543

```
2533 Ветка препроцессора — #ifdef __wasm_unimplemented_simd128__
2534   Возвращает v_float64x2(wasm_f64x2_convert_i64x2(a.val))
2535   Ветка препроцессора — #else
2536     Объявляет — int64 a_[2];
2537     Вызывает wasm_v128_store(a_, a.val)
2538     Объявляет — double c_[2];
2539     Записывает в c_[0] значение (double)(a_[0])
2540     Записывает в c_[1] значение (double)(a_[1])
2541     Возвращает v_float64x2(wasm_v128_load(c_))
```

<a id="sym-707628"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2547 · function

```
v_int8x16 cv::v_lut(const schar * tab,const int * idx)
```

Возвращает результат v_int8x16 с аргументами tab[idx[0]], tab[idx[1]], tab[idx[ 2]], tab[idx[ 3]], tab[idx[ 4]], tab[idx[ 5]], tab[idx[ 6]], tab[idx[ 7]], tab[idx[8]], tab[idx[9]], tab[idx[10]], tab[idx[11]], tab[idx[12]], tab[idx[13]], tab[idx[14]], tab[idx[15]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2547–2551

```
2549 Возвращает v_int8x16(tab[idx[0]], tab[idx[1]], tab[idx[ 2]], tab[idx[ 3]], tab[idx[ 4]], tab[idx[ 5]], tab[idx[ 6]], tab[idx[ 7]], tab[idx[8]], tab[idx[9]], tab[idx[10]], tab[idx[11]], tab[idx[12]], tab[idx[13]], tab[idx[14]], tab[idx[15]])
```

<a id="sym-707629"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2552 · function

```
v_int8x16 cv::v_lut_pairs(const schar * tab,const int * idx)
```

Возвращает результат v_int8x16 с аргументами tab[idx[0]], tab[idx[0]+1], tab[idx[1]], tab[idx[1]+1], tab[idx[2]], tab[idx[2]+1], tab[idx[3]], tab[idx[3]+1], tab[idx[4]], tab[idx[4]+1], tab[idx[5]], tab[idx[5]+1], tab[idx[6]], tab[idx[6]+1], tab[idx[7]], tab[idx[7]+1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2552–2556

```
2554 Возвращает v_int8x16(tab[idx[0]], tab[idx[0]+1], tab[idx[1]], tab[idx[1]+1], tab[idx[2]], tab[idx[2]+1], tab[idx[3]], tab[idx[3]+1], tab[idx[4]], tab[idx[4]+1], tab[idx[5]], tab[idx[5]+1], tab[idx[6]], tab[idx[6]+1], tab[idx[7]], tab[idx[7]+1])
```

<a id="sym-707630"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2557 · function

```
v_int8x16 cv::v_lut_quads(const schar * tab,const int * idx)
```

Возвращает результат v_int8x16 с аргументами tab[idx[0]], tab[idx[0]+1], tab[idx[0]+2], tab[idx[0]+3], tab[idx[1]], tab[idx[1]+1], tab[idx[1]+2], tab[idx[1]+3], tab[idx[2]], tab[idx[2]+1], tab[idx[2]+2], tab[idx[2]+3], tab[idx[3]], tab[idx[3]+1], tab[idx[3]+2], tab[idx[3]+3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2557–2561

```
2559 Возвращает v_int8x16(tab[idx[0]], tab[idx[0]+1], tab[idx[0]+2], tab[idx[0]+3], tab[idx[1]], tab[idx[1]+1], tab[idx[1]+2], tab[idx[1]+3], tab[idx[2]], tab[idx[2]+1], tab[idx[2]+2], tab[idx[2]+3], tab[idx[3]], tab[idx[3]+1], tab[idx[3]+2], tab[idx[3]+3])
```

<a id="sym-707631"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2562 · function

```
v_uint8x16 cv::v_lut(const uchar * tab,const int * idx)
```

AST · строки 2562–2562

```
2562 Возвращает v_reinterpret_as_u8(v_lut((const schar *)tab, idx))
```

<a id="sym-707632"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2563 · function

```
v_uint8x16 cv::v_lut_pairs(const uchar * tab,const int * idx)
```

AST · строки 2563–2563

```
2563 Возвращает v_reinterpret_as_u8(v_lut_pairs((const schar *)tab, idx))
```

<a id="sym-707633"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2564 · function

```
v_uint8x16 cv::v_lut_quads(const uchar * tab,const int * idx)
```

AST · строки 2564–2564

```
2564 Возвращает v_reinterpret_as_u8(v_lut_quads((const schar *)tab, idx))
```

<a id="sym-707634"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2566 · function

```
v_int16x8 cv::v_lut(const short * tab,const int * idx)
```

Возвращает результат v_int16x8 с аргументами tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]], tab[idx[4]], tab[idx[5]], tab[idx[6]], tab[idx[7]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2566–2570

```
2568 Возвращает v_int16x8(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]], tab[idx[4]], tab[idx[5]], tab[idx[6]], tab[idx[7]])
```

<a id="sym-707635"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2571 · function

```
v_int16x8 cv::v_lut_pairs(const short * tab,const int * idx)
```

Возвращает результат v_int16x8 с аргументами tab[idx[0]], tab[idx[0]+1], tab[idx[1]], tab[idx[1]+1], tab[idx[2]], tab[idx[2]+1], tab[idx[3]], tab[idx[3]+1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2571–2575

```
2573 Возвращает v_int16x8(tab[idx[0]], tab[idx[0]+1], tab[idx[1]], tab[idx[1]+1], tab[idx[2]], tab[idx[2]+1], tab[idx[3]], tab[idx[3]+1])
```

<a id="sym-707636"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2576 · function

```
v_int16x8 cv::v_lut_quads(const short * tab,const int * idx)
```

Возвращает результат v_int16x8 с аргументами tab[idx[0]], tab[idx[0]+1], tab[idx[0]+2], tab[idx[0]+3], tab[idx[1]], tab[idx[1]+1], tab[idx[1]+2], tab[idx[1]+3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2576–2580

```
2578 Возвращает v_int16x8(tab[idx[0]], tab[idx[0]+1], tab[idx[0]+2], tab[idx[0]+3], tab[idx[1]], tab[idx[1]+1], tab[idx[1]+2], tab[idx[1]+3])
```

<a id="sym-707637"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2581 · function

```
v_uint16x8 cv::v_lut(const ushort * tab,const int * idx)
```

AST · строки 2581–2581

```
2581 Возвращает v_reinterpret_as_u16(v_lut((const short *)tab, idx))
```

<a id="sym-707638"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2582 · function

```
v_uint16x8 cv::v_lut_pairs(const ushort * tab,const int * idx)
```

AST · строки 2582–2582

```
2582 Возвращает v_reinterpret_as_u16(v_lut_pairs((const short *)tab, idx))
```

<a id="sym-707639"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2583 · function

```
v_uint16x8 cv::v_lut_quads(const ushort * tab,const int * idx)
```

AST · строки 2583–2583

```
2583 Возвращает v_reinterpret_as_u16(v_lut_quads((const short *)tab, idx))
```

<a id="sym-707640"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2585 · function

```
v_int32x4 cv::v_lut(const int * tab,const int * idx)
```

Возвращает результат v_int32x4 с аргументами tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2585–2589

```
2587 Возвращает v_int32x4(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]])
```

<a id="sym-707641"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2590 · function

```
v_int32x4 cv::v_lut_pairs(const int * tab,const int * idx)
```

Возвращает результат v_int32x4 с аргументами tab[idx[0]], tab[idx[0]+1], tab[idx[1]], tab[idx[1]+1]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2590–2594

```
2592 Возвращает v_int32x4(tab[idx[0]], tab[idx[0]+1], tab[idx[1]], tab[idx[1]+1])
```

<a id="sym-707642"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2595 · function

```
v_int32x4 cv::v_lut_quads(const int * tab,const int * idx)
```

AST · строки 2595–2598

```
2597 Возвращает v_int32x4(wasm_v128_load(tab + idx[0]))
```

<a id="sym-707643"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2599 · function

```
v_uint32x4 cv::v_lut(const unsigned * tab,const int * idx)
```

AST · строки 2599–2599

```
2599 Возвращает v_reinterpret_as_u32(v_lut((const int *)tab, idx))
```

<a id="sym-707644"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2600 · function

```
v_uint32x4 cv::v_lut_pairs(const unsigned * tab,const int * idx)
```

AST · строки 2600–2600

```
2600 Возвращает v_reinterpret_as_u32(v_lut_pairs((const int *)tab, idx))
```

<a id="sym-707645"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2601 · function

```
v_uint32x4 cv::v_lut_quads(const unsigned * tab,const int * idx)
```

AST · строки 2601–2601

```
2601 Возвращает v_reinterpret_as_u32(v_lut_quads((const int *)tab, idx))
```

<a id="sym-707646"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2603 · function

```
v_int64x2 cv::v_lut(const int64_t * tab,const int * idx)
```

Возвращает результат v_int64x2 с аргументами tab[idx[0]], tab[idx[1]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2603–2606

```
2605 Возвращает v_int64x2(tab[idx[0]], tab[idx[1]])
```

<a id="sym-707647"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2607 · function

```
v_int64x2 cv::v_lut_pairs(const int64_t * tab,const int * idx)
```

AST · строки 2607–2610

```
2609 Возвращает v_int64x2(wasm_v128_load(tab + idx[0]))
```

<a id="sym-707648"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2611 · function

```
v_uint64x2 cv::v_lut(const uint64_t * tab,const int * idx)
```

AST · строки 2611–2611

```
2611 Возвращает v_reinterpret_as_u64(v_lut((const int64_t *)tab, idx))
```

<a id="sym-707649"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2612 · function

```
v_uint64x2 cv::v_lut_pairs(const uint64_t * tab,const int * idx)
```

AST · строки 2612–2612

```
2612 Возвращает v_reinterpret_as_u64(v_lut_pairs((const int64_t *)tab, idx))
```

<a id="sym-707650"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2614 · function

```
v_float32x4 cv::v_lut(const float * tab,const int * idx)
```

Возвращает результат v_float32x4 с аргументами tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2614–2617

```
2616 Возвращает v_float32x4(tab[idx[0]], tab[idx[1]], tab[idx[2]], tab[idx[3]])
```

<a id="sym-707651"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2618 · function

```
v_float32x4 cv::v_lut_pairs(const float * tab,const int * idx)
```

AST · строки 2618–2618

```
2618 Возвращает v_reinterpret_as_f32(v_lut_pairs((const int *)tab, idx))
```

<a id="sym-707652"></a>

## cv::v_lut_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2619 · function

```
v_float32x4 cv::v_lut_quads(const float * tab,const int * idx)
```

AST · строки 2619–2619

```
2619 Возвращает v_reinterpret_as_f32(v_lut_quads((const int *)tab, idx))
```

<a id="sym-707653"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2621 · function

```
v_float64x2 cv::v_lut(const double * tab,const int * idx)
```

Возвращает результат v_float64x2 с аргументами tab[idx[0]], tab[idx[1]]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2621–2624

```
2623 Возвращает v_float64x2(tab[idx[0]], tab[idx[1]])
```

<a id="sym-707654"></a>

## cv::v_lut_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2625 · function

```
v_float64x2 cv::v_lut_pairs(const double * tab,const int * idx)
```

AST · строки 2625–2628

```
2627 Возвращает v_float64x2(wasm_v128_load(tab + idx[0]))
```

<a id="sym-707655"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2630 · function

```
v_int32x4 cv::v_lut(const int * tab,const v_int32x4 & idxvec)
```

AST · строки 2630–2636

```
2632 Возвращает v_int32x4(tab[wasm_i32x4_extract_lane(idxvec.val, 0)], tab[wasm_i32x4_extract_lane(idxvec.val, 1)], tab[wasm_i32x4_extract_lane(idxvec.val, 2)], tab[wasm_i32x4_extract_lane(idxvec.val, 3)])
```

<a id="sym-707656"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2638 · function

```
v_uint32x4 cv::v_lut(const unsigned * tab,const v_int32x4 & idxvec)
```

AST · строки 2638–2641

```
2640 Возвращает v_reinterpret_as_u32(v_lut((const int *)tab, idxvec))
```

<a id="sym-707657"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2643 · function

```
v_float32x4 cv::v_lut(const float * tab,const v_int32x4 & idxvec)
```

AST · строки 2643–2649

```
2645 Возвращает v_float32x4(tab[wasm_i32x4_extract_lane(idxvec.val, 0)], tab[wasm_i32x4_extract_lane(idxvec.val, 1)], tab[wasm_i32x4_extract_lane(idxvec.val, 2)], tab[wasm_i32x4_extract_lane(idxvec.val, 3)])
```

<a id="sym-707658"></a>

## cv::v_lut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2651 · function

```
v_float64x2 cv::v_lut(const double * tab,const v_int32x4 & idxvec)
```

AST · строки 2651–2655

```
2653 Возвращает v_float64x2(tab[wasm_i32x4_extract_lane(idxvec.val, 0)], tab[wasm_i32x4_extract_lane(idxvec.val, 1)])
```

<a id="sym-707659"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2663 · function

```
void cv::v_lut_deinterleave(const float * tab,const v_int32x4 & idxvec,v_float32x4 & x,v_float32x4 & y)
```

AST · строки 2663–2673

```
2665 Записывает в x значение v_float32x4(tab[wasm_i32x4_extract_lane(idxvec.val, 0)], tab[wasm_i32x4_extract_lane(idxvec.val, 1)], tab[wasm_i32x4_extract_lane(idxvec.val, 2)], tab[wasm_i32x4_extract_lane(idxvec.val, 3)])
2669 Записывает в y значение v_float32x4(tab[wasm_i32x4_extract_lane(idxvec.val, 0)+1], tab[wasm_i32x4_extract_lane(idxvec.val, 1)+1], tab[wasm_i32x4_extract_lane(idxvec.val, 2)+1], tab[wasm_i32x4_extract_lane(idxvec.val, 3)+1])
```

<a id="sym-707660"></a>

## cv::v_lut_deinterleave

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2675 · function

```
void cv::v_lut_deinterleave(const double * tab,const v_int32x4 & idxvec,v_float64x2 & x,v_float64x2 & y)
```

AST · строки 2675–2681

```
2677 Объявляет — v128_t xy0 = wasm_v128_load(tab + wasm_i32x4_extract_lane(idxvec.val, 0));
2678 Объявляет — v128_t xy1 = wasm_v128_load(tab + wasm_i32x4_extract_lane(idxvec.val, 1));
2679 Записывает в x.val значение wasm_unpacklo_i64x2(xy0, xy1)
2680 Записывает в y.val значение wasm_unpacklo_i64x2(xy0, xy1)
```

<a id="sym-707661"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2683 · function

```
v_int8x16 cv::v_interleave_pairs(const v_int8x16 & vec)
```

AST · строки 2683–2686

```
2685 Возвращает v_int8x16(wasm_v8x16_shuffle(vec.val, vec.val, 0,2,1,3,4,6,5,7,8,10,9,11,12,14,13,15))
```

<a id="sym-707662"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2687 · function

```
v_uint8x16 cv::v_interleave_pairs(const v_uint8x16 & vec)
```

AST · строки 2687–2687

```
2687 Возвращает v_reinterpret_as_u8(v_interleave_pairs(v_reinterpret_as_s8(vec)))
```

<a id="sym-707663"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2688 · function

```
v_int8x16 cv::v_interleave_quads(const v_int8x16 & vec)
```

AST · строки 2688–2691

```
2690 Возвращает v_int8x16(wasm_v8x16_shuffle(vec.val, vec.val, 0,4,1,5,2,6,3,7,8,12,9,13,10,14,11,15))
```

<a id="sym-707664"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2692 · function

```
v_uint8x16 cv::v_interleave_quads(const v_uint8x16 & vec)
```

AST · строки 2692–2692

```
2692 Возвращает v_reinterpret_as_u8(v_interleave_quads(v_reinterpret_as_s8(vec)))
```

<a id="sym-707665"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2694 · function

```
v_int16x8 cv::v_interleave_pairs(const v_int16x8 & vec)
```

AST · строки 2694–2697

```
2696 Возвращает v_int16x8(wasm_v8x16_shuffle(vec.val, vec.val, 0,1,4,5,2,3,6,7,8,9,12,13,10,11,14,15))
```

<a id="sym-707666"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2698 · function

```
v_uint16x8 cv::v_interleave_pairs(const v_uint16x8 & vec)
```

AST · строки 2698–2698

```
2698 Возвращает v_reinterpret_as_u16(v_interleave_pairs(v_reinterpret_as_s16(vec)))
```

<a id="sym-707667"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2699 · function

```
v_int16x8 cv::v_interleave_quads(const v_int16x8 & vec)
```

AST · строки 2699–2702

```
2701 Возвращает v_int16x8(wasm_v8x16_shuffle(vec.val, vec.val, 0,1,8,9,2,3,10,11,4,5,12,13,6,7,14,15))
```

<a id="sym-707668"></a>

## cv::v_interleave_quads

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2703 · function

```
v_uint16x8 cv::v_interleave_quads(const v_uint16x8 & vec)
```

AST · строки 2703–2703

```
2703 Возвращает v_reinterpret_as_u16(v_interleave_quads(v_reinterpret_as_s16(vec)))
```

<a id="sym-707669"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2705 · function

```
v_int32x4 cv::v_interleave_pairs(const v_int32x4 & vec)
```

AST · строки 2705–2708

```
2707 Возвращает v_int32x4(wasm_v8x16_shuffle(vec.val, vec.val, 0,1,2,3,8,9,10,11,4,5,6,7,12,13,14,15))
```

<a id="sym-707670"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2709 · function

```
v_uint32x4 cv::v_interleave_pairs(const v_uint32x4 & vec)
```

AST · строки 2709–2709

```
2709 Возвращает v_reinterpret_as_u32(v_interleave_pairs(v_reinterpret_as_s32(vec)))
```

<a id="sym-707671"></a>

## cv::v_interleave_pairs

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2710 · function

```
v_float32x4 cv::v_interleave_pairs(const v_float32x4 & vec)
```

AST · строки 2710–2713

```
2712 Возвращает v_float32x4(wasm_v8x16_shuffle(vec.val, vec.val, 0,1,2,3,8,9,10,11,4,5,6,7,12,13,14,15))
```

<a id="sym-707672"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2715 · function

```
v_int8x16 cv::v_pack_triplets(const v_int8x16 & vec)
```

AST · строки 2715–2718

```
2717 Возвращает v_int8x16(wasm_v8x16_shuffle(vec.val, vec.val, 0,1,2,4,5,6,8,9,10,12,13,14,16,16,16,16))
```

<a id="sym-707673"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2719 · function

```
v_uint8x16 cv::v_pack_triplets(const v_uint8x16 & vec)
```

AST · строки 2719–2719

```
2719 Возвращает v_reinterpret_as_u8(v_pack_triplets(v_reinterpret_as_s8(vec)))
```

<a id="sym-707674"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2721 · function

```
v_int16x8 cv::v_pack_triplets(const v_int16x8 & vec)
```

AST · строки 2721–2724

```
2723 Возвращает v_int16x8(wasm_v8x16_shuffle(vec.val, vec.val, 0,1,2,3,4,5,8,9,10,11,12,13,14,15,6,7))
```

<a id="sym-707675"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2725 · function

```
v_uint16x8 cv::v_pack_triplets(const v_uint16x8 & vec)
```

AST · строки 2725–2725

```
2725 Возвращает v_reinterpret_as_u16(v_pack_triplets(v_reinterpret_as_s16(vec)))
```

<a id="sym-707676"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2727 · function

```
v_int32x4 cv::v_pack_triplets(const v_int32x4 & vec)
```

AST · строки 2727–2727

```
2727 Возвращает vec
```

<a id="sym-707677"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2728 · function

```
v_uint32x4 cv::v_pack_triplets(const v_uint32x4 & vec)
```

AST · строки 2728–2728

```
2728 Возвращает vec
```

<a id="sym-707678"></a>

## cv::v_pack_triplets

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2729 · function

```
v_float32x4 cv::v_pack_triplets(const v_float32x4 & vec)
```

AST · строки 2729–2729

```
2729 Возвращает vec
```

<a id="sym-707679"></a>

## cv::v_extract_n

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2732 · function

```
_Tp::lane_type cv::v_extract_n(const _Tp & a)
```

AST · строки 2732–2735

```
2734 Возвращает v_rotate_right<i>(a).get0()
```

<a id="sym-707680"></a>

## cv::v_broadcast_element

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2738 · function

```
v_uint32x4 cv::v_broadcast_element(const v_uint32x4 & a)
```

AST · строки 2738–2741

```
2740 Возвращает v_setall_u32(v_extract_n<i>(a))
```

<a id="sym-707681"></a>

## cv::v_broadcast_element

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2743 · function

```
v_int32x4 cv::v_broadcast_element(const v_int32x4 & a)
```

AST · строки 2743–2746

```
2745 Возвращает v_setall_s32(v_extract_n<i>(a))
```

<a id="sym-707682"></a>

## cv::v_broadcast_element

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2748 · function

```
v_float32x4 cv::v_broadcast_element(const v_float32x4 & a)
```

AST · строки 2748–2751

```
2750 Возвращает v_setall_f32(v_extract_n<i>(a))
```

<a id="sym-707683"></a>

## cv::v_load_expand

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2756 · function

```
v_float32x4 cv::v_load_expand(const float16_t * ptr)
```

AST · строки 2756–2762

```
2758 Объявляет — float a[4];
2759 Цикл — for (int i = 0; i < 4; i++)
2760   Записывает в a[i] значение ptr[i]
2761 Возвращает v_float32x4(wasm_v128_load(a))
```

<a id="sym-707684"></a>

## cv::v_pack_store

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2764 · function

```
void cv::v_pack_store(float16_t * ptr,const v_float32x4 & v)
```

AST · строки 2764–2772

```
2766 Объявляет — double v_[4];
2767 Вызывает wasm_v128_store(v_, v.val)
2768 Записывает в ptr[0] значение float16_t(v_[0])
2769 Записывает в ptr[1] значение float16_t(v_[1])
2770 Записывает в ptr[2] значение float16_t(v_[2])
2771 Записывает в ptr[3] значение float16_t(v_[3])
```

<a id="sym-707685"></a>

## cv::v_cleanup

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/intrin_wasm.hpp, строка 2774 · function

```
void cv::v_cleanup()
```

AST · строки 2774–2774

```
2774 Пустое тело функции.
```

<a id="sym-707686"></a>

## msa_mlaq_s32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/msa_macros.h, строка 1089 · function

```
__extension__ v4i32 msa_mlaq_s32(v4i32 __a,v4i32 __b,v4i32 __c)
```

AST · строки 1089–1097

```
1091 Операция — __asm__ volatile("maddv.w %w[__a], %w[__b], %w[__c]\n" // Outputs : [__a] "+f"(__a) // Inputs : [__b] "f"(__b), [__c] "f"(__c))
1096 Возвращает __a
```

<a id="sym-707687"></a>

## msa_mlaq_s64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/msa_macros.h, строка 1101 · function

```
__extension__ v2i64 msa_mlaq_s64(v2i64 __a,v2i64 __b,v2i64 __c)
```

AST · строки 1101–1109

```
1103 Операция — __asm__ volatile("maddv.d %w[__a], %w[__b], %w[__c]\n" // Outputs : [__a] "+f"(__a) // Inputs : [__b] "f"(__b), [__c] "f"(__c))
1108 Возвращает __a
```

<a id="sym-707688"></a>

## msa_mlaq_f32

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/msa_macros.h, строка 1113 · function

```
__extension__ v4f32 msa_mlaq_f32(v4f32 __a,v4f32 __b,v4f32 __c)
```

AST · строки 1113–1121

```
1115 Операция — __asm__ volatile("fmadd.w %w[__a], %w[__b], %w[__c]\n" // Outputs : [__a] "+f"(__a) // Inputs : [__b] "f"(__b), [__c] "f"(__c))
1120 Возвращает __a
```

<a id="sym-707689"></a>

## msa_mlaq_f64

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/msa_macros.h, строка 1125 · function

```
__extension__ v2f64 msa_mlaq_f64(v2f64 __a,v2f64 __b,v2f64 __c)
```

AST · строки 1125–1133

```
1127 Операция — __asm__ volatile("fmadd.d %w[__a], %w[__b], %w[__c]\n" // Outputs : [__a] "+f"(__a) // Inputs : [__b] "f"(__b), [__c] "f"(__c))
1132 Возвращает __a
```

<a id="sym-707690"></a>

## MSA_INTERLEAVED_IMPL_LOAD3_8

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/msa_macros.h, строка 1277 · function

```
MSA_INTERLEAVED_IMPL_LOAD3_8(uint8_t,v16u8,v16i8,u8)
```

Границы Ctags · строки 1277–1551

```
1547 Объявляет — v8i16 a_lo, a_hi;
1548 Вызывает ILVRL_H2_SH(a, msa_dupq_n_s16(0), a_lo, a_hi)
1549 Возвращает msa_packr_s32(msa_shlq_n_s32(msa_mulq_s32(msa_paddlq_s16(a_lo), msa_dupq_n_s32(b)), 1), msa_shlq_n_s32(msa_mulq_s32(msa_paddlq_s16(a_hi), msa_dupq_n_s32(b)), 1), 16)
```

<a id="sym-707691"></a>

## CV_INTRIN_DEF_TYPE2VEC128_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 18 · prototype

```
CV_INTRIN_DEF_TYPE2VEC128_TRAITS(uchar,v_uint8x16)
```

[Одноимённые определения макроса](macros.md#macro-208)

<a id="sym-707692"></a>

## CV_INTRIN_DEF_TYPE2VEC128_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 19 · prototype

```
CV_INTRIN_DEF_TYPE2VEC128_TRAITS(schar,v_int8x16)
```

[Одноимённые определения макроса](macros.md#macro-208)

<a id="sym-707693"></a>

## CV_INTRIN_DEF_TYPE2VEC128_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 20 · prototype

```
CV_INTRIN_DEF_TYPE2VEC128_TRAITS(ushort,v_uint16x8)
```

[Одноимённые определения макроса](macros.md#macro-208)

<a id="sym-707694"></a>

## CV_INTRIN_DEF_TYPE2VEC128_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 21 · prototype

```
CV_INTRIN_DEF_TYPE2VEC128_TRAITS(short,v_int16x8)
```

[Одноимённые определения макроса](macros.md#macro-208)

<a id="sym-707695"></a>

## CV_INTRIN_DEF_TYPE2VEC128_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 22 · prototype

```
CV_INTRIN_DEF_TYPE2VEC128_TRAITS(unsigned,v_uint32x4)
```

[Одноимённые определения макроса](macros.md#macro-208)

<a id="sym-707696"></a>

## CV_INTRIN_DEF_TYPE2VEC128_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 23 · prototype

```
CV_INTRIN_DEF_TYPE2VEC128_TRAITS(int,v_int32x4)
```

[Одноимённые определения макроса](macros.md#macro-208)

<a id="sym-707697"></a>

## CV_INTRIN_DEF_TYPE2VEC128_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 24 · prototype

```
CV_INTRIN_DEF_TYPE2VEC128_TRAITS(float,v_float32x4)
```

[Одноимённые определения макроса](macros.md#macro-208)

<a id="sym-707698"></a>

## CV_INTRIN_DEF_TYPE2VEC128_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 25 · prototype

```
CV_INTRIN_DEF_TYPE2VEC128_TRAITS(uint64,v_uint64x2)
```

[Одноимённые определения макроса](macros.md#macro-208)

<a id="sym-707699"></a>

## CV_INTRIN_DEF_TYPE2VEC128_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 26 · prototype

```
CV_INTRIN_DEF_TYPE2VEC128_TRAITS(int64,v_int64x2)
```

[Одноимённые определения макроса](macros.md#macro-208)

<a id="sym-707700"></a>

## CV_INTRIN_DEF_TYPE2VEC128_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 28 · prototype

```
CV_INTRIN_DEF_TYPE2VEC128_TRAITS(double,v_float64x2)
```

[Одноимённые определения макроса](macros.md#macro-208)

<a id="sym-707701"></a>

## v_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 32 · prototype

```
Type2Vec128_Traits<_T>::vec_type v_setall(const _T & a)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 134](symbols-0708.md#sym-707754)

<a id="sym-707702"></a>

## v_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 34 · function

```
Type2Vec128_Traits<uchar>::vec_type v_setall(const uchar & a)
```

Возвращает результат v_setall_u8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает v_setall_u8(a)
```

<a id="sym-707703"></a>

## v_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 35 · function

```
Type2Vec128_Traits<schar>::vec_type v_setall(const schar & a)
```

Возвращает результат v_setall_s8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает v_setall_s8(a)
```

<a id="sym-707704"></a>

## v_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 36 · function

```
Type2Vec128_Traits<ushort>::vec_type v_setall(const ushort & a)
```

Возвращает результат v_setall_u16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает v_setall_u16(a)
```

<a id="sym-707705"></a>

## v_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 37 · function

```
Type2Vec128_Traits<short>::vec_type v_setall(const short & a)
```

Возвращает результат v_setall_s16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает v_setall_s16(a)
```

<a id="sym-707706"></a>

## v_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 38 · function

```
Type2Vec128_Traits<uint>::vec_type v_setall(const uint & a)
```

Возвращает результат v_setall_u32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает v_setall_u32(a)
```

<a id="sym-707707"></a>

## v_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 39 · function

```
Type2Vec128_Traits<int>::vec_type v_setall(const int & a)
```

Возвращает результат v_setall_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает v_setall_s32(a)
```

<a id="sym-707708"></a>

## v_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 40 · function

```
Type2Vec128_Traits<uint64>::vec_type v_setall(const uint64 & a)
```

Возвращает результат v_setall_u64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает v_setall_u64(a)
```

<a id="sym-707709"></a>

## v_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 41 · function

```
Type2Vec128_Traits<int64>::vec_type v_setall(const int64 & a)
```

Возвращает результат v_setall_s64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает v_setall_s64(a)
```

<a id="sym-707710"></a>

## v_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 42 · function

```
Type2Vec128_Traits<float>::vec_type v_setall(const float & a)
```

Возвращает результат v_setall_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает v_setall_f32(a)
```

<a id="sym-707711"></a>

## v_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 44 · function

```
Type2Vec128_Traits<double>::vec_type v_setall(const double & a)
```

Возвращает результат v_setall_f64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает v_setall_f64(a)
```

<a id="sym-707712"></a>

## CV_INTRIN_DEF_TYPE2VEC256_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 59 · prototype

```
CV_INTRIN_DEF_TYPE2VEC256_TRAITS(uchar,v_uint8x32)
```

[Одноимённые определения макроса](macros.md#macro-209)

<a id="sym-707713"></a>

## CV_INTRIN_DEF_TYPE2VEC256_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 60 · prototype

```
CV_INTRIN_DEF_TYPE2VEC256_TRAITS(schar,v_int8x32)
```

[Одноимённые определения макроса](macros.md#macro-209)

<a id="sym-707714"></a>

## CV_INTRIN_DEF_TYPE2VEC256_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 61 · prototype

```
CV_INTRIN_DEF_TYPE2VEC256_TRAITS(ushort,v_uint16x16)
```

[Одноимённые определения макроса](macros.md#macro-209)

<a id="sym-707715"></a>

## CV_INTRIN_DEF_TYPE2VEC256_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 62 · prototype

```
CV_INTRIN_DEF_TYPE2VEC256_TRAITS(short,v_int16x16)
```

[Одноимённые определения макроса](macros.md#macro-209)

<a id="sym-707716"></a>

## CV_INTRIN_DEF_TYPE2VEC256_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 63 · prototype

```
CV_INTRIN_DEF_TYPE2VEC256_TRAITS(unsigned,v_uint32x8)
```

[Одноимённые определения макроса](macros.md#macro-209)

<a id="sym-707717"></a>

## CV_INTRIN_DEF_TYPE2VEC256_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 64 · prototype

```
CV_INTRIN_DEF_TYPE2VEC256_TRAITS(int,v_int32x8)
```

[Одноимённые определения макроса](macros.md#macro-209)

<a id="sym-707718"></a>

## CV_INTRIN_DEF_TYPE2VEC256_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 65 · prototype

```
CV_INTRIN_DEF_TYPE2VEC256_TRAITS(float,v_float32x8)
```

[Одноимённые определения макроса](macros.md#macro-209)

<a id="sym-707719"></a>

## CV_INTRIN_DEF_TYPE2VEC256_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 66 · prototype

```
CV_INTRIN_DEF_TYPE2VEC256_TRAITS(uint64,v_uint64x4)
```

[Одноимённые определения макроса](macros.md#macro-209)

<a id="sym-707720"></a>

## CV_INTRIN_DEF_TYPE2VEC256_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 67 · prototype

```
CV_INTRIN_DEF_TYPE2VEC256_TRAITS(int64,v_int64x4)
```

[Одноимённые определения макроса](macros.md#macro-209)

<a id="sym-707721"></a>

## CV_INTRIN_DEF_TYPE2VEC256_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 69 · prototype

```
CV_INTRIN_DEF_TYPE2VEC256_TRAITS(double,v_float64x4)
```

[Одноимённые определения макроса](macros.md#macro-209)

<a id="sym-707722"></a>

## v256_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 73 · prototype

```
Type2Vec256_Traits<_T>::vec_type v256_setall(const _T & a)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 137](symbols-0708.md#sym-707755)

<a id="sym-707723"></a>

## v256_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 75 · function

```
Type2Vec256_Traits<uchar>::vec_type v256_setall(const uchar & a)
```

Возвращает результат v256_setall_u8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает v256_setall_u8(a)
```

<a id="sym-707724"></a>

## v256_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 76 · function

```
Type2Vec256_Traits<schar>::vec_type v256_setall(const schar & a)
```

Возвращает результат v256_setall_s8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает v256_setall_s8(a)
```

<a id="sym-707725"></a>

## v256_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 77 · function

```
Type2Vec256_Traits<ushort>::vec_type v256_setall(const ushort & a)
```

Возвращает результат v256_setall_u16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает v256_setall_u16(a)
```

<a id="sym-707726"></a>

## v256_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 78 · function

```
Type2Vec256_Traits<short>::vec_type v256_setall(const short & a)
```

Возвращает результат v256_setall_s16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает v256_setall_s16(a)
```

<a id="sym-707727"></a>

## v256_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 79 · function

```
Type2Vec256_Traits<uint>::vec_type v256_setall(const uint & a)
```

Возвращает результат v256_setall_u32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает v256_setall_u32(a)
```

<a id="sym-707728"></a>

## v256_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 80 · function

```
Type2Vec256_Traits<int>::vec_type v256_setall(const int & a)
```

Возвращает результат v256_setall_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает v256_setall_s32(a)
```

<a id="sym-707729"></a>

## v256_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 81 · function

```
Type2Vec256_Traits<uint64>::vec_type v256_setall(const uint64 & a)
```

Возвращает результат v256_setall_u64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает v256_setall_u64(a)
```

<a id="sym-707730"></a>

## v256_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 82 · function

```
Type2Vec256_Traits<int64>::vec_type v256_setall(const int64 & a)
```

Возвращает результат v256_setall_s64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает v256_setall_s64(a)
```

<a id="sym-707731"></a>

## v256_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 83 · function

```
Type2Vec256_Traits<float>::vec_type v256_setall(const float & a)
```

Возвращает результат v256_setall_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает v256_setall_f32(a)
```

<a id="sym-707732"></a>

## v256_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 85 · function

```
Type2Vec256_Traits<double>::vec_type v256_setall(const double & a)
```

Возвращает результат v256_setall_f64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает v256_setall_f64(a)
```

<a id="sym-707733"></a>

## CV_INTRIN_DEF_TYPE2VEC512_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 100 · prototype

```
CV_INTRIN_DEF_TYPE2VEC512_TRAITS(uchar,v_uint8x64)
```

[Одноимённые определения макроса](macros.md#macro-210)

<a id="sym-707734"></a>

## CV_INTRIN_DEF_TYPE2VEC512_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 101 · prototype

```
CV_INTRIN_DEF_TYPE2VEC512_TRAITS(schar,v_int8x64)
```

[Одноимённые определения макроса](macros.md#macro-210)

<a id="sym-707735"></a>

## CV_INTRIN_DEF_TYPE2VEC512_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 102 · prototype

```
CV_INTRIN_DEF_TYPE2VEC512_TRAITS(ushort,v_uint16x32)
```

[Одноимённые определения макроса](macros.md#macro-210)

<a id="sym-707736"></a>

## CV_INTRIN_DEF_TYPE2VEC512_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 103 · prototype

```
CV_INTRIN_DEF_TYPE2VEC512_TRAITS(short,v_int16x32)
```

[Одноимённые определения макроса](macros.md#macro-210)

<a id="sym-707737"></a>

## CV_INTRIN_DEF_TYPE2VEC512_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 104 · prototype

```
CV_INTRIN_DEF_TYPE2VEC512_TRAITS(unsigned,v_uint32x16)
```

[Одноимённые определения макроса](macros.md#macro-210)

<a id="sym-707738"></a>

## CV_INTRIN_DEF_TYPE2VEC512_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 105 · prototype

```
CV_INTRIN_DEF_TYPE2VEC512_TRAITS(int,v_int32x16)
```

[Одноимённые определения макроса](macros.md#macro-210)

<a id="sym-707739"></a>

## CV_INTRIN_DEF_TYPE2VEC512_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 106 · prototype

```
CV_INTRIN_DEF_TYPE2VEC512_TRAITS(float,v_float32x16)
```

[Одноимённые определения макроса](macros.md#macro-210)

<a id="sym-707740"></a>

## CV_INTRIN_DEF_TYPE2VEC512_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 107 · prototype

```
CV_INTRIN_DEF_TYPE2VEC512_TRAITS(uint64,v_uint64x8)
```

[Одноимённые определения макроса](macros.md#macro-210)

<a id="sym-707741"></a>

## CV_INTRIN_DEF_TYPE2VEC512_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 108 · prototype

```
CV_INTRIN_DEF_TYPE2VEC512_TRAITS(int64,v_int64x8)
```

[Одноимённые определения макроса](macros.md#macro-210)

<a id="sym-707742"></a>

## CV_INTRIN_DEF_TYPE2VEC512_TRAITS

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 110 · prototype

```
CV_INTRIN_DEF_TYPE2VEC512_TRAITS(double,v_float64x8)
```

[Одноимённые определения макроса](macros.md#macro-210)

<a id="sym-707743"></a>

## v512_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 114 · prototype

```
Type2Vec512_Traits<_T>::vec_type v512_setall(const _T & a)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 140](symbols-0708.md#sym-707756)

<a id="sym-707744"></a>

## v512_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 116 · function

```
Type2Vec512_Traits<uchar>::vec_type v512_setall(const uchar & a)
```

Возвращает результат v512_setall_u8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает v512_setall_u8(a)
```

<a id="sym-707745"></a>

## v512_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 117 · function

```
Type2Vec512_Traits<schar>::vec_type v512_setall(const schar & a)
```

Возвращает результат v512_setall_s8 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает v512_setall_s8(a)
```

<a id="sym-707746"></a>

## v512_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 118 · function

```
Type2Vec512_Traits<ushort>::vec_type v512_setall(const ushort & a)
```

Возвращает результат v512_setall_u16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает v512_setall_u16(a)
```

<a id="sym-707747"></a>

## v512_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 119 · function

```
Type2Vec512_Traits<short>::vec_type v512_setall(const short & a)
```

Возвращает результат v512_setall_s16 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает v512_setall_s16(a)
```

<a id="sym-707748"></a>

## v512_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 120 · function

```
Type2Vec512_Traits<uint>::vec_type v512_setall(const uint & a)
```

Возвращает результат v512_setall_u32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает v512_setall_u32(a)
```

<a id="sym-707749"></a>

## v512_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 121 · function

```
Type2Vec512_Traits<int>::vec_type v512_setall(const int & a)
```

Возвращает результат v512_setall_s32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает v512_setall_s32(a)
```

<a id="sym-707750"></a>

## v512_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 122 · function

```
Type2Vec512_Traits<uint64>::vec_type v512_setall(const uint64 & a)
```

Возвращает результат v512_setall_u64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает v512_setall_u64(a)
```

<a id="sym-707751"></a>

## v512_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 123 · function

```
Type2Vec512_Traits<int64>::vec_type v512_setall(const int64 & a)
```

Возвращает результат v512_setall_s64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает v512_setall_s64(a)
```

<a id="sym-707752"></a>

## v512_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 124 · function

```
Type2Vec512_Traits<float>::vec_type v512_setall(const float & a)
```

Возвращает результат v512_setall_f32 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает v512_setall_f32(a)
```

<a id="sym-707753"></a>

## v512_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 126 · function

```
Type2Vec512_Traits<double>::vec_type v512_setall(const double & a)
```

Возвращает результат v512_setall_f64 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает v512_setall_f64(a)
```

<a id="sym-707754"></a>

## vx_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 134 · function

```
Type2Vec128_Traits<_T>::vec_type vx_setall(const _T & a)
```

Возвращает результат v_setall с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает v_setall(a)
```

<a id="sym-707755"></a>

## vx_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 137 · function

```
Type2Vec256_Traits<_T>::vec_type vx_setall(const _T & a)
```

Возвращает результат v256_setall с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает v256_setall(a)
```

<a id="sym-707756"></a>

## vx_setall

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/hal/simd_utils.impl.hpp, строка 140 · function

```
Type2Vec512_Traits<_T>::vec_type vx_setall(const _T & a)
```

Возвращает результат v512_setall с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает v512_setall(a)
```

<a id="sym-707757"></a>

## cv::hpp::toHppType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ippasync.hpp, строка 69 · function

```
int cv::hpp::toHppType(const int cvType)
```

AST · строки 69–80

```
71 Объявляет — int depth = CV_MAT_DEPTH(cvType);
72 Объявляет — int hppType = depth == CV_8U ? HPP_DATA_TYPE_8U : depth == CV_16U ? HPP_DATA_TYPE_16U : depth == CV_16S ? HPP_DATA_TYPE_16S : depth == CV_32S ? HPP_DATA_TYPE_32S : depth == CV_32F ? HPP_DATA_TYPE_32F : depth == CV_64F ? HPP_DATA_TYPE_64F : -1;
78 Вызывает CV_Assert( hppType >= 0 )
79 Возвращает hppType
```

<a id="sym-707758"></a>

## cv::hpp::toCvType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ippasync.hpp, строка 83 · function

```
int cv::hpp::toCvType(const int hppType)
```

AST · строки 83–93

```
85 Объявляет — int cvType = hppType == HPP_DATA_TYPE_8U ? CV_8U : hppType == HPP_DATA_TYPE_16U ? CV_16U : hppType == HPP_DATA_TYPE_16S ? CV_16S : hppType == HPP_DATA_TYPE_32S ? CV_32S : hppType == HPP_DATA_TYPE_32F ? CV_32F : hppType == HPP_DATA_TYPE_64F ? CV_64F : -1;
91 Вызывает CV_Assert( cvType >= 0 )
92 Возвращает cvType
```

<a id="sym-707759"></a>

## cv::hpp::copyHppToMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ippasync.hpp, строка 104 · function

```
void cv::hpp::copyHppToMat(hppiMatrix * src,Mat & dst,hppAccel accel,int cn)
```

AST · строки 104–130

```
106 Объявляет — hppDataType type;
107 Объявляет — hpp32u width, height;
108 Объявляет — hppStatus sts;
110 Если (src == NULL)
111   Возвращает dst.release()
113 Записывает в sts значение hppiInquireMatrix(src, &type, &width, &height)
115 Вызывает CV_Assert( sts == HPP_STATUS_NO_ERROR)
117 Объявляет — int matType = CV_MAKETYPE(toCvType(type), cn);
119 Вызывает CV_Assert(width%cn == 0)
121 Обновляет width операцией /= с cn
123 Вызывает dst.create((int)height, (int)width, (int)matType)
125 Объявляет — size_t newSize = (size_t)(height*(hpp32u)(dst.step));
127 Записывает в sts значение hppiGetMatrixData(accel,src,(hpp32u)(dst.step),dst.data,&newSize)
129 Вызывает CV_Assert( sts == HPP_STATUS_NO_ERROR)
```

<a id="sym-707760"></a>

## cv::hpp::getMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ippasync.hpp, строка 141 · function

```
Mat cv::hpp::getMat(hppiMatrix * src,hppAccel accel,int cn)
```

AST · строки 141–146

```
143 Объявляет — Mat dst;
144 Вызывает copyHppToMat(src, dst, accel, cn)
145 Возвращает dst
```

<a id="sym-707761"></a>

## cv::hpp::getHpp

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/ippasync.hpp, строка 168 · function

```
hppiMatrix * cv::hpp::getHpp(const Mat & src,hppAccel accel)
```

AST · строки 168–188

```
170 Объявляет — int htype = toHppType(src.type());
171 Объявляет — int cn = src.channels();
173 Вызывает CV_Assert(src.data)
174 Объявляет — hppAccelType accelType = hppQueryAccelType(accel);
176 Если (accelType!=HPP_ACCEL_TYPE_CPU)
178   Объявляет — hpp32u pitch, size;
179   Вызывает hppQueryMatrixAllocParams(accel, src.cols*cn, src.rows, htype, &pitch, &size)
180   Если (pitch!=0 && size!=0)
181     Если ((int)(src.data)%4096==0 && pitch==(hpp32u)(src.step))
183       Возвращает hppiCreateSharedMatrix(htype, src.cols*cn, src.rows, src.data, pitch, size)
187 Возвращает hppiCreateMatrix(htype, src.cols*cn, src.rows, src.data, (hpp32s)(src.step))
187 Операция — ;
```

<a id="sym-707762"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 189 · prototype

```
cv::_InputArray::_InputArray()
```

[Разбор связанной реализации](symbols-0709.md#sym-708632)

<a id="sym-707763"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 190 · prototype

```
cv::_InputArray::_InputArray(int _flags,void * _obj)
```

[Разбор связанной реализации](symbols-0709.md#sym-708633)

<a id="sym-707764"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 191 · prototype

```
cv::_InputArray::_InputArray(const Mat & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708634)

<a id="sym-707765"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 192 · prototype

```
cv::_InputArray::_InputArray(const MatExpr & expr)
```

Реализация для этой записи пока не установлена.

<a id="sym-707766"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 193 · prototype

```
cv::_InputArray::_InputArray(const std::vector<Mat> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708635)

<a id="sym-707767"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 194 · prototype

```
cv::_InputArray::_InputArray(const Mat_<_Tp> & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708646)

<a id="sym-707768"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 195 · prototype

```
cv::_InputArray::_InputArray(const std::vector<_Tp> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708638)

<a id="sym-707769"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 196 · prototype

```
cv::_InputArray::_InputArray(const std::vector<bool> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708641)

<a id="sym-707770"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 197 · prototype

```
cv::_InputArray::_InputArray(const std::vector<std::vector<_Tp>> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708642)

<a id="sym-707771"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 198 · prototype

```
cv::_InputArray::_InputArray(const std::vector<std::vector<bool>> &)
```

Явное объявление · строки 198–198

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-707772"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 199 · prototype

```
cv::_InputArray::_InputArray(const std::vector<Mat_<_Tp>> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708643)

<a id="sym-707773"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 200 · prototype

```
cv::_InputArray::_InputArray(const _Tp * vec,int n)
```

[Разбор связанной реализации](symbols-0709.md#sym-708645)

<a id="sym-707774"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 201 · prototype

```
cv::_InputArray::_InputArray(const Matx<_Tp,m,n> & matx)
```

[Разбор связанной реализации](symbols-0709.md#sym-708644)

<a id="sym-707775"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 202 · prototype

```
cv::_InputArray::_InputArray(const double & val)
```

[Разбор связанной реализации](symbols-0709.md#sym-708647)

<a id="sym-707776"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 203 · prototype

```
cv::_InputArray::_InputArray(const cuda::GpuMat & d_mat)
```

[Разбор связанной реализации](symbols-0709.md#sym-708648)

<a id="sym-707777"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 204 · prototype

```
cv::_InputArray::_InputArray(const std::vector<cuda::GpuMat> & d_mat_array)
```

[Разбор связанной реализации](symbols-0709.md#sym-708649)

<a id="sym-707778"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 205 · prototype

```
cv::_InputArray::_InputArray(const ogl::Buffer & buf)
```

[Разбор связанной реализации](symbols-0709.md#sym-708650)

<a id="sym-707779"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 206 · prototype

```
cv::_InputArray::_InputArray(const cuda::HostMem & cuda_mem)
```

[Разбор связанной реализации](symbols-0709.md#sym-708651)

<a id="sym-707780"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 207 · prototype

```
cv::_InputArray::_InputArray(const cudev::GpuMat_<_Tp> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-707781"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 208 · prototype

```
cv::_InputArray::_InputArray(const UMat & um)
```

[Разбор связанной реализации](symbols-0709.md#sym-708636)

<a id="sym-707782"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 209 · prototype

```
cv::_InputArray::_InputArray(const std::vector<UMat> & umv)
```

[Разбор связанной реализации](symbols-0709.md#sym-708637)

<a id="sym-707783"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 211 · prototype

```
cv::_InputArray::_InputArray(const std::array<_Tp,_Nm> & arr)
```

[Разбор связанной реализации](symbols-0709.md#sym-708639)

<a id="sym-707784"></a>

## cv::_InputArray::_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 212 · prototype

```
cv::_InputArray::_InputArray(const std::array<Mat,_Nm> & arr)
```

[Разбор связанной реализации](symbols-0709.md#sym-708640)

<a id="sym-707785"></a>

## cv::_InputArray::rawIn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 214 · prototype

```
_InputArray cv::_InputArray::rawIn(const std::vector<_Tp> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708652)

<a id="sym-707786"></a>

## cv::_InputArray::rawIn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 215 · prototype

```
_InputArray cv::_InputArray::rawIn(const std::array<_Tp,_Nm> & arr)
```

[Разбор связанной реализации](symbols-0709.md#sym-708653)

<a id="sym-707787"></a>

## cv::_InputArray::getMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 217 · prototype

```
Mat cv::_InputArray::getMat(int idx=-1) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708655)

<a id="sym-707788"></a>

## cv::_InputArray::getMat_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 218 · prototype

```
Mat cv::_InputArray::getMat_(int idx=-1) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 184](symbols-0709.md#sym-708655)

<a id="sym-707789"></a>

## cv::_InputArray::getUMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 219 · prototype

```
UMat cv::_InputArray::getUMat(int idx=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707790"></a>

## cv::_InputArray::getMatVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 220 · prototype

```
void cv::_InputArray::getMatVector(std::vector<Mat> & mv) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707791"></a>

## cv::_InputArray::getUMatVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 221 · prototype

```
void cv::_InputArray::getUMatVector(std::vector<UMat> & umv) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707792"></a>

## cv::_InputArray::getGpuMatVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 222 · prototype

```
void cv::_InputArray::getGpuMatVector(std::vector<cuda::GpuMat> & gpumv) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707793"></a>

## cv::_InputArray::getGpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 223 · prototype

```
cuda::GpuMat cv::_InputArray::getGpuMat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-707794"></a>

## cv::_InputArray::getOGlBuffer

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 224 · prototype

```
ogl::Buffer cv::_InputArray::getOGlBuffer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-707795"></a>

## cv::_InputArray::getFlags

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 226 · prototype

```
int cv::_InputArray::getFlags() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708630)

<a id="sym-707796"></a>

## cv::_InputArray::getObj

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 227 · prototype

```
void * cv::_InputArray::getObj() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708629)

<a id="sym-707797"></a>

## cv::_InputArray::getSz

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 228 · prototype

```
Size cv::_InputArray::getSz() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708631)

<a id="sym-707798"></a>

## cv::_InputArray::kind

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 230 · prototype

```
_InputArray::KindFlag cv::_InputArray::kind() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 187](symbols-0709.md#sym-708656) · [строка 188](symbols-0709.md#sym-708657) · [строка 189](symbols-0709.md#sym-708658) · [строка 190](symbols-0709.md#sym-708659)

<a id="sym-707799"></a>

## cv::_InputArray::dims

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 231 · prototype

```
int cv::_InputArray::dims(int i=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707800"></a>

## cv::_InputArray::cols

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 232 · prototype

```
int cv::_InputArray::cols(int i=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707801"></a>

## cv::_InputArray::rows

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 233 · prototype

```
int cv::_InputArray::rows(int i=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707802"></a>

## cv::_InputArray::size

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 234 · prototype

```
Size cv::_InputArray::size(int i=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707803"></a>

## cv::_InputArray::sizend

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 235 · prototype

```
int cv::_InputArray::sizend(int * sz,int i=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707804"></a>

## cv::_InputArray::sameSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 236 · prototype

```
bool cv::_InputArray::sameSize(const _InputArray & arr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707805"></a>

## cv::_InputArray::total

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 237 · prototype

```
size_t cv::_InputArray::total(int i=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707806"></a>

## cv::_InputArray::type

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 238 · prototype

```
int cv::_InputArray::type(int i=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707807"></a>

## cv::_InputArray::depth

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 239 · prototype

```
int cv::_InputArray::depth(int i=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707808"></a>

## cv::_InputArray::channels

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 240 · prototype

```
int cv::_InputArray::channels(int i=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707809"></a>

## cv::_InputArray::isContinuous

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 241 · prototype

```
bool cv::_InputArray::isContinuous(int i=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707810"></a>

## cv::_InputArray::isSubmatrix

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 242 · prototype

```
bool cv::_InputArray::isSubmatrix(int i=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707811"></a>

## cv::_InputArray::empty

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 243 · prototype

```
bool cv::_InputArray::empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-707812"></a>

## cv::_InputArray::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 244 · prototype

```
void cv::_InputArray::copyTo(const _OutputArray & arr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707813"></a>

## cv::_InputArray::copyTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 245 · prototype

```
void cv::_InputArray::copyTo(const _OutputArray & arr,const _InputArray & mask) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707814"></a>

## cv::_InputArray::offset

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 246 · prototype

```
size_t cv::_InputArray::offset(int i=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707815"></a>

## cv::_InputArray::step

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 247 · prototype

```
size_t cv::_InputArray::step(int i=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707816"></a>

## cv::_InputArray::isMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 248 · prototype

```
bool cv::_InputArray::isMat() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708656)

<a id="sym-707817"></a>

## cv::_InputArray::isUMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 249 · prototype

```
bool cv::_InputArray::isUMat() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708657)

<a id="sym-707818"></a>

## cv::_InputArray::isMatVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 250 · prototype

```
bool cv::_InputArray::isMatVector() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708658)

<a id="sym-707819"></a>

## cv::_InputArray::isUMatVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 251 · prototype

```
bool cv::_InputArray::isUMatVector() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708659)

<a id="sym-707820"></a>

## cv::_InputArray::isMatx

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 252 · prototype

```
bool cv::_InputArray::isMatx() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708660)

<a id="sym-707821"></a>

## cv::_InputArray::isVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 253 · prototype

```
bool cv::_InputArray::isVector() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708661)

<a id="sym-707822"></a>

## cv::_InputArray::isGpuMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 254 · prototype

```
bool cv::_InputArray::isGpuMat() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708662)

<a id="sym-707823"></a>

## cv::_InputArray::isGpuMatVector

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 255 · prototype

```
bool cv::_InputArray::isGpuMatVector() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708663)

<a id="sym-707824"></a>

## cv::_InputArray::~_InputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 256 · prototype

```
cv::_InputArray::~_InputArray()
```

[Разбор связанной реализации](symbols-0709.md#sym-708654)

<a id="sym-707825"></a>

## cv::_InputArray::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 263 · prototype

```
void cv::_InputArray::init(int _flags,const void * _obj)
```

[Разбор связанной реализации](symbols-0709.md#sym-708627)

<a id="sym-707826"></a>

## cv::_InputArray::init

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 264 · prototype

```
void cv::_InputArray::init(int _flags,const void * _obj,Size _sz)
```

[Разбор связанной реализации](symbols-0709.md#sym-708628)

<a id="sym-707827"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 313 · prototype

```
cv::_OutputArray::_OutputArray()
```

[Разбор связанной реализации](symbols-0709.md#sym-708664)

<a id="sym-707828"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 314 · prototype

```
cv::_OutputArray::_OutputArray(int _flags,void * _obj)
```

[Разбор связанной реализации](symbols-0709.md#sym-708665)

<a id="sym-707829"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 315 · prototype

```
cv::_OutputArray::_OutputArray(Mat & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708666)

<a id="sym-707830"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 316 · prototype

```
cv::_OutputArray::_OutputArray(std::vector<Mat> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708667)

<a id="sym-707831"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 317 · prototype

```
cv::_OutputArray::_OutputArray(cuda::GpuMat & d_mat)
```

[Разбор связанной реализации](symbols-0709.md#sym-708686)

<a id="sym-707832"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 318 · prototype

```
cv::_OutputArray::_OutputArray(std::vector<cuda::GpuMat> & d_mat)
```

[Разбор связанной реализации](symbols-0709.md#sym-708687)

<a id="sym-707833"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 319 · prototype

```
cv::_OutputArray::_OutputArray(ogl::Buffer & buf)
```

[Разбор связанной реализации](symbols-0709.md#sym-708688)

<a id="sym-707834"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 320 · prototype

```
cv::_OutputArray::_OutputArray(cuda::HostMem & cuda_mem)
```

[Разбор связанной реализации](symbols-0709.md#sym-708689)

<a id="sym-707835"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 321 · prototype

```
cv::_OutputArray::_OutputArray(cudev::GpuMat_<_Tp> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-707836"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 322 · prototype

```
cv::_OutputArray::_OutputArray(std::vector<_Tp> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708670)

<a id="sym-707837"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 323 · prototype

```
cv::_OutputArray::_OutputArray(std::vector<bool> & vec)
```

Явное объявление · строки 323–323

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-707838"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 324 · prototype

```
cv::_OutputArray::_OutputArray(std::vector<std::vector<_Tp>> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708673)

<a id="sym-707839"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 325 · prototype

```
cv::_OutputArray::_OutputArray(std::vector<std::vector<bool>> &)
```

Явное объявление · строки 325–325

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-707840"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 326 · prototype

```
cv::_OutputArray::_OutputArray(std::vector<Mat_<_Tp>> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708674)

<a id="sym-707841"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 327 · prototype

```
cv::_OutputArray::_OutputArray(Mat_<_Tp> & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708675)

<a id="sym-707842"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 328 · prototype

```
cv::_OutputArray::_OutputArray(_Tp * vec,int n)
```

[Разбор связанной реализации](symbols-0709.md#sym-708677)

<a id="sym-707843"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 329 · prototype

```
cv::_OutputArray::_OutputArray(Matx<_Tp,m,n> & matx)
```

[Разбор связанной реализации](symbols-0709.md#sym-708676)

<a id="sym-707844"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 330 · prototype

```
cv::_OutputArray::_OutputArray(UMat & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708668)

<a id="sym-707845"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 331 · prototype

```
cv::_OutputArray::_OutputArray(std::vector<UMat> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708669)

<a id="sym-707846"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 333 · prototype

```
cv::_OutputArray::_OutputArray(const Mat & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708690)

<a id="sym-707847"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 334 · prototype

```
cv::_OutputArray::_OutputArray(const std::vector<Mat> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708691)

<a id="sym-707848"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 335 · prototype

```
cv::_OutputArray::_OutputArray(const cuda::GpuMat & d_mat)
```

[Разбор связанной реализации](symbols-0709.md#sym-708694)

<a id="sym-707849"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 336 · prototype

```
cv::_OutputArray::_OutputArray(const std::vector<cuda::GpuMat> & d_mat)
```

Реализация для этой записи пока не установлена.

<a id="sym-707850"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 337 · prototype

```
cv::_OutputArray::_OutputArray(const ogl::Buffer & buf)
```

[Разбор связанной реализации](symbols-0709.md#sym-708695)

<a id="sym-707851"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 338 · prototype

```
cv::_OutputArray::_OutputArray(const cuda::HostMem & cuda_mem)
```

[Разбор связанной реализации](symbols-0709.md#sym-708696)

<a id="sym-707852"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 339 · prototype

```
cv::_OutputArray::_OutputArray(const cudev::GpuMat_<_Tp> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-707853"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 340 · prototype

```
cv::_OutputArray::_OutputArray(const std::vector<_Tp> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708678)

<a id="sym-707854"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 341 · prototype

```
cv::_OutputArray::_OutputArray(const std::vector<std::vector<_Tp>> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708681)

<a id="sym-707855"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 342 · prototype

```
cv::_OutputArray::_OutputArray(const std::vector<Mat_<_Tp>> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708682)

<a id="sym-707856"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 343 · prototype

```
cv::_OutputArray::_OutputArray(const Mat_<_Tp> & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708683)

<a id="sym-707857"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 344 · prototype

```
cv::_OutputArray::_OutputArray(const _Tp * vec,int n)
```

[Разбор связанной реализации](symbols-0709.md#sym-708685)

<a id="sym-707858"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 345 · prototype

```
cv::_OutputArray::_OutputArray(const Matx<_Tp,m,n> & matx)
```

[Разбор связанной реализации](symbols-0709.md#sym-708684)

<a id="sym-707859"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 346 · prototype

```
cv::_OutputArray::_OutputArray(const UMat & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708692)

<a id="sym-707860"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 347 · prototype

```
cv::_OutputArray::_OutputArray(const std::vector<UMat> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708693)

<a id="sym-707861"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 349 · prototype

```
cv::_OutputArray::_OutputArray(std::array<_Tp,_Nm> & arr)
```

[Разбор связанной реализации](symbols-0709.md#sym-708671)

<a id="sym-707862"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 350 · prototype

```
cv::_OutputArray::_OutputArray(const std::array<_Tp,_Nm> & arr)
```

[Разбор связанной реализации](symbols-0709.md#sym-708679)

<a id="sym-707863"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 351 · prototype

```
cv::_OutputArray::_OutputArray(std::array<Mat,_Nm> & arr)
```

[Разбор связанной реализации](symbols-0709.md#sym-708672)

<a id="sym-707864"></a>

## cv::_OutputArray::_OutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 352 · prototype

```
cv::_OutputArray::_OutputArray(const std::array<Mat,_Nm> & arr)
```

[Разбор связанной реализации](symbols-0709.md#sym-708680)

<a id="sym-707865"></a>

## cv::_OutputArray::rawOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 354 · prototype

```
_OutputArray cv::_OutputArray::rawOut(std::vector<_Tp> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708697)

<a id="sym-707866"></a>

## cv::_OutputArray::rawOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 355 · prototype

```
_OutputArray cv::_OutputArray::rawOut(std::array<_Tp,_Nm> & arr)
```

[Разбор связанной реализации](symbols-0709.md#sym-708698)

<a id="sym-707867"></a>

## cv::_OutputArray::fixedSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 357 · prototype

```
bool cv::_OutputArray::fixedSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-707868"></a>

## cv::_OutputArray::fixedType

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 358 · prototype

```
bool cv::_OutputArray::fixedType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-707869"></a>

## cv::_OutputArray::needed

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 359 · prototype

```
bool cv::_OutputArray::needed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-707870"></a>

## cv::_OutputArray::getMatRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 360 · prototype

```
Mat & cv::_OutputArray::getMatRef(int i=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707871"></a>

## cv::_OutputArray::getUMatRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 361 · prototype

```
UMat & cv::_OutputArray::getUMatRef(int i=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707872"></a>

## cv::_OutputArray::getGpuMatRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 362 · prototype

```
cuda::GpuMat & cv::_OutputArray::getGpuMatRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-707873"></a>

## cv::_OutputArray::getGpuMatVecRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 363 · prototype

```
std::vector<cuda::GpuMat> & cv::_OutputArray::getGpuMatVecRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-707874"></a>

## cv::_OutputArray::getOGlBufferRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 364 · prototype

```
ogl::Buffer & cv::_OutputArray::getOGlBufferRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-707875"></a>

## cv::_OutputArray::getHostMemRef

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 365 · prototype

```
cuda::HostMem & cv::_OutputArray::getHostMemRef() const
```

Реализация для этой записи пока не установлена.

<a id="sym-707876"></a>

## cv::_OutputArray::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 366 · prototype

```
void cv::_OutputArray::create(Size sz,int type,int i=-1,bool allowTransposed=false,_OutputArray::DepthMask fixedDepthMask=static_cast<_OutputArray::DepthMask> (0)) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707877"></a>

## cv::_OutputArray::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 367 · prototype

```
void cv::_OutputArray::create(int rows,int cols,int type,int i=-1,bool allowTransposed=false,_OutputArray::DepthMask fixedDepthMask=static_cast<_OutputArray::DepthMask> (0)) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707878"></a>

## cv::_OutputArray::create

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 368 · prototype

```
void cv::_OutputArray::create(int dims,const int * size,int type,int i=-1,bool allowTransposed=false,_OutputArray::DepthMask fixedDepthMask=static_cast<_OutputArray::DepthMask> (0)) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707879"></a>

## cv::_OutputArray::createSameSize

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 369 · prototype

```
void cv::_OutputArray::createSameSize(const _InputArray & arr,int mtype) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707880"></a>

## cv::_OutputArray::release

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 370 · prototype

```
void cv::_OutputArray::release() const
```

Реализация для этой записи пока не установлена.

<a id="sym-707881"></a>

## cv::_OutputArray::clear

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 371 · prototype

```
void cv::_OutputArray::clear() const
```

Реализация для этой записи пока не установлена.

<a id="sym-707882"></a>

## cv::_OutputArray::setTo

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 372 · prototype

```
void cv::_OutputArray::setTo(const _InputArray & value,const _InputArray & mask=_InputArray ()) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707883"></a>

## cv::_OutputArray::assign

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 374 · prototype

```
void cv::_OutputArray::assign(const UMat & u) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707884"></a>

## cv::_OutputArray::assign

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 375 · prototype

```
void cv::_OutputArray::assign(const Mat & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707885"></a>

## cv::_OutputArray::assign

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 377 · prototype

```
void cv::_OutputArray::assign(const std::vector<UMat> & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707886"></a>

## cv::_OutputArray::assign

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 378 · prototype

```
void cv::_OutputArray::assign(const std::vector<Mat> & v) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707887"></a>

## cv::_OutputArray::move

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 380 · prototype

```
void cv::_OutputArray::move(UMat & u) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707888"></a>

## cv::_OutputArray::move

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 381 · prototype

```
void cv::_OutputArray::move(Mat & m) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707889"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 388 · prototype

```
cv::_InputOutputArray::_InputOutputArray()
```

[Разбор связанной реализации](symbols-0709.md#sym-708699)

<a id="sym-707890"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 389 · prototype

```
cv::_InputOutputArray::_InputOutputArray(int _flags,void * _obj)
```

[Разбор связанной реализации](symbols-0709.md#sym-708700)

<a id="sym-707891"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 390 · prototype

```
cv::_InputOutputArray::_InputOutputArray(Mat & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708701)

<a id="sym-707892"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 391 · prototype

```
cv::_InputOutputArray::_InputOutputArray(std::vector<Mat> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708702)

<a id="sym-707893"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 392 · prototype

```
cv::_InputOutputArray::_InputOutputArray(cuda::GpuMat & d_mat)
```

[Разбор связанной реализации](symbols-0709.md#sym-708721)

<a id="sym-707894"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 393 · prototype

```
cv::_InputOutputArray::_InputOutputArray(ogl::Buffer & buf)
```

[Разбор связанной реализации](symbols-0709.md#sym-708722)

<a id="sym-707895"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 394 · prototype

```
cv::_InputOutputArray::_InputOutputArray(cuda::HostMem & cuda_mem)
```

[Разбор связанной реализации](symbols-0709.md#sym-708723)

<a id="sym-707896"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 395 · prototype

```
cv::_InputOutputArray::_InputOutputArray(cudev::GpuMat_<_Tp> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-707897"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 396 · prototype

```
cv::_InputOutputArray::_InputOutputArray(std::vector<_Tp> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708705)

<a id="sym-707898"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 397 · prototype

```
cv::_InputOutputArray::_InputOutputArray(std::vector<bool> & vec)
```

Явное объявление · строки 397–397

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-707899"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 398 · prototype

```
cv::_InputOutputArray::_InputOutputArray(std::vector<std::vector<_Tp>> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708708)

<a id="sym-707900"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 399 · prototype

```
cv::_InputOutputArray::_InputOutputArray(std::vector<Mat_<_Tp>> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708709)

<a id="sym-707901"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 400 · prototype

```
cv::_InputOutputArray::_InputOutputArray(Mat_<_Tp> & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708710)

<a id="sym-707902"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 401 · prototype

```
cv::_InputOutputArray::_InputOutputArray(_Tp * vec,int n)
```

[Разбор связанной реализации](symbols-0709.md#sym-708712)

<a id="sym-707903"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 402 · prototype

```
cv::_InputOutputArray::_InputOutputArray(Matx<_Tp,m,n> & matx)
```

[Разбор связанной реализации](symbols-0709.md#sym-708711)

<a id="sym-707904"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 403 · prototype

```
cv::_InputOutputArray::_InputOutputArray(UMat & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708703)

<a id="sym-707905"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 404 · prototype

```
cv::_InputOutputArray::_InputOutputArray(std::vector<UMat> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708704)

<a id="sym-707906"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 406 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const Mat & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708724)

<a id="sym-707907"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 407 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const std::vector<Mat> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708725)

<a id="sym-707908"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 408 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const cuda::GpuMat & d_mat)
```

[Разбор связанной реализации](symbols-0709.md#sym-708728)

<a id="sym-707909"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 409 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const std::vector<cuda::GpuMat> & d_mat)
```

[Разбор связанной реализации](symbols-0709.md#sym-708729)

<a id="sym-707910"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 410 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const ogl::Buffer & buf)
```

[Разбор связанной реализации](symbols-0709.md#sym-708731)

<a id="sym-707911"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 411 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const cuda::HostMem & cuda_mem)
```

[Разбор связанной реализации](symbols-0709.md#sym-708732)

<a id="sym-707912"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 412 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const cudev::GpuMat_<_Tp> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-707913"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 413 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const std::vector<_Tp> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708713)

<a id="sym-707914"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 414 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const std::vector<std::vector<_Tp>> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708716)

<a id="sym-707915"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 415 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const std::vector<Mat_<_Tp>> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708717)

<a id="sym-707916"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 416 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const Mat_<_Tp> & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708718)

<a id="sym-707917"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 417 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const _Tp * vec,int n)
```

[Разбор связанной реализации](symbols-0709.md#sym-708720)

<a id="sym-707918"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 418 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const Matx<_Tp,m,n> & matx)
```

[Разбор связанной реализации](symbols-0709.md#sym-708719)

<a id="sym-707919"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 419 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const UMat & m)
```

[Разбор связанной реализации](symbols-0709.md#sym-708726)

<a id="sym-707920"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 420 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const std::vector<UMat> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708727)

<a id="sym-707921"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 422 · prototype

```
cv::_InputOutputArray::_InputOutputArray(std::array<_Tp,_Nm> & arr)
```

[Разбор связанной реализации](symbols-0709.md#sym-708706)

<a id="sym-707922"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 423 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const std::array<_Tp,_Nm> & arr)
```

[Разбор связанной реализации](symbols-0709.md#sym-708714)

<a id="sym-707923"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 424 · prototype

```
cv::_InputOutputArray::_InputOutputArray(std::array<Mat,_Nm> & arr)
```

[Разбор связанной реализации](symbols-0709.md#sym-708707)

<a id="sym-707924"></a>

## cv::_InputOutputArray::_InputOutputArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 425 · prototype

```
cv::_InputOutputArray::_InputOutputArray(const std::array<Mat,_Nm> & arr)
```

[Разбор связанной реализации](symbols-0709.md#sym-708715)

<a id="sym-707925"></a>

## cv::_InputOutputArray::rawInOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 427 · prototype

```
_InputOutputArray cv::_InputOutputArray::rawInOut(std::vector<_Tp> & vec)
```

[Разбор связанной реализации](symbols-0709.md#sym-708733)

<a id="sym-707926"></a>

## cv::_InputOutputArray::rawInOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 428 · prototype

```
_InputOutputArray cv::_InputOutputArray::rawInOut(std::array<_Tp,_Nm> & arr)
```

[Разбор связанной реализации](symbols-0709.md#sym-708734)

<a id="sym-707927"></a>

## cv::rawIn

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 433 · prototype

```
_InputArray cv::rawIn(_Tp & v)
```

[Разбор связанной реализации](symbols-0709.md#sym-708735)

Комментарий исходника

```
Helper to wrap custom types. @see InputArray
```

<a id="sym-707928"></a>

## cv::rawOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 435 · prototype

```
_OutputArray cv::rawOut(_Tp & v)
```

[Разбор связанной реализации](symbols-0709.md#sym-708736)

Комментарий исходника

```
Helper to wrap custom types. @see InputArray
```

<a id="sym-707929"></a>

## cv::rawInOut

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 437 · prototype

```
_InputOutputArray cv::rawInOut(_Tp & v)
```

[Разбор связанной реализации](symbols-0709.md#sym-708737)

Комментарий исходника

```
Helper to wrap custom types. @see InputArray
```

<a id="sym-707930"></a>

## cv::noArray

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 448 · prototype

```
CV_EXPORTS InputOutputArray cv::noArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-707931"></a>

## cv::MatAllocator::MatAllocator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 472 · function

```
cv::MatAllocator::MatAllocator()
```

AST · строки 472–472

```
472 Пустое тело функции.
```

<a id="sym-707932"></a>

## cv::MatAllocator::~MatAllocator

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 473 · function

```
cv::MatAllocator::~MatAllocator()
```

AST · строки 473–473

```
473 Пустое тело функции.
```

<a id="sym-707933"></a>

## cv::MatAllocator::allocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 479 · prototype

```
UMatData * cv::MatAllocator::allocate(int dims,const int * sizes,int type,void * data,size_t * step,AccessFlag flags,UMatUsageFlags usageFlags) const
```

Явное объявление · строки 479–479

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-707934"></a>

## cv::MatAllocator::allocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 481 · prototype

```
bool cv::MatAllocator::allocate(UMatData * data,AccessFlag accessflags,UMatUsageFlags usageFlags) const
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-707935"></a>

## cv::MatAllocator::deallocate

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 482 · prototype

```
void cv::MatAllocator::deallocate(UMatData * data) const
```

Явное объявление · строки 482–482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-707936"></a>

## cv::MatAllocator::map

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 483 · prototype

```
void cv::MatAllocator::map(UMatData * data,AccessFlag accessflags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707937"></a>

## cv::MatAllocator::unmap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 484 · prototype

```
void cv::MatAllocator::unmap(UMatData * data) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707938"></a>

## cv::MatAllocator::download

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 485 · prototype

```
void cv::MatAllocator::download(UMatData * data,void * dst,int dims,const size_t sz[],const size_t srcofs[],const size_t srcstep[],const size_t dststep[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707939"></a>

## cv::MatAllocator::upload

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 488 · prototype

```
void cv::MatAllocator::upload(UMatData * data,const void * src,int dims,const size_t sz[],const size_t dstofs[],const size_t dststep[],const size_t srcstep[]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707940"></a>

## cv::MatAllocator::copy

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 491 · prototype

```
void cv::MatAllocator::copy(UMatData * srcdata,UMatData * dstdata,int dims,const size_t sz[],const size_t srcofs[],const size_t srcstep[],const size_t dstofs[],const size_t dststep[],bool sync) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707941"></a>

## cv::MatAllocator::getBufferPoolController

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 496 · prototype

```
BufferPoolController * cv::MatAllocator::getBufferPoolController(const char * id=NULL) const
```

Комментарий исходника

```
default implementation returns DummyBufferPoolController
```

<a id="sym-707942"></a>

## cv::MatCommaInitializer_::MatCommaInitializer_

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 518 · prototype

```
cv::MatCommaInitializer_::MatCommaInitializer_(Mat_<_Tp> * _m)
```

[Разбор связанной реализации](symbols-0710.md#sym-709065)

Комментарий исходника

```
! the constructor, created by "matrix << firstValue" operator, where matrix is cv::Mat
```

<a id="sym-707943"></a>

## cv::MatCommaInitializer_::operator ,

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 520 · prototype

```
MatCommaInitializer_<_Tp> & cv::MatCommaInitializer_::operator ,(T2 v)
```

[Разбор связанной реализации](symbols-0710.md#sym-709066)

Комментарий исходника

```
! the operator that takes the next value and put it to the matrix
```

<a id="sym-707944"></a>

## cv::MatCommaInitializer_::operator Mat_<_Tp>

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 522 · prototype

```
cv::MatCommaInitializer_::operator Mat_<_Tp>() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709067)

Комментарий исходника

```
! another form of conversion operator
```

<a id="sym-707945"></a>

## cv::UMatData::UMatData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 541 · prototype

```
cv::UMatData::UMatData(const MatAllocator * allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-707946"></a>

## cv::UMatData::~UMatData

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 542 · prototype

```
cv::UMatData::~UMatData()
```

Реализация для этой записи пока не установлена.

<a id="sym-707947"></a>

## cv::UMatData::lock

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 545 · prototype

```
void cv::UMatData::lock()
```

Комментарий исходника

```
provide atomic access to the structure
```

<a id="sym-707948"></a>

## cv::UMatData::unlock

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 546 · prototype

```
void cv::UMatData::unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-707949"></a>

## cv::UMatData::hostCopyObsolete

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 548 · prototype

```
bool cv::UMatData::hostCopyObsolete() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709124)

<a id="sym-707950"></a>

## cv::UMatData::deviceCopyObsolete

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 549 · prototype

```
bool cv::UMatData::deviceCopyObsolete() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709125)

<a id="sym-707951"></a>

## cv::UMatData::deviceMemMapped

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 550 · prototype

```
bool cv::UMatData::deviceMemMapped() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709126)

<a id="sym-707952"></a>

## cv::UMatData::copyOnMap

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 551 · prototype

```
bool cv::UMatData::copyOnMap() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709127)

<a id="sym-707953"></a>

## cv::UMatData::tempUMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 552 · prototype

```
bool cv::UMatData::tempUMat() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709128)

<a id="sym-707954"></a>

## cv::UMatData::tempCopiedUMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 553 · prototype

```
bool cv::UMatData::tempCopiedUMat() const
```

[Разбор связанной реализации](symbols-0710.md#sym-709129)

<a id="sym-707955"></a>

## cv::UMatData::markHostCopyObsolete

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 554 · prototype

```
void cv::UMatData::markHostCopyObsolete(bool flag)
```

[Разбор связанной реализации](symbols-0710.md#sym-709131)

<a id="sym-707956"></a>

## cv::UMatData::markDeviceCopyObsolete

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 555 · prototype

```
void cv::UMatData::markDeviceCopyObsolete(bool flag)
```

[Разбор связанной реализации](symbols-0710.md#sym-709132)

<a id="sym-707957"></a>

## cv::UMatData::markDeviceMemMapped

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 556 · prototype

```
void cv::UMatData::markDeviceMemMapped(bool flag)
```

[Разбор связанной реализации](symbols-0710.md#sym-709130)

<a id="sym-707958"></a>

## cv::MatSize::dims

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 580 · prototype

```
int cv::MatSize::dims() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708815)

<a id="sym-707959"></a>

## cv::MatSize::operator ()

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 581 · prototype

```
Size cv::MatSize::operator ()() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708816)

<a id="sym-707960"></a>

## cv::MatSize::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 582 · prototype

```
const int & cv::MatSize::operator [](int i) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708817)

<a id="sym-707961"></a>

## cv::MatSize::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 583 · prototype

```
int & cv::MatSize::operator [](int i)
```

[Разбор связанной реализации](symbols-0709.md#sym-708818)

<a id="sym-707962"></a>

## cv::MatSize::operator const int*

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 584 · prototype

```
cv::MatSize::operator const int*() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708819)

<a id="sym-707963"></a>

## cv::MatSize::operator ==

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 585 · prototype

```
bool cv::MatSize::operator ==(const MatSize & sz) const
```

Реализация для этой записи пока не установлена.

<a id="sym-707964"></a>

## cv::MatSize::operator !=

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 586 · prototype

```
bool cv::MatSize::operator !=(const MatSize & sz) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708820)

<a id="sym-707965"></a>

## cv::MatStep::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 595 · prototype

```
const size_t & cv::MatStep::operator [](int i) const
```

[Разбор связанной реализации](symbols-0709.md#sym-708823)

<a id="sym-707966"></a>

## cv::MatStep::operator []

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 596 · prototype

```
size_t & cv::MatStep::operator [](int i)
```

[Разбор связанной реализации](symbols-0709.md#sym-708824)

<a id="sym-707967"></a>

## cv::MatStep::operator size_t

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 597 · prototype

```
cv::MatStep::operator size_t() const
```

[Разбор связанной реализации](symbols-0709.md#sym-708825)

<a id="sym-707968"></a>

## cv::MatStep::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 598 · prototype

```
MatStep & cv::MatStep::operator =(size_t s)
```

[Разбор связанной реализации](symbols-0709.md#sym-708826)

<a id="sym-707969"></a>

## cv::MatStep::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 603 · prototype

```
MatStep & cv::MatStep::operator =(const MatStep &)
```

Реализация для этой записи пока не установлена.

<a id="sym-707970"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 818 · prototype

```
cv::Mat::Mat(int rows,int cols,int type)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param rows Number of rows in a 2D array.
@param cols Number of columns in a 2D array.
@param type Array type. Use CV_8UC1, ..., CV_64FC4 to create 1-4 channel matrices, or
CV_8UC(n), ..., CV_64FC(n) to create multi-channel (up to CV_CN_MAX channels) matrices.
```

<a id="sym-707971"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 826 · prototype

```
cv::Mat::Mat(Size size,int type)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param size 2D array size: Size(cols, rows) . In the Size() constructor, the number of rows and the
number of columns go in the reverse order.
@param type Array type. Use CV_8UC1, ..., CV_64FC4 to create 1-4 channel matrices, or
CV_8UC(n), ..., CV_64FC(n) to create multi-channel (up to CV_CN_MAX channels) matrices.
```

<a id="sym-707972"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 837 · prototype

```
cv::Mat::Mat(int rows,int cols,int type,const Scalar & s)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param rows Number of rows in a 2D array.
@param cols Number of columns in a 2D array.
@param type Array type. Use CV_8UC1, ..., CV_64FC4 to create 1-4 channel matrices, or
CV_8UC(n), ..., CV_64FC(n) to create multi-channel (up to CV_CN_MAX channels) matrices.
@param s An optional value to initialize each matrix element with. To set all the matrix elements to
the particular value after the construction, use the assignment operator
Mat::operator=(const Scalar& value) .
```

<a id="sym-707973"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 848 · prototype

```
cv::Mat::Mat(Size size,int type,const Scalar & s)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param size 2D array size: Size(cols, rows) . In the Size() constructor, the number of rows and the
number of columns go in the reverse order.
@param type Array type. Use CV_8UC1, ..., CV_64FC4 to create 1-4 channel matrices, or
CV_8UC(n), ..., CV_64FC(n) to create multi-channel (up to CV_CN_MAX channels) matrices.
@param s An optional value to initialize each matrix element with. To set all the matrix elements to
the particular value after the construction, use the assignment operator
Mat::operator=(const Scalar& value) .
```

<a id="sym-707974"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 856 · prototype

```
cv::Mat::Mat(int ndims,const int * sizes,int type)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param ndims Array dimensionality.
@param sizes Array of integers specifying an n-dimensional array shape.
@param type Array type. Use CV_8UC1, ..., CV_64FC4 to create 1-4 channel matrices, or
CV_8UC(n), ..., CV_64FC(n) to create multi-channel (up to CV_CN_MAX channels) matrices.
```

<a id="sym-707975"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 863 · prototype

```
cv::Mat::Mat(const std::vector<int> & sizes,int type)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param sizes Array of integers specifying an n-dimensional array shape.
@param type Array type. Use CV_8UC1, ..., CV_64FC4 to create 1-4 channel matrices, or
CV_8UC(n), ..., CV_64FC(n) to create multi-channel (up to CV_CN_MAX channels) matrices.
```

<a id="sym-707976"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 874 · prototype

```
cv::Mat::Mat(int ndims,const int * sizes,int type,const Scalar & s)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param ndims Array dimensionality.
@param sizes Array of integers specifying an n-dimensional array shape.
@param type Array type. Use CV_8UC1, ..., CV_64FC4 to create 1-4 channel matrices, or
CV_8UC(n), ..., CV_64FC(n) to create multi-channel (up to CV_CN_MAX channels) matrices.
@param s An optional value to initialize each matrix element with. To set all the matrix elements to
the particular value after the construction, use the assignment operator
Mat::operator=(const Scalar& value) .
```

<a id="sym-707977"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 884 · prototype

```
cv::Mat::Mat(const std::vector<int> & sizes,int type,const Scalar & s)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param sizes Array of integers specifying an n-dimensional array shape.
@param type Array type. Use CV_8UC1, ..., CV_64FC4 to create 1-4 channel matrices, or
CV_8UC(n), ..., CV_64FC(n) to create multi-channel (up to CV_CN_MAX channels) matrices.
@param s An optional value to initialize each matrix element with. To set all the matrix elements to
the particular value after the construction, use the assignment operator
Mat::operator=(const Scalar& value) .
```

<a id="sym-707978"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 894 · prototype

```
cv::Mat::Mat(const Mat & m)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param m Array that (as a whole or partly) is assigned to the constructed matrix. No data is copied
by these constructors. Instead, the header pointing to m data or its sub-array is constructed and
associated with it. The reference counter, if any, is incremented. So, when you modify the matrix
formed using such a constructor, you also modify the corresponding elements of m . If you want to
have an independent copy of the sub-array, use Mat::clone() .
```

<a id="sym-707979"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 910 · prototype

```
cv::Mat::Mat(int rows,int cols,int type,void * data,size_t step=AUTO_STEP)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param rows Number of rows in a 2D array.
@param cols Number of columns in a 2D array.
@param type Array type. Use CV_8UC1, ..., CV_64FC4 to create 1-4 channel matrices, or
CV_8UC(n), ..., CV_64FC(n) to create multi-channel (up to CV_CN_MAX channels) matrices.
@param data Pointer to the user data. Matrix constructors that take data and step parameters do not
allocate matrix data. Instead, they just initialize the matrix header that points to the specified
data, which means that no data is copied. This operation is very efficient and can be used to
process external data using OpenCV functions. The external data is not automatically deallocated, so
you should take care of it.
@param step Number of bytes each matrix row occupies. The value should include the padding bytes at
the end of each row, if any. If the parameter is missing (set to AUTO_STEP ), no padding is assumed
and the actual step is calculated as cols*elemSize(). See Mat::elemSize.
```

<a id="sym-707980"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 926 · prototype

```
cv::Mat::Mat(Size size,int type,void * data,size_t step=AUTO_STEP)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param size 2D array size: Size(cols, rows) . In the Size() constructor, the number of rows and the
number of columns go in the reverse order.
@param type Array type. Use CV_8UC1, ..., CV_64FC4 to create 1-4 channel matrices, or
CV_8UC(n), ..., CV_64FC(n) to create multi-channel (up to CV_CN_MAX channels) matrices.
@param data Pointer to the user data. Matrix constructors that take data and step parameters do not
allocate matrix data. Instead, they just initialize the matrix header that points to the specified
data, which means that no data is copied. This operation is very efficient and can be used to
process external data using OpenCV functions. The external data is not automatically deallocated, so
you should take care of it.
@param step Number of bytes each matrix row occupies. The value should include the padding bytes at
the end of each row, if any. If the parameter is missing (set to AUTO_STEP ), no padding is assumed
and the actual step is calculated as cols*elemSize(). See Mat::elemSize.
```

<a id="sym-707981"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 941 · prototype

```
cv::Mat::Mat(int ndims,const int * sizes,int type,void * data,const size_t * steps=0)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param ndims Array dimensionality.
@param sizes Array of integers specifying an n-dimensional array shape.
@param type Array type. Use CV_8UC1, ..., CV_64FC4 to create 1-4 channel matrices, or
CV_8UC(n), ..., CV_64FC(n) to create multi-channel (up to CV_CN_MAX channels) matrices.
@param data Pointer to the user data. Matrix constructors that take data and step parameters do not
allocate matrix data. Instead, they just initialize the matrix header that points to the specified
data, which means that no data is copied. This operation is very efficient and can be used to
process external data using OpenCV functions. The external data is not automatically deallocated, so
you should take care of it.
@param steps Array of ndims-1 steps in case of a multi-dimensional array (the last step is always
set to the element size). If not specified, the matrix is assumed to be continuous.
```

<a id="sym-707982"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 955 · prototype

```
cv::Mat::Mat(const std::vector<int> & sizes,int type,void * data,const size_t * steps=0)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param sizes Array of integers specifying an n-dimensional array shape.
@param type Array type. Use CV_8UC1, ..., CV_64FC4 to create 1-4 channel matrices, or
CV_8UC(n), ..., CV_64FC(n) to create multi-channel (up to CV_CN_MAX channels) matrices.
@param data Pointer to the user data. Matrix constructors that take data and step parameters do not
allocate matrix data. Instead, they just initialize the matrix header that points to the specified
data, which means that no data is copied. This operation is very efficient and can be used to
process external data using OpenCV functions. The external data is not automatically deallocated, so
you should take care of it.
@param steps Array of ndims-1 steps in case of a multi-dimensional array (the last step is always
set to the element size). If not specified, the matrix is assumed to be continuous.
```

<a id="sym-707983"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 967 · prototype

```
cv::Mat::Mat(const Mat & m,const Range & rowRange,const Range & colRange=Range::all ())
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param m Array that (as a whole or partly) is assigned to the constructed matrix. No data is copied
by these constructors. Instead, the header pointing to m data or its sub-array is constructed and
associated with it. The reference counter, if any, is incremented. So, when you modify the matrix
formed using such a constructor, you also modify the corresponding elements of m . If you want to
have an independent copy of the sub-array, use Mat::clone() .
@param rowRange Range of the m rows to take. As usual, the range start is inclusive and the range
end is exclusive. Use Range::all() to take all the rows.
@param colRange Range of the m columns to take. Use Range::all() to take all the columns.
```

<a id="sym-707984"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 977 · prototype

```
cv::Mat::Mat(const Mat & m,const Rect & roi)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param m Array that (as a whole or partly) is assigned to the constructed matrix. No data is copied
by these constructors. Instead, the header pointing to m data or its sub-array is constructed and
associated with it. The reference counter, if any, is incremented. So, when you modify the matrix
formed using such a constructor, you also modify the corresponding elements of m . If you want to
have an independent copy of the sub-array, use Mat::clone() .
@param roi Region of interest.
```

<a id="sym-707985"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 987 · prototype

```
cv::Mat::Mat(const Mat & m,const Range * ranges)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param m Array that (as a whole or partly) is assigned to the constructed matrix. No data is copied
by these constructors. Instead, the header pointing to m data or its sub-array is constructed and
associated with it. The reference counter, if any, is incremented. So, when you modify the matrix
formed using such a constructor, you also modify the corresponding elements of m . If you want to
have an independent copy of the sub-array, use Mat::clone() .
@param ranges Array of selected ranges of m along each dimensionality.
```

<a id="sym-707986"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 997 · prototype

```
cv::Mat::Mat(const Mat & m,const std::vector<Range> & ranges)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param m Array that (as a whole or partly) is assigned to the constructed matrix. No data is copied
by these constructors. Instead, the header pointing to m data or its sub-array is constructed and
associated with it. The reference counter, if any, is incremented. So, when you modify the matrix
formed using such a constructor, you also modify the corresponding elements of m . If you want to
have an independent copy of the sub-array, use Mat::clone() .
@param ranges Array of selected ranges of m along each dimensionality.
```

<a id="sym-707987"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1015 · prototype

```
cv::Mat::Mat(const std::vector<_Tp> & vec,bool copyData=false)
```

Употребления имени в той же области · [строка 597](symbols-0709.md#sym-708747) · [строка 603](symbols-0709.md#sym-708748) · [строка 609](symbols-0709.md#sym-708749) · [строка 615](symbols-0709.md#sym-708750)

Комментарий исходника

```
@overload
@param vec STL vector whose elements form the matrix. The matrix has a single column and the number
of rows equal to the number of vector elements. Type of the matrix matches the type of vector
elements. The constructor can handle arbitrary types, for which there is a properly declared
DataType . This means that the vector elements must be primitive numbers or uni-type numerical
tuples of numbers. Mixed-type structures are not supported. The corresponding constructor is
explicit. Since STL vectors are not automatically converted to Mat instances, you should write
Mat(vec) explicitly. Unless you copy the data into the matrix ( copyData=true ), no new elements
will be added to the vector because it can potentially yield vector data reallocation, and, thus,
the matrix data pointer will be invalid.
@param copyData Flag to specify whether the underlying data of the STL vector should be copied
to (true) or shared with (false) the newly constructed matrix. When the data is copied, the
allocated buffer is managed using Mat reference counting mechanism. While the data is shared,
the reference counter is NULL, and you should not deallocate the data until the matrix is not
destructed.
```

<a id="sym-707988"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1020 · prototype

```
cv::Mat::Mat(const std::initializer_list<_Tp> list)
```

[Разбор связанной реализации](symbols-0709.md#sym-708739)

Комментарий исходника

```
@overload
```

<a id="sym-707989"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1024 · prototype

```
cv::Mat::Mat(const std::initializer_list<int> sizes,const std::initializer_list<_Tp> list)
```

[Разбор связанной реализации](symbols-0709.md#sym-708740)

Комментарий исходника

```
@overload
```

<a id="sym-707990"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1028 · prototype

```
cv::Mat::Mat(const std::array<_Tp,_Nm> & arr,bool copyData=false)
```

[Разбор связанной реализации](symbols-0709.md#sym-708741)

Комментарий исходника

```
@overload
```

<a id="sym-707991"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1032 · prototype

```
cv::Mat::Mat(const Vec<_Tp,n> & vec,bool copyData=true)
```

[Разбор связанной реализации](symbols-0709.md#sym-708742)

Комментарий исходника

```
@overload
```

<a id="sym-707992"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1036 · prototype

```
cv::Mat::Mat(const Matx<_Tp,m,n> & mtx,bool copyData=true)
```

[Разбор связанной реализации](symbols-0709.md#sym-708743)

Комментарий исходника

```
@overload
```

<a id="sym-707993"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1040 · prototype

```
cv::Mat::Mat(const Point_<_Tp> & pt,bool copyData=true)
```

[Разбор связанной реализации](symbols-0709.md#sym-708744)

Комментарий исходника

```
@overload
```

<a id="sym-707994"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1044 · prototype

```
cv::Mat::Mat(const Point3_<_Tp> & pt,bool copyData=true)
```

[Разбор связанной реализации](symbols-0709.md#sym-708745)

Комментарий исходника

```
@overload
```

<a id="sym-707995"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1048 · prototype

```
cv::Mat::Mat(const MatCommaInitializer_<_Tp> & commaInitializer)
```

[Разбор связанной реализации](symbols-0709.md#sym-708746)

Комментарий исходника

```
@overload
```

<a id="sym-707996"></a>

## cv::Mat::Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1051 · prototype

```
cv::Mat::Mat(const cuda::GpuMat & m)
```

[Разбор связанной реализации](symbols-0704.md#sym-703509)

Комментарий исходника

```
! download data from GpuMat
```

<a id="sym-707997"></a>

## cv::Mat::~Mat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1054 · prototype

```
cv::Mat::~Mat()
```

Комментарий исходника

```
! destructor - calls release()
```

<a id="sym-707998"></a>

## cv::Mat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1064 · prototype

```
Mat & cv::Mat::operator =(const Mat & m)
```

Комментарий исходника

```
@brief assignment operators

These are available assignment operators. Since they all are very different, make sure to read the
operator parameters description.
@param m Assigned, right-hand-side matrix. Matrix assignment is an O(1) operation. This means that
no data is copied but the data is shared and the reference counter, if any, is incremented. Before
assigning new data, the old data is de-referenced via Mat::release .
```

<a id="sym-707999"></a>

## cv::Mat::operator =

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1073 · prototype

```
Mat & cv::Mat::operator =(const MatExpr & expr)
```

[Разбор связанной реализации](symbols-0710.md#sym-709069)

Комментарий исходника

```
@overload
@param expr Assigned matrix expression object. As opposite to the first form of the assignment
operation, the second form can reuse already allocated matrix if it has the right size and type to
fit the matrix expression result. It is automatically handled by the real function that the matrix
expressions is expanded to. For example, C=A+B is expanded to add(A, B, C), and add takes care of
automatic C reallocation.
```

<a id="sym-708000"></a>

## cv::Mat::getUMat

Plugins/Runtime/OpenCV/Source/ThirdParty/OpenCV/include/opencv2/core/mat.hpp, строка 1076 · prototype

```
UMat cv::Mat::getUMat(AccessFlag accessFlags,UMatUsageFlags usageFlags=USAGE_DEFAULT) const
```

Комментарий исходника

```
! retrieve UMat from Mat
```

