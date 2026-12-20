# Записи 2064001–2065000

[По модулям](README.md) · [Предыдущий том](symbols-2064.md) · [Следующий том](symbols-2066.md)

<a id="sym-2064001"></a>

## XMVector2Less

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6027 · function

```
XMFINLINE BOOL XMVector2Less(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 6027–6041

```
6033 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6034   Возвращает (((V1.vector4_f32[0] < V2.vector4_f32[0]) && (V1.vector4_f32[1] < V2.vector4_f32[1])) != 0)
6035   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6036     Объявляет — XMVECTOR vTemp = _mm_cmplt_ps(V1,V2);
6037     Возвращает (((_mm_movemask_ps(vTemp)&3)==3) != 0)
6038     Ветка препроцессора — #else // _XM_VMX128_INTRINSICS_
6039       Возвращает XMComparisonAllTrue(XMVector2GreaterR(V2, V1))
```

<a id="sym-2064002"></a>

## XMVector2LessOrEqual

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6045 · function

```
XMFINLINE BOOL XMVector2LessOrEqual(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 6045–6059

```
6051 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6052   Возвращает (((V1.vector4_f32[0] <= V2.vector4_f32[0]) && (V1.vector4_f32[1] <= V2.vector4_f32[1])) != 0)
6053   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6054     Объявляет — XMVECTOR vTemp = _mm_cmple_ps(V1,V2);
6055     Возвращает (((_mm_movemask_ps(vTemp)&3)==3) != 0)
6056     Ветка препроцессора — #else // _XM_VMX128_INTRINSICS_
6057       Возвращает XMComparisonAllTrue(XMVector2GreaterOrEqualR(V2, V1))
```

<a id="sym-2064003"></a>

## XMVector2InBounds

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6063 · function

```
XMFINLINE BOOL XMVector2InBounds(FXMVECTOR V,FXMVECTOR Bounds)
```

AST · строки 6063–6086

```
6069 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6070   Возвращает (((V.vector4_f32[0] <= Bounds.vector4_f32[0] && V.vector4_f32[0] >= -Bounds.vector4_f32[0]) && (V.vector4_f32[1] <= Bounds.vector4_f32[1] && V.vector4_f32[1] >= -Bounds.vector4_f32[1])) != 0)
6072   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6074     Объявляет — XMVECTOR vTemp1 = _mm_cmple_ps(V,Bounds);
6076     Объявляет — XMVECTOR vTemp2 = _mm_mul_ps(Bounds,g_XMNegativeOne);
6078     Записывает в vTemp2 значение _mm_cmple_ps(vTemp2,V)
6080     Записывает в vTemp1 значение _mm_and_ps(vTemp1,vTemp2)
6082     Возвращает (((_mm_movemask_ps(vTemp1)&0x3)==0x3) != 0)
6083     Ветка препроцессора — #else // _XM_VMX128_INTRINSICS_
6084       Возвращает XMComparisonAllInBounds(XMVector2InBoundsR(V, Bounds))
```

<a id="sym-2064004"></a>

## XMVector2InBoundsR

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6090 · function

```
XMFINLINE UINT XMVector2InBoundsR(FXMVECTOR V,FXMVECTOR Bounds)
```

AST · строки 6090–6118

```
6096 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6097   Объявляет — UINT CR = 0;
6098   Если ((V.vector4_f32[0] <= Bounds.vector4_f32[0] && V.vector4_f32[0] >= -Bounds.vector4_f32[0]) && (V.vector4_f32[1] <= Bounds.vector4_f32[1] && V.vector4_f32[1] >= -Bounds.vector4_f32[1]))
6101     Записывает в CR значение XM_CRMASK_CR6BOUNDS
6103   Возвращает CR
6105   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6107     Объявляет — XMVECTOR vTemp1 = _mm_cmple_ps(V,Bounds);
6109     Объявляет — XMVECTOR vTemp2 = _mm_mul_ps(Bounds,g_XMNegativeOne);
6111     Записывает в vTemp2 значение _mm_cmple_ps(vTemp2,V)
6113     Записывает в vTemp1 значение _mm_and_ps(vTemp1,vTemp2)
6115     Возвращает ((_mm_movemask_ps(vTemp1)&0x3)==0x3) ? XM_CRMASK_CR6BOUNDS : 0
6116     Ветка препроцессора — #else
```

<a id="sym-2064005"></a>

## XMVector2IsNaN

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6122 · function

```
XMFINLINE BOOL XMVector2IsNaN(FXMVECTOR V)
```

AST · строки 6122–6145

```
6127 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6128   Возвращает (XMISNAN(V.vector4_f32[0]) || XMISNAN(V.vector4_f32[1]))
6130   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6132     Объявляет — __m128i vTempInf = _mm_and_si128(reinterpret_cast<const __m128i *>(&V)[0],g_XMInfinity);
6134     Объявляет — __m128i vTempNan = _mm_and_si128(reinterpret_cast<const __m128i *>(&V)[0],g_XMQNaNTest);
6136     Записывает в vTempInf значение _mm_cmpeq_epi32(vTempInf,g_XMInfinity)
6138     Записывает в vTempNan значение _mm_cmpeq_epi32(vTempNan,g_XMZero)
6140     Записывает в vTempNan значение _mm_andnot_si128(vTempNan,vTempInf)
6142     Возвращает ((_mm_movemask_ps(reinterpret_cast<const __m128 *>(&vTempNan)[0])&3) != 0)
6143     Ветка препроцессора — #else
```

<a id="sym-2064006"></a>

## XMVector2IsInfinite

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6149 · function

```
XMFINLINE BOOL XMVector2IsInfinite(FXMVECTOR V)
```

AST · строки 6149–6167

```
6154 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6156   Возвращает (XMISINF(V.vector4_f32[0]) || XMISINF(V.vector4_f32[1]))
6158   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6160     Объявляет — __m128 vTemp = _mm_and_ps(V,g_XMAbsMask);
6162     Записывает в vTemp значение _mm_cmpeq_ps(vTemp,g_XMInfinity)
6164     Возвращает ((_mm_movemask_ps(vTemp)&3) != 0)
6165     Ветка препроцессора — #else
```

<a id="sym-2064007"></a>

## XMVector2Dot

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6175 · function

```
XMFINLINE XMVECTOR XMVector2Dot(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 6175–6203

```
6181 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6183   Объявляет — XMVECTOR Result;
6185   Записывает в Result.vector4_f32[0] значение Result.vector4_f32[1] = Result.vector4_f32[2] = Result.vector4_f32[3] = V1.vector4_f32[0] * V2.vector4_f32[0] + V1.vector4_f32[1] * V2.vector4_f32[1]
6190   Возвращает Result
6192   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6194     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V1,V2);
6196     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,1,1,1));
6198     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
6199     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(0,0,0,0))
6200     Возвращает vLengthSq
6201     Ветка препроцессора — #else
```

<a id="sym-2064008"></a>

## XMVector2Cross

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6207 · function

```
XMFINLINE XMVECTOR XMVector2Cross(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 6207–6236

```
6213 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6214   Объявляет — FLOAT fCross = (V1.vector4_f32[0] * V2.vector4_f32[1]) - (V1.vector4_f32[1] * V2.vector4_f32[0]);
6215   Объявляет — XMVECTOR vResult = { fCross, fCross, fCross, fCross };
6221   Возвращает vResult
6222   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6224     Объявляет — XMVECTOR vResult = _mm_shuffle_ps(V2,V2,_MM_SHUFFLE(0,1,0,1));
6226     Записывает в vResult значение _mm_mul_ps(vResult,V1)
6228     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vResult,vResult,_MM_SHUFFLE(1,1,1,1));
6230     Записывает в vResult значение _mm_sub_ss(vResult,vTemp)
6232     Записывает в vResult значение _mm_shuffle_ps(vResult,vResult,_MM_SHUFFLE(0,0,0,0))
6233     Возвращает vResult
6234     Ветка препроцессора — #else
```

<a id="sym-2064009"></a>

## XMVector2LengthSq

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6240 · function

```
XMFINLINE XMVECTOR XMVector2LengthSq(FXMVECTOR V)
```

AST · строки 6240–6259

```
6245 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6246   Возвращает XMVector2Dot(V, V)
6247   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6249     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
6251     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,1,1,1));
6253     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
6254     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(0,0,0,0))
6255     Возвращает vLengthSq
6256     Ветка препроцессора — #else
6257       Возвращает XMVector2Dot(V, V)
```

<a id="sym-2064010"></a>

## XMVector2ReciprocalLengthEst

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6263 · function

```
XMFINLINE XMVECTOR XMVector2ReciprocalLengthEst(FXMVECTOR V)
```

AST · строки 6263–6289

```
6268 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6270   Объявляет — XMVECTOR Result;
6272   Записывает в Result значение XMVector2LengthSq(V)
6273   Записывает в Result значение XMVectorReciprocalSqrtEst(Result)
6275   Возвращает Result
6277   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6279     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
6281     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,1,1,1));
6283     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
6284     Записывает в vLengthSq значение _mm_rsqrt_ss(vLengthSq)
6285     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(0,0,0,0))
6286     Возвращает vLengthSq
6287     Ветка препроцессора — #else
```

<a id="sym-2064011"></a>

## XMVector2ReciprocalLength

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6293 · function

```
XMFINLINE XMVECTOR XMVector2ReciprocalLength(FXMVECTOR V)
```

AST · строки 6293–6320

```
6298 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6300   Объявляет — XMVECTOR Result;
6302   Записывает в Result значение XMVector2LengthSq(V)
6303   Записывает в Result значение XMVectorReciprocalSqrt(Result)
6305   Возвращает Result
6307   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6309     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
6311     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,1,1,1));
6313     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
6314     Записывает в vLengthSq значение _mm_sqrt_ss(vLengthSq)
6315     Записывает в vLengthSq значение _mm_div_ss(g_XMOne,vLengthSq)
6316     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(0,0,0,0))
6317     Возвращает vLengthSq
6318     Ветка препроцессора — #else
```

<a id="sym-2064012"></a>

## XMVector2LengthEst

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6324 · function

```
XMFINLINE XMVECTOR XMVector2LengthEst(FXMVECTOR V)
```

AST · строки 6324–6346

```
6329 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6330   Объявляет — XMVECTOR Result;
6331   Записывает в Result значение XMVector2LengthSq(V)
6332   Записывает в Result значение XMVectorSqrtEst(Result)
6333   Возвращает Result
6334   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6336     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
6338     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,1,1,1));
6340     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
6341     Записывает в vLengthSq значение _mm_sqrt_ss(vLengthSq)
6342     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(0,0,0,0))
6343     Возвращает vLengthSq
6344     Ветка препроцессора — #else
```

<a id="sym-2064013"></a>

## XMVector2Length

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6350 · function

```
XMFINLINE XMVECTOR XMVector2Length(FXMVECTOR V)
```

AST · строки 6350–6374

```
6355 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6357   Объявляет — XMVECTOR Result;
6358   Записывает в Result значение XMVector2LengthSq(V)
6359   Записывает в Result значение XMVectorSqrt(Result)
6360   Возвращает Result
6362   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6364     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
6366     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,1,1,1));
6368     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
6369     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(0,0,0,0))
6370     Записывает в vLengthSq значение _mm_sqrt_ps(vLengthSq)
6371     Возвращает vLengthSq
6372     Ветка препроцессора — #else
```

<a id="sym-2064014"></a>

## XMVector2NormalizeEst

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6380 · function

```
XMFINLINE XMVECTOR XMVector2NormalizeEst(FXMVECTOR V)
```

AST · строки 6380–6405

```
6385 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6387   Объявляет — XMVECTOR Result;
6388   Записывает в Result значение XMVector2ReciprocalLength(V)
6389   Записывает в Result значение XMVectorMultiply(V, Result)
6390   Возвращает Result
6392   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6394     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
6396     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,1,1,1));
6398     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
6399     Записывает в vLengthSq значение _mm_rsqrt_ss(vLengthSq)
6400     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(0,0,0,0))
6401     Записывает в vLengthSq значение _mm_mul_ps(vLengthSq,V)
6402     Возвращает vLengthSq
6403     Ветка препроцессора — #else
```

<a id="sym-2064015"></a>

## XMVector2Normalize

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6409 · function

```
XMFINLINE XMVECTOR XMVector2Normalize(FXMVECTOR V)
```

AST · строки 6409–6458

```
6414 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6415   Объявляет — FLOAT fLength;
6416   Объявляет — XMVECTOR vResult;
6418   Записывает в vResult значение XMVector2Length( V )
6419   Записывает в fLength значение vResult.vector4_f32[0]
6422   Если (fLength > 0)
6423     Записывает в fLength значение 1.0f/fLength
6426   Записывает в vResult.vector4_f32[0] значение V.vector4_f32[0]*fLength
6427   Записывает в vResult.vector4_f32[1] значение V.vector4_f32[1]*fLength
6428   Записывает в vResult.vector4_f32[2] значение V.vector4_f32[2]*fLength
6429   Записывает в vResult.vector4_f32[3] значение V.vector4_f32[3]*fLength
6430   Возвращает vResult
6432   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6434     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
6435     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,1,1,1));
6436     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
6437     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(0,0,0,0))
6439     Объявляет — XMVECTOR vResult = _mm_sqrt_ps(vLengthSq);
6441     Объявляет — XMVECTOR vZeroMask = _mm_setzero_ps();
6443     Записывает в vZeroMask значение _mm_cmpneq_ps(vZeroMask,vResult)
6446     Записывает в vLengthSq значение _mm_cmpneq_ps(vLengthSq,g_XMInfinity)
6448     Записывает в vResult значение _mm_div_ps(V,vResult)
6450     Записывает в vResult значение _mm_and_ps(vResult,vZeroMask)
6452     Объявляет — XMVECTOR vTemp1 = _mm_andnot_ps(vLengthSq,g_XMQNaN);
6453     Объявляет — XMVECTOR vTemp2 = _mm_and_ps(vResult,vLengthSq);
6454     Записывает в vResult значение _mm_or_ps(vTemp1,vTemp2)
6455     Возвращает vResult
6456     Ветка препроцессора — #else
```

<a id="sym-2064016"></a>

## XMVector2ClampLength

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6462 · function

```
XMFINLINE XMVECTOR XMVector2ClampLength(FXMVECTOR V,FLOAT LengthMin,FLOAT LengthMax)
```

AST · строки 6462–6485

```
6469 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6471   Объявляет — XMVECTOR ClampMax;
6472   Объявляет — XMVECTOR ClampMin;
6474   Записывает в ClampMax значение XMVectorReplicate(LengthMax)
6475   Записывает в ClampMin значение XMVectorReplicate(LengthMin)
6477   Возвращает XMVector2ClampLengthV(V, ClampMin, ClampMax)
6479   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6480     Объявляет — XMVECTOR ClampMax = _mm_set_ps1(LengthMax);
6481     Объявляет — XMVECTOR ClampMin = _mm_set_ps1(LengthMin);
6482     Возвращает XMVector2ClampLengthV(V, ClampMin, ClampMax)
6483     Ветка препроцессора — #elif defined(XM_NO_MISALIGNED_VECTOR_ACCESS)
```

<a id="sym-2064017"></a>

## XMVector2ClampLengthV

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6489 · function

```
XMFINLINE XMVECTOR XMVector2ClampLengthV(FXMVECTOR V,FXMVECTOR LengthMin,FXMVECTOR LengthMax)
```

AST · строки 6489–6588

```
6496 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6498   Объявляет — XMVECTOR ClampLength;
6499   Объявляет — XMVECTOR LengthSq;
6500   Объявляет — XMVECTOR RcpLength;
6501   Объявляет — XMVECTOR Length;
6502   Объявляет — XMVECTOR Normal;
6503   Объявляет — XMVECTOR Zero;
6504   Объявляет — XMVECTOR InfiniteLength;
6505   Объявляет — XMVECTOR ZeroLength;
6506   Объявляет — XMVECTOR Select;
6507   Объявляет — XMVECTOR ControlMax;
6508   Объявляет — XMVECTOR ControlMin;
6509   Объявляет — XMVECTOR Control;
6510   Объявляет — XMVECTOR Result;
6512   Вызывает XMASSERT((LengthMin.vector4_f32[1] == LengthMin.vector4_f32[0]))
6513   Вызывает XMASSERT((LengthMax.vector4_f32[1] == LengthMax.vector4_f32[0]))
6514   Вызывает XMASSERT(XMVector2GreaterOrEqual(LengthMin, XMVectorZero()))
6515   Вызывает XMASSERT(XMVector2GreaterOrEqual(LengthMax, XMVectorZero()))
6516   Вызывает XMASSERT(XMVector2GreaterOrEqual(LengthMax, LengthMin))
6518   Записывает в LengthSq значение XMVector2LengthSq(V)
6520   Записывает в Zero значение XMVectorZero()
6522   Записывает в RcpLength значение XMVectorReciprocalSqrt(LengthSq)
6524   Записывает в InfiniteLength значение XMVectorEqualInt(LengthSq, g_XMInfinity.v)
6525   Записывает в ZeroLength значение XMVectorEqual(LengthSq, Zero)
6527   Записывает в Length значение XMVectorMultiply(LengthSq, RcpLength)
6529   Записывает в Normal значение XMVectorMultiply(V, RcpLength)
6531   Записывает в Select значение XMVectorEqualInt(InfiniteLength, ZeroLength)
6532   Записывает в Length значение XMVectorSelect(LengthSq, Length, Select)
6533   Записывает в Normal значение XMVectorSelect(LengthSq, Normal, Select)
6535   Записывает в ControlMax значение XMVectorGreater(Length, LengthMax)
6536   Записывает в ControlMin значение XMVectorLess(Length, LengthMin)
6538   Записывает в ClampLength значение XMVectorSelect(Length, LengthMax, ControlMax)
6539   Записывает в ClampLength значение XMVectorSelect(ClampLength, LengthMin, ControlMin)
6541   Записывает в Result значение XMVectorMultiply(Normal, ClampLength)
6544   Записывает в Control значение XMVectorEqualInt(ControlMax, ControlMin)
6545   Записывает в Result значение XMVectorSelect(Result, V, Control)
6547   Возвращает Result
6549   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6550     Объявляет — XMVECTOR ClampLength;
6551     Объявляет — XMVECTOR LengthSq;
6552     Объявляет — XMVECTOR RcpLength;
6553     Объявляет — XMVECTOR Length;
6554     Объявляет — XMVECTOR Normal;
6555     Объявляет — XMVECTOR InfiniteLength;
6556     Объявляет — XMVECTOR ZeroLength;
6557     Объявляет — XMVECTOR Select;
6558     Объявляет — XMVECTOR ControlMax;
6559     Объявляет — XMVECTOR ControlMin;
6560     Объявляет — XMVECTOR Control;
6561     Объявляет — XMVECTOR Result;
6563     Вызывает XMASSERT((XMVectorGetY(LengthMin) == XMVectorGetX(LengthMin)))
6564     Вызывает XMASSERT((XMVectorGetY(LengthMax) == XMVectorGetX(LengthMax)))
6565     Вызывает XMASSERT(XMVector2GreaterOrEqual(LengthMin, g_XMZero))
6566     Вызывает XMASSERT(XMVector2GreaterOrEqual(LengthMax, g_XMZero))
6567     Вызывает XMASSERT(XMVector2GreaterOrEqual(LengthMax, LengthMin))
6568     Записывает в LengthSq значение XMVector2LengthSq(V)
6569     Записывает в RcpLength значение XMVectorReciprocalSqrt(LengthSq)
6570     Записывает в InfiniteLength значение XMVectorEqualInt(LengthSq, g_XMInfinity)
6571     Записывает в ZeroLength значение XMVectorEqual(LengthSq, g_XMZero)
6572     Записывает в Length значение _mm_mul_ps(LengthSq, RcpLength)
6573     Записывает в Normal значение _mm_mul_ps(V, RcpLength)
6574     Записывает в Select значение XMVectorEqualInt(InfiniteLength, ZeroLength)
6575     Записывает в Length значение XMVectorSelect(LengthSq, Length, Select)
6576     Записывает в Normal значение XMVectorSelect(LengthSq, Normal, Select)
6577     Записывает в ControlMax значение XMVectorGreater(Length, LengthMax)
6578     Записывает в ControlMin значение XMVectorLess(Length, LengthMin)
6579     Записывает в ClampLength значение XMVectorSelect(Length, LengthMax, ControlMax)
6580     Записывает в ClampLength значение XMVectorSelect(ClampLength, LengthMin, ControlMin)
6581     Записывает в Result значение _mm_mul_ps(Normal, ClampLength)
6583     Записывает в Control значение XMVectorEqualInt(ControlMax, ControlMin)
6584     Записывает в Result значение XMVectorSelect(Result, V, Control)
6585     Возвращает Result
6586     Ветка препроцессора — #else
```

<a id="sym-2064018"></a>

## XMVector2Reflect

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6592 · function

```
XMFINLINE XMVECTOR XMVector2Reflect(FXMVECTOR Incident,FXMVECTOR Normal)
```

AST · строки 6592–6618

```
6598 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6600   Объявляет — XMVECTOR Result;
6603   Записывает в Result значение XMVector2Dot(Incident, Normal)
6604   Записывает в Result значение XMVectorAdd(Result, Result)
6605   Записывает в Result значение XMVectorNegativeMultiplySubtract(Result, Normal, Incident)
6607   Возвращает Result
6609   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6611     Объявляет — XMVECTOR Result = XMVector2Dot(Incident,Normal);
6612     Записывает в Result значение _mm_add_ps(Result, Result)
6613     Записывает в Result значение _mm_mul_ps(Result, Normal)
6614     Записывает в Result значение _mm_sub_ps(Incident,Result)
6615     Возвращает Result
6616     Ветка препроцессора — #else
```

<a id="sym-2064019"></a>

## XMVector2Refract

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6622 · function

```
XMFINLINE XMVECTOR XMVector2Refract(FXMVECTOR Incident,FXMVECTOR Normal,FLOAT RefractionIndex)
```

AST · строки 6622–6639

```
6629 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6630   Объявляет — XMVECTOR Index;
6631   Записывает в Index значение XMVectorReplicate(RefractionIndex)
6632   Возвращает XMVector2RefractV(Incident, Normal, Index)
6634   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6635     Объявляет — XMVECTOR Index = _mm_set_ps1(RefractionIndex);
6636     Возвращает XMVector2RefractV(Incident,Normal,Index)
6637     Ветка препроцессора — #elif defined(XM_NO_MISALIGNED_VECTOR_ACCESS)
```

<a id="sym-2064020"></a>

## XMVector2RefractV

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6644 · function

```
XMFINLINE XMVECTOR XMVector2RefractV(FXMVECTOR Incident,FXMVECTOR Normal,FXMVECTOR RefractionIndex)
```

AST · строки 6644–6705

```
6651 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6652   Объявляет — float IDotN;
6653   Объявляет — float RX,RY;
6654   Объявляет — XMVECTOR vResult;
6657   Записывает в IDotN значение (Incident.vector4_f32[0]*Normal.vector4_f32[0])+(Incident.vector4_f32[1]*Normal.vector4_f32[1])
6659   Записывает в RY значение 1.0f-(IDotN*IDotN)
6660   Записывает в RX значение 1.0f-(RY*RefractionIndex.vector4_f32[0]*RefractionIndex.vector4_f32[0])
6661   Записывает в RY значение 1.0f-(RY*RefractionIndex.vector4_f32[1]*RefractionIndex.vector4_f32[1])
6662   Если (RX>=0.0f)
6663     Записывает в RX значение (RefractionIndex.vector4_f32[0]*Incident.vector4_f32[0])-(Normal.vector4_f32[0]*((RefractionIndex.vector4_f32[0]*IDotN)+sqrtf(RX)))
6664   Иначе
6665     Записывает в RX значение 0.0f
6667   Если (RY>=0.0f)
6668     Записывает в RY значение (RefractionIndex.vector4_f32[1]*Incident.vector4_f32[1])-(Normal.vector4_f32[1]*((RefractionIndex.vector4_f32[1]*IDotN)+sqrtf(RY)))
6669   Иначе
6670     Записывает в RY значение 0.0f
6672   Записывает в vResult.vector4_f32[0] значение RX
6673   Записывает в vResult.vector4_f32[1] значение RY
6674   Записывает в vResult.vector4_f32[2] значение 0.0f
6675   Записывает в vResult.vector4_f32[3] значение 0.0f
6676   Возвращает vResult
6677   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6681     Объявляет — XMVECTOR IDotN = _mm_mul_ps(Incident,Normal);
6682     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(IDotN,IDotN,_MM_SHUFFLE(1,1,1,1));
6683     Записывает в IDotN значение _mm_add_ss(IDotN,vTemp)
6684     Записывает в IDotN значение _mm_shuffle_ps(IDotN,IDotN,_MM_SHUFFLE(0,0,0,0))
6686     Записывает в vTemp значение _mm_mul_ps(IDotN,IDotN)
6687     Записывает в vTemp значение _mm_sub_ps(g_XMOne,vTemp)
6688     Записывает в vTemp значение _mm_mul_ps(vTemp,RefractionIndex)
6689     Записывает в vTemp значение _mm_mul_ps(vTemp,RefractionIndex)
6690     Записывает в vTemp значение _mm_sub_ps(g_XMOne,vTemp)
6692     Объявляет — XMVECTOR vMask = _mm_cmpgt_ps(vTemp,g_XMZero);
6694     Записывает в vTemp значение _mm_sqrt_ps(vTemp)
6695     Объявляет — XMVECTOR vResult = _mm_mul_ps(RefractionIndex,IDotN);
6696     Записывает в vTemp значение _mm_add_ps(vTemp,vResult)
6698     Записывает в vResult значение _mm_mul_ps(RefractionIndex,Incident)
6699     Записывает в vTemp значение _mm_mul_ps(vTemp,Normal)
6700     Записывает в vResult значение _mm_sub_ps(vResult,vTemp)
6701     Записывает в vResult значение _mm_and_ps(vResult,vMask)
6702     Возвращает vResult
6703     Ветка препроцессора — #else
```

<a id="sym-2064021"></a>

## XMVector2Orthogonal

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6709 · function

```
XMFINLINE XMVECTOR XMVector2Orthogonal(FXMVECTOR V)
```

AST · строки 6709–6729

```
6714 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6716   Объявляет — XMVECTOR Result;
6718   Записывает в Result.vector4_f32[0] значение -V.vector4_f32[1]
6719   Записывает в Result.vector4_f32[1] значение V.vector4_f32[0]
6721   Возвращает Result
6723   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6724     Объявляет — XMVECTOR vResult = _mm_shuffle_ps(V,V,_MM_SHUFFLE(3,2,0,1));
6725     Записывает в vResult значение _mm_mul_ps(vResult,g_XMNegateX)
6726     Возвращает vResult
6727     Ветка препроцессора — #else
```

<a id="sym-2064022"></a>

## XMVector2AngleBetweenNormalsEst

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6733 · function

```
XMFINLINE XMVECTOR XMVector2AngleBetweenNormalsEst(FXMVECTOR N1,FXMVECTOR N2)
```

AST · строки 6733–6762

```
6739 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6741   Объявляет — XMVECTOR NegativeOne;
6742   Объявляет — XMVECTOR One;
6743   Объявляет — XMVECTOR Result;
6745   Записывает в Result значение XMVector2Dot(N1, N2)
6746   Записывает в NegativeOne значение XMVectorSplatConstant(-1, 0)
6747   Записывает в One значение XMVectorSplatOne()
6748   Записывает в Result значение XMVectorClamp(Result, NegativeOne, One)
6749   Записывает в Result значение XMVectorACosEst(Result)
6751   Возвращает Result
6753   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6754     Объявляет — XMVECTOR vResult = XMVector2Dot(N1,N2);
6756     Записывает в vResult значение _mm_max_ps(vResult,g_XMNegativeOne)
6757     Записывает в vResult значение _mm_min_ps(vResult,g_XMOne)
6757     Операция — ;
6758     Записывает в vResult значение XMVectorACosEst(vResult)
6759     Возвращает vResult
6760     Ветка препроцессора — #else
```

<a id="sym-2064023"></a>

## XMVector2AngleBetweenNormals

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6766 · function

```
XMFINLINE XMVECTOR XMVector2AngleBetweenNormals(FXMVECTOR N1,FXMVECTOR N2)
```

AST · строки 6766–6795

```
6772 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6774   Объявляет — XMVECTOR NegativeOne;
6775   Объявляет — XMVECTOR One;
6776   Объявляет — XMVECTOR Result;
6778   Записывает в Result значение XMVector2Dot(N1, N2)
6779   Записывает в NegativeOne значение XMVectorSplatConstant(-1, 0)
6780   Записывает в One значение XMVectorSplatOne()
6781   Записывает в Result значение XMVectorClamp(Result, NegativeOne, One)
6782   Записывает в Result значение XMVectorACos(Result)
6784   Возвращает Result
6786   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6787     Объявляет — XMVECTOR vResult = XMVector2Dot(N1,N2);
6789     Записывает в vResult значение _mm_max_ps(vResult,g_XMNegativeOne)
6790     Записывает в vResult значение _mm_min_ps(vResult,g_XMOne)
6790     Операция — ;
6791     Записывает в vResult значение XMVectorACos(vResult)
6792     Возвращает vResult
6793     Ветка препроцессора — #else
```

<a id="sym-2064024"></a>

## XMVector2AngleBetweenVectors

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6799 · function

```
XMFINLINE XMVECTOR XMVector2AngleBetweenVectors(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 6799–6847

```
6805 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6807   Объявляет — XMVECTOR L1;
6808   Объявляет — XMVECTOR L2;
6809   Объявляет — XMVECTOR Dot;
6810   Объявляет — XMVECTOR CosAngle;
6811   Объявляет — XMVECTOR NegativeOne;
6812   Объявляет — XMVECTOR One;
6813   Объявляет — XMVECTOR Result;
6815   Записывает в L1 значение XMVector2ReciprocalLength(V1)
6816   Записывает в L2 значение XMVector2ReciprocalLength(V2)
6818   Записывает в Dot значение XMVector2Dot(V1, V2)
6820   Записывает в L1 значение XMVectorMultiply(L1, L2)
6822   Записывает в CosAngle значение XMVectorMultiply(Dot, L1)
6823   Записывает в NegativeOne значение XMVectorSplatConstant(-1, 0)
6824   Записывает в One значение XMVectorSplatOne()
6825   Записывает в CosAngle значение XMVectorClamp(CosAngle, NegativeOne, One)
6827   Записывает в Result значение XMVectorACos(CosAngle)
6829   Возвращает Result
6831   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6832     Объявляет — XMVECTOR L1;
6833     Объявляет — XMVECTOR L2;
6834     Объявляет — XMVECTOR Dot;
6835     Объявляет — XMVECTOR CosAngle;
6836     Объявляет — XMVECTOR Result;
6837     Записывает в L1 значение XMVector2ReciprocalLength(V1)
6838     Записывает в L2 значение XMVector2ReciprocalLength(V2)
6839     Записывает в Dot значение XMVector2Dot(V1, V2)
6840     Записывает в L1 значение _mm_mul_ps(L1, L2)
6841     Записывает в CosAngle значение _mm_mul_ps(Dot, L1)
6842     Записывает в CosAngle значение XMVectorClamp(CosAngle, g_XMNegativeOne,g_XMOne)
6843     Записывает в Result значение XMVectorACos(CosAngle)
6844     Возвращает Result
6845     Ветка препроцессора — #else
```

<a id="sym-2064025"></a>

## XMVector2LinePointDistance

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6851 · function

```
XMFINLINE XMVECTOR XMVector2LinePointDistance(FXMVECTOR LinePoint1,FXMVECTOR LinePoint2,FXMVECTOR Point)
```

AST · строки 6851–6902

```
6858 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6860   Объявляет — XMVECTOR PointVector;
6861   Объявляет — XMVECTOR LineVector;
6862   Объявляет — XMVECTOR ReciprocalLengthSq;
6863   Объявляет — XMVECTOR PointProjectionScale;
6864   Объявляет — XMVECTOR DistanceVector;
6865   Объявляет — XMVECTOR Result;
6874   Записывает в PointVector значение XMVectorSubtract(Point, LinePoint1)
6875   Записывает в LineVector значение XMVectorSubtract(LinePoint2, LinePoint1)
6877   Записывает в ReciprocalLengthSq значение XMVector2LengthSq(LineVector)
6878   Записывает в ReciprocalLengthSq значение XMVectorReciprocal(ReciprocalLengthSq)
6880   Записывает в PointProjectionScale значение XMVector2Dot(PointVector, LineVector)
6881   Записывает в PointProjectionScale значение XMVectorMultiply(PointProjectionScale, ReciprocalLengthSq)
6883   Записывает в DistanceVector значение XMVectorMultiply(LineVector, PointProjectionScale)
6884   Записывает в DistanceVector значение XMVectorSubtract(PointVector, DistanceVector)
6886   Записывает в Result значение XMVector2Length(DistanceVector)
6888   Возвращает Result
6890   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6891     Объявляет — XMVECTOR PointVector = _mm_sub_ps(Point,LinePoint1);
6892     Объявляет — XMVECTOR LineVector = _mm_sub_ps(LinePoint2,LinePoint1);
6893     Объявляет — XMVECTOR ReciprocalLengthSq = XMVector2LengthSq(LineVector);
6894     Объявляет — XMVECTOR vResult = XMVector2Dot(PointVector,LineVector);
6895     Записывает в vResult значение _mm_div_ps(vResult,ReciprocalLengthSq)
6896     Записывает в vResult значение _mm_mul_ps(vResult,LineVector)
6897     Записывает в vResult значение _mm_sub_ps(PointVector,vResult)
6898     Записывает в vResult значение XMVector2Length(vResult)
6899     Возвращает vResult
6900     Ветка препроцессора — #else
```

<a id="sym-2064026"></a>

## XMVector2IntersectLine

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6906 · function

```
XMFINLINE XMVECTOR XMVector2IntersectLine(FXMVECTOR Line1Point1,FXMVECTOR Line1Point2,FXMVECTOR Line2Point1,CXMVECTOR Line2Point2)
```

AST с фрагментами · строки 6906–6988

```
6914 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
6916   Объявляет — XMVECTOR V1;
6917   Объявляет — XMVECTOR V2;
6918   Объявляет — XMVECTOR V3;
6919   Объявляет — XMVECTOR C1;
6920   Объявляет — XMVECTOR C2;
6921   Объявляет — XMVECTOR Result;
6922   Объявляет — CONST XMVECTOR Zero = XMVectorZero();
6924   Записывает в V1 значение XMVectorSubtract(Line1Point2, Line1Point1)
6925   Записывает в V2 значение XMVectorSubtract(Line2Point2, Line2Point1)
6926   Записывает в V3 значение XMVectorSubtract(Line1Point1, Line2Point1)
6928   Записывает в C1 значение XMVector2Cross(V1, V2)
6929   Записывает в C2 значение XMVector2Cross(V2, V3)
6931   Если (XMVector2NearEqual(C1, Zero, g_XMEpsilon.v))
6933     Если (XMVector2NearEqual(C2, Zero, g_XMEpsilon.v))
6936       Записывает в Result значение g_XMInfinity.v
6938     Иначе
6941       Записывает в Result значение g_XMQNaN.v
6944   Иначе
6947     Объявляет — XMVECTOR Scale;
6948     Записывает в Scale значение XMVectorReciprocal(C1)
6949     Записывает в Scale значение XMVectorMultiply(C2, Scale)
6950     Записывает в Result значение XMVectorMultiplyAdd(V1, Scale, Line1Point1)
6953   Возвращает Result
6955   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
6956     Объявляет — XMVECTOR V1 = _mm_sub_ps(Line1Point2, Line1Point1);
6957     Объявляет — XMVECTOR V2 = _mm_sub_ps(Line2Point2, Line2Point1);
6958     Объявляет — XMVECTOR V3 = _mm_sub_ps(Line1Point1, Line2Point1);
6960     Объявляет — XMVECTOR C1 = XMVector2Cross(V1, V2);
6961     Объявляет — XMVECTOR C2 = XMVector2Cross(V2, V3);
6963     Объявляет — XMVECTOR vResultMask = _mm_setzero_ps();
6964     Записывает в vResultMask значение _mm_sub_ps(vResultMask,C1)
6965     Записывает в vResultMask значение _mm_max_ps(vResultMask,C1)
6967     Записывает в vResultMask значение _mm_cmpgt_ps(vResultMask,g_XMEpsilon)
6969     Объявляет — XMVECTOR vFailMask = _mm_setzero_ps();
6970     Записывает в vFailMask значение _mm_sub_ps(vFailMask,C2)
6971     Записывает в vFailMask значение _mm_max_ps(vFailMask,C2)
6972     Записывает в vFailMask значение _mm_cmple_ps(vFailMask,g_XMEpsilon)
6973     Объявляет — XMVECTOR vFail = _mm_and_ps(vFailMask,g_XMInfinity);
6974     Записывает в vFailMask значение _mm_andnot_ps(vFailMask,g_XMQNaN)
6976     Записывает в vFail значение _mm_or_ps(vFail,vFailMask)
6978     Объявляет — XMVECTOR vResult = _mm_div_ps(C2,C1);
6979     Записывает в vResult значение _mm_mul_ps(vResult,V1)
6980     Записывает в vResult значение _mm_add_ps(vResult,Line1Point1)
6982     Записывает в vResult значение _mm_and_ps(vResult,vResultMask)
6983     Записывает в vResultMask значение _mm_andnot_ps(vResultMask,vFail)
6984     Записывает в vResult значение _mm_or_ps(vResult,vResultMask)
6985     Возвращает vResult
6986     Ветка препроцессора — #else
```

<a id="sym-2064027"></a>

## XMVector2Transform

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 6992 · function

```
XMFINLINE XMVECTOR XMVector2Transform(FXMVECTOR V,CXMMATRIX M)
```

AST · строки 6992–7022

```
6998 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7000   Объявляет — XMVECTOR X;
7001   Объявляет — XMVECTOR Y;
7002   Объявляет — XMVECTOR Result;
7004   Записывает в Y значение XMVectorSplatY(V)
7005   Записывает в X значение XMVectorSplatX(V)
7007   Записывает в Result значение XMVectorMultiplyAdd(Y, M.r[1], M.r[3])
7008   Записывает в Result значение XMVectorMultiplyAdd(X, M.r[0], Result)
7010   Возвращает Result
7012   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7013     Объявляет — XMVECTOR vResult = _mm_shuffle_ps(V,V,_MM_SHUFFLE(0,0,0,0));
7014     Записывает в vResult значение _mm_mul_ps(vResult,M.r[0])
7015     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(V,V,_MM_SHUFFLE(1,1,1,1));
7016     Записывает в vTemp значение _mm_mul_ps(vTemp,M.r[1])
7017     Записывает в vResult значение _mm_add_ps(vResult,vTemp)
7018     Записывает в vResult значение _mm_add_ps(vResult,M.r[3])
7019     Возвращает vResult
7020     Ветка препроцессора — #else
```

<a id="sym-2064028"></a>

## XMVector2TransformStream

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7026 · function

```
XMINLINE XMFLOAT4 * XMVector2TransformStream(XMFLOAT4 * pOutputStream,UINT OutputStride,CONST XMFLOAT2 * pInputStream,UINT InputStride,UINT VectorCount,CXMMATRIX M)
```

AST · строки 7026–7090

```
7036 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7038   Объявляет — XMVECTOR V;
7039   Объявляет — XMVECTOR X;
7040   Объявляет — XMVECTOR Y;
7041   Объявляет — XMVECTOR Result;
7042   Объявляет — UINT i;
7043   Объявляет — BYTE* pInputVector = (BYTE*)pInputStream;
7044   Объявляет — BYTE* pOutputVector = (BYTE*)pOutputStream;
7046   Вызывает XMASSERT(pOutputStream)
7047   Вызывает XMASSERT(pInputStream)
7049   Цикл — for (i = 0; i < VectorCount; i++)
7051     Записывает в V значение XMLoadFloat2((XMFLOAT2*)pInputVector)
7052     Записывает в Y значение XMVectorSplatY(V)
7053     Записывает в X значение XMVectorSplatX(V)
7057     Записывает в Result значение XMVectorMultiplyAdd(Y, M.r[1], M.r[3])
7058     Записывает в Result значение XMVectorMultiplyAdd(X, M.r[0], Result)
7060     Вызывает XMStoreFloat4((XMFLOAT4*)pOutputVector, Result)
7062     Обновляет pInputVector операцией += с InputStride
7063     Обновляет pOutputVector операцией += с OutputStride
7066   Возвращает pOutputStream
7068   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7069     Вызывает XMASSERT(pOutputStream)
7070     Вызывает XMASSERT(pInputStream)
7071     Объявляет — UINT i;
7072     Объявляет — const BYTE* pInputVector = (const BYTE*)pInputStream;
7073     Объявляет — BYTE* pOutputVector = (BYTE*)pOutputStream;
7075     Цикл — for (i = 0; i < VectorCount; i++)
7077       Объявляет — XMVECTOR X = _mm_load_ps1(&reinterpret_cast<const XMFLOAT2*>(pInputVector)->x);
7078       Объявляет — XMVECTOR vResult = _mm_load_ps1(&reinterpret_cast<const XMFLOAT2*>(pInputVector)->y);
7079       Записывает в vResult значение _mm_mul_ps(vResult,M.r[1])
7080       Записывает в vResult значение _mm_add_ps(vResult,M.r[3])
7081       Записывает в X значение _mm_mul_ps(X,M.r[0])
7082       Записывает в vResult значение _mm_add_ps(vResult,X)
7083       Вызывает _mm_storeu_ps(reinterpret_cast<float*>(pOutputVector),vResult)
7084       Обновляет pInputVector операцией += с InputStride
7085       Обновляет pOutputVector операцией += с OutputStride
7087     Возвращает pOutputStream
7088     Ветка препроцессора — #elif defined(XM_NO_MISALIGNED_VECTOR_ACCESS)
```

<a id="sym-2064029"></a>

## XMVector2TransformStreamNC

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7094 · function

```
XMINLINE XMFLOAT4 * XMVector2TransformStreamNC(XMFLOAT4 * pOutputStream,UINT OutputStride,CONST XMFLOAT2 * pInputStream,UINT InputStride,UINT VectorCount,CXMMATRIX M)
```

AST · строки 7094–7108

```
7104 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_) || defined(XM_NO_MISALIGNED_VECTOR_ACCESS) || defined(_XM_SSE_INTRINSICS_)
7105   Возвращает XMVector2TransformStream( pOutputStream, OutputStride, pInputStream, InputStride, VectorCount, M )
7106   Ветка препроцессора — #else
```

<a id="sym-2064030"></a>

## XMVector2TransformCoord

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7112 · function

```
XMFINLINE XMVECTOR XMVector2TransformCoord(FXMVECTOR V,CXMMATRIX M)
```

AST · строки 7112–7150

```
7118 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7120   Объявляет — XMVECTOR X;
7121   Объявляет — XMVECTOR Y;
7122   Объявляет — XMVECTOR InverseW;
7123   Объявляет — XMVECTOR Result;
7125   Записывает в Y значение XMVectorSplatY(V)
7126   Записывает в X значение XMVectorSplatX(V)
7128   Записывает в Result значение XMVectorMultiplyAdd(Y, M.r[1], M.r[3])
7129   Записывает в Result значение XMVectorMultiplyAdd(X, M.r[0], Result)
7131   Записывает в InverseW значение XMVectorSplatW(Result)
7132   Записывает в InverseW значение XMVectorReciprocal(InverseW)
7134   Записывает в Result значение XMVectorMultiply(Result, InverseW)
7136   Возвращает Result
7138   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7139     Объявляет — XMVECTOR vResult = _mm_shuffle_ps(V,V,_MM_SHUFFLE(0,0,0,0));
7140     Записывает в vResult значение _mm_mul_ps(vResult,M.r[0])
7141     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(V,V,_MM_SHUFFLE(1,1,1,1));
7142     Записывает в vTemp значение _mm_mul_ps(vTemp,M.r[1])
7143     Записывает в vResult значение _mm_add_ps(vResult,vTemp)
7144     Записывает в vResult значение _mm_add_ps(vResult,M.r[3])
7145     Записывает в vTemp значение _mm_shuffle_ps(vResult,vResult,_MM_SHUFFLE(3,3,3,3))
7146     Записывает в vResult значение _mm_div_ps(vResult,vTemp)
7147     Возвращает vResult
7148     Ветка препроцессора — #else
```

<a id="sym-2064031"></a>

## XMVector2TransformCoordStream

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7154 · function

```
XMINLINE XMFLOAT2 * XMVector2TransformCoordStream(XMFLOAT2 * pOutputStream,UINT OutputStride,CONST XMFLOAT2 * pInputStream,UINT InputStride,UINT VectorCount,CXMMATRIX M)
```

AST · строки 7154–7226

```
7164 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7166   Объявляет — XMVECTOR V;
7167   Объявляет — XMVECTOR X;
7168   Объявляет — XMVECTOR Y;
7169   Объявляет — XMVECTOR InverseW;
7170   Объявляет — XMVECTOR Result;
7171   Объявляет — UINT i;
7172   Объявляет — BYTE* pInputVector = (BYTE*)pInputStream;
7173   Объявляет — BYTE* pOutputVector = (BYTE*)pOutputStream;
7175   Вызывает XMASSERT(pOutputStream)
7176   Вызывает XMASSERT(pInputStream)
7178   Цикл — for (i = 0; i < VectorCount; i++)
7180     Записывает в V значение XMLoadFloat2((XMFLOAT2*)pInputVector)
7181     Записывает в Y значение XMVectorSplatY(V)
7182     Записывает в X значение XMVectorSplatX(V)
7186     Записывает в Result значение XMVectorMultiplyAdd(Y, M.r[1], M.r[3])
7187     Записывает в Result значение XMVectorMultiplyAdd(X, M.r[0], Result)
7189     Записывает в InverseW значение XMVectorSplatW(Result)
7190     Записывает в InverseW значение XMVectorReciprocal(InverseW)
7192     Записывает в Result значение XMVectorMultiply(Result, InverseW)
7194     Вызывает XMStoreFloat2((XMFLOAT2*)pOutputVector, Result)
7196     Обновляет pInputVector операцией += с InputStride
7197     Обновляет pOutputVector операцией += с OutputStride
7200   Возвращает pOutputStream
7202   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7203     Вызывает XMASSERT(pOutputStream)
7204     Вызывает XMASSERT(pInputStream)
7205     Объявляет — UINT i;
7206     Объявляет — const BYTE *pInputVector = (BYTE*)pInputStream;
7207     Объявляет — BYTE *pOutputVector = (BYTE*)pOutputStream;
7209     Цикл — for (i = 0; i < VectorCount; i++)
7211       Объявляет — XMVECTOR X = _mm_load_ps1(&reinterpret_cast<const XMFLOAT2*>(pInputVector)->x);
7212       Объявляет — XMVECTOR vResult = _mm_load_ps1(&reinterpret_cast<const XMFLOAT2*>(pInputVector)->y);
7213       Записывает в vResult значение _mm_mul_ps(vResult,M.r[1])
7214       Записывает в vResult значение _mm_add_ps(vResult,M.r[3])
7215       Записывает в X значение _mm_mul_ps(X,M.r[0])
7216       Записывает в vResult значение _mm_add_ps(vResult,X)
7217       Записывает в X значение _mm_shuffle_ps(vResult,vResult,_MM_SHUFFLE(3,3,3,3))
7218       Записывает в vResult значение _mm_div_ps(vResult,X)
7219       Вызывает _mm_store_sd(reinterpret_cast<double *>(pOutputVector),reinterpret_cast<__m128d *>(&vResult)[0])
7220       Обновляет pInputVector операцией += с InputStride
7221       Обновляет pOutputVector операцией += с OutputStride
7223     Возвращает pOutputStream
7224     Ветка препроцессора — #elif defined(XM_NO_MISALIGNED_VECTOR_ACCESS)
```

<a id="sym-2064032"></a>

## XMVector2TransformNormal

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7230 · function

```
XMFINLINE XMVECTOR XMVector2TransformNormal(FXMVECTOR V,CXMMATRIX M)
```

AST · строки 7230–7259

```
7236 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7238   Объявляет — XMVECTOR X;
7239   Объявляет — XMVECTOR Y;
7240   Объявляет — XMVECTOR Result;
7242   Записывает в Y значение XMVectorSplatY(V)
7243   Записывает в X значение XMVectorSplatX(V)
7245   Записывает в Result значение XMVectorMultiply(Y, M.r[1])
7246   Записывает в Result значение XMVectorMultiplyAdd(X, M.r[0], Result)
7248   Возвращает Result
7250   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7251     Объявляет — XMVECTOR vResult = _mm_shuffle_ps(V,V,_MM_SHUFFLE(0,0,0,0));
7252     Записывает в vResult значение _mm_mul_ps(vResult,M.r[0])
7253     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(V,V,_MM_SHUFFLE(1,1,1,1));
7254     Записывает в vTemp значение _mm_mul_ps(vTemp,M.r[1])
7255     Записывает в vResult значение _mm_add_ps(vResult,vTemp)
7256     Возвращает vResult
7257     Ветка препроцессора — #else
```

<a id="sym-2064033"></a>

## XMVector2TransformNormalStream

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7263 · function

```
XMINLINE XMFLOAT2 * XMVector2TransformNormalStream(XMFLOAT2 * pOutputStream,UINT OutputStride,CONST XMFLOAT2 * pInputStream,UINT InputStride,UINT VectorCount,CXMMATRIX M)
```

AST · строки 7263–7327

```
7273 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7275   Объявляет — XMVECTOR V;
7276   Объявляет — XMVECTOR X;
7277   Объявляет — XMVECTOR Y;
7278   Объявляет — XMVECTOR Result;
7279   Объявляет — UINT i;
7280   Объявляет — BYTE* pInputVector = (BYTE*)pInputStream;
7281   Объявляет — BYTE* pOutputVector = (BYTE*)pOutputStream;
7283   Вызывает XMASSERT(pOutputStream)
7284   Вызывает XMASSERT(pInputStream)
7286   Цикл — for (i = 0; i < VectorCount; i++)
7288     Записывает в V значение XMLoadFloat2((XMFLOAT2*)pInputVector)
7289     Записывает в Y значение XMVectorSplatY(V)
7290     Записывает в X значение XMVectorSplatX(V)
7294     Записывает в Result значение XMVectorMultiply(Y, M.r[1])
7295     Записывает в Result значение XMVectorMultiplyAdd(X, M.r[0], Result)
7297     Вызывает XMStoreFloat2((XMFLOAT2*)pOutputVector, Result)
7299     Обновляет pInputVector операцией += с InputStride
7300     Обновляет pOutputVector операцией += с OutputStride
7303   Возвращает pOutputStream
7305   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7306     Вызывает XMASSERT(pOutputStream)
7307     Вызывает XMASSERT(pInputStream)
7308     Объявляет — UINT i;
7309     Объявляет — const BYTE*pInputVector = (const BYTE*)pInputStream;
7310     Объявляет — BYTE *pOutputVector = (BYTE*)pOutputStream;
7311     Цикл — for (i = 0; i < VectorCount; i++)
7313       Объявляет — XMVECTOR X = _mm_load_ps1(&reinterpret_cast<const XMFLOAT2 *>(pInputVector)->x);
7314       Объявляет — XMVECTOR vResult = _mm_load_ps1(&reinterpret_cast<const XMFLOAT2 *>(pInputVector)->y);
7315       Записывает в vResult значение _mm_mul_ps(vResult,M.r[1])
7316       Записывает в X значение _mm_mul_ps(X,M.r[0])
7317       Записывает в vResult значение _mm_add_ps(vResult,X)
7318       Вызывает _mm_store_sd(reinterpret_cast<double*>(pOutputVector),reinterpret_cast<const __m128d *>(&vResult)[0])
7320       Обновляет pInputVector операцией += с InputStride
7321       Обновляет pOutputVector операцией += с OutputStride
7324     Возвращает pOutputStream
7325     Ветка препроцессора — #elif defined(XM_NO_MISALIGNED_VECTOR_ACCESS)
```

<a id="sym-2064034"></a>

## XMVector3Equal

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7341 · function

```
XMFINLINE BOOL XMVector3Equal(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 7341–7355

```
7347 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7348   Возвращает (((V1.vector4_f32[0] == V2.vector4_f32[0]) && (V1.vector4_f32[1] == V2.vector4_f32[1]) && (V1.vector4_f32[2] == V2.vector4_f32[2])) != 0)
7349   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7350     Объявляет — XMVECTOR vTemp = _mm_cmpeq_ps(V1,V2);
7351     Возвращает (((_mm_movemask_ps(vTemp)&7)==7) != 0)
7352     Ветка препроцессора — #else // _XM_VMX128_INTRINSICS_
7353       Возвращает XMComparisonAllTrue(XMVector3EqualR(V1, V2))
```

<a id="sym-2064035"></a>

## XMVector3EqualR

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7359 · function

```
XMFINLINE UINT XMVector3EqualR(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 7359–7395

```
7365 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7366   Объявляет — UINT CR = 0;
7367   Если ((V1.vector4_f32[0] == V2.vector4_f32[0]) && (V1.vector4_f32[1] == V2.vector4_f32[1]) && (V1.vector4_f32[2] == V2.vector4_f32[2]))
7371     Записывает в CR значение XM_CRMASK_CR6TRUE
7373   Иначе
7373     Если ((V1.vector4_f32[0] != V2.vector4_f32[0]) && (V1.vector4_f32[1] != V2.vector4_f32[1]) && (V1.vector4_f32[2] != V2.vector4_f32[2]))
7377       Записывает в CR значение XM_CRMASK_CR6FALSE
7379   Возвращает CR
7380   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7381     Объявляет — XMVECTOR vTemp = _mm_cmpeq_ps(V1,V2);
7382     Объявляет — int iTest = _mm_movemask_ps(vTemp)&7;
7383     Объявляет — UINT CR = 0;
7384     Если (iTest==7)
7386       Записывает в CR значение XM_CRMASK_CR6TRUE
7388     Иначе
7388       Если (!iTest)
7390         Записывает в CR значение XM_CRMASK_CR6FALSE
7392     Возвращает CR
7393     Ветка препроцессора — #else
```

<a id="sym-2064036"></a>

## XMVector3EqualInt

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7399 · function

```
XMFINLINE BOOL XMVector3EqualInt(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 7399–7413

```
7405 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7406   Возвращает (((V1.vector4_u32[0] == V2.vector4_u32[0]) && (V1.vector4_u32[1] == V2.vector4_u32[1]) && (V1.vector4_u32[2] == V2.vector4_u32[2])) != 0)
7407   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7408     Объявляет — __m128i vTemp = _mm_cmpeq_epi32(reinterpret_cast<const __m128i *>(&V1)[0],reinterpret_cast<const __m128i *>(&V2)[0]);
7409     Возвращает (((_mm_movemask_ps(reinterpret_cast<const __m128 *>(&vTemp)[0])&7)==7) != 0)
7410     Ветка препроцессора — #else // _XM_VMX128_INTRINSICS_
7411       Возвращает XMComparisonAllTrue(XMVector3EqualIntR(V1, V2))
```

<a id="sym-2064037"></a>

## XMVector3EqualIntR

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7417 · function

```
XMFINLINE UINT XMVector3EqualIntR(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 7417–7453

```
7423 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7424   Объявляет — UINT CR = 0;
7425   Если ((V1.vector4_u32[0] == V2.vector4_u32[0]) && (V1.vector4_u32[1] == V2.vector4_u32[1]) && (V1.vector4_u32[2] == V2.vector4_u32[2]))
7429     Записывает в CR значение XM_CRMASK_CR6TRUE
7431   Иначе
7431     Если ((V1.vector4_u32[0] != V2.vector4_u32[0]) && (V1.vector4_u32[1] != V2.vector4_u32[1]) && (V1.vector4_u32[2] != V2.vector4_u32[2]))
7435       Записывает в CR значение XM_CRMASK_CR6FALSE
7437   Возвращает CR
7438   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7439     Объявляет — __m128i vTemp = _mm_cmpeq_epi32(reinterpret_cast<const __m128i *>(&V1)[0],reinterpret_cast<const __m128i *>(&V2)[0]);
7440     Объявляет — int iTemp = _mm_movemask_ps(reinterpret_cast<const __m128 *>(&vTemp)[0])&7;
7441     Объявляет — UINT CR = 0;
7442     Если (iTemp==7)
7444       Записывает в CR значение XM_CRMASK_CR6TRUE
7446     Иначе
7446       Если (!iTemp)
7448         Записывает в CR значение XM_CRMASK_CR6FALSE
7450     Возвращает CR
7451     Ветка препроцессора — #else
```

<a id="sym-2064038"></a>

## XMVector3NearEqual

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7457 · function

```
XMFINLINE BOOL XMVector3NearEqual(FXMVECTOR V1,FXMVECTOR V2,FXMVECTOR Epsilon)
```

AST · строки 7457–7485

```
7464 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7465   Объявляет — FLOAT dx, dy, dz;
7467   Записывает в dx значение fabsf(V1.vector4_f32[0]-V2.vector4_f32[0])
7468   Записывает в dy значение fabsf(V1.vector4_f32[1]-V2.vector4_f32[1])
7469   Записывает в dz значение fabsf(V1.vector4_f32[2]-V2.vector4_f32[2])
7470   Возвращает (((dx <= Epsilon.vector4_f32[0]) && (dy <= Epsilon.vector4_f32[1]) && (dz <= Epsilon.vector4_f32[2])) != 0)
7473   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7475     Объявляет — XMVECTOR vDelta = _mm_sub_ps(V1,V2);
7477     Объявляет — XMVECTOR vTemp = _mm_setzero_ps();
7478     Записывает в vTemp значение _mm_sub_ps(vTemp,vDelta)
7479     Записывает в vTemp значение _mm_max_ps(vTemp,vDelta)
7480     Записывает в vTemp значение _mm_cmple_ps(vTemp,Epsilon)
7482     Возвращает (((_mm_movemask_ps(vTemp)&7)==0x7) != 0)
7483     Ветка препроцессора — #else
```

<a id="sym-2064039"></a>

## XMVector3NotEqual

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7489 · function

```
XMFINLINE BOOL XMVector3NotEqual(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 7489–7503

```
7495 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7496   Возвращает (((V1.vector4_f32[0] != V2.vector4_f32[0]) || (V1.vector4_f32[1] != V2.vector4_f32[1]) || (V1.vector4_f32[2] != V2.vector4_f32[2])) != 0)
7497   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7498     Объявляет — XMVECTOR vTemp = _mm_cmpeq_ps(V1,V2);
7499     Возвращает (((_mm_movemask_ps(vTemp)&7)!=7) != 0)
7500     Ветка препроцессора — #else // _XM_VMX128_INTRINSICS_
7501       Возвращает XMComparisonAnyFalse(XMVector3EqualR(V1, V2))
```

<a id="sym-2064040"></a>

## XMVector3NotEqualInt

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7507 · function

```
XMFINLINE BOOL XMVector3NotEqualInt(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 7507–7521

```
7513 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7514   Возвращает (((V1.vector4_u32[0] != V2.vector4_u32[0]) || (V1.vector4_u32[1] != V2.vector4_u32[1]) || (V1.vector4_u32[2] != V2.vector4_u32[2])) != 0)
7515   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7516     Объявляет — __m128i vTemp = _mm_cmpeq_epi32(reinterpret_cast<const __m128i *>(&V1)[0],reinterpret_cast<const __m128i *>(&V2)[0]);
7517     Возвращает (((_mm_movemask_ps(reinterpret_cast<const __m128 *>(&vTemp)[0])&7)!=7) != 0)
7518     Ветка препроцессора — #else // _XM_VMX128_INTRINSICS_
7519       Возвращает XMComparisonAnyFalse(XMVector3EqualIntR(V1, V2))
```

<a id="sym-2064041"></a>

## XMVector3Greater

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7525 · function

```
XMFINLINE BOOL XMVector3Greater(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 7525–7539

```
7531 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7532   Возвращает (((V1.vector4_f32[0] > V2.vector4_f32[0]) && (V1.vector4_f32[1] > V2.vector4_f32[1]) && (V1.vector4_f32[2] > V2.vector4_f32[2])) != 0)
7533   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7534     Объявляет — XMVECTOR vTemp = _mm_cmpgt_ps(V1,V2);
7535     Возвращает (((_mm_movemask_ps(vTemp)&7)==7) != 0)
7536     Ветка препроцессора — #else // _XM_VMX128_INTRINSICS_
7537       Возвращает XMComparisonAllTrue(XMVector3GreaterR(V1, V2))
```

<a id="sym-2064042"></a>

## XMVector3GreaterR

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7543 · function

```
XMFINLINE UINT XMVector3GreaterR(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 7543–7580

```
7549 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7550   Объявляет — UINT CR = 0;
7551   Если ((V1.vector4_f32[0] > V2.vector4_f32[0]) && (V1.vector4_f32[1] > V2.vector4_f32[1]) && (V1.vector4_f32[2] > V2.vector4_f32[2]))
7555     Записывает в CR значение XM_CRMASK_CR6TRUE
7557   Иначе
7557     Если ((V1.vector4_f32[0] <= V2.vector4_f32[0]) && (V1.vector4_f32[1] <= V2.vector4_f32[1]) && (V1.vector4_f32[2] <= V2.vector4_f32[2]))
7561       Записывает в CR значение XM_CRMASK_CR6FALSE
7563   Возвращает CR
7565   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7566     Объявляет — XMVECTOR vTemp = _mm_cmpgt_ps(V1,V2);
7567     Объявляет — UINT CR = 0;
7568     Объявляет — int iTest = _mm_movemask_ps(vTemp)&7;
7569     Если (iTest==7)
7571       Записывает в CR значение XM_CRMASK_CR6TRUE
7573     Иначе
7573       Если (!iTest)
7575         Записывает в CR значение XM_CRMASK_CR6FALSE
7577     Возвращает CR
7578     Ветка препроцессора — #else
```

<a id="sym-2064043"></a>

## XMVector3GreaterOrEqual

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7584 · function

```
XMFINLINE BOOL XMVector3GreaterOrEqual(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 7584–7598

```
7590 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7591   Возвращает (((V1.vector4_f32[0] >= V2.vector4_f32[0]) && (V1.vector4_f32[1] >= V2.vector4_f32[1]) && (V1.vector4_f32[2] >= V2.vector4_f32[2])) != 0)
7592   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7593     Объявляет — XMVECTOR vTemp = _mm_cmpge_ps(V1,V2);
7594     Возвращает (((_mm_movemask_ps(vTemp)&7)==7) != 0)
7595     Ветка препроцессора — #else // _XM_VMX128_INTRINSICS_
7596       Возвращает XMComparisonAllTrue(XMVector3GreaterOrEqualR(V1, V2))
```

<a id="sym-2064044"></a>

## XMVector3GreaterOrEqualR

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7602 · function

```
XMFINLINE UINT XMVector3GreaterOrEqualR(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 7602–7640

```
7608 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7610   Объявляет — UINT CR = 0;
7611   Если ((V1.vector4_f32[0] >= V2.vector4_f32[0]) && (V1.vector4_f32[1] >= V2.vector4_f32[1]) && (V1.vector4_f32[2] >= V2.vector4_f32[2]))
7615     Записывает в CR значение XM_CRMASK_CR6TRUE
7617   Иначе
7617     Если ((V1.vector4_f32[0] < V2.vector4_f32[0]) && (V1.vector4_f32[1] < V2.vector4_f32[1]) && (V1.vector4_f32[2] < V2.vector4_f32[2]))
7621       Записывает в CR значение XM_CRMASK_CR6FALSE
7623   Возвращает CR
7625   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7626     Объявляет — XMVECTOR vTemp = _mm_cmpge_ps(V1,V2);
7627     Объявляет — UINT CR = 0;
7628     Объявляет — int iTest = _mm_movemask_ps(vTemp)&7;
7629     Если (iTest==7)
7631       Записывает в CR значение XM_CRMASK_CR6TRUE
7633     Иначе
7633       Если (!iTest)
7635         Записывает в CR значение XM_CRMASK_CR6FALSE
7637     Возвращает CR
7638     Ветка препроцессора — #else
```

<a id="sym-2064045"></a>

## XMVector3Less

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7644 · function

```
XMFINLINE BOOL XMVector3Less(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 7644–7658

```
7650 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7651   Возвращает (((V1.vector4_f32[0] < V2.vector4_f32[0]) && (V1.vector4_f32[1] < V2.vector4_f32[1]) && (V1.vector4_f32[2] < V2.vector4_f32[2])) != 0)
7652   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7653     Объявляет — XMVECTOR vTemp = _mm_cmplt_ps(V1,V2);
7654     Возвращает (((_mm_movemask_ps(vTemp)&7)==7) != 0)
7655     Ветка препроцессора — #else // _XM_VMX128_INTRINSICS_
7656       Возвращает XMComparisonAllTrue(XMVector3GreaterR(V2, V1))
```

<a id="sym-2064046"></a>

## XMVector3LessOrEqual

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7662 · function

```
XMFINLINE BOOL XMVector3LessOrEqual(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 7662–7676

```
7668 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7669   Возвращает (((V1.vector4_f32[0] <= V2.vector4_f32[0]) && (V1.vector4_f32[1] <= V2.vector4_f32[1]) && (V1.vector4_f32[2] <= V2.vector4_f32[2])) != 0)
7670   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7671     Объявляет — XMVECTOR vTemp = _mm_cmple_ps(V1,V2);
7672     Возвращает (((_mm_movemask_ps(vTemp)&7)==7) != 0)
7673     Ветка препроцессора — #else // _XM_VMX128_INTRINSICS_
7674       Возвращает XMComparisonAllTrue(XMVector3GreaterOrEqualR(V2, V1))
```

<a id="sym-2064047"></a>

## XMVector3InBounds

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7680 · function

```
XMFINLINE BOOL XMVector3InBounds(FXMVECTOR V,FXMVECTOR Bounds)
```

AST · строки 7680–7704

```
7686 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7687   Возвращает (((V.vector4_f32[0] <= Bounds.vector4_f32[0] && V.vector4_f32[0] >= -Bounds.vector4_f32[0]) && (V.vector4_f32[1] <= Bounds.vector4_f32[1] && V.vector4_f32[1] >= -Bounds.vector4_f32[1]) && (V.vector4_f32[2] <= Bounds.vector4_f32[2] && V.vector4_f32[2] >= -Bounds.vector4_f32[2])) != 0)
7690   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7692     Объявляет — XMVECTOR vTemp1 = _mm_cmple_ps(V,Bounds);
7694     Объявляет — XMVECTOR vTemp2 = _mm_mul_ps(Bounds,g_XMNegativeOne);
7696     Записывает в vTemp2 значение _mm_cmple_ps(vTemp2,V)
7698     Записывает в vTemp1 значение _mm_and_ps(vTemp1,vTemp2)
7700     Возвращает (((_mm_movemask_ps(vTemp1)&0x7)==0x7) != 0)
7701     Ветка препроцессора — #else
7702       Возвращает XMComparisonAllInBounds(XMVector3InBoundsR(V, Bounds))
```

<a id="sym-2064048"></a>

## XMVector3InBoundsR

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7708 · function

```
XMFINLINE UINT XMVector3InBoundsR(FXMVECTOR V,FXMVECTOR Bounds)
```

AST · строки 7708–7737

```
7714 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7715   Объявляет — UINT CR = 0;
7716   Если ((V.vector4_f32[0] <= Bounds.vector4_f32[0] && V.vector4_f32[0] >= -Bounds.vector4_f32[0]) && (V.vector4_f32[1] <= Bounds.vector4_f32[1] && V.vector4_f32[1] >= -Bounds.vector4_f32[1]) && (V.vector4_f32[2] <= Bounds.vector4_f32[2] && V.vector4_f32[2] >= -Bounds.vector4_f32[2]))
7720     Записывает в CR значение XM_CRMASK_CR6BOUNDS
7722   Возвращает CR
7724   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7726     Объявляет — XMVECTOR vTemp1 = _mm_cmple_ps(V,Bounds);
7728     Объявляет — XMVECTOR vTemp2 = _mm_mul_ps(Bounds,g_XMNegativeOne);
7730     Записывает в vTemp2 значение _mm_cmple_ps(vTemp2,V)
7732     Записывает в vTemp1 значение _mm_and_ps(vTemp1,vTemp2)
7734     Возвращает ((_mm_movemask_ps(vTemp1)&0x7)==0x7) ? XM_CRMASK_CR6BOUNDS : 0
7735     Ветка препроцессора — #else
```

<a id="sym-2064049"></a>

## XMVector3IsNaN

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7741 · function

```
XMFINLINE BOOL XMVector3IsNaN(FXMVECTOR V)
```

AST · строки 7741–7767

```
7746 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7748   Возвращает (XMISNAN(V.vector4_f32[0]) || XMISNAN(V.vector4_f32[1]) || XMISNAN(V.vector4_f32[2]))
7752   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7754     Объявляет — __m128i vTempInf = _mm_and_si128(reinterpret_cast<const __m128i *>(&V)[0],g_XMInfinity);
7756     Объявляет — __m128i vTempNan = _mm_and_si128(reinterpret_cast<const __m128i *>(&V)[0],g_XMQNaNTest);
7758     Записывает в vTempInf значение _mm_cmpeq_epi32(vTempInf,g_XMInfinity)
7760     Записывает в vTempNan значение _mm_cmpeq_epi32(vTempNan,g_XMZero)
7762     Записывает в vTempNan значение _mm_andnot_si128(vTempNan,vTempInf)
7764     Возвращает ((_mm_movemask_ps(reinterpret_cast<const __m128 *>(&vTempNan)[0])&7) != 0)
7765     Ветка препроцессора — #else
```

<a id="sym-2064050"></a>

## XMVector3IsInfinite

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7771 · function

```
XMFINLINE BOOL XMVector3IsInfinite(FXMVECTOR V)
```

AST · строки 7771–7789

```
7776 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7777   Возвращает (XMISINF(V.vector4_f32[0]) || XMISINF(V.vector4_f32[1]) || XMISINF(V.vector4_f32[2]))
7780   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7782     Объявляет — __m128 vTemp = _mm_and_ps(V,g_XMAbsMask);
7784     Записывает в vTemp значение _mm_cmpeq_ps(vTemp,g_XMInfinity)
7786     Возвращает ((_mm_movemask_ps(vTemp)&7) != 0)
7787     Ветка препроцессора — #else
```

<a id="sym-2064051"></a>

## XMVector3Dot

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7797 · function

```
XMFINLINE XMVECTOR XMVector3Dot(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 7797–7828

```
7803 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7804   Объявляет — FLOAT fValue = V1.vector4_f32[0] * V2.vector4_f32[0] + V1.vector4_f32[1] * V2.vector4_f32[1] + V1.vector4_f32[2] * V2.vector4_f32[2];
7805   Объявляет — XMVECTOR vResult = { fValue, fValue, fValue, fValue };
7811   Возвращает vResult
7813   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7815     Объявляет — XMVECTOR vDot = _mm_mul_ps(V1,V2);
7817     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vDot,vDot,_MM_SHUFFLE(2,1,2,1));
7819     Записывает в vDot значение _mm_add_ss(vDot,vTemp)
7821     Записывает в vTemp значение _mm_shuffle_ps(vTemp,vTemp,_MM_SHUFFLE(1,1,1,1))
7823     Записывает в vDot значение _mm_add_ss(vDot,vTemp)
7825     Возвращает _mm_shuffle_ps(vDot,vDot,_MM_SHUFFLE(0,0,0,0))
7826     Ветка препроцессора — #else
```

<a id="sym-2064052"></a>

## XMVector3Cross

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7832 · function

```
XMFINLINE XMVECTOR XMVector3Cross(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 7832–7866

```
7838 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7839   Объявляет — XMVECTOR vResult = { (V1.vector4_f32[1] * V2.vector4_f32[2]) - (V1.vector4_f32[2] * V2.vector4_f32[1]), (V1.vector4_f32[2] * V2.vector4_f32[0]) - (V1.vector4_f32[0] * V2.vector4_f32[2]), (V1.vector4_f32[0] * V2.vector4_f32[1]) - (V1.vector4_f32[1] * V2.vector4_f32[0]), 0.0f };
7845   Возвращает vResult
7847   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7849     Объявляет — XMVECTOR vTemp1 = _mm_shuffle_ps(V1,V1,_MM_SHUFFLE(3,0,2,1));
7851     Объявляет — XMVECTOR vTemp2 = _mm_shuffle_ps(V2,V2,_MM_SHUFFLE(3,1,0,2));
7853     Объявляет — XMVECTOR vResult = _mm_mul_ps(vTemp1,vTemp2);
7855     Записывает в vTemp1 значение _mm_shuffle_ps(vTemp1,vTemp1,_MM_SHUFFLE(3,0,2,1))
7857     Записывает в vTemp2 значение _mm_shuffle_ps(vTemp2,vTemp2,_MM_SHUFFLE(3,1,0,2))
7859     Записывает в vTemp1 значение _mm_mul_ps(vTemp1,vTemp2)
7861     Записывает в vResult значение _mm_sub_ps(vResult,vTemp1)
7863     Возвращает _mm_and_ps(vResult,g_XMMask3)
7864     Ветка препроцессора — #else
```

<a id="sym-2064053"></a>

## XMVector3LengthSq

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7870 · function

```
XMFINLINE XMVECTOR XMVector3LengthSq(FXMVECTOR V)
```

Возвращает результат XMVector3Dot с аргументами V, V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7870–7876

```
7875 Возвращает XMVector3Dot(V, V)
```

<a id="sym-2064054"></a>

## XMVector3ReciprocalLengthEst

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7880 · function

```
XMFINLINE XMVECTOR XMVector3ReciprocalLengthEst(FXMVECTOR V)
```

AST · строки 7880–7912

```
7885 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7887   Объявляет — XMVECTOR Result;
7889   Записывает в Result значение XMVector3LengthSq(V)
7890   Записывает в Result значение XMVectorReciprocalSqrtEst(Result)
7892   Возвращает Result
7894   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7896     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
7898     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,2,1,2));
7900     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
7902     Записывает в vTemp значение _mm_shuffle_ps(vTemp,vTemp,_MM_SHUFFLE(1,1,1,1))
7904     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
7906     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(0,0,0,0))
7908     Записывает в vLengthSq значение _mm_rsqrt_ps(vLengthSq)
7909     Возвращает vLengthSq
7910     Ветка препроцессора — #else
```

<a id="sym-2064055"></a>

## XMVector3ReciprocalLength

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7916 · function

```
XMFINLINE XMVECTOR XMVector3ReciprocalLength(FXMVECTOR V)
```

AST · строки 7916–7950

```
7921 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7923   Объявляет — XMVECTOR Result;
7925   Записывает в Result значение XMVector3LengthSq(V)
7926   Записывает в Result значение XMVectorReciprocalSqrt(Result)
7928   Возвращает Result
7930   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7932     Объявляет — XMVECTOR vDot = _mm_mul_ps(V,V);
7934     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vDot,vDot,_MM_SHUFFLE(2,1,2,1));
7936     Записывает в vDot значение _mm_add_ss(vDot,vTemp)
7938     Записывает в vTemp значение _mm_shuffle_ps(vTemp,vTemp,_MM_SHUFFLE(1,1,1,1))
7940     Записывает в vDot значение _mm_add_ss(vDot,vTemp)
7942     Записывает в vDot значение _mm_shuffle_ps(vDot,vDot,_MM_SHUFFLE(0,0,0,0))
7944     Записывает в vDot значение _mm_sqrt_ps(vDot)
7946     Записывает в vDot значение _mm_div_ps(g_XMOne,vDot)
7947     Возвращает vDot
7948     Ветка препроцессора — #else
```

<a id="sym-2064056"></a>

## XMVector3LengthEst

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7954 · function

```
XMFINLINE XMVECTOR XMVector3LengthEst(FXMVECTOR V)
```

AST · строки 7954–7986

```
7959 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7961   Объявляет — XMVECTOR Result;
7963   Записывает в Result значение XMVector3LengthSq(V)
7964   Записывает в Result значение XMVectorSqrtEst(Result)
7966   Возвращает Result
7968   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
7970     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
7972     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,2,1,2));
7974     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
7976     Записывает в vTemp значение _mm_shuffle_ps(vTemp,vTemp,_MM_SHUFFLE(1,1,1,1))
7978     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
7980     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(0,0,0,0))
7982     Записывает в vLengthSq значение _mm_sqrt_ps(vLengthSq)
7983     Возвращает vLengthSq
7984     Ветка препроцессора — #else
```

<a id="sym-2064057"></a>

## XMVector3Length

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 7990 · function

```
XMFINLINE XMVECTOR XMVector3Length(FXMVECTOR V)
```

AST · строки 7990–8022

```
7995 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
7997   Объявляет — XMVECTOR Result;
7999   Записывает в Result значение XMVector3LengthSq(V)
8000   Записывает в Result значение XMVectorSqrt(Result)
8002   Возвращает Result
8004   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8006     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
8008     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,2,1,2));
8010     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
8012     Записывает в vTemp значение _mm_shuffle_ps(vTemp,vTemp,_MM_SHUFFLE(1,1,1,1))
8014     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
8016     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(0,0,0,0))
8018     Записывает в vLengthSq значение _mm_sqrt_ps(vLengthSq)
8019     Возвращает vLengthSq
8020     Ветка препроцессора — #else
```

<a id="sym-2064058"></a>

## XMVector3NormalizeEst

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8028 · function

```
XMFINLINE XMVECTOR XMVector3NormalizeEst(FXMVECTOR V)
```

AST · строки 8028–8060

```
8033 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8035   Объявляет — XMVECTOR Result;
8036   Записывает в Result значение XMVector3ReciprocalLength(V)
8037   Записывает в Result значение XMVectorMultiply(V, Result)
8038   Возвращает Result
8040   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8042     Объявляет — XMVECTOR vDot = _mm_mul_ps(V,V);
8044     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vDot,vDot,_MM_SHUFFLE(2,1,2,1));
8046     Записывает в vDot значение _mm_add_ss(vDot,vTemp)
8048     Записывает в vTemp значение _mm_shuffle_ps(vTemp,vTemp,_MM_SHUFFLE(1,1,1,1))
8050     Записывает в vDot значение _mm_add_ss(vDot,vTemp)
8052     Записывает в vDot значение _mm_shuffle_ps(vDot,vDot,_MM_SHUFFLE(0,0,0,0))
8054     Записывает в vDot значение _mm_rsqrt_ps(vDot)
8056     Записывает в vDot значение _mm_mul_ps(vDot,V)
8057     Возвращает vDot
8058     Ветка препроцессора — #else
```

<a id="sym-2064059"></a>

## XMVector3Normalize

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8064 · function

```
XMFINLINE XMVECTOR XMVector3Normalize(FXMVECTOR V)
```

AST · строки 8064–8115

```
8069 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8070   Объявляет — FLOAT fLength;
8071   Объявляет — XMVECTOR vResult;
8073   Записывает в vResult значение XMVector3Length( V )
8074   Записывает в fLength значение vResult.vector4_f32[0]
8077   Если (fLength > 0)
8078     Записывает в fLength значение 1.0f/fLength
8081   Записывает в vResult.vector4_f32[0] значение V.vector4_f32[0]*fLength
8082   Записывает в vResult.vector4_f32[1] значение V.vector4_f32[1]*fLength
8083   Записывает в vResult.vector4_f32[2] значение V.vector4_f32[2]*fLength
8084   Записывает в vResult.vector4_f32[3] значение V.vector4_f32[3]*fLength
8085   Возвращает vResult
8087   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8089     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
8090     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(2,1,2,1));
8091     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
8092     Записывает в vTemp значение _mm_shuffle_ps(vTemp,vTemp,_MM_SHUFFLE(1,1,1,1))
8093     Записывает в vLengthSq значение _mm_add_ss(vLengthSq,vTemp)
8094     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(0,0,0,0))
8096     Объявляет — XMVECTOR vResult = _mm_sqrt_ps(vLengthSq);
8098     Объявляет — XMVECTOR vZeroMask = _mm_setzero_ps();
8100     Записывает в vZeroMask значение _mm_cmpneq_ps(vZeroMask,vResult)
8103     Записывает в vLengthSq значение _mm_cmpneq_ps(vLengthSq,g_XMInfinity)
8105     Записывает в vResult значение _mm_div_ps(V,vResult)
8107     Записывает в vResult значение _mm_and_ps(vResult,vZeroMask)
8109     Объявляет — XMVECTOR vTemp1 = _mm_andnot_ps(vLengthSq,g_XMQNaN);
8110     Объявляет — XMVECTOR vTemp2 = _mm_and_ps(vResult,vLengthSq);
8111     Записывает в vResult значение _mm_or_ps(vTemp1,vTemp2)
8112     Возвращает vResult
8113     Ветка препроцессора — #else
```

<a id="sym-2064060"></a>

## XMVector3ClampLength

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8119 · function

```
XMFINLINE XMVECTOR XMVector3ClampLength(FXMVECTOR V,FLOAT LengthMin,FLOAT LengthMax)
```

AST · строки 8119–8142

```
8126 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8128   Объявляет — XMVECTOR ClampMax;
8129   Объявляет — XMVECTOR ClampMin;
8131   Записывает в ClampMax значение XMVectorReplicate(LengthMax)
8132   Записывает в ClampMin значение XMVectorReplicate(LengthMin)
8134   Возвращает XMVector3ClampLengthV(V, ClampMin, ClampMax)
8136   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8137     Объявляет — XMVECTOR ClampMax = _mm_set_ps1(LengthMax);
8138     Объявляет — XMVECTOR ClampMin = _mm_set_ps1(LengthMin);
8139     Возвращает XMVector3ClampLengthV(V,ClampMin,ClampMax)
8140     Ветка препроцессора — #elif defined(XM_NO_MISALIGNED_VECTOR_ACCESS)
```

<a id="sym-2064061"></a>

## XMVector3ClampLengthV

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8146 · function

```
XMFINLINE XMVECTOR XMVector3ClampLengthV(FXMVECTOR V,FXMVECTOR LengthMin,FXMVECTOR LengthMax)
```

AST · строки 8146–8246

```
8153 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8155   Объявляет — XMVECTOR ClampLength;
8156   Объявляет — XMVECTOR LengthSq;
8157   Объявляет — XMVECTOR RcpLength;
8158   Объявляет — XMVECTOR Length;
8159   Объявляет — XMVECTOR Normal;
8160   Объявляет — XMVECTOR Zero;
8161   Объявляет — XMVECTOR InfiniteLength;
8162   Объявляет — XMVECTOR ZeroLength;
8163   Объявляет — XMVECTOR Select;
8164   Объявляет — XMVECTOR ControlMax;
8165   Объявляет — XMVECTOR ControlMin;
8166   Объявляет — XMVECTOR Control;
8167   Объявляет — XMVECTOR Result;
8169   Вызывает XMASSERT((LengthMin.vector4_f32[1] == LengthMin.vector4_f32[0]) && (LengthMin.vector4_f32[2] == LengthMin.vector4_f32[0]))
8170   Вызывает XMASSERT((LengthMax.vector4_f32[1] == LengthMax.vector4_f32[0]) && (LengthMax.vector4_f32[2] == LengthMax.vector4_f32[0]))
8171   Вызывает XMASSERT(XMVector3GreaterOrEqual(LengthMin, XMVectorZero()))
8172   Вызывает XMASSERT(XMVector3GreaterOrEqual(LengthMax, XMVectorZero()))
8173   Вызывает XMASSERT(XMVector3GreaterOrEqual(LengthMax, LengthMin))
8175   Записывает в LengthSq значение XMVector3LengthSq(V)
8177   Записывает в Zero значение XMVectorZero()
8179   Записывает в RcpLength значение XMVectorReciprocalSqrt(LengthSq)
8181   Записывает в InfiniteLength значение XMVectorEqualInt(LengthSq, g_XMInfinity.v)
8182   Записывает в ZeroLength значение XMVectorEqual(LengthSq, Zero)
8184   Записывает в Normal значение XMVectorMultiply(V, RcpLength)
8186   Записывает в Length значение XMVectorMultiply(LengthSq, RcpLength)
8188   Записывает в Select значение XMVectorEqualInt(InfiniteLength, ZeroLength)
8189   Записывает в Length значение XMVectorSelect(LengthSq, Length, Select)
8190   Записывает в Normal значение XMVectorSelect(LengthSq, Normal, Select)
8192   Записывает в ControlMax значение XMVectorGreater(Length, LengthMax)
8193   Записывает в ControlMin значение XMVectorLess(Length, LengthMin)
8195   Записывает в ClampLength значение XMVectorSelect(Length, LengthMax, ControlMax)
8196   Записывает в ClampLength значение XMVectorSelect(ClampLength, LengthMin, ControlMin)
8198   Записывает в Result значение XMVectorMultiply(Normal, ClampLength)
8201   Записывает в Control значение XMVectorEqualInt(ControlMax, ControlMin)
8202   Записывает в Result значение XMVectorSelect(Result, V, Control)
8204   Возвращает Result
8206   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8207     Объявляет — XMVECTOR ClampLength;
8208     Объявляет — XMVECTOR LengthSq;
8209     Объявляет — XMVECTOR RcpLength;
8210     Объявляет — XMVECTOR Length;
8211     Объявляет — XMVECTOR Normal;
8212     Объявляет — XMVECTOR InfiniteLength;
8213     Объявляет — XMVECTOR ZeroLength;
8214     Объявляет — XMVECTOR Select;
8215     Объявляет — XMVECTOR ControlMax;
8216     Объявляет — XMVECTOR ControlMin;
8217     Объявляет — XMVECTOR Control;
8218     Объявляет — XMVECTOR Result;
8220     Вызывает XMASSERT((XMVectorGetY(LengthMin) == XMVectorGetX(LengthMin)) && (XMVectorGetZ(LengthMin) == XMVectorGetX(LengthMin)))
8221     Вызывает XMASSERT((XMVectorGetY(LengthMax) == XMVectorGetX(LengthMax)) && (XMVectorGetZ(LengthMax) == XMVectorGetX(LengthMax)))
8222     Вызывает XMASSERT(XMVector3GreaterOrEqual(LengthMin, g_XMZero))
8223     Вызывает XMASSERT(XMVector3GreaterOrEqual(LengthMax, g_XMZero))
8224     Вызывает XMASSERT(XMVector3GreaterOrEqual(LengthMax, LengthMin))
8226     Записывает в LengthSq значение XMVector3LengthSq(V)
8227     Записывает в RcpLength значение XMVectorReciprocalSqrt(LengthSq)
8228     Записывает в InfiniteLength значение XMVectorEqualInt(LengthSq, g_XMInfinity)
8229     Записывает в ZeroLength значение XMVectorEqual(LengthSq,g_XMZero)
8230     Записывает в Normal значение _mm_mul_ps(V, RcpLength)
8231     Записывает в Length значение _mm_mul_ps(LengthSq, RcpLength)
8232     Записывает в Select значение XMVectorEqualInt(InfiniteLength, ZeroLength)
8233     Записывает в Length значение XMVectorSelect(LengthSq, Length, Select)
8234     Записывает в Normal значение XMVectorSelect(LengthSq, Normal, Select)
8235     Записывает в ControlMax значение XMVectorGreater(Length, LengthMax)
8236     Записывает в ControlMin значение XMVectorLess(Length, LengthMin)
8237     Записывает в ClampLength значение XMVectorSelect(Length, LengthMax, ControlMax)
8238     Записывает в ClampLength значение XMVectorSelect(ClampLength, LengthMin, ControlMin)
8239     Записывает в Result значение _mm_mul_ps(Normal, ClampLength)
8241     Записывает в Control значение XMVectorEqualInt(ControlMax, ControlMin)
8242     Записывает в Result значение XMVectorSelect(Result, V, Control)
8243     Возвращает Result
8244     Ветка препроцессора — #else
```

<a id="sym-2064062"></a>

## XMVector3Reflect

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8250 · function

```
XMFINLINE XMVECTOR XMVector3Reflect(FXMVECTOR Incident,FXMVECTOR Normal)
```

AST · строки 8250–8276

```
8256 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8258   Объявляет — XMVECTOR Result;
8261   Записывает в Result значение XMVector3Dot(Incident, Normal)
8262   Записывает в Result значение XMVectorAdd(Result, Result)
8263   Записывает в Result значение XMVectorNegativeMultiplySubtract(Result, Normal, Incident)
8265   Возвращает Result
8267   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8269     Объявляет — XMVECTOR Result = XMVector3Dot(Incident, Normal);
8270     Записывает в Result значение _mm_add_ps(Result, Result)
8271     Записывает в Result значение _mm_mul_ps(Result, Normal)
8272     Записывает в Result значение _mm_sub_ps(Incident,Result)
8273     Возвращает Result
8274     Ветка препроцессора — #else
```

<a id="sym-2064063"></a>

## XMVector3Refract

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8280 · function

```
XMFINLINE XMVECTOR XMVector3Refract(FXMVECTOR Incident,FXMVECTOR Normal,FLOAT RefractionIndex)
```

AST · строки 8280–8298

```
8287 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8289   Объявляет — XMVECTOR Index;
8290   Записывает в Index значение XMVectorReplicate(RefractionIndex)
8291   Возвращает XMVector3RefractV(Incident, Normal, Index)
8293   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8294     Объявляет — XMVECTOR Index = _mm_set_ps1(RefractionIndex);
8295     Возвращает XMVector3RefractV(Incident,Normal,Index)
8296     Ветка препроцессора — #elif defined(XM_NO_MISALIGNED_VECTOR_ACCESS)
```

<a id="sym-2064064"></a>

## XMVector3RefractV

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8302 · function

```
XMFINLINE XMVECTOR XMVector3RefractV(FXMVECTOR Incident,FXMVECTOR Normal,FXMVECTOR RefractionIndex)
```

AST с фрагментами · строки 8302–8376

```
8309 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8311   Объявляет — XMVECTOR IDotN;
8312   Объявляет — XMVECTOR R;
8313   Объявляет — CONST XMVECTOR Zero = XMVectorZero();
8318   Записывает в IDotN значение XMVector3Dot(Incident, Normal)
8321   Записывает в R значение XMVectorNegativeMultiplySubtract(IDotN, IDotN, g_XMOne.v)
8322   Записывает в R значение XMVectorMultiply(R, RefractionIndex)
8323   Записывает в R значение XMVectorNegativeMultiplySubtract(R, RefractionIndex, g_XMOne.v)
8325   Если (XMVector4LessOrEqual(R, Zero))
8328     Возвращает Zero
8330   Иначе
8332     Объявляет — XMVECTOR Result;
8335     Записывает в R значение XMVectorSqrt(R)
8336     Записывает в R значение XMVectorMultiplyAdd(RefractionIndex, IDotN, R)
8339     Записывает в Result значение XMVectorMultiply(RefractionIndex, Incident)
8340     Записывает в Result значение XMVectorNegativeMultiplySubtract(Normal, R, Result)
8342     Возвращает Result
8345   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8348     Объявляет — XMVECTOR IDotN = XMVector3Dot(Incident, Normal);
8350     Объявляет — XMVECTOR R = _mm_mul_ps(IDotN, IDotN);
8351     Записывает в R значение _mm_sub_ps(g_XMOne,R)
8352     Записывает в R значение _mm_mul_ps(R, RefractionIndex)
8353     Записывает в R значение _mm_mul_ps(R, RefractionIndex)
8354     Записывает в R значение _mm_sub_ps(g_XMOne,R)
8356     Объявляет — XMVECTOR vResult = _mm_cmple_ps(R,g_XMZero);
8357     Если (_mm_movemask_ps(vResult)==0x0f)
8360       Записывает в vResult значение g_XMZero
8362     Иначе
8365       Записывает в R значение _mm_sqrt_ps(R)
8366       Записывает в vResult значение _mm_mul_ps(RefractionIndex,IDotN)
8367       Записывает в R значение _mm_add_ps(R,vResult)
8369       Записывает в vResult значение _mm_mul_ps(RefractionIndex, Incident)
8370       Записывает в R значение _mm_mul_ps(R,Normal)
8371       Записывает в vResult значение _mm_sub_ps(vResult,R)
8373     Возвращает vResult
8374     Ветка препроцессора — #else
```

<a id="sym-2064065"></a>

## XMVector3Orthogonal

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8380 · function

```
XMFINLINE XMVECTOR XMVector3Orthogonal(FXMVECTOR V)
```

AST с фрагментами · строки 8380–8451

```
8385 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8387   Объявляет — XMVECTOR NegativeV;
8388   Объявляет — XMVECTOR Z, YZYY;
8389   Объявляет — XMVECTOR ZIsNegative, YZYYIsNegative;
8390   Объявляет — XMVECTOR S, D;
8391   Объявляет — XMVECTOR R0, R1;
8392   Объявляет — XMVECTOR Select;
8393   Объявляет — XMVECTOR Zero;
8394   Объявляет — XMVECTOR Result;
8395   Объявляет — static CONST XMVECTORU32 Permute1X0X0X0X = {XM_PERMUTE_1X, XM_PERMUTE_0X, XM_PERMUTE_0X, XM_PERMUTE_0X};
8396   Объявляет — static CONST XMVECTORU32 Permute0Y0Z0Y0Y= {XM_PERMUTE_0Y, XM_PERMUTE_0Z, XM_PERMUTE_0Y, XM_PERMUTE_0Y};
8398   Записывает в Zero значение XMVectorZero()
8399   Записывает в Z значение XMVectorSplatZ(V)
8400   Записывает в YZYY значение XMVectorPermute(V, V, Permute0Y0Z0Y0Y.v)
8402   Записывает в NegativeV значение XMVectorSubtract(Zero, V)
8404   Записывает в ZIsNegative значение XMVectorLess(Z, Zero)
8405   Записывает в YZYYIsNegative значение XMVectorLess(YZYY, Zero)
8407   Записывает в S значение XMVectorAdd(YZYY, Z)
8408   Записывает в D значение XMVectorSubtract(YZYY, Z)
8410   Записывает в Select значение XMVectorEqualInt(ZIsNegative, YZYYIsNegative)
8412   Записывает в R0 значение XMVectorPermute(NegativeV, S, Permute1X0X0X0X.v)
8413   Записывает в R1 значение XMVectorPermute(V, D, Permute1X0X0X0X.v)
8415   Записывает в Result значение XMVectorSelect(R1, R0, Select)
8417   Возвращает Result
8419   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8420     Объявляет — XMVECTOR NegativeV;
8421     Объявляет — XMVECTOR Z, YZYY;
8422     Объявляет — XMVECTOR ZIsNegative, YZYYIsNegative;
8423     Объявляет — XMVECTOR S, D;
8424     Объявляет — XMVECTOR R0, R1;
8425     Объявляет — XMVECTOR Select;
8426     Объявляет — XMVECTOR Zero;
8427     Объявляет — XMVECTOR Result;
8428     Объявляет — static CONST XMVECTORI32 Permute1X0X0X0X = {XM_PERMUTE_1X, XM_PERMUTE_0X, XM_PERMUTE_0X, XM_PERMUTE_0X};
8429     Объявляет — static CONST XMVECTORI32 Permute0Y0Z0Y0Y= {XM_PERMUTE_0Y, XM_PERMUTE_0Z, XM_PERMUTE_0Y, XM_PERMUTE_0Y};
8431     Записывает в Zero значение XMVectorZero()
8432     Записывает в Z значение XMVectorSplatZ(V)
8433     Записывает в YZYY значение XMVectorPermute(V, V, Permute0Y0Z0Y0Y)
8435     Записывает в NegativeV значение _mm_sub_ps(Zero, V)
8437     Записывает в ZIsNegative значение XMVectorLess(Z, Zero)
8438     Записывает в YZYYIsNegative значение XMVectorLess(YZYY, Zero)
8440     Записывает в S значение _mm_add_ps(YZYY, Z)
8441     Записывает в D значение _mm_sub_ps(YZYY, Z)
8443     Записывает в Select значение XMVectorEqualInt(ZIsNegative, YZYYIsNegative)
8445     Записывает в R0 значение XMVectorPermute(NegativeV, S, Permute1X0X0X0X)
8446     Записывает в R1 значение XMVectorPermute(V, D,Permute1X0X0X0X)
8447     Записывает в Result значение XMVectorSelect(R1, R0, Select)
8448     Возвращает Result
8449     Ветка препроцессора — #else
```

<a id="sym-2064066"></a>

## XMVector3AngleBetweenNormalsEst

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8455 · function

```
XMFINLINE XMVECTOR XMVector3AngleBetweenNormalsEst(FXMVECTOR N1,FXMVECTOR N2)
```

AST · строки 8455–8484

```
8461 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8463   Объявляет — XMVECTOR Result;
8464   Объявляет — XMVECTOR NegativeOne;
8465   Объявляет — XMVECTOR One;
8467   Записывает в Result значение XMVector3Dot(N1, N2)
8468   Записывает в NegativeOne значение XMVectorSplatConstant(-1, 0)
8469   Записывает в One значение XMVectorSplatOne()
8470   Записывает в Result значение XMVectorClamp(Result, NegativeOne, One)
8471   Записывает в Result значение XMVectorACosEst(Result)
8473   Возвращает Result
8475   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8476     Объявляет — XMVECTOR vResult = XMVector3Dot(N1,N2);
8478     Записывает в vResult значение _mm_max_ps(vResult,g_XMNegativeOne)
8479     Записывает в vResult значение _mm_min_ps(vResult,g_XMOne)
8480     Записывает в vResult значение XMVectorACosEst(vResult)
8481     Возвращает vResult
8482     Ветка препроцессора — #else
```

<a id="sym-2064067"></a>

## XMVector3AngleBetweenNormals

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8488 · function

```
XMFINLINE XMVECTOR XMVector3AngleBetweenNormals(FXMVECTOR N1,FXMVECTOR N2)
```

AST · строки 8488–8517

```
8494 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8496   Объявляет — XMVECTOR Result;
8497   Объявляет — XMVECTOR NegativeOne;
8498   Объявляет — XMVECTOR One;
8500   Записывает в Result значение XMVector3Dot(N1, N2)
8501   Записывает в NegativeOne значение XMVectorSplatConstant(-1, 0)
8502   Записывает в One значение XMVectorSplatOne()
8503   Записывает в Result значение XMVectorClamp(Result, NegativeOne, One)
8504   Записывает в Result значение XMVectorACos(Result)
8506   Возвращает Result
8508   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8509     Объявляет — XMVECTOR vResult = XMVector3Dot(N1,N2);
8511     Записывает в vResult значение _mm_max_ps(vResult,g_XMNegativeOne)
8512     Записывает в vResult значение _mm_min_ps(vResult,g_XMOne)
8513     Записывает в vResult значение XMVectorACos(vResult)
8514     Возвращает vResult
8515     Ветка препроцессора — #else
```

<a id="sym-2064068"></a>

## XMVector3AngleBetweenVectors

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8521 · function

```
XMFINLINE XMVECTOR XMVector3AngleBetweenVectors(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 8521–8572

```
8527 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8529   Объявляет — XMVECTOR L1;
8530   Объявляет — XMVECTOR L2;
8531   Объявляет — XMVECTOR Dot;
8532   Объявляет — XMVECTOR CosAngle;
8533   Объявляет — XMVECTOR NegativeOne;
8534   Объявляет — XMVECTOR One;
8535   Объявляет — XMVECTOR Result;
8537   Записывает в L1 значение XMVector3ReciprocalLength(V1)
8538   Записывает в L2 значение XMVector3ReciprocalLength(V2)
8540   Записывает в Dot значение XMVector3Dot(V1, V2)
8542   Записывает в L1 значение XMVectorMultiply(L1, L2)
8544   Записывает в NegativeOne значение XMVectorSplatConstant(-1, 0)
8545   Записывает в One значение XMVectorSplatOne()
8547   Записывает в CosAngle значение XMVectorMultiply(Dot, L1)
8549   Записывает в CosAngle значение XMVectorClamp(CosAngle, NegativeOne, One)
8551   Записывает в Result значение XMVectorACos(CosAngle)
8553   Возвращает Result
8555   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8556     Объявляет — XMVECTOR L1;
8557     Объявляет — XMVECTOR L2;
8558     Объявляет — XMVECTOR Dot;
8559     Объявляет — XMVECTOR CosAngle;
8560     Объявляет — XMVECTOR Result;
8562     Записывает в L1 значение XMVector3ReciprocalLength(V1)
8563     Записывает в L2 значение XMVector3ReciprocalLength(V2)
8564     Записывает в Dot значение XMVector3Dot(V1, V2)
8565     Записывает в L1 значение _mm_mul_ps(L1, L2)
8566     Записывает в CosAngle значение _mm_mul_ps(Dot, L1)
8567     Записывает в CosAngle значение XMVectorClamp(CosAngle,g_XMNegativeOne,g_XMOne)
8568     Записывает в Result значение XMVectorACos(CosAngle)
8569     Возвращает Result
8570     Ветка препроцессора — #else
```

<a id="sym-2064069"></a>

## XMVector3LinePointDistance

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8576 · function

```
XMFINLINE XMVECTOR XMVector3LinePointDistance(FXMVECTOR LinePoint1,FXMVECTOR LinePoint2,FXMVECTOR Point)
```

AST · строки 8576–8627

```
8583 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8585   Объявляет — XMVECTOR PointVector;
8586   Объявляет — XMVECTOR LineVector;
8587   Объявляет — XMVECTOR ReciprocalLengthSq;
8588   Объявляет — XMVECTOR PointProjectionScale;
8589   Объявляет — XMVECTOR DistanceVector;
8590   Объявляет — XMVECTOR Result;
8599   Записывает в PointVector значение XMVectorSubtract(Point, LinePoint1)
8600   Записывает в LineVector значение XMVectorSubtract(LinePoint2, LinePoint1)
8602   Записывает в ReciprocalLengthSq значение XMVector3LengthSq(LineVector)
8603   Записывает в ReciprocalLengthSq значение XMVectorReciprocal(ReciprocalLengthSq)
8605   Записывает в PointProjectionScale значение XMVector3Dot(PointVector, LineVector)
8606   Записывает в PointProjectionScale значение XMVectorMultiply(PointProjectionScale, ReciprocalLengthSq)
8608   Записывает в DistanceVector значение XMVectorMultiply(LineVector, PointProjectionScale)
8609   Записывает в DistanceVector значение XMVectorSubtract(PointVector, DistanceVector)
8611   Записывает в Result значение XMVector3Length(DistanceVector)
8613   Возвращает Result
8615   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8616     Объявляет — XMVECTOR PointVector = _mm_sub_ps(Point,LinePoint1);
8617     Объявляет — XMVECTOR LineVector = _mm_sub_ps(LinePoint2,LinePoint1);
8618     Объявляет — XMVECTOR ReciprocalLengthSq = XMVector3LengthSq(LineVector);
8619     Объявляет — XMVECTOR vResult = XMVector3Dot(PointVector,LineVector);
8620     Записывает в vResult значение _mm_div_ps(vResult,ReciprocalLengthSq)
8621     Записывает в vResult значение _mm_mul_ps(vResult,LineVector)
8622     Записывает в vResult значение _mm_sub_ps(PointVector,vResult)
8623     Записывает в vResult значение XMVector3Length(vResult)
8624     Возвращает vResult
8625     Ветка препроцессора — #else
```

<a id="sym-2064070"></a>

## XMVector3ComponentsFromNormal

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8631 · function

```
XMFINLINE VOID XMVector3ComponentsFromNormal(XMVECTOR * pParallel,XMVECTOR * pPerpendicular,FXMVECTOR V,FXMVECTOR Normal)
```

AST · строки 8631–8663

```
8639 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8641   Объявляет — XMVECTOR Parallel;
8642   Объявляет — XMVECTOR Scale;
8644   Вызывает XMASSERT(pParallel)
8645   Вызывает XMASSERT(pPerpendicular)
8647   Записывает в Scale значение XMVector3Dot(V, Normal)
8649   Записывает в Parallel значение XMVectorMultiply(Normal, Scale)
8651   Записывает в *pParallel значение Parallel
8652   Записывает в *pPerpendicular значение XMVectorSubtract(V, Parallel)
8654   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8655     Вызывает XMASSERT(pParallel)
8656     Вызывает XMASSERT(pPerpendicular)
8657     Объявляет — XMVECTOR Scale = XMVector3Dot(V, Normal);
8658     Объявляет — XMVECTOR Parallel = _mm_mul_ps(Normal,Scale);
8659     Записывает в *pParallel значение Parallel
8660     Записывает в *pPerpendicular значение _mm_sub_ps(V,Parallel)
8661     Ветка препроцессора — #else
```

<a id="sym-2064071"></a>

## XMVector3Rotate

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8668 · function

```
XMFINLINE XMVECTOR XMVector3Rotate(FXMVECTOR V,FXMVECTOR RotationQuaternion)
```

AST · строки 8668–8699

```
8674 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8676   Объявляет — XMVECTOR A;
8677   Объявляет — XMVECTOR Q;
8678   Объявляет — XMVECTOR Result;
8680   Записывает в A значение XMVectorSelect(g_XMSelect1110.v, V, g_XMSelect1110.v)
8681   Записывает в Q значение XMQuaternionConjugate(RotationQuaternion)
8682   Записывает в Result значение XMQuaternionMultiply(Q, A)
8683   Записывает в Result значение XMQuaternionMultiply(Result, RotationQuaternion)
8685   Возвращает Result
8687   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8688     Объявляет — XMVECTOR A;
8689     Объявляет — XMVECTOR Q;
8690     Объявляет — XMVECTOR Result;
8692     Записывает в A значение _mm_and_ps(V,g_XMMask3)
8693     Записывает в Q значение XMQuaternionConjugate(RotationQuaternion)
8694     Записывает в Result значение XMQuaternionMultiply(Q, A)
8695     Записывает в Result значение XMQuaternionMultiply(Result, RotationQuaternion)
8696     Возвращает Result
8697     Ветка препроцессора — #else
```

<a id="sym-2064072"></a>

## XMVector3InverseRotate

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8704 · function

```
XMFINLINE XMVECTOR XMVector3InverseRotate(FXMVECTOR V,FXMVECTOR RotationQuaternion)
```

AST · строки 8704–8734

```
8710 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8712   Объявляет — XMVECTOR A;
8713   Объявляет — XMVECTOR Q;
8714   Объявляет — XMVECTOR Result;
8716   Записывает в A значение XMVectorSelect(g_XMSelect1110.v, V, g_XMSelect1110.v)
8717   Записывает в Result значение XMQuaternionMultiply(RotationQuaternion, A)
8718   Записывает в Q значение XMQuaternionConjugate(RotationQuaternion)
8719   Записывает в Result значение XMQuaternionMultiply(Result, Q)
8721   Возвращает Result
8723   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8724     Объявляет — XMVECTOR A;
8725     Объявляет — XMVECTOR Q;
8726     Объявляет — XMVECTOR Result;
8727     Записывает в A значение _mm_and_ps(V,g_XMMask3)
8728     Записывает в Result значение XMQuaternionMultiply(RotationQuaternion, A)
8729     Записывает в Q значение XMQuaternionConjugate(RotationQuaternion)
8730     Записывает в Result значение XMQuaternionMultiply(Result, Q)
8731     Возвращает Result
8732     Ветка препроцессора — #else
```

<a id="sym-2064073"></a>

## XMVector3Transform

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8738 · function

```
XMFINLINE XMVECTOR XMVector3Transform(FXMVECTOR V,CXMMATRIX M)
```

AST · строки 8738–8774

```
8744 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8746   Объявляет — XMVECTOR X;
8747   Объявляет — XMVECTOR Y;
8748   Объявляет — XMVECTOR Z;
8749   Объявляет — XMVECTOR Result;
8751   Записывает в Z значение XMVectorSplatZ(V)
8752   Записывает в Y значение XMVectorSplatY(V)
8753   Записывает в X значение XMVectorSplatX(V)
8755   Записывает в Result значение XMVectorMultiplyAdd(Z, M.r[2], M.r[3])
8756   Записывает в Result значение XMVectorMultiplyAdd(Y, M.r[1], Result)
8757   Записывает в Result значение XMVectorMultiplyAdd(X, M.r[0], Result)
8759   Возвращает Result
8761   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8762     Объявляет — XMVECTOR vResult = _mm_shuffle_ps(V,V,_MM_SHUFFLE(0,0,0,0));
8763     Записывает в vResult значение _mm_mul_ps(vResult,M.r[0])
8764     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(V,V,_MM_SHUFFLE(1,1,1,1));
8765     Записывает в vTemp значение _mm_mul_ps(vTemp,M.r[1])
8766     Записывает в vResult значение _mm_add_ps(vResult,vTemp)
8767     Записывает в vTemp значение _mm_shuffle_ps(V,V,_MM_SHUFFLE(2,2,2,2))
8768     Записывает в vTemp значение _mm_mul_ps(vTemp,M.r[2])
8769     Записывает в vResult значение _mm_add_ps(vResult,vTemp)
8770     Записывает в vResult значение _mm_add_ps(vResult,M.r[3])
8771     Возвращает vResult
8772     Ветка препроцессора — #else
```

<a id="sym-2064074"></a>

## XMVector3TransformStream

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8778 · function

```
XMINLINE XMFLOAT4 * XMVector3TransformStream(XMFLOAT4 * pOutputStream,UINT OutputStride,CONST XMFLOAT3 * pInputStream,UINT InputStride,UINT VectorCount,CXMMATRIX M)
```

AST · строки 8778–8847

```
8788 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8790   Объявляет — XMVECTOR V;
8791   Объявляет — XMVECTOR X;
8792   Объявляет — XMVECTOR Y;
8793   Объявляет — XMVECTOR Z;
8794   Объявляет — XMVECTOR Result;
8795   Объявляет — UINT i;
8796   Объявляет — BYTE* pInputVector = (BYTE*)pInputStream;
8797   Объявляет — BYTE* pOutputVector = (BYTE*)pOutputStream;
8799   Вызывает XMASSERT(pOutputStream)
8800   Вызывает XMASSERT(pInputStream)
8802   Цикл — for (i = 0; i < VectorCount; i++)
8804     Записывает в V значение XMLoadFloat3((XMFLOAT3*)pInputVector)
8805     Записывает в Z значение XMVectorSplatZ(V)
8806     Записывает в Y значение XMVectorSplatY(V)
8807     Записывает в X значение XMVectorSplatX(V)
8809     Записывает в Result значение XMVectorMultiplyAdd(Z, M.r[2], M.r[3])
8810     Записывает в Result значение XMVectorMultiplyAdd(Y, M.r[1], Result)
8811     Записывает в Result значение XMVectorMultiplyAdd(X, M.r[0], Result)
8813     Вызывает XMStoreFloat4((XMFLOAT4*)pOutputVector, Result)
8815     Обновляет pInputVector операцией += с InputStride
8816     Обновляет pOutputVector операцией += с OutputStride
8819   Возвращает pOutputStream
8821   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8822     Вызывает XMASSERT(pOutputStream)
8823     Вызывает XMASSERT(pInputStream)
8824     Объявляет — UINT i;
8825     Объявляет — const BYTE* pInputVector = (const BYTE*)pInputStream;
8826     Объявляет — BYTE* pOutputVector = (BYTE*)pOutputStream;
8828     Цикл — for (i = 0; i < VectorCount; i++)
8830       Объявляет — XMVECTOR X = _mm_load_ps1(&reinterpret_cast<const XMFLOAT3 *>(pInputVector)->x);
8831       Объявляет — XMVECTOR Y = _mm_load_ps1(&reinterpret_cast<const XMFLOAT3 *>(pInputVector)->y);
8832       Объявляет — XMVECTOR vResult = _mm_load_ps1(&reinterpret_cast<const XMFLOAT3 *>(pInputVector)->z);
8833       Записывает в vResult значение _mm_mul_ps(vResult,M.r[2])
8834       Записывает в vResult значение _mm_add_ps(vResult,M.r[3])
8835       Записывает в Y значение _mm_mul_ps(Y,M.r[1])
8836       Записывает в vResult значение _mm_add_ps(vResult,Y)
8837       Записывает в X значение _mm_mul_ps(X,M.r[0])
8838       Записывает в vResult значение _mm_add_ps(vResult,X)
8839       Вызывает _mm_storeu_ps(reinterpret_cast<float *>(pOutputVector),vResult)
8840       Обновляет pInputVector операцией += с InputStride
8841       Обновляет pOutputVector операцией += с OutputStride
8844     Возвращает pOutputStream
8845     Ветка препроцессора — #elif defined(XM_NO_MISALIGNED_VECTOR_ACCESS)
```

<a id="sym-2064075"></a>

## XMVector3TransformStreamNC

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8851 · function

```
XMINLINE XMFLOAT4 * XMVector3TransformStreamNC(XMFLOAT4 * pOutputStream,UINT OutputStride,CONST XMFLOAT3 * pInputStream,UINT InputStride,UINT VectorCount,CXMMATRIX M)
```

AST · строки 8851–8865

```
8861 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_) || defined(XM_NO_MISALIGNED_VECTOR_ACCESS) || defined(_XM_SSE_INTRINSICS_)
8862   Возвращает XMVector3TransformStream( pOutputStream, OutputStride, pInputStream, InputStride, VectorCount, M )
8863   Ветка препроцессора — #else
```

<a id="sym-2064076"></a>

## XMVector3TransformCoord

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8869 · function

```
XMFINLINE XMVECTOR XMVector3TransformCoord(FXMVECTOR V,CXMMATRIX M)
```

AST · строки 8869–8913

```
8875 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8877   Объявляет — XMVECTOR X;
8878   Объявляет — XMVECTOR Y;
8879   Объявляет — XMVECTOR Z;
8880   Объявляет — XMVECTOR InverseW;
8881   Объявляет — XMVECTOR Result;
8883   Записывает в Z значение XMVectorSplatZ(V)
8884   Записывает в Y значение XMVectorSplatY(V)
8885   Записывает в X значение XMVectorSplatX(V)
8887   Записывает в Result значение XMVectorMultiplyAdd(Z, M.r[2], M.r[3])
8888   Записывает в Result значение XMVectorMultiplyAdd(Y, M.r[1], Result)
8889   Записывает в Result значение XMVectorMultiplyAdd(X, M.r[0], Result)
8891   Записывает в InverseW значение XMVectorSplatW(Result)
8892   Записывает в InverseW значение XMVectorReciprocal(InverseW)
8894   Записывает в Result значение XMVectorMultiply(Result, InverseW)
8896   Возвращает Result
8898   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8899     Объявляет — XMVECTOR vResult = _mm_shuffle_ps(V,V,_MM_SHUFFLE(0,0,0,0));
8900     Записывает в vResult значение _mm_mul_ps(vResult,M.r[0])
8901     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(V,V,_MM_SHUFFLE(1,1,1,1));
8902     Записывает в vTemp значение _mm_mul_ps(vTemp,M.r[1])
8903     Записывает в vResult значение _mm_add_ps(vResult,vTemp)
8904     Записывает в vTemp значение _mm_shuffle_ps(V,V,_MM_SHUFFLE(2,2,2,2))
8905     Записывает в vTemp значение _mm_mul_ps(vTemp,M.r[2])
8906     Записывает в vResult значение _mm_add_ps(vResult,vTemp)
8907     Записывает в vResult значение _mm_add_ps(vResult,M.r[3])
8908     Записывает в vTemp значение _mm_shuffle_ps(vResult,vResult,_MM_SHUFFLE(3,3,3,3))
8909     Записывает в vResult значение _mm_div_ps(vResult,vTemp)
8910     Возвращает vResult
8911     Ветка препроцессора — #else
```

<a id="sym-2064077"></a>

## XMVector3TransformCoordStream

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 8917 · function

```
XMINLINE XMFLOAT3 * XMVector3TransformCoordStream(XMFLOAT3 * pOutputStream,UINT OutputStride,CONST XMFLOAT3 * pInputStream,UINT InputStride,UINT VectorCount,CXMMATRIX M)
```

AST · строки 8917–9003

```
8927 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
8929   Объявляет — XMVECTOR V;
8930   Объявляет — XMVECTOR X;
8931   Объявляет — XMVECTOR Y;
8932   Объявляет — XMVECTOR Z;
8933   Объявляет — XMVECTOR InverseW;
8934   Объявляет — XMVECTOR Result;
8935   Объявляет — UINT i;
8936   Объявляет — BYTE* pInputVector = (BYTE*)pInputStream;
8937   Объявляет — BYTE* pOutputVector = (BYTE*)pOutputStream;
8939   Вызывает XMASSERT(pOutputStream)
8940   Вызывает XMASSERT(pInputStream)
8942   Цикл — for (i = 0; i < VectorCount; i++)
8944     Записывает в V значение XMLoadFloat3((XMFLOAT3*)pInputVector)
8945     Записывает в Z значение XMVectorSplatZ(V)
8946     Записывает в Y значение XMVectorSplatY(V)
8947     Записывает в X значение XMVectorSplatX(V)
8952     Записывает в Result значение XMVectorMultiplyAdd(Z, M.r[2], M.r[3])
8953     Записывает в Result значение XMVectorMultiplyAdd(Y, M.r[1], Result)
8954     Записывает в Result значение XMVectorMultiplyAdd(X, M.r[0], Result)
8956     Записывает в InverseW значение XMVectorSplatW(Result)
8957     Записывает в InverseW значение XMVectorReciprocal(InverseW)
8959     Записывает в Result значение XMVectorMultiply(Result, InverseW)
8961     Вызывает XMStoreFloat3((XMFLOAT3*)pOutputVector, Result)
8963     Обновляет pInputVector операцией += с InputStride
8964     Обновляет pOutputVector операцией += с OutputStride
8967   Возвращает pOutputStream
8969   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
8970     Вызывает XMASSERT(pOutputStream)
8971     Вызывает XMASSERT(pInputStream)
8973     Объявляет — UINT i;
8974     Объявляет — const BYTE *pInputVector = (BYTE*)pInputStream;
8975     Объявляет — BYTE *pOutputVector = (BYTE*)pOutputStream;
8977     Цикл — for (i = 0; i < VectorCount; i++)
8979       Объявляет — XMVECTOR X = _mm_load_ps1(&reinterpret_cast<const XMFLOAT3 *>(pInputVector)->x);
8980       Объявляет — XMVECTOR Y = _mm_load_ps1(&reinterpret_cast<const XMFLOAT3 *>(pInputVector)->y);
8981       Объявляет — XMVECTOR vResult = _mm_load_ps1(&reinterpret_cast<const XMFLOAT3 *>(pInputVector)->z);
8982       Записывает в vResult значение _mm_mul_ps(vResult,M.r[2])
8983       Записывает в vResult значение _mm_add_ps(vResult,M.r[3])
8984       Записывает в Y значение _mm_mul_ps(Y,M.r[1])
8985       Записывает в vResult значение _mm_add_ps(vResult,Y)
8986       Записывает в X значение _mm_mul_ps(X,M.r[0])
8987       Записывает в vResult значение _mm_add_ps(vResult,X)
8989       Записывает в X значение _mm_shuffle_ps(vResult,vResult,_MM_SHUFFLE(3,3,3,3))
8990       Записывает в vResult значение _mm_div_ps(vResult,X)
8991       Вызывает _mm_store_ss(&reinterpret_cast<XMFLOAT3 *>(pOutputVector)->x,vResult)
8992       Записывает в vResult значение _mm_shuffle_ps(vResult,vResult,_MM_SHUFFLE(0,3,2,1))
8993       Вызывает _mm_store_ss(&reinterpret_cast<XMFLOAT3 *>(pOutputVector)->y,vResult)
8994       Записывает в vResult значение _mm_shuffle_ps(vResult,vResult,_MM_SHUFFLE(0,3,2,1))
8995       Вызывает _mm_store_ss(&reinterpret_cast<XMFLOAT3 *>(pOutputVector)->z,vResult)
8996       Обновляет pInputVector операцией += с InputStride
8997       Обновляет pOutputVector операцией += с OutputStride
9000     Возвращает pOutputStream
9001     Ветка препроцессора — #elif defined(XM_NO_MISALIGNED_VECTOR_ACCESS)
```

<a id="sym-2064078"></a>

## XMVector3TransformNormal

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9007 · function

```
XMFINLINE XMVECTOR XMVector3TransformNormal(FXMVECTOR V,CXMMATRIX M)
```

AST · строки 9007–9042

```
9013 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9015   Объявляет — XMVECTOR X;
9016   Объявляет — XMVECTOR Y;
9017   Объявляет — XMVECTOR Z;
9018   Объявляет — XMVECTOR Result;
9020   Записывает в Z значение XMVectorSplatZ(V)
9021   Записывает в Y значение XMVectorSplatY(V)
9022   Записывает в X значение XMVectorSplatX(V)
9024   Записывает в Result значение XMVectorMultiply(Z, M.r[2])
9025   Записывает в Result значение XMVectorMultiplyAdd(Y, M.r[1], Result)
9026   Записывает в Result значение XMVectorMultiplyAdd(X, M.r[0], Result)
9028   Возвращает Result
9030   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9031     Объявляет — XMVECTOR vResult = _mm_shuffle_ps(V,V,_MM_SHUFFLE(0,0,0,0));
9032     Записывает в vResult значение _mm_mul_ps(vResult,M.r[0])
9033     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(V,V,_MM_SHUFFLE(1,1,1,1));
9034     Записывает в vTemp значение _mm_mul_ps(vTemp,M.r[1])
9035     Записывает в vResult значение _mm_add_ps(vResult,vTemp)
9036     Записывает в vTemp значение _mm_shuffle_ps(V,V,_MM_SHUFFLE(2,2,2,2))
9037     Записывает в vTemp значение _mm_mul_ps(vTemp,M.r[2])
9038     Записывает в vResult значение _mm_add_ps(vResult,vTemp)
9039     Возвращает vResult
9040     Ветка препроцессора — #else
```

<a id="sym-2064079"></a>

## XMVector3TransformNormalStream

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9046 · function

```
XMINLINE XMFLOAT3 * XMVector3TransformNormalStream(XMFLOAT3 * pOutputStream,UINT OutputStride,CONST XMFLOAT3 * pInputStream,UINT InputStride,UINT VectorCount,CXMMATRIX M)
```

AST · строки 9046–9122

```
9056 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9058   Объявляет — XMVECTOR V;
9059   Объявляет — XMVECTOR X;
9060   Объявляет — XMVECTOR Y;
9061   Объявляет — XMVECTOR Z;
9062   Объявляет — XMVECTOR Result;
9063   Объявляет — UINT i;
9064   Объявляет — BYTE* pInputVector = (BYTE*)pInputStream;
9065   Объявляет — BYTE* pOutputVector = (BYTE*)pOutputStream;
9067   Вызывает XMASSERT(pOutputStream)
9068   Вызывает XMASSERT(pInputStream)
9070   Цикл — for (i = 0; i < VectorCount; i++)
9072     Записывает в V значение XMLoadFloat3((XMFLOAT3*)pInputVector)
9073     Записывает в Z значение XMVectorSplatZ(V)
9074     Записывает в Y значение XMVectorSplatY(V)
9075     Записывает в X значение XMVectorSplatX(V)
9080     Записывает в Result значение XMVectorMultiply(Z, M.r[2])
9081     Записывает в Result значение XMVectorMultiplyAdd(Y, M.r[1], Result)
9082     Записывает в Result значение XMVectorMultiplyAdd(X, M.r[0], Result)
9084     Вызывает XMStoreFloat3((XMFLOAT3*)pOutputVector, Result)
9086     Обновляет pInputVector операцией += с InputStride
9087     Обновляет pOutputVector операцией += с OutputStride
9090   Возвращает pOutputStream
9092   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9093     Вызывает XMASSERT(pOutputStream)
9094     Вызывает XMASSERT(pInputStream)
9096     Объявляет — UINT i;
9097     Объявляет — const BYTE *pInputVector = (BYTE*)pInputStream;
9098     Объявляет — BYTE *pOutputVector = (BYTE*)pOutputStream;
9100     Цикл — for (i = 0; i < VectorCount; i++)
9102       Объявляет — XMVECTOR X = _mm_load_ps1(&reinterpret_cast<const XMFLOAT3 *>(pInputVector)->x);
9103       Объявляет — XMVECTOR Y = _mm_load_ps1(&reinterpret_cast<const XMFLOAT3 *>(pInputVector)->y);
9104       Объявляет — XMVECTOR vResult = _mm_load_ps1(&reinterpret_cast<const XMFLOAT3 *>(pInputVector)->z);
9105       Записывает в vResult значение _mm_mul_ps(vResult,M.r[2])
9106       Записывает в Y значение _mm_mul_ps(Y,M.r[1])
9107       Записывает в vResult значение _mm_add_ps(vResult,Y)
9108       Записывает в X значение _mm_mul_ps(X,M.r[0])
9109       Записывает в vResult значение _mm_add_ps(vResult,X)
9110       Вызывает _mm_store_ss(&reinterpret_cast<XMFLOAT3 *>(pOutputVector)->x,vResult)
9111       Записывает в vResult значение _mm_shuffle_ps(vResult,vResult,_MM_SHUFFLE(0,3,2,1))
9112       Вызывает _mm_store_ss(&reinterpret_cast<XMFLOAT3 *>(pOutputVector)->y,vResult)
9113       Записывает в vResult значение _mm_shuffle_ps(vResult,vResult,_MM_SHUFFLE(0,3,2,1))
9114       Вызывает _mm_store_ss(&reinterpret_cast<XMFLOAT3 *>(pOutputVector)->z,vResult)
9115       Обновляет pInputVector операцией += с InputStride
9116       Обновляет pOutputVector операцией += с OutputStride
9119     Возвращает pOutputStream
9120     Ветка препроцессора — #elif defined(XM_NO_MISALIGNED_VECTOR_ACCESS)
```

<a id="sym-2064080"></a>

## XMVector3Project

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9126 · function

```
XMINLINE XMVECTOR XMVector3Project(FXMVECTOR V,FLOAT ViewportX,FLOAT ViewportY,FLOAT ViewportWidth,FLOAT ViewportHeight,FLOAT ViewportMinZ,FLOAT ViewportMaxZ,CXMMATRIX Projection,CXMMATRIX View,CXMMATRIX World)
```

AST · строки 9126–9193

```
9140 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9142   Объявляет — XMMATRIX Transform;
9143   Объявляет — XMVECTOR Scale;
9144   Объявляет — XMVECTOR Offset;
9145   Объявляет — XMVECTOR Result;
9146   Объявляет — FLOAT HalfViewportWidth = ViewportWidth * 0.5f;
9147   Объявляет — FLOAT HalfViewportHeight = ViewportHeight * 0.5f;
9149   Записывает в Scale значение XMVectorSet(HalfViewportWidth, -HalfViewportHeight, ViewportMaxZ - ViewportMinZ, 0.0f)
9154   Записывает в Offset значение XMVectorSet(ViewportX + HalfViewportWidth, ViewportY + HalfViewportHeight, ViewportMinZ, 0.0f)
9159   Записывает в Transform значение XMMatrixMultiply(World, View)
9160   Записывает в Transform значение XMMatrixMultiply(Transform, Projection)
9162   Записывает в Result значение XMVector3TransformCoord(V, Transform)
9164   Записывает в Result значение XMVectorMultiplyAdd(Result, Scale, Offset)
9166   Возвращает Result
9168   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9169     Объявляет — XMMATRIX Transform;
9170     Объявляет — XMVECTOR Scale;
9171     Объявляет — XMVECTOR Offset;
9172     Объявляет — XMVECTOR Result;
9173     Объявляет — FLOAT HalfViewportWidth = ViewportWidth * 0.5f;
9174     Объявляет — FLOAT HalfViewportHeight = ViewportHeight * 0.5f;
9176     Записывает в Scale значение XMVectorSet(HalfViewportWidth, -HalfViewportHeight, ViewportMaxZ - ViewportMinZ, 0.0f)
9181     Записывает в Offset значение XMVectorSet(ViewportX + HalfViewportWidth, ViewportY + HalfViewportHeight, ViewportMinZ, 0.0f)
9185     Записывает в Transform значение XMMatrixMultiply(World, View)
9186     Записывает в Transform значение XMMatrixMultiply(Transform, Projection)
9187     Записывает в Result значение XMVector3TransformCoord(V, Transform)
9188     Записывает в Result значение _mm_mul_ps(Result,Scale)
9189     Записывает в Result значение _mm_add_ps(Result,Offset)
9190     Возвращает Result
9191     Ветка препроцессора — #else
```

<a id="sym-2064081"></a>

## XMVector3ProjectStream

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9197 · function

```
XMINLINE XMFLOAT3 * XMVector3ProjectStream(XMFLOAT3 * pOutputStream,UINT OutputStride,CONST XMFLOAT3 * pInputStream,UINT InputStride,UINT VectorCount,FLOAT ViewportX,FLOAT ViewportY,FLOAT ViewportWidth,FLOAT ViewportHeight,FLOAT ViewportMinZ,FLOAT ViewportMaxZ,CXMMATRIX Projection,CXMMATRIX View,CXMMATRIX World)
```

AST · строки 9197–9303

```
9215 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9217   Объявляет — XMMATRIX Transform;
9218   Объявляет — XMVECTOR V;
9219   Объявляет — XMVECTOR Scale;
9220   Объявляет — XMVECTOR Offset;
9221   Объявляет — XMVECTOR Result;
9222   Объявляет — UINT i;
9223   Объявляет — FLOAT HalfViewportWidth = ViewportWidth * 0.5f;
9224   Объявляет — FLOAT HalfViewportHeight = ViewportHeight * 0.5f;
9225   Объявляет — BYTE* pInputVector = (BYTE*)pInputStream;
9226   Объявляет — BYTE* pOutputVector = (BYTE*)pOutputStream;
9228   Вызывает XMASSERT(pOutputStream)
9229   Вызывает XMASSERT(pInputStream)
9231   Записывает в Scale значение XMVectorSet(HalfViewportWidth, -HalfViewportHeight, ViewportMaxZ - ViewportMinZ, 1.0f)
9236   Записывает в Offset значение XMVectorSet(ViewportX + HalfViewportWidth, ViewportY + HalfViewportHeight, ViewportMinZ, 0.0f)
9241   Записывает в Transform значение XMMatrixMultiply(World, View)
9242   Записывает в Transform значение XMMatrixMultiply(Transform, Projection)
9244   Цикл — for (i = 0; i < VectorCount; i++)
9246     Записывает в V значение XMLoadFloat3((XMFLOAT3*)pInputVector)
9248     Записывает в Result значение XMVector3TransformCoord(V, Transform)
9250     Записывает в Result значение XMVectorMultiplyAdd(Result, Scale, Offset)
9252     Вызывает XMStoreFloat3((XMFLOAT3*)pOutputVector, Result)
9254     Обновляет pInputVector операцией += с InputStride
9255     Обновляет pOutputVector операцией += с OutputStride
9258   Возвращает pOutputStream
9260   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9261     Вызывает XMASSERT(pOutputStream)
9262     Вызывает XMASSERT(pInputStream)
9263     Объявляет — XMMATRIX Transform;
9264     Объявляет — XMVECTOR V;
9265     Объявляет — XMVECTOR Scale;
9266     Объявляет — XMVECTOR Offset;
9267     Объявляет — XMVECTOR Result;
9268     Объявляет — UINT i;
9269     Объявляет — FLOAT HalfViewportWidth = ViewportWidth * 0.5f;
9270     Объявляет — FLOAT HalfViewportHeight = ViewportHeight * 0.5f;
9271     Объявляет — BYTE* pInputVector = (BYTE*)pInputStream;
9272     Объявляет — BYTE* pOutputVector = (BYTE*)pOutputStream;
9274     Записывает в Scale значение XMVectorSet(HalfViewportWidth, -HalfViewportHeight, ViewportMaxZ - ViewportMinZ, 1.0f)
9279     Записывает в Offset значение XMVectorSet(ViewportX + HalfViewportWidth, ViewportY + HalfViewportHeight, ViewportMinZ, 0.0f)
9284     Записывает в Transform значение XMMatrixMultiply(World, View)
9285     Записывает в Transform значение XMMatrixMultiply(Transform, Projection)
9287     Цикл — for (i = 0; i < VectorCount; i++)
9289       Записывает в V значение XMLoadFloat3((XMFLOAT3*)pInputVector)
9291       Записывает в Result значение XMVector3TransformCoord(V, Transform)
9293       Записывает в Result значение _mm_mul_ps(Result,Scale)
9294       Записывает в Result значение _mm_add_ps(Result,Offset)
9295       Вызывает XMStoreFloat3((XMFLOAT3*)pOutputVector, Result)
9296       Обновляет pInputVector операцией += с InputStride
9297       Обновляет pOutputVector операцией += с OutputStride
9299     Возвращает pOutputStream
9301     Ветка препроцессора — #elif defined(XM_NO_MISALIGNED_VECTOR_ACCESS)
```

<a id="sym-2064082"></a>

## XMVector3Unproject

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9307 · function

```
XMFINLINE XMVECTOR XMVector3Unproject(FXMVECTOR V,FLOAT ViewportX,FLOAT ViewportY,FLOAT ViewportWidth,FLOAT ViewportHeight,FLOAT ViewportMinZ,FLOAT ViewportMaxZ,CXMMATRIX Projection,CXMMATRIX View,CXMMATRIX World)
```

AST с фрагментами · строки 9307–9385

```
9321 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9323   Объявляет — XMMATRIX Transform;
9324   Объявляет — XMVECTOR Scale;
9325   Объявляет — XMVECTOR Offset;
9326   Объявляет — XMVECTOR Determinant;
9327   Объявляет — XMVECTOR Result;
9328   Объявляет — CONST XMVECTOR D = XMVectorSet(-1.0f, 1.0f, 0.0f, 0.0f);
9330   Записывает в Scale значение XMVectorSet(ViewportWidth * 0.5f, -ViewportHeight * 0.5f, ViewportMaxZ - ViewportMinZ, 1.0f)
9334   Записывает в Scale значение XMVectorReciprocal(Scale)
9336   Записывает в Offset значение XMVectorSet(-ViewportX, -ViewportY, -ViewportMinZ, 0.0f)
9340   Записывает в Offset значение XMVectorMultiplyAdd(Scale, Offset, D)
9342   Записывает в Transform значение XMMatrixMultiply(World, View)
9343   Записывает в Transform значение XMMatrixMultiply(Transform, Projection)
9344   Записывает в Transform значение XMMatrixInverse(&Determinant, Transform)
9346   Записывает в Result значение XMVectorMultiplyAdd(V, Scale, Offset)
9348   Записывает в Result значение XMVector3TransformCoord(Result, Transform)
9350   Возвращает Result
9352   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9353     Объявляет — XMMATRIX Transform;
9354     Объявляет — XMVECTOR Scale;
9355     Объявляет — XMVECTOR Offset;
9356     Объявляет — XMVECTOR Determinant;
9357     Объявляет — XMVECTOR Result;
9358     Объявляет — CONST XMVECTORF32 D = {-1.0f, 1.0f, 0.0f, 0.0f};
9360     Записывает в Scale значение XMVectorSet(ViewportWidth * 0.5f, -ViewportHeight * 0.5f, ViewportMaxZ - ViewportMinZ, 1.0f)
9364     Записывает в Scale значение XMVectorReciprocal(Scale)
9366     Записывает в Offset значение XMVectorSet(-ViewportX, -ViewportY, -ViewportMinZ, 0.0f)
9370     Записывает в Offset значение _mm_mul_ps(Offset,Scale)
9371     Записывает в Offset значение _mm_add_ps(Offset,D)
9373     Записывает в Transform значение XMMatrixMultiply(World, View)
9374     Записывает в Transform значение XMMatrixMultiply(Transform, Projection)
9375     Записывает в Transform значение XMMatrixInverse(&Determinant, Transform)
9377     Записывает в Result значение _mm_mul_ps(V,Scale)
9378     Записывает в Result значение _mm_add_ps(Result,Offset)
9380     Записывает в Result значение XMVector3TransformCoord(Result, Transform)
9382     Возвращает Result
9383     Ветка препроцессора — #else
```

<a id="sym-2064083"></a>

## XMVector3UnprojectStream

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9389 · function

```
XMINLINE XMFLOAT3 * XMVector3UnprojectStream(XMFLOAT3 * pOutputStream,UINT OutputStride,CONST XMFLOAT3 * pInputStream,UINT InputStride,UINT VectorCount,FLOAT ViewportX,FLOAT ViewportY,FLOAT ViewportWidth,FLOAT ViewportHeight,FLOAT ViewportMinZ,FLOAT ViewportMaxZ,CXMMATRIX Projection,CXMMATRIX View,CXMMATRIX World)
```

AST с фрагментами · строки 9389–9502

```
9406 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9408   Объявляет — XMMATRIX Transform;
9409   Объявляет — XMVECTOR Scale;
9410   Объявляет — XMVECTOR Offset;
9411   Объявляет — XMVECTOR V;
9412   Объявляет — XMVECTOR Determinant;
9413   Объявляет — XMVECTOR Result;
9414   Объявляет — UINT i;
9415   Объявляет — BYTE* pInputVector = (BYTE*)pInputStream;
9416   Объявляет — BYTE* pOutputVector = (BYTE*)pOutputStream;
9417   Объявляет — CONST XMVECTOR D = XMVectorSet(-1.0f, 1.0f, 0.0f, 0.0f);
9419   Вызывает XMASSERT(pOutputStream)
9420   Вызывает XMASSERT(pInputStream)
9422   Записывает в Scale значение XMVectorSet(ViewportWidth * 0.5f, -ViewportHeight * 0.5f, ViewportMaxZ - ViewportMinZ, 1.0f)
9426   Записывает в Scale значение XMVectorReciprocal(Scale)
9428   Записывает в Offset значение XMVectorSet(-ViewportX, -ViewportY, -ViewportMinZ, 0.0f)
9432   Записывает в Offset значение XMVectorMultiplyAdd(Scale, Offset, D)
9434   Записывает в Transform значение XMMatrixMultiply(World, View)
9435   Записывает в Transform значение XMMatrixMultiply(Transform, Projection)
9436   Записывает в Transform значение XMMatrixInverse(&Determinant, Transform)
9438   Цикл — for (i = 0; i < VectorCount; i++)
9440     Записывает в V значение XMLoadFloat3((XMFLOAT3*)pInputVector)
9442     Записывает в Result значение XMVectorMultiplyAdd(V, Scale, Offset)
9444     Записывает в Result значение XMVector3TransformCoord(Result, Transform)
9446     Вызывает XMStoreFloat3((XMFLOAT3*)pOutputVector, Result)
9448     Обновляет pInputVector операцией += с InputStride
9449     Обновляет pOutputVector операцией += с OutputStride
9452   Возвращает pOutputStream
9454   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9455     Вызывает XMASSERT(pOutputStream)
9456     Вызывает XMASSERT(pInputStream)
9457     Объявляет — XMMATRIX Transform;
9458     Объявляет — XMVECTOR Scale;
9459     Объявляет — XMVECTOR Offset;
9460     Объявляет — XMVECTOR V;
9461     Объявляет — XMVECTOR Determinant;
9462     Объявляет — XMVECTOR Result;
9463     Объявляет — UINT i;
9464     Объявляет — BYTE* pInputVector = (BYTE*)pInputStream;
9465     Объявляет — BYTE* pOutputVector = (BYTE*)pOutputStream;
9466     Объявляет — CONST XMVECTORF32 D = {-1.0f, 1.0f, 0.0f, 0.0f};
9468     Записывает в Scale значение XMVectorSet(ViewportWidth * 0.5f, -ViewportHeight * 0.5f, ViewportMaxZ - ViewportMinZ, 1.0f)
9472     Записывает в Scale значение XMVectorReciprocal(Scale)
9474     Записывает в Offset значение XMVectorSet(-ViewportX, -ViewportY, -ViewportMinZ, 0.0f)
9478     Записывает в Offset значение _mm_mul_ps(Offset,Scale)
9479     Записывает в Offset значение _mm_add_ps(Offset,D)
9481     Записывает в Transform значение XMMatrixMultiply(World, View)
9482     Записывает в Transform значение XMMatrixMultiply(Transform, Projection)
9483     Записывает в Transform значение XMMatrixInverse(&Determinant, Transform)
9485     Цикл — for (i = 0; i < VectorCount; i++)
9487       Записывает в V значение XMLoadFloat3((XMFLOAT3*)pInputVector)
9489       Записывает в Result значение XMVectorMultiplyAdd(V, Scale, Offset)
9491       Записывает в Result значение XMVector3TransformCoord(Result, Transform)
9493       Вызывает XMStoreFloat3((XMFLOAT3*)pOutputVector, Result)
9495       Обновляет pInputVector операцией += с InputStride
9496       Обновляет pOutputVector операцией += с OutputStride
9499     Возвращает pOutputStream
9500     Ветка препроцессора — #elif defined(XM_NO_MISALIGNED_VECTOR_ACCESS)
```

<a id="sym-2064084"></a>

## XMVector4Equal

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9516 · function

```
XMFINLINE BOOL XMVector4Equal(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 9516–9530

```
9522 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9523   Возвращает (((V1.vector4_f32[0] == V2.vector4_f32[0]) && (V1.vector4_f32[1] == V2.vector4_f32[1]) && (V1.vector4_f32[2] == V2.vector4_f32[2]) && (V1.vector4_f32[3] == V2.vector4_f32[3])) != 0)
9524   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9525     Объявляет — XMVECTOR vTemp = _mm_cmpeq_ps(V1,V2);
9526     Возвращает ((_mm_movemask_ps(vTemp)==0x0f) != 0)
9527     Ветка препроцессора — #else
9528       Возвращает XMComparisonAllTrue(XMVector4EqualR(V1, V2))
```

<a id="sym-2064085"></a>

## XMVector4EqualR

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9534 · function

```
XMFINLINE UINT XMVector4EqualR(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 9534–9575

```
9540 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9542   Объявляет — UINT CR = 0;
9544   Если ((V1.vector4_f32[0] == V2.vector4_f32[0]) && (V1.vector4_f32[1] == V2.vector4_f32[1]) && (V1.vector4_f32[2] == V2.vector4_f32[2]) && (V1.vector4_f32[3] == V2.vector4_f32[3]))
9549     Записывает в CR значение XM_CRMASK_CR6TRUE
9551   Иначе
9551     Если ((V1.vector4_f32[0] != V2.vector4_f32[0]) && (V1.vector4_f32[1] != V2.vector4_f32[1]) && (V1.vector4_f32[2] != V2.vector4_f32[2]) && (V1.vector4_f32[3] != V2.vector4_f32[3]))
9556       Записывает в CR значение XM_CRMASK_CR6FALSE
9558   Возвращает CR
9560   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9561     Объявляет — XMVECTOR vTemp = _mm_cmpeq_ps(V1,V2);
9562     Объявляет — int iTest = _mm_movemask_ps(vTemp);
9563     Объявляет — UINT CR = 0;
9564     Если (iTest==0xf)
9566       Записывает в CR значение XM_CRMASK_CR6TRUE
9568     Иначе
9568       Если (iTest==0)
9570         Записывает в CR значение XM_CRMASK_CR6FALSE
9572     Возвращает CR
9573     Ветка препроцессора — #else
```

<a id="sym-2064086"></a>

## XMVector4EqualInt

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9579 · function

```
XMFINLINE BOOL XMVector4EqualInt(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 9579–9593

```
9585 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9586   Возвращает (((V1.vector4_u32[0] == V2.vector4_u32[0]) && (V1.vector4_u32[1] == V2.vector4_u32[1]) && (V1.vector4_u32[2] == V2.vector4_u32[2]) && (V1.vector4_u32[3] == V2.vector4_u32[3])) != 0)
9587   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9588     Объявляет — __m128i vTemp = _mm_cmpeq_epi32(reinterpret_cast<const __m128i *>(&V1)[0],reinterpret_cast<const __m128i *>(&V2)[0]);
9589     Возвращает ((_mm_movemask_ps(reinterpret_cast<const __m128 *>(&vTemp)[0])==0xf) != 0)
9590     Ветка препроцессора — #else
9591       Возвращает XMComparisonAllTrue(XMVector4EqualIntR(V1, V2))
```

<a id="sym-2064087"></a>

## XMVector4EqualIntR

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9597 · function

```
XMFINLINE UINT XMVector4EqualIntR(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 9597–9636

```
9603 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9604   Объявляет — UINT CR = 0;
9605   Если (V1.vector4_u32[0] == V2.vector4_u32[0] && V1.vector4_u32[1] == V2.vector4_u32[1] && V1.vector4_u32[2] == V2.vector4_u32[2] && V1.vector4_u32[3] == V2.vector4_u32[3])
9610     Записывает в CR значение XM_CRMASK_CR6TRUE
9612   Иначе
9612     Если (V1.vector4_u32[0] != V2.vector4_u32[0] && V1.vector4_u32[1] != V2.vector4_u32[1] && V1.vector4_u32[2] != V2.vector4_u32[2] && V1.vector4_u32[3] != V2.vector4_u32[3])
9617       Записывает в CR значение XM_CRMASK_CR6FALSE
9619   Возвращает CR
9621   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9622     Объявляет — __m128i vTemp = _mm_cmpeq_epi32(reinterpret_cast<const __m128i *>(&V1)[0],reinterpret_cast<const __m128i *>(&V2)[0]);
9623     Объявляет — int iTest = _mm_movemask_ps(reinterpret_cast<const __m128 *>(&vTemp)[0]);
9624     Объявляет — UINT CR = 0;
9625     Если (iTest==0xf)
9627       Записывает в CR значение XM_CRMASK_CR6TRUE
9629     Иначе
9629       Если (iTest==0)
9631         Записывает в CR значение XM_CRMASK_CR6FALSE
9633     Возвращает CR
9634     Ветка препроцессора — #else
```

<a id="sym-2064088"></a>

## XMVector4NearEqual

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9638 · function

```
XMFINLINE BOOL XMVector4NearEqual(FXMVECTOR V1,FXMVECTOR V2,FXMVECTOR Epsilon)
```

AST · строки 9638–9667

```
9645 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9646   Объявляет — FLOAT dx, dy, dz, dw;
9648   Записывает в dx значение fabsf(V1.vector4_f32[0]-V2.vector4_f32[0])
9649   Записывает в dy значение fabsf(V1.vector4_f32[1]-V2.vector4_f32[1])
9650   Записывает в dz значение fabsf(V1.vector4_f32[2]-V2.vector4_f32[2])
9651   Записывает в dw значение fabsf(V1.vector4_f32[3]-V2.vector4_f32[3])
9652   Возвращает (((dx <= Epsilon.vector4_f32[0]) && (dy <= Epsilon.vector4_f32[1]) && (dz <= Epsilon.vector4_f32[2]) && (dw <= Epsilon.vector4_f32[3])) != 0)
9656   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9658     Объявляет — XMVECTOR vDelta = _mm_sub_ps(V1,V2);
9660     Объявляет — XMVECTOR vTemp = _mm_setzero_ps();
9661     Записывает в vTemp значение _mm_sub_ps(vTemp,vDelta)
9662     Записывает в vTemp значение _mm_max_ps(vTemp,vDelta)
9663     Записывает в vTemp значение _mm_cmple_ps(vTemp,Epsilon)
9664     Возвращает ((_mm_movemask_ps(vTemp)==0xf) != 0)
9665     Ветка препроцессора — #else
```

<a id="sym-2064089"></a>

## XMVector4NotEqual

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9671 · function

```
XMFINLINE BOOL XMVector4NotEqual(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 9671–9685

```
9677 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9678   Возвращает (((V1.vector4_f32[0] != V2.vector4_f32[0]) || (V1.vector4_f32[1] != V2.vector4_f32[1]) || (V1.vector4_f32[2] != V2.vector4_f32[2]) || (V1.vector4_f32[3] != V2.vector4_f32[3])) != 0)
9679   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9680     Объявляет — XMVECTOR vTemp = _mm_cmpneq_ps(V1,V2);
9681     Возвращает ((_mm_movemask_ps(vTemp)) != 0)
9682     Ветка препроцессора — #else
9683       Возвращает XMComparisonAnyFalse(XMVector4EqualR(V1, V2))
```

<a id="sym-2064090"></a>

## XMVector4NotEqualInt

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9689 · function

```
XMFINLINE BOOL XMVector4NotEqualInt(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 9689–9703

```
9695 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9696   Возвращает (((V1.vector4_u32[0] != V2.vector4_u32[0]) || (V1.vector4_u32[1] != V2.vector4_u32[1]) || (V1.vector4_u32[2] != V2.vector4_u32[2]) || (V1.vector4_u32[3] != V2.vector4_u32[3])) != 0)
9697   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9698     Объявляет — __m128i vTemp = _mm_cmpeq_epi32(reinterpret_cast<const __m128i *>(&V1)[0],reinterpret_cast<const __m128i *>(&V2)[0]);
9699     Возвращает ((_mm_movemask_ps(reinterpret_cast<const __m128 *>(&vTemp)[0])!=0xF) != 0)
9700     Ветка препроцессора — #else
9701       Возвращает XMComparisonAnyFalse(XMVector4EqualIntR(V1, V2))
```

<a id="sym-2064091"></a>

## XMVector4Greater

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9707 · function

```
XMFINLINE BOOL XMVector4Greater(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 9707–9721

```
9713 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9714   Возвращает (((V1.vector4_f32[0] > V2.vector4_f32[0]) && (V1.vector4_f32[1] > V2.vector4_f32[1]) && (V1.vector4_f32[2] > V2.vector4_f32[2]) && (V1.vector4_f32[3] > V2.vector4_f32[3])) != 0)
9715   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9716     Объявляет — XMVECTOR vTemp = _mm_cmpgt_ps(V1,V2);
9717     Возвращает ((_mm_movemask_ps(vTemp)==0x0f) != 0)
9718     Ветка препроцессора — #else
9719       Возвращает XMComparisonAllTrue(XMVector4GreaterR(V1, V2))
```

<a id="sym-2064092"></a>

## XMVector4GreaterR

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9725 · function

```
XMFINLINE UINT XMVector4GreaterR(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 9725–9763

```
9731 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9732   Объявляет — UINT CR = 0;
9733   Если (V1.vector4_f32[0] > V2.vector4_f32[0] && V1.vector4_f32[1] > V2.vector4_f32[1] && V1.vector4_f32[2] > V2.vector4_f32[2] && V1.vector4_f32[3] > V2.vector4_f32[3])
9738     Записывает в CR значение XM_CRMASK_CR6TRUE
9740   Иначе
9740     Если (V1.vector4_f32[0] <= V2.vector4_f32[0] && V1.vector4_f32[1] <= V2.vector4_f32[1] && V1.vector4_f32[2] <= V2.vector4_f32[2] && V1.vector4_f32[3] <= V2.vector4_f32[3])
9745       Записывает в CR значение XM_CRMASK_CR6FALSE
9747   Возвращает CR
9749   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9750     Объявляет — UINT CR = 0;
9751     Объявляет — XMVECTOR vTemp = _mm_cmpgt_ps(V1,V2);
9752     Объявляет — int iTest = _mm_movemask_ps(vTemp);
9753     Если (iTest==0xf)
9754       Записывает в CR значение XM_CRMASK_CR6TRUE
9756     Иначе
9756       Если (!iTest)
9758         Записывает в CR значение XM_CRMASK_CR6FALSE
9760     Возвращает CR
9761     Ветка препроцессора — #else
```

<a id="sym-2064093"></a>

## XMVector4GreaterOrEqual

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9767 · function

```
XMFINLINE BOOL XMVector4GreaterOrEqual(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 9767–9781

```
9773 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9774   Возвращает (((V1.vector4_f32[0] >= V2.vector4_f32[0]) && (V1.vector4_f32[1] >= V2.vector4_f32[1]) && (V1.vector4_f32[2] >= V2.vector4_f32[2]) && (V1.vector4_f32[3] >= V2.vector4_f32[3])) != 0)
9775   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9776     Объявляет — XMVECTOR vTemp = _mm_cmpge_ps(V1,V2);
9777     Возвращает ((_mm_movemask_ps(vTemp)==0x0f) != 0)
9778     Ветка препроцессора — #else
9779       Возвращает XMComparisonAllTrue(XMVector4GreaterOrEqualR(V1, V2))
```

<a id="sym-2064094"></a>

## XMVector4GreaterOrEqualR

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9785 · function

```
XMFINLINE UINT XMVector4GreaterOrEqualR(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 9785–9824

```
9791 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9792   Объявляет — UINT CR = 0;
9793   Если ((V1.vector4_f32[0] >= V2.vector4_f32[0]) && (V1.vector4_f32[1] >= V2.vector4_f32[1]) && (V1.vector4_f32[2] >= V2.vector4_f32[2]) && (V1.vector4_f32[3] >= V2.vector4_f32[3]))
9798     Записывает в CR значение XM_CRMASK_CR6TRUE
9800   Иначе
9800     Если ((V1.vector4_f32[0] < V2.vector4_f32[0]) && (V1.vector4_f32[1] < V2.vector4_f32[1]) && (V1.vector4_f32[2] < V2.vector4_f32[2]) && (V1.vector4_f32[3] < V2.vector4_f32[3]))
9805       Записывает в CR значение XM_CRMASK_CR6FALSE
9807   Возвращает CR
9809   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9810     Объявляет — UINT CR = 0;
9811     Объявляет — XMVECTOR vTemp = _mm_cmpge_ps(V1,V2);
9812     Объявляет — int iTest = _mm_movemask_ps(vTemp);
9813     Если (iTest==0x0f)
9815       Записывает в CR значение XM_CRMASK_CR6TRUE
9817     Иначе
9817       Если (!iTest)
9819         Записывает в CR значение XM_CRMASK_CR6FALSE
9821     Возвращает CR
9822     Ветка препроцессора — #else
```

<a id="sym-2064095"></a>

## XMVector4Less

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9828 · function

```
XMFINLINE BOOL XMVector4Less(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 9828–9842

```
9834 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9835   Возвращает (((V1.vector4_f32[0] < V2.vector4_f32[0]) && (V1.vector4_f32[1] < V2.vector4_f32[1]) && (V1.vector4_f32[2] < V2.vector4_f32[2]) && (V1.vector4_f32[3] < V2.vector4_f32[3])) != 0)
9836   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9837     Объявляет — XMVECTOR vTemp = _mm_cmplt_ps(V1,V2);
9838     Возвращает ((_mm_movemask_ps(vTemp)==0x0f) != 0)
9839     Ветка препроцессора — #else
9840       Возвращает XMComparisonAllTrue(XMVector4GreaterR(V2, V1))
```

<a id="sym-2064096"></a>

## XMVector4LessOrEqual

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9846 · function

```
XMFINLINE BOOL XMVector4LessOrEqual(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 9846–9860

```
9852 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9853   Возвращает (((V1.vector4_f32[0] <= V2.vector4_f32[0]) && (V1.vector4_f32[1] <= V2.vector4_f32[1]) && (V1.vector4_f32[2] <= V2.vector4_f32[2]) && (V1.vector4_f32[3] <= V2.vector4_f32[3])) != 0)
9854   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9855     Объявляет — XMVECTOR vTemp = _mm_cmple_ps(V1,V2);
9856     Возвращает ((_mm_movemask_ps(vTemp)==0x0f) != 0)
9857     Ветка препроцессора — #else
9858       Возвращает XMComparisonAllTrue(XMVector4GreaterOrEqualR(V2, V1))
```

<a id="sym-2064097"></a>

## XMVector4InBounds

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9864 · function

```
XMFINLINE BOOL XMVector4InBounds(FXMVECTOR V,FXMVECTOR Bounds)
```

AST · строки 9864–9889

```
9870 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9871   Возвращает (((V.vector4_f32[0] <= Bounds.vector4_f32[0] && V.vector4_f32[0] >= -Bounds.vector4_f32[0]) && (V.vector4_f32[1] <= Bounds.vector4_f32[1] && V.vector4_f32[1] >= -Bounds.vector4_f32[1]) && (V.vector4_f32[2] <= Bounds.vector4_f32[2] && V.vector4_f32[2] >= -Bounds.vector4_f32[2]) && (V.vector4_f32[3] <= Bounds.vector4_f32[3] && V.vector4_f32[3] >= -Bounds.vector4_f32[3])) != 0)
9875   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9877     Объявляет — XMVECTOR vTemp1 = _mm_cmple_ps(V,Bounds);
9879     Объявляет — XMVECTOR vTemp2 = _mm_mul_ps(Bounds,g_XMNegativeOne);
9881     Записывает в vTemp2 значение _mm_cmple_ps(vTemp2,V)
9883     Записывает в vTemp1 значение _mm_and_ps(vTemp1,vTemp2)
9885     Возвращает ((_mm_movemask_ps(vTemp1)==0x0f) != 0)
9886     Ветка препроцессора — #else
9887       Возвращает XMComparisonAllInBounds(XMVector4InBoundsR(V, Bounds))
```

<a id="sym-2064098"></a>

## XMVector4InBoundsR

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9893 · function

```
XMFINLINE UINT XMVector4InBoundsR(FXMVECTOR V,FXMVECTOR Bounds)
```

AST · строки 9893–9924

```
9899 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9901   Объявляет — UINT CR = 0;
9902   Если ((V.vector4_f32[0] <= Bounds.vector4_f32[0] && V.vector4_f32[0] >= -Bounds.vector4_f32[0]) && (V.vector4_f32[1] <= Bounds.vector4_f32[1] && V.vector4_f32[1] >= -Bounds.vector4_f32[1]) && (V.vector4_f32[2] <= Bounds.vector4_f32[2] && V.vector4_f32[2] >= -Bounds.vector4_f32[2]) && (V.vector4_f32[3] <= Bounds.vector4_f32[3] && V.vector4_f32[3] >= -Bounds.vector4_f32[3]))
9907     Записывает в CR значение XM_CRMASK_CR6BOUNDS
9909   Возвращает CR
9911   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9913     Объявляет — XMVECTOR vTemp1 = _mm_cmple_ps(V,Bounds);
9915     Объявляет — XMVECTOR vTemp2 = _mm_mul_ps(Bounds,g_XMNegativeOne);
9917     Записывает в vTemp2 значение _mm_cmple_ps(vTemp2,V)
9919     Записывает в vTemp1 значение _mm_and_ps(vTemp1,vTemp2)
9921     Возвращает (_mm_movemask_ps(vTemp1)==0x0f) ? XM_CRMASK_CR6BOUNDS : 0
9922     Ветка препроцессора — #else
```

<a id="sym-2064099"></a>

## XMVector4IsNaN

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9928 · function

```
XMFINLINE BOOL XMVector4IsNaN(FXMVECTOR V)
```

AST · строки 9928–9945

```
9933 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9934   Возвращает (XMISNAN(V.vector4_f32[0]) || XMISNAN(V.vector4_f32[1]) || XMISNAN(V.vector4_f32[2]) || XMISNAN(V.vector4_f32[3]))
9938   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9940     Объявляет — XMVECTOR vTempNan = _mm_cmpneq_ps(V,V);
9942     Возвращает (_mm_movemask_ps(vTempNan)!=0)
9943     Ветка препроцессора — #else
```

<a id="sym-2064100"></a>

## XMVector4IsInfinite

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9949 · function

```
XMFINLINE BOOL XMVector4IsInfinite(FXMVECTOR V)
```

AST · строки 9949–9970

```
9954 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9956   Возвращает (XMISINF(V.vector4_f32[0]) || XMISINF(V.vector4_f32[1]) || XMISINF(V.vector4_f32[2]) || XMISINF(V.vector4_f32[3]))
9961   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9963     Объявляет — XMVECTOR vTemp = _mm_and_ps(V,g_XMAbsMask);
9965     Записывает в vTemp значение _mm_cmpeq_ps(vTemp,g_XMInfinity)
9967     Возвращает (_mm_movemask_ps(vTemp) != 0)
9968     Ветка препроцессора — #else
```

<a id="sym-2064101"></a>

## XMVector4Dot

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 9978 · function

```
XMFINLINE XMVECTOR XMVector4Dot(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 9978–10005

```
9984 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
9986   Объявляет — XMVECTOR Result;
9988   Записывает в Result.vector4_f32[0] значение Result.vector4_f32[1] = Result.vector4_f32[2] = Result.vector4_f32[3] = V1.vector4_f32[0] * V2.vector4_f32[0] + V1.vector4_f32[1] * V2.vector4_f32[1] + V1.vector4_f32[2] * V2.vector4_f32[2] + V1.vector4_f32[3] * V2.vector4_f32[3]
9993   Возвращает Result
9995   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
9996     Объявляет — XMVECTOR vTemp2 = V2;
9997     Объявляет — XMVECTOR vTemp = _mm_mul_ps(V1,vTemp2);
9998     Записывает в vTemp2 значение _mm_shuffle_ps(vTemp2,vTemp,_MM_SHUFFLE(1,0,0,0))
9999     Записывает в vTemp2 значение _mm_add_ps(vTemp2,vTemp)
10000     Записывает в vTemp значение _mm_shuffle_ps(vTemp,vTemp2,_MM_SHUFFLE(0,3,0,0))
10001     Записывает в vTemp значение _mm_add_ps(vTemp,vTemp2)
10002     Возвращает _mm_shuffle_ps(vTemp,vTemp,_MM_SHUFFLE(2,2,2,2))
10003     Ветка препроцессора — #else
```

<a id="sym-2064102"></a>

## XMVector4Cross

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10009 · function

```
XMFINLINE XMVECTOR XMVector4Cross(FXMVECTOR V1,FXMVECTOR V2,FXMVECTOR V3)
```

AST · строки 10009–10069

```
10016 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10017   Объявляет — XMVECTOR Result;
10019   Записывает в Result.vector4_f32[0] значение (((V2.vector4_f32[2]*V3.vector4_f32[3])-(V2.vector4_f32[3]*V3.vector4_f32[2]))*V1.vector4_f32[1])-(((V2.vector4_f32[1]*V3.vector4_f32[3])-(V2.vector4_f32[3]*V3.vector4_f32[1]))*V1.vector4_f32[2])+(((V2.vector4_f32[1]*V3.vector4_f32[2])-(V2.vector4_f32[2]*V3.vector4_f32[1]))*V1.vector4_f32[3])
10020   Записывает в Result.vector4_f32[1] значение (((V2.vector4_f32[3]*V3.vector4_f32[2])-(V2.vector4_f32[2]*V3.vector4_f32[3]))*V1.vector4_f32[0])-(((V2.vector4_f32[3]*V3.vector4_f32[0])-(V2.vector4_f32[0]*V3.vector4_f32[3]))*V1.vector4_f32[2])+(((V2.vector4_f32[2]*V3.vector4_f32[0])-(V2.vector4_f32[0]*V3.vector4_f32[2]))*V1.vector4_f32[3])
10021   Записывает в Result.vector4_f32[2] значение (((V2.vector4_f32[1]*V3.vector4_f32[3])-(V2.vector4_f32[3]*V3.vector4_f32[1]))*V1.vector4_f32[0])-(((V2.vector4_f32[0]*V3.vector4_f32[3])-(V2.vector4_f32[3]*V3.vector4_f32[0]))*V1.vector4_f32[1])+(((V2.vector4_f32[0]*V3.vector4_f32[1])-(V2.vector4_f32[1]*V3.vector4_f32[0]))*V1.vector4_f32[3])
10022   Записывает в Result.vector4_f32[3] значение (((V2.vector4_f32[2]*V3.vector4_f32[1])-(V2.vector4_f32[1]*V3.vector4_f32[2]))*V1.vector4_f32[0])-(((V2.vector4_f32[2]*V3.vector4_f32[0])-(V2.vector4_f32[0]*V3.vector4_f32[2]))*V1.vector4_f32[1])+(((V2.vector4_f32[1]*V3.vector4_f32[0])-(V2.vector4_f32[0]*V3.vector4_f32[1]))*V1.vector4_f32[2])
10023   Возвращает Result
10025   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10027     Объявляет — XMVECTOR vResult = _mm_shuffle_ps(V2,V2,_MM_SHUFFLE(2,1,3,2));
10028     Объявляет — XMVECTOR vTemp3 = _mm_shuffle_ps(V3,V3,_MM_SHUFFLE(1,3,2,3));
10029     Записывает в vResult значение _mm_mul_ps(vResult,vTemp3)
10031     Объявляет — XMVECTOR vTemp2 = _mm_shuffle_ps(V2,V2,_MM_SHUFFLE(1,3,2,3));
10032     Записывает в vTemp3 значение _mm_shuffle_ps(vTemp3,vTemp3,_MM_SHUFFLE(1,3,0,1))
10033     Записывает в vTemp2 значение _mm_mul_ps(vTemp2,vTemp3)
10034     Записывает в vResult значение _mm_sub_ps(vResult,vTemp2)
10036     Объявляет — XMVECTOR vTemp1 = _mm_shuffle_ps(V1,V1,_MM_SHUFFLE(0,0,0,1));
10037     Записывает в vResult значение _mm_mul_ps(vResult,vTemp1)
10040     Записывает в vTemp2 значение _mm_shuffle_ps(V2,V2,_MM_SHUFFLE(2,0,3,1))
10041     Записывает в vTemp3 значение _mm_shuffle_ps(V3,V3,_MM_SHUFFLE(0,3,0,3))
10042     Записывает в vTemp3 значение _mm_mul_ps(vTemp3,vTemp2)
10044     Записывает в vTemp2 значение _mm_shuffle_ps(vTemp2,vTemp2,_MM_SHUFFLE(2,1,2,1))
10045     Записывает в vTemp1 значение _mm_shuffle_ps(V3,V3,_MM_SHUFFLE(2,0,3,1))
10046     Записывает в vTemp2 значение _mm_mul_ps(vTemp2,vTemp1)
10047     Записывает в vTemp3 значение _mm_sub_ps(vTemp3,vTemp2)
10049     Записывает в vTemp1 значение _mm_shuffle_ps(V1,V1,_MM_SHUFFLE(1,1,2,2))
10050     Записывает в vTemp1 значение _mm_mul_ps(vTemp1,vTemp3)
10051     Записывает в vResult значение _mm_sub_ps(vResult,vTemp1)
10054     Записывает в vTemp2 значение _mm_shuffle_ps(V2,V2,_MM_SHUFFLE(1,0,2,1))
10055     Записывает в vTemp3 значение _mm_shuffle_ps(V3,V3,_MM_SHUFFLE(0,1,0,2))
10056     Записывает в vTemp3 значение _mm_mul_ps(vTemp3,vTemp2)
10058     Записывает в vTemp2 значение _mm_shuffle_ps(vTemp2,vTemp2,_MM_SHUFFLE(2,0,2,1))
10059     Записывает в vTemp1 значение _mm_shuffle_ps(V3,V3,_MM_SHUFFLE(1,0,2,1))
10060     Записывает в vTemp1 значение _mm_mul_ps(vTemp1,vTemp2)
10061     Записывает в vTemp3 значение _mm_sub_ps(vTemp3,vTemp1)
10063     Записывает в vTemp1 значение _mm_shuffle_ps(V1,V1,_MM_SHUFFLE(2,3,3,3))
10064     Записывает в vTemp3 значение _mm_mul_ps(vTemp3,vTemp1)
10065     Записывает в vResult значение _mm_add_ps(vResult,vTemp3)
10066     Возвращает vResult
10067     Ветка препроцессора — #else
```

<a id="sym-2064103"></a>

## XMVector4LengthSq

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10073 · function

```
XMFINLINE XMVECTOR XMVector4LengthSq(FXMVECTOR V)
```

Возвращает результат XMVector4Dot с аргументами V, V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10073–10079

```
10078 Возвращает XMVector4Dot(V, V)
```

<a id="sym-2064104"></a>

## XMVector4ReciprocalLengthEst

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10083 · function

```
XMFINLINE XMVECTOR XMVector4ReciprocalLengthEst(FXMVECTOR V)
```

AST · строки 10083–10117

```
10088 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10090   Объявляет — XMVECTOR Result;
10092   Записывает в Result значение XMVector4LengthSq(V)
10093   Записывает в Result значение XMVectorReciprocalSqrtEst(Result)
10095   Возвращает Result
10097   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10099     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
10101     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(3,2,3,2));
10103     Записывает в vLengthSq значение _mm_add_ps(vLengthSq,vTemp)
10105     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,0,0,0))
10107     Записывает в vTemp значение _mm_shuffle_ps(vTemp,vLengthSq,_MM_SHUFFLE(3,3,0,0))
10109     Записывает в vLengthSq значение _mm_add_ps(vLengthSq,vTemp)
10111     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(2,2,2,2))
10113     Записывает в vLengthSq значение _mm_rsqrt_ps(vLengthSq)
10114     Возвращает vLengthSq
10115     Ветка препроцессора — #else
```

<a id="sym-2064105"></a>

## XMVector4ReciprocalLength

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10121 · function

```
XMFINLINE XMVECTOR XMVector4ReciprocalLength(FXMVECTOR V)
```

AST · строки 10121–10157

```
10126 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10128   Объявляет — XMVECTOR Result;
10130   Записывает в Result значение XMVector4LengthSq(V)
10131   Записывает в Result значение XMVectorReciprocalSqrt(Result)
10133   Возвращает Result
10135   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10137     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
10139     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(3,2,3,2));
10141     Записывает в vLengthSq значение _mm_add_ps(vLengthSq,vTemp)
10143     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,0,0,0))
10145     Записывает в vTemp значение _mm_shuffle_ps(vTemp,vLengthSq,_MM_SHUFFLE(3,3,0,0))
10147     Записывает в vLengthSq значение _mm_add_ps(vLengthSq,vTemp)
10149     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(2,2,2,2))
10151     Записывает в vLengthSq значение _mm_sqrt_ps(vLengthSq)
10153     Записывает в vLengthSq значение _mm_div_ps(g_XMOne,vLengthSq)
10154     Возвращает vLengthSq
10155     Ветка препроцессора — #else
```

<a id="sym-2064106"></a>

## XMVector4LengthEst

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10161 · function

```
XMFINLINE XMVECTOR XMVector4LengthEst(FXMVECTOR V)
```

AST · строки 10161–10195

```
10166 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10168   Объявляет — XMVECTOR Result;
10170   Записывает в Result значение XMVector4LengthSq(V)
10171   Записывает в Result значение XMVectorSqrtEst(Result)
10173   Возвращает Result
10175   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10177     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
10179     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(3,2,3,2));
10181     Записывает в vLengthSq значение _mm_add_ps(vLengthSq,vTemp)
10183     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,0,0,0))
10185     Записывает в vTemp значение _mm_shuffle_ps(vTemp,vLengthSq,_MM_SHUFFLE(3,3,0,0))
10187     Записывает в vLengthSq значение _mm_add_ps(vLengthSq,vTemp)
10189     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(2,2,2,2))
10191     Записывает в vLengthSq значение _mm_sqrt_ps(vLengthSq)
10192     Возвращает vLengthSq
10193     Ветка препроцессора — #else
```

<a id="sym-2064107"></a>

## XMVector4Length

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10199 · function

```
XMFINLINE XMVECTOR XMVector4Length(FXMVECTOR V)
```

AST · строки 10199–10233

```
10204 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10206   Объявляет — XMVECTOR Result;
10208   Записывает в Result значение XMVector4LengthSq(V)
10209   Записывает в Result значение XMVectorSqrt(Result)
10211   Возвращает Result
10213   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10215     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
10217     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(3,2,3,2));
10219     Записывает в vLengthSq значение _mm_add_ps(vLengthSq,vTemp)
10221     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,0,0,0))
10223     Записывает в vTemp значение _mm_shuffle_ps(vTemp,vLengthSq,_MM_SHUFFLE(3,3,0,0))
10225     Записывает в vLengthSq значение _mm_add_ps(vLengthSq,vTemp)
10227     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(2,2,2,2))
10229     Записывает в vLengthSq значение _mm_sqrt_ps(vLengthSq)
10230     Возвращает vLengthSq
10231     Ветка препроцессора — #else
```

<a id="sym-2064108"></a>

## XMVector4NormalizeEst

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10239 · function

```
XMFINLINE XMVECTOR XMVector4NormalizeEst(FXMVECTOR V)
```

AST · строки 10239–10273

```
10244 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10246   Объявляет — XMVECTOR Result;
10247   Записывает в Result значение XMVector4ReciprocalLength(V)
10248   Записывает в Result значение XMVectorMultiply(V, Result)
10249   Возвращает Result
10251   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10253     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
10255     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(3,2,3,2));
10257     Записывает в vLengthSq значение _mm_add_ps(vLengthSq,vTemp)
10259     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,0,0,0))
10261     Записывает в vTemp значение _mm_shuffle_ps(vTemp,vLengthSq,_MM_SHUFFLE(3,3,0,0))
10263     Записывает в vLengthSq значение _mm_add_ps(vLengthSq,vTemp)
10265     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(2,2,2,2))
10267     Объявляет — XMVECTOR vResult = _mm_rsqrt_ps(vLengthSq);
10269     Записывает в vResult значение _mm_mul_ps(vResult,V)
10270     Возвращает vResult
10271     Ветка препроцессора — #else
```

<a id="sym-2064109"></a>

## XMVector4Normalize

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10277 · function

```
XMFINLINE XMVECTOR XMVector4Normalize(FXMVECTOR V)
```

AST · строки 10277–10335

```
10282 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10283   Объявляет — FLOAT fLength;
10284   Объявляет — XMVECTOR vResult;
10286   Записывает в vResult значение XMVector4Length( V )
10287   Записывает в fLength значение vResult.vector4_f32[0]
10290   Если (fLength > 0)
10291     Записывает в fLength значение 1.0f/fLength
10294   Записывает в vResult.vector4_f32[0] значение V.vector4_f32[0]*fLength
10295   Записывает в vResult.vector4_f32[1] значение V.vector4_f32[1]*fLength
10296   Записывает в vResult.vector4_f32[2] значение V.vector4_f32[2]*fLength
10297   Записывает в vResult.vector4_f32[3] значение V.vector4_f32[3]*fLength
10298   Возвращает vResult
10300   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10302     Объявляет — XMVECTOR vLengthSq = _mm_mul_ps(V,V);
10304     Объявляет — XMVECTOR vTemp = _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(3,2,3,2));
10306     Записывает в vLengthSq значение _mm_add_ps(vLengthSq,vTemp)
10308     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(1,0,0,0))
10310     Записывает в vTemp значение _mm_shuffle_ps(vTemp,vLengthSq,_MM_SHUFFLE(3,3,0,0))
10312     Записывает в vLengthSq значение _mm_add_ps(vLengthSq,vTemp)
10314     Записывает в vLengthSq значение _mm_shuffle_ps(vLengthSq,vLengthSq,_MM_SHUFFLE(2,2,2,2))
10316     Объявляет — XMVECTOR vResult = _mm_sqrt_ps(vLengthSq);
10318     Объявляет — XMVECTOR vZeroMask = _mm_setzero_ps();
10320     Записывает в vZeroMask значение _mm_cmpneq_ps(vZeroMask,vResult)
10323     Записывает в vLengthSq значение _mm_cmpneq_ps(vLengthSq,g_XMInfinity)
10325     Записывает в vResult значение _mm_div_ps(V,vResult)
10327     Записывает в vResult значение _mm_and_ps(vResult,vZeroMask)
10329     Объявляет — XMVECTOR vTemp1 = _mm_andnot_ps(vLengthSq,g_XMQNaN);
10330     Объявляет — XMVECTOR vTemp2 = _mm_and_ps(vResult,vLengthSq);
10331     Записывает в vResult значение _mm_or_ps(vTemp1,vTemp2)
10332     Возвращает vResult
10333     Ветка препроцессора — #else
```

<a id="sym-2064110"></a>

## XMVector4ClampLength

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10339 · function

```
XMFINLINE XMVECTOR XMVector4ClampLength(FXMVECTOR V,FLOAT LengthMin,FLOAT LengthMax)
```

AST · строки 10339–10362

```
10346 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10348   Объявляет — XMVECTOR ClampMax;
10349   Объявляет — XMVECTOR ClampMin;
10351   Записывает в ClampMax значение XMVectorReplicate(LengthMax)
10352   Записывает в ClampMin значение XMVectorReplicate(LengthMin)
10354   Возвращает XMVector4ClampLengthV(V, ClampMin, ClampMax)
10356   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10357     Объявляет — XMVECTOR ClampMax = _mm_set_ps1(LengthMax);
10358     Объявляет — XMVECTOR ClampMin = _mm_set_ps1(LengthMin);
10359     Возвращает XMVector4ClampLengthV(V, ClampMin, ClampMax)
10360     Ветка препроцессора — #elif defined(XM_NO_MISALIGNED_VECTOR_ACCESS)
```

<a id="sym-2064111"></a>

## XMVector4ClampLengthV

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10366 · function

```
XMFINLINE XMVECTOR XMVector4ClampLengthV(FXMVECTOR V,FXMVECTOR LengthMin,FXMVECTOR LengthMax)
```

AST · строки 10366–10469

```
10373 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10375   Объявляет — XMVECTOR ClampLength;
10376   Объявляет — XMVECTOR LengthSq;
10377   Объявляет — XMVECTOR RcpLength;
10378   Объявляет — XMVECTOR Length;
10379   Объявляет — XMVECTOR Normal;
10380   Объявляет — XMVECTOR Zero;
10381   Объявляет — XMVECTOR InfiniteLength;
10382   Объявляет — XMVECTOR ZeroLength;
10383   Объявляет — XMVECTOR Select;
10384   Объявляет — XMVECTOR ControlMax;
10385   Объявляет — XMVECTOR ControlMin;
10386   Объявляет — XMVECTOR Control;
10387   Объявляет — XMVECTOR Result;
10389   Вызывает XMASSERT((LengthMin.vector4_f32[1] == LengthMin.vector4_f32[0]) && (LengthMin.vector4_f32[2] == LengthMin.vector4_f32[0]) && (LengthMin.vector4_f32[3] == LengthMin.vector4_f32[0]))
10390   Вызывает XMASSERT((LengthMax.vector4_f32[1] == LengthMax.vector4_f32[0]) && (LengthMax.vector4_f32[2] == LengthMax.vector4_f32[0]) && (LengthMax.vector4_f32[3] == LengthMax.vector4_f32[0]))
10391   Вызывает XMASSERT(XMVector4GreaterOrEqual(LengthMin, XMVectorZero()))
10392   Вызывает XMASSERT(XMVector4GreaterOrEqual(LengthMax, XMVectorZero()))
10393   Вызывает XMASSERT(XMVector4GreaterOrEqual(LengthMax, LengthMin))
10395   Записывает в LengthSq значение XMVector4LengthSq(V)
10397   Записывает в Zero значение XMVectorZero()
10399   Записывает в RcpLength значение XMVectorReciprocalSqrt(LengthSq)
10401   Записывает в InfiniteLength значение XMVectorEqualInt(LengthSq, g_XMInfinity.v)
10402   Записывает в ZeroLength значение XMVectorEqual(LengthSq, Zero)
10404   Записывает в Normal значение XMVectorMultiply(V, RcpLength)
10406   Записывает в Length значение XMVectorMultiply(LengthSq, RcpLength)
10408   Записывает в Select значение XMVectorEqualInt(InfiniteLength, ZeroLength)
10409   Записывает в Length значение XMVectorSelect(LengthSq, Length, Select)
10410   Записывает в Normal значение XMVectorSelect(LengthSq, Normal, Select)
10412   Записывает в ControlMax значение XMVectorGreater(Length, LengthMax)
10413   Записывает в ControlMin значение XMVectorLess(Length, LengthMin)
10415   Записывает в ClampLength значение XMVectorSelect(Length, LengthMax, ControlMax)
10416   Записывает в ClampLength значение XMVectorSelect(ClampLength, LengthMin, ControlMin)
10418   Записывает в Result значение XMVectorMultiply(Normal, ClampLength)
10421   Записывает в Control значение XMVectorEqualInt(ControlMax, ControlMin)
10422   Записывает в Result значение XMVectorSelect(Result, V, Control)
10424   Возвращает Result
10426   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10427     Объявляет — XMVECTOR ClampLength;
10428     Объявляет — XMVECTOR LengthSq;
10429     Объявляет — XMVECTOR RcpLength;
10430     Объявляет — XMVECTOR Length;
10431     Объявляет — XMVECTOR Normal;
10432     Объявляет — XMVECTOR Zero;
10433     Объявляет — XMVECTOR InfiniteLength;
10434     Объявляет — XMVECTOR ZeroLength;
10435     Объявляет — XMVECTOR Select;
10436     Объявляет — XMVECTOR ControlMax;
10437     Объявляет — XMVECTOR ControlMin;
10438     Объявляет — XMVECTOR Control;
10439     Объявляет — XMVECTOR Result;
10441     Вызывает XMASSERT((XMVectorGetY(LengthMin) == XMVectorGetX(LengthMin)) && (XMVectorGetZ(LengthMin) == XMVectorGetX(LengthMin)) && (XMVectorGetW(LengthMin) == XMVectorGetX(LengthMin)))
10442     Вызывает XMASSERT((XMVectorGetY(LengthMax) == XMVectorGetX(LengthMax)) && (XMVectorGetZ(LengthMax) == XMVectorGetX(LengthMax)) && (XMVectorGetW(LengthMax) == XMVectorGetX(LengthMax)))
10443     Вызывает XMASSERT(XMVector4GreaterOrEqual(LengthMin, g_XMZero))
10444     Вызывает XMASSERT(XMVector4GreaterOrEqual(LengthMax, g_XMZero))
10445     Вызывает XMASSERT(XMVector4GreaterOrEqual(LengthMax, LengthMin))
10447     Записывает в LengthSq значение XMVector4LengthSq(V)
10448     Записывает в Zero значение XMVectorZero()
10449     Записывает в RcpLength значение XMVectorReciprocalSqrt(LengthSq)
10450     Записывает в InfiniteLength значение XMVectorEqualInt(LengthSq, g_XMInfinity)
10451     Записывает в ZeroLength значение XMVectorEqual(LengthSq, Zero)
10452     Записывает в Normal значение _mm_mul_ps(V, RcpLength)
10453     Записывает в Length значение _mm_mul_ps(LengthSq, RcpLength)
10454     Записывает в Select значение XMVectorEqualInt(InfiniteLength, ZeroLength)
10455     Записывает в Length значение XMVectorSelect(LengthSq, Length, Select)
10456     Записывает в Normal значение XMVectorSelect(LengthSq, Normal, Select)
10457     Записывает в ControlMax значение XMVectorGreater(Length, LengthMax)
10458     Записывает в ControlMin значение XMVectorLess(Length, LengthMin)
10459     Записывает в ClampLength значение XMVectorSelect(Length, LengthMax, ControlMax)
10460     Записывает в ClampLength значение XMVectorSelect(ClampLength, LengthMin, ControlMin)
10461     Записывает в Result значение _mm_mul_ps(Normal, ClampLength)
10463     Записывает в Control значение XMVectorEqualInt(ControlMax,ControlMin)
10464     Записывает в Result значение XMVectorSelect(Result,V,Control)
10465     Возвращает Result
10467     Ветка препроцессора — #else
```

<a id="sym-2064112"></a>

## XMVector4Reflect

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10473 · function

```
XMFINLINE XMVECTOR XMVector4Reflect(FXMVECTOR Incident,FXMVECTOR Normal)
```

AST · строки 10473–10499

```
10479 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10481   Объявляет — XMVECTOR Result;
10484   Записывает в Result значение XMVector4Dot(Incident, Normal)
10485   Записывает в Result значение XMVectorAdd(Result, Result)
10486   Записывает в Result значение XMVectorNegativeMultiplySubtract(Result, Normal, Incident)
10488   Возвращает Result
10490   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10492     Объявляет — XMVECTOR Result = XMVector4Dot(Incident,Normal);
10493     Записывает в Result значение _mm_add_ps(Result,Result)
10494     Записывает в Result значение _mm_mul_ps(Result,Normal)
10495     Записывает в Result значение _mm_sub_ps(Incident,Result)
10496     Возвращает Result
10497     Ветка препроцессора — #else
```

<a id="sym-2064113"></a>

## XMVector4Refract

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10503 · function

```
XMFINLINE XMVECTOR XMVector4Refract(FXMVECTOR Incident,FXMVECTOR Normal,FLOAT RefractionIndex)
```

AST · строки 10503–10521

```
10510 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10512   Объявляет — XMVECTOR Index;
10513   Записывает в Index значение XMVectorReplicate(RefractionIndex)
10514   Возвращает XMVector4RefractV(Incident, Normal, Index)
10516   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10517     Объявляет — XMVECTOR Index = _mm_set_ps1(RefractionIndex);
10518     Возвращает XMVector4RefractV(Incident,Normal,Index)
10519     Ветка препроцессора — #elif defined(XM_NO_MISALIGNED_VECTOR_ACCESS)
```

<a id="sym-2064114"></a>

## XMVector4RefractV

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10525 · function

```
XMFINLINE XMVECTOR XMVector4RefractV(FXMVECTOR Incident,FXMVECTOR Normal,FXMVECTOR RefractionIndex)
```

AST с фрагментами · строки 10525–10601

```
10532 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10534   Объявляет — XMVECTOR IDotN;
10535   Объявляет — XMVECTOR R;
10536   Объявляет — CONST XMVECTOR Zero = XMVectorZero();
10541   Записывает в IDotN значение XMVector4Dot(Incident, Normal)
10544   Записывает в R значение XMVectorNegativeMultiplySubtract(IDotN, IDotN, g_XMOne.v)
10545   Записывает в R значение XMVectorMultiply(R, RefractionIndex)
10546   Записывает в R значение XMVectorNegativeMultiplySubtract(R, RefractionIndex, g_XMOne.v)
10548   Если (XMVector4LessOrEqual(R, Zero))
10551     Возвращает Zero
10553   Иначе
10555     Объявляет — XMVECTOR Result;
10558     Записывает в R значение XMVectorSqrt(R)
10559     Записывает в R значение XMVectorMultiplyAdd(RefractionIndex, IDotN, R)
10562     Записывает в Result значение XMVectorMultiply(RefractionIndex, Incident)
10563     Записывает в Result значение XMVectorNegativeMultiplySubtract(Normal, R, Result)
10565     Возвращает Result
10568   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10572     Объявляет — XMVECTOR IDotN = XMVector4Dot(Incident,Normal);
10575     Объявляет — XMVECTOR R = _mm_mul_ps(IDotN,IDotN);
10576     Записывает в R значение _mm_sub_ps(g_XMOne,R)
10577     Записывает в R значение _mm_mul_ps(R, RefractionIndex)
10578     Записывает в R значение _mm_mul_ps(R, RefractionIndex)
10579     Записывает в R значение _mm_sub_ps(g_XMOne,R)
10581     Объявляет — XMVECTOR vResult = _mm_cmple_ps(R,g_XMZero);
10582     Если (_mm_movemask_ps(vResult)==0x0f)
10585       Записывает в vResult значение g_XMZero
10587     Иначе
10590       Записывает в R значение _mm_sqrt_ps(R)
10591       Записывает в vResult значение _mm_mul_ps(RefractionIndex, IDotN)
10592       Записывает в R значение _mm_add_ps(R,vResult)
10594       Записывает в vResult значение _mm_mul_ps(RefractionIndex, Incident)
10595       Записывает в R значение _mm_mul_ps(R,Normal)
10596       Записывает в vResult значение _mm_sub_ps(vResult,R)
10598     Возвращает vResult
10599     Ветка препроцессора — #else
```

<a id="sym-2064115"></a>

## XMVector4Orthogonal

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10605 · function

```
XMFINLINE XMVECTOR XMVector4Orthogonal(FXMVECTOR V)
```

AST · строки 10605–10626

```
10610 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10612   Объявляет — XMVECTOR Result;
10613   Записывает в Result.vector4_f32[0] значение V.vector4_f32[2]
10614   Записывает в Result.vector4_f32[1] значение V.vector4_f32[3]
10615   Записывает в Result.vector4_f32[2] значение -V.vector4_f32[0]
10616   Записывает в Result.vector4_f32[3] значение -V.vector4_f32[1]
10617   Возвращает Result
10619   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10620     Объявляет — static const XMVECTORF32 FlipZW = {1.0f,1.0f,-1.0f,-1.0f};
10621     Объявляет — XMVECTOR vResult = _mm_shuffle_ps(V,V,_MM_SHUFFLE(1,0,3,2));
10622     Записывает в vResult значение _mm_mul_ps(vResult,FlipZW)
10623     Возвращает vResult
10624     Ветка препроцессора — #else
```

<a id="sym-2064116"></a>

## XMVector4AngleBetweenNormalsEst

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10630 · function

```
XMFINLINE XMVECTOR XMVector4AngleBetweenNormalsEst(FXMVECTOR N1,FXMVECTOR N2)
```

AST · строки 10630–10659

```
10636 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10638   Объявляет — XMVECTOR NegativeOne;
10639   Объявляет — XMVECTOR One;
10640   Объявляет — XMVECTOR Result;
10642   Записывает в Result значение XMVector4Dot(N1, N2)
10643   Записывает в NegativeOne значение XMVectorSplatConstant(-1, 0)
10644   Записывает в One значение XMVectorSplatOne()
10645   Записывает в Result значение XMVectorClamp(Result, NegativeOne, One)
10646   Записывает в Result значение XMVectorACosEst(Result)
10648   Возвращает Result
10650   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10651     Объявляет — XMVECTOR vResult = XMVector4Dot(N1,N2);
10653     Записывает в vResult значение _mm_max_ps(vResult,g_XMNegativeOne)
10654     Записывает в vResult значение _mm_min_ps(vResult,g_XMOne)
10654     Операция — ;
10655     Записывает в vResult значение XMVectorACosEst(vResult)
10656     Возвращает vResult
10657     Ветка препроцессора — #else
```

<a id="sym-2064117"></a>

## XMVector4AngleBetweenNormals

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10663 · function

```
XMFINLINE XMVECTOR XMVector4AngleBetweenNormals(FXMVECTOR N1,FXMVECTOR N2)
```

AST · строки 10663–10692

```
10669 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10671   Объявляет — XMVECTOR NegativeOne;
10672   Объявляет — XMVECTOR One;
10673   Объявляет — XMVECTOR Result;
10675   Записывает в Result значение XMVector4Dot(N1, N2)
10676   Записывает в NegativeOne значение XMVectorSplatConstant(-1, 0)
10677   Записывает в One значение XMVectorSplatOne()
10678   Записывает в Result значение XMVectorClamp(Result, NegativeOne, One)
10679   Записывает в Result значение XMVectorACos(Result)
10681   Возвращает Result
10683   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10684     Объявляет — XMVECTOR vResult = XMVector4Dot(N1,N2);
10686     Записывает в vResult значение _mm_max_ps(vResult,g_XMNegativeOne)
10687     Записывает в vResult значение _mm_min_ps(vResult,g_XMOne)
10687     Операция — ;
10688     Записывает в vResult значение XMVectorACos(vResult)
10689     Возвращает vResult
10690     Ветка препроцессора — #else
```

<a id="sym-2064118"></a>

## XMVector4AngleBetweenVectors

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10696 · function

```
XMFINLINE XMVECTOR XMVector4AngleBetweenVectors(FXMVECTOR V1,FXMVECTOR V2)
```

AST · строки 10696–10746

```
10702 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10704   Объявляет — XMVECTOR L1;
10705   Объявляет — XMVECTOR L2;
10706   Объявляет — XMVECTOR Dot;
10707   Объявляет — XMVECTOR CosAngle;
10708   Объявляет — XMVECTOR NegativeOne;
10709   Объявляет — XMVECTOR One;
10710   Объявляет — XMVECTOR Result;
10712   Записывает в L1 значение XMVector4ReciprocalLength(V1)
10713   Записывает в L2 значение XMVector4ReciprocalLength(V2)
10715   Записывает в Dot значение XMVector4Dot(V1, V2)
10717   Записывает в L1 значение XMVectorMultiply(L1, L2)
10719   Записывает в CosAngle значение XMVectorMultiply(Dot, L1)
10720   Записывает в NegativeOne значение XMVectorSplatConstant(-1, 0)
10721   Записывает в One значение XMVectorSplatOne()
10722   Записывает в CosAngle значение XMVectorClamp(CosAngle, NegativeOne, One)
10724   Записывает в Result значение XMVectorACos(CosAngle)
10726   Возвращает Result
10728   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10729     Объявляет — XMVECTOR L1;
10730     Объявляет — XMVECTOR L2;
10731     Объявляет — XMVECTOR Dot;
10732     Объявляет — XMVECTOR CosAngle;
10733     Объявляет — XMVECTOR Result;
10735     Записывает в L1 значение XMVector4ReciprocalLength(V1)
10736     Записывает в L2 значение XMVector4ReciprocalLength(V2)
10737     Записывает в Dot значение XMVector4Dot(V1, V2)
10738     Записывает в L1 значение _mm_mul_ps(L1,L2)
10739     Записывает в CosAngle значение _mm_mul_ps(Dot,L1)
10740     Записывает в CosAngle значение XMVectorClamp(CosAngle, g_XMNegativeOne, g_XMOne)
10741     Записывает в Result значение XMVectorACos(CosAngle)
10742     Возвращает Result
10744     Ветка препроцессора — #else
```

<a id="sym-2064119"></a>

## XMVector4Transform

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10750 · function

```
XMFINLINE XMVECTOR XMVector4Transform(FXMVECTOR V,CXMMATRIX M)
```

AST · строки 10750–10787

```
10756 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10757   Объявляет — FLOAT fX = (M.m[0][0]*V.vector4_f32[0])+(M.m[1][0]*V.vector4_f32[1])+(M.m[2][0]*V.vector4_f32[2])+(M.m[3][0]*V.vector4_f32[3]);
10758   Объявляет — FLOAT fY = (M.m[0][1]*V.vector4_f32[0])+(M.m[1][1]*V.vector4_f32[1])+(M.m[2][1]*V.vector4_f32[2])+(M.m[3][1]*V.vector4_f32[3]);
10759   Объявляет — FLOAT fZ = (M.m[0][2]*V.vector4_f32[0])+(M.m[1][2]*V.vector4_f32[1])+(M.m[2][2]*V.vector4_f32[2])+(M.m[3][2]*V.vector4_f32[3]);
10760   Объявляет — FLOAT fW = (M.m[0][3]*V.vector4_f32[0])+(M.m[1][3]*V.vector4_f32[1])+(M.m[2][3]*V.vector4_f32[2])+(M.m[3][3]*V.vector4_f32[3]);
10761   Объявляет — XMVECTOR vResult = { fX, fY, fZ, fW };
10767   Возвращает vResult
10769   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10771     Объявляет — XMVECTOR vTempX = _mm_shuffle_ps(V,V,_MM_SHUFFLE(0,0,0,0));
10772     Объявляет — XMVECTOR vTempY = _mm_shuffle_ps(V,V,_MM_SHUFFLE(1,1,1,1));
10773     Объявляет — XMVECTOR vTempZ = _mm_shuffle_ps(V,V,_MM_SHUFFLE(2,2,2,2));
10774     Объявляет — XMVECTOR vTempW = _mm_shuffle_ps(V,V,_MM_SHUFFLE(3,3,3,3));
10776     Записывает в vTempX значение _mm_mul_ps(vTempX,M.r[0])
10777     Записывает в vTempY значение _mm_mul_ps(vTempY,M.r[1])
10778     Записывает в vTempZ значение _mm_mul_ps(vTempZ,M.r[2])
10779     Записывает в vTempW значение _mm_mul_ps(vTempW,M.r[3])
10781     Записывает в vTempX значение _mm_add_ps(vTempX,vTempY)
10782     Записывает в vTempZ значение _mm_add_ps(vTempZ,vTempW)
10783     Записывает в vTempX значение _mm_add_ps(vTempX,vTempZ)
10784     Возвращает vTempX
10785     Ветка препроцессора — #else
```

<a id="sym-2064120"></a>

## XMVector4TransformStream

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10791 · function

```
XMINLINE XMFLOAT4 * XMVector4TransformStream(XMFLOAT4 * pOutputStream,UINT OutputStride,CONST XMFLOAT4 * pInputStream,UINT InputStride,UINT VectorCount,CXMMATRIX M)
```

AST · строки 10791–10873

```
10801 Ветка препроцессора — #if defined(_XM_NO_INTRINSICS_)
10803   Объявляет — XMVECTOR V;
10804   Объявляет — XMVECTOR X;
10805   Объявляет — XMVECTOR Y;
10806   Объявляет — XMVECTOR Z;
10807   Объявляет — XMVECTOR W;
10808   Объявляет — XMVECTOR Result;
10809   Объявляет — UINT i;
10810   Объявляет — BYTE* pInputVector = (BYTE*)pInputStream;
10811   Объявляет — BYTE* pOutputVector = (BYTE*)pOutputStream;
10813   Вызывает XMASSERT(pOutputStream)
10814   Вызывает XMASSERT(pInputStream)
10816   Цикл — for (i = 0; i < VectorCount; i++)
10818     Записывает в V значение XMLoadFloat4((XMFLOAT4*)pInputVector)
10819     Записывает в W значение XMVectorSplatW(V)
10820     Записывает в Z значение XMVectorSplatZ(V)
10821     Записывает в Y значение XMVectorSplatY(V)
10822     Записывает в X значение XMVectorSplatX(V)
10828     Записывает в Result значение XMVectorMultiply(W, M.r[3])
10829     Записывает в Result значение XMVectorMultiplyAdd(Z, M.r[2], Result)
10830     Записывает в Result значение XMVectorMultiplyAdd(Y, M.r[1], Result)
10831     Записывает в Result значение XMVectorMultiplyAdd(X, M.r[0], Result)
10833     Вызывает XMStoreFloat4((XMFLOAT4*)pOutputVector, Result)
10835     Обновляет pInputVector операцией += с InputStride
10836     Обновляет pOutputVector операцией += с OutputStride
10839   Возвращает pOutputStream
10841   Ветка препроцессора — #elif defined(_XM_SSE_INTRINSICS_)
10842     Объявляет — UINT i;
10844     Вызывает XMASSERT(pOutputStream)
10845     Вызывает XMASSERT(pInputStream)
10847     Объявляет — const BYTE*pInputVector = reinterpret_cast<const BYTE *>(pInputStream);
10848     Объявляет — BYTE* pOutputVector = reinterpret_cast<BYTE *>(pOutputStream);
10849     Цикл — for (i = 0; i < VectorCount; i++)
10852       Объявляет — XMVECTOR vTempx = _mm_loadu_ps(reinterpret_cast<const float *>(pInputVector));
10853       Объявляет — XMVECTOR vTempy = _mm_shuffle_ps(vTempx,vTempx,_MM_SHUFFLE(1,1,1,1));
10854       Объявляет — XMVECTOR vTempz = _mm_shuffle_ps(vTempx,vTempx,_MM_SHUFFLE(2,2,2,2));
10855       Объявляет — XMVECTOR vTempw = _mm_shuffle_ps(vTempx,vTempx,_MM_SHUFFLE(3,3,3,3));
10856       Записывает в vTempx значение _mm_shuffle_ps(vTempx,vTempx,_MM_SHUFFLE(0,0,0,0))
10857       Записывает в vTempx значение _mm_mul_ps(vTempx,M.r[0])
10858       Записывает в vTempy значение _mm_mul_ps(vTempy,M.r[1])
10859       Записывает в vTempz значение _mm_mul_ps(vTempz,M.r[2])
10860       Записывает в vTempw значение _mm_mul_ps(vTempw,M.r[3])
10861       Записывает в vTempx значение _mm_add_ps(vTempx,vTempy)
10862       Записывает в vTempw значение _mm_add_ps(vTempw,vTempz)
10863       Записывает в vTempw значение _mm_add_ps(vTempw,vTempx)
10865       Вызывает _mm_storeu_ps(reinterpret_cast<float *>(pOutputVector),vTempw)
10867       Обновляет pInputVector операцией += с InputStride
10868       Обновляет pOutputVector операцией += с OutputStride
10870     Возвращает pOutputStream
10871     Ветка препроцессора — #elif defined(XM_NO_MISALIGNED_VECTOR_ACCESS)
```

<a id="sym-2064121"></a>

## operator +

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10887 · function

```
XMFINLINE XMVECTOR operator +(FXMVECTOR V)
```

AST · строки 10887–10890

```
10889 Возвращает V
```

<a id="sym-2064122"></a>

## operator -

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10894 · function

```
XMFINLINE XMVECTOR operator -(FXMVECTOR V)
```

Возвращает результат XMVectorNegate с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10894–10897

```
10896 Возвращает XMVectorNegate(V)
```

<a id="sym-2064123"></a>

## operator +=

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10901 · function

```
XMFINLINE XMVECTOR & operator +=(XMVECTOR & V1,FXMVECTOR V2)
```

Границы Ctags · строки 10901–10909

```
10907 Записывает в V1 значение XMVectorAdd(V1, V2)
10908 Возвращает V1
```

<a id="sym-2064124"></a>

## operator -=

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10913 · function

```
XMFINLINE XMVECTOR & operator -=(XMVECTOR & V1,FXMVECTOR V2)
```

Границы Ctags · строки 10913–10921

```
10919 Записывает в V1 значение XMVectorSubtract(V1, V2)
10920 Возвращает V1
```

<a id="sym-2064125"></a>

## operator *=

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10925 · function

```
XMFINLINE XMVECTOR & operator *=(XMVECTOR & V1,FXMVECTOR V2)
```

Границы Ctags · строки 10925–10933

```
10931 Записывает в V1 значение XMVectorMultiply(V1, V2)
10932 Возвращает V1
```

<a id="sym-2064126"></a>

## operator /=

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10937 · function

```
XMFINLINE XMVECTOR & operator /=(XMVECTOR & V1,FXMVECTOR V2)
```

Границы Ctags · строки 10937–10945

```
10943 Записывает в V1 значение XMVectorDivide(V1,V2)
10944 Возвращает V1
```

<a id="sym-2064127"></a>

## operator *=

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10949 · function

```
XMFINLINE XMVECTOR & operator *=(XMVECTOR & V,CONST FLOAT S)
```

Границы Ctags · строки 10949–10957

```
10955 Записывает в V значение XMVectorScale(V, S)
10956 Возвращает V
```

<a id="sym-2064128"></a>

## operator /=

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10961 · function

```
XMFINLINE XMVECTOR & operator /=(XMVECTOR & V,CONST FLOAT S)
```

Границы Ctags · строки 10961–10969

```
10967 Записывает в V значение XMVectorScale(V, 1.0f / S)
10968 Возвращает V
```

<a id="sym-2064129"></a>

## operator +

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10973 · function

```
XMFINLINE XMVECTOR operator +(FXMVECTOR V1,FXMVECTOR V2)
```

Возвращает результат XMVectorAdd с аргументами V1, V2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10973–10980

```
10979 Возвращает XMVectorAdd(V1, V2)
```

<a id="sym-2064130"></a>

## operator -

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10984 · function

```
XMFINLINE XMVECTOR operator -(FXMVECTOR V1,FXMVECTOR V2)
```

Возвращает результат XMVectorSubtract с аргументами V1, V2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10984–10991

```
10990 Возвращает XMVectorSubtract(V1, V2)
```

<a id="sym-2064131"></a>

## operator *

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 10995 · function

```
XMFINLINE XMVECTOR operator *(FXMVECTOR V1,FXMVECTOR V2)
```

Возвращает результат XMVectorMultiply с аргументами V1, V2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10995–11002

```
11001 Возвращает XMVectorMultiply(V1, V2)
```

<a id="sym-2064132"></a>

## operator /

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11006 · function

```
XMFINLINE XMVECTOR operator /(FXMVECTOR V1,FXMVECTOR V2)
```

Возвращает результат XMVectorDivide с аргументами V1,V2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11006–11013

```
11012 Возвращает XMVectorDivide(V1,V2)
```

<a id="sym-2064133"></a>

## operator *

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11017 · function

```
XMFINLINE XMVECTOR operator *(FXMVECTOR V,CONST FLOAT S)
```

Возвращает результат XMVectorScale с аргументами V, S. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11017–11024

```
11023 Возвращает XMVectorScale(V, S)
```

<a id="sym-2064134"></a>

## operator /

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11028 · function

```
XMFINLINE XMVECTOR operator /(FXMVECTOR V,CONST FLOAT S)
```

Возвращает результат XMVectorScale с аргументами V, 1.0f / S. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11028–11035

```
11034 Возвращает XMVectorScale(V, 1.0f / S)
```

<a id="sym-2064135"></a>

## operator *

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11039 · function

```
XMFINLINE XMVECTOR operator *(FLOAT S,FXMVECTOR V)
```

Возвращает результат XMVectorScale с аргументами V, S. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11039–11046

```
11045 Возвращает XMVectorScale(V, S)
```

<a id="sym-2064136"></a>

## _XMFLOAT2::_XMFLOAT2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11058 · function

```
XMFINLINE _XMFLOAT2::_XMFLOAT2(CONST FLOAT * pArray)
```

AST · строки 11058–11065

```
11063 Записывает в x значение pArray[0]
11064 Записывает в y значение pArray[1]
```

<a id="sym-2064137"></a>

## _XMFLOAT2::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11069 · function

```
XMFINLINE _XMFLOAT2 & _XMFLOAT2::operator =(CONST _XMFLOAT2 & Float2)
```

Границы Ctags · строки 11069–11077

```
11074 Записывает в x значение Float2.x
11075 Записывает в y значение Float2.y
11076 Возвращает *this
```

<a id="sym-2064138"></a>

## XMFLOAT2A::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11081 · function

```
XMFINLINE XMFLOAT2A & XMFLOAT2A::operator =(CONST XMFLOAT2A & Float2)
```

Границы Ctags · строки 11081–11089

```
11086 Записывает в x значение Float2.x
11087 Записывает в y значение Float2.y
11088 Возвращает *this
```

<a id="sym-2064139"></a>

## _XMHALF2::_XMHALF2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11099 · function

```
XMFINLINE _XMHALF2::_XMHALF2(CONST HALF * pArray)
```

AST · строки 11099–11106

```
11104 Записывает в x значение pArray[0]
11105 Записывает в y значение pArray[1]
```

<a id="sym-2064140"></a>

## _XMHALF2::_XMHALF2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11110 · function

```
XMFINLINE _XMHALF2::_XMHALF2(FLOAT _x,FLOAT _y)
```

AST · строки 11110–11118

```
11116 Записывает в x значение XMConvertFloatToHalf(_x)
11117 Записывает в y значение XMConvertFloatToHalf(_y)
```

<a id="sym-2064141"></a>

## _XMHALF2::_XMHALF2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11122 · function

```
XMFINLINE _XMHALF2::_XMHALF2(CONST FLOAT * pArray)
```

AST · строки 11122–11129

```
11127 Записывает в x значение XMConvertFloatToHalf(pArray[0])
11128 Записывает в y значение XMConvertFloatToHalf(pArray[1])
```

<a id="sym-2064142"></a>

## _XMHALF2::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11133 · function

```
XMFINLINE _XMHALF2 & _XMHALF2::operator =(CONST _XMHALF2 & Half2)
```

Границы Ctags · строки 11133–11141

```
11138 Записывает в x значение Half2.x
11139 Записывает в y значение Half2.y
11140 Возвращает *this
```

<a id="sym-2064143"></a>

## _XMSHORTN2::_XMSHORTN2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11151 · function

```
XMFINLINE _XMSHORTN2::_XMSHORTN2(CONST SHORT * pArray)
```

AST · строки 11151–11158

```
11156 Записывает в x значение pArray[0]
11157 Записывает в y значение pArray[1]
```

<a id="sym-2064144"></a>

## _XMSHORTN2::_XMSHORTN2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11162 · function

```
XMFINLINE _XMSHORTN2::_XMSHORTN2(FLOAT _x,FLOAT _y)
```

AST · строки 11162–11169

```
11168 Вызывает XMStoreShortN2(this, XMVectorSet(_x, _y, 0.0f, 0.0f))
```

<a id="sym-2064145"></a>

## _XMSHORTN2::_XMSHORTN2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11173 · function

```
XMFINLINE _XMSHORTN2::_XMSHORTN2(CONST FLOAT * pArray)
```

AST · строки 11173–11179

```
11178 Вызывает XMStoreShortN2(this, XMLoadFloat2((XMFLOAT2*)pArray))
```

<a id="sym-2064146"></a>

## _XMSHORTN2::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11183 · function

```
XMFINLINE _XMSHORTN2 & _XMSHORTN2::operator =(CONST _XMSHORTN2 & ShortN2)
```

Границы Ctags · строки 11183–11191

```
11188 Записывает в x значение ShortN2.x
11189 Записывает в y значение ShortN2.y
11190 Возвращает *this
```

<a id="sym-2064147"></a>

## _XMSHORT2::_XMSHORT2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11201 · function

```
XMFINLINE _XMSHORT2::_XMSHORT2(CONST SHORT * pArray)
```

AST · строки 11201–11208

```
11206 Записывает в x значение pArray[0]
11207 Записывает в y значение pArray[1]
```

<a id="sym-2064148"></a>

## _XMSHORT2::_XMSHORT2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11212 · function

```
XMFINLINE _XMSHORT2::_XMSHORT2(FLOAT _x,FLOAT _y)
```

AST · строки 11212–11219

```
11218 Вызывает XMStoreShort2(this, XMVectorSet(_x, _y, 0.0f, 0.0f))
```

<a id="sym-2064149"></a>

## _XMSHORT2::_XMSHORT2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11223 · function

```
XMFINLINE _XMSHORT2::_XMSHORT2(CONST FLOAT * pArray)
```

AST · строки 11223–11229

```
11228 Вызывает XMStoreShort2(this, XMLoadFloat2((XMFLOAT2*)pArray))
```

<a id="sym-2064150"></a>

## _XMSHORT2::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11233 · function

```
XMFINLINE _XMSHORT2 & _XMSHORT2::operator =(CONST _XMSHORT2 & Short2)
```

Границы Ctags · строки 11233–11241

```
11238 Записывает в x значение Short2.x
11239 Записывает в y значение Short2.y
11240 Возвращает *this
```

<a id="sym-2064151"></a>

## _XMUSHORTN2::_XMUSHORTN2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11251 · function

```
XMFINLINE _XMUSHORTN2::_XMUSHORTN2(CONST USHORT * pArray)
```

AST · строки 11251–11258

```
11256 Записывает в x значение pArray[0]
11257 Записывает в y значение pArray[1]
```

<a id="sym-2064152"></a>

## _XMUSHORTN2::_XMUSHORTN2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11262 · function

```
XMFINLINE _XMUSHORTN2::_XMUSHORTN2(FLOAT _x,FLOAT _y)
```

AST · строки 11262–11269

```
11268 Вызывает XMStoreUShortN2(this, XMVectorSet(_x, _y, 0.0f, 0.0f))
```

<a id="sym-2064153"></a>

## _XMUSHORTN2::_XMUSHORTN2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11273 · function

```
XMFINLINE _XMUSHORTN2::_XMUSHORTN2(CONST FLOAT * pArray)
```

AST · строки 11273–11279

```
11278 Вызывает XMStoreUShortN2(this, XMLoadFloat2((XMFLOAT2*)pArray))
```

<a id="sym-2064154"></a>

## _XMUSHORTN2::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11283 · function

```
XMFINLINE _XMUSHORTN2 & _XMUSHORTN2::operator =(CONST _XMUSHORTN2 & UShortN2)
```

Границы Ctags · строки 11283–11291

```
11288 Записывает в x значение UShortN2.x
11289 Записывает в y значение UShortN2.y
11290 Возвращает *this
```

<a id="sym-2064155"></a>

## _XMUSHORT2::_XMUSHORT2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11301 · function

```
XMFINLINE _XMUSHORT2::_XMUSHORT2(CONST USHORT * pArray)
```

AST · строки 11301–11308

```
11306 Записывает в x значение pArray[0]
11307 Записывает в y значение pArray[1]
```

<a id="sym-2064156"></a>

## _XMUSHORT2::_XMUSHORT2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11312 · function

```
XMFINLINE _XMUSHORT2::_XMUSHORT2(FLOAT _x,FLOAT _y)
```

AST · строки 11312–11319

```
11318 Вызывает XMStoreUShort2(this, XMVectorSet(_x, _y, 0.0f, 0.0f))
```

<a id="sym-2064157"></a>

## _XMUSHORT2::_XMUSHORT2

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11323 · function

```
XMFINLINE _XMUSHORT2::_XMUSHORT2(CONST FLOAT * pArray)
```

AST · строки 11323–11329

```
11328 Вызывает XMStoreUShort2(this, XMLoadFloat2((XMFLOAT2*)pArray))
```

<a id="sym-2064158"></a>

## _XMUSHORT2::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11333 · function

```
XMFINLINE _XMUSHORT2 & _XMUSHORT2::operator =(CONST _XMUSHORT2 & UShort2)
```

Границы Ctags · строки 11333–11341

```
11338 Записывает в x значение UShort2.x
11339 Записывает в y значение UShort2.y
11340 Возвращает *this
```

<a id="sym-2064159"></a>

## _XMFLOAT3::_XMFLOAT3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11351 · function

```
XMFINLINE _XMFLOAT3::_XMFLOAT3(CONST FLOAT * pArray)
```

AST · строки 11351–11359

```
11356 Записывает в x значение pArray[0]
11357 Записывает в y значение pArray[1]
11358 Записывает в z значение pArray[2]
```

<a id="sym-2064160"></a>

## _XMFLOAT3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11363 · function

```
XMFINLINE _XMFLOAT3 & _XMFLOAT3::operator =(CONST _XMFLOAT3 & Float3)
```

Границы Ctags · строки 11363–11372

```
11368 Записывает в x значение Float3.x
11369 Записывает в y значение Float3.y
11370 Записывает в z значение Float3.z
11371 Возвращает *this
```

<a id="sym-2064161"></a>

## XMFLOAT3A::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11376 · function

```
XMFINLINE XMFLOAT3A & XMFLOAT3A::operator =(CONST XMFLOAT3A & Float3)
```

Границы Ctags · строки 11376–11385

```
11381 Записывает в x значение Float3.x
11382 Записывает в y значение Float3.y
11383 Записывает в z значение Float3.z
11384 Возвращает *this
```

<a id="sym-2064162"></a>

## _XMHENDN3::_XMHENDN3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11395 · function

```
XMFINLINE _XMHENDN3::_XMHENDN3(FLOAT _x,FLOAT _y,FLOAT _z)
```

AST · строки 11395–11403

```
11402 Вызывает XMStoreHenDN3(this, XMVectorSet(_x, _y, _z, 0.0f))
```

<a id="sym-2064163"></a>

## _XMHENDN3::_XMHENDN3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11407 · function

```
XMFINLINE _XMHENDN3::_XMHENDN3(CONST FLOAT * pArray)
```

AST · строки 11407–11413

```
11412 Вызывает XMStoreHenDN3(this, XMLoadFloat3((XMFLOAT3*)pArray))
```

<a id="sym-2064164"></a>

## _XMHENDN3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11417 · function

```
XMFINLINE _XMHENDN3 & _XMHENDN3::operator =(CONST _XMHENDN3 & HenDN3)
```

Границы Ctags · строки 11417–11424

```
11422 Записывает в v значение HenDN3.v
11423 Возвращает *this
```

<a id="sym-2064165"></a>

## _XMHENDN3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11428 · function

```
XMFINLINE _XMHENDN3 & _XMHENDN3::operator =(CONST UINT Packed)
```

Границы Ctags · строки 11428–11435

```
11433 Записывает в v значение Packed
11434 Возвращает *this
```

<a id="sym-2064166"></a>

## _XMHEND3::_XMHEND3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11445 · function

```
XMFINLINE _XMHEND3::_XMHEND3(FLOAT _x,FLOAT _y,FLOAT _z)
```

AST · строки 11445–11453

```
11452 Вызывает XMStoreHenD3(this, XMVectorSet(_x, _y, _z, 0.0f))
```

<a id="sym-2064167"></a>

## _XMHEND3::_XMHEND3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11457 · function

```
XMFINLINE _XMHEND3::_XMHEND3(CONST FLOAT * pArray)
```

AST · строки 11457–11463

```
11462 Вызывает XMStoreHenD3(this, XMLoadFloat3((XMFLOAT3*)pArray))
```

<a id="sym-2064168"></a>

## _XMHEND3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11467 · function

```
XMFINLINE _XMHEND3 & _XMHEND3::operator =(CONST _XMHEND3 & HenD3)
```

Границы Ctags · строки 11467–11474

```
11472 Записывает в v значение HenD3.v
11473 Возвращает *this
```

<a id="sym-2064169"></a>

## _XMHEND3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11478 · function

```
XMFINLINE _XMHEND3 & _XMHEND3::operator =(CONST UINT Packed)
```

Границы Ctags · строки 11478–11485

```
11483 Записывает в v значение Packed
11484 Возвращает *this
```

<a id="sym-2064170"></a>

## _XMUHENDN3::_XMUHENDN3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11495 · function

```
XMFINLINE _XMUHENDN3::_XMUHENDN3(FLOAT _x,FLOAT _y,FLOAT _z)
```

AST · строки 11495–11503

```
11502 Вызывает XMStoreUHenDN3(this, XMVectorSet(_x, _y, _z, 0.0f))
```

<a id="sym-2064171"></a>

## _XMUHENDN3::_XMUHENDN3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11507 · function

```
XMFINLINE _XMUHENDN3::_XMUHENDN3(CONST FLOAT * pArray)
```

AST · строки 11507–11513

```
11512 Вызывает XMStoreUHenDN3(this, XMLoadFloat3((XMFLOAT3*)pArray))
```

<a id="sym-2064172"></a>

## _XMUHENDN3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11517 · function

```
XMFINLINE _XMUHENDN3 & _XMUHENDN3::operator =(CONST _XMUHENDN3 & UHenDN3)
```

Границы Ctags · строки 11517–11524

```
11522 Записывает в v значение UHenDN3.v
11523 Возвращает *this
```

<a id="sym-2064173"></a>

## _XMUHENDN3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11528 · function

```
XMFINLINE _XMUHENDN3 & _XMUHENDN3::operator =(CONST UINT Packed)
```

Границы Ctags · строки 11528–11535

```
11533 Записывает в v значение Packed
11534 Возвращает *this
```

<a id="sym-2064174"></a>

## _XMUHEND3::_XMUHEND3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11545 · function

```
XMFINLINE _XMUHEND3::_XMUHEND3(FLOAT _x,FLOAT _y,FLOAT _z)
```

AST · строки 11545–11553

```
11552 Вызывает XMStoreUHenD3(this, XMVectorSet(_x, _y, _z, 0.0f))
```

<a id="sym-2064175"></a>

## _XMUHEND3::_XMUHEND3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11557 · function

```
XMFINLINE _XMUHEND3::_XMUHEND3(CONST FLOAT * pArray)
```

AST · строки 11557–11563

```
11562 Вызывает XMStoreUHenD3(this, XMLoadFloat3((XMFLOAT3*)pArray))
```

<a id="sym-2064176"></a>

## _XMUHEND3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11567 · function

```
XMFINLINE _XMUHEND3 & _XMUHEND3::operator =(CONST _XMUHEND3 & UHenD3)
```

Границы Ctags · строки 11567–11574

```
11572 Записывает в v значение UHenD3.v
11573 Возвращает *this
```

<a id="sym-2064177"></a>

## _XMUHEND3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11578 · function

```
XMFINLINE _XMUHEND3 & _XMUHEND3::operator =(CONST UINT Packed)
```

Границы Ctags · строки 11578–11585

```
11583 Записывает в v значение Packed
11584 Возвращает *this
```

<a id="sym-2064178"></a>

## _XMDHENN3::_XMDHENN3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11595 · function

```
XMFINLINE _XMDHENN3::_XMDHENN3(FLOAT _x,FLOAT _y,FLOAT _z)
```

AST · строки 11595–11603

```
11602 Вызывает XMStoreDHenN3(this, XMVectorSet(_x, _y, _z, 0.0f))
```

<a id="sym-2064179"></a>

## _XMDHENN3::_XMDHENN3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11607 · function

```
XMFINLINE _XMDHENN3::_XMDHENN3(CONST FLOAT * pArray)
```

AST · строки 11607–11613

```
11612 Вызывает XMStoreDHenN3(this, XMLoadFloat3((XMFLOAT3*)pArray))
```

<a id="sym-2064180"></a>

## _XMDHENN3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11617 · function

```
XMFINLINE _XMDHENN3 & _XMDHENN3::operator =(CONST _XMDHENN3 & DHenN3)
```

Границы Ctags · строки 11617–11624

```
11622 Записывает в v значение DHenN3.v
11623 Возвращает *this
```

<a id="sym-2064181"></a>

## _XMDHENN3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11628 · function

```
XMFINLINE _XMDHENN3 & _XMDHENN3::operator =(CONST UINT Packed)
```

Границы Ctags · строки 11628–11635

```
11633 Записывает в v значение Packed
11634 Возвращает *this
```

<a id="sym-2064182"></a>

## _XMDHEN3::_XMDHEN3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11645 · function

```
XMFINLINE _XMDHEN3::_XMDHEN3(FLOAT _x,FLOAT _y,FLOAT _z)
```

AST · строки 11645–11653

```
11652 Вызывает XMStoreDHen3(this, XMVectorSet(_x, _y, _z, 0.0f))
```

<a id="sym-2064183"></a>

## _XMDHEN3::_XMDHEN3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11657 · function

```
XMFINLINE _XMDHEN3::_XMDHEN3(CONST FLOAT * pArray)
```

AST · строки 11657–11663

```
11662 Вызывает XMStoreDHen3(this, XMLoadFloat3((XMFLOAT3*)pArray))
```

<a id="sym-2064184"></a>

## _XMDHEN3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11667 · function

```
XMFINLINE _XMDHEN3 & _XMDHEN3::operator =(CONST _XMDHEN3 & DHen3)
```

Границы Ctags · строки 11667–11674

```
11672 Записывает в v значение DHen3.v
11673 Возвращает *this
```

<a id="sym-2064185"></a>

## _XMDHEN3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11678 · function

```
XMFINLINE _XMDHEN3 & _XMDHEN3::operator =(CONST UINT Packed)
```

Границы Ctags · строки 11678–11685

```
11683 Записывает в v значение Packed
11684 Возвращает *this
```

<a id="sym-2064186"></a>

## _XMUDHENN3::_XMUDHENN3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11695 · function

```
XMFINLINE _XMUDHENN3::_XMUDHENN3(FLOAT _x,FLOAT _y,FLOAT _z)
```

AST · строки 11695–11703

```
11702 Вызывает XMStoreUDHenN3(this, XMVectorSet(_x, _y, _z, 0.0f))
```

<a id="sym-2064187"></a>

## _XMUDHENN3::_XMUDHENN3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11707 · function

```
XMFINLINE _XMUDHENN3::_XMUDHENN3(CONST FLOAT * pArray)
```

AST · строки 11707–11713

```
11712 Вызывает XMStoreUDHenN3(this, XMLoadFloat3((XMFLOAT3*)pArray))
```

<a id="sym-2064188"></a>

## _XMUDHENN3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11717 · function

```
XMFINLINE _XMUDHENN3 & _XMUDHENN3::operator =(CONST _XMUDHENN3 & UDHenN3)
```

Границы Ctags · строки 11717–11724

```
11722 Записывает в v значение UDHenN3.v
11723 Возвращает *this
```

<a id="sym-2064189"></a>

## _XMUDHENN3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11728 · function

```
XMFINLINE _XMUDHENN3 & _XMUDHENN3::operator =(CONST UINT Packed)
```

Границы Ctags · строки 11728–11735

```
11733 Записывает в v значение Packed
11734 Возвращает *this
```

<a id="sym-2064190"></a>

## _XMUDHEN3::_XMUDHEN3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11745 · function

```
XMFINLINE _XMUDHEN3::_XMUDHEN3(FLOAT _x,FLOAT _y,FLOAT _z)
```

AST · строки 11745–11753

```
11752 Вызывает XMStoreUDHen3(this, XMVectorSet(_x, _y, _z, 0.0f))
```

<a id="sym-2064191"></a>

## _XMUDHEN3::_XMUDHEN3

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11757 · function

```
XMFINLINE _XMUDHEN3::_XMUDHEN3(CONST FLOAT * pArray)
```

AST · строки 11757–11763

```
11762 Вызывает XMStoreUDHen3(this, XMLoadFloat3((XMFLOAT3*)pArray))
```

<a id="sym-2064192"></a>

## _XMUDHEN3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11767 · function

```
XMFINLINE _XMUDHEN3 & _XMUDHEN3::operator =(CONST _XMUDHEN3 & UDHen3)
```

Границы Ctags · строки 11767–11774

```
11772 Записывает в v значение UDHen3.v
11773 Возвращает *this
```

<a id="sym-2064193"></a>

## _XMUDHEN3::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11778 · function

```
XMFINLINE _XMUDHEN3 & _XMUDHEN3::operator =(CONST UINT Packed)
```

Границы Ctags · строки 11778–11785

```
11783 Записывает в v значение Packed
11784 Возвращает *this
```

<a id="sym-2064194"></a>

## _XMU565::_XMU565

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11793 · function

```
XMFINLINE _XMU565::_XMU565(CONST CHAR * pArray)
```

AST · строки 11793–11801

```
11798 Записывает в x значение pArray[0]
11799 Записывает в y значение pArray[1]
11800 Записывает в z значение pArray[2]
```

<a id="sym-2064195"></a>

## _XMU565::_XMU565

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11803 · function

```
XMFINLINE _XMU565::_XMU565(FLOAT _x,FLOAT _y,FLOAT _z)
```

AST · строки 11803–11811

```
11810 Вызывает XMStoreU565(this, XMVectorSet( _x, _y, _z, 0.0f ))
```

<a id="sym-2064196"></a>

## _XMU565::_XMU565

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11813 · function

```
XMFINLINE _XMU565::_XMU565(CONST FLOAT * pArray)
```

AST · строки 11813–11819

```
11818 Вызывает XMStoreU565(this, XMLoadFloat3((XMFLOAT3*)pArray ))
```

<a id="sym-2064197"></a>

## _XMU565::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11821 · function

```
XMFINLINE _XMU565 & _XMU565::operator =(CONST _XMU565 & U565)
```

Границы Ctags · строки 11821–11828

```
11826 Записывает в v значение U565.v
11827 Возвращает *this
```

<a id="sym-2064198"></a>

## _XMU565::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11830 · function

```
XMFINLINE _XMU565 & _XMU565::operator =(CONST USHORT Packed)
```

Границы Ctags · строки 11830–11837

```
11835 Записывает в v значение Packed
11836 Возвращает *this
```

<a id="sym-2064199"></a>

## _XMFLOAT3PK::_XMFLOAT3PK

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11845 · function

```
XMFINLINE _XMFLOAT3PK::_XMFLOAT3PK(FLOAT _x,FLOAT _y,FLOAT _z)
```

AST · строки 11845–11853

```
11852 Вызывает XMStoreFloat3PK(this, XMVectorSet( _x, _y, _z, 0.0f ))
```

<a id="sym-2064200"></a>

## _XMFLOAT3PK::_XMFLOAT3PK

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11855 · function

```
XMFINLINE _XMFLOAT3PK::_XMFLOAT3PK(CONST FLOAT * pArray)
```

AST · строки 11855–11861

```
11860 Вызывает XMStoreFloat3PK(this, XMLoadFloat3((XMFLOAT3*)pArray ))
```

<a id="sym-2064201"></a>

## _XMFLOAT3PK::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11863 · function

```
XMFINLINE _XMFLOAT3PK & _XMFLOAT3PK::operator =(CONST _XMFLOAT3PK & float3pk)
```

Границы Ctags · строки 11863–11870

```
11868 Записывает в v значение float3pk.v
11869 Возвращает *this
```

<a id="sym-2064202"></a>

## _XMFLOAT3PK::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11872 · function

```
XMFINLINE _XMFLOAT3PK & _XMFLOAT3PK::operator =(CONST UINT Packed)
```

Границы Ctags · строки 11872–11879

```
11877 Записывает в v значение Packed
11878 Возвращает *this
```

<a id="sym-2064203"></a>

## _XMFLOAT3SE::_XMFLOAT3SE

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11887 · function

```
XMFINLINE _XMFLOAT3SE::_XMFLOAT3SE(FLOAT _x,FLOAT _y,FLOAT _z)
```

AST · строки 11887–11895

```
11894 Вызывает XMStoreFloat3SE(this, XMVectorSet( _x, _y, _z, 0.0f ))
```

<a id="sym-2064204"></a>

## _XMFLOAT3SE::_XMFLOAT3SE

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11897 · function

```
XMFINLINE _XMFLOAT3SE::_XMFLOAT3SE(CONST FLOAT * pArray)
```

AST · строки 11897–11903

```
11902 Вызывает XMStoreFloat3SE(this, XMLoadFloat3((XMFLOAT3*)pArray ))
```

<a id="sym-2064205"></a>

## _XMFLOAT3SE::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11905 · function

```
XMFINLINE _XMFLOAT3SE & _XMFLOAT3SE::operator =(CONST _XMFLOAT3SE & float3se)
```

Границы Ctags · строки 11905–11912

```
11910 Записывает в v значение float3se.v
11911 Возвращает *this
```

<a id="sym-2064206"></a>

## _XMFLOAT3SE::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11914 · function

```
XMFINLINE _XMFLOAT3SE & _XMFLOAT3SE::operator =(CONST UINT Packed)
```

Границы Ctags · строки 11914–11921

```
11919 Записывает в v значение Packed
11920 Возвращает *this
```

<a id="sym-2064207"></a>

## _XMFLOAT4::_XMFLOAT4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11931 · function

```
XMFINLINE _XMFLOAT4::_XMFLOAT4(CONST FLOAT * pArray)
```

AST · строки 11931–11940

```
11936 Записывает в x значение pArray[0]
11937 Записывает в y значение pArray[1]
11938 Записывает в z значение pArray[2]
11939 Записывает в w значение pArray[3]
```

<a id="sym-2064208"></a>

## _XMFLOAT4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11944 · function

```
XMFINLINE _XMFLOAT4 & _XMFLOAT4::operator =(CONST _XMFLOAT4 & Float4)
```

Границы Ctags · строки 11944–11954

```
11949 Записывает в x значение Float4.x
11950 Записывает в y значение Float4.y
11951 Записывает в z значение Float4.z
11952 Записывает в w значение Float4.w
11953 Возвращает *this
```

<a id="sym-2064209"></a>

## XMFLOAT4A::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11958 · function

```
XMFINLINE XMFLOAT4A & XMFLOAT4A::operator =(CONST XMFLOAT4A & Float4)
```

Границы Ctags · строки 11958–11968

```
11963 Записывает в x значение Float4.x
11964 Записывает в y значение Float4.y
11965 Записывает в z значение Float4.z
11966 Записывает в w значение Float4.w
11967 Возвращает *this
```

<a id="sym-2064210"></a>

## _XMHALF4::_XMHALF4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11978 · function

```
XMFINLINE _XMHALF4::_XMHALF4(CONST HALF * pArray)
```

AST · строки 11978–11987

```
11983 Записывает в x значение pArray[0]
11984 Записывает в y значение pArray[1]
11985 Записывает в z значение pArray[2]
11986 Записывает в w значение pArray[3]
```

<a id="sym-2064211"></a>

## _XMHALF4::_XMHALF4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 11991 · function

```
XMFINLINE _XMHALF4::_XMHALF4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 11991–12003

```
11999 Записывает в x значение XMConvertFloatToHalf(_x)
12000 Записывает в y значение XMConvertFloatToHalf(_y)
12001 Записывает в z значение XMConvertFloatToHalf(_z)
12002 Записывает в w значение XMConvertFloatToHalf(_w)
```

<a id="sym-2064212"></a>

## _XMHALF4::_XMHALF4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12007 · function

```
XMFINLINE _XMHALF4::_XMHALF4(CONST FLOAT * pArray)
```

AST · строки 12007–12013

```
12012 Вызывает XMConvertFloatToHalfStream(&x, sizeof(HALF), pArray, sizeof(FLOAT), 4)
```

<a id="sym-2064213"></a>

## _XMHALF4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12017 · function

```
XMFINLINE _XMHALF4 & _XMHALF4::operator =(CONST _XMHALF4 & Half4)
```

Границы Ctags · строки 12017–12027

```
12022 Записывает в x значение Half4.x
12023 Записывает в y значение Half4.y
12024 Записывает в z значение Half4.z
12025 Записывает в w значение Half4.w
12026 Возвращает *this
```

<a id="sym-2064214"></a>

## _XMSHORTN4::_XMSHORTN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12037 · function

```
XMFINLINE _XMSHORTN4::_XMSHORTN4(CONST SHORT * pArray)
```

AST · строки 12037–12046

```
12042 Записывает в x значение pArray[0]
12043 Записывает в y значение pArray[1]
12044 Записывает в z значение pArray[2]
12045 Записывает в w значение pArray[3]
```

<a id="sym-2064215"></a>

## _XMSHORTN4::_XMSHORTN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12050 · function

```
XMFINLINE _XMSHORTN4::_XMSHORTN4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12050–12059

```
12058 Вызывает XMStoreShortN4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064216"></a>

## _XMSHORTN4::_XMSHORTN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12063 · function

```
XMFINLINE _XMSHORTN4::_XMSHORTN4(CONST FLOAT * pArray)
```

AST · строки 12063–12069

```
12068 Вызывает XMStoreShortN4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064217"></a>

## _XMSHORTN4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12073 · function

```
XMFINLINE _XMSHORTN4 & _XMSHORTN4::operator =(CONST _XMSHORTN4 & ShortN4)
```

Границы Ctags · строки 12073–12083

```
12078 Записывает в x значение ShortN4.x
12079 Записывает в y значение ShortN4.y
12080 Записывает в z значение ShortN4.z
12081 Записывает в w значение ShortN4.w
12082 Возвращает *this
```

<a id="sym-2064218"></a>

## _XMSHORT4::_XMSHORT4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12093 · function

```
XMFINLINE _XMSHORT4::_XMSHORT4(CONST SHORT * pArray)
```

AST · строки 12093–12102

```
12098 Записывает в x значение pArray[0]
12099 Записывает в y значение pArray[1]
12100 Записывает в z значение pArray[2]
12101 Записывает в w значение pArray[3]
```

<a id="sym-2064219"></a>

## _XMSHORT4::_XMSHORT4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12106 · function

```
XMFINLINE _XMSHORT4::_XMSHORT4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12106–12115

```
12114 Вызывает XMStoreShort4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064220"></a>

## _XMSHORT4::_XMSHORT4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12119 · function

```
XMFINLINE _XMSHORT4::_XMSHORT4(CONST FLOAT * pArray)
```

AST · строки 12119–12125

```
12124 Вызывает XMStoreShort4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064221"></a>

## _XMSHORT4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12129 · function

```
XMFINLINE _XMSHORT4 & _XMSHORT4::operator =(CONST _XMSHORT4 & Short4)
```

Границы Ctags · строки 12129–12139

```
12134 Записывает в x значение Short4.x
12135 Записывает в y значение Short4.y
12136 Записывает в z значение Short4.z
12137 Записывает в w значение Short4.w
12138 Возвращает *this
```

<a id="sym-2064222"></a>

## _XMUSHORTN4::_XMUSHORTN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12149 · function

```
XMFINLINE _XMUSHORTN4::_XMUSHORTN4(CONST USHORT * pArray)
```

AST · строки 12149–12158

```
12154 Записывает в x значение pArray[0]
12155 Записывает в y значение pArray[1]
12156 Записывает в z значение pArray[2]
12157 Записывает в w значение pArray[3]
```

<a id="sym-2064223"></a>

## _XMUSHORTN4::_XMUSHORTN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12162 · function

```
XMFINLINE _XMUSHORTN4::_XMUSHORTN4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12162–12171

```
12170 Вызывает XMStoreUShortN4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064224"></a>

## _XMUSHORTN4::_XMUSHORTN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12175 · function

```
XMFINLINE _XMUSHORTN4::_XMUSHORTN4(CONST FLOAT * pArray)
```

AST · строки 12175–12181

```
12180 Вызывает XMStoreUShortN4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064225"></a>

## _XMUSHORTN4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12185 · function

```
XMFINLINE _XMUSHORTN4 & _XMUSHORTN4::operator =(CONST _XMUSHORTN4 & UShortN4)
```

Границы Ctags · строки 12185–12195

```
12190 Записывает в x значение UShortN4.x
12191 Записывает в y значение UShortN4.y
12192 Записывает в z значение UShortN4.z
12193 Записывает в w значение UShortN4.w
12194 Возвращает *this
```

<a id="sym-2064226"></a>

## _XMUSHORT4::_XMUSHORT4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12205 · function

```
XMFINLINE _XMUSHORT4::_XMUSHORT4(CONST USHORT * pArray)
```

AST · строки 12205–12214

```
12210 Записывает в x значение pArray[0]
12211 Записывает в y значение pArray[1]
12212 Записывает в z значение pArray[2]
12213 Записывает в w значение pArray[3]
```

<a id="sym-2064227"></a>

## _XMUSHORT4::_XMUSHORT4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12218 · function

```
XMFINLINE _XMUSHORT4::_XMUSHORT4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12218–12227

```
12226 Вызывает XMStoreUShort4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064228"></a>

## _XMUSHORT4::_XMUSHORT4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12231 · function

```
XMFINLINE _XMUSHORT4::_XMUSHORT4(CONST FLOAT * pArray)
```

AST · строки 12231–12237

```
12236 Вызывает XMStoreUShort4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064229"></a>

## _XMUSHORT4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12241 · function

```
XMFINLINE _XMUSHORT4 & _XMUSHORT4::operator =(CONST _XMUSHORT4 & UShort4)
```

Границы Ctags · строки 12241–12251

```
12246 Записывает в x значение UShort4.x
12247 Записывает в y значение UShort4.y
12248 Записывает в z значение UShort4.z
12249 Записывает в w значение UShort4.w
12250 Возвращает *this
```

<a id="sym-2064230"></a>

## _XMXDECN4::_XMXDECN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12261 · function

```
XMFINLINE _XMXDECN4::_XMXDECN4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12261–12270

```
12269 Вызывает XMStoreXDecN4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064231"></a>

## _XMXDECN4::_XMXDECN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12274 · function

```
XMFINLINE _XMXDECN4::_XMXDECN4(CONST FLOAT * pArray)
```

AST · строки 12274–12280

```
12279 Вызывает XMStoreXDecN4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064232"></a>

## _XMXDECN4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12284 · function

```
XMFINLINE _XMXDECN4 & _XMXDECN4::operator =(CONST _XMXDECN4 & XDecN4)
```

Границы Ctags · строки 12284–12291

```
12289 Записывает в v значение XDecN4.v
12290 Возвращает *this
```

<a id="sym-2064233"></a>

## _XMXDECN4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12295 · function

```
XMFINLINE _XMXDECN4 & _XMXDECN4::operator =(CONST UINT Packed)
```

Границы Ctags · строки 12295–12302

```
12300 Записывает в v значение Packed
12301 Возвращает *this
```

<a id="sym-2064234"></a>

## _XMXDEC4::_XMXDEC4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12312 · function

```
XMFINLINE _XMXDEC4::_XMXDEC4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12312–12321

```
12320 Вызывает XMStoreXDec4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064235"></a>

## _XMXDEC4::_XMXDEC4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12325 · function

```
XMFINLINE _XMXDEC4::_XMXDEC4(CONST FLOAT * pArray)
```

AST · строки 12325–12331

```
12330 Вызывает XMStoreXDec4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064236"></a>

## _XMXDEC4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12335 · function

```
XMFINLINE _XMXDEC4 & _XMXDEC4::operator =(CONST _XMXDEC4 & XDec4)
```

Границы Ctags · строки 12335–12342

```
12340 Записывает в v значение XDec4.v
12341 Возвращает *this
```

<a id="sym-2064237"></a>

## _XMXDEC4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12346 · function

```
XMFINLINE _XMXDEC4 & _XMXDEC4::operator =(CONST UINT Packed)
```

Границы Ctags · строки 12346–12353

```
12351 Записывает в v значение Packed
12352 Возвращает *this
```

<a id="sym-2064238"></a>

## _XMDECN4::_XMDECN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12363 · function

```
XMFINLINE _XMDECN4::_XMDECN4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12363–12372

```
12371 Вызывает XMStoreDecN4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064239"></a>

## _XMDECN4::_XMDECN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12376 · function

```
XMFINLINE _XMDECN4::_XMDECN4(CONST FLOAT * pArray)
```

AST · строки 12376–12382

```
12381 Вызывает XMStoreDecN4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064240"></a>

## _XMDECN4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12386 · function

```
XMFINLINE _XMDECN4 & _XMDECN4::operator =(CONST _XMDECN4 & DecN4)
```

Границы Ctags · строки 12386–12393

```
12391 Записывает в v значение DecN4.v
12392 Возвращает *this
```

<a id="sym-2064241"></a>

## _XMDECN4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12397 · function

```
XMFINLINE _XMDECN4 & _XMDECN4::operator =(CONST UINT Packed)
```

Границы Ctags · строки 12397–12404

```
12402 Записывает в v значение Packed
12403 Возвращает *this
```

<a id="sym-2064242"></a>

## _XMDEC4::_XMDEC4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12414 · function

```
XMFINLINE _XMDEC4::_XMDEC4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12414–12423

```
12422 Вызывает XMStoreDec4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064243"></a>

## _XMDEC4::_XMDEC4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12427 · function

```
XMFINLINE _XMDEC4::_XMDEC4(CONST FLOAT * pArray)
```

AST · строки 12427–12433

```
12432 Вызывает XMStoreDec4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064244"></a>

## _XMDEC4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12437 · function

```
XMFINLINE _XMDEC4 & _XMDEC4::operator =(CONST _XMDEC4 & Dec4)
```

Границы Ctags · строки 12437–12444

```
12442 Записывает в v значение Dec4.v
12443 Возвращает *this
```

<a id="sym-2064245"></a>

## _XMDEC4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12448 · function

```
XMFINLINE _XMDEC4 & _XMDEC4::operator =(CONST UINT Packed)
```

Границы Ctags · строки 12448–12455

```
12453 Записывает в v значение Packed
12454 Возвращает *this
```

<a id="sym-2064246"></a>

## _XMUDECN4::_XMUDECN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12465 · function

```
XMFINLINE _XMUDECN4::_XMUDECN4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12465–12474

```
12473 Вызывает XMStoreUDecN4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064247"></a>

## _XMUDECN4::_XMUDECN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12478 · function

```
XMFINLINE _XMUDECN4::_XMUDECN4(CONST FLOAT * pArray)
```

AST · строки 12478–12484

```
12483 Вызывает XMStoreUDecN4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064248"></a>

## _XMUDECN4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12488 · function

```
XMFINLINE _XMUDECN4 & _XMUDECN4::operator =(CONST _XMUDECN4 & UDecN4)
```

Границы Ctags · строки 12488–12495

```
12493 Записывает в v значение UDecN4.v
12494 Возвращает *this
```

<a id="sym-2064249"></a>

## _XMUDECN4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12499 · function

```
XMFINLINE _XMUDECN4 & _XMUDECN4::operator =(CONST UINT Packed)
```

Границы Ctags · строки 12499–12506

```
12504 Записывает в v значение Packed
12505 Возвращает *this
```

<a id="sym-2064250"></a>

## _XMUDEC4::_XMUDEC4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12516 · function

```
XMFINLINE _XMUDEC4::_XMUDEC4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12516–12525

```
12524 Вызывает XMStoreUDec4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064251"></a>

## _XMUDEC4::_XMUDEC4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12529 · function

```
XMFINLINE _XMUDEC4::_XMUDEC4(CONST FLOAT * pArray)
```

AST · строки 12529–12535

```
12534 Вызывает XMStoreUDec4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064252"></a>

## _XMUDEC4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12539 · function

```
XMFINLINE _XMUDEC4 & _XMUDEC4::operator =(CONST _XMUDEC4 & UDec4)
```

Границы Ctags · строки 12539–12546

```
12544 Записывает в v значение UDec4.v
12545 Возвращает *this
```

<a id="sym-2064253"></a>

## _XMUDEC4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12550 · function

```
XMFINLINE _XMUDEC4 & _XMUDEC4::operator =(CONST UINT Packed)
```

Границы Ctags · строки 12550–12557

```
12555 Записывает в v значение Packed
12556 Возвращает *this
```

<a id="sym-2064254"></a>

## _XMXICON4::_XMXICON4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12567 · function

```
XMFINLINE _XMXICON4::_XMXICON4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12567–12576

```
12575 Вызывает XMStoreXIcoN4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064255"></a>

## _XMXICON4::_XMXICON4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12580 · function

```
XMFINLINE _XMXICON4::_XMXICON4(CONST FLOAT * pArray)
```

AST · строки 12580–12586

```
12585 Вызывает XMStoreXIcoN4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064256"></a>

## _XMXICON4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12590 · function

```
XMFINLINE _XMXICON4 & _XMXICON4::operator =(CONST _XMXICON4 & XIcoN4)
```

Границы Ctags · строки 12590–12597

```
12595 Записывает в v значение XIcoN4.v
12596 Возвращает *this
```

<a id="sym-2064257"></a>

## _XMXICON4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12601 · function

```
XMFINLINE _XMXICON4 & _XMXICON4::operator =(CONST UINT64 Packed)
```

Границы Ctags · строки 12601–12608

```
12606 Записывает в v значение Packed
12607 Возвращает *this
```

<a id="sym-2064258"></a>

## _XMXICO4::_XMXICO4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12618 · function

```
XMFINLINE _XMXICO4::_XMXICO4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12618–12627

```
12626 Вызывает XMStoreXIco4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064259"></a>

## _XMXICO4::_XMXICO4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12631 · function

```
XMFINLINE _XMXICO4::_XMXICO4(CONST FLOAT * pArray)
```

AST · строки 12631–12637

```
12636 Вызывает XMStoreXIco4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064260"></a>

## _XMXICO4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12641 · function

```
XMFINLINE _XMXICO4 & _XMXICO4::operator =(CONST _XMXICO4 & XIco4)
```

Границы Ctags · строки 12641–12648

```
12646 Записывает в v значение XIco4.v
12647 Возвращает *this
```

<a id="sym-2064261"></a>

## _XMXICO4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12652 · function

```
XMFINLINE _XMXICO4 & _XMXICO4::operator =(CONST UINT64 Packed)
```

Границы Ctags · строки 12652–12659

```
12657 Записывает в v значение Packed
12658 Возвращает *this
```

<a id="sym-2064262"></a>

## _XMICON4::_XMICON4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12669 · function

```
XMFINLINE _XMICON4::_XMICON4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12669–12678

```
12677 Вызывает XMStoreIcoN4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064263"></a>

## _XMICON4::_XMICON4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12682 · function

```
XMFINLINE _XMICON4::_XMICON4(CONST FLOAT * pArray)
```

AST · строки 12682–12688

```
12687 Вызывает XMStoreIcoN4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064264"></a>

## _XMICON4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12692 · function

```
XMFINLINE _XMICON4 & _XMICON4::operator =(CONST _XMICON4 & IcoN4)
```

Границы Ctags · строки 12692–12699

```
12697 Записывает в v значение IcoN4.v
12698 Возвращает *this
```

<a id="sym-2064265"></a>

## _XMICON4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12703 · function

```
XMFINLINE _XMICON4 & _XMICON4::operator =(CONST UINT64 Packed)
```

Границы Ctags · строки 12703–12710

```
12708 Записывает в v значение Packed
12709 Возвращает *this
```

<a id="sym-2064266"></a>

## _XMICO4::_XMICO4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12720 · function

```
XMFINLINE _XMICO4::_XMICO4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12720–12729

```
12728 Вызывает XMStoreIco4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064267"></a>

## _XMICO4::_XMICO4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12733 · function

```
XMFINLINE _XMICO4::_XMICO4(CONST FLOAT * pArray)
```

AST · строки 12733–12739

```
12738 Вызывает XMStoreIco4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064268"></a>

## _XMICO4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12743 · function

```
XMFINLINE _XMICO4 & _XMICO4::operator =(CONST _XMICO4 & Ico4)
```

Границы Ctags · строки 12743–12750

```
12748 Записывает в v значение Ico4.v
12749 Возвращает *this
```

<a id="sym-2064269"></a>

## _XMICO4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12754 · function

```
XMFINLINE _XMICO4 & _XMICO4::operator =(CONST UINT64 Packed)
```

Границы Ctags · строки 12754–12761

```
12759 Записывает в v значение Packed
12760 Возвращает *this
```

<a id="sym-2064270"></a>

## _XMUICON4::_XMUICON4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12771 · function

```
XMFINLINE _XMUICON4::_XMUICON4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12771–12780

```
12779 Вызывает XMStoreUIcoN4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064271"></a>

## _XMUICON4::_XMUICON4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12784 · function

```
XMFINLINE _XMUICON4::_XMUICON4(CONST FLOAT * pArray)
```

AST · строки 12784–12790

```
12789 Вызывает XMStoreUIcoN4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064272"></a>

## _XMUICON4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12794 · function

```
XMFINLINE _XMUICON4 & _XMUICON4::operator =(CONST _XMUICON4 & UIcoN4)
```

Границы Ctags · строки 12794–12801

```
12799 Записывает в v значение UIcoN4.v
12800 Возвращает *this
```

<a id="sym-2064273"></a>

## _XMUICON4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12805 · function

```
XMFINLINE _XMUICON4 & _XMUICON4::operator =(CONST UINT64 Packed)
```

Границы Ctags · строки 12805–12812

```
12810 Записывает в v значение Packed
12811 Возвращает *this
```

<a id="sym-2064274"></a>

## _XMUICO4::_XMUICO4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12822 · function

```
XMFINLINE _XMUICO4::_XMUICO4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12822–12831

```
12830 Вызывает XMStoreUIco4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064275"></a>

## _XMUICO4::_XMUICO4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12835 · function

```
XMFINLINE _XMUICO4::_XMUICO4(CONST FLOAT * pArray)
```

AST · строки 12835–12841

```
12840 Вызывает XMStoreUIco4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064276"></a>

## _XMUICO4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12845 · function

```
XMFINLINE _XMUICO4 & _XMUICO4::operator =(CONST _XMUICO4 & UIco4)
```

Границы Ctags · строки 12845–12852

```
12850 Записывает в v значение UIco4.v
12851 Возвращает *this
```

<a id="sym-2064277"></a>

## _XMUICO4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12856 · function

```
XMFINLINE _XMUICO4 & _XMUICO4::operator =(CONST UINT64 Packed)
```

Границы Ctags · строки 12856–12863

```
12861 Записывает в v значение Packed
12862 Возвращает *this
```

<a id="sym-2064278"></a>

## _XMCOLOR::_XMCOLOR

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12873 · function

```
XMFINLINE _XMCOLOR::_XMCOLOR(FLOAT _r,FLOAT _g,FLOAT _b,FLOAT _a)
```

AST · строки 12873–12882

```
12881 Вызывает XMStoreColor(this, XMVectorSet(_r, _g, _b, _a))
```

<a id="sym-2064279"></a>

## _XMCOLOR::_XMCOLOR

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12886 · function

```
XMFINLINE _XMCOLOR::_XMCOLOR(CONST FLOAT * pArray)
```

AST · строки 12886–12892

```
12891 Вызывает XMStoreColor(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064280"></a>

## _XMCOLOR::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12896 · function

```
XMFINLINE _XMCOLOR & _XMCOLOR::operator =(CONST _XMCOLOR & Color)
```

Границы Ctags · строки 12896–12903

```
12901 Записывает в c значение Color.c
12902 Возвращает *this
```

<a id="sym-2064281"></a>

## _XMCOLOR::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12907 · function

```
XMFINLINE _XMCOLOR & _XMCOLOR::operator =(CONST UINT Color)
```

Границы Ctags · строки 12907–12914

```
12912 Записывает в c значение Color
12913 Возвращает *this
```

<a id="sym-2064282"></a>

## _XMBYTEN4::_XMBYTEN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12924 · function

```
XMFINLINE _XMBYTEN4::_XMBYTEN4(CONST CHAR * pArray)
```

AST · строки 12924–12933

```
12929 Записывает в x значение pArray[0]
12930 Записывает в y значение pArray[1]
12931 Записывает в z значение pArray[2]
12932 Записывает в w значение pArray[3]
```

<a id="sym-2064283"></a>

## _XMBYTEN4::_XMBYTEN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12937 · function

```
XMFINLINE _XMBYTEN4::_XMBYTEN4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12937–12946

```
12945 Вызывает XMStoreByteN4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064284"></a>

## _XMBYTEN4::_XMBYTEN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12950 · function

```
XMFINLINE _XMBYTEN4::_XMBYTEN4(CONST FLOAT * pArray)
```

AST · строки 12950–12956

```
12955 Вызывает XMStoreByteN4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064285"></a>

## _XMBYTEN4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12960 · function

```
XMFINLINE _XMBYTEN4 & _XMBYTEN4::operator =(CONST _XMBYTEN4 & ByteN4)
```

Границы Ctags · строки 12960–12970

```
12965 Записывает в x значение ByteN4.x
12966 Записывает в y значение ByteN4.y
12967 Записывает в z значение ByteN4.z
12968 Записывает в w значение ByteN4.w
12969 Возвращает *this
```

<a id="sym-2064286"></a>

## _XMBYTE4::_XMBYTE4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12980 · function

```
XMFINLINE _XMBYTE4::_XMBYTE4(CONST CHAR * pArray)
```

AST · строки 12980–12989

```
12985 Записывает в x значение pArray[0]
12986 Записывает в y значение pArray[1]
12987 Записывает в z значение pArray[2]
12988 Записывает в w значение pArray[3]
```

<a id="sym-2064287"></a>

## _XMBYTE4::_XMBYTE4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 12993 · function

```
XMFINLINE _XMBYTE4::_XMBYTE4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 12993–13002

```
13001 Вызывает XMStoreByte4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064288"></a>

## _XMBYTE4::_XMBYTE4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13006 · function

```
XMFINLINE _XMBYTE4::_XMBYTE4(CONST FLOAT * pArray)
```

AST · строки 13006–13012

```
13011 Вызывает XMStoreByte4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064289"></a>

## _XMBYTE4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13016 · function

```
XMFINLINE _XMBYTE4 & _XMBYTE4::operator =(CONST _XMBYTE4 & Byte4)
```

Границы Ctags · строки 13016–13026

```
13021 Записывает в x значение Byte4.x
13022 Записывает в y значение Byte4.y
13023 Записывает в z значение Byte4.z
13024 Записывает в w значение Byte4.w
13025 Возвращает *this
```

<a id="sym-2064290"></a>

## _XMUBYTEN4::_XMUBYTEN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13036 · function

```
XMFINLINE _XMUBYTEN4::_XMUBYTEN4(CONST BYTE * pArray)
```

AST · строки 13036–13045

```
13041 Записывает в x значение pArray[0]
13042 Записывает в y значение pArray[1]
13043 Записывает в z значение pArray[2]
13044 Записывает в w значение pArray[3]
```

<a id="sym-2064291"></a>

## _XMUBYTEN4::_XMUBYTEN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13049 · function

```
XMFINLINE _XMUBYTEN4::_XMUBYTEN4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 13049–13058

```
13057 Вызывает XMStoreUByteN4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064292"></a>

## _XMUBYTEN4::_XMUBYTEN4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13062 · function

```
XMFINLINE _XMUBYTEN4::_XMUBYTEN4(CONST FLOAT * pArray)
```

AST · строки 13062–13068

```
13067 Вызывает XMStoreUByteN4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064293"></a>

## _XMUBYTEN4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13072 · function

```
XMFINLINE _XMUBYTEN4 & _XMUBYTEN4::operator =(CONST _XMUBYTEN4 & UByteN4)
```

Границы Ctags · строки 13072–13082

```
13077 Записывает в x значение UByteN4.x
13078 Записывает в y значение UByteN4.y
13079 Записывает в z значение UByteN4.z
13080 Записывает в w значение UByteN4.w
13081 Возвращает *this
```

<a id="sym-2064294"></a>

## _XMUBYTE4::_XMUBYTE4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13092 · function

```
XMFINLINE _XMUBYTE4::_XMUBYTE4(CONST BYTE * pArray)
```

AST · строки 13092–13101

```
13097 Записывает в x значение pArray[0]
13098 Записывает в y значение pArray[1]
13099 Записывает в z значение pArray[2]
13100 Записывает в w значение pArray[3]
```

<a id="sym-2064295"></a>

## _XMUBYTE4::_XMUBYTE4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13105 · function

```
XMFINLINE _XMUBYTE4::_XMUBYTE4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 13105–13114

```
13113 Вызывает XMStoreUByte4(this, XMVectorSet(_x, _y, _z, _w))
```

<a id="sym-2064296"></a>

## _XMUBYTE4::_XMUBYTE4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13118 · function

```
XMFINLINE _XMUBYTE4::_XMUBYTE4(CONST FLOAT * pArray)
```

AST · строки 13118–13124

```
13123 Вызывает XMStoreUByte4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064297"></a>

## _XMUBYTE4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13128 · function

```
XMFINLINE _XMUBYTE4 & _XMUBYTE4::operator =(CONST _XMUBYTE4 & UByte4)
```

Границы Ctags · строки 13128–13138

```
13133 Записывает в x значение UByte4.x
13134 Записывает в y значение UByte4.y
13135 Записывает в z значение UByte4.z
13136 Записывает в w значение UByte4.w
13137 Возвращает *this
```

<a id="sym-2064298"></a>

## _XMUNIBBLE4::_XMUNIBBLE4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13148 · function

```
XMFINLINE _XMUNIBBLE4::_XMUNIBBLE4(CONST CHAR * pArray)
```

AST · строки 13148–13157

```
13153 Записывает в x значение pArray[0]
13154 Записывает в y значение pArray[1]
13155 Записывает в z значение pArray[2]
13156 Записывает в w значение pArray[3]
```

<a id="sym-2064299"></a>

## _XMUNIBBLE4::_XMUNIBBLE4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13161 · function

```
XMFINLINE _XMUNIBBLE4::_XMUNIBBLE4(FLOAT _x,FLOAT _y,FLOAT _z,FLOAT _w)
```

AST · строки 13161–13170

```
13169 Вызывает XMStoreUNibble4(this, XMVectorSet( _x, _y, _z, _w ))
```

<a id="sym-2064300"></a>

## _XMUNIBBLE4::_XMUNIBBLE4

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13174 · function

```
XMFINLINE _XMUNIBBLE4::_XMUNIBBLE4(CONST FLOAT * pArray)
```

AST · строки 13174–13180

```
13179 Вызывает XMStoreUNibble4(this, XMLoadFloat4((XMFLOAT4*)pArray))
```

<a id="sym-2064301"></a>

## _XMUNIBBLE4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13184 · function

```
XMFINLINE _XMUNIBBLE4 & _XMUNIBBLE4::operator =(CONST _XMUNIBBLE4 & UNibble4)
```

Границы Ctags · строки 13184–13191

```
13189 Записывает в v значение UNibble4.v
13190 Возвращает *this
```

<a id="sym-2064302"></a>

## _XMUNIBBLE4::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13195 · function

```
XMFINLINE _XMUNIBBLE4 & _XMUNIBBLE4::operator =(CONST USHORT Packed)
```

Границы Ctags · строки 13195–13202

```
13200 Записывает в v значение Packed
13201 Возвращает *this
```

<a id="sym-2064303"></a>

## _XMU555::_XMU555

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13212 · function

```
XMFINLINE _XMU555::_XMU555(CONST CHAR * pArray,BOOL _w)
```

AST · строки 13212–13222

```
13218 Записывает в x значение pArray[0]
13219 Записывает в y значение pArray[1]
13220 Записывает в z значение pArray[2]
13221 Записывает в w значение _w
```

<a id="sym-2064304"></a>

## _XMU555::_XMU555

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13226 · function

```
XMFINLINE _XMU555::_XMU555(FLOAT _x,FLOAT _y,FLOAT _z,BOOL _w)
```

AST · строки 13226–13235

```
13234 Вызывает XMStoreU555(this, XMVectorSet(_x, _y, _z, ((_w) ? 1.0f : 0.0f) ))
```

<a id="sym-2064305"></a>

## _XMU555::_XMU555

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13239 · function

```
XMFINLINE _XMU555::_XMU555(CONST FLOAT * pArray,BOOL _w)
```

AST · строки 13239–13247

```
13245 Объявляет — XMVECTOR V = XMLoadFloat3((XMFLOAT3*)pArray);
13246 Вызывает XMStoreU555(this, XMVectorSetW(V, ((_w) ? 1.0f : 0.0f) ))
```

<a id="sym-2064306"></a>

## _XMU555::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13251 · function

```
XMFINLINE _XMU555 & _XMU555::operator =(CONST _XMU555 & U555)
```

Границы Ctags · строки 13251–13258

```
13256 Записывает в v значение U555.v
13257 Возвращает *this
```

<a id="sym-2064307"></a>

## _XMU555::operator =

Source/ThirdParty/Windows/DirectX/include/xnamathvector.inl, строка 13262 · function

```
XMFINLINE _XMU555 & _XMU555::operator =(CONST USHORT Packed)
```

Границы Ctags · строки 13262–13269

```
13267 Записывает в v значение Packed
13268 Возвращает *this
```

<a id="sym-2064308"></a>

## PIXEventsDetail::PIXCopyEventArguments

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 32 · function

```
void PIXEventsDetail::PIXCopyEventArguments(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit)
```

AST · строки 32–37

```
35 Вызывает UNREFERENCED_PARAMETER(destination)
36 Вызывает UNREFERENCED_PARAMETER(limit)
```

<a id="sym-2064309"></a>

## PIXEventsDetail::PIXCopyEventArguments

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 40 · function

```
void PIXEventsDetail::PIXCopyEventArguments(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,ARG const & arg,ARGS const &...args)
```

AST · строки 40–44

```
42 Вызывает PIXCopyEventArgument(destination, limit, arg)
43 Вызывает PIXCopyEventArguments(destination, limit, args...)
```

<a id="sym-2064310"></a>

## PIXEventsDetail::PIXCopyStringArguments

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 47 · function

```
void PIXEventsDetail::PIXCopyStringArguments(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,ARG const & arg,ARGS const &...args)
```

AST · строки 47–51

```
49 Вызывает PIXCopyStringArgument(destination, limit, arg)
50 Вызывает PIXCopyEventArguments(destination, limit, args...)
```

<a id="sym-2064311"></a>

## PIXEventsDetail::PIXCopyStringArgumentsWithContext

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 54 · function

```
void PIXEventsDetail::PIXCopyStringArgumentsWithContext(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,void * context,ARG const & arg,ARGS const &...args)
```

AST · строки 54–65

```
56 Ветка препроцессора — #ifdef PIX_XBOX
57   Вызывает UNREFERENCED_PARAMETER(context)
58   Вызывает PIXCopyStringArgument(destination, limit, arg)
59   Вызывает PIXCopyEventArguments(destination, limit, args...)
60   Ветка препроцессора — #else
61     Вызывает PIXCopyEventArgument(destination, limit, context)
62     Вызывает PIXCopyStringArgument(destination, limit, arg)
63     Вызывает PIXCopyEventArguments(destination, limit, args...)
```

<a id="sym-2064312"></a>

## PIXEventsDetail::PIXGetEventSize

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 67 · function

```
UINT8 PIXEventsDetail::PIXGetEventSize(const UINT64 * end,const UINT64 * start)
```

AST · строки 67–72

```
69 Объявляет — const UINT64 actualEventSize = end - start;
71 Возвращает static_cast<UINT8>(actualEventSize > PIXEventsSizeMax ? PIXEventsSizeMax : actualEventSize)
```

<a id="sym-2064313"></a>

## PIXEventsDetail::PIXEncodeStringIsAnsi

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 75 · function

```
UINT8 PIXEventsDetail::PIXEncodeStringIsAnsi()
```

AST · строки 75–78

```
77 Возвращает PIX_EVENT_METADATA_NONE
```

<a id="sym-2064314"></a>

## PIXEventsDetail::PIXEncodeStringIsAnsi

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 81 · function

```
UINT8 PIXEventsDetail::PIXEncodeStringIsAnsi()
```

AST · строки 81–84

```
83 Возвращает PIX_EVENT_METADATA_STRING_IS_ANSI
```

<a id="sym-2064315"></a>

## PIXEventsDetail::PIXEncodeStringIsAnsi

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 87 · function

```
UINT8 PIXEventsDetail::PIXEncodeStringIsAnsi()
```

AST · строки 87–90

```
89 Возвращает PIX_EVENT_METADATA_STRING_IS_ANSI
```

<a id="sym-2064316"></a>

## PIXEventsDetail::PIXBeginEventAllocate

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 93 · function

```
void PIXEventsDetail::PIXBeginEventAllocate(PIXEventsThreadInfo * threadInfo,UINT64 color,STR formatString,ARGS...args)
```

AST · строки 93–118

```
95 Объявляет — UINT64 time = PIXEventsReplaceBlock(threadInfo, false);
96 Если (!time)
97   Завершает вызов без значения
99 Объявляет — UINT64* destination = threadInfo->destination;
100 Объявляет — UINT64* limit = threadInfo->biasedLimit;
101 Если (destination >= limit)
102   Завершает вызов без значения
104 Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
105 Объявляет — UINT64* eventDestination = destination++;
106 Записывает в *destination++ значение color
108 Вызывает PIXCopyStringArguments(destination, limit, formatString, args...)
109 Записывает в *destination значение PIXEventsBlockEndMarker
111 Объявляет — const UINT8 eventSize = PIXGetEventSize(destination, threadInfo->destination);
112 Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_HAS_COLOR | PIXEncodeStringIsAnsi<STR>();
115 Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_BeginEvent, eventSize, eventMetadata)
117 Записывает в threadInfo->destination значение destination
```

<a id="sym-2064317"></a>

## PIXEventsDetail::PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 121 · function

```
void PIXEventsDetail::PIXBeginEvent(UINT64 color,STR formatString,ARGS...args)
```

AST · строки 121–151

```
123 Объявляет — PIXEventsThreadInfo* threadInfo = PIXGetThreadInfo();
124 Объявляет — UINT64* limit = threadInfo->biasedLimit;
125 Если (limit != nullptr)
127   Объявляет — UINT64* destination = threadInfo->destination;
128   Если (destination < limit)
130     Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
131     Объявляет — UINT64 time = PIXGetTimestampCounter();
132     Объявляет — UINT64* eventDestination = destination++;
133     Записывает в *destination++ значение color
135     Вызывает PIXCopyStringArguments(destination, limit, formatString, args...)
136     Записывает в *destination значение PIXEventsBlockEndMarker
138     Объявляет — const UINT8 eventSize = PIXGetEventSize(destination, threadInfo->destination);
139     Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_HAS_COLOR | PIXEncodeStringIsAnsi<STR>();
142     Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_BeginEvent, eventSize, eventMetadata)
144     Записывает в threadInfo->destination значение destination
146   Иначе
148     Вызывает PIXBeginEventAllocate(threadInfo, color, formatString, args...)
```

<a id="sym-2064318"></a>

## PIXEventsDetail::PIXBeginEventAllocate

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 154 · function

```
void PIXEventsDetail::PIXBeginEventAllocate(PIXEventsThreadInfo * threadInfo,UINT8 color,STR formatString,ARGS...args)
```

AST · строки 154–178

```
156 Объявляет — UINT64 time = PIXEventsReplaceBlock(threadInfo, false);
157 Если (!time)
158   Завершает вызов без значения
160 Объявляет — UINT64* destination = threadInfo->destination;
161 Объявляет — UINT64* limit = threadInfo->biasedLimit;
162 Если (destination >= limit)
163   Завершает вызов без значения
165 Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
166 Объявляет — UINT64* eventDestination = destination++;
168 Вызывает PIXCopyStringArguments(destination, limit, formatString, args...)
169 Записывает в *destination значение PIXEventsBlockEndMarker
171 Объявляет — const UINT8 eventSize = PIXGetEventSize(destination, threadInfo->destination);
172 Объявляет — const UINT8 eventMetadata = PIXEncodeStringIsAnsi<STR>() | PIXEncodeIndexColor(color);
175 Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_BeginEvent, eventSize, eventMetadata)
177 Записывает в threadInfo->destination значение destination
```

<a id="sym-2064319"></a>

## PIXEventsDetail::PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 181 · function

```
void PIXEventsDetail::PIXBeginEvent(UINT8 color,STR formatString,ARGS...args)
```

AST · строки 181–210

```
183 Объявляет — PIXEventsThreadInfo* threadInfo = PIXGetThreadInfo();
184 Объявляет — UINT64* limit = threadInfo->biasedLimit;
185 Если (limit != nullptr)
187   Объявляет — UINT64* destination = threadInfo->destination;
188   Если (destination < limit)
190     Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
191     Объявляет — UINT64 time = PIXGetTimestampCounter();
192     Объявляет — UINT64* eventDestination = destination++;
194     Вызывает PIXCopyStringArguments(destination, limit, formatString, args...)
195     Записывает в *destination значение PIXEventsBlockEndMarker
197     Объявляет — const UINT8 eventSize = PIXGetEventSize(destination, threadInfo->destination);
198     Объявляет — const UINT8 eventMetadata = PIXEncodeStringIsAnsi<STR>() | PIXEncodeIndexColor(color);
201     Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_BeginEvent, eventSize, eventMetadata)
203     Записывает в threadInfo->destination значение destination
205   Иначе
207     Вызывает PIXBeginEventAllocate(threadInfo, color, formatString, args...)
```

<a id="sym-2064320"></a>

## PIXEventsDetail::PIXSetMarkerAllocate

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 213 · function

```
void PIXEventsDetail::PIXSetMarkerAllocate(PIXEventsThreadInfo * threadInfo,UINT64 color,STR formatString,ARGS...args)
```

AST · строки 213–239

```
215 Объявляет — UINT64 time = PIXEventsReplaceBlock(threadInfo, false);
216 Если (!time)
217   Завершает вызов без значения
219 Объявляет — UINT64* destination = threadInfo->destination;
220 Объявляет — UINT64* limit = threadInfo->biasedLimit;
222 Если (destination >= limit)
223   Завершает вызов без значения
225 Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
226 Объявляет — UINT64* eventDestination = destination++;
227 Записывает в *destination++ значение color
229 Вызывает PIXCopyStringArguments(destination, limit, formatString, args...)
230 Записывает в *destination значение PIXEventsBlockEndMarker
232 Объявляет — const UINT8 eventSize = PIXGetEventSize(destination, threadInfo->destination);
233 Объявляет — const UINT8 eventMetadata = PIXEncodeStringIsAnsi<STR>() | PIX_EVENT_METADATA_HAS_COLOR;
236 Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_SetMarker, eventSize, eventMetadata)
238 Записывает в threadInfo->destination значение destination
```

<a id="sym-2064321"></a>

## PIXEventsDetail::PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 242 · function

```
void PIXEventsDetail::PIXSetMarker(UINT64 color,STR formatString,ARGS...args)
```

AST · строки 242–272

```
244 Объявляет — PIXEventsThreadInfo* threadInfo = PIXGetThreadInfo();
245 Объявляет — UINT64* limit = threadInfo->biasedLimit;
246 Если (limit != nullptr)
248   Объявляет — UINT64* destination = threadInfo->destination;
249   Если (destination < limit)
251     Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
252     Объявляет — UINT64 time = PIXGetTimestampCounter();
253     Объявляет — UINT64* eventDestination = destination++;
254     Записывает в *destination++ значение color
256     Вызывает PIXCopyStringArguments(destination, limit, formatString, args...)
257     Записывает в *destination значение PIXEventsBlockEndMarker
259     Объявляет — const UINT8 eventSize = PIXGetEventSize(destination, threadInfo->destination);
260     Объявляет — const UINT8 eventMetadata = PIXEncodeStringIsAnsi<STR>() | PIX_EVENT_METADATA_HAS_COLOR;
263     Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_SetMarker, eventSize, eventMetadata)
265     Записывает в threadInfo->destination значение destination
267   Иначе
269     Вызывает PIXSetMarkerAllocate(threadInfo, color, formatString, args...)
```

<a id="sym-2064322"></a>

## PIXEventsDetail::PIXSetMarkerAllocate

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 275 · function

```
void PIXEventsDetail::PIXSetMarkerAllocate(PIXEventsThreadInfo * threadInfo,UINT8 color,STR formatString,ARGS...args)
```

AST · строки 275–300

```
277 Объявляет — UINT64 time = PIXEventsReplaceBlock(threadInfo, false);
278 Если (!time)
279   Завершает вызов без значения
281 Объявляет — UINT64* destination = threadInfo->destination;
282 Объявляет — UINT64* limit = threadInfo->biasedLimit;
284 Если (destination >= limit)
285   Завершает вызов без значения
287 Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
288 Объявляет — UINT64* eventDestination = destination++;
290 Вызывает PIXCopyStringArguments(destination, limit, formatString, args...)
291 Записывает в *destination значение PIXEventsBlockEndMarker
293 Объявляет — const UINT8 eventSize = PIXGetEventSize(destination, threadInfo->destination);
294 Объявляет — const UINT8 eventMetadata = PIXEncodeStringIsAnsi<STR>() | PIXEncodeIndexColor(color);
297 Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_SetMarker, eventSize, eventMetadata)
299 Записывает в threadInfo->destination значение destination
```

<a id="sym-2064323"></a>

## PIXEventsDetail::PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 303 · function

```
void PIXEventsDetail::PIXSetMarker(UINT8 color,STR formatString,ARGS...args)
```

AST · строки 303–332

```
305 Объявляет — PIXEventsThreadInfo* threadInfo = PIXGetThreadInfo();
306 Объявляет — UINT64* limit = threadInfo->biasedLimit;
307 Если (limit != nullptr)
309   Объявляет — UINT64* destination = threadInfo->destination;
310   Если (destination < limit)
312     Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
313     Объявляет — UINT64 time = PIXGetTimestampCounter();
314     Объявляет — UINT64* eventDestination = destination++;
316     Вызывает PIXCopyStringArguments(destination, limit, formatString, args...)
317     Записывает в *destination значение PIXEventsBlockEndMarker
319     Объявляет — const UINT8 eventSize = PIXGetEventSize(destination, threadInfo->destination);
320     Объявляет — const UINT8 eventMetadata = PIXEncodeStringIsAnsi<STR>() | PIXEncodeIndexColor(color);
323     Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_SetMarker, eventSize, eventMetadata)
325     Записывает в threadInfo->destination значение destination
327   Иначе
329     Вызывает PIXSetMarkerAllocate(threadInfo, color, formatString, args...)
```

<a id="sym-2064324"></a>

## PIXEventsDetail::PIXBeginEventOnContextCpuAllocate

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 335 · function

```
void PIXEventsDetail::PIXBeginEventOnContextCpuAllocate(UINT64 * & eventDestination,UINT8 & eventSize,PIXEventsThreadInfo * threadInfo,void * context,UINT64 color,STR formatString,ARGS...args)
```

AST · строки 335–368

```
337 Объявляет — UINT64 time = PIXEventsReplaceBlock(threadInfo, false);
338 Если (!time)
340   Записывает в eventDestination значение nullptr
341   Завершает вызов без значения
344 Объявляет — UINT64* destination = threadInfo->destination;
345 Объявляет — UINT64* limit = threadInfo->biasedLimit;
347 Если (destination >= limit)
349   Записывает в eventDestination значение nullptr
350   Завершает вызов без значения
353 Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
354 Записывает в eventDestination значение destination++
355 Записывает в *destination++ значение color
357 Вызывает PIXCopyStringArgumentsWithContext(destination, limit, context, formatString, args...)
358 Записывает в *destination значение PIXEventsBlockEndMarker
360 Записывает в eventSize значение PIXGetEventSize(destination, threadInfo->destination)
361 Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_ON_CONTEXT | PIXEncodeStringIsAnsi<STR>() | PIX_EVENT_METADATA_HAS_COLOR;
365 Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_BeginEvent, eventSize, eventMetadata)
367 Записывает в threadInfo->destination значение destination
```

<a id="sym-2064325"></a>

## PIXEventsDetail::PIXBeginEventOnContextCpu

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 371 · function

```
void PIXEventsDetail::PIXBeginEventOnContextCpu(UINT64 * & eventDestination,UINT8 & eventSize,void * context,UINT64 color,STR formatString,ARGS...args)
```

AST · строки 371–405

```
373 Объявляет — PIXEventsThreadInfo* threadInfo = PIXGetThreadInfo();
374 Объявляет — UINT64* limit = threadInfo->biasedLimit;
375 Если (limit == nullptr)
377   Записывает в eventDestination значение nullptr
378   Завершает вызов без значения
381 Объявляет — UINT64* destination = threadInfo->destination;
382 Если (destination < limit)
384   Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
385   Объявляет — UINT64 time = PIXGetTimestampCounter();
386   Записывает в eventDestination значение destination++
387   Записывает в *destination++ значение color
389   Вызывает PIXCopyStringArgumentsWithContext(destination, limit, context, formatString, args...)
390   Записывает в *destination значение PIXEventsBlockEndMarker
392   Записывает в eventSize значение PIXGetEventSize(destination, threadInfo->destination)
393   Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_ON_CONTEXT | PIXEncodeStringIsAnsi<STR>() | PIX_EVENT_METADATA_HAS_COLOR;
397   Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_BeginEvent, eventSize, eventMetadata)
399   Записывает в threadInfo->destination значение destination
401 Иначе
403   Вызывает PIXBeginEventOnContextCpuAllocate(eventDestination, eventSize, threadInfo, context, color, formatString, args...)
```

<a id="sym-2064326"></a>

## PIXEventsDetail::PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 408 · function

```
void PIXEventsDetail::PIXBeginEvent(CONTEXT * context,UINT64 color,STR formatString,ARGS...args)
```

AST с фрагментами · строки 408–449

```
410 Объявляет — UINT64* destination = nullptr;
411 Объявляет — UINT8 eventSize = 0u;
413 Ветка препроцессора — #ifdef PIX_CONTEXT_EMIT_CPU_EVENTS
414   Вызывает PIXBeginEventOnContextCpu(destination, eventSize, context, color, formatString, args...)
417 Ветка препроцессора — #ifdef PIX_USE_GPU_MARKERS_V2
418   Если (destination != nullptr)
420     Вызывает PIXInsertTimingMarkerOnContextForBeginEvent(context, PIXEvent_BeginEvent, static_cast<void*>(destination), eventSize * sizeof(UINT64))
422   Фрагмент с неоднозначным синтаксисом — else
425 Объявляет — UINT64 buffer[PIXEventsGraphicsRecordSpaceQwords];
427 Ветка препроцессора — #ifdef PIX_USE_GPU_MARKERS_V2
428   Записывает в destination значение buffer
429   Объявляет — UINT64* limit = buffer + PIXEventsGraphicsRecordSpaceQwords - PIXEventsReservedTailSpaceQwords;
431   Объявляет — UINT64* eventDestination = destination++;
432   Записывает в *destination++ значение color
434   Вызывает PIXCopyStringArgumentsWithContext(destination, limit, context, formatString, args...)
435   Записывает в *destination значение 0ull
437   Записывает в eventSize значение static_cast<const UINT8>(destination - buffer)
438   Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_ON_CONTEXT | PIXEncodeStringIsAnsi<STR>() | PIX_EVENT_METADATA_HAS_COLOR;
442   Записывает в *eventDestination значение PIXEncodeEventInfo(0, PIXEvent_BeginEvent, eventSize, eventMetadata)
443   Вызывает PIXInsertGPUMarkerOnContextForBeginEvent(context, PIXEvent_BeginEvent, static_cast<void*>(buffer), static_cast<UINT>(reinterpret_cast<BYTE*>(destination) - reinterpret_cast<BYTE*>(buffer)))
444   Ветка препроцессора — #else
445     Записывает в destination значение PixEventsLegacy::EncodeBeginEventForContext(buffer, color, formatString, args...)
446     Вызывает PIXBeginGPUEventOnContext(context, static_cast<void*>(buffer), static_cast<UINT>(reinterpret_cast<BYTE*>(destination) - reinterpret_cast<BYTE*>(buffer)))
```

<a id="sym-2064327"></a>

## PIXEventsDetail::PIXBeginEventOnContextCpuAllocate

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 452 · function

```
void PIXEventsDetail::PIXBeginEventOnContextCpuAllocate(UINT64 * & eventDestination,UINT8 & eventSize,PIXEventsThreadInfo * threadInfo,void * context,UINT8 color,STR formatString,ARGS...args)
```

AST · строки 452–484

```
454 Объявляет — UINT64 time = PIXEventsReplaceBlock(threadInfo, false);
455 Если (!time)
457   Записывает в eventDestination значение nullptr
458   Завершает вызов без значения
461 Объявляет — UINT64* destination = threadInfo->destination;
462 Объявляет — UINT64* limit = threadInfo->biasedLimit;
464 Если (destination >= limit)
466   Записывает в eventDestination значение nullptr
467   Завершает вызов без значения
470 Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
471 Записывает в eventDestination значение destination++
473 Вызывает PIXCopyStringArgumentsWithContext(destination, limit, context, formatString, args...)
474 Записывает в *destination значение PIXEventsBlockEndMarker
476 Записывает в eventSize значение PIXGetEventSize(destination, threadInfo->destination)
477 Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_ON_CONTEXT | PIXEncodeStringIsAnsi<STR>() | PIXEncodeIndexColor(color);
481 Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_BeginEvent, eventSize, eventMetadata)
483 Записывает в threadInfo->destination значение destination
```

<a id="sym-2064328"></a>

## PIXEventsDetail::PIXBeginEventOnContextCpu

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 487 · function

```
void PIXEventsDetail::PIXBeginEventOnContextCpu(UINT64 * & eventDestination,UINT8 & eventSize,void * context,UINT8 color,STR formatString,ARGS...args)
```

AST · строки 487–520

```
489 Объявляет — PIXEventsThreadInfo* threadInfo = PIXGetThreadInfo();
490 Объявляет — UINT64* limit = threadInfo->biasedLimit;
491 Если (limit == nullptr)
493   Записывает в eventDestination значение nullptr
494   Завершает вызов без значения
497 Объявляет — UINT64* destination = threadInfo->destination;
498 Если (destination < limit)
500   Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
501   Объявляет — UINT64 time = PIXGetTimestampCounter();
502   Записывает в eventDestination значение destination++
504   Вызывает PIXCopyStringArgumentsWithContext(destination, limit, context, formatString, args...)
505   Записывает в *destination значение PIXEventsBlockEndMarker
507   Записывает в eventSize значение PIXGetEventSize(destination, threadInfo->destination)
508   Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_ON_CONTEXT | PIXEncodeStringIsAnsi<STR>() | PIXEncodeIndexColor(color);
512   Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_BeginEvent, eventSize, eventMetadata)
514   Записывает в threadInfo->destination значение destination
516 Иначе
518   Вызывает PIXBeginEventOnContextCpuAllocate(eventDestination, eventSize, threadInfo, context, color, formatString, args...)
```

<a id="sym-2064329"></a>

## PIXEventsDetail::PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 523 · function

```
void PIXEventsDetail::PIXBeginEvent(CONTEXT * context,UINT8 color,STR formatString,ARGS...args)
```

AST с фрагментами · строки 523–564

```
525 Объявляет — UINT64* destination = nullptr;
526 Объявляет — UINT8 eventSize = 0u;
528 Ветка препроцессора — #ifdef PIX_CONTEXT_EMIT_CPU_EVENTS
529   Вызывает PIXBeginEventOnContextCpu(destination, eventSize, context, color, formatString, args...)
532 Ветка препроцессора — #ifdef PIX_USE_GPU_MARKERS_V2
533   Если (destination != nullptr)
535     Вызывает PIXInsertTimingMarkerOnContextForBeginEvent(context, PIXEvent_BeginEvent, static_cast<void*>(destination), eventSize * sizeof(UINT64))
537   Фрагмент с неоднозначным синтаксисом — else
540 Объявляет — UINT64 buffer[PIXEventsGraphicsRecordSpaceQwords];
542 Ветка препроцессора — #ifdef PIX_USE_GPU_MARKERS_V2
543   Записывает в destination значение buffer
544   Объявляет — UINT64* limit = buffer + PIXEventsGraphicsRecordSpaceQwords - PIXEventsReservedTailSpaceQwords;
546   Объявляет — UINT64* eventDestination = destination++;
548   Вызывает PIXCopyStringArgumentsWithContext(destination, limit, context, formatString, args...)
549   Записывает в *destination значение 0ull
551   Записывает в eventSize значение static_cast<const UINT8>(destination - buffer)
552   Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_ON_CONTEXT | PIXEncodeStringIsAnsi<STR>() | PIXEncodeIndexColor(color);
556   Записывает в *eventDestination значение PIXEncodeEventInfo(0, PIXEvent_BeginEvent, eventSize, eventMetadata)
558   Вызывает PIXInsertGPUMarkerOnContextForBeginEvent(context, PIXEvent_BeginEvent, static_cast<void*>(buffer), static_cast<UINT>(reinterpret_cast<BYTE*>(destination) - reinterpret_cast<BYTE*>(buffer)))
559   Ветка препроцессора — #else
560     Записывает в destination значение PixEventsLegacy::EncodeBeginEventForContext(buffer, color, formatString, args...)
561     Вызывает PIXBeginGPUEventOnContext(context, static_cast<void*>(buffer), static_cast<UINT>(reinterpret_cast<BYTE*>(destination) - reinterpret_cast<BYTE*>(buffer)))
```

<a id="sym-2064330"></a>

## PIXEventsDetail::PIXSetMarkerOnContextCpuAllocate

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 567 · function

```
void PIXEventsDetail::PIXSetMarkerOnContextCpuAllocate(UINT64 * & eventDestination,UINT8 & eventSize,PIXEventsThreadInfo * threadInfo,void * context,UINT64 color,STR formatString,ARGS...args)
```

AST · строки 567–600

```
569 Объявляет — UINT64 time = PIXEventsReplaceBlock(threadInfo, false);
570 Если (!time)
572   Записывает в eventDestination значение nullptr
573   Завершает вызов без значения
576 Объявляет — UINT64* destination = threadInfo->destination;
577 Объявляет — UINT64* limit = threadInfo->biasedLimit;
579 Если (destination >= limit)
581   Записывает в eventDestination значение nullptr
582   Завершает вызов без значения
585 Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
586 Записывает в eventDestination значение destination++
587 Записывает в *destination++ значение color
589 Вызывает PIXCopyStringArgumentsWithContext(destination, limit, context, formatString, args...)
590 Записывает в *destination значение PIXEventsBlockEndMarker
592 Записывает в eventSize значение PIXGetEventSize(destination, threadInfo->destination)
593 Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_ON_CONTEXT | PIXEncodeStringIsAnsi<STR>() | PIX_EVENT_METADATA_HAS_COLOR;
597 Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_SetMarker, eventSize, eventMetadata)
599 Записывает в threadInfo->destination значение destination
```

<a id="sym-2064331"></a>

## PIXEventsDetail::PIXSetMarkerOnContextCpu

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 603 · function

```
void PIXEventsDetail::PIXSetMarkerOnContextCpu(UINT64 * & eventDestination,UINT8 & eventSize,void * context,UINT64 color,STR formatString,ARGS...args)
```

AST · строки 603–637

```
605 Объявляет — PIXEventsThreadInfo* threadInfo = PIXGetThreadInfo();
606 Объявляет — UINT64* limit = threadInfo->biasedLimit;
607 Если (limit == nullptr)
609   Записывает в eventDestination значение nullptr
610   Завершает вызов без значения
613 Объявляет — UINT64* destination = threadInfo->destination;
614 Если (destination < limit)
616   Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
617   Объявляет — UINT64 time = PIXGetTimestampCounter();
618   Записывает в eventDestination значение destination++
619   Записывает в *destination++ значение color
621   Вызывает PIXCopyStringArgumentsWithContext(destination, limit, context, formatString, args...)
622   Записывает в *destination значение PIXEventsBlockEndMarker
624   Записывает в eventSize значение PIXGetEventSize(destination, threadInfo->destination)
625   Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_ON_CONTEXT | PIXEncodeStringIsAnsi<STR>() | PIX_EVENT_METADATA_HAS_COLOR;
629   Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_SetMarker, eventSize, eventMetadata)
631   Записывает в threadInfo->destination значение destination
633 Иначе
635   Вызывает PIXSetMarkerOnContextCpuAllocate(eventDestination, eventSize, threadInfo, context, color, formatString, args...)
```

<a id="sym-2064332"></a>

## PIXEventsDetail::PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 640 · function

```
void PIXEventsDetail::PIXSetMarker(CONTEXT * context,UINT64 color,STR formatString,ARGS...args)
```

AST с фрагментами · строки 640–681

```
642 Объявляет — UINT64* destination = nullptr;
643 Объявляет — UINT8 eventSize = 0u;
645 Ветка препроцессора — #ifdef PIX_CONTEXT_EMIT_CPU_EVENTS
646   Вызывает PIXSetMarkerOnContextCpu(destination, eventSize, context, color, formatString, args...)
649 Ветка препроцессора — #ifdef PIX_USE_GPU_MARKERS_V2
650   Если (destination != nullptr)
652     Вызывает PIXInsertTimingMarkerOnContextForSetMarker(context, PIXEvent_SetMarker, static_cast<void*>(destination), eventSize * sizeof(UINT64))
654   Фрагмент с неоднозначным синтаксисом — else
657 Объявляет — UINT64 buffer[PIXEventsGraphicsRecordSpaceQwords];
659 Ветка препроцессора — #ifdef PIX_USE_GPU_MARKERS_V2
660   Записывает в destination значение buffer
661   Объявляет — UINT64* limit = buffer + PIXEventsGraphicsRecordSpaceQwords - PIXEventsReservedTailSpaceQwords;
663   Объявляет — UINT64* eventDestination = destination++;
664   Записывает в *destination++ значение color
666   Вызывает PIXCopyStringArgumentsWithContext(destination, limit, context, formatString, args...)
667   Записывает в *destination значение 0ull
669   Записывает в eventSize значение static_cast<const UINT8>(destination - buffer)
670   Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_ON_CONTEXT | PIXEncodeStringIsAnsi<STR>() | PIX_EVENT_METADATA_HAS_COLOR;
674   Записывает в *eventDestination значение PIXEncodeEventInfo(0, PIXEvent_SetMarker, eventSize, eventMetadata)
675   Вызывает PIXInsertGPUMarkerOnContextForSetMarker(context, PIXEvent_SetMarker, static_cast<void*>(buffer), static_cast<UINT>(reinterpret_cast<BYTE*>(destination) - reinterpret_cast<BYTE*>(buffer)))
676   Ветка препроцессора — #else
677     Записывает в destination значение PixEventsLegacy::EncodeSetMarkerForContext(buffer, color, formatString, args...)
678     Вызывает PIXSetGPUMarkerOnContext(context, static_cast<void*>(buffer), static_cast<UINT>(reinterpret_cast<BYTE*>(destination) - reinterpret_cast<BYTE*>(buffer)))
```

<a id="sym-2064333"></a>

## PIXEventsDetail::PIXSetMarkerOnContextCpuAllocate

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 684 · function

```
void PIXEventsDetail::PIXSetMarkerOnContextCpuAllocate(UINT64 * & eventDestination,UINT8 & eventSize,PIXEventsThreadInfo * threadInfo,void * context,UINT8 color,STR formatString,ARGS...args)
```

AST · строки 684–716

```
686 Объявляет — UINT64 time = PIXEventsReplaceBlock(threadInfo, false);
687 Если (!time)
689   Записывает в eventDestination значение nullptr
690   Завершает вызов без значения
693 Объявляет — UINT64* destination = threadInfo->destination;
694 Объявляет — UINT64* limit = threadInfo->biasedLimit;
696 Если (destination >= limit)
698   Записывает в eventDestination значение nullptr
699   Завершает вызов без значения
702 Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
703 Записывает в eventDestination значение destination++
705 Вызывает PIXCopyStringArgumentsWithContext(destination, limit, context, formatString, args...)
706 Записывает в *destination значение PIXEventsBlockEndMarker
708 Записывает в eventSize значение PIXGetEventSize(destination, threadInfo->destination)
709 Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_ON_CONTEXT | PIXEncodeStringIsAnsi<STR>() | PIXEncodeIndexColor(color);
713 Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_SetMarker, eventSize, eventMetadata)
715 Записывает в threadInfo->destination значение destination
```

<a id="sym-2064334"></a>

## PIXEventsDetail::PIXSetMarkerOnContextCpu

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 719 · function

```
void PIXEventsDetail::PIXSetMarkerOnContextCpu(UINT64 * & eventDestination,UINT8 & eventSize,void * context,UINT8 color,STR formatString,ARGS...args)
```

AST · строки 719–752

```
721 Объявляет — PIXEventsThreadInfo* threadInfo = PIXGetThreadInfo();
722 Объявляет — UINT64* limit = threadInfo->biasedLimit;
723 Если (limit == nullptr)
725   Записывает в eventDestination значение nullptr
726   Завершает вызов без значения
729 Объявляет — UINT64* destination = threadInfo->destination;
730 Если (destination < limit)
732   Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
733   Объявляет — UINT64 time = PIXGetTimestampCounter();
734   Записывает в eventDestination значение destination++
736   Вызывает PIXCopyStringArgumentsWithContext(destination, limit, context, formatString, args...)
737   Записывает в *destination значение PIXEventsBlockEndMarker
739   Записывает в eventSize значение PIXGetEventSize(destination, threadInfo->destination)
740   Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_ON_CONTEXT | PIXEncodeStringIsAnsi<STR>() | PIXEncodeIndexColor(color);
744   Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_SetMarker, eventSize, eventMetadata)
746   Записывает в threadInfo->destination значение destination
748 Иначе
750   Вызывает PIXSetMarkerOnContextCpuAllocate(eventDestination, eventSize, threadInfo, context, color, formatString, args...)
```

<a id="sym-2064335"></a>

## PIXEventsDetail::PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 755 · function

```
void PIXEventsDetail::PIXSetMarker(CONTEXT * context,UINT8 color,STR formatString,ARGS...args)
```

AST с фрагментами · строки 755–795

```
757 Объявляет — UINT64* destination = nullptr;
758 Объявляет — UINT8 eventSize = 0u;
760 Ветка препроцессора — #ifdef PIX_CONTEXT_EMIT_CPU_EVENTS
761   Вызывает PIXSetMarkerOnContextCpu(destination, eventSize, context, color, formatString, args...)
764 Ветка препроцессора — #ifdef PIX_USE_GPU_MARKERS_V2
765   Если (destination != nullptr)
767     Вызывает PIXInsertTimingMarkerOnContextForSetMarker(context, PIXEvent_SetMarker, static_cast<void*>(destination), eventSize * sizeof(UINT64))
769   Фрагмент с неоднозначным синтаксисом — else
772 Объявляет — UINT64 buffer[PIXEventsGraphicsRecordSpaceQwords];
774 Ветка препроцессора — #ifdef PIX_USE_GPU_MARKERS_V2
775   Записывает в destination значение buffer
776   Объявляет — UINT64* limit = buffer + PIXEventsGraphicsRecordSpaceQwords - PIXEventsReservedTailSpaceQwords;
778   Объявляет — UINT64* eventDestination = destination++;
780   Вызывает PIXCopyStringArgumentsWithContext(destination, limit, context, formatString, args...)
781   Записывает в *destination значение 0ull
783   Записывает в eventSize значение static_cast<const UINT8>(destination - buffer)
784   Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_ON_CONTEXT | PIXEncodeStringIsAnsi<STR>() | PIXEncodeIndexColor(color);
788   Записывает в *eventDestination значение PIXEncodeEventInfo(0, PIXEvent_SetMarker, eventSize, eventMetadata)
789   Вызывает PIXInsertGPUMarkerOnContextForSetMarker(context, PIXEvent_SetMarker, static_cast<void*>(buffer), static_cast<UINT>(reinterpret_cast<BYTE*>(destination) - reinterpret_cast<BYTE*>(buffer)))
790   Ветка препроцессора — #else
791     Записывает в destination значение PixEventsLegacy::EncodeSetMarkerForContext(buffer, color, formatString, args...)
792     Вызывает PIXSetGPUMarkerOnContext(context, static_cast<void*>(buffer), static_cast<UINT>(reinterpret_cast<BYTE*>(destination) - reinterpret_cast<BYTE*>(buffer)))
```

<a id="sym-2064336"></a>

## PIXEventsDetail::PIXEndEventAllocate

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 797 · function

```
void PIXEventsDetail::PIXEndEventAllocate(PIXEventsThreadInfo * threadInfo)
```

AST · строки 797–816

```
799 Объявляет — UINT64 time = PIXEventsReplaceBlock(threadInfo, true);
800 Если (!time)
801   Завершает вызов без значения
803 Объявляет — UINT64* destination = threadInfo->destination;
804 Объявляет — UINT64* limit = threadInfo->biasedLimit;
806 Если (destination >= limit)
807   Завершает вызов без значения
809 Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
810 Объявляет — const UINT8 eventSize = 1;
811 Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_NONE;
812 Записывает в *destination++ значение PIXEncodeEventInfo(time, PIXEvent_EndEvent, eventSize, eventMetadata)
813 Записывает в *destination значение PIXEventsBlockEndMarker
815 Записывает в threadInfo->destination значение destination
```

<a id="sym-2064337"></a>

## PIXEventsDetail::PIXEndEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 818 · function

```
void PIXEventsDetail::PIXEndEvent()
```

AST · строки 818–841

```
820 Объявляет — PIXEventsThreadInfo* threadInfo = PIXGetThreadInfo();
821 Объявляет — UINT64* limit = threadInfo->biasedLimit;
822 Если (limit != nullptr)
824   Объявляет — UINT64* destination = threadInfo->destination;
825   Если (destination < limit)
827     Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
828     Объявляет — UINT64 time = PIXGetTimestampCounter();
829     Объявляет — const UINT8 eventSize = 1;
830     Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_NONE;
831     Записывает в *destination++ значение PIXEncodeEventInfo(time, PIXEvent_EndEvent, eventSize, eventMetadata)
832     Записывает в *destination значение PIXEventsBlockEndMarker
834     Записывает в threadInfo->destination значение destination
836   Иначе
838     Вызывает PIXEndEventAllocate(threadInfo)
```

<a id="sym-2064338"></a>

## PIXEventsDetail::PIXEndEventOnContextCpuAllocate

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 843 · function

```
UINT64 * PIXEventsDetail::PIXEndEventOnContextCpuAllocate(PIXEventsThreadInfo * threadInfo,void * context)
```

AST · строки 843–871

```
845 Объявляет — UINT64 time = PIXEventsReplaceBlock(threadInfo, true);
846 Если (!time)
847   Возвращает nullptr
849 Объявляет — UINT64* destination = threadInfo->destination;
850 Объявляет — UINT64* limit = threadInfo->biasedLimit;
852 Если (destination >= limit)
853   Возвращает nullptr
855 Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
856 Объявляет — UINT64* eventDestination = destination++;
857 Ветка препроцессора — #ifdef PIX_XBOX
858   Вызывает UNREFERENCED_PARAMETER(context)
859   Ветка препроцессора — #else
860     Вызывает PIXCopyEventArgument(destination, limit, context)
862 Записывает в * destination значение PIXEventsBlockEndMarker
864 Объявляет — const UINT8 eventSize = PIXGetEventSize(destination, threadInfo->destination);
865 Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_ON_CONTEXT;
866 Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_EndEvent, eventSize, eventMetadata)
868 Записывает в threadInfo->destination значение destination
870 Возвращает eventDestination
```

<a id="sym-2064339"></a>

## PIXEventsDetail::PIXEndEventOnContextCpu

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 873 · function

```
UINT64 * PIXEventsDetail::PIXEndEventOnContextCpu(void * context)
```

AST · строки 873–905

```
875 Объявляет — PIXEventsThreadInfo* threadInfo = PIXGetThreadInfo();
876 Объявляет — UINT64* limit = threadInfo->biasedLimit;
877 Если (limit != nullptr)
879   Объявляет — UINT64* destination = threadInfo->destination;
880   Если (destination < limit)
882     Обновляет limit операцией += с PIXEventsSafeFastCopySpaceQwords
883     Объявляет — UINT64 time = PIXGetTimestampCounter();
884     Объявляет — UINT64* eventDestination = destination++;
885     Ветка препроцессора — #ifndef PIX_XBOX
886       Вызывает PIXCopyEventArgument(destination, limit, context)
888     Записывает в * destination значение PIXEventsBlockEndMarker
890     Объявляет — const UINT8 eventSize = PIXGetEventSize(destination, threadInfo->destination);
891     Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_ON_CONTEXT;
892     Записывает в *eventDestination значение PIXEncodeEventInfo(time, PIXEvent_EndEvent, eventSize, eventMetadata)
894     Записывает в threadInfo->destination значение destination
896     Возвращает eventDestination
898   Иначе
900     Возвращает PIXEndEventOnContextCpuAllocate(threadInfo, context)
904 Возвращает nullptr
```

<a id="sym-2064340"></a>

## PIXEventsDetail::PIXEndEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 908 · function

```
void PIXEventsDetail::PIXEndEvent(CONTEXT * context)
```

AST с фрагментами · строки 908–937

```
910 Объявляет — UINT64* destination = nullptr;
911 Ветка препроцессора — #ifdef PIX_CONTEXT_EMIT_CPU_EVENTS
912   Записывает в destination значение PIXEndEventOnContextCpu(context)
915 Ветка препроцессора — #ifdef PIX_USE_GPU_MARKERS_V2
916   Если (destination != nullptr)
918     Вызывает PIXInsertTimingMarkerOnContextForEndEvent(context, PIXEvent_EndEvent)
920   Фрагмент с неоднозначным синтаксисом — else
923 Ветка препроцессора — #ifdef PIX_USE_GPU_MARKERS_V2
924   Объявляет — UINT64 buffer[PIXEventsGraphicsRecordSpaceQwords];
925   Записывает в destination значение buffer
927   Объявляет — UINT64* eventDestination = destination++;
929   Объявляет — const UINT8 eventSize = static_cast<const UINT8>(destination - buffer);
930   Объявляет — const UINT8 eventMetadata = PIX_EVENT_METADATA_NONE;
931   Записывает в *eventDestination значение PIXEncodeEventInfo(0, PIXEvent_EndEvent, eventSize, eventMetadata)
932   Вызывает PIXInsertGPUMarkerOnContextForEndEvent(context, PIXEvent_EndEvent, static_cast<void*>(buffer), static_cast<UINT>(reinterpret_cast<BYTE*>(destination) - reinterpret_cast<BYTE*>(buffer)))
933   Ветка препроцессора — #else
934     Вызывает PIXEndGPUEventOnContext(context)
```

<a id="sym-2064341"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 943 · function

```
void PIXBeginEvent(UINT64 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXBeginEvent с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 943–946

```
945 Вызывает PIXEventsDetail::PIXBeginEvent(color, formatString, args...)
```

<a id="sym-2064342"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 949 · function

```
void PIXBeginEvent(UINT64 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXBeginEvent с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 949–952

```
951 Вызывает PIXEventsDetail::PIXBeginEvent(color, formatString, args...)
```

<a id="sym-2064343"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 955 · function

```
void PIXBeginEvent(UINT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 955–958

```
957 Вызывает PIXEventsDetail::PIXBeginEvent(static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064344"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 961 · function

```
void PIXBeginEvent(UINT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 961–964

```
963 Вызывает PIXEventsDetail::PIXBeginEvent(static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064345"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 967 · function

```
void PIXBeginEvent(INT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 967–970

```
969 Вызывает PIXEventsDetail::PIXBeginEvent(static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064346"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 973 · function

```
void PIXBeginEvent(INT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 973–976

```
975 Вызывает PIXEventsDetail::PIXBeginEvent(static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064347"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 979 · function

```
void PIXBeginEvent(DWORD color,PCWSTR formatString,ARGS...args)
```

AST · строки 979–982

```
981 Вызывает PIXEventsDetail::PIXBeginEvent(static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064348"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 985 · function

```
void PIXBeginEvent(DWORD color,PCSTR formatString,ARGS...args)
```

AST · строки 985–988

```
987 Вызывает PIXEventsDetail::PIXBeginEvent(static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064349"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 991 · function

```
void PIXBeginEvent(UINT8 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXBeginEvent с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 991–994

```
993 Вызывает PIXEventsDetail::PIXBeginEvent(color, formatString, args...)
```

<a id="sym-2064350"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 997 · function

```
void PIXBeginEvent(UINT8 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXBeginEvent с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 997–1000

```
999 Вызывает PIXEventsDetail::PIXBeginEvent(color, formatString, args...)
```

<a id="sym-2064351"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1003 · function

```
void PIXSetMarker(UINT64 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXSetMarker с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1003–1006

```
1005 Вызывает PIXEventsDetail::PIXSetMarker(color, formatString, args...)
```

<a id="sym-2064352"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1009 · function

```
void PIXSetMarker(UINT64 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXSetMarker с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1009–1012

```
1011 Вызывает PIXEventsDetail::PIXSetMarker(color, formatString, args...)
```

<a id="sym-2064353"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1015 · function

```
void PIXSetMarker(UINT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1015–1018

```
1017 Вызывает PIXEventsDetail::PIXSetMarker(static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064354"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1021 · function

```
void PIXSetMarker(UINT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 1021–1024

```
1023 Вызывает PIXEventsDetail::PIXSetMarker(static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064355"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1027 · function

```
void PIXSetMarker(INT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1027–1030

```
1029 Вызывает PIXEventsDetail::PIXSetMarker(static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064356"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1033 · function

```
void PIXSetMarker(INT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 1033–1036

```
1035 Вызывает PIXEventsDetail::PIXSetMarker(static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064357"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1039 · function

```
void PIXSetMarker(DWORD color,PCWSTR formatString,ARGS...args)
```

AST · строки 1039–1042

```
1041 Вызывает PIXEventsDetail::PIXSetMarker(static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064358"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1045 · function

```
void PIXSetMarker(DWORD color,PCSTR formatString,ARGS...args)
```

AST · строки 1045–1048

```
1047 Вызывает PIXEventsDetail::PIXSetMarker(static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064359"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1051 · function

```
void PIXSetMarker(UINT8 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXSetMarker с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1051–1054

```
1053 Вызывает PIXEventsDetail::PIXSetMarker(color, formatString, args...)
```

<a id="sym-2064360"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1057 · function

```
void PIXSetMarker(UINT8 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXSetMarker с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1057–1060

```
1059 Вызывает PIXEventsDetail::PIXSetMarker(color, formatString, args...)
```

<a id="sym-2064361"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1063 · function

```
void PIXBeginEvent(CONTEXT * context,UINT64 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXBeginEvent с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1063–1066

```
1065 Вызывает PIXEventsDetail::PIXBeginEvent(context, color, formatString, args...)
```

<a id="sym-2064362"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1069 · function

```
void PIXBeginEvent(CONTEXT * context,UINT64 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXBeginEvent с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1069–1072

```
1071 Вызывает PIXEventsDetail::PIXBeginEvent(context, color, formatString, args...)
```

<a id="sym-2064363"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1075 · function

```
void PIXBeginEvent(CONTEXT * context,UINT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1075–1078

```
1077 Вызывает PIXEventsDetail::PIXBeginEvent(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064364"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1081 · function

```
void PIXBeginEvent(CONTEXT * context,UINT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 1081–1084

```
1083 Вызывает PIXEventsDetail::PIXBeginEvent(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064365"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1087 · function

```
void PIXBeginEvent(CONTEXT * context,INT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1087–1090

```
1089 Вызывает PIXEventsDetail::PIXBeginEvent(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064366"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1093 · function

```
void PIXBeginEvent(CONTEXT * context,INT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 1093–1096

```
1095 Вызывает PIXEventsDetail::PIXBeginEvent(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064367"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1099 · function

```
void PIXBeginEvent(CONTEXT * context,DWORD color,PCWSTR formatString,ARGS...args)
```

AST · строки 1099–1102

```
1101 Вызывает PIXEventsDetail::PIXBeginEvent(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064368"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1105 · function

```
void PIXBeginEvent(CONTEXT * context,DWORD color,PCSTR formatString,ARGS...args)
```

AST · строки 1105–1108

```
1107 Вызывает PIXEventsDetail::PIXBeginEvent(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064369"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1111 · function

```
void PIXBeginEvent(CONTEXT * context,UINT8 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXBeginEvent с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1111–1114

```
1113 Вызывает PIXEventsDetail::PIXBeginEvent(context, color, formatString, args...)
```

<a id="sym-2064370"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1117 · function

```
void PIXBeginEvent(CONTEXT * context,UINT8 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXBeginEvent с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1117–1120

```
1119 Вызывает PIXEventsDetail::PIXBeginEvent(context, color, formatString, args...)
```

<a id="sym-2064371"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1123 · function

```
void PIXSetMarker(CONTEXT * context,UINT64 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXSetMarker с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1123–1126

```
1125 Вызывает PIXEventsDetail::PIXSetMarker(context, color, formatString, args...)
```

<a id="sym-2064372"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1129 · function

```
void PIXSetMarker(CONTEXT * context,UINT64 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXSetMarker с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1129–1132

```
1131 Вызывает PIXEventsDetail::PIXSetMarker(context, color, formatString, args...)
```

<a id="sym-2064373"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1135 · function

```
void PIXSetMarker(CONTEXT * context,UINT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1135–1138

```
1137 Вызывает PIXEventsDetail::PIXSetMarker(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064374"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1141 · function

```
void PIXSetMarker(CONTEXT * context,UINT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 1141–1144

```
1143 Вызывает PIXEventsDetail::PIXSetMarker(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064375"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1147 · function

```
void PIXSetMarker(CONTEXT * context,INT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1147–1150

```
1149 Вызывает PIXEventsDetail::PIXSetMarker(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064376"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1153 · function

```
void PIXSetMarker(CONTEXT * context,INT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 1153–1156

```
1155 Вызывает PIXEventsDetail::PIXSetMarker(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064377"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1159 · function

```
void PIXSetMarker(CONTEXT * context,DWORD color,PCWSTR formatString,ARGS...args)
```

AST · строки 1159–1162

```
1161 Вызывает PIXEventsDetail::PIXSetMarker(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064378"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1165 · function

```
void PIXSetMarker(CONTEXT * context,DWORD color,PCSTR formatString,ARGS...args)
```

AST · строки 1165–1168

```
1167 Вызывает PIXEventsDetail::PIXSetMarker(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064379"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1171 · function

```
void PIXSetMarker(CONTEXT * context,UINT8 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXSetMarker с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1171–1174

```
1173 Вызывает PIXEventsDetail::PIXSetMarker(context, color, formatString, args...)
```

<a id="sym-2064380"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1177 · function

```
void PIXSetMarker(CONTEXT * context,UINT8 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXSetMarker с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1177–1180

```
1179 Вызывает PIXEventsDetail::PIXSetMarker(context, color, formatString, args...)
```

<a id="sym-2064381"></a>

## PIXEndEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1182 · function

```
void PIXEndEvent()
```

Передаёт управление PIXEventsDetail::PIXEndEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1182–1185

```
1184 Вызывает PIXEventsDetail::PIXEndEvent()
```

<a id="sym-2064382"></a>

## PIXEndEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1188 · function

```
void PIXEndEvent(CONTEXT * context)
```

Передаёт управление PIXEventsDetail::PIXEndEvent с аргументами context. Сам вызов записан как отдельная инструкция.

AST · строки 1188–1191

```
1190 Вызывает PIXEventsDetail::PIXEndEvent(context)
```

<a id="sym-2064383"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1195 · function

```
void PIXBeginEvent(UINT64,_In_ PCSTR,...)
```

AST · строки 1195–1195

```
1195 Пустое тело функции.
```

<a id="sym-2064384"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1196 · function

```
void PIXBeginEvent(UINT64,_In_ PCWSTR,...)
```

AST · строки 1196–1196

```
1196 Пустое тело функции.
```

<a id="sym-2064385"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1197 · function

```
void PIXBeginEvent(void *,UINT64,_In_ PCSTR,...)
```

AST · строки 1197–1197

```
1197 Пустое тело функции.
```

<a id="sym-2064386"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1198 · function

```
void PIXBeginEvent(void *,UINT64,_In_ PCWSTR,...)
```

AST · строки 1198–1198

```
1198 Пустое тело функции.
```

<a id="sym-2064387"></a>

## PIXEndEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1199 · function

```
void PIXEndEvent()
```

AST · строки 1199–1199

```
1199 Пустое тело функции.
```

<a id="sym-2064388"></a>

## PIXEndEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1200 · function

```
void PIXEndEvent(void *)
```

AST · строки 1200–1200

```
1200 Пустое тело функции.
```

<a id="sym-2064389"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1201 · function

```
void PIXSetMarker(UINT64,_In_ PCSTR,...)
```

AST · строки 1201–1201

```
1201 Пустое тело функции.
```

<a id="sym-2064390"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1202 · function

```
void PIXSetMarker(UINT64,_In_ PCWSTR,...)
```

AST · строки 1202–1202

```
1202 Пустое тело функции.
```

<a id="sym-2064391"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1203 · function

```
void PIXSetMarker(void *,UINT64,_In_ PCSTR,...)
```

AST · строки 1203–1203

```
1203 Пустое тело функции.
```

<a id="sym-2064392"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1204 · function

```
void PIXSetMarker(void *,UINT64,_In_ PCWSTR,...)
```

AST · строки 1204–1204

```
1204 Пустое тело функции.
```

<a id="sym-2064393"></a>

## PIXBeginRetailEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1209 · function

```
void PIXBeginRetailEvent(CONTEXT * context,UINT64 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXBeginEvent с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1209–1212

```
1211 Вызывает PIXEventsDetail::PIXBeginEvent(context, color, formatString, args...)
```

<a id="sym-2064394"></a>

## PIXBeginRetailEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1215 · function

```
void PIXBeginRetailEvent(CONTEXT * context,UINT64 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXBeginEvent с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1215–1218

```
1217 Вызывает PIXEventsDetail::PIXBeginEvent(context, color, formatString, args...)
```

<a id="sym-2064395"></a>

## PIXBeginRetailEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1221 · function

```
void PIXBeginRetailEvent(CONTEXT * context,UINT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1221–1224

```
1223 Вызывает PIXEventsDetail::PIXBeginEvent(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064396"></a>

## PIXBeginRetailEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1227 · function

```
void PIXBeginRetailEvent(CONTEXT * context,UINT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 1227–1230

```
1229 Вызывает PIXEventsDetail::PIXBeginEvent(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064397"></a>

## PIXBeginRetailEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1233 · function

```
void PIXBeginRetailEvent(CONTEXT * context,INT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1233–1236

```
1235 Вызывает PIXEventsDetail::PIXBeginEvent(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064398"></a>

## PIXBeginRetailEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1239 · function

```
void PIXBeginRetailEvent(CONTEXT * context,INT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 1239–1242

```
1241 Вызывает PIXEventsDetail::PIXBeginEvent(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064399"></a>

## PIXBeginRetailEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1245 · function

```
void PIXBeginRetailEvent(CONTEXT * context,DWORD color,PCWSTR formatString,ARGS...args)
```

AST · строки 1245–1248

```
1247 Вызывает PIXEventsDetail::PIXBeginEvent(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064400"></a>

## PIXBeginRetailEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1251 · function

```
void PIXBeginRetailEvent(CONTEXT * context,DWORD color,PCSTR formatString,ARGS...args)
```

AST · строки 1251–1254

```
1253 Вызывает PIXEventsDetail::PIXBeginEvent(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064401"></a>

## PIXBeginRetailEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1257 · function

```
void PIXBeginRetailEvent(CONTEXT * context,UINT8 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXBeginEvent с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1257–1260

```
1259 Вызывает PIXEventsDetail::PIXBeginEvent(context, color, formatString, args...)
```

<a id="sym-2064402"></a>

## PIXBeginRetailEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1263 · function

```
void PIXBeginRetailEvent(CONTEXT * context,UINT8 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXBeginEvent с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1263–1266

```
1265 Вызывает PIXEventsDetail::PIXBeginEvent(context, color, formatString, args...)
```

<a id="sym-2064403"></a>

## PIXSetRetailMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1269 · function

```
void PIXSetRetailMarker(CONTEXT * context,UINT64 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXSetMarker с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1269–1272

```
1271 Вызывает PIXEventsDetail::PIXSetMarker(context, color, formatString, args...)
```

<a id="sym-2064404"></a>

## PIXSetRetailMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1275 · function

```
void PIXSetRetailMarker(CONTEXT * context,UINT64 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXSetMarker с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1275–1278

```
1277 Вызывает PIXEventsDetail::PIXSetMarker(context, color, formatString, args...)
```

<a id="sym-2064405"></a>

## PIXSetRetailMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1281 · function

```
void PIXSetRetailMarker(CONTEXT * context,UINT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1281–1284

```
1283 Вызывает PIXEventsDetail::PIXSetMarker(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064406"></a>

## PIXSetRetailMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1287 · function

```
void PIXSetRetailMarker(CONTEXT * context,UINT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 1287–1290

```
1289 Вызывает PIXEventsDetail::PIXSetMarker(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064407"></a>

## PIXSetRetailMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1293 · function

```
void PIXSetRetailMarker(CONTEXT * context,INT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1293–1296

```
1295 Вызывает PIXEventsDetail::PIXSetMarker(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064408"></a>

## PIXSetRetailMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1299 · function

```
void PIXSetRetailMarker(CONTEXT * context,INT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 1299–1302

```
1301 Вызывает PIXEventsDetail::PIXSetMarker(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064409"></a>

## PIXSetRetailMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1305 · function

```
void PIXSetRetailMarker(CONTEXT * context,DWORD color,PCWSTR formatString,ARGS...args)
```

AST · строки 1305–1308

```
1307 Вызывает PIXEventsDetail::PIXSetMarker(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064410"></a>

## PIXSetRetailMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1311 · function

```
void PIXSetRetailMarker(CONTEXT * context,DWORD color,PCSTR formatString,ARGS...args)
```

AST · строки 1311–1314

```
1313 Вызывает PIXEventsDetail::PIXSetMarker(context, static_cast<UINT64>(color), formatString, args...)
```

<a id="sym-2064411"></a>

## PIXSetRetailMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1317 · function

```
void PIXSetRetailMarker(CONTEXT * context,UINT8 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXSetMarker с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1317–1320

```
1319 Вызывает PIXEventsDetail::PIXSetMarker(context, color, formatString, args...)
```

<a id="sym-2064412"></a>

## PIXSetRetailMarker

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1323 · function

```
void PIXSetRetailMarker(CONTEXT * context,UINT8 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXEventsDetail::PIXSetMarker с аргументами context, color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1323–1326

```
1325 Вызывает PIXEventsDetail::PIXSetMarker(context, color, formatString, args...)
```

<a id="sym-2064413"></a>

## PIXEndRetailEvent

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1329 · function

```
void PIXEndRetailEvent(CONTEXT * context)
```

Передаёт управление PIXEventsDetail::PIXEndEvent с аргументами context. Сам вызов записан как отдельная инструкция.

AST · строки 1329–1332

```
1331 Вызывает PIXEventsDetail::PIXEndEvent(context)
```

<a id="sym-2064414"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1341 · function

```
PIXScopedEventObject::PIXScopedEventObject(CONTEXT * context,UINT64 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1341–1345

```
1342 Инициализирует — : m_context(context)
1344 Вызывает PIXBeginEvent(m_context, color, formatString, args...)
```

<a id="sym-2064415"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1348 · function

```
PIXScopedEventObject::PIXScopedEventObject(CONTEXT * context,UINT64 color,PCSTR formatString,ARGS...args)
```

AST · строки 1348–1352

```
1349 Инициализирует — : m_context(context)
1351 Вызывает PIXBeginEvent(m_context, color, formatString, args...)
```

<a id="sym-2064416"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1355 · function

```
PIXScopedEventObject::PIXScopedEventObject(CONTEXT * context,UINT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1355–1359

```
1356 Инициализирует — : m_context(context)
1358 Вызывает PIXBeginEvent(m_context, color, formatString, args...)
```

<a id="sym-2064417"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1362 · function

```
PIXScopedEventObject::PIXScopedEventObject(CONTEXT * context,UINT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 1362–1366

```
1363 Инициализирует — : m_context(context)
1365 Вызывает PIXBeginEvent(m_context, color, formatString, args...)
```

<a id="sym-2064418"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1369 · function

```
PIXScopedEventObject::PIXScopedEventObject(CONTEXT * context,INT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1369–1373

```
1370 Инициализирует — : m_context(context)
1372 Вызывает PIXBeginEvent(m_context, color, formatString, args...)
```

<a id="sym-2064419"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1376 · function

```
PIXScopedEventObject::PIXScopedEventObject(CONTEXT * context,INT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 1376–1380

```
1377 Инициализирует — : m_context(context)
1379 Вызывает PIXBeginEvent(m_context, color, formatString, args...)
```

<a id="sym-2064420"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1383 · function

```
PIXScopedEventObject::PIXScopedEventObject(CONTEXT * context,DWORD color,PCWSTR formatString,ARGS...args)
```

AST · строки 1383–1387

```
1384 Инициализирует — : m_context(context)
1386 Вызывает PIXBeginEvent(m_context, color, formatString, args...)
```

<a id="sym-2064421"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1390 · function

```
PIXScopedEventObject::PIXScopedEventObject(CONTEXT * context,DWORD color,PCSTR formatString,ARGS...args)
```

AST · строки 1390–1394

```
1391 Инициализирует — : m_context(context)
1393 Вызывает PIXBeginEvent(m_context, color, formatString, args...)
```

<a id="sym-2064422"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1397 · function

```
PIXScopedEventObject::PIXScopedEventObject(CONTEXT * context,UINT8 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1397–1401

```
1398 Инициализирует — : m_context(context)
1400 Вызывает PIXBeginEvent(m_context, color, formatString, args...)
```

<a id="sym-2064423"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1404 · function

```
PIXScopedEventObject::PIXScopedEventObject(CONTEXT * context,UINT8 color,PCSTR formatString,ARGS...args)
```

AST · строки 1404–1408

```
1405 Инициализирует — : m_context(context)
1407 Вызывает PIXBeginEvent(m_context, color, formatString, args...)
```

<a id="sym-2064424"></a>

## PIXScopedEventObject::~PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1410 · function

```
PIXScopedEventObject::~PIXScopedEventObject()
```

Передаёт управление PIXEndEvent с аргументами m_context. Сам вызов записан как отдельная инструкция.

AST · строки 1410–1413

```
1412 Вызывает PIXEndEvent(m_context)
```

<a id="sym-2064425"></a>

## PIXScopedRetailEventObject::PIXScopedRetailEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1423 · function

```
PIXScopedRetailEventObject::PIXScopedRetailEventObject(CONTEXT * context,UINT64 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1423–1427

```
1424 Инициализирует — : m_context(context)
1426 Вызывает PIXBeginRetailEvent(m_context, color, formatString, args...)
```

<a id="sym-2064426"></a>

## PIXScopedRetailEventObject::PIXScopedRetailEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1430 · function

```
PIXScopedRetailEventObject::PIXScopedRetailEventObject(CONTEXT * context,UINT64 color,PCSTR formatString,ARGS...args)
```

AST · строки 1430–1434

```
1431 Инициализирует — : m_context(context)
1433 Вызывает PIXBeginRetailEvent(m_context, color, formatString, args...)
```

<a id="sym-2064427"></a>

## PIXScopedRetailEventObject::PIXScopedRetailEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1437 · function

```
PIXScopedRetailEventObject::PIXScopedRetailEventObject(CONTEXT * context,UINT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1437–1441

```
1438 Инициализирует — : m_context(context)
1440 Вызывает PIXBeginRetailEvent(m_context, color, formatString, args...)
```

<a id="sym-2064428"></a>

## PIXScopedRetailEventObject::PIXScopedRetailEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1444 · function

```
PIXScopedRetailEventObject::PIXScopedRetailEventObject(CONTEXT * context,UINT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 1444–1448

```
1445 Инициализирует — : m_context(context)
1447 Вызывает PIXBeginRetailEvent(m_context, color, formatString, args...)
```

<a id="sym-2064429"></a>

## PIXScopedRetailEventObject::PIXScopedRetailEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1451 · function

```
PIXScopedRetailEventObject::PIXScopedRetailEventObject(CONTEXT * context,INT32 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1451–1455

```
1452 Инициализирует — : m_context(context)
1454 Вызывает PIXBeginRetailEvent(m_context, color, formatString, args...)
```

<a id="sym-2064430"></a>

## PIXScopedRetailEventObject::PIXScopedRetailEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1458 · function

```
PIXScopedRetailEventObject::PIXScopedRetailEventObject(CONTEXT * context,INT32 color,PCSTR formatString,ARGS...args)
```

AST · строки 1458–1462

```
1459 Инициализирует — : m_context(context)
1461 Вызывает PIXBeginRetailEvent(m_context, color, formatString, args...)
```

<a id="sym-2064431"></a>

## PIXScopedRetailEventObject::PIXScopedRetailEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1465 · function

```
PIXScopedRetailEventObject::PIXScopedRetailEventObject(CONTEXT * context,DWORD color,PCWSTR formatString,ARGS...args)
```

AST · строки 1465–1469

```
1466 Инициализирует — : m_context(context)
1468 Вызывает PIXBeginRetailEvent(m_context, color, formatString, args...)
```

<a id="sym-2064432"></a>

## PIXScopedRetailEventObject::PIXScopedRetailEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1472 · function

```
PIXScopedRetailEventObject::PIXScopedRetailEventObject(CONTEXT * context,DWORD color,PCSTR formatString,ARGS...args)
```

AST · строки 1472–1476

```
1473 Инициализирует — : m_context(context)
1475 Вызывает PIXBeginRetailEvent(m_context, color, formatString, args...)
```

<a id="sym-2064433"></a>

## PIXScopedRetailEventObject::PIXScopedRetailEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1479 · function

```
PIXScopedRetailEventObject::PIXScopedRetailEventObject(CONTEXT * context,UINT8 color,PCWSTR formatString,ARGS...args)
```

AST · строки 1479–1483

```
1480 Инициализирует — : m_context(context)
1482 Вызывает PIXBeginRetailEvent(m_context, color, formatString, args...)
```

<a id="sym-2064434"></a>

## PIXScopedRetailEventObject::PIXScopedRetailEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1486 · function

```
PIXScopedRetailEventObject::PIXScopedRetailEventObject(CONTEXT * context,UINT8 color,PCSTR formatString,ARGS...args)
```

AST · строки 1486–1490

```
1487 Инициализирует — : m_context(context)
1489 Вызывает PIXBeginRetailEvent(m_context, color, formatString, args...)
```

<a id="sym-2064435"></a>

## PIXScopedRetailEventObject::~PIXScopedRetailEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1492 · function

```
PIXScopedRetailEventObject::~PIXScopedRetailEventObject()
```

Передаёт управление PIXEndRetailEvent с аргументами m_context. Сам вызов записан как отдельная инструкция.

AST · строки 1492–1495

```
1494 Вызывает PIXEndRetailEvent(m_context)
```

<a id="sym-2064436"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1503 · function

```
PIXScopedEventObject::PIXScopedEventObject(UINT64 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXBeginEvent с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1503–1506

```
1505 Вызывает PIXBeginEvent(color, formatString, args...)
```

<a id="sym-2064437"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1509 · function

```
PIXScopedEventObject::PIXScopedEventObject(UINT64 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXBeginEvent с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1509–1512

```
1511 Вызывает PIXBeginEvent(color, formatString, args...)
```

<a id="sym-2064438"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1515 · function

```
PIXScopedEventObject::PIXScopedEventObject(UINT32 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXBeginEvent с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1515–1518

```
1517 Вызывает PIXBeginEvent(color, formatString, args...)
```

<a id="sym-2064439"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1521 · function

```
PIXScopedEventObject::PIXScopedEventObject(UINT32 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXBeginEvent с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1521–1524

```
1523 Вызывает PIXBeginEvent(color, formatString, args...)
```

<a id="sym-2064440"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1527 · function

```
PIXScopedEventObject::PIXScopedEventObject(INT32 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXBeginEvent с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1527–1530

```
1529 Вызывает PIXBeginEvent(color, formatString, args...)
```

<a id="sym-2064441"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1533 · function

```
PIXScopedEventObject::PIXScopedEventObject(INT32 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXBeginEvent с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1533–1536

```
1535 Вызывает PIXBeginEvent(color, formatString, args...)
```

<a id="sym-2064442"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1539 · function

```
PIXScopedEventObject::PIXScopedEventObject(DWORD color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXBeginEvent с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1539–1542

```
1541 Вызывает PIXBeginEvent(color, formatString, args...)
```

<a id="sym-2064443"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1545 · function

```
PIXScopedEventObject::PIXScopedEventObject(DWORD color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXBeginEvent с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1545–1548

```
1547 Вызывает PIXBeginEvent(color, formatString, args...)
```

<a id="sym-2064444"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1551 · function

```
PIXScopedEventObject::PIXScopedEventObject(UINT8 color,PCWSTR formatString,ARGS...args)
```

Передаёт управление PIXBeginEvent с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1551–1554

```
1553 Вызывает PIXBeginEvent(color, formatString, args...)
```

<a id="sym-2064445"></a>

## PIXScopedEventObject::PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1557 · function

```
PIXScopedEventObject::PIXScopedEventObject(UINT8 color,PCSTR formatString,ARGS...args)
```

Передаёт управление PIXBeginEvent с аргументами color, formatString, args.... Сам вызов записан как отдельная инструкция.

AST · строки 1557–1560

```
1559 Вызывает PIXBeginEvent(color, formatString, args...)
```

<a id="sym-2064446"></a>

## PIXScopedEventObject::~PIXScopedEventObject

Source/ThirdParty/Windows/PIX/include/PIXEvents.h, строка 1562 · function

```
PIXScopedEventObject::~PIXScopedEventObject()
```

Передаёт управление PIXEndEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1562–1565

```
1564 Вызывает PIXEndEvent()
```

<a id="sym-2064447"></a>

## PIXEventsReplaceBlock

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 59 · prototype

```
UINT64 WINAPI PIXEventsReplaceBlock(PIXEventsThreadInfo * threadInfo,bool getEarliestTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064448"></a>

## PIXEncodeEventInfo

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 116 · function

```
UINT64 PIXEncodeEventInfo(UINT64 timestamp,PIXEventType eventType,UINT8 eventSize,UINT8 eventMetadata)
```

AST · строки 116–123

```
118 Возвращает ((timestamp & PIXEventsTimestampWriteMask) << PIXEventsTimestampBitShift) | (((UINT64)eventType & PIXEventsTypeWriteMask) << PIXEventsTypeBitShift) | (((UINT64)eventMetadata & PIXEventsMetadataWriteMask) << PIXEventsMetadataBitShift) | (((UINT64)eventSize & PIXEventsSizeWriteMask) << PIXEventsSizeBitShift)
```

<a id="sym-2064449"></a>

## PIXEncodeIndexColor

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 125 · function

```
UINT8 PIXEncodeIndexColor(UINT8 color)
```

AST · строки 125–129

```
128 Возвращает (color & 0x7) << 4
```

<a id="sym-2064450"></a>

## PIXEncodeStringInfo

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 151 · function

```
void PIXEncodeStringInfo(UINT64 * & destination,BOOL isANSI)
```

AST · строки 151–158

```
153 Объявляет — const UINT64 encodedStringInfo = ((sizeof(UINT64) & PIXEventsStringCopyChunkSizeWriteMask) << PIXEventsStringCopyChunkSizeBitShift) | (((UINT64)isANSI & PIXEventsStringIsANSIWriteMask) << PIXEventsStringIsANSIBitShift);
157 Записывает в *destination++ значение encodedStringInfo
```

<a id="sym-2064451"></a>

## PIXIsPointerAligned

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 161 · function

```
bool PIXIsPointerAligned(T * pointer)
```

AST · строки 161–164

```
163 Возвращает !(((UINT64)pointer) & (alignment - 1))
```

<a id="sym-2064452"></a>

## PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 168 · function

```
void PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,T argument)
```

AST · строки 168–176

```
170 Если (destination < limit)
172   Записывает в *destination значение 0ull
173   Записывает в *((T*)destination) значение argument
174   Операция — ++destination
```

<a id="sym-2064453"></a>

## PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 180 · function

```
void PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,INT32 argument)
```

AST · строки 180–187

```
182 Если (destination < limit)
184   Записывает в *reinterpret_cast<INT64*>(destination) значение static_cast<INT64>(argument)
185   Операция — ++destination
```

<a id="sym-2064454"></a>

## PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 191 · function

```
void PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,UINT32 argument)
```

AST · строки 191–198

```
193 Если (destination < limit)
195   Записывает в *destination значение static_cast<UINT64>(argument)
196   Операция — ++destination
```

<a id="sym-2064455"></a>

## PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 202 · function

```
void PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,INT64 argument)
```

AST · строки 202–209

```
204 Если (destination < limit)
206   Записывает в *reinterpret_cast<INT64*>(destination) значение argument
207   Операция — ++destination
```

<a id="sym-2064456"></a>

## PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 213 · function

```
void PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,UINT64 argument)
```

AST · строки 213–220

```
215 Если (destination < limit)
217   Записывает в *destination значение argument
218   Операция — ++destination
```

<a id="sym-2064457"></a>

## PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 225 · function

```
void PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,float argument)
```

AST · строки 225–232

```
227 Если (destination < limit)
229   Записывает в *reinterpret_cast<double*>(destination) значение static_cast<double>(argument)
230   Операция — ++destination
```

<a id="sym-2064458"></a>

## PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 237 · function

```
void PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,char argument)
```

AST · строки 237–244

```
239 Если (destination < limit)
241   Записывает в *reinterpret_cast<INT64*>(destination) значение static_cast<INT64>(argument)
242   Операция — ++destination
```

<a id="sym-2064459"></a>

## PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 249 · function

```
void PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,UINT8 argument)
```

AST · строки 249–256

```
251 Если (destination < limit)
253   Записывает в *destination значение static_cast<UINT64>(argument)
254   Операция — ++destination
```

<a id="sym-2064460"></a>

## PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 261 · function

```
void PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,bool argument)
```

AST · строки 261–268

```
263 Если (destination < limit)
265   Записывает в *destination значение static_cast<UINT64>(argument)
266   Операция — ++destination
```

<a id="sym-2064461"></a>

## PIXCopyEventStringArgumentSlow

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 270 · function

```
void PIXCopyEventStringArgumentSlow(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCSTR argument)
```

AST · строки 270–333

```
272 Цикл с условием — while (destination < limit)
274   Объявляет — UINT64 c = static_cast<UINT8>(argument[0]);
275   Если (!c)
277     Записывает в *destination++ значение 0
278     Завершает вызов без значения
280   Объявляет — UINT64 x = c;
281   Записывает в c значение static_cast<UINT8>(argument[1])
282   Если (!c)
284     Записывает в *destination++ значение x
285     Завершает вызов без значения
287   Обновляет x операцией |= с c << 8
288   Записывает в c значение static_cast<UINT8>(argument[2])
289   Если (!c)
291     Записывает в *destination++ значение x
292     Завершает вызов без значения
294   Обновляет x операцией |= с c << 16
295   Записывает в c значение static_cast<UINT8>(argument[3])
296   Если (!c)
298     Записывает в *destination++ значение x
299     Завершает вызов без значения
301   Обновляет x операцией |= с c << 24
302   Записывает в c значение static_cast<UINT8>(argument[4])
303   Если (!c)
305     Записывает в *destination++ значение x
306     Завершает вызов без значения
308   Обновляет x операцией |= с c << 32
309   Записывает в c значение static_cast<UINT8>(argument[5])
310   Если (!c)
312     Записывает в *destination++ значение x
313     Завершает вызов без значения
315   Обновляет x операцией |= с c << 40
316   Записывает в c значение static_cast<UINT8>(argument[6])
317   Если (!c)
319     Записывает в *destination++ значение x
320     Завершает вызов без значения
322   Обновляет x операцией |= с c << 48
323   Записывает в c значение static_cast<UINT8>(argument[7])
324   Если (!c)
326     Записывает в *destination++ значение x
327     Завершает вызов без значения
329   Обновляет x операцией |= с c << 56
330   Записывает в *destination++ значение x
331   Обновляет argument операцией += с 8
```

<a id="sym-2064462"></a>

## PIXCopyEventArgumentSlow

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 336 · function

```
void PIXCopyEventArgumentSlow(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCSTR argument)
```

AST · строки 336–340

```
338 Вызывает PIXEncodeStringInfo(destination, TRUE)
339 Вызывает PIXCopyEventStringArgumentSlow(destination, limit, argument)
```

<a id="sym-2064463"></a>

## PIXCopyEventArgumentSlow

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 343 · function

```
void PIXCopyEventArgumentSlow(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCSTR argument)
```

Передаёт управление PIXCopyEventStringArgumentSlow с аргументами destination, limit, argument. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает PIXCopyEventStringArgumentSlow(destination, limit, argument)
```

<a id="sym-2064464"></a>

## PIXCopyEventStringArgumentFast

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 350 · function

```
void PIXCopyEventStringArgumentFast(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCSTR argument)
```

AST · строки 350–369

```
352 Объявляет — constexpr UINT64 mask1 = 0x0101010101010101ULL;
353 Объявляет — constexpr UINT64 mask2 = 0x8080808080808080ULL;
354 Объявляет — UINT64* source = (UINT64*)argument;
356 Цикл с условием — while (destination < limit)
358   Объявляет — UINT64 qword = *source++;
359   Записывает в *destination++ значение qword
362   Объявляет — UINT64 isTerminated = (qword - mask1) & (~qword & mask2);
364   Если (isTerminated)
366     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2064465"></a>

## PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 373 · function

```
void PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCSTR argument)
```

AST с фрагментами · строки 373–396

```
375 Если (destination < limit)
377   Если (argument != nullptr)
379     Ветка препроцессора — #if (defined(_M_X64) || defined(_M_IX86)) && PIX_ENABLE_BLOCK_ARGUMENT_COPY
380       Если (PIXIsPointerAligned<8>(argument))
382         Вызывает PIXEncodeStringInfo(destination, TRUE)
383         Вызывает PIXCopyEventStringArgumentFast(destination, limit, argument)
385       Фрагмент с неоднозначным синтаксисом — else
388     Вызывает PIXCopyEventArgumentSlow<true>(destination, limit, argument)
391   Иначе
393     Записывает в *destination++ значение 0ull
```

<a id="sym-2064466"></a>

## PIXCopyStringArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 398 · function

```
void PIXCopyStringArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCSTR argument)
```

AST с фрагментами · строки 398–417

```
400 Если (argument != nullptr)
402   Ветка препроцессора — #if (defined(_M_X64) || defined(_M_IX86)) && PIX_ENABLE_BLOCK_ARGUMENT_COPY
403     Если (PIXIsPointerAligned<8>(argument))
405       Вызывает PIXCopyEventStringArgumentFast(destination, limit, argument)
407     Фрагмент с неоднозначным синтаксисом — else
410   Вызывает PIXCopyEventArgumentSlow<false>(destination, limit, argument)
413 Иначе
415   Записывает в *destination++ значение 0ull
```

<a id="sym-2064467"></a>

## PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 420 · function

```
void PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PSTR argument)
```

AST · строки 420–423

```
422 Вызывает PIXCopyEventArgument(destination, limit, (PCSTR)argument)
```

<a id="sym-2064468"></a>

## PIXCopyStringArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 425 · function

```
void PIXCopyStringArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PSTR argument)
```

AST · строки 425–428

```
427 Вызывает PIXCopyStringArgument(destination, limit, (PCSTR)argument)
```

<a id="sym-2064469"></a>

## PIXCopyEventStringArgumentSlow

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 430 · function

```
void PIXCopyEventStringArgumentSlow(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCWSTR argument)
```

AST · строки 430–465

```
432 Цикл с условием — while (destination < limit)
434   Объявляет — UINT64 c = static_cast<UINT16>(argument[0]);
435   Если (!c)
437     Записывает в *destination++ значение 0
438     Завершает вызов без значения
440   Объявляет — UINT64 x = c;
441   Записывает в c значение static_cast<UINT16>(argument[1])
442   Если (!c)
444     Записывает в *destination++ значение x
445     Завершает вызов без значения
447   Обновляет x операцией |= с c << 16
448   Записывает в c значение static_cast<UINT16>(argument[2])
449   Если (!c)
451     Записывает в *destination++ значение x
452     Завершает вызов без значения
454   Обновляет x операцией |= с c << 32
455   Записывает в c значение static_cast<UINT16>(argument[3])
456   Если (!c)
458     Записывает в *destination++ значение x
459     Завершает вызов без значения
461   Обновляет x операцией |= с c << 48
462   Записывает в *destination++ значение x
463   Обновляет argument операцией += с 4
```

<a id="sym-2064470"></a>

## PIXCopyEventArgumentSlow

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 468 · function

```
void PIXCopyEventArgumentSlow(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCWSTR argument)
```

AST · строки 468–472

```
470 Вызывает PIXEncodeStringInfo(destination, FALSE)
471 Вызывает PIXCopyEventStringArgumentSlow(destination, limit, argument)
```

<a id="sym-2064471"></a>

## PIXCopyEventArgumentSlow

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 475 · function

```
void PIXCopyEventArgumentSlow(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCWSTR argument)
```

Передаёт управление PIXCopyEventStringArgumentSlow с аргументами destination, limit, argument. Сам вызов записан как отдельная инструкция.

AST · строки 475–478

```
477 Вызывает PIXCopyEventStringArgumentSlow(destination, limit, argument)
```

<a id="sym-2064472"></a>

## PIXCopyEventStringArgumentFast

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 481 · function

```
void PIXCopyEventStringArgumentFast(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCWSTR argument)
```

AST · строки 481–498

```
483 Объявляет — UINT64* source = (UINT64*)argument;
484 Цикл с условием — while (destination < limit)
486   Объявляет — UINT64 qword = *source++;
487   Записывает в *destination++ значение qword
490   Если (!((qword & 0xFFFF000000000000) && (qword & 0xFFFF00000000) && (qword & 0xFFFF0000) && (qword & 0xFFFF)))
495     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2064473"></a>

## PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 502 · function

```
void PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCWSTR argument)
```

AST с фрагментами · строки 502–525

```
504 Если (destination < limit)
506   Если (argument != nullptr)
508     Ветка препроцессора — #if (defined(_M_X64) || defined(_M_IX86)) && PIX_ENABLE_BLOCK_ARGUMENT_COPY
509       Если (PIXIsPointerAligned<8>(argument))
511         Вызывает PIXEncodeStringInfo(destination, FALSE)
512         Вызывает PIXCopyEventStringArgumentFast(destination, limit, argument)
514       Фрагмент с неоднозначным синтаксисом — else
517     Вызывает PIXCopyEventArgumentSlow<true>(destination, limit, argument)
520   Иначе
522     Записывает в *destination++ значение 0ull
```

<a id="sym-2064474"></a>

## PIXCopyStringArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 527 · function

```
void PIXCopyStringArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCWSTR argument)
```

AST с фрагментами · строки 527–546

```
529 Если (argument != nullptr)
531   Ветка препроцессора — #if (defined(_M_X64) || defined(_M_IX86)) && PIX_ENABLE_BLOCK_ARGUMENT_COPY
532     Если (PIXIsPointerAligned<8>(argument))
534       Вызывает PIXCopyEventStringArgumentFast(destination, limit, argument)
536     Фрагмент с неоднозначным синтаксисом — else
539   Вызывает PIXCopyEventArgumentSlow<false>(destination, limit, argument)
542 Иначе
544   Записывает в *destination++ значение 0ull
```

<a id="sym-2064475"></a>

## PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 549 · function

```
void PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PWSTR argument)
```

AST · строки 549–552

```
551 Вызывает PIXCopyEventArgument(destination, limit, (PCWSTR)argument)
```

<a id="sym-2064476"></a>

## PIXCopyStringArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 554 · function

```
void PIXCopyStringArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PWSTR argument)
```

AST · строки 554–557

```
556 Вызывает PIXCopyStringArgument(destination, limit, (PCWSTR)argument)
```

<a id="sym-2064477"></a>

## PIXSetGPUMarkerOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 561 · function

```
void PIXSetGPUMarkerOnContext(_In_ ID3D12GraphicsCommandList * commandList,_In_reads_bytes_ (size)void * data,UINT size)
```

Передаёт управление commandList->SetMarker с аргументами D3D12_EVENT_METADATA, data, size. Сам вызов записан как отдельная инструкция.

AST · строки 561–564

```
563 Вызывает commandList->SetMarker(D3D12_EVENT_METADATA, data, size)
```

<a id="sym-2064478"></a>

## PIXSetGPUMarkerOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 566 · function

```
void PIXSetGPUMarkerOnContext(_In_ ID3D12CommandQueue * commandQueue,_In_reads_bytes_ (size)void * data,UINT size)
```

Передаёт управление commandQueue->SetMarker с аргументами D3D12_EVENT_METADATA, data, size. Сам вызов записан как отдельная инструкция.

AST · строки 566–569

```
568 Вызывает commandQueue->SetMarker(D3D12_EVENT_METADATA, data, size)
```

<a id="sym-2064479"></a>

## PIXBeginGPUEventOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 571 · function

```
void PIXBeginGPUEventOnContext(_In_ ID3D12GraphicsCommandList * commandList,_In_reads_bytes_ (size)void * data,UINT size)
```

Передаёт управление commandList->BeginEvent с аргументами D3D12_EVENT_METADATA, data, size. Сам вызов записан как отдельная инструкция.

AST · строки 571–574

```
573 Вызывает commandList->BeginEvent(D3D12_EVENT_METADATA, data, size)
```

<a id="sym-2064480"></a>

## PIXBeginGPUEventOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 576 · function

```
void PIXBeginGPUEventOnContext(_In_ ID3D12CommandQueue * commandQueue,_In_reads_bytes_ (size)void * data,UINT size)
```

Передаёт управление commandQueue->BeginEvent с аргументами D3D12_EVENT_METADATA, data, size. Сам вызов записан как отдельная инструкция.

AST · строки 576–579

```
578 Вызывает commandQueue->BeginEvent(D3D12_EVENT_METADATA, data, size)
```

<a id="sym-2064481"></a>

## PIXEndGPUEventOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 581 · function

```
void PIXEndGPUEventOnContext(_In_ ID3D12GraphicsCommandList * commandList)
```

Передаёт управление commandList->EndEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 581–584

```
583 Вызывает commandList->EndEvent()
```

<a id="sym-2064482"></a>

## PIXEndGPUEventOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsCommon.h, строка 586 · function

```
void PIXEndGPUEventOnContext(_In_ ID3D12CommandQueue * commandQueue)
```

Передаёт управление commandQueue->EndEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 586–589

```
588 Вызывает commandQueue->EndEvent()
```

<a id="sym-2064483"></a>

## PixEventsLegacy::PIXEncodeEventInfo

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 51 · function

```
UINT64 PixEventsLegacy::PIXEncodeEventInfo(UINT64 timestamp,PIXEventType eventType)
```

AST · строки 51–55

```
53 Возвращает ((timestamp & PIXEventsTimestampWriteMask) << PIXEventsTimestampBitShift) | (((UINT64)eventType & PIXEventsTypeWriteMask) << PIXEventsTypeBitShift)
```

<a id="sym-2064484"></a>

## PixEventsLegacy::PIXEncodeStringInfo

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 77 · function

```
UINT64 PixEventsLegacy::PIXEncodeStringInfo(UINT64 alignment,UINT64 copyChunkSize,BOOL isANSI,BOOL isShortcut)
```

AST · строки 77–83

```
79 Возвращает ((alignment & PIXEventsStringAlignmentWriteMask) << PIXEventsStringAlignmentBitShift) | ((copyChunkSize & PIXEventsStringCopyChunkSizeWriteMask) << PIXEventsStringCopyChunkSizeBitShift) | (((UINT64)isANSI & PIXEventsStringIsANSIWriteMask) << PIXEventsStringIsANSIBitShift) | (((UINT64)isShortcut & PIXEventsStringIsShortcutWriteMask) << PIXEventsStringIsShortcutBitShift)
```

<a id="sym-2064485"></a>

## PixEventsLegacy::PIXIsPointerAligned

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 86 · function

```
bool PixEventsLegacy::PIXIsPointerAligned(T * pointer)
```

AST · строки 86–89

```
88 Возвращает !(((UINT64)pointer) & (alignment - 1))
```

<a id="sym-2064486"></a>

## PixEventsLegacy::PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 93 · function

```
void PixEventsLegacy::PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,T argument)
```

AST · строки 93–101

```
95 Если (destination < limit)
97   Записывает в *destination значение 0ull
98   Записывает в *((T*)destination) значение argument
99   Операция — ++destination
```

<a id="sym-2064487"></a>

## PixEventsLegacy::PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 105 · function

```
void PixEventsLegacy::PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,INT32 argument)
```

AST · строки 105–112

```
107 Если (destination < limit)
109   Записывает в *reinterpret_cast<INT64*>(destination) значение static_cast<INT64>(argument)
110   Операция — ++destination
```

<a id="sym-2064488"></a>

## PixEventsLegacy::PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 116 · function

```
void PixEventsLegacy::PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,UINT32 argument)
```

AST · строки 116–123

```
118 Если (destination < limit)
120   Записывает в *destination значение static_cast<UINT64>(argument)
121   Операция — ++destination
```

<a id="sym-2064489"></a>

## PixEventsLegacy::PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 127 · function

```
void PixEventsLegacy::PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,INT64 argument)
```

AST · строки 127–134

```
129 Если (destination < limit)
131   Записывает в *reinterpret_cast<INT64*>(destination) значение argument
132   Операция — ++destination
```

<a id="sym-2064490"></a>

## PixEventsLegacy::PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 138 · function

```
void PixEventsLegacy::PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,UINT64 argument)
```

AST · строки 138–145

```
140 Если (destination < limit)
142   Записывает в *destination значение argument
143   Операция — ++destination
```

<a id="sym-2064491"></a>

## PixEventsLegacy::PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 150 · function

```
void PixEventsLegacy::PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,float argument)
```

AST · строки 150–157

```
152 Если (destination < limit)
154   Записывает в *reinterpret_cast<double*>(destination) значение static_cast<double>(argument)
155   Операция — ++destination
```

<a id="sym-2064492"></a>

## PixEventsLegacy::PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 162 · function

```
void PixEventsLegacy::PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,char argument)
```

AST · строки 162–169

```
164 Если (destination < limit)
166   Записывает в *reinterpret_cast<INT64*>(destination) значение static_cast<INT64>(argument)
167   Операция — ++destination
```

<a id="sym-2064493"></a>

## PixEventsLegacy::PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 174 · function

```
void PixEventsLegacy::PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,unsigned char argument)
```

AST · строки 174–181

```
176 Если (destination < limit)
178   Записывает в *destination значение static_cast<UINT64>(argument)
179   Операция — ++destination
```

<a id="sym-2064494"></a>

## PixEventsLegacy::PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 186 · function

```
void PixEventsLegacy::PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,bool argument)
```

AST · строки 186–193

```
188 Если (destination < limit)
190   Записывает в *destination значение static_cast<UINT64>(argument)
191   Операция — ++destination
```

<a id="sym-2064495"></a>

## PixEventsLegacy::PIXCopyEventArgumentSlowest

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 195 · function

```
void PixEventsLegacy::PIXCopyEventArgumentSlowest(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCSTR argument)
```

AST · строки 195–259

```
197 Записывает в *destination++ значение PIXEncodeStringInfo(0, 8, TRUE, FALSE)
198 Цикл с условием — while (destination < limit)
200   Объявляет — UINT64 c = static_cast<uint8_t>(argument[0]);
201   Если (!c)
203     Записывает в *destination++ значение 0
204     Завершает вызов без значения
206   Объявляет — UINT64 x = c;
207   Записывает в c значение static_cast<uint8_t>(argument[1])
208   Если (!c)
210     Записывает в *destination++ значение x
211     Завершает вызов без значения
213   Обновляет x операцией |= с c << 8
214   Записывает в c значение static_cast<uint8_t>(argument[2])
215   Если (!c)
217     Записывает в *destination++ значение x
218     Завершает вызов без значения
220   Обновляет x операцией |= с c << 16
221   Записывает в c значение static_cast<uint8_t>(argument[3])
222   Если (!c)
224     Записывает в *destination++ значение x
225     Завершает вызов без значения
227   Обновляет x операцией |= с c << 24
228   Записывает в c значение static_cast<uint8_t>(argument[4])
229   Если (!c)
231     Записывает в *destination++ значение x
232     Завершает вызов без значения
234   Обновляет x операцией |= с c << 32
235   Записывает в c значение static_cast<uint8_t>(argument[5])
236   Если (!c)
238     Записывает в *destination++ значение x
239     Завершает вызов без значения
241   Обновляет x операцией |= с c << 40
242   Записывает в c значение static_cast<uint8_t>(argument[6])
243   Если (!c)
245     Записывает в *destination++ значение x
246     Завершает вызов без значения
248   Обновляет x операцией |= с c << 48
249   Записывает в c значение static_cast<uint8_t>(argument[7])
250   Если (!c)
252     Записывает в *destination++ значение x
253     Завершает вызов без значения
255   Обновляет x операцией |= с c << 56
256   Записывает в *destination++ значение x
257   Обновляет argument операцией += с 8
```

<a id="sym-2064496"></a>

## PixEventsLegacy::PIXCopyEventArgumentSlow

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 261 · function

```
void PixEventsLegacy::PIXCopyEventArgumentSlow(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCSTR argument)
```

AST с фрагментами · строки 261–291

```
263 Ветка препроцессора — #if PIX_ENABLE_BLOCK_ARGUMENT_COPY
264   Если (PIXIsPointerAligned<8>(argument))
266     Записывает в *destination++ значение PIXEncodeStringInfo(0, 8, TRUE, FALSE)
267     Объявляет — UINT64* source = (UINT64*)argument;
268     Цикл с условием — while (destination < limit)
270       Объявляет — UINT64 qword = *source++;
271       Записывает в *destination++ значение qword
273       Если (!((qword & 0xFF00000000000000) && (qword & 0xFF000000000000) && (qword & 0xFF0000000000) && (qword & 0xFF00000000) && (qword & 0xFF000000) && (qword & 0xFF0000) && (qword & 0xFF00) && (qword & 0xFF)))
282         Выходит из ближайшего цикла или switch — break;
286   Фрагмент с неоднозначным синтаксисом — else
289 Вызывает PIXCopyEventArgumentSlowest(destination, limit, argument)
```

<a id="sym-2064497"></a>

## PixEventsLegacy::PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 294 · function

```
void PixEventsLegacy::PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCSTR argument)
```

AST с фрагментами · строки 294–345

```
296 Если (destination < limit)
298   Если (argument != nullptr)
300     Ветка препроцессора — #if (defined(_M_X64) || defined(_M_IX86)) && PIX_ENABLE_BLOCK_ARGUMENT_COPY
301       Если (PIXIsPointerAligned<16>(argument))
303         Записывает в *destination++ значение PIXEncodeStringInfo(0, 16, TRUE, FALSE)
304         Объявляет — __m128i zero = _mm_setzero_si128();
305         Если (PIXIsPointerAligned<16>(destination))
307           Цикл с условием — while (destination < limit)
309             Объявляет — __m128i mem = _mm_load_si128((__m128i*)argument);
310             Вызывает _mm_store_si128((__m128i*)destination, mem)
312             Объявляет — __m128i res = _mm_cmpeq_epi8(mem, zero);
313             Обновляет destination операцией += с 2
314             Если (_mm_movemask_epi8(res))
315               Выходит из ближайшего цикла или switch — break;
316             Обновляет argument операцией += с 16
319         Иначе
321           Цикл с условием — while (destination < limit)
323             Объявляет — __m128i mem = _mm_load_si128((__m128i*)argument);
324             Вызывает _mm_storeu_si128((__m128i*)destination, mem)
326             Объявляет — __m128i res = _mm_cmpeq_epi8(mem, zero);
327             Обновляет destination операцией += с 2
328             Если (_mm_movemask_epi8(res))
329               Выходит из ближайшего цикла или switch — break;
330             Обновляет argument операцией += с 16
334       Фрагмент с неоднозначным синтаксисом — else
337     Вызывает PIXCopyEventArgumentSlow(destination, limit, argument)
340   Иначе
342     Записывает в *destination++ значение 0ull
```

<a id="sym-2064498"></a>

## PixEventsLegacy::PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 348 · function

```
void PixEventsLegacy::PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PSTR argument)
```

AST · строки 348–351

```
350 Вызывает PIXCopyEventArgument(destination, limit, (PCSTR)argument)
```

<a id="sym-2064499"></a>

## PixEventsLegacy::PIXCopyEventArgumentSlowest

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 353 · function

```
void PixEventsLegacy::PIXCopyEventArgumentSlowest(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCWSTR argument)
```

AST · строки 353–389

```
355 Записывает в *destination++ значение PIXEncodeStringInfo(0, 8, FALSE, FALSE)
356 Цикл с условием — while (destination < limit)
358   Объявляет — UINT64 c = static_cast<uint16_t>(argument[0]);
359   Если (!c)
361     Записывает в *destination++ значение 0
362     Завершает вызов без значения
364   Объявляет — UINT64 x = c;
365   Записывает в c значение static_cast<uint16_t>(argument[1])
366   Если (!c)
368     Записывает в *destination++ значение x
369     Завершает вызов без значения
371   Обновляет x операцией |= с c << 16
372   Записывает в c значение static_cast<uint16_t>(argument[2])
373   Если (!c)
375     Записывает в *destination++ значение x
376     Завершает вызов без значения
378   Обновляет x операцией |= с c << 32
379   Записывает в c значение static_cast<uint16_t>(argument[3])
380   Если (!c)
382     Записывает в *destination++ значение x
383     Завершает вызов без значения
385   Обновляет x операцией |= с c << 48
386   Записывает в *destination++ значение x
387   Обновляет argument операцией += с 4
```

<a id="sym-2064500"></a>

## PixEventsLegacy::PIXCopyEventArgumentSlow

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 391 · function

```
void PixEventsLegacy::PIXCopyEventArgumentSlow(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCWSTR argument)
```

AST с фрагментами · строки 391–418

```
393 Ветка препроцессора — #if PIX_ENABLE_BLOCK_ARGUMENT_COPY
394   Если (PIXIsPointerAligned<8>(argument))
396     Записывает в *destination++ значение PIXEncodeStringInfo(0, 8, FALSE, FALSE)
397     Объявляет — UINT64* source = (UINT64*)argument;
398     Цикл с условием — while (destination < limit)
400       Объявляет — UINT64 qword = *source++;
401       Записывает в *destination++ значение qword
404       Если (!((qword & 0xFFFF000000000000) && (qword & 0xFFFF00000000) && (qword & 0xFFFF0000) && (qword & 0xFFFF)))
409         Выходит из ближайшего цикла или switch — break;
413   Фрагмент с неоднозначным синтаксисом — else
416 Вызывает PIXCopyEventArgumentSlowest(destination, limit, argument)
```

<a id="sym-2064501"></a>

## PixEventsLegacy::PIXCopyEventArgument

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 421 · function

```
void PixEventsLegacy::PIXCopyEventArgument(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,_In_ PCWSTR argument)
```

AST с фрагментами · строки 421–472

```
423 Если (destination < limit)
425   Если (argument != nullptr)
427     Ветка препроцессора — #if (defined(_M_X64) || defined(_M_IX86)) && PIX_ENABLE_BLOCK_ARGUMENT_COPY
428       Если (PIXIsPointerAligned<16>(argument))
430         Записывает в *destination++ значение PIXEncodeStringInfo(0, 16, FALSE, FALSE)
431         Объявляет — __m128i zero = _mm_setzero_si128();
432         Если (PIXIsPointerAligned<16>(destination))
434           Цикл с условием — while (destination < limit)
436             Объявляет — __m128i mem = _mm_load_si128((__m128i*)argument);
437             Вызывает _mm_store_si128((__m128i*)destination, mem)
439             Объявляет — __m128i res = _mm_cmpeq_epi16(mem, zero);
440             Обновляет destination операцией += с 2
441             Если (_mm_movemask_epi8(res))
442               Выходит из ближайшего цикла или switch — break;
443             Обновляет argument операцией += с 8
446         Иначе
448           Цикл с условием — while (destination < limit)
450             Объявляет — __m128i mem = _mm_load_si128((__m128i*)argument);
451             Вызывает _mm_storeu_si128((__m128i*)destination, mem)
453             Объявляет — __m128i res = _mm_cmpeq_epi16(mem, zero);
454             Обновляет destination операцией += с 2
455             Если (_mm_movemask_epi8(res))
456               Выходит из ближайшего цикла или switch — break;
457             Обновляет argument операцией += с 8
461       Фрагмент с неоднозначным синтаксисом — else
464     Вызывает PIXCopyEventArgumentSlow(destination, limit, argument)
467   Иначе
469     Записывает в *destination++ значение 0ull
```

<a id="sym-2064502"></a>

## PixEventsLegacy::PIXCopyEventArguments

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 474 · function

```
void PixEventsLegacy::PIXCopyEventArguments(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit)
```

AST · строки 474–479

```
477 Вызывает UNREFERENCED_PARAMETER(destination)
478 Вызывает UNREFERENCED_PARAMETER(limit)
```

<a id="sym-2064503"></a>

## PixEventsLegacy::PIXCopyEventArguments

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 482 · function

```
void PixEventsLegacy::PIXCopyEventArguments(_Out_writes_to_ptr_ (limit)UINT64 * & destination,_In_ const UINT64 * limit,ARG const & arg,ARGS const &...args)
```

AST · строки 482–486

```
484 Вызывает PIXCopyEventArgument(destination, limit, arg)
485 Вызывает PIXCopyEventArguments(destination, limit, args...)
```

<a id="sym-2064504"></a>

## PixEventsLegacy::PIXEventTypeInferer::Begin

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 491 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::Begin()
```

AST · строки 491–491

```
491 Возвращает PIXEvent_BeginEvent_VarArgs
```

<a id="sym-2064505"></a>

## PixEventsLegacy::PIXEventTypeInferer::SetMarker

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 492 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::SetMarker()
```

AST · строки 492–492

```
492 Возвращает PIXEvent_SetMarker_VarArgs
```

<a id="sym-2064506"></a>

## PixEventsLegacy::PIXEventTypeInferer::BeginOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 493 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::BeginOnContext()
```

AST · строки 493–493

```
493 Возвращает PIXEvent_BeginEvent_OnContext_VarArgs
```

<a id="sym-2064507"></a>

## PixEventsLegacy::PIXEventTypeInferer::SetMarkerOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 494 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::SetMarkerOnContext()
```

AST · строки 494–494

```
494 Возвращает PIXEvent_SetMarker_OnContext_VarArgs
```

<a id="sym-2064508"></a>

## PixEventsLegacy::PIXEventTypeInferer::End

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 495 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::End()
```

AST · строки 495–495

```
495 Возвращает PIXEvent_EndEvent
```

<a id="sym-2064509"></a>

## PixEventsLegacy::PIXEventTypeInferer::GpuBeginOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 503 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::GpuBeginOnContext()
```

AST · строки 503–503

```
503 Возвращает PIXEvent_BeginEvent_OnContext_VarArgs
```

<a id="sym-2064510"></a>

## PixEventsLegacy::PIXEventTypeInferer::GpuSetMarkerOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 504 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::GpuSetMarkerOnContext()
```

AST · строки 504–504

```
504 Возвращает PIXEvent_SetMarker_OnContext_VarArgs
```

<a id="sym-2064511"></a>

## PixEventsLegacy::PIXEventTypeInferer::GpuEndOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 505 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::GpuEndOnContext()
```

AST · строки 505–505

```
505 Возвращает PIXEvent_EndEvent_OnContext
```

<a id="sym-2064512"></a>

## PixEventsLegacy::PIXEventTypeInferer::GpuBeginOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 507 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::GpuBeginOnContext()
```

AST · строки 507–507

```
507 Возвращает PIXEvent_BeginEvent_VarArgs
```

<a id="sym-2064513"></a>

## PixEventsLegacy::PIXEventTypeInferer::GpuSetMarkerOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 508 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::GpuSetMarkerOnContext()
```

AST · строки 508–508

```
508 Возвращает PIXEvent_SetMarker_VarArgs
```

<a id="sym-2064514"></a>

## PixEventsLegacy::PIXEventTypeInferer::GpuEndOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 509 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::GpuEndOnContext()
```

AST · строки 509–509

```
509 Возвращает PIXEvent_EndEvent
```

<a id="sym-2064515"></a>

## PixEventsLegacy::PIXEventTypeInferer::Begin

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 516 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::Begin()
```

AST · строки 516–516

```
516 Возвращает PIXEvent_BeginEvent_NoArgs
```

<a id="sym-2064516"></a>

## PixEventsLegacy::PIXEventTypeInferer::SetMarker

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 517 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::SetMarker()
```

AST · строки 517–517

```
517 Возвращает PIXEvent_SetMarker_NoArgs
```

<a id="sym-2064517"></a>

## PixEventsLegacy::PIXEventTypeInferer::BeginOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 518 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::BeginOnContext()
```

AST · строки 518–518

```
518 Возвращает PIXEvent_BeginEvent_OnContext_NoArgs
```

<a id="sym-2064518"></a>

## PixEventsLegacy::PIXEventTypeInferer::SetMarkerOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 519 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::SetMarkerOnContext()
```

AST · строки 519–519

```
519 Возвращает PIXEvent_SetMarker_OnContext_NoArgs
```

<a id="sym-2064519"></a>

## PixEventsLegacy::PIXEventTypeInferer::End

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 520 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::End()
```

AST · строки 520–520

```
520 Возвращает PIXEvent_EndEvent
```

<a id="sym-2064520"></a>

## PixEventsLegacy::PIXEventTypeInferer::GpuBeginOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 523 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::GpuBeginOnContext()
```

AST · строки 523–523

```
523 Возвращает PIXEvent_BeginEvent_OnContext_NoArgs
```

<a id="sym-2064521"></a>

## PixEventsLegacy::PIXEventTypeInferer::GpuSetMarkerOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 524 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::GpuSetMarkerOnContext()
```

AST · строки 524–524

```
524 Возвращает PIXEvent_SetMarker_OnContext_NoArgs
```

<a id="sym-2064522"></a>

## PixEventsLegacy::PIXEventTypeInferer::GpuEndOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 525 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::GpuEndOnContext()
```

AST · строки 525–525

```
525 Возвращает PIXEvent_EndEvent_OnContext
```

<a id="sym-2064523"></a>

## PixEventsLegacy::PIXEventTypeInferer::GpuBeginOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 527 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::GpuBeginOnContext()
```

AST · строки 527–527

```
527 Возвращает PIXEvent_BeginEvent_NoArgs
```

<a id="sym-2064524"></a>

## PixEventsLegacy::PIXEventTypeInferer::GpuSetMarkerOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 528 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::GpuSetMarkerOnContext()
```

AST · строки 528–528

```
528 Возвращает PIXEvent_SetMarker_NoArgs
```

<a id="sym-2064525"></a>

## PixEventsLegacy::PIXEventTypeInferer::GpuEndOnContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 529 · function

```
PIXEventType PixEventsLegacy::PIXEventTypeInferer::GpuEndOnContext()
```

AST · строки 529–529

```
529 Возвращает PIXEvent_EndEvent
```

<a id="sym-2064526"></a>

## PixEventsLegacy::EncodeBeginEventForContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 535 · function

```
UINT64 * PixEventsLegacy::EncodeBeginEventForContext(UINT64 (& buffer)[size],UINT64 color,STR formatString,ARGS...args)
```

AST · строки 535–547

```
537 Объявляет — UINT64* destination = buffer;
538 Объявляет — UINT64* limit = buffer + PIXEventsGraphicsRecordSpaceQwords - PIXEventsReservedTailSpaceQwords;
540 Записывает в *destination++ значение PIXEncodeEventInfo(0, PIXEventTypeInferer<ARGS...>::GpuBeginOnContext())
541 Записывает в *destination++ значение color
543 Вызывает PIXCopyEventArguments(destination, limit, formatString, args...)
544 Записывает в *destination значение 0ull
546 Возвращает destination
```

<a id="sym-2064527"></a>

## PixEventsLegacy::EncodeSetMarkerForContext

Source/ThirdParty/Windows/PIX/include/PIXEventsLegacy.h, строка 550 · function

```
UINT64 * PixEventsLegacy::EncodeSetMarkerForContext(UINT64 (& buffer)[size],UINT64 color,STR formatString,ARGS...args)
```

AST · строки 550–562

```
552 Объявляет — UINT64* destination = buffer;
553 Объявляет — UINT64* limit = buffer + PIXEventsGraphicsRecordSpaceQwords - PIXEventsReservedTailSpaceQwords;
555 Записывает в *destination++ значение PIXEncodeEventInfo(0, PIXEventTypeInferer<ARGS...>::GpuSetMarkerOnContext())
556 Записывает в *destination++ значение color
558 Вызывает PIXCopyEventArguments(destination, limit, formatString, args...)
559 Записывает в *destination значение 0ull
561 Возвращает destination
```

<a id="sym-2064528"></a>

## PIXBeginCapture2

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 122 · prototype

```
HRESULT WINAPI PIXBeginCapture2(DWORD captureFlags,_In_opt_ const PPIXCaptureParameters captureParameters)
```

Комментарий исходника

```
Starts a programmatically controlled capture.
captureFlags uses the PIX_CAPTURE_* family of flags to specify the type of capture to take
```

<a id="sym-2064529"></a>

## PIXBeginCapture

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 123 · function

```
HRESULT PIXBeginCapture(DWORD captureFlags,_In_opt_ const PPIXCaptureParameters captureParameters)
```

Возвращает результат PIXBeginCapture2 с аргументами captureFlags, captureParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает PIXBeginCapture2(captureFlags, captureParameters)
```

<a id="sym-2064530"></a>

## PIXEndCapture

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 129 · prototype

```
HRESULT WINAPI PIXEndCapture(BOOL discard)
```

Комментарий исходника

```
Stops a programmatically controlled capture
If discard == TRUE, the captured data is discarded
If discard == FALSE, the captured data is saved
discard parameter is not supported on Windows
```

<a id="sym-2064531"></a>

## PIXGetCaptureState

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 131 · prototype

```
DWORD WINAPI PIXGetCaptureState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2064532"></a>

## PIXReportCounter

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 133 · prototype

```
void WINAPI PIXReportCounter(_In_ PCWSTR name,float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064533"></a>

## PIXBeginCapture2

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 142 · function

```
HRESULT PIXBeginCapture2(DWORD,_In_opt_ const PIXCaptureParameters *)
```

AST · строки 142–142

```
142 Возвращает S_OK
```

<a id="sym-2064534"></a>

## PIXBeginCapture

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 143 · function

```
HRESULT PIXBeginCapture(DWORD,_In_opt_ const PIXCaptureParameters *)
```

AST · строки 143–143

```
143 Возвращает S_OK
```

<a id="sym-2064535"></a>

## PIXEndCapture

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 144 · function

```
HRESULT PIXEndCapture(BOOL)
```

AST · строки 144–144

```
144 Возвращает S_OK
```

<a id="sym-2064536"></a>

## PIXGpuCaptureNextFrames

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 145 · function

```
HRESULT PIXGpuCaptureNextFrames(PCWSTR,UINT32)
```

AST · строки 145–145

```
145 Возвращает S_OK
```

<a id="sym-2064537"></a>

## PIXSetTargetWindow

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 146 · function

```
HRESULT PIXSetTargetWindow(HWND)
```

AST · строки 146–146

```
146 Возвращает S_OK
```

<a id="sym-2064538"></a>

## PIXForceD3D11On12

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 147 · function

```
HRESULT PIXForceD3D11On12()
```

AST · строки 147–147

```
147 Возвращает S_OK
```

<a id="sym-2064539"></a>

## PIXSetHUDOptions

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 148 · function

```
HRESULT WINAPI PIXSetHUDOptions(PIXHUDOptions)
```

AST · строки 148–148

```
148 Возвращает S_OK
```

<a id="sym-2064540"></a>

## PIXIsAttachedForGpuCapture

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 149 · function

```
bool WINAPI PIXIsAttachedForGpuCapture()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 149–149

```
149 Возвращает false
```

<a id="sym-2064541"></a>

## PIXOpenCaptureInUI

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 150 · function

```
HINSTANCE WINAPI PIXOpenCaptureInUI(PCWSTR)
```

AST · строки 150–150

```
150 Возвращает 0
```

<a id="sym-2064542"></a>

## PIXLoadLatestWinPixGpuCapturerLibrary

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 151 · function

```
HMODULE PIXLoadLatestWinPixGpuCapturerLibrary()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 151–151

```
151 Возвращает nullptr
```

<a id="sym-2064543"></a>

## PIXLoadLatestWinPixTimingCapturerLibrary

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 152 · function

```
HMODULE PIXLoadLatestWinPixTimingCapturerLibrary()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 152–152

```
152 Возвращает nullptr
```

<a id="sym-2064544"></a>

## PIXGetCaptureState

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 153 · function

```
DWORD PIXGetCaptureState()
```

AST · строки 153–153

```
153 Возвращает 0
```

<a id="sym-2064545"></a>

## PIXReportCounter

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 154 · function

```
void PIXReportCounter(_In_ PCWSTR,float)
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-2064546"></a>

## PIXNotifyWakeFromFenceSignal

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 155 · function

```
void PIXNotifyWakeFromFenceSignal(_In_ HANDLE)
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-2064547"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 159 · function

```
void PIXBeginEvent(UINT64,_In_ PCSTR,...)
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-2064548"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 160 · function

```
void PIXBeginEvent(UINT64,_In_ PCWSTR,...)
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-2064549"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 161 · function

```
void PIXBeginEvent(void *,UINT64,_In_ PCSTR,...)
```

AST · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-2064550"></a>

## PIXBeginEvent

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 162 · function

```
void PIXBeginEvent(void *,UINT64,_In_ PCWSTR,...)
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-2064551"></a>

## PIXEndEvent

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 163 · function

```
void PIXEndEvent()
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-2064552"></a>

## PIXEndEvent

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 164 · function

```
void PIXEndEvent(void *)
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-2064553"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 165 · function

```
void PIXSetMarker(UINT64,_In_ PCSTR,...)
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-2064554"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 166 · function

```
void PIXSetMarker(UINT64,_In_ PCWSTR,...)
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-2064555"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 167 · function

```
void PIXSetMarker(void *,UINT64,_In_ PCSTR,...)
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-2064556"></a>

## PIXSetMarker

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 168 · function

```
void PIXSetMarker(void *,UINT64,_In_ PCWSTR,...)
```

AST · строки 168–168

```
168 Пустое тело функции.
```

<a id="sym-2064557"></a>

## PIXBeginRetailEvent

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 169 · function

```
void PIXBeginRetailEvent(void *,UINT64,_In_ PCSTR,...)
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-2064558"></a>

## PIXBeginRetailEvent

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 170 · function

```
void PIXBeginRetailEvent(void *,UINT64,_In_ PCWSTR,...)
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-2064559"></a>

## PIXEndRetailEvent

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 171 · function

```
void PIXEndRetailEvent(void *)
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-2064560"></a>

## PIXSetRetailMarker

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 172 · function

```
void PIXSetRetailMarker(void *,UINT64,_In_ PCSTR,...)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-2064561"></a>

## PIXSetRetailMarker

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 173 · function

```
void PIXSetRetailMarker(void *,UINT64,_In_ PCWSTR,...)
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-2064562"></a>

## PIXScopedEvent

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 174 · function

```
void PIXScopedEvent(UINT64,_In_ PCSTR,...)
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-2064563"></a>

## PIXScopedEvent

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 175 · function

```
void PIXScopedEvent(UINT64,_In_ PCWSTR,...)
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-2064564"></a>

## PIXScopedEvent

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 176 · function

```
void PIXScopedEvent(void *,UINT64,_In_ PCSTR,...)
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-2064565"></a>

## PIXScopedEvent

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 177 · function

```
void PIXScopedEvent(void *,UINT64,_In_ PCWSTR,...)
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-2064566"></a>

## PIX_COLOR

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 191 · function

```
UINT32 PIX_COLOR(UINT8 r,UINT8 g,UINT8 b)
```

AST · строки 191–191

```
191 Возвращает 0xff000000u | ((UINT32)r << 16) | ((UINT32)g << 8) | (UINT32)b
```

<a id="sym-2064567"></a>

## PIX_COLOR_INDEX

Source/ThirdParty/Windows/PIX/include/pix3.h, строка 192 · function

```
UINT8 PIX_COLOR_INDEX(UINT8 i)
```

AST · строки 192–192

```
192 Возвращает i
```

<a id="sym-2064568"></a>

## PIXGetThreadInfo

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 17 · prototype

```
PIXEventsThreadInfo * WINAPI PIXGetThreadInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2064569"></a>

## PIXNotifyWakeFromFenceSignal

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 23 · prototype

```
void WINAPI PIXNotifyWakeFromFenceSignal(_In_ HANDLE event)
```

Комментарий исходника

```
Notifies PIX that an event handle was set as a result of a D3D12 fence being signaled.
The event specified must have the same handle value as the handle
used in ID3D12Fence::SetEventOnCompletion.
```

<a id="sym-2064570"></a>

## PIXRecordMemoryAllocationEvent

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 26 · prototype

```
void WINAPI PIXRecordMemoryAllocationEvent(USHORT allocatorId,void * baseAddress,size_t size,UINT64 metadata)
```

Комментарий исходника

```
Notifies PIX that a block of memory was allocated
```

<a id="sym-2064571"></a>

## PIXRecordMemoryFreeEvent

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 29 · prototype

```
void WINAPI PIXRecordMemoryFreeEvent(USHORT allocatorId,void * baseAddress,size_t size,UINT64 metadata)
```

Комментарий исходника

```
Notifies PIX that a block of memory was freed
```

<a id="sym-2064572"></a>

## PIXRecordMemoryAllocationEvent

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 34 · function

```
void PIXRecordMemoryAllocationEvent(USHORT,void *,size_t,UINT64)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-2064573"></a>

## PIXRecordMemoryFreeEvent

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 35 · function

```
void PIXRecordMemoryFreeEvent(USHORT,void *,size_t,UINT64)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-2064574"></a>

## PIXGetTimestampCounter

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 54 · function

```
UINT64 PIXGetTimestampCounter()
```

AST · строки 54–59

```
56 Объявляет — LARGE_INTEGER time = {};
57 Вызывает QueryPerformanceCounter(&time)
58 Возвращает static_cast<UINT64>(time.QuadPart)
```

<a id="sym-2064575"></a>

## DEFINE_ENUM_FLAG_OPERATORS

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 67 · prototype

```
DEFINE_ENUM_FLAG_OPERATORS(PIXHUDOptions)
```

[Одноимённые определения макроса](macros.md#macro-402)

<a id="sym-2064576"></a>

## PixImpl::GetModuleHandleExW

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 87 · function

```
BOOL PixImpl::GetModuleHandleExW(DWORD dwFlags,LPCWSTR lpModuleName,HMODULE * phModule)
```

AST · строки 87–93

```
92 Возвращает ::GetModuleHandleExW(dwFlags, lpModuleName, phModule)
```

<a id="sym-2064577"></a>

## PixImpl::SHGetKnownFolderPath

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 95 · function

```
HRESULT PixImpl::SHGetKnownFolderPath(REFKNOWNFOLDERID rfid,DWORD dwFlags,HANDLE hToken,PWSTR * ppszPath)
```

AST · строки 95–102

```
101 Возвращает ::SHGetKnownFolderPath(rfid, dwFlags, hToken, ppszPath)
```

<a id="sym-2064578"></a>

## PixImpl::CoTaskMemFree

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 104 · function

```
void PixImpl::CoTaskMemFree(LPVOID pv)
```

AST · строки 104–107

```
106 Возвращает ::CoTaskMemFree(pv)
```

<a id="sym-2064579"></a>

## PixImpl::FindFirstFileW

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 109 · function

```
HANDLE PixImpl::FindFirstFileW(LPCWSTR lpFileName,LPWIN32_FIND_DATAW lpFindFileData)
```

AST · строки 109–114

```
113 Возвращает ::FindFirstFileW(lpFileName, lpFindFileData)
```

<a id="sym-2064580"></a>

## PixImpl::GetFileAttributesW

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 116 · function

```
DWORD PixImpl::GetFileAttributesW(LPCWSTR lpFileName)
```

AST · строки 116–119

```
118 Возвращает ::GetFileAttributesW(lpFileName)
```

<a id="sym-2064581"></a>

## PixImpl::FindNextFileW

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 121 · function

```
BOOL PixImpl::FindNextFileW(HANDLE hFindFile,LPWIN32_FIND_DATAW lpFindFileData)
```

AST · строки 121–126

```
125 Возвращает ::FindNextFileW(hFindFile, lpFindFileData)
```

<a id="sym-2064582"></a>

## PixImpl::FindClose

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 128 · function

```
BOOL PixImpl::FindClose(HANDLE hFindFile)
```

AST · строки 128–131

```
130 Возвращает ::FindClose(hFindFile)
```

<a id="sym-2064583"></a>

## PixImpl::LoadLibraryExW

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 133 · function

```
HMODULE PixImpl::LoadLibraryExW(LPCWSTR lpLibFileName,DWORD flags)
```

AST · строки 133–136

```
135 Возвращает ::LoadLibraryExW(lpLibFileName, NULL, flags)
```

<a id="sym-2064584"></a>

## PixImpl::GetGpuCaptureFunctionPtr

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 140 · function

```
void * PixImpl::GetGpuCaptureFunctionPtr(LPCSTR fnName)
```

AST · строки 140–155

```
142 Объявляет — HMODULE module = GetModuleHandleW(L"WinPixGpuCapturer.dll");
143 Если (module == NULL)
145   Возвращает nullptr
148 Объявляет — auto fn = (void*)GetProcAddress(module, fnName);
149 Если (fn == nullptr)
151   Возвращает nullptr
154 Возвращает fn
```

<a id="sym-2064585"></a>

## PixImpl::GetTimingCaptureFunctionPtr

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 157 · function

```
void * PixImpl::GetTimingCaptureFunctionPtr(LPCSTR fnName)
```

AST · строки 157–172

```
159 Объявляет — HMODULE module = GetModuleHandleW(L"WinPixTimingCapturer.dll");
160 Если (module == NULL)
162   Возвращает nullptr
165 Объявляет — auto fn = (void*)GetProcAddress(module, fnName);
166 Если (fn == nullptr)
168   Возвращает nullptr
171 Возвращает fn
```

<a id="sym-2064586"></a>

## PixImpl::PIXLoadLatestCapturerLibrary

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 174 · function

```
HMODULE PixImpl::PIXLoadLatestCapturerLibrary(wchar_t const * capturerDllName,DWORD flags)
```

AST · строки 174–245

```
176 Объявляет — HMODULE libHandle{};
178 Если (PixImpl::GetModuleHandleExW(0, capturerDllName, &libHandle))
180   Возвращает libHandle
183 Объявляет — LPWSTR programFilesPath = nullptr;
184 Если (FAILED(PixImpl::SHGetKnownFolderPath(FOLDERID_ProgramFiles, KF_FLAG_DEFAULT, NULL, &programFilesPath)))
186   Вызывает PixImpl::CoTaskMemFree(programFilesPath)
187   Возвращает nullptr
190 Объявляет — wchar_t pixSearchPath[MAX_PATH];
192 Если (FAILED(StringCchCopyW(pixSearchPath, MAX_PATH, programFilesPath)))
194   Вызывает PixImpl::CoTaskMemFree(programFilesPath)
195   Возвращает nullptr
197 Вызывает PixImpl::CoTaskMemFree(programFilesPath)
199 Вызывает PIXERRORCHECK(StringCchCatW(pixSearchPath, MAX_PATH, L"\\Microsoft PIX\\*"))
201 Объявляет — WIN32_FIND_DATAW findData;
202 Объявляет — bool foundPixInstallation = false;
203 Объявляет — wchar_t newestVersionFound[MAX_PATH];
204 Объявляет — wchar_t output[MAX_PATH];
205 Объявляет — wchar_t possibleOutput[MAX_PATH];
207 Объявляет — HANDLE hFind = PixImpl::FindFirstFileW(pixSearchPath, &findData);
208 Если (hFind != INVALID_HANDLE_VALUE)
210   Тело цикла — do
212     Если (((findData.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) == FILE_ATTRIBUTE_DIRECTORY) && (findData.cFileName[0] != '.'))
215       Если (!foundPixInstallation || wcscmp(newestVersionFound, findData.cFileName) <= 0)
218         Вызывает PIXERRORCHECK(StringCchCopyNW(possibleOutput, MAX_PATH, pixSearchPath, wcslen(pixSearchPath) - 1))
219         Вызывает PIXERRORCHECK(StringCchCatW(possibleOutput, MAX_PATH, findData.cFileName))
220         Вызывает PIXERRORCHECK(StringCchCatW(possibleOutput, MAX_PATH, L"\\"))
221         Вызывает PIXERRORCHECK(StringCchCatW(possibleOutput, MAX_PATH, capturerDllName))
223         Объявляет — DWORD result = PixImpl::GetFileAttributesW(possibleOutput);
225         Если (result != INVALID_FILE_ATTRIBUTES && !(result & FILE_ATTRIBUTE_DIRECTORY))
227           Записывает в foundPixInstallation значение true
228           Вызывает PIXERRORCHECK(StringCchCopyW(newestVersionFound, _countof(newestVersionFound), findData.cFileName))
229           Вызывает PIXERRORCHECK(StringCchCopyW(output, _countof(possibleOutput), possibleOutput))
210   Условие продолжения — (PixImpl::FindNextFileW(hFind, &findData) != 0)
236 Вызывает PixImpl::FindClose(hFind)
238 Если (!foundPixInstallation)
240   Вызывает SetLastError(ERROR_FILE_NOT_FOUND)
241   Возвращает nullptr
244 Возвращает PixImpl::LoadLibraryExW(output, flags)
```

<a id="sym-2064587"></a>

## PIXLoadLatestWinPixGpuCapturerLibrary

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 250 · function

```
HMODULE PIXLoadLatestWinPixGpuCapturerLibrary()
```

Возвращает результат PixImpl::PIXLoadLatestCapturerLibrary с аргументами  L"WinPixGpuCapturer.dll", LOAD_LIBRARY_SEARCH_DEFAULT_DIRS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–255

```
252 Возвращает PixImpl::PIXLoadLatestCapturerLibrary( L"WinPixGpuCapturer.dll", LOAD_LIBRARY_SEARCH_DEFAULT_DIRS)
```

<a id="sym-2064588"></a>

## PIXLoadLatestWinPixTimingCapturerLibrary

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 257 · function

```
HMODULE PIXLoadLatestWinPixTimingCapturerLibrary()
```

Возвращает результат PixImpl::PIXLoadLatestCapturerLibrary с аргументами  L"WinPixTimingCapturer.dll", LOAD_LIBRARY_SEARCH_DEFAULT_DIRS | LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–262

```
259 Возвращает PixImpl::PIXLoadLatestCapturerLibrary( L"WinPixTimingCapturer.dll", LOAD_LIBRARY_SEARCH_DEFAULT_DIRS | LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR)
```

<a id="sym-2064589"></a>

## PIXSetTargetWindow

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 264 · function

```
HRESULT WINAPI PIXSetTargetWindow(HWND hwnd)
```

AST с фрагментами · строки 264–276

```
266 Операция — typedef void(WINAPI* SetGlobalTargetWindowFn)(HWND);
268 Объявляет — auto fn = (SetGlobalTargetWindowFn)PixImpl::GetGpuCaptureFunctionPtr("SetGlobalTargetWindow");
269 Если (fn == nullptr)
271   Возвращает HRESULT_FROM_WIN32(GetLastError())
274 Вызывает fn(hwnd)
275 Возвращает S_OK
```

<a id="sym-2064590"></a>

## PIXGpuCaptureNextFrames

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 278 · function

```
HRESULT WINAPI PIXGpuCaptureNextFrames(PCWSTR fileName,UINT32 numFrames)
```

AST с фрагментами · строки 278–289

```
280 Операция — typedef HRESULT(WINAPI* CaptureNextFrameFn)(PCWSTR, UINT32);
282 Объявляет — auto fn = (CaptureNextFrameFn)PixImpl::GetGpuCaptureFunctionPtr("CaptureNextFrame");
283 Если (fn == nullptr)
285   Возвращает HRESULT_FROM_WIN32(GetLastError())
288 Возвращает fn(fileName, numFrames)
```

<a id="sym-2064591"></a>

## PIXBeginCapture2

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 291 · function

```
HRESULT WINAPI PIXBeginCapture2(DWORD captureFlags,_In_opt_ const PPIXCaptureParameters captureParameters)
```

AST с фрагментами · строки 291–321

```
293 Если (captureFlags == PIX_CAPTURE_GPU)
295   Операция — typedef HRESULT(WINAPI* BeginProgrammaticGpuCaptureFn)(const PPIXCaptureParameters);
297   Объявляет — auto fn = (BeginProgrammaticGpuCaptureFn)PixImpl::GetGpuCaptureFunctionPtr("BeginProgrammaticGpuCapture");
298   Если (fn == nullptr)
300     Возвращает HRESULT_FROM_WIN32(GetLastError())
303   Возвращает fn(captureParameters)
305 Иначе
305   Если (captureFlags == PIX_CAPTURE_TIMING)
307     Операция — typedef HRESULT(WINAPI* BeginProgrammaticTimingCaptureFn)(void const*, UINT64);
309     Объявляет — auto fn = (BeginProgrammaticTimingCaptureFn)PixImpl::GetTimingCaptureFunctionPtr("BeginProgrammaticTimingCapture");
310     Если (fn == nullptr)
312       Возвращает HRESULT_FROM_WIN32(GetLastError())
315     Возвращает fn(&captureParameters->TimingCaptureParameters, sizeof(captureParameters->TimingCaptureParameters))
317   Иначе
319     Возвращает E_NOTIMPL
```

<a id="sym-2064592"></a>

## PIXEndCapture

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 323 · function

```
HRESULT WINAPI PIXEndCapture(BOOL discard)
```

AST с фрагментами · строки 323–343

```
328 Операция — typedef HRESULT(WINAPI* EndProgrammaticGpuCaptureFn)(void);
329 Объявляет — auto gpuFn = (EndProgrammaticGpuCaptureFn)PixImpl::GetGpuCaptureFunctionPtr("EndProgrammaticGpuCapture");
330 Если (gpuFn != NULL)
332   Возвращает gpuFn()
335 Операция — typedef HRESULT(WINAPI* EndProgrammaticTimingCaptureFn)(BOOL);
336 Объявляет — auto timingFn = (EndProgrammaticTimingCaptureFn)PixImpl::GetTimingCaptureFunctionPtr("EndProgrammaticTimingCapture");
337 Если (timingFn != NULL)
339   Возвращает timingFn(discard)
342 Возвращает HRESULT_FROM_WIN32(GetLastError())
```

<a id="sym-2064593"></a>

## PIXForceD3D11On12

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 345 · function

```
HRESULT WINAPI PIXForceD3D11On12()
```

AST с фрагментами · строки 345–356

```
347 Операция — typedef HRESULT (WINAPI* ForceD3D11On12Fn)(void);
349 Объявляет — auto fn = (ForceD3D11On12Fn)PixImpl::GetGpuCaptureFunctionPtr("ForceD3D11On12");
350 Если (fn == NULL)
352   Возвращает HRESULT_FROM_WIN32(GetLastError())
355 Возвращает fn()
```

<a id="sym-2064594"></a>

## PIXSetHUDOptions

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 358 · function

```
HRESULT WINAPI PIXSetHUDOptions(PIXHUDOptions hudOptions)
```

AST с фрагментами · строки 358–369

```
360 Операция — typedef HRESULT(WINAPI* SetHUDOptionsFn)(PIXHUDOptions);
362 Объявляет — auto fn = (SetHUDOptionsFn)PixImpl::GetGpuCaptureFunctionPtr("SetHUDOptions");
363 Если (fn == NULL)
365   Возвращает HRESULT_FROM_WIN32(GetLastError())
368 Возвращает fn(hudOptions)
```

<a id="sym-2064595"></a>

## PIXIsAttachedForGpuCapture

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 371 · function

```
bool WINAPI PIXIsAttachedForGpuCapture()
```

AST с фрагментами · строки 371–382

```
373 Операция — typedef bool(WINAPI* GetIsAttachedToPixFn)(void);
374 Объявляет — auto fn = (GetIsAttachedToPixFn)PixImpl::GetGpuCaptureFunctionPtr("GetIsAttachedToPix");
375 Если (fn == NULL)
377   Вызывает OutputDebugStringW(L"WinPixEventRuntime error: Mismatched header/dll. Please ensure that pix3.h and WinPixGpuCapturer.dll match")
378   Возвращает false
381 Возвращает fn()
```

<a id="sym-2064596"></a>

## PIXOpenCaptureInUI

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 384 · function

```
HINSTANCE WINAPI PIXOpenCaptureInUI(PCWSTR fileName)
```

Возвращает результат ShellExecuteW с аргументами 0, 0, fileName, 0, 0, SW_SHOW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает ShellExecuteW(0, 0, fileName, 0, 0, SW_SHOW)
```

<a id="sym-2064597"></a>

## PIXLoadLatestWinPixGpuCapturerLibrary

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 390 · function

```
HMODULE PIXLoadLatestWinPixGpuCapturerLibrary()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 390–393

```
392 Возвращает nullptr
```

<a id="sym-2064598"></a>

## PIXLoadLatestWinPixTimingCapturerLibrary

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 394 · function

```
HMODULE PIXLoadLatestWinPixTimingCapturerLibrary()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 394–397

```
396 Возвращает nullptr
```

<a id="sym-2064599"></a>

## PIXSetTargetWindow

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 398 · function

```
HRESULT WINAPI PIXSetTargetWindow(HWND)
```

AST · строки 398–401

```
400 Возвращает E_NOTIMPL
```

<a id="sym-2064600"></a>

## PIXGpuCaptureNextFrames

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 403 · function

```
HRESULT WINAPI PIXGpuCaptureNextFrames(PCWSTR,UINT32)
```

AST · строки 403–406

```
405 Возвращает E_NOTIMPL
```

<a id="sym-2064601"></a>

## PIXBeginCapture2

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 407 · function

```
HRESULT WINAPI PIXBeginCapture2(DWORD,_In_opt_ const PPIXCaptureParameters)
```

AST · строки 407–410

```
409 Возвращает E_NOTIMPL
```

<a id="sym-2064602"></a>

## PIXEndCapture

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 411 · function

```
HRESULT WINAPI PIXEndCapture(BOOL)
```

AST · строки 411–414

```
413 Возвращает E_NOTIMPL
```

<a id="sym-2064603"></a>

## PIXForceD3D11On12

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 415 · function

```
HRESULT WINAPI PIXForceD3D11On12()
```

AST · строки 415–418

```
417 Возвращает E_NOTIMPL
```

<a id="sym-2064604"></a>

## PIXSetHUDOptions

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 419 · function

```
HRESULT WINAPI PIXSetHUDOptions(PIXHUDOptions)
```

AST · строки 419–422

```
421 Возвращает E_NOTIMPL
```

<a id="sym-2064605"></a>

## PIXIsAttachedForGpuCapture

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 423 · function

```
bool WINAPI PIXIsAttachedForGpuCapture()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 423–426

```
425 Возвращает false
```

<a id="sym-2064606"></a>

## PIXOpenCaptureInUI

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 427 · function

```
HINSTANCE WINAPI PIXOpenCaptureInUI(PCWSTR)
```

AST · строки 427–430

```
429 Возвращает 0
```

<a id="sym-2064607"></a>

## PIXInsertTimingMarkerOnContextForBeginEvent

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 437 · function

```
void PIXInsertTimingMarkerOnContextForBeginEvent(_In_ ID3D12GraphicsCommandList * commandList,UINT8 eventType,_In_reads_bytes_ (size)void * data,UINT size)
```

AST · строки 437–441

```
439 Вызывает UNREFERENCED_PARAMETER(eventType)
440 Вызывает commandList->BeginEvent(WINPIX_EVENT_PIX3BLOB_V2, data, size)
```

<a id="sym-2064608"></a>

## PIXInsertTimingMarkerOnContextForBeginEvent

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 443 · function

```
void PIXInsertTimingMarkerOnContextForBeginEvent(_In_ ID3D12CommandQueue * commandQueue,UINT8 eventType,_In_reads_bytes_ (size)void * data,UINT size)
```

AST · строки 443–447

```
445 Вызывает UNREFERENCED_PARAMETER(eventType)
446 Вызывает commandQueue->BeginEvent(WINPIX_EVENT_PIX3BLOB_V2, data, size)
```

<a id="sym-2064609"></a>

## PIXInsertTimingMarkerOnContextForSetMarker

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 449 · function

```
void PIXInsertTimingMarkerOnContextForSetMarker(_In_ ID3D12GraphicsCommandList * commandList,UINT8 eventType,_In_reads_bytes_ (size)void * data,UINT size)
```

AST · строки 449–453

```
451 Вызывает UNREFERENCED_PARAMETER(eventType)
452 Вызывает commandList->SetMarker(WINPIX_EVENT_PIX3BLOB_V2, data, size)
```

<a id="sym-2064610"></a>

## PIXInsertTimingMarkerOnContextForSetMarker

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 455 · function

```
void PIXInsertTimingMarkerOnContextForSetMarker(_In_ ID3D12CommandQueue * commandQueue,UINT8 eventType,_In_reads_bytes_ (size)void * data,UINT size)
```

AST · строки 455–459

```
457 Вызывает UNREFERENCED_PARAMETER(eventType)
458 Вызывает commandQueue->SetMarker(WINPIX_EVENT_PIX3BLOB_V2, data, size)
```

<a id="sym-2064611"></a>

## PIXInsertTimingMarkerOnContextForEndEvent

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 461 · function

```
void PIXInsertTimingMarkerOnContextForEndEvent(_In_ ID3D12GraphicsCommandList * commandList,UINT8 eventType)
```

AST · строки 461–465

```
463 Вызывает UNREFERENCED_PARAMETER(eventType)
464 Вызывает commandList->EndEvent()
```

<a id="sym-2064612"></a>

## PIXInsertTimingMarkerOnContextForEndEvent

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 467 · function

```
void PIXInsertTimingMarkerOnContextForEndEvent(_In_ ID3D12CommandQueue * commandQueue,UINT8 eventType)
```

AST · строки 467–471

```
469 Вызывает UNREFERENCED_PARAMETER(eventType)
470 Вызывает commandQueue->EndEvent()
```

<a id="sym-2064613"></a>

## PIXInsertGPUMarkerOnContextForBeginEvent

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 473 · function

```
void PIXInsertGPUMarkerOnContextForBeginEvent(_In_ ID3D12GraphicsCommandList * commandList,UINT8 eventType,_In_reads_bytes_ (size)void * data,UINT size)
```

AST · строки 473–477

```
475 Вызывает UNREFERENCED_PARAMETER(eventType)
476 Вызывает commandList->BeginEvent(WINPIX_EVENT_PIX3BLOB_V2, data, size)
```

<a id="sym-2064614"></a>

## PIXInsertGPUMarkerOnContextForBeginEvent

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 479 · function

```
void PIXInsertGPUMarkerOnContextForBeginEvent(_In_ ID3D12CommandQueue * commandQueue,UINT8 eventType,_In_reads_bytes_ (size)void * data,UINT size)
```

AST · строки 479–483

```
481 Вызывает UNREFERENCED_PARAMETER(eventType)
482 Вызывает commandQueue->BeginEvent(WINPIX_EVENT_PIX3BLOB_V2, data, size)
```

<a id="sym-2064615"></a>

## PIXInsertGPUMarkerOnContextForSetMarker

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 485 · function

```
void PIXInsertGPUMarkerOnContextForSetMarker(_In_ ID3D12GraphicsCommandList * commandList,UINT8 eventType,_In_reads_bytes_ (size)void * data,UINT size)
```

AST · строки 485–489

```
487 Вызывает UNREFERENCED_PARAMETER(eventType)
488 Вызывает commandList->SetMarker(WINPIX_EVENT_PIX3BLOB_V2, data, size)
```

<a id="sym-2064616"></a>

## PIXInsertGPUMarkerOnContextForSetMarker

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 491 · function

```
void PIXInsertGPUMarkerOnContextForSetMarker(_In_ ID3D12CommandQueue * commandQueue,UINT8 eventType,_In_reads_bytes_ (size)void * data,UINT size)
```

AST · строки 491–495

```
493 Вызывает UNREFERENCED_PARAMETER(eventType)
494 Вызывает commandQueue->SetMarker(WINPIX_EVENT_PIX3BLOB_V2, data, size)
```

<a id="sym-2064617"></a>

## PIXInsertGPUMarkerOnContextForEndEvent

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 497 · function

```
void PIXInsertGPUMarkerOnContextForEndEvent(_In_ ID3D12GraphicsCommandList * commandList,UINT8,void *,UINT)
```

Передаёт управление commandList->EndEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 497–500

```
499 Вызывает commandList->EndEvent()
```

<a id="sym-2064618"></a>

## PIXInsertGPUMarkerOnContextForEndEvent

Source/ThirdParty/Windows/PIX/include/pix3_win.h, строка 502 · function

```
void PIXInsertGPUMarkerOnContextForEndEvent(_In_ ID3D12CommandQueue * commandQueue,UINT8,void *,UINT)
```

Передаёт управление commandQueue->EndEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 502–505

```
504 Вызывает commandQueue->EndEvent()
```

<a id="sym-2064619"></a>

## DECLARE_HANDLE

Source/ThirdParty/Wintab/WINTAB.H, строка 57 · prototype

```
DECLARE_HANDLE(HMGR)
```

[Одноимённые определения макроса](macros.md#macro-320)

<a id="sym-2064620"></a>

## DECLARE_HANDLE

Source/ThirdParty/Wintab/WINTAB.H, строка 58 · prototype

```
DECLARE_HANDLE(HCTX)
```

[Одноимённые определения макроса](macros.md#macro-320)

<a id="sym-2064621"></a>

## DECLARE_HANDLE

Source/ThirdParty/Wintab/WINTAB.H, строка 59 · prototype

```
DECLARE_HANDLE(HWTHOOK)
```

[Одноимённые определения макроса](macros.md#macro-320)

<a id="sym-2064622"></a>

## WTInfoA

Source/ThirdParty/Wintab/WINTAB.H, строка 686 · prototype

```
UINT API WTInfoA(UINT,UINT,LPVOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064623"></a>

## WTInfoW

Source/ThirdParty/Wintab/WINTAB.H, строка 688 · prototype

```
UINT API WTInfoW(UINT,UINT,LPVOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064624"></a>

## WTInfo

Source/ThirdParty/Wintab/WINTAB.H, строка 698 · prototype

```
UINT API WTInfo(UINT,UINT,LPVOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064625"></a>

## WTOpenA

Source/ThirdParty/Wintab/WINTAB.H, строка 702 · prototype

```
HCTX API WTOpenA(HWND,LPLOGCONTEXTA,BOOL)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064626"></a>

## WTOpenW

Source/ThirdParty/Wintab/WINTAB.H, строка 704 · prototype

```
HCTX API WTOpenW(HWND,LPLOGCONTEXTW,BOOL)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064627"></a>

## WTOpen

Source/ThirdParty/Wintab/WINTAB.H, строка 714 · prototype

```
HCTX API WTOpen(HWND,LPLOGCONTEXT,BOOL)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064628"></a>

## WTClose

Source/ThirdParty/Wintab/WINTAB.H, строка 717 · prototype

```
BOOL API WTClose(HCTX)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064629"></a>

## WTPacketsGet

Source/ThirdParty/Wintab/WINTAB.H, строка 719 · prototype

```
int API WTPacketsGet(HCTX,int,LPVOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064630"></a>

## WTPacket

Source/ThirdParty/Wintab/WINTAB.H, строка 721 · prototype

```
BOOL API WTPacket(HCTX,UINT,LPVOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064631"></a>

## WTEnable

Source/ThirdParty/Wintab/WINTAB.H, строка 727 · prototype

```
BOOL API WTEnable(HCTX,BOOL)
```

Комментарий исходника

```
VISIBILITY FUNCTIONS
```

<a id="sym-2064632"></a>

## WTOverlap

Source/ThirdParty/Wintab/WINTAB.H, строка 729 · prototype

```
BOOL API WTOverlap(HCTX,BOOL)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064633"></a>

## WTConfig

Source/ThirdParty/Wintab/WINTAB.H, строка 735 · prototype

```
BOOL API WTConfig(HCTX,HWND)
```

Комментарий исходника

```
CONTEXT EDITING FUNCTIONS
```

<a id="sym-2064634"></a>

## WTGetA

Source/ThirdParty/Wintab/WINTAB.H, строка 738 · prototype

```
BOOL API WTGetA(HCTX,LPLOGCONTEXTA)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064635"></a>

## WTGetW

Source/ThirdParty/Wintab/WINTAB.H, строка 740 · prototype

```
BOOL API WTGetW(HCTX,LPLOGCONTEXTW)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064636"></a>

## WTGet

Source/ThirdParty/Wintab/WINTAB.H, строка 750 · prototype

```
BOOL API WTGet(HCTX,LPLOGCONTEXT)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064637"></a>

## WTSetA

Source/ThirdParty/Wintab/WINTAB.H, строка 754 · prototype

```
BOOL API WTSetA(HCTX,LPLOGCONTEXTA)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064638"></a>

## WTSetW

Source/ThirdParty/Wintab/WINTAB.H, строка 756 · prototype

```
BOOL API WTSetW(HCTX,LPLOGCONTEXTW)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064639"></a>

## WTSet

Source/ThirdParty/Wintab/WINTAB.H, строка 766 · prototype

```
BOOL API WTSet(HCTX,LPLOGCONTEXT)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064640"></a>

## WTExtGet

Source/ThirdParty/Wintab/WINTAB.H, строка 769 · prototype

```
BOOL API WTExtGet(HCTX,UINT,LPVOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064641"></a>

## WTExtSet

Source/ThirdParty/Wintab/WINTAB.H, строка 771 · prototype

```
BOOL API WTExtSet(HCTX,UINT,LPVOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064642"></a>

## WTSave

Source/ThirdParty/Wintab/WINTAB.H, строка 773 · prototype

```
BOOL API WTSave(HCTX,LPVOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064643"></a>

## WTRestore

Source/ThirdParty/Wintab/WINTAB.H, строка 775 · prototype

```
HCTX API WTRestore(HWND,LPVOID,BOOL)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064644"></a>

## WTPacketsPeek

Source/ThirdParty/Wintab/WINTAB.H, строка 781 · prototype

```
int API WTPacketsPeek(HCTX,int,LPVOID)
```

Комментарий исходника

```
ADVANCED PACKET AND QUEUE FUNCTIONS
```

<a id="sym-2064645"></a>

## WTDataGet

Source/ThirdParty/Wintab/WINTAB.H, строка 783 · prototype

```
int API WTDataGet(HCTX,UINT,UINT,int,LPVOID,LPINT)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064646"></a>

## WTDataPeek

Source/ThirdParty/Wintab/WINTAB.H, строка 785 · prototype

```
int API WTDataPeek(HCTX,UINT,UINT,int,LPVOID,LPINT)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064647"></a>

## WTQueuePackets

Source/ThirdParty/Wintab/WINTAB.H, строка 789 · prototype

```
DWORD API WTQueuePackets(HCTX)
```

Комментарий исходника

```
OBSOLETE IN WIN32!
```

<a id="sym-2064648"></a>

## WTQueueSizeGet

Source/ThirdParty/Wintab/WINTAB.H, строка 792 · prototype

```
int API WTQueueSizeGet(HCTX)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064649"></a>

## WTQueueSizeSet

Source/ThirdParty/Wintab/WINTAB.H, строка 794 · prototype

```
BOOL API WTQueueSizeSet(HCTX,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064650"></a>

## WTMgrOpen

Source/ThirdParty/Wintab/WINTAB.H, строка 800 · prototype

```
HMGR API WTMgrOpen(HWND,UINT)
```

Комментарий исходника

```
MANAGER HANDLE FUNCTIONS
```

<a id="sym-2064651"></a>

## WTMgrClose

Source/ThirdParty/Wintab/WINTAB.H, строка 802 · prototype

```
BOOL API WTMgrClose(HMGR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064652"></a>

## WTMgrContextEnum

Source/ThirdParty/Wintab/WINTAB.H, строка 808 · prototype

```
BOOL API WTMgrContextEnum(HMGR,WTENUMPROC,LPARAM)
```

Комментарий исходника

```
MANAGER CONTEXT FUNCTIONS
```

<a id="sym-2064653"></a>

## WTMgrContextOwner

Source/ThirdParty/Wintab/WINTAB.H, строка 810 · prototype

```
HWND API WTMgrContextOwner(HMGR,HCTX)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064654"></a>

## WTMgrDefContext

Source/ThirdParty/Wintab/WINTAB.H, строка 812 · prototype

```
HCTX API WTMgrDefContext(HMGR,BOOL)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064655"></a>

## WTMgrDefContextEx

Source/ThirdParty/Wintab/WINTAB.H, строка 814 · prototype

```
HCTX API WTMgrDefContextEx(HMGR,UINT,BOOL)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064656"></a>

## WTMgrDeviceConfig

Source/ThirdParty/Wintab/WINTAB.H, строка 820 · prototype

```
UINT API WTMgrDeviceConfig(HMGR,UINT,HWND)
```

Комментарий исходника

```
MANAGER CONFIG BOX  FUNCTIONS
```

<a id="sym-2064657"></a>

## WTMgrConfigReplace

Source/ThirdParty/Wintab/WINTAB.H, строка 824 · prototype

```
BOOL API WTMgrConfigReplace(HMGR,BOOL,WTCONFIGPROC)
```

Комментарий исходника

```
OBSOLETE IN WIN32!
```

<a id="sym-2064658"></a>

## WTMgrPacketHook

Source/ThirdParty/Wintab/WINTAB.H, строка 833 · prototype

```
WTHOOKPROC API WTMgrPacketHook(HMGR,BOOL,int,WTHOOKPROC)
```

Комментарий исходника

```
OBSOLETE IN WIN32!
```

<a id="sym-2064659"></a>

## WTMgrPacketHookDefProc

Source/ThirdParty/Wintab/WINTAB.H, строка 835 · prototype

```
LRESULT API WTMgrPacketHookDefProc(int,WPARAM,LPARAM,LPWTHOOKPROC)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064660"></a>

## WTMgrExt

Source/ThirdParty/Wintab/WINTAB.H, строка 842 · prototype

```
BOOL API WTMgrExt(HMGR,UINT,LPVOID)
```

Комментарий исходника

```
MANAGER PREFERENCE DATA FUNCTIONS
```

<a id="sym-2064661"></a>

## WTMgrCsrEnable

Source/ThirdParty/Wintab/WINTAB.H, строка 844 · prototype

```
BOOL API WTMgrCsrEnable(HMGR,UINT,BOOL)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064662"></a>

## WTMgrCsrButtonMap

Source/ThirdParty/Wintab/WINTAB.H, строка 846 · prototype

```
BOOL API WTMgrCsrButtonMap(HMGR,UINT,LPBYTE,LPBYTE)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064663"></a>

## WTMgrCsrPressureBtnMarks

Source/ThirdParty/Wintab/WINTAB.H, строка 848 · prototype

```
BOOL API WTMgrCsrPressureBtnMarks(HMGR,UINT,DWORD,DWORD)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064664"></a>

## WTMgrCsrPressureResponse

Source/ThirdParty/Wintab/WINTAB.H, строка 850 · prototype

```
BOOL API WTMgrCsrPressureResponse(HMGR,UINT,UINT FAR *,UINT FAR *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064665"></a>

## WTMgrCsrExt

Source/ThirdParty/Wintab/WINTAB.H, строка 852 · prototype

```
BOOL API WTMgrCsrExt(HMGR,UINT,UINT,LPVOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064666"></a>

## WTQueuePacketsEx

Source/ThirdParty/Wintab/WINTAB.H, строка 859 · prototype

```
BOOL API WTQueuePacketsEx(HCTX,UINT FAR *,UINT FAR *)
```

Комментарий исходника

```
ADVANCED PACKET AND QUEUE FUNCTIONS
```

<a id="sym-2064667"></a>

## WTMgrConfigReplaceExA

Source/ThirdParty/Wintab/WINTAB.H, строка 866 · prototype

```
BOOL API WTMgrConfigReplaceExA(HMGR,BOOL,LPSTR,LPSTR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064668"></a>

## WTMgrConfigReplaceExW

Source/ThirdParty/Wintab/WINTAB.H, строка 868 · prototype

```
BOOL API WTMgrConfigReplaceExW(HMGR,BOOL,LPWSTR,LPSTR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064669"></a>

## WTMgrConfigReplaceEx

Source/ThirdParty/Wintab/WINTAB.H, строка 878 · prototype

```
BOOL API WTMgrConfigReplaceEx(HMGR,BOOL,LPSTR,LPSTR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064670"></a>

## WTMgrPacketHookExA

Source/ThirdParty/Wintab/WINTAB.H, строка 886 · prototype

```
HWTHOOK API WTMgrPacketHookExA(HMGR,int,LPSTR,LPSTR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064671"></a>

## WTMgrPacketHookExW

Source/ThirdParty/Wintab/WINTAB.H, строка 888 · prototype

```
HWTHOOK API WTMgrPacketHookExW(HMGR,int,LPWSTR,LPSTR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064672"></a>

## WTMgrPacketHookEx

Source/ThirdParty/Wintab/WINTAB.H, строка 898 · prototype

```
HWTHOOK API WTMgrPacketHookEx(HMGR,int,LPSTR,LPSTR)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064673"></a>

## WTMgrPacketUnhook

Source/ThirdParty/Wintab/WINTAB.H, строка 901 · prototype

```
BOOL API WTMgrPacketUnhook(HWTHOOK)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064674"></a>

## WTMgrPacketHookNext

Source/ThirdParty/Wintab/WINTAB.H, строка 903 · prototype

```
LRESULT API WTMgrPacketHookNext(HWTHOOK,int,WPARAM,LPARAM)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064675"></a>

## WTMgrCsrPressureBtnMarksEx

Source/ThirdParty/Wintab/WINTAB.H, строка 909 · prototype

```
BOOL API WTMgrCsrPressureBtnMarksEx(HMGR,UINT,UINT FAR *,UINT FAR *)
```

Комментарий исходника

```
MANAGER PREFERENCE DATA FUNCTIONS
```

<a id="sym-2064676"></a>

## absl::linear_search

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/algorithm.h, строка 56 · function

```
bool absl::linear_search(InputIterator first,InputIterator last,const EqualityComparable & value)
```

AST · строки 56–59

```
58 Возвращает std::find(first, last, value) != last
```

<a id="sym-2064677"></a>

## absl::container_algorithm_internal::c_begin

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 102 · function

```
ABSL_INTERNAL_CONSTEXPR_SINCE_CXX17 ContainerIter<C> absl::container_algorithm_internal::c_begin(C & c)
```

Возвращает результат begin с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–104

```
103 Возвращает begin(c)
```

<a id="sym-2064678"></a>

## absl::container_algorithm_internal::c_end

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 107 · function

```
ABSL_INTERNAL_CONSTEXPR_SINCE_CXX17 ContainerIter<C> absl::container_algorithm_internal::c_end(C & c)
```

Возвращает результат end с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–109

```
108 Возвращает end(c)
```

<a id="sym-2064679"></a>

## absl::c_linear_search

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 135 · function

```
bool absl::c_linear_search(const C & c,EqualityComparable && value)
```

AST · строки 135–139

```
136 Возвращает linear_search(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<EqualityComparable>(value))
```

<a id="sym-2064680"></a>

## absl::c_distance

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 152 · function

```
ABSL_INTERNAL_CONSTEXPR_SINCE_CXX17 container_algorithm_internal::ContainerDifferenceType<const C> absl::c_distance(const C & c)
```

AST · строки 152–155

```
153 Возвращает std::distance(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2064681"></a>

## absl::c_all_of

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 166 · function

```
bool absl::c_all_of(const C & c,Pred && pred)
```

AST · строки 166–170

```
167 Возвращает std::all_of(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2064682"></a>

## absl::c_any_of

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 177 · function

```
bool absl::c_any_of(const C & c,Pred && pred)
```

AST · строки 177–181

```
178 Возвращает std::any_of(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2064683"></a>

## absl::c_none_of

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 188 · function

```
bool absl::c_none_of(const C & c,Pred && pred)
```

AST · строки 188–192

```
189 Возвращает std::none_of(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2064684"></a>

## absl::c_for_each

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 199 · function

```
decay_t<Function> absl::c_for_each(C && c,Function && f)
```

AST · строки 199–203

```
200 Возвращает std::for_each(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Function>(f))
```

<a id="sym-2064685"></a>

## absl::c_find

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 210 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_find(C & c,T && value)
```

AST · строки 210–214

```
211 Возвращает std::find(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<T>(value))
```

<a id="sym-2064686"></a>

## absl::c_contains

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 221 · function

```
bool absl::c_contains(const Sequence & sequence,T && value)
```

AST · строки 221–224

```
222 Возвращает absl::c_find(sequence, std::forward<T>(value)) != container_algorithm_internal::c_end(sequence)
```

<a id="sym-2064687"></a>

## absl::c_find_if

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 231 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_find_if(C & c,Pred && pred)
```

AST · строки 231–235

```
232 Возвращает std::find_if(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2064688"></a>

## absl::c_find_if_not

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 242 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_find_if_not(C & c,Pred && pred)
```

AST · строки 242–247

```
244 Возвращает std::find_if_not(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2064689"></a>

## absl::c_find_end

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 254 · function

```
container_algorithm_internal::ContainerIter<Sequence1> absl::c_find_end(Sequence1 & sequence,Sequence2 & subsequence)
```

AST · строки 254–260

```
256 Возвращает std::find_end(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), container_algorithm_internal::c_begin(subsequence), container_algorithm_internal::c_end(subsequence))
```

<a id="sym-2064690"></a>

## absl::c_find_end

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 265 · function

```
container_algorithm_internal::ContainerIter<Sequence1> absl::c_find_end(Sequence1 & sequence,Sequence2 & subsequence,BinaryPredicate && pred)
```

AST · строки 265–272

```
267 Возвращает std::find_end(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), container_algorithm_internal::c_begin(subsequence), container_algorithm_internal::c_end(subsequence), std::forward<BinaryPredicate>(pred))
```

<a id="sym-2064691"></a>

## absl::c_find_first_of

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 280 · function

```
container_algorithm_internal::ContainerIter<C1> absl::c_find_first_of(C1 & container,C2 & options)
```

AST · строки 280–286

```
282 Возвращает std::find_first_of(container_algorithm_internal::c_begin(container), container_algorithm_internal::c_end(container), container_algorithm_internal::c_begin(options), container_algorithm_internal::c_end(options))
```

<a id="sym-2064692"></a>

## absl::c_find_first_of

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 291 · function

```
container_algorithm_internal::ContainerIter<C1> absl::c_find_first_of(C1 & container,C2 & options,BinaryPredicate && pred)
```

AST · строки 291–298

```
293 Возвращает std::find_first_of(container_algorithm_internal::c_begin(container), container_algorithm_internal::c_end(container), container_algorithm_internal::c_begin(options), container_algorithm_internal::c_end(options), std::forward<BinaryPredicate>(pred))
```

<a id="sym-2064693"></a>

## absl::c_adjacent_find

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 305 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_adjacent_find(Sequence & sequence)
```

AST · строки 305–309

```
307 Возвращает std::adjacent_find(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2064694"></a>

## absl::c_adjacent_find

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 314 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_adjacent_find(Sequence & sequence,BinaryPredicate && pred)
```

AST · строки 314–319

```
316 Возвращает std::adjacent_find(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<BinaryPredicate>(pred))
```

<a id="sym-2064695"></a>

## absl::c_count

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 326 · function

```
container_algorithm_internal::ContainerDifferenceType<const C> absl::c_count(const C & c,T && value)
```

AST · строки 326–331

```
328 Возвращает std::count(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<T>(value))
```

<a id="sym-2064696"></a>

## absl::c_count_if

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 338 · function

```
container_algorithm_internal::ContainerDifferenceType<const C> absl::c_count_if(const C & c,Pred && pred)
```

AST · строки 338–343

```
340 Возвращает std::count_if(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2064697"></a>

## absl::c_mismatch

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 351 · function

```
container_algorithm_internal::ContainerIterPairType<C1,C2> absl::c_mismatch(C1 & c1,C2 & c2)
```

AST · строки 351–357

```
353 Возвращает std::mismatch(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2))
```

<a id="sym-2064698"></a>

## absl::c_mismatch

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 363 · function

```
container_algorithm_internal::ContainerIterPairType<C1,C2> absl::c_mismatch(C1 & c1,C2 & c2,BinaryPredicate pred)
```

AST · строки 363–369

```
365 Возвращает std::mismatch(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), pred)
```

<a id="sym-2064699"></a>

## absl::c_equal

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 376 · function

```
bool absl::c_equal(const C1 & c1,const C2 & c2)
```

AST · строки 376–381

```
377 Возвращает std::equal(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2))
```

<a id="sym-2064700"></a>

## absl::c_equal

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 386 · function

```
bool absl::c_equal(const C1 & c1,const C2 & c2,BinaryPredicate && pred)
```

AST · строки 386–392

```
387 Возвращает std::equal(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), std::forward<BinaryPredicate>(pred))
```

<a id="sym-2064701"></a>

## absl::c_is_permutation

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 399 · function

```
bool absl::c_is_permutation(const C1 & c1,const C2 & c2)
```

AST · строки 399–404

```
400 Возвращает std::is_permutation(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2))
```

<a id="sym-2064702"></a>

## absl::c_is_permutation

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 409 · function

```
bool absl::c_is_permutation(const C1 & c1,const C2 & c2,BinaryPredicate && pred)
```

AST · строки 409–415

```
410 Возвращает std::is_permutation(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), std::forward<BinaryPredicate>(pred))
```

<a id="sym-2064703"></a>

## absl::c_search

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 422 · function

```
container_algorithm_internal::ContainerIter<Sequence1> absl::c_search(Sequence1 & sequence,Sequence2 & subsequence)
```

AST · строки 422–428

```
424 Возвращает std::search(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), container_algorithm_internal::c_begin(subsequence), container_algorithm_internal::c_end(subsequence))
```

<a id="sym-2064704"></a>

## absl::c_search

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 433 · function

```
container_algorithm_internal::ContainerIter<Sequence1> absl::c_search(Sequence1 & sequence,Sequence2 & subsequence,BinaryPredicate && pred)
```

AST · строки 433–440

```
435 Возвращает std::search(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), container_algorithm_internal::c_begin(subsequence), container_algorithm_internal::c_end(subsequence), std::forward<BinaryPredicate>(pred))
```

<a id="sym-2064705"></a>

## absl::c_contains_subrange

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 447 · function

```
bool absl::c_contains_subrange(Sequence1 & sequence,Sequence2 & subsequence)
```

AST · строки 447–450

```
448 Возвращает absl::c_search(sequence, subsequence) != container_algorithm_internal::c_end(sequence)
```

<a id="sym-2064706"></a>

## absl::c_contains_subrange

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 455 · function

```
bool absl::c_contains_subrange(Sequence1 & sequence,Sequence2 & subsequence,BinaryPredicate && pred)
```

AST · строки 455–460

```
457 Возвращает absl::c_search(sequence, subsequence, std::forward<BinaryPredicate>(pred)) != container_algorithm_internal::c_end(sequence)
```

<a id="sym-2064707"></a>

## absl::c_search_n

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 467 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_search_n(Sequence & sequence,Size count,T && value)
```

AST · строки 467–472

```
469 Возвращает std::search_n(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), count, std::forward<T>(value))
```

<a id="sym-2064708"></a>

## absl::c_search_n

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 478 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_search_n(Sequence & sequence,Size count,T && value,BinaryPredicate && pred)
```

AST · строки 478–484

```
480 Возвращает std::search_n(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), count, std::forward<T>(value), std::forward<BinaryPredicate>(pred))
```

<a id="sym-2064709"></a>

## absl::c_copy

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 495 · function

```
OutputIterator absl::c_copy(const InputSequence & input,OutputIterator output)
```

AST · строки 495–498

```
496 Возвращает std::copy(container_algorithm_internal::c_begin(input), container_algorithm_internal::c_end(input), output)
```

<a id="sym-2064710"></a>

## absl::c_copy_n

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 505 · function

```
OutputIterator absl::c_copy_n(const C & input,Size n,OutputIterator output)
```

AST · строки 505–507

```
506 Возвращает std::copy_n(container_algorithm_internal::c_begin(input), n, output)
```

<a id="sym-2064711"></a>

## absl::c_copy_if

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 514 · function

```
OutputIterator absl::c_copy_if(const InputSequence & input,OutputIterator output,Pred && pred)
```

AST · строки 514–519

```
516 Возвращает std::copy_if(container_algorithm_internal::c_begin(input), container_algorithm_internal::c_end(input), output, std::forward<Pred>(pred))
```

<a id="sym-2064712"></a>

## absl::c_copy_backward

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 526 · function

```
BidirectionalIterator absl::c_copy_backward(const C & src,BidirectionalIterator dest)
```

AST · строки 526–530

```
528 Возвращает std::copy_backward(container_algorithm_internal::c_begin(src), container_algorithm_internal::c_end(src), dest)
```

<a id="sym-2064713"></a>

## absl::c_move

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 537 · function

```
OutputIterator absl::c_move(C && src,OutputIterator dest)
```

AST · строки 537–540

```
538 Возвращает std::move(container_algorithm_internal::c_begin(src), container_algorithm_internal::c_end(src), dest)
```

<a id="sym-2064714"></a>

## absl::c_move_backward

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 547 · function

```
BidirectionalIterator absl::c_move_backward(C && src,BidirectionalIterator dest)
```

AST · строки 547–550

```
548 Возвращает std::move_backward(container_algorithm_internal::c_begin(src), container_algorithm_internal::c_end(src), dest)
```

<a id="sym-2064715"></a>

## absl::c_swap_ranges

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 558 · function

```
container_algorithm_internal::ContainerIter<C2> absl::c_swap_ranges(C1 & c1,C2 & c2)
```

AST · строки 558–569

```
559 Объявляет — auto first1 = container_algorithm_internal::c_begin(c1);
560 Объявляет — auto last1 = container_algorithm_internal::c_end(c1);
561 Объявляет — auto first2 = container_algorithm_internal::c_begin(c2);
562 Объявляет — auto last2 = container_algorithm_internal::c_end(c2);
564 Объявляет — using std::swap;
565 Цикл — for (; first1 != last1 && first2 != last2; ++first1, (void)++first2)
566   Вызывает swap(*first1, *first2)
568 Возвращает first2
```

<a id="sym-2064716"></a>

## absl::c_transform

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 578 · function

```
OutputIterator absl::c_transform(const InputSequence & input,OutputIterator output,UnaryOp && unary_op)
```

AST · строки 578–583

```
580 Возвращает std::transform(container_algorithm_internal::c_begin(input), container_algorithm_internal::c_end(input), output, std::forward<UnaryOp>(unary_op))
```

<a id="sym-2064717"></a>

## absl::c_transform

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 590 · function

```
OutputIterator absl::c_transform(const InputSequence1 & input1,const InputSequence2 & input2,OutputIterator output,BinaryOp && binary_op)
```

AST · строки 590–603

```
593 Объявляет — auto first1 = container_algorithm_internal::c_begin(input1);
594 Объявляет — auto last1 = container_algorithm_internal::c_end(input1);
595 Объявляет — auto first2 = container_algorithm_internal::c_begin(input2);
596 Объявляет — auto last2 = container_algorithm_internal::c_end(input2);
597 Цикл — for (; first1 != last1 && first2 != last2; ++first1, (void)++first2, ++output)
599   Записывает в *output значение binary_op(*first1, *first2)
602 Возвращает output
```

<a id="sym-2064718"></a>

## absl::c_replace

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 611 · function

```
void absl::c_replace(Sequence & sequence,const T & old_value,const T & new_value)
```

AST · строки 611–615

```
612 Вызывает std::replace(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), old_value, new_value)
```

<a id="sym-2064719"></a>

## absl::c_replace_if

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 623 · function

```
void absl::c_replace_if(C & c,Pred && pred,T && new_value)
```

AST · строки 623–627

```
624 Вызывает std::replace_if(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred), std::forward<T>(new_value))
```

<a id="sym-2064720"></a>

## absl::c_replace_copy

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 635 · function

```
OutputIterator absl::c_replace_copy(const C & c,OutputIterator result,T && old_value,T && new_value)
```

AST · строки 635–641

```
637 Возвращает std::replace_copy(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), result, std::forward<T>(old_value), std::forward<T>(new_value))
```

<a id="sym-2064721"></a>

## absl::c_replace_copy_if

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 649 · function

```
OutputIterator absl::c_replace_copy_if(const C & c,OutputIterator result,Pred && pred,const T & new_value)
```

AST · строки 649–654

```
651 Возвращает std::replace_copy_if(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), result, std::forward<Pred>(pred), new_value)
```

<a id="sym-2064722"></a>

## absl::c_fill

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 661 · function

```
void absl::c_fill(C & c,const T & value)
```

AST · строки 661–664

```
662 Вызывает std::fill(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), value)
```

<a id="sym-2064723"></a>

## absl::c_fill_n

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 671 · function

```
void absl::c_fill_n(C & c,Size n,const T & value)
```

AST · строки 671–673

```
672 Вызывает std::fill_n(container_algorithm_internal::c_begin(c), n, value)
```

<a id="sym-2064724"></a>

## absl::c_generate

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 680 · function

```
void absl::c_generate(C & c,Generator && gen)
```

AST · строки 680–684

```
681 Вызывает std::generate(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Generator>(gen))
```

<a id="sym-2064725"></a>

## absl::c_generate_n

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 692 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_generate_n(C & c,Size n,Generator && gen)
```

AST · строки 692–696

```
694 Возвращает std::generate_n(container_algorithm_internal::c_begin(c), n, std::forward<Generator>(gen))
```

<a id="sym-2064726"></a>

## absl::c_remove_copy

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 709 · function

```
OutputIterator absl::c_remove_copy(const C & c,OutputIterator result,const T & value)
```

AST · строки 709–714

```
711 Возвращает std::remove_copy(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), result, value)
```

<a id="sym-2064727"></a>

## absl::c_remove_copy_if

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 722 · function

```
OutputIterator absl::c_remove_copy_if(const C & c,OutputIterator result,Pred && pred)
```

AST · строки 722–727

```
724 Возвращает std::remove_copy_if(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), result, std::forward<Pred>(pred))
```

<a id="sym-2064728"></a>

## absl::c_unique_copy

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 735 · function

```
OutputIterator absl::c_unique_copy(const C & c,OutputIterator result)
```

AST · строки 735–738

```
736 Возвращает std::unique_copy(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), result)
```

<a id="sym-2064729"></a>

## absl::c_unique_copy

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 743 · function

```
OutputIterator absl::c_unique_copy(const C & c,OutputIterator result,BinaryPredicate && pred)
```

AST · строки 743–748

```
745 Возвращает std::unique_copy(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), result, std::forward<BinaryPredicate>(pred))
```

<a id="sym-2064730"></a>

## absl::c_reverse

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 755 · function

```
void absl::c_reverse(Sequence & sequence)
```

AST · строки 755–758

```
756 Вызывает std::reverse(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2064731"></a>

## absl::c_reverse_copy

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 765 · function

```
OutputIterator absl::c_reverse_copy(const C & sequence,OutputIterator result)
```

AST · строки 765–769

```
766 Возвращает std::reverse_copy(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), result)
```

<a id="sym-2064732"></a>

## absl::c_rotate

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 778 · function

```
Iterator absl::c_rotate(C & sequence,Iterator middle)
```

AST · строки 778–781

```
779 Возвращает absl::rotate(container_algorithm_internal::c_begin(sequence), middle, container_algorithm_internal::c_end(sequence))
```

<a id="sym-2064733"></a>

## absl::c_rotate_copy

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 789 · function

```
OutputIterator absl::c_rotate_copy(const C & sequence,container_algorithm_internal::ContainerIter<const C> middle,OutputIterator result)
```

AST · строки 789–796

```
793 Возвращает std::rotate_copy(container_algorithm_internal::c_begin(sequence), middle, container_algorithm_internal::c_end(sequence), result)
```

<a id="sym-2064734"></a>

## absl::c_shuffle

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 804 · function

```
void absl::c_shuffle(RandomAccessContainer & c,UniformRandomBitGenerator && gen)
```

AST · строки 804–808

```
805 Вызывает std::shuffle(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<UniformRandomBitGenerator>(gen))
```

<a id="sym-2064735"></a>

## absl::c_sample

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 817 · function

```
OutputIterator absl::c_sample(const C & c,OutputIterator result,Distance n,UniformRandomBitGenerator && gen)
```

AST · строки 817–838

```
819 Ветка препроцессора — #if defined(__cpp_lib_sample) && __cpp_lib_sample >= 201603L
820   Возвращает std::sample(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), result, n, std::forward<UniformRandomBitGenerator>(gen))
823   Ветка препроцессора — #else
825     Объявляет — auto first = container_algorithm_internal::c_begin(c);
826     Объявляет — Distance unsampled_elements = c_distance(c);
827     Записывает в n значение (std::min)(n, unsampled_elements)
828     Цикл — for (; n != 0; ++first)
829       Объявляет — Distance r = std::uniform_int_distribution<Distance>(0, --unsampled_elements)(gen);
831       Если (r < n)
832         Записывает в *result++ значение *first
833         Операция — --n
836     Возвращает result
```

<a id="sym-2064736"></a>

## absl::c_is_partitioned

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 850 · function

```
bool absl::c_is_partitioned(const C & c,Pred && pred)
```

AST · строки 850–854

```
851 Возвращает std::is_partitioned(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2064737"></a>

## absl::c_partition

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 863 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_partition(C & c,Pred && pred)
```

AST · строки 863–867

```
864 Возвращает std::partition(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2064738"></a>

## absl::c_stable_partition

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 877 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_stable_partition(C & c,Pred && pred)
```

AST · строки 877–882

```
879 Возвращает std::stable_partition(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2064739"></a>

## absl::c_partition_copy

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 892 · function

```
std::pair<OutputIterator1,OutputIterator2> absl::c_partition_copy(const C & c,OutputIterator1 out_true,OutputIterator2 out_false,Pred && pred)
```

AST · строки 892–898

```
895 Возвращает std::partition_copy(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), out_true, out_false, std::forward<Pred>(pred))
```

<a id="sym-2064740"></a>

## absl::c_partition_point

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 906 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_partition_point(C & c,Pred && pred)
```

AST · строки 906–911

```
908 Возвращает std::partition_point(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<Pred>(pred))
```

<a id="sym-2064741"></a>

## absl::c_sort

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 922 · function

```
void absl::c_sort(C & c)
```

AST · строки 922–925

```
923 Вызывает std::sort(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2064742"></a>

## absl::c_sort

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 930 · function

```
void absl::c_sort(C & c,LessThan && comp)
```

AST · строки 930–934

```
931 Вызывает std::sort(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2064743"></a>

## absl::c_stable_sort

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 942 · function

```
void absl::c_stable_sort(C & c)
```

AST · строки 942–945

```
943 Вызывает std::stable_sort(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2064744"></a>

## absl::c_stable_sort

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 950 · function

```
void absl::c_stable_sort(C & c,LessThan && comp)
```

AST · строки 950–954

```
951 Вызывает std::stable_sort(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2064745"></a>

## absl::c_is_sorted

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 961 · function

```
bool absl::c_is_sorted(const C & c)
```

AST · строки 961–964

```
962 Возвращает std::is_sorted(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2064746"></a>

## absl::c_is_sorted

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 969 · function

```
bool absl::c_is_sorted(const C & c,LessThan && comp)
```

AST · строки 969–973

```
970 Возвращает std::is_sorted(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2064747"></a>

## absl::c_partial_sort

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 981 · function

```
void absl::c_partial_sort(RandomAccessContainer & sequence,container_algorithm_internal::ContainerIter<RandomAccessContainer> middle)
```

AST · строки 981–986

```
984 Вызывает std::partial_sort(container_algorithm_internal::c_begin(sequence), middle, container_algorithm_internal::c_end(sequence))
```

<a id="sym-2064748"></a>

## absl::c_partial_sort

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 991 · function

```
void absl::c_partial_sort(RandomAccessContainer & sequence,container_algorithm_internal::ContainerIter<RandomAccessContainer> middle,LessThan && comp)
```

AST · строки 991–998

```
995 Вызывает std::partial_sort(container_algorithm_internal::c_begin(sequence), middle, container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2064749"></a>

## absl::c_partial_sort_copy

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1009 · function

```
container_algorithm_internal::ContainerIter<RandomAccessContainer> absl::c_partial_sort_copy(const C & sequence,RandomAccessContainer & result)
```

AST · строки 1009–1014

```
1010 Возвращает std::partial_sort_copy(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), container_algorithm_internal::c_begin(result), container_algorithm_internal::c_end(result))
```

<a id="sym-2064750"></a>

## absl::c_partial_sort_copy

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1020 · function

```
container_algorithm_internal::ContainerIter<RandomAccessContainer> absl::c_partial_sort_copy(const C & sequence,RandomAccessContainer & result,LessThan && comp)
```

AST · строки 1020–1027

```
1022 Возвращает std::partial_sort_copy(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), container_algorithm_internal::c_begin(result), container_algorithm_internal::c_end(result), std::forward<LessThan>(comp))
```

<a id="sym-2064751"></a>

## absl::c_is_sorted_until

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1035 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_is_sorted_until(C & c)
```

AST · строки 1035–1038

```
1036 Возвращает std::is_sorted_until(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2064752"></a>

## absl::c_is_sorted_until

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1043 · function

```
container_algorithm_internal::ContainerIter<C> absl::c_is_sorted_until(C & c,LessThan && comp)
```

AST · строки 1043–1048

```
1045 Возвращает std::is_sorted_until(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2064753"></a>

## absl::c_nth_element

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1058 · function

```
void absl::c_nth_element(RandomAccessContainer & sequence,container_algorithm_internal::ContainerIter<RandomAccessContainer> nth)
```

AST · строки 1058–1063

```
1061 Вызывает std::nth_element(container_algorithm_internal::c_begin(sequence), nth, container_algorithm_internal::c_end(sequence))
```

<a id="sym-2064754"></a>

## absl::c_nth_element

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1068 · function

```
void absl::c_nth_element(RandomAccessContainer & sequence,container_algorithm_internal::ContainerIter<RandomAccessContainer> nth,LessThan && comp)
```

AST · строки 1068–1075

```
1072 Вызывает std::nth_element(container_algorithm_internal::c_begin(sequence), nth, container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2064755"></a>

## absl::c_lower_bound

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1087 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_lower_bound(Sequence & sequence,const T & value)
```

AST · строки 1087–1091

```
1089 Возвращает std::lower_bound(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), value)
```

<a id="sym-2064756"></a>

## absl::c_lower_bound

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1096 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_lower_bound(Sequence & sequence,const T & value,LessThan && comp)
```

AST · строки 1096–1101

```
1098 Возвращает std::lower_bound(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), value, std::forward<LessThan>(comp))
```

<a id="sym-2064757"></a>

## absl::c_upper_bound

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1109 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_upper_bound(Sequence & sequence,const T & value)
```

AST · строки 1109–1113

```
1111 Возвращает std::upper_bound(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), value)
```

<a id="sym-2064758"></a>

## absl::c_upper_bound

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1118 · function

```
container_algorithm_internal::ContainerIter<Sequence> absl::c_upper_bound(Sequence & sequence,const T & value,LessThan && comp)
```

AST · строки 1118–1123

```
1120 Возвращает std::upper_bound(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), value, std::forward<LessThan>(comp))
```

<a id="sym-2064759"></a>

## absl::c_equal_range

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1132 · function

```
container_algorithm_internal::ContainerIterPairType<Sequence,Sequence> absl::c_equal_range(Sequence & sequence,const T & value)
```

AST · строки 1132–1135

```
1133 Возвращает std::equal_range(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), value)
```

<a id="sym-2064760"></a>

## absl::c_equal_range

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1141 · function

```
container_algorithm_internal::ContainerIterPairType<Sequence,Sequence> absl::c_equal_range(Sequence & sequence,const T & value,LessThan && comp)
```

AST · строки 1141–1145

```
1142 Возвращает std::equal_range(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), value, std::forward<LessThan>(comp))
```

<a id="sym-2064761"></a>

## absl::c_binary_search

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1153 · function

```
bool absl::c_binary_search(const Sequence & sequence,const T & value)
```

AST · строки 1153–1157

```
1154 Возвращает std::binary_search(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), value)
```

<a id="sym-2064762"></a>

## absl::c_binary_search

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1162 · function

```
bool absl::c_binary_search(const Sequence & sequence,const T & value,LessThan && comp)
```

AST · строки 1162–1167

```
1164 Возвращает std::binary_search(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), value, std::forward<LessThan>(comp))
```

<a id="sym-2064763"></a>

## absl::c_merge

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1178 · function

```
OutputIterator absl::c_merge(const C1 & c1,const C2 & c2,OutputIterator result)
```

AST · строки 1178–1183

```
1179 Возвращает std::merge(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), result)
```

<a id="sym-2064764"></a>

## absl::c_merge

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1188 · function

```
OutputIterator absl::c_merge(const C1 & c1,const C2 & c2,OutputIterator result,LessThan && comp)
```

AST · строки 1188–1195

```
1190 Возвращает std::merge(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), result, std::forward<LessThan>(comp))
```

<a id="sym-2064765"></a>

## absl::c_inplace_merge

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1202 · function

```
void absl::c_inplace_merge(C & c,container_algorithm_internal::ContainerIter<C> middle)
```

AST · строки 1202–1206

```
1204 Вызывает std::inplace_merge(container_algorithm_internal::c_begin(c), middle, container_algorithm_internal::c_end(c))
```

<a id="sym-2064766"></a>

## absl::c_inplace_merge

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1211 · function

```
void absl::c_inplace_merge(C & c,container_algorithm_internal::ContainerIter<C> middle,LessThan && comp)
```

AST · строки 1211–1217

```
1214 Вызывает std::inplace_merge(container_algorithm_internal::c_begin(c), middle, container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2064767"></a>

## absl::c_includes

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1225 · function

```
bool absl::c_includes(const C1 & c1,const C2 & c2)
```

AST · строки 1225–1230

```
1226 Возвращает std::includes(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2))
```

<a id="sym-2064768"></a>

## absl::c_includes

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1235 · function

```
bool absl::c_includes(const C1 & c1,const C2 & c2,LessThan && comp)
```

AST · строки 1235–1241

```
1236 Возвращает std::includes(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), std::forward<LessThan>(comp))
```

<a id="sym-2064769"></a>

## absl::c_set_union

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1255 · function

```
OutputIterator absl::c_set_union(const C1 & c1,const C2 & c2,OutputIterator output)
```

AST · строки 1255–1260

```
1256 Возвращает std::set_union(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output)
```

<a id="sym-2064770"></a>

## absl::c_set_union

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1271 · function

```
OutputIterator absl::c_set_union(const C1 & c1,const C2 & c2,OutputIterator output,LessThan && comp)
```

AST · строки 1271–1278

```
1273 Возвращает std::set_union(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output, std::forward<LessThan>(comp))
```

<a id="sym-2064771"></a>

## absl::c_set_intersection

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1291 · function

```
OutputIterator absl::c_set_intersection(const C1 & c1,const C2 & c2,OutputIterator output)
```

AST · строки 1291–1302

```
1296 Вызывает assert(absl::c_is_sorted(c1))
1297 Вызывает assert(absl::c_is_sorted(c2))
1298 Возвращает std::set_intersection(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output)
```

<a id="sym-2064772"></a>

## absl::c_set_intersection

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1313 · function

```
OutputIterator absl::c_set_intersection(const C1 & c1,const C2 & c2,OutputIterator output,LessThan && comp)
```

AST · строки 1313–1325

```
1318 Вызывает assert(absl::c_is_sorted(c1, comp))
1319 Вызывает assert(absl::c_is_sorted(c2, comp))
1320 Возвращает std::set_intersection(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output, std::forward<LessThan>(comp))
```

<a id="sym-2064773"></a>

## absl::c_set_difference

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1339 · function

```
OutputIterator absl::c_set_difference(const C1 & c1,const C2 & c2,OutputIterator output)
```

AST · строки 1339–1345

```
1341 Возвращает std::set_difference(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output)
```

<a id="sym-2064774"></a>

## absl::c_set_difference

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1356 · function

```
OutputIterator absl::c_set_difference(const C1 & c1,const C2 & c2,OutputIterator output,LessThan && comp)
```

AST · строки 1356–1363

```
1358 Возвращает std::set_difference(container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output, std::forward<LessThan>(comp))
```

<a id="sym-2064775"></a>

## absl::c_set_symmetric_difference

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1377 · function

```
OutputIterator absl::c_set_symmetric_difference(const C1 & c1,const C2 & c2,OutputIterator output)
```

AST · строки 1377–1384

```
1379 Возвращает std::set_symmetric_difference( container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output)
```

<a id="sym-2064776"></a>

## absl::c_set_symmetric_difference

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1395 · function

```
OutputIterator absl::c_set_symmetric_difference(const C1 & c1,const C2 & c2,OutputIterator output,LessThan && comp)
```

AST · строки 1395–1404

```
1398 Возвращает std::set_symmetric_difference( container_algorithm_internal::c_begin(c1), container_algorithm_internal::c_end(c1), container_algorithm_internal::c_begin(c2), container_algorithm_internal::c_end(c2), output, std::forward<LessThan>(comp))
```

<a id="sym-2064777"></a>

## absl::c_push_heap

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1415 · function

```
void absl::c_push_heap(RandomAccessContainer & sequence)
```

AST · строки 1415–1418

```
1416 Вызывает std::push_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2064778"></a>

## absl::c_push_heap

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1423 · function

```
void absl::c_push_heap(RandomAccessContainer & sequence,LessThan && comp)
```

AST · строки 1423–1427

```
1424 Вызывает std::push_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2064779"></a>

## absl::c_pop_heap

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1434 · function

```
void absl::c_pop_heap(RandomAccessContainer & sequence)
```

AST · строки 1434–1437

```
1435 Вызывает std::pop_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2064780"></a>

## absl::c_pop_heap

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1442 · function

```
void absl::c_pop_heap(RandomAccessContainer & sequence,LessThan && comp)
```

AST · строки 1442–1446

```
1443 Вызывает std::pop_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2064781"></a>

## absl::c_make_heap

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1453 · function

```
void absl::c_make_heap(RandomAccessContainer & sequence)
```

AST · строки 1453–1456

```
1454 Вызывает std::make_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2064782"></a>

## absl::c_make_heap

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1461 · function

```
void absl::c_make_heap(RandomAccessContainer & sequence,LessThan && comp)
```

AST · строки 1461–1465

```
1462 Вызывает std::make_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2064783"></a>

## absl::c_sort_heap

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1472 · function

```
void absl::c_sort_heap(RandomAccessContainer & sequence)
```

AST · строки 1472–1475

```
1473 Вызывает std::sort_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2064784"></a>

## absl::c_sort_heap

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1480 · function

```
void absl::c_sort_heap(RandomAccessContainer & sequence,LessThan && comp)
```

AST · строки 1480–1484

```
1481 Вызывает std::sort_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2064785"></a>

## absl::c_is_heap

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1491 · function

```
bool absl::c_is_heap(const RandomAccessContainer & sequence)
```

AST · строки 1491–1494

```
1492 Возвращает std::is_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2064786"></a>

## absl::c_is_heap

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1499 · function

```
bool absl::c_is_heap(const RandomAccessContainer & sequence,LessThan && comp)
```

AST · строки 1499–1503

```
1500 Возвращает std::is_heap(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2064787"></a>

## absl::c_is_heap_until

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1511 · function

```
container_algorithm_internal::ContainerIter<RandomAccessContainer> absl::c_is_heap_until(RandomAccessContainer & sequence)
```

AST · строки 1511–1514

```
1512 Возвращает std::is_heap_until(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2064788"></a>

## absl::c_is_heap_until

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1520 · function

```
container_algorithm_internal::ContainerIter<RandomAccessContainer> absl::c_is_heap_until(RandomAccessContainer & sequence,LessThan && comp)
```

AST · строки 1520–1524

```
1521 Возвращает std::is_heap_until(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2064789"></a>

## absl::c_min_element

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1538 · function

```
ABSL_INTERNAL_CONSTEXPR_SINCE_CXX17 container_algorithm_internal::ContainerIter<Sequence> absl::c_min_element(Sequence & sequence)
```

AST · строки 1538–1541

```
1539 Возвращает std::min_element(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2064790"></a>

## absl::c_min_element

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1548 · function

```
ABSL_INTERNAL_CONSTEXPR_SINCE_CXX17 container_algorithm_internal::ContainerIter<Sequence> absl::c_min_element(Sequence & sequence,LessThan && comp)
```

AST · строки 1548–1552

```
1549 Возвращает std::min_element(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2064791"></a>

## absl::c_max_element

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1562 · function

```
ABSL_INTERNAL_CONSTEXPR_SINCE_CXX17 container_algorithm_internal::ContainerIter<Sequence> absl::c_max_element(Sequence & sequence)
```

AST · строки 1562–1565

```
1563 Возвращает std::max_element(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence))
```

<a id="sym-2064792"></a>

## absl::c_max_element

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1572 · function

```
ABSL_INTERNAL_CONSTEXPR_SINCE_CXX17 container_algorithm_internal::ContainerIter<Sequence> absl::c_max_element(Sequence & sequence,LessThan && comp)
```

AST · строки 1572–1576

```
1573 Возвращает std::max_element(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<LessThan>(comp))
```

<a id="sym-2064793"></a>

## absl::c_minmax_element

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1587 · function

```
ABSL_INTERNAL_CONSTEXPR_SINCE_CXX17 container_algorithm_internal::ContainerIterPairType<C,C> absl::c_minmax_element(C & c)
```

AST · строки 1587–1590

```
1588 Возвращает std::minmax_element(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2064794"></a>

## absl::c_minmax_element

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1597 · function

```
ABSL_INTERNAL_CONSTEXPR_SINCE_CXX17 container_algorithm_internal::ContainerIterPairType<C,C> absl::c_minmax_element(C & c,LessThan && comp)
```

AST · строки 1597–1601

```
1598 Возвращает std::minmax_element(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2064795"></a>

## absl::c_lexicographical_compare

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1615 · function

```
bool absl::c_lexicographical_compare(const Sequence1 & sequence1,const Sequence2 & sequence2)
```

AST · строки 1615–1622

```
1617 Возвращает std::lexicographical_compare( container_algorithm_internal::c_begin(sequence1), container_algorithm_internal::c_end(sequence1), container_algorithm_internal::c_begin(sequence2), container_algorithm_internal::c_end(sequence2))
```

<a id="sym-2064796"></a>

## absl::c_lexicographical_compare

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1627 · function

```
bool absl::c_lexicographical_compare(const Sequence1 & sequence1,const Sequence2 & sequence2,LessThan && comp)
```

AST · строки 1627–1635

```
1629 Возвращает std::lexicographical_compare( container_algorithm_internal::c_begin(sequence1), container_algorithm_internal::c_end(sequence1), container_algorithm_internal::c_begin(sequence2), container_algorithm_internal::c_end(sequence2), std::forward<LessThan>(comp))
```

<a id="sym-2064797"></a>

## absl::c_next_permutation

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1643 · function

```
bool absl::c_next_permutation(C & c)
```

AST · строки 1643–1646

```
1644 Возвращает std::next_permutation(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2064798"></a>

## absl::c_next_permutation

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1651 · function

```
bool absl::c_next_permutation(C & c,LessThan && comp)
```

AST · строки 1651–1655

```
1652 Возвращает std::next_permutation(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2064799"></a>

## absl::c_prev_permutation

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1663 · function

```
bool absl::c_prev_permutation(C & c)
```

AST · строки 1663–1666

```
1664 Возвращает std::prev_permutation(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c))
```

<a id="sym-2064800"></a>

## absl::c_prev_permutation

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1671 · function

```
bool absl::c_prev_permutation(C & c,LessThan && comp)
```

AST · строки 1671–1675

```
1672 Возвращает std::prev_permutation(container_algorithm_internal::c_begin(c), container_algorithm_internal::c_end(c), std::forward<LessThan>(comp))
```

<a id="sym-2064801"></a>

## absl::c_iota

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1687 · function

```
void absl::c_iota(Sequence & sequence,const T & value)
```

AST · строки 1687–1690

```
1688 Вызывает std::iota(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), value)
```

<a id="sym-2064802"></a>

## absl::c_accumulate

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1702 · function

```
decay_t<T> absl::c_accumulate(const Sequence & sequence,T && init)
```

AST · строки 1702–1706

```
1703 Возвращает std::accumulate(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<T>(init))
```

<a id="sym-2064803"></a>

## absl::c_accumulate

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1711 · function

```
decay_t<T> absl::c_accumulate(const Sequence & sequence,T && init,BinaryOp && binary_op)
```

AST · строки 1711–1717

```
1713 Возвращает std::accumulate(container_algorithm_internal::c_begin(sequence), container_algorithm_internal::c_end(sequence), std::forward<T>(init), std::forward<BinaryOp>(binary_op))
```

<a id="sym-2064804"></a>

## absl::c_inner_product

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1728 · function

```
decay_t<T> absl::c_inner_product(const Sequence1 & factors1,const Sequence2 & factors2,T && sum)
```

AST · строки 1728–1734

```
1730 Возвращает std::inner_product(container_algorithm_internal::c_begin(factors1), container_algorithm_internal::c_end(factors1), container_algorithm_internal::c_begin(factors2), std::forward<T>(sum))
```

<a id="sym-2064805"></a>

## absl::c_inner_product

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1741 · function

```
decay_t<T> absl::c_inner_product(const Sequence1 & factors1,const Sequence2 & factors2,T && sum,BinaryOp1 && op1,BinaryOp2 && op2)
```

AST · строки 1741–1748

```
1743 Возвращает std::inner_product(container_algorithm_internal::c_begin(factors1), container_algorithm_internal::c_end(factors1), container_algorithm_internal::c_begin(factors2), std::forward<T>(sum), std::forward<BinaryOp1>(op1), std::forward<BinaryOp2>(op2))
```

<a id="sym-2064806"></a>

## absl::c_adjacent_difference

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1756 · function

```
OutputIt absl::c_adjacent_difference(const InputSequence & input,OutputIt output_first)
```

AST · строки 1756–1761

```
1758 Возвращает std::adjacent_difference(container_algorithm_internal::c_begin(input), container_algorithm_internal::c_end(input), output_first)
```

<a id="sym-2064807"></a>

## absl::c_adjacent_difference

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1766 · function

```
OutputIt absl::c_adjacent_difference(const InputSequence & input,OutputIt output_first,BinaryOp && op)
```

AST · строки 1766–1771

```
1768 Возвращает std::adjacent_difference(container_algorithm_internal::c_begin(input), container_algorithm_internal::c_end(input), output_first, std::forward<BinaryOp>(op))
```

<a id="sym-2064808"></a>

## absl::c_partial_sum

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1780 · function

```
OutputIt absl::c_partial_sum(const InputSequence & input,OutputIt output_first)
```

AST · строки 1780–1784

```
1781 Возвращает std::partial_sum(container_algorithm_internal::c_begin(input), container_algorithm_internal::c_end(input), output_first)
```

<a id="sym-2064809"></a>

## absl::c_partial_sum

Source/ThirdParty/abseil/20240722.0/include/absl/algorithm/container.h, строка 1789 · function

```
OutputIt absl::c_partial_sum(const InputSequence & input,OutputIt output_first,BinaryOp && op)
```

AST · строки 1789–1794

```
1791 Возвращает std::partial_sum(container_algorithm_internal::c_begin(input), container_algorithm_internal::c_end(input), output_first, std::forward<BinaryOp>(op))
```

<a id="sym-2064810"></a>

## absl::base_internal::ControlWord

Source/ThirdParty/abseil/20240722.0/include/absl/base/call_once.h, строка 50 · prototype

```
absl::Nonnull<std::atomic<uint32_t> * > absl::base_internal::ControlWord(absl::Nonnull<absl::once_flag * > flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064811"></a>

## absl::call_once

Source/ThirdParty/abseil/20240722.0/include/absl/base/call_once.h, строка 79 · prototype

```
void absl::call_once(absl::once_flag & flag,Callable && fn,Args &&...args)
```

[Разбор связанной реализации](symbols-2065.md#sym-2064821)

Комментарий исходника

```
call_once()

For all invocations using a given `once_flag`, invokes a given `fn` exactly
once across all threads. The first call to `call_once()` with a particular
`once_flag` argument (that does not throw an exception) will run the
specified function with the provided `args`; other calls with the same
`once_flag` argument will not run the function, but will wait
for the provided function to finish running (if it is still running).

This mechanism provides a safe, simple, and fast mechanism for one-time
initialization in a multi-threaded process.

Example:

class MyInitClass {
public:
...
mutable absl::once_flag once_;

MyInitClass* init() const {
absl::call_once(once_, &MyInitClass::Init, this);
return ptr_;
}
```

<a id="sym-2064812"></a>

## absl::once_flag::once_flag

Source/ThirdParty/abseil/20240722.0/include/absl/base/call_once.h, строка 89 · function

```
absl::once_flag::once_flag()
```

AST · строки 89–89

```
89 Инициализирует — : control_(0)
89 Пустое тело функции.
```

<a id="sym-2064813"></a>

## absl::once_flag::once_flag

Source/ThirdParty/abseil/20240722.0/include/absl/base/call_once.h, строка 90 · prototype

```
absl::once_flag::once_flag(const once_flag &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2064814"></a>

## absl::once_flag::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/base/call_once.h, строка 91 · prototype

```
once_flag & absl::once_flag::operator =(const once_flag &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2064815"></a>

## absl::base_internal::LowLevelCallOnce

Source/ThirdParty/abseil/20240722.0/include/absl/base/call_once.h, строка 109 · prototype

```
void absl::base_internal::LowLevelCallOnce(absl::Nonnull<absl::once_flag * > flag,Callable && fn,Args &&...args)
```

[Разбор связанной реализации](symbols-2065.md#sym-2064820)

Комментарий исходника

```
Like call_once, but uses KERNEL_ONLY scheduling. Intended to be used to
initialize entities used by the scheduler implementation.
```

<a id="sym-2064816"></a>

## absl::base_internal::SchedulingHelper::SchedulingHelper

Source/ThirdParty/abseil/20240722.0/include/absl/base/call_once.h, строка 116 · function

```
absl::base_internal::SchedulingHelper::SchedulingHelper(base_internal::SchedulingMode mode)
```

AST · строки 116–120

```
116 Инициализирует — : mode_(mode)
117 Если (mode_ == base_internal::SCHEDULE_KERNEL_ONLY)
118   Записывает в guard_result_ значение base_internal::SchedulingGuard::DisableRescheduling()
```

<a id="sym-2064817"></a>

## absl::base_internal::SchedulingHelper::~SchedulingHelper

Source/ThirdParty/abseil/20240722.0/include/absl/base/call_once.h, строка 122 · function

```
absl::base_internal::SchedulingHelper::~SchedulingHelper()
```

AST · строки 122–126

```
123 Если (mode_ == base_internal::SCHEDULE_KERNEL_ONLY)
124   Вызывает base_internal::SchedulingGuard::EnableRescheduling(guard_result_)
```

<a id="sym-2064818"></a>

## absl::base_internal::CallOnceImpl

Source/ThirdParty/abseil/20240722.0/include/absl/base/call_once.h, строка 150 · function

```
ABSL_ATTRIBUTE_NOINLINE void absl::base_internal::CallOnceImpl(absl::Nonnull<std::atomic<uint32_t> * > control,base_internal::SchedulingMode scheduling_mode,Callable && fn,Args &&...args)
```

AST · строки 150–190

```
154 Ветка препроцессора — #ifndef NDEBUG
156   Объявляет — uint32_t old_control = control->load(std::memory_order_relaxed);
157   Если (old_control != kOnceInit && old_control != kOnceRunning && old_control != kOnceWaiter && old_control != kOnceDone)
161     Вызывает ABSL_RAW_LOG(FATAL, "Unexpected value for control word: 0x%lx", static_cast<unsigned long>(old_control))
166 Объявляет — static const base_internal::SpinLockWaitTransition trans[] = { {kOnceInit, kOnceRunning, true}, {kOnceRunning, kOnceWaiter, false}, {kOnceDone, kOnceDone, true}};
172 Объявляет — base_internal::SchedulingHelper maybe_disable_scheduling(scheduling_mode);
177 Объявляет — uint32_t old_control = kOnceInit;
178 Если (control->compare_exchange_strong(old_control, kOnceRunning, std::memory_order_relaxed) || base_internal::SpinLockWait(control, ABSL_ARRAYSIZE(trans), trans, scheduling_mode) == kOnceInit)
182   Вызывает base_internal::invoke(std::forward<Callable>(fn), std::forward<Args>(args)...)
184   Записывает в old_control значение control->exchange(base_internal::kOnceDone, std::memory_order_release)
186   Если (old_control == base_internal::kOnceWaiter)
187     Вызывает base_internal::SpinLockWake(control, true)
```

<a id="sym-2064819"></a>

## absl::base_internal::ControlWord

Source/ThirdParty/abseil/20240722.0/include/absl/base/call_once.h, строка 192 · function

```
absl::Nonnull<std::atomic<uint32_t> * > absl::base_internal::ControlWord(absl::Nonnull<once_flag * > flag)
```

Применяет унарный оператор & к flag->control_ и возвращает результат.

AST · строки 192–195

```
194 Возвращает &flag->control_
```

<a id="sym-2064820"></a>

## absl::base_internal::LowLevelCallOnce

Source/ThirdParty/abseil/20240722.0/include/absl/base/call_once.h, строка 198 · function

```
void absl::base_internal::LowLevelCallOnce(absl::Nonnull<absl::once_flag * > flag,Callable && fn,Args &&...args)
```

AST · строки 198–207

```
200 Объявляет — std::atomic<uint32_t>* once = base_internal::ControlWord(flag);
201 Объявляет — uint32_t s = once->load(std::memory_order_acquire);
202 Если (ABSL_PREDICT_FALSE(s != base_internal::kOnceDone))
203   Вызывает base_internal::CallOnceImpl(once, base_internal::SCHEDULE_KERNEL_ONLY, std::forward<Callable>(fn), std::forward<Args>(args)...)
```

<a id="sym-2064821"></a>

## absl::call_once

Source/ThirdParty/abseil/20240722.0/include/absl/base/call_once.h, строка 212 · function

```
void absl::call_once(absl::once_flag & flag,Callable && fn,Args &&...args)
```

AST · строки 212–220

```
213 Объявляет — std::atomic<uint32_t>* once = base_internal::ControlWord(&flag);
214 Объявляет — uint32_t s = once->load(std::memory_order_acquire);
215 Если (ABSL_PREDICT_FALSE(s != base_internal::kOnceDone))
216   Вызывает base_internal::CallOnceImpl( once, base_internal::SCHEDULE_COOPERATIVE_AND_KERNEL, std::forward<Callable>(fn), std::forward<Args>(args)...)
```

<a id="sym-2064822"></a>

## absl::implicit_cast

Source/ThirdParty/abseil/20240722.0/include/absl/base/casts.h, строка 93 · function

```
ABSL_NAMESPACE_BEGIN To absl::implicit_cast(typename absl::internal::type_identity_t<To> to)
```

AST · строки 93–95

```
94 Возвращает to
```

<a id="sym-2064823"></a>

## absl::bit_cast

Source/ThirdParty/abseil/20240722.0/include/absl/base/casts.h, строка 163 · function

```
Dest absl::bit_cast(const Source & source)
```

Возвращает результат __builtin_bit_cast с аргументами Dest, source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–165

```
164 Возвращает __builtin_bit_cast(Dest, source)
```

<a id="sym-2064824"></a>

## AnnotateRWLockCreate

Source/ThirdParty/abseil/20240722.0/include/absl/base/dynamic_annotations.h, строка 206 · prototype

```
ABSL_INTERNAL_BEGIN_EXTERN_C void AnnotateRWLockCreate(const char * file,int line,const volatile void * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064825"></a>

## AnnotateRWLockCreateStatic

Source/ThirdParty/abseil/20240722.0/include/absl/base/dynamic_annotations.h, строка 208 · prototype

```
void AnnotateRWLockCreateStatic(const char * file,int line,const volatile void * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064826"></a>

## AnnotateRWLockDestroy

Source/ThirdParty/abseil/20240722.0/include/absl/base/dynamic_annotations.h, строка 210 · prototype

```
void AnnotateRWLockDestroy(const char * file,int line,const volatile void * lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064827"></a>

## AnnotateRWLockAcquired

Source/ThirdParty/abseil/20240722.0/include/absl/base/dynamic_annotations.h, строка 212 · prototype

```
void AnnotateRWLockAcquired(const char * file,int line,const volatile void * lock,long is_w)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064828"></a>

## AnnotateRWLockReleased

Source/ThirdParty/abseil/20240722.0/include/absl/base/dynamic_annotations.h, строка 214 · prototype

```
void AnnotateRWLockReleased(const char * file,int line,const volatile void * lock,long is_w)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064829"></a>

## AnnotateBenignRace

Source/ThirdParty/abseil/20240722.0/include/absl/base/dynamic_annotations.h, строка 216 · prototype

```
void AnnotateBenignRace(const char * file,int line,const volatile void * address,const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064830"></a>

## AnnotateBenignRaceSized

Source/ThirdParty/abseil/20240722.0/include/absl/base/dynamic_annotations.h, строка 218 · prototype

```
void AnnotateBenignRaceSized(const char * file,int line,const volatile void * address,size_t size,const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064831"></a>

## AnnotateThreadName

Source/ThirdParty/abseil/20240722.0/include/absl/base/dynamic_annotations.h, строка 221 · prototype

```
void AnnotateThreadName(const char * file,int line,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064832"></a>

## AnnotateEnableRaceDetection

Source/ThirdParty/abseil/20240722.0/include/absl/base/dynamic_annotations.h, строка 222 · prototype

```
void AnnotateEnableRaceDetection(const char * file,int line,int enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064833"></a>

## AnnotateIgnoreReadsBegin

Source/ThirdParty/abseil/20240722.0/include/absl/base/dynamic_annotations.h, строка 301 · prototype

```
ABSL_INTERNAL_END_EXTERN_C ABSL_INTERNAL_BEGIN_EXTERN_C void AnnotateIgnoreReadsBegin(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064834"></a>

## AnnotateIgnoreReadsEnd

Source/ThirdParty/abseil/20240722.0/include/absl/base/dynamic_annotations.h, строка 303 · prototype

```
void AnnotateIgnoreReadsEnd(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064835"></a>

## AnnotateIgnoreWritesBegin

Source/ThirdParty/abseil/20240722.0/include/absl/base/dynamic_annotations.h, строка 357 · prototype

```
ABSL_INTERNAL_END_EXTERN_C ABSL_INTERNAL_BEGIN_EXTERN_C void AnnotateIgnoreWritesBegin(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064836"></a>

## AnnotateIgnoreWritesEnd

Source/ThirdParty/abseil/20240722.0/include/absl/base/dynamic_annotations.h, строка 358 · prototype

```
void AnnotateIgnoreWritesEnd(const char * file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064837"></a>

## absl::base_internal::AnnotateUnprotectedRead

Source/ThirdParty/abseil/20240722.0/include/absl/base/dynamic_annotations.h, строка 405 · function

```
T absl::base_internal::AnnotateUnprotectedRead(const volatile T & x)
```

AST · строки 405–410

```
406 Вызывает ABSL_ANNOTATE_IGNORE_READS_BEGIN()
407 Объявляет — T res = x;
408 Вызывает ABSL_ANNOTATE_IGNORE_READS_END()
409 Возвращает res
```

<a id="sym-2064838"></a>

## absl::HwasanTagPointer

Source/ThirdParty/abseil/20240722.0/include/absl/base/dynamic_annotations.h, строка 456 · function

```
T * absl::HwasanTagPointer(T * ptr,uintptr_t tag)
```

AST · строки 456–458

```
457 Возвращает reinterpret_cast<T*>(__hwasan_tag_pointer(ptr, tag))
```

<a id="sym-2064839"></a>

## absl::base_internal::AtomicHook::AtomicHook

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/atomic_hook.h, строка 78 · function

```
absl::base_internal::AtomicHook::AtomicHook()
```

AST · строки 78–78

```
78 Инициализирует — : AtomicHook(DummyFunction)
78 Пустое тело функции.
```

<a id="sym-2064840"></a>

## absl::base_internal::AtomicHook::AtomicHook

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/atomic_hook.h, строка 83 · function

```
absl::base_internal::AtomicHook::AtomicHook(FnPtr default_fn)
```

AST · строки 83–84

```
84 Инициализирует — : hook_(default_fn), default_fn_(default_fn)
84 Пустое тело функции.
```

<a id="sym-2064841"></a>

## absl::base_internal::AtomicHook::AtomicHook

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/atomic_hook.h, строка 86 · function

```
absl::base_internal::AtomicHook::AtomicHook(FnPtr default_fn)
```

AST · строки 86–87

```
87 Инициализирует — : hook_(kUninitialized), default_fn_(default_fn)
87 Пустое тело функции.
```

<a id="sym-2064842"></a>

## absl::base_internal::AtomicHook::AtomicHook

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/atomic_hook.h, строка 95 · function

```
absl::base_internal::AtomicHook::AtomicHook(FnPtr default_fn)
```

AST · строки 95–98

```
96 Инициализирует — : /* hook_(deliberately omitted), */ default_fn_(default_fn)
97 Операция — static_assert(kUninitialized == 0, "here we rely on zero-initialization");
```

<a id="sym-2064843"></a>

## absl::base_internal::AtomicHook::Store

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/atomic_hook.h, строка 107 · function

```
void absl::base_internal::AtomicHook::Store(FnPtr fn)
```

AST · строки 107–111

```
108 Объявляет — bool success = DoStore(fn);
109 Вызывает static_cast<void>(success)
110 Вызывает assert(success)
```

<a id="sym-2064844"></a>

## absl::base_internal::AtomicHook::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/atomic_hook.h, строка 116 · function

```
ReturnType absl::base_internal::AtomicHook::operator ()(CallArgs &&...args) const
```

AST · строки 116–118

```
117 Возвращает DoLoad()(std::forward<CallArgs>(args)...)
```

<a id="sym-2064845"></a>

## absl::base_internal::AtomicHook::Load

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/atomic_hook.h, строка 129 · function

```
FnPtr absl::base_internal::AtomicHook::Load() const
```

AST · строки 129–132

```
130 Объявляет — FnPtr ptr = DoLoad();
131 Возвращает (ptr == DummyFunction) ? nullptr : ptr
```

<a id="sym-2064846"></a>

## absl::base_internal::AtomicHook::DummyFunction

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/atomic_hook.h, строка 135 · function

```
ReturnType absl::base_internal::AtomicHook::DummyFunction(Args...)
```

Возвращает результат ReturnType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–137

```
136 Возвращает ReturnType()
```

<a id="sym-2064847"></a>

## absl::base_internal::AtomicHook::DoLoad

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/atomic_hook.h, строка 148 · function

```
FnPtr absl::base_internal::AtomicHook::DoLoad() const
```

Возвращает результат hook_.load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает hook_.load(std::memory_order_acquire)
```

<a id="sym-2064848"></a>

## absl::base_internal::AtomicHook::DoStore

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/atomic_hook.h, строка 152 · function

```
bool absl::base_internal::AtomicHook::DoStore(FnPtr fn)
```

AST · строки 152–159

```
153 Вызывает assert(fn)
154 Объявляет — FnPtr expected = default_fn_;
155 Объявляет — const bool store_succeeded = hook_.compare_exchange_strong( expected, fn, std::memory_order_acq_rel, std::memory_order_acquire);
157 Объявляет — const bool same_value_already_stored = (expected == fn);
158 Возвращает store_succeeded || same_value_already_stored
```

<a id="sym-2064849"></a>

## absl::base_internal::AtomicHook::DoLoad

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/atomic_hook.h, строка 169 · function

```
FnPtr absl::base_internal::AtomicHook::DoLoad() const
```

AST · строки 169–175

```
170 Объявляет — const intptr_t value = hook_.load(std::memory_order_acquire);
171 Если (value == kUninitialized)
172   Возвращает default_fn_
174 Возвращает reinterpret_cast<FnPtr>(value)
```

<a id="sym-2064850"></a>

## absl::base_internal::AtomicHook::DoStore

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/atomic_hook.h, строка 177 · function

```
bool absl::base_internal::AtomicHook::DoStore(FnPtr fn)
```

AST · строки 177–185

```
178 Вызывает assert(fn)
179 Объявляет — const auto value = reinterpret_cast<intptr_t>(fn);
180 Объявляет — intptr_t expected = kUninitialized;
181 Объявляет — const bool store_succeeded = hook_.compare_exchange_strong( expected, value, std::memory_order_acq_rel, std::memory_order_acquire);
183 Объявляет — const bool same_value_already_stored = (expected == value);
184 Возвращает store_succeeded || same_value_already_stored
```

<a id="sym-2064851"></a>

## absl::atomic_hook_internal::DefaultFunc

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/atomic_hook_test_helper.h, строка 27 · prototype

```
void absl::atomic_hook_internal::DefaultFunc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2064852"></a>

## absl::atomic_hook_internal::RegisterFunc

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/atomic_hook_test_helper.h, строка 28 · prototype

```
void absl::atomic_hook_internal::RegisterFunc(VoidF func)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064853"></a>

## absl::base_internal::CycleClock::Now

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/cycleclock.h, строка 68 · prototype

```
int64_t absl::base_internal::CycleClock::Now()
```

[Разбор связанной реализации](symbols-2065.md#sym-2064861)

Комментарий исходника

```
CycleClock::Now()

Returns the value of a cycle counter that counts at a rate that is
approximately constant.
```

<a id="sym-2064854"></a>

## absl::base_internal::CycleClock::Frequency

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/cycleclock.h, строка 74 · prototype

```
double absl::base_internal::CycleClock::Frequency()
```

[Разбор связанной реализации](symbols-2065.md#sym-2064862)

Комментарий исходника

```
CycleClock::Frequency()

Returns the amount by which `CycleClock::Now()` increases per second. Note
that this value may not necessarily match the core CPU clock frequency.
```

<a id="sym-2064855"></a>

## absl::base_internal::CycleClock::LoadCycleClockSource

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/cycleclock.h, строка 78 · prototype

```
CycleClockSourceFunc absl::base_internal::CycleClock::LoadCycleClockSource()
```

[Разбор связанной реализации](symbols-2065.md#sym-2064860)

<a id="sym-2064856"></a>

## absl::base_internal::CycleClock::CycleClock

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/cycleclock.h, строка 86 · prototype

```
absl::base_internal::CycleClock::CycleClock()
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2064857"></a>

## absl::base_internal::CycleClock::CycleClock

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/cycleclock.h, строка 87 · prototype

```
absl::base_internal::CycleClock::CycleClock(const CycleClock &)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2064858"></a>

## absl::base_internal::CycleClock::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/cycleclock.h, строка 88 · prototype

```
CycleClock & absl::base_internal::CycleClock::operator =(const CycleClock &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2064859"></a>

## absl::base_internal::CycleClockSource::Register

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/cycleclock.h, строка 102 · prototype

```
void absl::base_internal::CycleClockSource::Register(CycleClockSourceFunc source)
```

Комментарий исходника

```
CycleClockSource::Register()

Register a function that provides an alternate source for the unscaled CPU
cycle count value. The source function must be async signal safe, must not
call CycleClock::Now(), and must have a frequency that matches that of the
unscaled clock used by CycleClock. A nullptr value resets CycleClock to use
the default source.
```

<a id="sym-2064860"></a>

## absl::base_internal::CycleClock::LoadCycleClockSource

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/cycleclock.h, строка 107 · function

```
CycleClockSourceFunc absl::base_internal::CycleClock::LoadCycleClockSource()
```

AST · строки 107–121

```
108 Ветка препроцессора — #if !defined(__x86_64__)
111   Если (cycle_clock_source_.load(std::memory_order_relaxed) == nullptr)
112     Возвращает nullptr
120 Возвращает cycle_clock_source_.load(std::memory_order_acquire)
```

<a id="sym-2064861"></a>

## absl::base_internal::CycleClock::Now

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/cycleclock.h, строка 125 · function

```
int64_t absl::base_internal::CycleClock::Now()
```

AST · строки 125–131

```
126 Объявляет — auto fn = LoadCycleClockSource();
127 Если (fn == nullptr)
128   Возвращает base_internal::UnscaledCycleClock::Now() >> kShift
130 Возвращает fn() >> kShift
```

<a id="sym-2064862"></a>

## absl::base_internal::CycleClock::Frequency

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/cycleclock.h, строка 134 · function

```
double absl::base_internal::CycleClock::Frequency()
```

AST · строки 134–136

```
135 Возвращает kFrequencyScale * base_internal::UnscaledCycleClock::Frequency()
```

<a id="sym-2064863"></a>

## __mmap2

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/direct_mmap.h, строка 55 · prototype

```
void * __mmap2(void *,size_t,int,int,int,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064864"></a>

## absl::base_internal::DirectMmap

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/direct_mmap.h, строка 74 · function

```
void * absl::base_internal::DirectMmap(void * start,size_t length,int prot,int flags,int fd,off_t offset)
```

AST · строки 74–134

```
76 Ветка препроцессора — #if defined(__i386__) || defined(__ARM_ARCH_3__) || defined(__ARM_EABI__) || \
85   Объявляет — static int pagesize = 0;
86   Если (pagesize == 0)
87     Ветка препроцессора — #if defined(__wasm__) || defined(__asmjs__)
88       Записывает в pagesize значение getpagesize()
89       Ветка препроцессора — #else
90         Записывает в pagesize значение sysconf(_SC_PAGESIZE)
93   Если (offset < 0 || offset % pagesize != 0)
94     Записывает в errno значение EINVAL
95     Возвращает MAP_FAILED
97   Ветка препроцессора — #ifdef __BIONIC__
100     Возвращает __mmap2(start, length, prot, flags, fd, static_cast<size_t>(offset / pagesize))
102     Ветка препроцессора — #else
103       Возвращает reinterpret_cast<void*>( syscall(SYS_mmap2, start, length, prot, flags, fd, static_cast<unsigned long>(offset / pagesize)))
107   Ветка препроцессора — #elif defined(__s390x__)
109     Объявляет — unsigned long buf[6] = {reinterpret_cast<unsigned long>(start), // NOLINT static_cast<unsigned long>(length), // NOLINT static_cast<unsigned long>(prot), // NOLINT static_cast<unsigned long>(flags), // NOLINT static_cast<unsigned long>(fd), // NOLINT static_cast<unsigned long>(offset)};
115     Возвращает reinterpret_cast<void*>(syscall(SYS_mmap, buf))
116     Ветка препроцессора — #elif defined(__x86_64__)
123       Операция — #define MMAP_SYSCALL_ARG(x) ((uint64_t)(uintptr_t)(x))
124       Возвращает reinterpret_cast<void*>( syscall(SYS_mmap, MMAP_SYSCALL_ARG(start), MMAP_SYSCALL_ARG(length), MMAP_SYSCALL_ARG(prot), MMAP_SYSCALL_ARG(flags), MMAP_SYSCALL_ARG(fd), static_cast<uint64_t>(offset)))
128       Операция — #undef MMAP_SYSCALL_ARG
129       Ветка препроцессора — #else // Remaining 64-bit aritectures.
130         Операция — static_assert(sizeof(unsigned long) == 8, "Platform is not 64-bit");
131         Возвращает reinterpret_cast<void*>( syscall(SYS_mmap, start, length, prot, flags, fd, offset))
```

<a id="sym-2064865"></a>

## absl::base_internal::DirectMunmap

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/direct_mmap.h, строка 136 · function

```
int absl::base_internal::DirectMunmap(void * start,size_t length)
```

AST · строки 136–138

```
137 Возвращает static_cast<int>(syscall(SYS_munmap, start, length))
```

<a id="sym-2064866"></a>

## absl::base_internal::DirectMmap

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/direct_mmap.h, строка 153 · function

```
void * absl::base_internal::DirectMmap(void * start,size_t length,int prot,int flags,int fd,off_t offset)
```

Возвращает результат mmap с аргументами start, length, prot, flags, fd, offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает mmap(start, length, prot, flags, fd, offset)
```

<a id="sym-2064867"></a>

## absl::base_internal::DirectMunmap

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/direct_mmap.h, строка 158 · function

```
int absl::base_internal::DirectMunmap(void * start,size_t length)
```

Возвращает результат munmap с аргументами start, length. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–160

```
159 Возвращает munmap(start, length)
```

<a id="sym-2064868"></a>

## absl::gbswap_64

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 31 · function

```
ABSL_NAMESPACE_BEGIN uint64_t absl::gbswap_64(uint64_t host_int)
```

AST · строки 31–46

```
32 Ветка препроцессора — #if ABSL_HAVE_BUILTIN(__builtin_bswap64) || defined(__GNUC__)
33   Возвращает __builtin_bswap64(host_int)
34   Ветка препроцессора — #elif defined(_MSC_VER)
35     Возвращает _byteswap_uint64(host_int)
36     Ветка препроцессора — #else
37       Возвращает (((host_int & uint64_t{0xFF}) << 56) | ((host_int & uint64_t{0xFF00}) << 40) | ((host_int & uint64_t{0xFF0000}) << 24) | ((host_int & uint64_t{0xFF000000}) << 8) | ((host_int & uint64_t{0xFF00000000}) >> 8) | ((host_int & uint64_t{0xFF0000000000}) >> 24) | ((host_int & uint64_t{0xFF000000000000}) >> 40) | ((host_int & uint64_t{0xFF00000000000000}) >> 56))
```

<a id="sym-2064869"></a>

## absl::gbswap_32

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 48 · function

```
uint32_t absl::gbswap_32(uint32_t host_int)
```

AST · строки 48–59

```
49 Ветка препроцессора — #if ABSL_HAVE_BUILTIN(__builtin_bswap32) || defined(__GNUC__)
50   Возвращает __builtin_bswap32(host_int)
51   Ветка препроцессора — #elif defined(_MSC_VER)
52     Возвращает _byteswap_ulong(host_int)
53     Ветка препроцессора — #else
54       Возвращает (((host_int & uint32_t{0xFF}) << 24) | ((host_int & uint32_t{0xFF00}) << 8) | ((host_int & uint32_t{0xFF0000}) >> 8) | ((host_int & uint32_t{0xFF000000}) >> 24))
```

<a id="sym-2064870"></a>

## absl::gbswap_16

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 61 · function

```
uint16_t absl::gbswap_16(uint16_t host_int)
```

AST · строки 61–70

```
62 Ветка препроцессора — #if ABSL_HAVE_BUILTIN(__builtin_bswap16) || defined(__GNUC__)
63   Возвращает __builtin_bswap16(host_int)
64   Ветка препроцессора — #elif defined(_MSC_VER)
65     Возвращает _byteswap_ushort(host_int)
66     Ветка препроцессора — #else
67       Возвращает (((host_int & uint16_t{0xFF}) << 8) | ((host_int & uint16_t{0xFF00}) >> 8))
```

<a id="sym-2064871"></a>

## absl::ghtons

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 76 · function

```
uint16_t absl::ghtons(uint16_t x)
```

Возвращает результат gbswap_16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает gbswap_16(x)
```

<a id="sym-2064872"></a>

## absl::ghtonl

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 77 · function

```
uint32_t absl::ghtonl(uint32_t x)
```

Возвращает результат gbswap_32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает gbswap_32(x)
```

<a id="sym-2064873"></a>

## absl::ghtonll

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 78 · function

```
uint64_t absl::ghtonll(uint64_t x)
```

Возвращает результат gbswap_64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает gbswap_64(x)
```

<a id="sym-2064874"></a>

## absl::ghtons

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 85 · function

```
uint16_t absl::ghtons(uint16_t x)
```

AST · строки 85–85

```
85 Возвращает x
```

<a id="sym-2064875"></a>

## absl::ghtonl

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 86 · function

```
uint32_t absl::ghtonl(uint32_t x)
```

AST · строки 86–86

```
86 Возвращает x
```

<a id="sym-2064876"></a>

## absl::ghtonll

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 87 · function

```
uint64_t absl::ghtonll(uint64_t x)
```

AST · строки 87–87

```
87 Возвращает x
```

<a id="sym-2064877"></a>

## absl::gntohs

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 95 · function

```
uint16_t absl::gntohs(uint16_t x)
```

Возвращает результат ghtons с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает ghtons(x)
```

<a id="sym-2064878"></a>

## absl::gntohl

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 96 · function

```
uint32_t absl::gntohl(uint32_t x)
```

Возвращает результат ghtonl с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает ghtonl(x)
```

<a id="sym-2064879"></a>

## absl::gntohll

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 97 · function

```
uint64_t absl::gntohll(uint64_t x)
```

Возвращает результат ghtonll с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает ghtonll(x)
```

<a id="sym-2064880"></a>

## absl::little_endian::FromHost16

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 107 · function

```
uint16_t absl::little_endian::FromHost16(uint16_t x)
```

AST · строки 107–107

```
107 Возвращает x
```

<a id="sym-2064881"></a>

## absl::little_endian::ToHost16

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 108 · function

```
uint16_t absl::little_endian::ToHost16(uint16_t x)
```

AST · строки 108–108

```
108 Возвращает x
```

<a id="sym-2064882"></a>

## absl::little_endian::FromHost32

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 110 · function

```
uint32_t absl::little_endian::FromHost32(uint32_t x)
```

AST · строки 110–110

```
110 Возвращает x
```

<a id="sym-2064883"></a>

## absl::little_endian::ToHost32

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 111 · function

```
uint32_t absl::little_endian::ToHost32(uint32_t x)
```

AST · строки 111–111

```
111 Возвращает x
```

<a id="sym-2064884"></a>

## absl::little_endian::FromHost64

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 113 · function

```
uint64_t absl::little_endian::FromHost64(uint64_t x)
```

AST · строки 113–113

```
113 Возвращает x
```

<a id="sym-2064885"></a>

## absl::little_endian::ToHost64

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 114 · function

```
uint64_t absl::little_endian::ToHost64(uint64_t x)
```

AST · строки 114–114

```
114 Возвращает x
```

<a id="sym-2064886"></a>

## absl::little_endian::IsLittleEndian

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 116 · function

```
bool absl::little_endian::IsLittleEndian()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–116

```
116 Возвращает true
```

<a id="sym-2064887"></a>

## absl::little_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 133 · function

```
uint8_t absl::little_endian::FromHost(uint8_t x)
```

AST · строки 133–133

```
133 Возвращает x
```

<a id="sym-2064888"></a>

## absl::little_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 134 · function

```
uint16_t absl::little_endian::FromHost(uint16_t x)
```

Возвращает результат FromHost16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает FromHost16(x)
```

<a id="sym-2064889"></a>

## absl::little_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 135 · function

```
uint32_t absl::little_endian::FromHost(uint32_t x)
```

Возвращает результат FromHost32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает FromHost32(x)
```

<a id="sym-2064890"></a>

## absl::little_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 136 · function

```
uint64_t absl::little_endian::FromHost(uint64_t x)
```

Возвращает результат FromHost64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает FromHost64(x)
```

<a id="sym-2064891"></a>

## absl::little_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 137 · function

```
uint8_t absl::little_endian::ToHost(uint8_t x)
```

AST · строки 137–137

```
137 Возвращает x
```

<a id="sym-2064892"></a>

## absl::little_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 138 · function

```
uint16_t absl::little_endian::ToHost(uint16_t x)
```

Возвращает результат ToHost16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает ToHost16(x)
```

<a id="sym-2064893"></a>

## absl::little_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 139 · function

```
uint32_t absl::little_endian::ToHost(uint32_t x)
```

Возвращает результат ToHost32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает ToHost32(x)
```

<a id="sym-2064894"></a>

## absl::little_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 140 · function

```
uint64_t absl::little_endian::ToHost(uint64_t x)
```

Возвращает результат ToHost64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает ToHost64(x)
```

<a id="sym-2064895"></a>

## absl::little_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 142 · function

```
int8_t absl::little_endian::FromHost(int8_t x)
```

AST · строки 142–142

```
142 Возвращает x
```

<a id="sym-2064896"></a>

## absl::little_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 143 · function

```
int16_t absl::little_endian::FromHost(int16_t x)
```

AST · строки 143–145

```
144 Возвращает bit_cast<int16_t>(FromHost16(bit_cast<uint16_t>(x)))
```

<a id="sym-2064897"></a>

## absl::little_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 146 · function

```
int32_t absl::little_endian::FromHost(int32_t x)
```

AST · строки 146–148

```
147 Возвращает bit_cast<int32_t>(FromHost32(bit_cast<uint32_t>(x)))
```

<a id="sym-2064898"></a>

## absl::little_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 149 · function

```
int64_t absl::little_endian::FromHost(int64_t x)
```

AST · строки 149–151

```
150 Возвращает bit_cast<int64_t>(FromHost64(bit_cast<uint64_t>(x)))
```

<a id="sym-2064899"></a>

## absl::little_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 152 · function

```
int8_t absl::little_endian::ToHost(int8_t x)
```

AST · строки 152–152

```
152 Возвращает x
```

<a id="sym-2064900"></a>

## absl::little_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 153 · function

```
int16_t absl::little_endian::ToHost(int16_t x)
```

AST · строки 153–155

```
154 Возвращает bit_cast<int16_t>(ToHost16(bit_cast<uint16_t>(x)))
```

<a id="sym-2064901"></a>

## absl::little_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 156 · function

```
int32_t absl::little_endian::ToHost(int32_t x)
```

AST · строки 156–158

```
157 Возвращает bit_cast<int32_t>(ToHost32(bit_cast<uint32_t>(x)))
```

<a id="sym-2064902"></a>

## absl::little_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 159 · function

```
int64_t absl::little_endian::ToHost(int64_t x)
```

AST · строки 159–161

```
160 Возвращает bit_cast<int64_t>(ToHost64(bit_cast<uint64_t>(x)))
```

<a id="sym-2064903"></a>

## absl::little_endian::Load16

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 164 · function

```
uint16_t absl::little_endian::Load16(absl::Nonnull<const void * > p)
```

AST · строки 164–166

```
165 Возвращает ToHost16(ABSL_INTERNAL_UNALIGNED_LOAD16(p))
```

<a id="sym-2064904"></a>

## absl::little_endian::Store16

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 168 · function

```
void absl::little_endian::Store16(absl::Nonnull<void * > p,uint16_t v)
```

AST · строки 168–170

```
169 Вызывает ABSL_INTERNAL_UNALIGNED_STORE16(p, FromHost16(v))
```

<a id="sym-2064905"></a>

## absl::little_endian::Load32

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 172 · function

```
uint32_t absl::little_endian::Load32(absl::Nonnull<const void * > p)
```

AST · строки 172–174

```
173 Возвращает ToHost32(ABSL_INTERNAL_UNALIGNED_LOAD32(p))
```

<a id="sym-2064906"></a>

## absl::little_endian::Store32

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 176 · function

```
void absl::little_endian::Store32(absl::Nonnull<void * > p,uint32_t v)
```

AST · строки 176–178

```
177 Вызывает ABSL_INTERNAL_UNALIGNED_STORE32(p, FromHost32(v))
```

<a id="sym-2064907"></a>

## absl::little_endian::Load64

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 180 · function

```
uint64_t absl::little_endian::Load64(absl::Nonnull<const void * > p)
```

AST · строки 180–182

```
181 Возвращает ToHost64(ABSL_INTERNAL_UNALIGNED_LOAD64(p))
```

<a id="sym-2064908"></a>

## absl::little_endian::Store64

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 184 · function

```
void absl::little_endian::Store64(absl::Nonnull<void * > p,uint64_t v)
```

AST · строки 184–186

```
185 Вызывает ABSL_INTERNAL_UNALIGNED_STORE64(p, FromHost64(v))
```

<a id="sym-2064909"></a>

## absl::big_endian::FromHost16

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 197 · function

```
uint16_t absl::big_endian::FromHost16(uint16_t x)
```

Возвращает результат gbswap_16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает gbswap_16(x)
```

<a id="sym-2064910"></a>

## absl::big_endian::ToHost16

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 198 · function

```
uint16_t absl::big_endian::ToHost16(uint16_t x)
```

Возвращает результат gbswap_16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает gbswap_16(x)
```

<a id="sym-2064911"></a>

## absl::big_endian::FromHost32

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 200 · function

```
uint32_t absl::big_endian::FromHost32(uint32_t x)
```

Возвращает результат gbswap_32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает gbswap_32(x)
```

<a id="sym-2064912"></a>

## absl::big_endian::ToHost32

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 201 · function

```
uint32_t absl::big_endian::ToHost32(uint32_t x)
```

Возвращает результат gbswap_32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает gbswap_32(x)
```

<a id="sym-2064913"></a>

## absl::big_endian::FromHost64

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 203 · function

```
uint64_t absl::big_endian::FromHost64(uint64_t x)
```

Возвращает результат gbswap_64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает gbswap_64(x)
```

<a id="sym-2064914"></a>

## absl::big_endian::ToHost64

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 204 · function

```
uint64_t absl::big_endian::ToHost64(uint64_t x)
```

Возвращает результат gbswap_64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает gbswap_64(x)
```

<a id="sym-2064915"></a>

## absl::big_endian::IsLittleEndian

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 206 · function

```
bool absl::big_endian::IsLittleEndian()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 206–206

```
206 Возвращает true
```

<a id="sym-2064916"></a>

## absl::big_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 223 · function

```
uint8_t absl::big_endian::FromHost(uint8_t x)
```

AST · строки 223–223

```
223 Возвращает x
```

<a id="sym-2064917"></a>

## absl::big_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 224 · function

```
uint16_t absl::big_endian::FromHost(uint16_t x)
```

Возвращает результат FromHost16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает FromHost16(x)
```

<a id="sym-2064918"></a>

## absl::big_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 225 · function

```
uint32_t absl::big_endian::FromHost(uint32_t x)
```

Возвращает результат FromHost32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает FromHost32(x)
```

<a id="sym-2064919"></a>

## absl::big_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 226 · function

```
uint64_t absl::big_endian::FromHost(uint64_t x)
```

Возвращает результат FromHost64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает FromHost64(x)
```

<a id="sym-2064920"></a>

## absl::big_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 227 · function

```
uint8_t absl::big_endian::ToHost(uint8_t x)
```

AST · строки 227–227

```
227 Возвращает x
```

<a id="sym-2064921"></a>

## absl::big_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 228 · function

```
uint16_t absl::big_endian::ToHost(uint16_t x)
```

Возвращает результат ToHost16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает ToHost16(x)
```

<a id="sym-2064922"></a>

## absl::big_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 229 · function

```
uint32_t absl::big_endian::ToHost(uint32_t x)
```

Возвращает результат ToHost32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает ToHost32(x)
```

<a id="sym-2064923"></a>

## absl::big_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 230 · function

```
uint64_t absl::big_endian::ToHost(uint64_t x)
```

Возвращает результат ToHost64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает ToHost64(x)
```

<a id="sym-2064924"></a>

## absl::big_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 232 · function

```
int8_t absl::big_endian::FromHost(int8_t x)
```

AST · строки 232–232

```
232 Возвращает x
```

<a id="sym-2064925"></a>

## absl::big_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 233 · function

```
int16_t absl::big_endian::FromHost(int16_t x)
```

AST · строки 233–235

```
234 Возвращает bit_cast<int16_t>(FromHost16(bit_cast<uint16_t>(x)))
```

<a id="sym-2064926"></a>

## absl::big_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 236 · function

```
int32_t absl::big_endian::FromHost(int32_t x)
```

AST · строки 236–238

```
237 Возвращает bit_cast<int32_t>(FromHost32(bit_cast<uint32_t>(x)))
```

<a id="sym-2064927"></a>

## absl::big_endian::FromHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 239 · function

```
int64_t absl::big_endian::FromHost(int64_t x)
```

AST · строки 239–241

```
240 Возвращает bit_cast<int64_t>(FromHost64(bit_cast<uint64_t>(x)))
```

<a id="sym-2064928"></a>

## absl::big_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 242 · function

```
int8_t absl::big_endian::ToHost(int8_t x)
```

AST · строки 242–242

```
242 Возвращает x
```

<a id="sym-2064929"></a>

## absl::big_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 243 · function

```
int16_t absl::big_endian::ToHost(int16_t x)
```

AST · строки 243–245

```
244 Возвращает bit_cast<int16_t>(ToHost16(bit_cast<uint16_t>(x)))
```

<a id="sym-2064930"></a>

## absl::big_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 246 · function

```
int32_t absl::big_endian::ToHost(int32_t x)
```

AST · строки 246–248

```
247 Возвращает bit_cast<int32_t>(ToHost32(bit_cast<uint32_t>(x)))
```

<a id="sym-2064931"></a>

## absl::big_endian::ToHost

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 249 · function

```
int64_t absl::big_endian::ToHost(int64_t x)
```

AST · строки 249–251

```
250 Возвращает bit_cast<int64_t>(ToHost64(bit_cast<uint64_t>(x)))
```

<a id="sym-2064932"></a>

## absl::big_endian::Load16

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 254 · function

```
uint16_t absl::big_endian::Load16(absl::Nonnull<const void * > p)
```

AST · строки 254–256

```
255 Возвращает ToHost16(ABSL_INTERNAL_UNALIGNED_LOAD16(p))
```

<a id="sym-2064933"></a>

## absl::big_endian::Store16

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 258 · function

```
void absl::big_endian::Store16(absl::Nonnull<void * > p,uint16_t v)
```

AST · строки 258–260

```
259 Вызывает ABSL_INTERNAL_UNALIGNED_STORE16(p, FromHost16(v))
```

<a id="sym-2064934"></a>

## absl::big_endian::Load32

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 262 · function

```
uint32_t absl::big_endian::Load32(absl::Nonnull<const void * > p)
```

AST · строки 262–264

```
263 Возвращает ToHost32(ABSL_INTERNAL_UNALIGNED_LOAD32(p))
```

<a id="sym-2064935"></a>

## absl::big_endian::Store32

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 266 · function

```
void absl::big_endian::Store32(absl::Nonnull<void * > p,uint32_t v)
```

AST · строки 266–268

```
267 Вызывает ABSL_INTERNAL_UNALIGNED_STORE32(p, FromHost32(v))
```

<a id="sym-2064936"></a>

## absl::big_endian::Load64

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 270 · function

```
uint64_t absl::big_endian::Load64(absl::Nonnull<const void * > p)
```

AST · строки 270–272

```
271 Возвращает ToHost64(ABSL_INTERNAL_UNALIGNED_LOAD64(p))
```

<a id="sym-2064937"></a>

## absl::big_endian::Store64

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/endian.h, строка 274 · function

```
void absl::big_endian::Store64(absl::Nonnull<void * > p,uint64_t v)
```

AST · строки 274–276

```
275 Вызывает ABSL_INTERNAL_UNALIGNED_STORE64(p, FromHost64(v))
```

<a id="sym-2064938"></a>

## absl::base_internal::ErrnoSaver::ErrnoSaver

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/errno_saver.h, строка 31 · function

```
absl::base_internal::ErrnoSaver::ErrnoSaver()
```

AST · строки 31–31

```
31 Инициализирует — : saved_errno_(errno)
31 Пустое тело функции.
```

<a id="sym-2064939"></a>

## absl::base_internal::ErrnoSaver::~ErrnoSaver

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/errno_saver.h, строка 32 · function

```
absl::base_internal::ErrnoSaver::~ErrnoSaver()
```

Выполняет присваивание errno из saved_errno_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в errno значение saved_errno_
```

<a id="sym-2064940"></a>

## absl::base_internal::ErrnoSaver::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/errno_saver.h, строка 33 · function

```
int absl::base_internal::ErrnoSaver::operator ()() const
```

AST · строки 33–33

```
33 Возвращает saved_errno_
```

<a id="sym-2064941"></a>

## testing::operator |

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 46 · function

```
TypeSpec testing::operator |(TypeSpec a,TypeSpec b)
```

AST · строки 46–49

```
47 Операция — using T = absl::underlying_type_t<TypeSpec>;
48 Возвращает static_cast<TypeSpec>(static_cast<T>(a) | static_cast<T>(b))
```

<a id="sym-2064942"></a>

## testing::operator &

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 51 · function

```
TypeSpec testing::operator &(TypeSpec a,TypeSpec b)
```

AST · строки 51–54

```
52 Операция — using T = absl::underlying_type_t<TypeSpec>;
53 Возвращает static_cast<TypeSpec>(static_cast<T>(a) & static_cast<T>(b))
```

<a id="sym-2064943"></a>

## testing::operator |

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 56 · function

```
AllocSpec testing::operator |(AllocSpec a,AllocSpec b)
```

AST · строки 56–59

```
57 Операция — using T = absl::underlying_type_t<AllocSpec>;
58 Возвращает static_cast<AllocSpec>(static_cast<T>(a) | static_cast<T>(b))
```

<a id="sym-2064944"></a>

## testing::operator &

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 61 · function

```
AllocSpec testing::operator &(AllocSpec a,AllocSpec b)
```

AST · строки 61–64

```
62 Операция — using T = absl::underlying_type_t<AllocSpec>;
63 Возвращает static_cast<AllocSpec>(static_cast<T>(a) & static_cast<T>(b))
```

<a id="sym-2064945"></a>

## testing::exceptions_internal::GetSpecString

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 68 · prototype

```
std::string testing::exceptions_internal::GetSpecString(TypeSpec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064946"></a>

## testing::exceptions_internal::GetSpecString

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 69 · prototype

```
std::string testing::exceptions_internal::GetSpecString(AllocSpec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064947"></a>

## testing::exceptions_internal::TestException::TestException

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 78 · function

```
testing::exceptions_internal::TestException::TestException(absl::string_view msg)
```

AST · строки 78–78

```
78 Инициализирует — : msg_(msg)
78 Пустое тело функции.
```

<a id="sym-2064948"></a>

## testing::exceptions_internal::TestException::~TestException

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 79 · function

```
testing::exceptions_internal::TestException::~TestException()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-2064949"></a>

## testing::exceptions_internal::TestException::what

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 80 · function

```
const char * testing::exceptions_internal::TestException::what() const
```

Возвращает результат msg_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает msg_.c_str()
```

<a id="sym-2064950"></a>

## testing::exceptions_internal::TestBadAllocException::TestBadAllocException

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 93 · function

```
testing::exceptions_internal::TestBadAllocException::TestBadAllocException(absl::string_view msg)
```

AST · строки 93–93

```
93 Инициализирует — : TestException(msg)
93 Пустое тело функции.
```

<a id="sym-2064951"></a>

## testing::exceptions_internal::SetCountdown

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 101 · function

```
void testing::exceptions_internal::SetCountdown(int i=0)
```

Выполняет присваивание countdown из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в countdown значение i
```

<a id="sym-2064952"></a>

## testing::exceptions_internal::UnsetCountdown

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 103 · function

```
void testing::exceptions_internal::UnsetCountdown()
```

Передаёт управление SetCountdown с аргументами -1. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает SetCountdown(-1)
```

<a id="sym-2064953"></a>

## testing::exceptions_internal::MaybeThrow

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 105 · prototype

```
void testing::exceptions_internal::MaybeThrow(absl::string_view msg,bool throw_bad_alloc=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064954"></a>

## testing::exceptions_internal::FailureMessage

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 107 · prototype

```
testing::AssertionResult testing::exceptions_internal::FailureMessage(const TestException & e,int countdown)
```

Реализация для этой записи пока не установлена.

<a id="sym-2064955"></a>

## testing::exceptions_internal::ConstructorTracker::ConstructorTracker

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 120 · function

```
testing::exceptions_internal::ConstructorTracker::ConstructorTracker(int count)
```

AST · строки 120–123

```
120 Инициализирует — : countdown_(count)
121 Вызывает assert(current_tracker_instance_ == nullptr)
122 Записывает в current_tracker_instance_ значение this
```

<a id="sym-2064956"></a>

## testing::exceptions_internal::ConstructorTracker::~ConstructorTracker

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 125 · function

```
testing::exceptions_internal::ConstructorTracker::~ConstructorTracker()
```

AST · строки 125–137

```
126 Вызывает assert(current_tracker_instance_ == this)
127 Записывает в current_tracker_instance_ значение nullptr
129 Перебор — for (auto& it : address_map_)
130   Объявляет — void* address = it.first;
131   Объявляет — TrackedAddress& tracked_address = it.second;
132   Если (tracked_address.is_alive)
133     Операция — ADD_FAILURE() << ErrorMessage(address, tracked_address.description, countdown_, "Object was not destroyed.")
```

<a id="sym-2064957"></a>

## testing::exceptions_internal::ConstructorTracker::ObjectConstructed

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 139 · function

```
void testing::exceptions_internal::ConstructorTracker::ObjectConstructed(void * address,std::string description)
```

AST · строки 139–152

```
140 Если (!CurrentlyTracking())
140   Завершает вызов без значения
142 Объявляет — TrackedAddress& tracked_address = current_tracker_instance_->address_map_[address];
144 Если (tracked_address.is_alive)
145   Операция — ADD_FAILURE() << ErrorMessage( address, tracked_address.description, current_tracker_instance_->countdown_, "Object was re-constructed. Current object was constructed by " + description)
151 Записывает в tracked_address значение {true, std::move(description)}
```

<a id="sym-2064958"></a>

## testing::exceptions_internal::ConstructorTracker::ObjectDestructed

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 154 · function

```
void testing::exceptions_internal::ConstructorTracker::ObjectDestructed(void * address)
```

AST · строки 154–168

```
155 Если (!CurrentlyTracking())
155   Завершает вызов без значения
157 Объявляет — auto it = current_tracker_instance_->address_map_.find(address);
159 Если (it == current_tracker_instance_->address_map_.end())
159   Завершает вызов без значения
161 Объявляет — TrackedAddress& tracked_address = it->second;
162 Если (!tracked_address.is_alive)
163   Операция — ADD_FAILURE() << ErrorMessage(address, tracked_address.description, current_tracker_instance_->countdown_, "Object was re-destroyed.")
167 Записывает в tracked_address.is_alive значение false
```

<a id="sym-2064959"></a>

## testing::exceptions_internal::ConstructorTracker::CurrentlyTracking

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 171 · function

```
bool testing::exceptions_internal::ConstructorTracker::CurrentlyTracking()
```

Результат определяет оператор != для левого операнда current_tracker_instance_ и правого операнда nullptr.

AST · строки 171–173

```
172 Возвращает current_tracker_instance_ != nullptr
```

<a id="sym-2064960"></a>

## testing::exceptions_internal::ConstructorTracker::ErrorMessage

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 175 · function

```
std::string testing::exceptions_internal::ConstructorTracker::ErrorMessage(void * address,const std::string & address_description,int countdown,const std::string & error_description)
```

Возвращает результат absl::Substitute с аргументами  "With coundtown at $0:\n" "  $1\n" "  Object originally constructed by $2\n" "  Object address: $3\n", countdown, error_description, address_description, address. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–185

```
179 Возвращает absl::Substitute( "With coundtown at $0:\n" "  $1\n" "  Object originally constructed by $2\n" "  Object address: $3\n", countdown, error_description, address_description, address)
```

<a id="sym-2064961"></a>

## testing::exceptions_internal::TrackedObject::TrackedObject

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 195 · prototype

```
testing::exceptions_internal::TrackedObject::TrackedObject(const TrackedObject &)
```

Явное объявление · строки 195–195

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2064962"></a>

## testing::exceptions_internal::TrackedObject::TrackedObject

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 196 · prototype

```
testing::exceptions_internal::TrackedObject::TrackedObject(TrackedObject &&)
```

Явное объявление · строки 196–196

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2064963"></a>

## testing::exceptions_internal::TrackedObject::TrackedObject

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 199 · function

```
testing::exceptions_internal::TrackedObject::TrackedObject(std::string description)
```

AST · строки 199–201

```
200 Вызывает ConstructorTracker::ObjectConstructed(this, std::move(description))
```

<a id="sym-2064964"></a>

## testing::exceptions_internal::TrackedObject::~TrackedObject

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 203 · function

```
testing::exceptions_internal::TrackedObject::~TrackedObject()
```

Передаёт управление ConstructorTracker::ObjectDestructed с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 203–203

```
203 Вызывает ConstructorTracker::ObjectDestructed(this)
```

<a id="sym-2064965"></a>

## testing::ThrowingBool::ThrowingBool

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 215 · function

```
testing::ThrowingBool::ThrowingBool(bool b)
```

AST · строки 215–215

```
215 Инициализирует — : b_(b)
215 Пустое тело функции.
```

<a id="sym-2064966"></a>

## testing::ThrowingBool::operator bool

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 216 · function

```
testing::ThrowingBool::operator bool() const
```

Границы Ctags · строки 216–219

```
217 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
218 Возвращает b_
```

<a id="sym-2064967"></a>

## testing::ThrowingValue::IsSpecified

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 258 · function

```
bool testing::ThrowingValue::IsSpecified(TypeSpec spec)
```

AST · строки 258–260

```
259 Возвращает static_cast<bool>(Spec & spec)
```

<a id="sym-2064968"></a>

## testing::ThrowingValue::ThrowingValue

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 266 · function

```
testing::ThrowingValue::ThrowingValue()
```

AST · строки 266–269

```
266 Инициализирует — : TrackedObject(GetInstanceString(kDefaultValue))
267 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
268 Записывает в dummy_ значение kDefaultValue
```

<a id="sym-2064969"></a>

## testing::ThrowingValue::ThrowingValue

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 271 · function

```
testing::ThrowingValue::ThrowingValue(const ThrowingValue & other)
```

AST · строки 271–278

```
273 Инициализирует — : TrackedObject(GetInstanceString(other.dummy_))
274 Если (!IsSpecified(TypeSpec::kNoThrowCopy))
275   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
277 Записывает в dummy_ значение other.dummy_
```

<a id="sym-2064970"></a>

## testing::ThrowingValue::ThrowingValue

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 280 · function

```
testing::ThrowingValue::ThrowingValue(ThrowingValue && other)
```

AST · строки 280–287

```
282 Инициализирует — : TrackedObject(GetInstanceString(other.dummy_))
283 Если (!IsSpecified(TypeSpec::kNoThrowMove))
284   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
286 Записывает в dummy_ значение other.dummy_
```

<a id="sym-2064971"></a>

## testing::ThrowingValue::ThrowingValue

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 289 · function

```
testing::ThrowingValue::ThrowingValue(int i)
```

AST · строки 289–292

```
289 Инициализирует — : TrackedObject(GetInstanceString(i))
290 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
291 Записывает в dummy_ значение i
```

<a id="sym-2064972"></a>

## testing::ThrowingValue::ThrowingValue

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 294 · function

```
testing::ThrowingValue::ThrowingValue(int i,exceptions_internal::NoThrowTag)
```

AST · строки 294–295

```
295 Инициализирует — : TrackedObject(GetInstanceString(i)), dummy_(i)
295 Пустое тело функции.
```

<a id="sym-2064973"></a>

## testing::ThrowingValue::~ThrowingValue

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 298 · prototype

```
testing::ThrowingValue::~ThrowingValue()
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2064974"></a>

## testing::ThrowingValue::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 300 · function

```
ThrowingValue & testing::ThrowingValue::operator =(const ThrowingValue & other)
```

Границы Ctags · строки 300–308

```
302 Записывает в dummy_ значение kBadValue
303 Если (!IsSpecified(TypeSpec::kNoThrowCopy))
304   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
306 Записывает в dummy_ значение other.dummy_
307 Возвращает *this
```

<a id="sym-2064975"></a>

## testing::ThrowingValue::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 310 · function

```
ThrowingValue & testing::ThrowingValue::operator =(ThrowingValue && other)
```

Границы Ctags · строки 310–318

```
312 Записывает в dummy_ значение kBadValue
313 Если (!IsSpecified(TypeSpec::kNoThrowMove))
314   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
316 Записывает в dummy_ значение other.dummy_
317 Возвращает *this
```

<a id="sym-2064976"></a>

## testing::ThrowingValue::operator +

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 321 · function

```
ThrowingValue testing::ThrowingValue::operator +(const ThrowingValue & other) const
```

AST · строки 321–324

```
322 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
323 Возвращает ThrowingValue(dummy_ + other.dummy_, nothrow_ctor)
```

<a id="sym-2064977"></a>

## testing::ThrowingValue::operator +

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 326 · function

```
ThrowingValue testing::ThrowingValue::operator +() const
```

AST · строки 326–329

```
327 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
328 Возвращает ThrowingValue(dummy_, nothrow_ctor)
```

<a id="sym-2064978"></a>

## testing::ThrowingValue::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 331 · function

```
ThrowingValue testing::ThrowingValue::operator -(const ThrowingValue & other) const
```

AST · строки 331–334

```
332 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
333 Возвращает ThrowingValue(dummy_ - other.dummy_, nothrow_ctor)
```

<a id="sym-2064979"></a>

## testing::ThrowingValue::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 336 · function

```
ThrowingValue testing::ThrowingValue::operator -() const
```

AST · строки 336–339

```
337 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
338 Возвращает ThrowingValue(-dummy_, nothrow_ctor)
```

<a id="sym-2064980"></a>

## testing::ThrowingValue::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 341 · function

```
ThrowingValue & testing::ThrowingValue::operator ++()
```

Границы Ctags · строки 341–345

```
342 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
343 Операция — ++dummy_
344 Возвращает *this
```

<a id="sym-2064981"></a>

## testing::ThrowingValue::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 347 · function

```
ThrowingValue testing::ThrowingValue::operator ++(int)
```

AST · строки 347–352

```
348 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
349 Объявляет — auto out = ThrowingValue(dummy_, nothrow_ctor);
350 Операция — ++dummy_
351 Возвращает out
```

<a id="sym-2064982"></a>

## testing::ThrowingValue::operator --

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 354 · function

```
ThrowingValue & testing::ThrowingValue::operator --()
```

Границы Ctags · строки 354–358

```
355 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
356 Операция — --dummy_
357 Возвращает *this
```

<a id="sym-2064983"></a>

## testing::ThrowingValue::operator --

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 360 · function

```
ThrowingValue testing::ThrowingValue::operator --(int)
```

AST · строки 360–365

```
361 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
362 Объявляет — auto out = ThrowingValue(dummy_, nothrow_ctor);
363 Операция — --dummy_
364 Возвращает out
```

<a id="sym-2064984"></a>

## testing::ThrowingValue::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 367 · function

```
ThrowingValue testing::ThrowingValue::operator *(const ThrowingValue & other) const
```

AST · строки 367–370

```
368 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
369 Возвращает ThrowingValue(dummy_ * other.dummy_, nothrow_ctor)
```

<a id="sym-2064985"></a>

## testing::ThrowingValue::operator /

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 372 · function

```
ThrowingValue testing::ThrowingValue::operator /(const ThrowingValue & other) const
```

AST · строки 372–375

```
373 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
374 Возвращает ThrowingValue(dummy_ / other.dummy_, nothrow_ctor)
```

<a id="sym-2064986"></a>

## testing::ThrowingValue::operator %

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 377 · function

```
ThrowingValue testing::ThrowingValue::operator %(const ThrowingValue & other) const
```

AST · строки 377–380

```
378 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
379 Возвращает ThrowingValue(dummy_ % other.dummy_, nothrow_ctor)
```

<a id="sym-2064987"></a>

## testing::ThrowingValue::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 382 · function

```
ThrowingValue testing::ThrowingValue::operator <<(int shift) const
```

AST · строки 382–385

```
383 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
384 Возвращает ThrowingValue(dummy_ << shift, nothrow_ctor)
```

<a id="sym-2064988"></a>

## testing::ThrowingValue::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 387 · function

```
ThrowingValue testing::ThrowingValue::operator >>(int shift) const
```

AST · строки 387–390

```
388 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
389 Возвращает ThrowingValue(dummy_ >> shift, nothrow_ctor)
```

<a id="sym-2064989"></a>

## testing::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 395 · function

```
ThrowingBool testing::operator ==(const ThrowingValue & a,const ThrowingValue & b)
```

AST · строки 395–399

```
397 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
398 Возвращает a.dummy_ == b.dummy_
```

<a id="sym-2064990"></a>

## testing::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 400 · function

```
ThrowingBool testing::operator !=(const ThrowingValue & a,const ThrowingValue & b)
```

AST · строки 400–404

```
402 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
403 Возвращает a.dummy_ != b.dummy_
```

<a id="sym-2064991"></a>

## testing::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 405 · function

```
ThrowingBool testing::operator <(const ThrowingValue & a,const ThrowingValue & b)
```

AST · строки 405–409

```
407 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
408 Возвращает a.dummy_ < b.dummy_
```

<a id="sym-2064992"></a>

## testing::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 410 · function

```
ThrowingBool testing::operator <=(const ThrowingValue & a,const ThrowingValue & b)
```

AST · строки 410–414

```
412 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
413 Возвращает a.dummy_ <= b.dummy_
```

<a id="sym-2064993"></a>

## testing::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 415 · function

```
ThrowingBool testing::operator >(const ThrowingValue & a,const ThrowingValue & b)
```

AST · строки 415–419

```
417 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
418 Возвращает a.dummy_ > b.dummy_
```

<a id="sym-2064994"></a>

## testing::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 420 · function

```
ThrowingBool testing::operator >=(const ThrowingValue & a,const ThrowingValue & b)
```

AST · строки 420–424

```
422 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
423 Возвращает a.dummy_ >= b.dummy_
```

<a id="sym-2064995"></a>

## testing::ThrowingValue::operator !

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 427 · function

```
ThrowingBool testing::ThrowingValue::operator !() const
```

AST · строки 427–430

```
428 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
429 Возвращает !dummy_
```

<a id="sym-2064996"></a>

## testing::ThrowingValue::operator &&

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 432 · function

```
ThrowingBool testing::ThrowingValue::operator &&(const ThrowingValue & other) const
```

AST · строки 432–435

```
433 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
434 Возвращает dummy_ && other.dummy_
```

<a id="sym-2064997"></a>

## testing::ThrowingValue::operator ||

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 437 · function

```
ThrowingBool testing::ThrowingValue::operator ||(const ThrowingValue & other) const
```

AST · строки 437–440

```
438 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
439 Возвращает dummy_ || other.dummy_
```

<a id="sym-2064998"></a>

## testing::ThrowingValue::operator ~

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 443 · function

```
ThrowingValue testing::ThrowingValue::operator ~() const
```

AST · строки 443–446

```
444 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
445 Возвращает ThrowingValue(~dummy_, nothrow_ctor)
```

<a id="sym-2064999"></a>

## testing::ThrowingValue::operator &

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 448 · function

```
ThrowingValue testing::ThrowingValue::operator &(const ThrowingValue & other) const
```

AST · строки 448–451

```
449 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
450 Возвращает ThrowingValue(dummy_ & other.dummy_, nothrow_ctor)
```

<a id="sym-2065000"></a>

## testing::ThrowingValue::operator |

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 453 · function

```
ThrowingValue testing::ThrowingValue::operator |(const ThrowingValue & other) const
```

AST · строки 453–456

```
454 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
455 Возвращает ThrowingValue(dummy_ | other.dummy_, nothrow_ctor)
```

