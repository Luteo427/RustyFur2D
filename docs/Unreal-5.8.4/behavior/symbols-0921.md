# Записи 920001–921000

[По модулям](README.md) · [Предыдущий том](symbols-0920.md) · [Следующий том](symbols-0922.md)

<a id="sym-920001"></a>

## CopyLocalYToGroupShared

Shaders/Private/GPUFastFourierTransformCore.ush, строка 487 · function

```
void CopyLocalYToGroupShared(in Complex Local[RADIX],in uint Head,in uint Stride)
```

Передаёт управление CopyLocalYToGroupShared с аргументами Local, Head, Stride, 0. Сам вызов записан как отдельная инструкция.

AST · строки 487–490

```
489 Вызывает CopyLocalYToGroupShared(Local, Head, Stride, 0)
```

<a id="sym-920002"></a>

## CopyGroupSharedToLocalX

Shaders/Private/GPUFastFourierTransformCore.ush, строка 493 · function

```
void CopyGroupSharedToLocalX(inout Complex Local[RADIX],in uint Head,in uint Stride)
```

Передаёт управление CopyGroupSharedToLocalX с аргументами Local, Head, Stride, 0. Сам вызов записан как отдельная инструкция.

AST · строки 493–496

```
495 Вызывает CopyGroupSharedToLocalX(Local, Head, Stride, 0)
```

<a id="sym-920003"></a>

## CopyGroupSharedToLocalY

Shaders/Private/GPUFastFourierTransformCore.ush, строка 499 · function

```
void CopyGroupSharedToLocalY(inout Complex Local[RADIX],in uint Head,in uint Stride)
```

Передаёт управление CopyGroupSharedToLocalY с аргументами Local, Head, Stride, 0. Сам вызов записан как отдельная инструкция.

AST · строки 499–502

```
501 Вызывает CopyGroupSharedToLocalY(Local, Head, Stride, 0)
```

<a id="sym-920004"></a>

## TransposeData

Shaders/Private/GPUFastFourierTransformCore.ush, строка 506 · function

```
void TransposeData(inout Complex Local[RADIX],uint AHead,uint AStride,uint BHead,uint BStride)
```

AST · строки 506–524

```
508 Объявляет — uint BankSkip = (AStride < NUM_BANKS) ? AStride : 0;
510 Вызывает CopyLocalXToGroupShared(Local, AHead, AStride, BankSkip)
512 Вызывает FFTMemoryBarrier()
514 Вызывает CopyGroupSharedToLocalX(Local, BHead, BStride, BankSkip)
516 Вызывает FFTMemoryBarrier()
518 Вызывает CopyLocalYToGroupShared(Local, AHead, AStride, BankSkip)
520 Вызывает FFTMemoryBarrier()
522 Вызывает CopyGroupSharedToLocalY(Local, BHead, BStride, BankSkip)
```

<a id="sym-920005"></a>

## Butterfly

Shaders/Private/GPUFastFourierTransformCore.ush, строка 529 · function

```
void Butterfly(bool bIsForward,inout Complex Local[RADIX],uint ThreadIdx,uint Length)
```

AST · строки 529–545

```
532 Объявляет — float angle = TWO_PI * float( ThreadIdx % Length) / float(Length * RADIX);
533 Если (!bIsForward)
534   Обновляет angle операцией *= с -1
538 Объявляет — Complex TwiddleInc;
539 Вызывает sincos(angle, TwiddleInc.y, TwiddleInc.x)
540 Объявляет — Complex Twiddle = TwiddleInc;
541 Цикл — for (uint r = 1; r < RADIX; ++r)
542   Записывает в Local[r] значение ComplexMult(Twiddle, Local[r])
543   Записывает в Twiddle значение ComplexMult(Twiddle, TwiddleInc)
```

<a id="sym-920006"></a>

## ButterflyRadix4

Shaders/Private/GPUFastFourierTransformCore.ush, строка 547 · function

```
void ButterflyRadix4(bool bIsForward,inout Complex Local[RADIX],uint ThreadIdx,uint Length)
```

AST · строки 547–572

```
550 Объявляет — float AngleEven = TWO_PI * float(ThreadIdx) / float(Length * RADIX);
551 Объявляет — float AngleOdd = TWO_PI * float(ThreadIdx+Length) / float(Length * RADIX);
552 Если (!bIsForward)
554   Обновляет AngleEven операцией *= с -1
555   Обновляет AngleOdd операцией *= с -1
559 Объявляет — Complex TwiddleIncEven;
560 Вызывает sincos(AngleEven, TwiddleIncEven.y, TwiddleIncEven.x)
561 Объявляет — Complex TwiddleIncOdd;
562 Вызывает sincos(AngleOdd, TwiddleIncOdd.y, TwiddleIncOdd.x)
563 Объявляет — Complex TwiddleEven = TwiddleIncEven;
564 Объявляет — Complex TwiddleOdd = TwiddleIncOdd;
565 Цикл — for (uint r = 2; r < RADIX; r+=2)
567   Записывает в Local[r] значение ComplexMult(TwiddleEven, Local[r])
568   Записывает в TwiddleEven значение ComplexMult(TwiddleEven, TwiddleIncEven)
569   Записывает в Local[r+1] значение ComplexMult(TwiddleOdd, Local[r+1])
570   Записывает в TwiddleOdd значение ComplexMult(TwiddleOdd, TwiddleIncOdd)
```

<a id="sym-920007"></a>

## ButterflyRadix2

Shaders/Private/GPUFastFourierTransformCore.ush, строка 574 · function

```
void ButterflyRadix2(bool bIsForward,inout Complex Local[RADIX],uint ThreadIdx,uint Length)
```

AST · строки 574–595

```
577 Объявляет — float AngleStart = TWO_PI * float(ThreadIdx) / float(Length * RADIX);
578 Объявляет — float AngleInc = TWO_PI * float(Length) / float(Length * RADIX);
579 Если (!bIsForward)
581   Обновляет AngleStart операцией *= с -1
582   Обновляет AngleInc операцией *= с -1
586 Объявляет — Complex TwiddleInc;
587 Вызывает sincos(AngleInc, TwiddleInc.y, TwiddleInc.x)
588 Объявляет — Complex Twiddle;
589 Вызывает sincos(AngleStart, Twiddle.y, Twiddle.x)
590 Цикл — for (uint r = 4; r < RADIX; ++r)
592   Записывает в Local[r] значение ComplexMult(Twiddle, Local[r])
593   Записывает в Twiddle значение ComplexMult(Twiddle, TwiddleInc)
```

<a id="sym-920008"></a>

## GroupSharedFFT

Shaders/Private/GPUFastFourierTransformCore.ush, строка 598 · function

```
void GroupSharedFFT(in const bool bIsForward,inout Complex Local[RADIX],in const uint ArrayLength,in const uint ThreadIdx)
```

AST с фрагментами · строки 598–686

```
612 Объявляет — uint NumCols = ArrayLength / RADIX;
618 Объявляет — uint IdxS = ThreadIdx;
623 Объявляет — uint IdxD = ThreadIdx * RADIX;
627 Вызывает RadixFFT(bIsForward, Local)
631 Вызывает TransposeData(Local, IdxD, 1, IdxS, NumCols)
635 Объявляет — uint Ns = RADIX;
637 Ветка препроцессора — #if COMPILER_PSSL
638   Фрагмент с неоднозначным синтаксисом — LOOP
640 Цикл — for ( ; Ns < NumCols; Ns *= RADIX )
643   Вызывает Butterfly(bIsForward, Local, ThreadIdx, Ns)
647   Записывает в IdxD значение Expand(ThreadIdx, Ns, RADIX)
652   Вызывает RadixFFT(bIsForward, Local)
656   Вызывает FFTMemoryBarrier()
658   Вызывает TransposeData(Local, IdxD, Ns, IdxS, NumCols)
661 Ветка препроцессора — #if MIXED_RADIX == 0 || SCAN_LINE_LENGTH == 4096 || SCAN_LINE_LENGTH == 512 || SCAN_LINE_LENGTH == 64 || SCAN_LINE_LENGTH <= 8
662   Вызывает Butterfly(bIsForward, Local, ThreadIdx, Ns)
666   Вызывает RadixFFT(bIsForward, Local)
667   Ветка препроцессора — #elif SCAN_LINE_LENGTH == 2048 || SCAN_LINE_LENGTH == 256 || SCAN_LINE_LENGTH == 32
668     Вызывает ButterflyRadix4(bIsForward, Local, ThreadIdx, NumCols)
670     Вызывает Radix4FFT(bIsForward, Local[0], Local[2], Local[4], Local[6])
671     Вызывает Radix4FFT(bIsForward, Local[1], Local[3], Local[5], Local[7])
672     Ветка препроцессора — #elif SCAN_LINE_LENGTH == 1024 || SCAN_LINE_LENGTH == 128 || SCAN_LINE_LENGTH == 16
673       Вызывает ButterflyRadix2(bIsForward, Local, ThreadIdx, NumCols)
675       Вызывает Radix2FFT(bIsForward, Local[0], Local[4])
676       Вызывает Radix2FFT(bIsForward, Local[1], Local[5])
677       Вызывает Radix2FFT(bIsForward, Local[2], Local[6])
678       Вызывает Radix2FFT(bIsForward, Local[3], Local[7])
679       Ветка препроцессора — #else
680         Операция — #error Unknown SCAN_LINE_LENGTH
685 Вызывает FFTMemoryBarrier()
```

<a id="sym-920009"></a>

## Scale

Shaders/Private/GPUFastFourierTransformCore.ush, строка 690 · function

```
void Scale(inout Complex LocalBuffer[2][RADIX],in float ScaleValue)
```

AST · строки 690–706

```
694 Цикл — for (uint r = 0; r < RADIX; ++r)
696   Обновляет LocalBuffer[0][r] операцией *= с ScaleValue
701 Цикл — for (uint r = 0; r < RADIX; ++r)
703   Обновляет LocalBuffer[1][r] операцией *= с ScaleValue
```

<a id="sym-920010"></a>

## GroupSharedFFT

Shaders/Private/GPUFastFourierTransformCore.ush, строка 711 · function

```
void GroupSharedFFT(in bool bIsForward,inout Complex LocalBuffer[2][RADIX],in uint ArrayLength,in uint ThreadIdx)
```

AST · строки 711–735

```
719 Если (bIsForward)
721   Вызывает Scale(LocalBuffer, ForwardScale(ArrayLength))
723 Иначе
725   Вызывает Scale(LocalBuffer, InverseScale(ArrayLength))
730 Вызывает GroupSharedFFT(bIsForward, LocalBuffer[0], ArrayLength, ThreadIdx)
733 Вызывает GroupSharedFFT(bIsForward, LocalBuffer[1], ArrayLength, ThreadIdx)
```

<a id="sym-920011"></a>

## SplitTwoForOne

Shaders/Private/GPUFastFourierTransformCore.ush, строка 777 · function

```
void SplitTwoForOne(inout Complex LocalBuffer[RADIX],in uint Head,in uint Stride,in uint N)
```

AST с фрагментами · строки 777–841

```
780 Объявляет — const uint Non2 = N / 2;
787 Вызывает CopyLocalToGroupSharedWSync(LocalBuffer, Head, Stride)
792 Объявляет — UNROLL for (uint i = 0, K = Head;
793 Операция — i < RADIX
793 Фрагмент с неоднозначным синтаксисом — ++i, K += Stride)
801 Объявляет — uint NmK = (K > 0) ? ( N - K) : 0;
808 Объявляет — Complex Tmp = Complex( SharedReal[NmK], -SharedImag[NmK] );
810 Обновляет Tmp операцией *= с (K > Non2)? -1 : 1
812 Обновляет LocalBuffer[i] операцией += с Tmp
818 Цикл — for (uint i =0; i < RADIX; ++i)
818   Обновляет LocalBuffer[ i ] операцией *= с 0.5f
822 Объявляет — UNROLL for (uint i = 0, K = Head;
823 Операция — i < RADIX
823 Фрагмент с неоднозначным синтаксисом — ++i, K += Stride)
826 Если (K > Non2)
826   Записывает в LocalBuffer[i] значение ComplexMult(Complex(0, -1), LocalBuffer[i] )
828 Если (K == Non2)
831   Записывает в LocalBuffer[i] значение Complex(SharedReal[Non2], SharedImag[Non2])
837 Если (Head == 0)
839   Записывает в LocalBuffer[0] значение Complex(SharedReal[0], SharedImag[0])
```

<a id="sym-920012"></a>

## SplitTwoForOne

Shaders/Private/GPUFastFourierTransformCore.ush, строка 845 · function

```
void SplitTwoForOne(inout Complex LocalBuffer[RADIX],in uint Head,in uint Stride,in uint N)
```

AST с фрагментами · строки 845–934

```
848 Объявляет — const uint Non2 = N / 2;
855 Вызывает CopyLocalXToGroupShared(LocalBuffer, Head, Stride)
857 Вызывает FFTMemoryBarrier()
862 Объявляет — UNROLL for (uint i = 0, K = Head;
863 Операция — i < RADIX
863 Фрагмент с неоднозначным синтаксисом — ++i, K += Stride)
871 Объявляет — uint NmK = (K > 0) ? ( N - K) : 0;
878 Объявляет — float Tmp = SharedReal[NmK];
880 Обновляет Tmp операцией *= с (K > Non2)? -1 : 1
882 Обновляет LocalBuffer[i].x операцией += с Tmp
886 Если (Head == 0 )
886   Записывает в LocalBuffer[0].x значение 2.f * SharedReal[0]
888 Вызывает FFTMemoryBarrier()
890 Вызывает CopyLocalYToGroupShared(LocalBuffer, Head, Stride)
892 Вызывает FFTMemoryBarrier()
895 Объявляет — UNROLL for (uint i = 0, K = Head;
896 Операция — i < RADIX
896 Фрагмент с неоднозначным синтаксисом — ++i, K += Stride)
904 Объявляет — uint NmK = (K > 0) ? ( N - K) : 0;
911 Объявляет — float Tmp = -SharedReal[NmK];
913 Обновляет Tmp операцией *= с (K < Non2)? 1 : -1
915 Обновляет LocalBuffer[i].y операцией += с Tmp
920 Если (Head == 0)
920   Записывает в LocalBuffer[0].y значение 2.f * SharedReal[0]
923 Объявляет — UNROLL for (uint i = 0;
923 Операция — i < RADIX
923 Фрагмент с неоднозначным синтаксисом — ++i)
923 Обновляет LocalBuffer[i] операцией *= с 0.5
927 Объявляет — UNROLL for (uint i = 0, K = Head;
928 Операция — i < RADIX
928 Фрагмент с неоднозначным синтаксисом — ++i, K += Stride)
931 Если (K > Non2)
931   Записывает в LocalBuffer[i] значение ComplexMult(Complex(0, -1), LocalBuffer[i] )
```

<a id="sym-920013"></a>

## SplitTwoForOne

Shaders/Private/GPUFastFourierTransformCore.ush, строка 938 · function

```
void SplitTwoForOne(inout Complex LocalBuffer[2][RADIX],in uint Head,in uint Stride,in uint ArrayLength)
```

AST · строки 938–946

```
941 Вызывает SplitTwoForOne(LocalBuffer[ 0 ], Head, Stride, ArrayLength)
942 Вызывает FFTMemoryBarrier()
944 Вызывает SplitTwoForOne(LocalBuffer[ 1 ], Head, Stride, ArrayLength)
```

<a id="sym-920014"></a>

## MergeTwoForOne

Shaders/Private/GPUFastFourierTransformCore.ush, строка 965 · function

```
void MergeTwoForOne(inout Complex LocalBuffer[RADIX],in uint Head,in uint Stride,in uint N)
```

AST с фрагментами · строки 965–1026

```
968 Объявляет — int Non2 = N / 2;
972 Вызывает CopyLocalToGroupSharedWSync(LocalBuffer, Head, Stride)
977 Объявляет — UNROLL for (uint i = 0, K = Head;
978 Операция — i < RADIX
978 Фрагмент с неоднозначным синтаксисом — ++i, K += Stride)
982 Объявляет — uint NmK = (K > 0) ? (N - K) : 0 ;
997 Объявляет — Complex Tmp = Complex( SharedImag[ NmK ], SharedReal[ NmK ] );
998 Обновляет Tmp операцией *= с (K > Non2) ? -1 : 1
1000 Обновляет LocalBuffer[i] операцией += с Tmp
1006 Объявляет — UNROLL for (uint i = 0, K = Head;
1007 Операция — i < RADIX
1007 Фрагмент с неоднозначным синтаксисом — ++i, K += Stride)
1010 Если (K > Non2)
1010   Записывает в LocalBuffer[ i ] значение ComplexMult(Complex(0, 1), LocalBuffer[ i ])
1012 Если (K == Non2)
1015   Записывает в LocalBuffer[ i ] значение Complex(SharedReal[ Non2 ], SharedImag[ Non2 ])
1021 Если (Head == 0)
1024   Записывает в LocalBuffer[ 0 ] значение Complex(SharedReal[ 0 ], SharedImag[ 0 ])
```

<a id="sym-920015"></a>

## MergeTwoForOne

Shaders/Private/GPUFastFourierTransformCore.ush, строка 1028 · function

```
void MergeTwoForOne(inout Complex LocalBuffer[RADIX],in uint Head,in uint Stride,in uint N)
```

AST с фрагментами · строки 1028–1134

```
1031 Объявляет — uint Non2 = N / 2;
1035 Объявляет — float TmpX[RADIX];
1037 Цикл — for (uint i = 0; i < RADIX; ++i)
1037   Записывает в TmpX[i] значение LocalBuffer[i].x
1040 Вызывает CopyLocalYToGroupShared(LocalBuffer, Head, Stride)
1042 Вызывает FFTMemoryBarrier()
1046 Объявляет — UNROLL for (uint i = 0, K = Head;
1047 Операция — i < RADIX
1047 Фрагмент с неоднозначным синтаксисом — ++i, K += Stride)
1051 Объявляет — uint NmK = (K > 0) ? (N - K) : 0 ;
1066 Объявляет — float Tmp = SharedReal[ NmK ];
1067 Обновляет Tmp операцией *= с (K > Non2) ? -1 : 1
1069 Обновляет LocalBuffer[i].x операцией += с Tmp
1073 Объявляет — float2 FirstElement = float2(0, SharedReal[0]);
1074 Объявляет — float2 MiddleElement = float2(0, SharedReal[Non2]);
1076 Вызывает FFTMemoryBarrier()
1080 Объявляет — UNROLL for (uint r = 0, i = Head;
1080 Операция — r < RADIX
1080 Фрагмент с неоднозначным синтаксисом — ++r, i += Stride)
1082 Записывает в SharedReal[ i ] значение TmpX[ r ]
1085 Вызывает FFTMemoryBarrier()
1086 Записывает в FirstElement.x значение SharedReal[0]
1087 Записывает в MiddleElement.x значение SharedReal[Non2]
1090 Объявляет — UNROLL for (uint i = 0, K = Head;
1091 Операция — i < RADIX
1091 Фрагмент с неоднозначным синтаксисом — ++i, K += Stride)
1095 Объявляет — uint NmK = (K > 0) ? (N - K) : 0 ;
1110 Объявляет — float Tmp = SharedReal[ NmK ];
1111 Обновляет Tmp операцией *= с (K > Non2) ? -1 : 1
1113 Обновляет LocalBuffer[i].y операцией += с Tmp
1118 Объявляет — UNROLL for (uint i = 0, K = Head;
1119 Операция — i < RADIX
1119 Фрагмент с неоднозначным синтаксисом — ++i, K += Stride)
1122 Если (K > Non2)
1122   Записывает в LocalBuffer[ i ] значение ComplexMult(Complex(0, 1), LocalBuffer[ i ])
1124 Если (K == Non2)
1127   Записывает в LocalBuffer[ i ] значение MiddleElement
1132 Если (Head == 0)
1132   Записывает в LocalBuffer[ 0 ] значение FirstElement
```

<a id="sym-920016"></a>

## MergeTwoForOne

Shaders/Private/GPUFastFourierTransformCore.ush, строка 1137 · function

```
void MergeTwoForOne(inout Complex LocalBuffer[2][RADIX],in uint Head,in uint Stride,in uint ArrayLength)
```

AST · строки 1137–1145

```
1140 Вызывает MergeTwoForOne(LocalBuffer[ 0 ], Head, Stride, ArrayLength)
1141 Вызывает FFTMemoryBarrier()
1143 Вызывает MergeTwoForOne(LocalBuffer[ 1 ], Head, Stride, ArrayLength)
```

<a id="sym-920017"></a>

## GetHashKey

Shaders/Private/GPUFeedbackCompaction.usf, строка 54 · function

```
uint GetHashKey(uint PackedFeedback)
```

Возвращает результат MurmurMix с аргументами PackedFeedback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает MurmurMix(PackedFeedback)
```

<a id="sym-920018"></a>

## GetHashKey

Shaders/Private/GPUFeedbackCompaction.usf, строка 59 · function

```
uint GetHashKey(uint2 PackedFeedback)
```

AST · строки 59–62

```
61 Возвращает MurmurAdd(MurmurMix(PackedFeedback.x), PackedFeedback.y)
```

<a id="sym-920019"></a>

## ExpandInputType

Shaders/Private/GPUFeedbackCompaction.usf, строка 67 · function

```
uint2 ExpandInputType(uint PackedFeedback)
```

Возвращает результат uint2 с аргументами PackedFeedback, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает uint2(PackedFeedback, 0)
```

<a id="sym-920020"></a>

## ExpandInputType

Shaders/Private/GPUFeedbackCompaction.usf, строка 72 · function

```
uint2 ExpandInputType(uint2 PackedFeedback)
```

AST · строки 72–75

```
74 Возвращает PackedFeedback
```

<a id="sym-920021"></a>

## HashTableAdd

Shaders/Private/GPUFeedbackCompaction.usf, строка 82 · function

```
bool HashTableAdd(uint Key,inout uint Index)
```

AST с фрагментами · строки 82–118

```
85 Объявляет — const uint MaxLinearProbingSteps = 32;
87 Объявляет — LOOP for (uint LinearProbingStep = 0;
88 Операция — LinearProbingStep < MaxLinearProbingSteps
88 Фрагмент с неоднозначным синтаксисом — ++LinearProbingStep)
90 Записывает в Index значение (Key + LinearProbingStep) & HashTableIndexWrapMask
92 Объявляет — uint StoredKey = RWHashTableKeys[Index];
93 Если (StoredKey != Key)
95   Если (StoredKey != 0)
97     Переходит к следующей итерации — continue;
100   Объявляет — uint PrevKey;
101   Вызывает InterlockedCompareExchange(RWHashTableKeys[Index], 0, Key, PrevKey)
103   Если (PrevKey == 0)
105     Записывает в RWHashTableKeys[Index] значение Key
106     Возвращает true
108   Иначе
108     Если (PrevKey != Key)
110       Переходит к следующей итерации — continue;
114 Выходит из ближайшего цикла или switch — break;
117 Возвращает false
```

<a id="sym-920022"></a>

## ClearMessageBuffer

Shaders/Private/GPUMessaging.usf, строка 7 · function

```
[numthreads (1,1,1)]void ClearMessageBuffer()
```

AST · строки 7–10

```
9 Записывает в GPUMessageDataBuffer[0] значение 0
```

<a id="sym-920023"></a>

## GPUMessageBegin

Shaders/Private/GPUMessaging.ush, строка 17 · function

```
FGPUMessageWriter GPUMessageBegin(uint ID,uint PayloadNumUints)
```

AST · строки 17–36

```
19 Объявляет — uint MessageStartOffset = 0U;
20 Вызывает InterlockedAdd(GPUMessageDataBuffer[0], 2U + PayloadNumUints, MessageStartOffset)
23 Обновляет MessageStartOffset операцией += с 1U
25 Объявляет — FGPUMessageWriter GPUMessageWriter;
26 Записывает в GPUMessageWriter.PayloadOffset значение MessageStartOffset + 2U
27 Записывает в GPUMessageWriter.PayloadNumUints значение PayloadNumUints
28 Записывает в GPUMessageWriter.bValid значение MessageStartOffset + 2U + PayloadNumUints <= GPUMessageDataBufferSize
29 Записывает в GPUMessageWriter.CurrentWriteOffset значение 0U
30 Если (GPUMessageWriter.bValid)
32   Записывает в GPUMessageDataBuffer[MessageStartOffset] значение ID
33   Записывает в GPUMessageDataBuffer[MessageStartOffset + 1] значение PayloadNumUints
35 Возвращает GPUMessageWriter
```

<a id="sym-920024"></a>

## GPUMessageWriteItem

Shaders/Private/GPUMessaging.ush, строка 38 · function

```
void GPUMessageWriteItem(inout FGPUMessageWriter Mw,uint Value)
```

AST · строки 38–45

```
40 Если (Mw.bValid && Mw.CurrentWriteOffset < Mw.PayloadNumUints)
42   Записывает в GPUMessageDataBuffer[Mw.PayloadOffset + Mw.CurrentWriteOffset] значение Value
43   Обновляет Mw.CurrentWriteOffset операцией += с 1U
```

<a id="sym-920025"></a>

## GPUMessageWriteItem

Shaders/Private/GPUMessaging.ush, строка 47 · function

```
void GPUMessageWriteItem(inout FGPUMessageWriter Mw,uint2 Value)
```

AST · строки 47–51

```
49 Вызывает GPUMessageWriteItem(Mw, Value.x)
50 Вызывает GPUMessageWriteItem(Mw, Value.y)
```

<a id="sym-920026"></a>

## GPUMessageWriteItem

Shaders/Private/GPUMessaging.ush, строка 53 · function

```
void GPUMessageWriteItem(inout FGPUMessageWriter Mw,uint3 Value)
```

AST · строки 53–58

```
55 Вызывает GPUMessageWriteItem(Mw, Value.x)
56 Вызывает GPUMessageWriteItem(Mw, Value.y)
57 Вызывает GPUMessageWriteItem(Mw, Value.z)
```

<a id="sym-920027"></a>

## GPUMessageWriteItem

Shaders/Private/GPUMessaging.ush, строка 60 · function

```
void GPUMessageWriteItem(inout FGPUMessageWriter Mw,uint4 Value)
```

AST · строки 60–66

```
62 Вызывает GPUMessageWriteItem(Mw, Value.x)
63 Вызывает GPUMessageWriteItem(Mw, Value.y)
64 Вызывает GPUMessageWriteItem(Mw, Value.z)
65 Вызывает GPUMessageWriteItem(Mw, Value.w)
```

<a id="sym-920028"></a>

## GPUMessageWriteItem

Shaders/Private/GPUMessaging.ush, строка 68 · function

```
void GPUMessageWriteItem(inout FGPUMessageWriter Mw,float Value)
```

AST · строки 68–71

```
70 Вызывает GPUMessageWriteItem(Mw, asuint(Value))
```

<a id="sym-920029"></a>

## GPUMessageWriteItem

Shaders/Private/GPUMessaging.ush, строка 73 · function

```
void GPUMessageWriteItem(inout FGPUMessageWriter Mw,float2 Value)
```

AST · строки 73–77

```
75 Вызывает GPUMessageWriteItem(Mw, Value.x)
76 Вызывает GPUMessageWriteItem(Mw, Value.y)
```

<a id="sym-920030"></a>

## GPUMessageWriteItem

Shaders/Private/GPUMessaging.ush, строка 79 · function

```
void GPUMessageWriteItem(inout FGPUMessageWriter Mw,float3 Value)
```

AST · строки 79–84

```
81 Вызывает GPUMessageWriteItem(Mw, Value.x)
82 Вызывает GPUMessageWriteItem(Mw, Value.y)
83 Вызывает GPUMessageWriteItem(Mw, Value.z)
```

<a id="sym-920031"></a>

## GPUMessageWriteItem

Shaders/Private/GPUMessaging.ush, строка 86 · function

```
void GPUMessageWriteItem(inout FGPUMessageWriter Mw,float4 Value)
```

AST · строки 86–92

```
88 Вызывает GPUMessageWriteItem(Mw, Value.x)
89 Вызывает GPUMessageWriteItem(Mw, Value.y)
90 Вызывает GPUMessageWriteItem(Mw, Value.z)
91 Вызывает GPUMessageWriteItem(Mw, Value.w)
```

<a id="sym-920032"></a>

## GPUMessagePost

Shaders/Private/GPUMessaging.ush, строка 94 · function

```
void GPUMessagePost(uint ID,uint PayloadItem)
```

AST · строки 94–98

```
96 Объявляет — FGPUMessageWriter Mw = GPUMessageBegin(ID, 1);
97 Вызывает GPUMessageWriteItem(Mw, PayloadItem)
```

<a id="sym-920033"></a>

## GPUMessagePost

Shaders/Private/GPUMessaging.ush, строка 100 · function

```
void GPUMessagePost(uint ID,uint PayloadItem0,uint PayloadItem1)
```

AST · строки 100–105

```
102 Объявляет — FGPUMessageWriter Mw = GPUMessageBegin(ID, 2);
103 Вызывает GPUMessageWriteItem(Mw, PayloadItem0)
104 Вызывает GPUMessageWriteItem(Mw, PayloadItem1)
```

<a id="sym-920034"></a>

## WriteInstancePrimitiveIdAndFlags

Shaders/Private/GPUScene/GPUSceneDataManagement.usf, строка 23 · prototype

```
WriteInstancePrimitiveIdAndFlags(InstanceId,PrimitiveId,InstanceFlags)
```

Вхождение вызова · строки 23–23

```
23 В теле другой функции вызывается WriteInstancePrimitiveIdAndFlags(InstanceId, PrimitiveId, InstanceFlags). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920035"></a>

## StoreInstanceSceneDataElement

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 17 · function

```
void StoreInstanceSceneDataElement(uint InstanceId,uint ElementIndex,float4 DataElement)
```

AST · строки 17–25

```
19 Вызывает checkSlow(InstanceId < GetSceneData().MaxAllocatedInstanceId)
20 Ветка препроцессора — #if ENABLE_SCENE_DATA_DX11_UB_ERROR_WORKAROUND
21   Записывает в GPUSceneInstanceSceneDataRW[CalcInstanceDataIndex(InstanceId, ElementIndex)] значение DataElement
22   Ветка препроцессора — #else
23     Записывает в GPUSceneWriter.GPUSceneInstanceSceneDataRW[CalcInstanceDataIndex(InstanceId, ElementIndex)] значение DataElement
```

<a id="sym-920036"></a>

## StoreInstanceSceneDataElementX

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 27 · function

```
void StoreInstanceSceneDataElementX(uint InstanceId,uint ElementIndex,float Data)
```

AST · строки 27–37

```
29 Вызывает checkSlow(InstanceId < GetSceneData().MaxAllocatedInstanceId)
30 Ветка препроцессора — #if ENABLE_SCENE_DATA_DX11_UB_ERROR_WORKAROUND
32   Записывает в GPUSceneInstanceSceneDataRW[CalcInstanceDataIndex(InstanceId, ElementIndex)].x значение Data
33   Ветка препроцессора — #else
35     Записывает в GPUSceneWriter.GPUSceneInstanceSceneDataRW[CalcInstanceDataIndex(InstanceId, ElementIndex)].x значение Data
```

<a id="sym-920037"></a>

## StoreInstancePayloadDataElement

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 39 · function

```
void StoreInstancePayloadDataElement(uint PayloadDataOffset,uint ElementIndex,float4 DataElement)
```

AST · строки 39–46

```
41 Ветка препроцессора — #if ENABLE_SCENE_DATA_DX11_UB_ERROR_WORKAROUND
42   Записывает в GPUSceneInstancePayloadDataRW[PayloadDataOffset + ElementIndex] значение DataElement
43   Ветка препроцессора — #else
44     Записывает в GPUSceneWriter.GPUSceneInstancePayloadDataRW[PayloadDataOffset + ElementIndex] значение DataElement
```

<a id="sym-920038"></a>

## StoreInstancePayloadDataElementZW

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 48 · function

```
void StoreInstancePayloadDataElementZW(uint PayloadDataOffset,uint ElementIndex,float2 DataElement)
```

AST · строки 48–55

```
50 Ветка препроцессора — #if ENABLE_SCENE_DATA_DX11_UB_ERROR_WORKAROUND
51   Записывает в GPUSceneInstancePayloadDataRW[PayloadDataOffset + ElementIndex].zw значение DataElement
52   Ветка препроцессора — #else
53     Записывает в GPUSceneWriter.GPUSceneInstancePayloadDataRW[PayloadDataOffset + ElementIndex].zw значение DataElement
```

<a id="sym-920039"></a>

## WriteInstancePrimitiveIdAndFlags

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 61 · function

```
void WriteInstancePrimitiveIdAndFlags(uint InstanceId,uint PrimitiveId,uint InstanceFlags)
```

AST · строки 61–65

```
63 Объявляет — const uint Packed0 = PackPrimitiveIdAndInstanceFlags(PrimitiveId, InstanceFlags);
64 Вызывает StoreInstanceSceneDataElementX(InstanceId, 0, asfloat(Packed0))
```

<a id="sym-920040"></a>

## WriteInstancePrimitiveId

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 71 · function

```
void WriteInstancePrimitiveId(uint InstanceId,uint NewPrimitiveId)
```

AST · строки 71–76

```
73 Объявляет — uint OldPrimitiveId, InstanceFlags;
74 Вызывает LoadInstancePrimitiveIdAndFlags(InstanceId, OldPrimitiveId, InstanceFlags)
75 Вызывает WriteInstancePrimitiveIdAndFlags(InstanceId, NewPrimitiveId, InstanceFlags)
```

<a id="sym-920041"></a>

## WriteInstanceLocalToRelativeWorld

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 85 · function

```
void WriteInstanceLocalToRelativeWorld(uint InstanceId,float4x4 LocalToRelativeWorld,bool StoreDeterminantSign)
```

AST · строки 85–109

```
87 Ветка препроцессора — #if PLATFORM_ALLOW_SCENE_DATA_COMPRESSED_TRANSFORMS
88   Объявляет — uint4 RotationScale;
89   Объявляет — float3 Translation;
90   Вызывает EncodeTransform(LocalToRelativeWorld, RotationScale, Translation)
91   Вызывает StoreInstanceSceneDataElement(InstanceId, 1, asfloat(RotationScale))
92   Вызывает StoreInstanceSceneDataElement(InstanceId, 2, float4(Translation, 0.0f))
93   Ветка препроцессора — #else
94     Записывает в LocalToRelativeWorld значение transpose(LocalToRelativeWorld)
95     Вызывает StoreInstanceSceneDataElement(InstanceId, 1, LocalToRelativeWorld[0])
96     Вызывает StoreInstanceSceneDataElement(InstanceId, 2, LocalToRelativeWorld[1])
97     Вызывает StoreInstanceSceneDataElement(InstanceId, 3, LocalToRelativeWorld[2])
101 Если (StoreDeterminantSign)
104   Объявляет — uint PrimitiveId, InstanceFlags;
105   Вызывает LoadInstancePrimitiveIdAndFlags(InstanceId, PrimitiveId, InstanceFlags)
106   Вызывает SetInstanceDeterminantSignFlag(determinant((float3x3)LocalToRelativeWorld), InstanceFlags)
107   Вызывает WriteInstancePrimitiveIdAndFlags(InstanceId, PrimitiveId, InstanceFlags)
```

<a id="sym-920042"></a>

## WriteInstanceLocalToWorld

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 111 · function

```
void WriteInstanceLocalToWorld(uint InstanceId,uint PrimitiveId,FDFMatrix LocalToWorld,bool StoreDeterminantSign)
```

AST · строки 111–116

```
114 Объявляет — float4x4 LocalToRelativeWorld = DFMultiplyAffineTranslationDemote(LocalToWorld, -GetPrimitiveData(PrimitiveId).PositionHigh);
115 Вызывает WriteInstanceLocalToRelativeWorld(InstanceId, LocalToRelativeWorld, StoreDeterminantSign)
```

<a id="sym-920043"></a>

## InitializeInstanceSceneData

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 124 · function

```
void InitializeInstanceSceneData(uint InstanceId,uint PrimitiveId,uint InstanceRelativeId,uint InstanceFlags,uint CustomDataCount,float RandomId,float4x4 LocalToRelativeWorld)
```

AST · строки 124–144

```
133 Вызывает SetInstanceDeterminantSignFlag(determinant((float3x3)LocalToRelativeWorld), InstanceFlags)
135 Объявляет — float4 Element0 = { asfloat(PackPrimitiveIdAndInstanceFlags(PrimitiveId, InstanceFlags)), asfloat(PackInstanceRelativeIdAndCustomDataCount(InstanceRelativeId, CustomDataCount)), asfloat(GetSceneData().FrameNumber), RandomId };
142 Вызывает StoreInstanceSceneDataElement(InstanceId, 0, Element0)
143 Вызывает WriteInstanceLocalToRelativeWorld(InstanceId, LocalToRelativeWorld, false)
```

<a id="sym-920044"></a>

## InitializeInstanceSceneDataWS

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 147 · function

```
void InitializeInstanceSceneDataWS(uint InstanceId,uint PrimitiveId,uint InstanceRelativeId,uint PayloadDataFlags,uint CustomDataCount,float RandomId,FDFMatrix LocalToWorld)
```

AST · строки 147–158

```
156 Объявляет — float4x4 LocalToRelativeWorld = DFMultiplyAffineTranslationDemote(LocalToWorld, -GetPrimitiveData(PrimitiveId).PositionHigh);
157 Вызывает InitializeInstanceSceneData(InstanceId, PrimitiveId, InstanceRelativeId, PayloadDataFlags, CustomDataCount, RandomId, LocalToRelativeWorld)
```

<a id="sym-920045"></a>

## InitializeInstanceSceneDataLS

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 161 · function

```
void InitializeInstanceSceneDataLS(uint InstanceId,uint PrimitiveId,uint InstanceRelativeId,uint PayloadDataFlags,uint CustomDataCount,float RandomId,float4x4 LocalToPrimitive)
```

AST · строки 161–175

```
173 Объявляет — float4x4 LocalToWorld = DFMultiply(LocalToPrimitive, GetPrimitiveData(PrimitiveId).LocalToWorld).M;
174 Вызывает InitializeInstanceSceneData(InstanceId, PrimitiveId, InstanceRelativeId, PayloadDataFlags, CustomDataCount, RandomId, LocalToWorld)
```

<a id="sym-920046"></a>

## GetInstancePayloadDataOffsets

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 180 · function

```
FInstancePayloadDataOffsets GetInstancePayloadDataOffsets(uint InstanceId)
```

AST · строки 180–186

```
182 Объявляет — uint PrimitiveId, InstanceFlags, InstanceRelativeId, CustomDataCount;
183 Вызывает LoadInstancePrimitiveIdAndFlags(InstanceId, PrimitiveId, InstanceFlags)
184 Вызывает LoadInstanceRelativeIdAndCustomDataCount(InstanceId, InstanceRelativeId, CustomDataCount)
185 Возвращает GetInstancePayloadDataOffsets(PrimitiveId, InstanceFlags, InstanceRelativeId)
```

<a id="sym-920047"></a>

## WriteInstanceLocalBounds

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 191 · function

```
void WriteInstanceLocalBounds(FInstancePayloadDataOffsets PayloadOffsets,float3 LocalCenter,float3 LocalExtent)
```

AST с фрагментами · строки 191–201

```
193 Объявляет — BRANCH if (PayloadOffsets.LocalBounds == INVALID_INSTANCE_PAYLOAD_OFFSET)
196 Завершает вызов без значения
199 Вызывает StoreInstancePayloadDataElementZW(PayloadOffsets.LocalBounds, 0, LocalCenter.xy)
200 Вызывает StoreInstancePayloadDataElement(PayloadOffsets.LocalBounds, 1, float4(LocalCenter.z, LocalExtent.x, LocalExtent.y, LocalExtent.z))
```

<a id="sym-920048"></a>

## WriteInstanceLocalBounds

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 203 · function

```
void WriteInstanceLocalBounds(uint InstanceId,float3 LocalCenter,float3 LocalExtent)
```

AST · строки 203–207

```
205 Объявляет — FInstancePayloadDataOffsets PayloadOffsets = GetInstancePayloadDataOffsets(InstanceId);
206 Вызывает WriteInstanceLocalBounds(PayloadOffsets, LocalCenter, LocalExtent)
```

<a id="sym-920049"></a>

## WriteInstanceDynamicData

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 213 · function

```
void WriteInstanceDynamicData(FInstancePayloadDataOffsets PayloadOffsets,float4x4 PrevLocalToRelativeWorld)
```

AST с фрагментами · строки 213–234

```
215 Объявляет — BRANCH if (PayloadOffsets.DynamicData == INVALID_INSTANCE_PAYLOAD_OFFSET)
219 Завершает вызов без значения
222 Ветка препроцессора — #if PLATFORM_ALLOW_SCENE_DATA_COMPRESSED_TRANSFORMS
223   Объявляет — uint4 RotationScale;
224   Объявляет — float3 Translation;
225   Вызывает EncodeTransform(PrevLocalToRelativeWorld, RotationScale, Translation)
226   Вызывает StoreInstancePayloadDataElement(PayloadOffsets.DynamicData, 0, asfloat(RotationScale))
227   Вызывает StoreInstancePayloadDataElement(PayloadOffsets.DynamicData, 1, float4(Translation, 0.0f))
228   Ветка препроцессора — #else
229     Записывает в PrevLocalToRelativeWorld значение transpose(PrevLocalToRelativeWorld)
230     Вызывает StoreInstancePayloadDataElement(PayloadOffsets.DynamicData, 0, PrevLocalToRelativeWorld[0])
231     Вызывает StoreInstancePayloadDataElement(PayloadOffsets.DynamicData, 1, PrevLocalToRelativeWorld[1])
232     Вызывает StoreInstancePayloadDataElement(PayloadOffsets.DynamicData, 2, PrevLocalToRelativeWorld[2])
```

<a id="sym-920050"></a>

## WriteInstanceDynamicData

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 236 · function

```
void WriteInstanceDynamicData(uint InstanceId,float4x4 PrevLocalToRelativeWorld)
```

AST · строки 236–239

```
238 Вызывает WriteInstanceDynamicData(GetInstancePayloadDataOffsets(InstanceId), PrevLocalToRelativeWorld)
```

<a id="sym-920051"></a>

## WriteInstanceDynamicDataWS

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 242 · function

```
void WriteInstanceDynamicDataWS(FInstancePayloadDataOffsets PayloadOffsets,uint PrimitiveId,FDFMatrix PrevLocalToWorld)
```

AST · строки 242–246

```
244 Объявляет — float4x4 PrevLocalToRelativeWorld = DFMultiplyAffineTranslationDemote(PrevLocalToWorld, -GetPrimitiveData(PrimitiveId).PositionHigh);
245 Вызывает WriteInstanceDynamicData(PayloadOffsets, PrevLocalToRelativeWorld)
```

<a id="sym-920052"></a>

## WriteInstanceDynamicDataWS

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 248 · function

```
void WriteInstanceDynamicDataWS(uint InstanceId,uint PrimitiveId,FDFMatrix PrevLocalToWorld)
```

AST · строки 248–251

```
250 Вызывает WriteInstanceDynamicDataWS(GetInstancePayloadDataOffsets(InstanceId), PrimitiveId, PrevLocalToWorld)
```

<a id="sym-920053"></a>

## WriteInstanceDynamicDataLS

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 254 · function

```
void WriteInstanceDynamicDataLS(FInstancePayloadDataOffsets PayloadOffsets,uint PrimitiveId,float4x4 PrevLocalToPrimitive)
```

AST · строки 254–258

```
256 Объявляет — FDFMatrix PrevLocalToWorld = DFMultiply(PrevLocalToPrimitive, GetPrimitiveData(PrimitiveId).PreviousLocalToWorld);
257 Вызывает WriteInstanceDynamicDataWS(PayloadOffsets, PrimitiveId, PrevLocalToWorld)
```

<a id="sym-920054"></a>

## WriteInstanceDynamicDataLS

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 260 · function

```
void WriteInstanceDynamicDataLS(uint InstanceId,uint PrimitiveId,float4x4 PrevLocalToPrimitive)
```

AST · строки 260–263

```
262 Вызывает WriteInstanceDynamicDataLS(GetInstancePayloadDataOffsets(InstanceId), PrimitiveId, PrevLocalToPrimitive)
```

<a id="sym-920055"></a>

## WriteInstanceCustomData

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 268 · function

```
void WriteInstanceCustomData(FInstancePayloadDataOffsets PayloadOffsets,uint ElementIndex,float4 ElementData)
```

AST с фрагментами · строки 268–278

```
270 Объявляет — BRANCH if (PayloadOffsets.CustomData == INVALID_INSTANCE_PAYLOAD_OFFSET)
274 Завершает вызов без значения
277 Вызывает StoreInstancePayloadDataElement(PayloadOffsets.CustomData, ElementIndex, ElementData)
```

<a id="sym-920056"></a>

## WriteInstanceCustomData

Shaders/Private/GPUScene/GPUSceneWriter.ush, строка 280 · function

```
void WriteInstanceCustomData(uint InstanceId,uint ElementIndex,float4 ElementData)
```

AST · строки 280–284

```
282 Объявляет — FInstancePayloadDataOffsets PayloadOffsets = GetInstancePayloadDataOffsets(InstanceId);
283 Вызывает WriteInstanceCustomData(PayloadOffsets, ElementIndex, ElementData)
```

<a id="sym-920057"></a>

## UnpackDebugNameInfo

Shaders/Private/GPUSceneDebugRender.usf, строка 32 · function

```
FPrimitiveSceneDebugNameInfo UnpackDebugNameInfo(uint2 In)
```

AST · строки 32–40

```
34 Объявляет — FPrimitiveSceneDebugNameInfo Out = (FPrimitiveSceneDebugNameInfo)0;
35 Записывает в Out.PrimitiveID значение In.x
36 Записывает в Out.Offset значение (In.y) & 0xFFFF
37 Записывает в Out.Length значение (In.y>>16) & 0xFF
39 Возвращает Out
```

<a id="sym-920058"></a>

## FindNameInfo

Shaders/Private/GPUSceneDebugRender.usf, строка 42 · function

```
FPrimitiveSceneDebugNameInfo FindNameInfo(uint PrimitiveID)
```

AST · строки 42–54

```
44 Объявляет — FPrimitiveSceneDebugNameInfo Out = (FPrimitiveSceneDebugNameInfo)0;
45 Записывает в Out.PrimitiveID значение INVALID_PRIMITIVEID
46 Цикл — for (uint It = 0; It < SelectedNameInfoCount; ++It)
48   Если (SelectedPrimitiveNameInfos[It].x == PrimitiveID)
50     Возвращает UnpackDebugNameInfo(SelectedPrimitiveNameInfos[It])
53 Возвращает Out
```

<a id="sym-920059"></a>

## PrintInstanceName

Shaders/Private/GPUSceneDebugRender.usf, строка 56 · function

```
void PrintInstanceName(inout FShaderPrintContext Context,uint PrimitiveID,FFontColor InColor)
```

AST · строки 56–67

```
58 Объявляет — const FPrimitiveSceneDebugNameInfo Info = FindNameInfo(PrimitiveID);
59 Если (Info.PrimitiveID != INVALID_PRIMITIVEID && (Info.Length + Info.Offset) <= SelectedNameCharacterCount)
61   Цикл — for (uint It = 0; It < Info.Length; ++It)
63     Объявляет — const uint Char = SelectedPrimitiveNames[It + Info.Offset];
64     Вызывает PrintSymbol(Context, Char, InColor)
```

<a id="sym-920060"></a>

## AddFlag

Shaders/Private/GPUSceneDebugRender.usf, строка 74 · function

```
void AddFlag(inout FShaderPrintContext Context,bool bEnabled)
```

AST · строки 74–84

```
76 Если (bEnabled)
78   Вызывает Print(Context, TEXT("On     "), FontGreen)
80 Иначе
82   Вызывает Print(Context, TEXT("Off    "), FontRed)
```

<a id="sym-920061"></a>

## Print

Shaders/Private/GPUSceneDebugRender.usf, строка 174 · prototype

```
Print(Context,InstanceID,FontOrange)
```

Вхождение вызова · строки 174–174

```
174 В теле другой функции вызывается Print(Context, InstanceID, FontOrange). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920062"></a>

## Newline

Shaders/Private/GPUSceneDebugRender.usf, строка 182 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 182–182

```
182 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920063"></a>

## LinearTo709Branchless

Shaders/Private/GammaCorrectionCommon.ush, строка 5 · function

```
half3 LinearTo709Branchless(half3 lin)
```

AST · строки 5–8

```
7 Возвращает min(lin * 4.5, pow(max(lin, 0.018), 0.45) * 1.099 - 0.099)
```

<a id="sym-920064"></a>

## Rec709ToLinear

Shaders/Private/GammaCorrectionCommon.ush, строка 10 · function

```
half3 Rec709ToLinear(half3 Color)
```

AST · строки 10–14

```
13 Возвращает select(Color > 0.081, pow((abs(Color) + 0.099) / 1.099, 1.0 / 0.45), Color / 4.5)
```

<a id="sym-920065"></a>

## LinearToSrgbBranchless

Shaders/Private/GammaCorrectionCommon.ush, строка 16 · function

```
half3 LinearToSrgbBranchless(half3 lin)
```

AST · строки 16–21

```
18 Возвращает min(lin * 12.92, pow(max(lin, 0.00313067), 1.0/2.4) * 1.055 - 0.055)
```

<a id="sym-920066"></a>

## LinearToSrgbBranchingChannel

Shaders/Private/GammaCorrectionCommon.ush, строка 23 · function

```
half LinearToSrgbBranchingChannel(half lin)
```

AST · строки 23–27

```
25 Если (lin < 0.00313067)
25   Возвращает lin * 12.92
26 Возвращает pow(lin, (1.0/2.4)) * 1.055 - 0.055
```

<a id="sym-920067"></a>

## LinearToSrgbBranching

Shaders/Private/GammaCorrectionCommon.ush, строка 29 · function

```
half3 LinearToSrgbBranching(half3 lin)
```

AST · строки 29–35

```
31 Возвращает half3( LinearToSrgbBranchingChannel(lin.r), LinearToSrgbBranchingChannel(lin.g), LinearToSrgbBranchingChannel(lin.b))
```

<a id="sym-920068"></a>

## LinearToSrgb

Shaders/Private/GammaCorrectionCommon.ush, строка 45 · function

```
half3 LinearToSrgb(half3 lin)
```

AST · строки 45–54

```
47 Ветка препроцессора — #if PLATFORM_PREFER_SRGB_BRANCH
49   Возвращает LinearToSrgbBranching(lin)
50   Ветка препроцессора — #else
52     Возвращает LinearToSrgbBranchless(lin)
```

<a id="sym-920069"></a>

## sRGBToLinear

Shaders/Private/GammaCorrectionCommon.ush, строка 56 · function

```
half3 sRGBToLinear(half3 Color)
```

AST · строки 56–60

```
59 Возвращает select(Color > 0.04045, pow( abs(Color) * (1.0 / 1.055) + 0.0521327, 2.4 ), Color * (1.0 / 12.92))
```

<a id="sym-920070"></a>

## ApplyGammaCorrection

Shaders/Private/GammaCorrectionCommon.ush, строка 65 · function

```
half3 ApplyGammaCorrection(half3 LinearColor,half GammaCurveRatio)
```

AST · строки 65–83

```
68 Объявляет — half3 CorrectedColor = pow(LinearColor, GammaCurveRatio);
70 Ветка препроцессора — #if MAC
72   Записывает в CorrectedColor значение pow(CorrectedColor, 1.0/2.2)
73   Ветка препроцессора — #else
74     Ветка препроцессора — #if USE_709
76       Записывает в CorrectedColor значение LinearTo709Branchless(CorrectedColor)
77       Ветка препроцессора — #else
78         Записывает в CorrectedColor значение LinearToSrgb(CorrectedColor)
82 Возвращает CorrectedColor
```

<a id="sym-920071"></a>

## LogToLin

Shaders/Private/GammaCorrectionCommon.ush, строка 88 · function

```
float3 LogToLin(float3 LogColor)
```

AST · строки 88–101

```
90 Объявляет — const float LinearRange = 14;
91 Объявляет — const float LinearGrey = 0.18;
92 Объявляет — const float ExposureGrey = 444;
95 Объявляет — float3 LinearColor = exp2( ( LogColor - ExposureGrey / 1023.0 ) * LinearRange ) * LinearGrey;
100 Возвращает LinearColor
```

<a id="sym-920072"></a>

## LinToLog

Shaders/Private/GammaCorrectionCommon.ush, строка 103 · function

```
float3 LinToLog(float3 LinearColor)
```

AST · строки 103–118

```
105 Объявляет — const float LinearRange = 14;
106 Объявляет — const float LinearGrey = 0.18;
107 Объявляет — const float ExposureGrey = 444;
110 Объявляет — float3 LogColor = log2(LinearColor) / LinearRange - log2(LinearGrey) / LinearRange + ExposureGrey / 1023.0;
115 Записывает в LogColor значение saturate( LogColor )
117 Возвращает LogColor
```

<a id="sym-920073"></a>

## aces100nitFitInverseFloat

Shaders/Private/GammaCorrectionCommon.ush, строка 124 · function

```
float aces100nitFitInverseFloat(float x)
```

AST · строки 124–132

```
126 Записывает в x значение max(0.f, min(0.99f, x))
128 Объявляет — float c = ( -0.632456 * sqrt( -0.21510484096 *x*x + 0.267146462932 * x + 0.00027735750507 ) - 0.146704 * x + 0.0083284 ) / ( x - 1.01654 );
131 Возвращает max(0.f, min(65504.f, c))
```

<a id="sym-920074"></a>

## aces100nitFitInverse

Shaders/Private/GammaCorrectionCommon.ush, строка 135 · function

```
float3 aces100nitFitInverse(float3 FilmColor)
```

AST · строки 135–142

```
137 Объявляет — float3 inverse;
138 Записывает в inverse.r значение aces100nitFitInverseFloat(FilmColor.r)
139 Записывает в inverse.g значение aces100nitFitInverseFloat(FilmColor.g)
140 Записывает в inverse.b значение aces100nitFitInverseFloat(FilmColor.b)
141 Возвращает inverse
```

<a id="sym-920075"></a>

## ST2084ToLinearNormalized

Shaders/Private/GammaCorrectionCommon.ush, строка 151 · function

```
float3 ST2084ToLinearNormalized(float3 pq)
```

AST · строки 151–167

```
153 Объявляет — const float m1 = 0.1593017578125;
154 Объявляет — const float m2 = 78.84375;
155 Объявляет — const float c1 = 0.8359375;
156 Объявляет — const float c2 = 18.8515625;
157 Объявляет — const float c3 = 18.6875;
159 Объявляет — float3 Np = pow( pq, 1./m2 );
160 Объявляет — float3 L = Np - c1;
161 Записывает в L значение max(0., L)
162 Записывает в L значение L / (c2 - c3 * Np)
163 Записывает в L значение pow( L, 1./m1 )
164 Объявляет — float3 P = L;
166 Возвращает P
```

<a id="sym-920076"></a>

## ST2084ToLinear

Shaders/Private/GammaCorrectionCommon.ush, строка 170 · function

```
float3 ST2084ToLinear(float3 pq)
```

AST · строки 170–173

```
172 Возвращает ST2084ToLinearNormalized(pq) * UE_PQ_WHITE_NITS
```

<a id="sym-920077"></a>

## LinearToST2084Normalized

Shaders/Private/GammaCorrectionCommon.ush, строка 176 · function

```
float3 LinearToST2084Normalized(float3 lin)
```

AST · строки 176–192

```
178 Объявляет — const float m1 = 0.1593017578125;
179 Объявляет — const float m2 = 78.84375;
180 Объявляет — const float c1 = 0.8359375;
181 Объявляет — const float c2 = 18.8515625;
182 Объявляет — const float c3 = 18.6875;
184 Объявляет — float3 L = lin;
185 Объявляет — float3 Lm = pow(L, m1);
186 Объявляет — float3 N1 = ( c1 + c2 * Lm );
187 Объявляет — float3 N2 = ( 1.0 + c3 * Lm );
188 Объявляет — float3 N = N1 * rcp(N2);
189 Объявляет — float3 P = pow( N, m2 );
191 Возвращает P
```

<a id="sym-920078"></a>

## LinearToST2084

Shaders/Private/GammaCorrectionCommon.ush, строка 195 · function

```
float3 LinearToST2084(float3 lin)
```

Возвращает результат LinearToST2084Normalized с аргументами lin / UE_PQ_WHITE_NITS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает LinearToST2084Normalized(lin / UE_PQ_WHITE_NITS)
```

<a id="sym-920079"></a>

## SLog3ToLinear

Shaders/Private/GammaCorrectionCommon.ush, строка 204 · function

```
float3 SLog3ToLinear(float3 Value)
```

AST · строки 204–207

```
206 Возвращает select((Value >= 171.2102946929f / 1023.0f), (pow(10.0f, (Value * 1023.0f - 420.f) / 261.5f)) * 0.19f - 0.01f, (Value * 1023.0f - 95.0f) * 0.01125000f / (171.2102946929f - 95.0f))
```

<a id="sym-920080"></a>

## LinearToHLG

Shaders/Private/GammaCorrectionCommon.ush, строка 209 · function

```
float LinearToHLG(float Value)
```

AST · строки 209–228

```
211 Объявляет — const float HLG_a = 0.17883277f;
212 Объявляет — const float HLG_b = 0.28466892f;
213 Объявляет — const float HLG_c = 0.559910729529562f;
215 Объявляет — const float E = abs(Value);
216 Объявляет — float Out = 0.0f;
218 Если (E <= 1.0f / 12.0f)
220   Записывает в Out значение sqrt(3.0f * E)
222 Иначе
224   Записывает в Out значение HLG_a * log(12.0f * E - HLG_b) + HLG_c
227 Возвращает Out * sign(Value)
```

<a id="sym-920081"></a>

## HLGToLinear

Shaders/Private/GammaCorrectionCommon.ush, строка 230 · function

```
float HLGToLinear(float Value)
```

AST · строки 230–250

```
232 Объявляет — const float HLG_a = 0.17883277f;
233 Объявляет — const float HLG_b = 0.28466892f;
234 Объявляет — const float HLG_c = 0.559910729529562f;
236 Объявляет — const float Eprime = abs(Value);
237 Объявляет — float Out = 0.0f;
239 Если (Eprime <= 0.5f)
241   Записывает в Out значение Eprime * Eprime / 3.0f
243 Иначе
245   Записывает в Out значение exp((Eprime - HLG_c) / HLG_a) + HLG_b
246   Обновляет Out операцией /= с 12.0f
249 Возвращает Out * sign(Value)
```

<a id="sym-920082"></a>

## LinearToHLG

Shaders/Private/GammaCorrectionCommon.ush, строка 252 · function

```
float3 LinearToHLG(float3 L)
```

AST · строки 252–259

```
254 Возвращает float3( LinearToHLG(L.x), LinearToHLG(L.y), LinearToHLG(L.z) )
```

<a id="sym-920083"></a>

## HLGToLinear

Shaders/Private/GammaCorrectionCommon.ush, строка 261 · function

```
float3 HLGToLinear(float3 E)
```

AST · строки 261–268

```
263 Возвращает float3( HLGToLinear(E.x), HLGToLinear(E.y), HLGToLinear(E.z) )
```

<a id="sym-920084"></a>

## HLGToLinearWithOOTF

Shaders/Private/GammaCorrectionCommon.ush, строка 273 · function

```
float3 HLGToLinearWithOOTF(float3 Color,float PeakLuminance=1000.0f,float SystemGamma=1.2f)
```

AST · строки 273–282

```
276 Объявляет — const float3 Rec2020LuminanceWeights = float3(0.2627f, 0.6780f, 0.0593f);
278 Записывает в Color значение HLGToLinear(Color)
279 Объявляет — float Ys = dot(Color, Rec2020LuminanceWeights);
281 Возвращает select(Ys > 0.0f, PeakLuminance * pow(Ys, SystemGamma - 1.0f) * Color, float3(0.0f, 0.0f, 0.0f))
```

<a id="sym-920085"></a>

## ComputeFroxelCullRect

Shaders/Private/GenerateConservativeDepth.usf, строка 21 · function

```
FScreenRect ComputeFroxelCullRect(uint3 GridCoordinate,float FootprintMargin)
```

AST · строки 21–42

```
24 Объявляет — const float2 InvCulledGridSizeF = DestinationPixelSizeAtFullRes * ResolvedView.ViewSizeAndInvSize.zw;
25 Объявляет — const float2 TileSize = float2(2.0f, -2.0f) * InvCulledGridSizeF.xy;
26 Объявляет — const float2 UnitPlaneMin = float2(-1.0f, 1.0f);
28 Объявляет — float2 UnitPlaneTileMin = (GridCoordinate.xy - FootprintMargin) * TileSize + UnitPlaneMin;
29 Объявляет — float2 UnitPlaneTileMax = (GridCoordinate.xy + 1 + FootprintMargin) * TileSize + UnitPlaneMin;
31 Объявляет — float3 CullRectMin;
32 Записывает в CullRectMin.x значение min(UnitPlaneTileMin.x, UnitPlaneTileMax.x)
33 Записывает в CullRectMin.y значение min(UnitPlaneTileMin.y, UnitPlaneTileMax.y)
34 Записывает в CullRectMin.z значение 0
36 Объявляет — float3 CullRectMax;
37 Записывает в CullRectMax.x значение max(UnitPlaneTileMin.x, UnitPlaneTileMax.x)
38 Записывает в CullRectMax.y значение max(UnitPlaneTileMin.y, UnitPlaneTileMax.y)
39 Записывает в CullRectMax.z значение 0
41 Возвращает GetScreenRect(int4(0, 0, HZBViewSize), CullRectMin, CullRectMax, 4)
```

<a id="sym-920086"></a>

## LoadVertexFactoryInputForHGS

Shaders/Private/GeometryCacheVertexFactory.ush, строка 80 · function

```
FVertexFactoryInput LoadVertexFactoryInputForHGS(uint TriangleIndex,int VertexIndex)
```

AST · строки 80–115

```
82 Объявляет — FVertexFactoryInput Input;
84 Объявляет — FTriangleBaseAttributes Tri = LoadTriangleBaseAttributes(TriangleIndex);
85 Объявляет — uint VertexId = Tri.Indices[VertexIndex];
87 Записывает в Input.Position.x значение GeomCacheMVF.Position[VertexId * 3 + 0]
88 Записывает в Input.Position.y значение GeomCacheMVF.Position[VertexId * 3 + 1]
89 Записывает в Input.Position.z значение GeomCacheMVF.Position[VertexId * 3 + 2]
90 Записывает в Input.TangentX значение GeomCacheMVF.TangentX[VertexId].xyz
91 Записывает в Input.TangentZ значение GeomCacheMVF.TangentZ[VertexId]
92 Записывает в Input.Color значение GeomCacheMVF.Color[VertexId]
93 Записывает в Input.MotionBlurData.x значение GeomCacheMVF.MotionBlurData[VertexId * 3 + 0]
94 Записывает в Input.MotionBlurData.y значение GeomCacheMVF.MotionBlurData[VertexId * 3 + 1]
95 Записывает в Input.MotionBlurData.z значение GeomCacheMVF.MotionBlurData[VertexId * 3 + 2]
97 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX
98   Объявляет — float2 TexCoordXY = float2(GeomCacheMVF.TexCoords[VertexId * 2 + 0], GeomCacheMVF.TexCoords[VertexId * 2 + 1]);
100   Записывает в Input.TexCoords0 значение TexCoordXY
101   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 1
102     Записывает в Input.TexCoords1 значение TexCoordXY
104   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 2
105     Записывает в Input.TexCoords2 значение TexCoordXY
107   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 3
108     Записывает в Input.TexCoords3 значение TexCoordXY
112 Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, GetInstanceUserData(), 0U)
114 Возвращает Input
```

<a id="sym-920087"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/GeometryCacheVertexFactory.ush, строка 136 · function

```
float4 VertexFactoryGetWorldPosition(FPositionOnlyVertexFactoryInput Input)
```

AST · строки 136–140

```
138 Объявляет — FSceneDataIntermediates SceneData = VF_GPUSCENE_GET_INTERMEDIATES(Input);
139 Возвращает TransformLocalToTranslatedWorld(Input.Position.xyz, SceneData.InstanceData.LocalToWorld)
```

<a id="sym-920088"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/GeometryCacheVertexFactory.ush, строка 143 · function

```
float4 VertexFactoryGetWorldPosition(FPositionAndNormalOnlyVertexFactoryInput Input)
```

AST · строки 143–147

```
145 Объявляет — FSceneDataIntermediates SceneData = VF_GPUSCENE_GET_INTERMEDIATES(Input);
146 Возвращает TransformLocalToTranslatedWorld(Input.Position.xyz, SceneData.InstanceData.LocalToWorld)
```

<a id="sym-920089"></a>

## VertexFactoryGetWorldNormal

Shaders/Private/GeometryCacheVertexFactory.ush, строка 149 · function

```
float3 VertexFactoryGetWorldNormal(FPositionAndNormalOnlyVertexFactoryInput Input)
```

AST · строки 149–153

```
151 Объявляет — FSceneDataIntermediates SceneData = VF_GPUSCENE_GET_INTERMEDIATES(Input);
152 Возвращает RotateLocalToWorld(Input.Normal.xyz, SceneData.InstanceData.LocalToWorld, SceneData.InstanceData.InvNonUniformScale)
```

<a id="sym-920090"></a>

## GetUV

Shaders/Private/GeometryCacheVertexFactory.ush, строка 174 · function

```
float2 GetUV(FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex)
```

AST · строки 174–178

```
176 Объявляет — float4 UVVector = Interpolants.TexCoords[UVIndex / 2];
177 Возвращает UVIndex % 2 ? UVVector.zw : UVVector.xy
```

<a id="sym-920091"></a>

## SetUV

Shaders/Private/GeometryCacheVertexFactory.ush, строка 180 · function

```
void SetUV(inout FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex,float2 InValue)
```

AST с фрагментами · строки 180–191

```
182 Объявляет — FLATTEN if (UVIndex % 2)
185 Записывает в Interpolants.TexCoords[UVIndex / 2].zw значение InValue
187 Операция — else { Interpolants.TexCoords[UVIndex / 2].xy = InValue; }
```

<a id="sym-920092"></a>

## GetMaterialPixelParameters

Shaders/Private/GeometryCacheVertexFactory.ush, строка 200 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST с фрагментами · строки 200–232

```
203 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
205 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
206   Объявляет — UNROLL for(int CoordinateIndex = 0;
207   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
207   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
209   Записывает в Result.TexCoords[CoordinateIndex] значение GetUV(Interpolants, CoordinateIndex)
213 Объявляет — half3 TangentToWorld0 = Interpolants.TangentToWorld0.xyz;
214 Объявляет — half4 TangentToWorld2 = Interpolants.TangentToWorld2;
215 Записывает в Result.TangentToWorld значение AssembleTangentToWorld( TangentToWorld0, TangentToWorld2 )
216 Ветка препроцессора — #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION
217   Записывает в Result.WorldVertexNormal_Center значение Interpolants.TangentToWorld2_Center.xyz
219 Записывает в Result.UnMirrored значение TangentToWorld2.w
220 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
221   Записывает в Result.VertexColor значение Interpolants.Color
222   Ветка препроцессора — #else
223     Записывает в Result.VertexColor значение 0
225 Записывает в Result.TwoSidedSign значение 1
227 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
228   Записывает в Result.PrimitiveId значение Interpolants.PrimitiveId
231 Возвращает Result
```

<a id="sym-920093"></a>

## GetPrimitiveData

Shaders/Private/GeometryCacheVertexFactory.ush, строка 253 · function

```
FPrimitiveSceneData GetPrimitiveData(FVertexFactoryIntermediates Intermediates)
```

AST · строки 253–256

```
255 Возвращает Intermediates.SceneData.Primitive
```

<a id="sym-920094"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/GeometryCacheVertexFactory.ush, строка 258 · prototype

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0921.md#sym-920110)

<a id="sym-920095"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/GeometryCacheVertexFactory.ush, строка 259 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0921.md#sym-920104)

<a id="sym-920096"></a>

## GetMaterialVertexParameters

Shaders/Private/GeometryCacheVertexFactory.ush, строка 262 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,float3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST · строки 262–309

```
269 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
270 Записывает в Result.SceneData значение Intermediates.SceneData
271 Записывает в Result.WorldPosition значение WorldPosition
273 Если (bIsPreviousFrame)
275   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
276   Записывает в Result.PositionPrimitiveSpace значение mul(float4(WorldPosition, 1), DFFastToTranslatedWorld(Intermediates.SceneData.Primitive.PreviousWorldToLocal, ResolvedView.PrevPreViewTranslation)).xyz
278 Иначе
280   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
281   Записывает в Result.PositionPrimitiveSpace значение mul(float4(WorldPosition, 1), DFFastToTranslatedWorld(Intermediates.SceneData.Primitive.WorldToLocal, ResolvedView.PreViewTranslation)).xyz
284 Записывает в Result.VertexColor значение Intermediates.Color
285 Записывает в Result.TangentToWorld значение Intermediates.TangentToWorld
286 Записывает в Result.PreSkinnedPosition значение Intermediates.UnpackedPosition.xyz
287 Записывает в Result.PreSkinnedNormal значение Input.TangentZ.xyz * 2.f - 1.f
289 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX
290   Записывает в Result.TexCoords[0] значение Input.TexCoords0
291   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 1
292     Записывает в Result.TexCoords[1] значение Input.TexCoords1
294   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 2
295     Записывает в Result.TexCoords[2] значение Input.TexCoords2
297   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 3
298     Записывает в Result.TexCoords[3] значение Input.TexCoords3
302 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
303   Записывает в Result.PrimitiveId значение Intermediates.SceneData.PrimitiveId
306 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
308 Возвращает Result
```

<a id="sym-920097"></a>

## UnpackedPosition

Shaders/Private/GeometryCacheVertexFactory.ush, строка 314 · function

```
float3 UnpackedPosition(FVertexFactoryInput Input)
```

Возвращает результат float3 с аргументами Input.Position.xyz * GeomCache.MeshExtension + GeomCache.MeshOrigin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает float3(Input.Position.xyz * GeomCache.MeshExtension + GeomCache.MeshOrigin)
```

<a id="sym-920098"></a>

## CalcTangentToLocal

Shaders/Private/GeometryCacheVertexFactory.ush, строка 322 · function

```
half3x3 CalcTangentToLocal(FVertexFactoryInput Input)
```

AST · строки 322–341

```
324 Объявляет — half3x3 Result;
327 Объявляет — half3 TangentX = TangentBias(Input.TangentX);
328 Объявляет — half4 TangentZ = TangentBias(Input.TangentZ);
331 Объявляет — half3 TangentY = cross(TangentZ.xyz, TangentX) * TangentZ.w;
336 Записывает в Result[0] значение cross(TangentY, TangentZ.xyz) * TangentZ.w
337 Записывает в Result[1] значение TangentY
338 Записывает в Result[2] значение TangentZ.xyz
340 Возвращает Result
```

<a id="sym-920099"></a>

## CalcTangentToWorld

Shaders/Private/GeometryCacheVertexFactory.ush, строка 343 · function

```
void CalcTangentToWorld(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,out float3 TangentToWorld0,out float4 TangentToWorld2)
```

AST · строки 343–357

```
345 Объявляет — float3x3 LocalToWorld = DFToFloat3x3(Intermediates.SceneData.InstanceData.LocalToWorld);
348 Объявляет — half3 InvScale = GetPrimitiveData(Intermediates).InvNonUniformScale;
349 Обновляет LocalToWorld[0] операцией *= с InvScale.x
350 Обновляет LocalToWorld[1] операцией *= с InvScale.y
351 Обновляет LocalToWorld[2] операцией *= с InvScale.z
353 Объявляет — float3x3 TangentToWorld = mul(Intermediates.TangentToLocal, LocalToWorld);
355 Записывает в TangentToWorld0 значение TangentToWorld[0]
356 Записывает в TangentToWorld2 значение float4(TangentToWorld[2], Input.TangentZ.w * GetPrimitive_DeterminantSign_FromFlags(GetPrimitiveData(Intermediates).Flags))
```

<a id="sym-920100"></a>

## GetVertexFactoryIntermediates

Shaders/Private/GeometryCacheVertexFactory.ush, строка 359 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST с фрагментами · строки 359–377

```
361 Объявляет — FVertexFactoryIntermediates Intermediates;
362 Записывает в Intermediates.SceneData значение VF_GPUSCENE_GET_INTERMEDIATES(Input)
363 Записывает в Intermediates.UnpackedPosition значение UnpackedPosition(Input)
366 Записывает в Intermediates.TangentToLocal значение CalcTangentToLocal(Input)
368 Объявляет — float3 TangentToWorld0;
369 Объявляет — float4 TangentToWorld2;
370 Вызывает CalcTangentToWorld(Input, Intermediates, TangentToWorld0, TangentToWorld2)
371 Записывает в Intermediates.TangentToWorld значение AssembleTangentToWorld(TangentToWorld0, TangentToWorld2)
374 Записывает в Intermediates.Color значение Input.Color
374 Операция — FCOLOR_COMPONENT_SWIZZLE
376 Возвращает Intermediates
```

<a id="sym-920101"></a>

## VertexFactoryGetWorldNormal

Shaders/Private/GeometryCacheVertexFactory.ush, строка 379 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат индексирования Intermediates.TangentToWorld значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа Intermediates.TangentToWorld.

AST · строки 379–382

```
381 Возвращает Intermediates.TangentToWorld[2]
```

<a id="sym-920102"></a>

## VertexFactoryGetTangentToLocal

Shaders/Private/GeometryCacheVertexFactory.ush, строка 390 · function

```
float3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 390–393

```
392 Возвращает Intermediates.TangentToLocal
```

<a id="sym-920103"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/GeometryCacheVertexFactory.ush, строка 395 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат TransformLocalToTranslatedWorld с аргументами Intermediates.UnpackedPosition, Intermediates.SceneData.InstanceData.LocalToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 395–398

```
397 Возвращает TransformLocalToTranslatedWorld(Intermediates.UnpackedPosition, Intermediates.SceneData.InstanceData.LocalToWorld)
```

<a id="sym-920104"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/GeometryCacheVertexFactory.ush, строка 401 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 401–404

```
403 Возвращает Intermediates.UnpackedPosition
```

<a id="sym-920105"></a>

## VertexFactoryGetRasterizedWorldPosition

Shaders/Private/GeometryCacheVertexFactory.ush, строка 406 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 InWorldPosition)
```

AST · строки 406–409

```
408 Возвращает InWorldPosition
```

<a id="sym-920106"></a>

## VertexFactoryGetPositionForVertexLighting

Shaders/Private/GeometryCacheVertexFactory.ush, строка 411 · function

```
float3 VertexFactoryGetPositionForVertexLighting(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 TranslatedWorldPosition)
```

AST · строки 411–414

```
413 Возвращает TranslatedWorldPosition
```

<a id="sym-920107"></a>

## VertexFactoryGetInterpolantsVSToPS

Shaders/Private/GeometryCacheVertexFactory.ush, строка 416 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST с фрагментами · строки 416–451

```
418 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
421 Записывает в Interpolants значение (FVertexFactoryInterpolantsVSToPS)0
423 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
424   Объявляет — float2 CustomizedUVs[NUM_TEX_COORD_INTERPOLATORS];
425   Вызывает GetMaterialCustomizedUVs(VertexParameters, CustomizedUVs)
426   Вызывает GetCustomInterpolators(VertexParameters, CustomizedUVs)
428   Объявляет — UNROLL for (int CoordinateIndex = 0;
429   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
429   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
431   Вызывает SetUV(Interpolants, CoordinateIndex, CustomizedUVs[CoordinateIndex])
436 Записывает в Interpolants.TangentToWorld0.w значение 0
437 Вызывает CalcTangentToWorld(Input, Intermediates, Interpolants.TangentToWorld0.xyz, Interpolants.TangentToWorld2)
438 Ветка препроцессора — #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION
439   Записывает в Interpolants.TangentToWorld2_Center значение Interpolants.TangentToWorld2
442 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
443   Записывает в Interpolants.Color значение Intermediates.Color
446 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
447   Записывает в Interpolants.PrimitiveId значение Intermediates.SceneData.PrimitiveId
450 Возвращает Interpolants
```

<a id="sym-920108"></a>

## CalcPreviousPosition

Shaders/Private/GeometryCacheVertexFactory.ush, строка 454 · function

```
float3 CalcPreviousPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 454–463

```
456 Объявляет — float3 PreviousPosition = (Input.MotionBlurData.xyz * GeomCache.MotionBlurDataExtension + GeomCache.MotionBlurDataOrigin) + Intermediates.UnpackedPosition * GeomCache.MotionBlurPositionScale;
457 Ветка препроцессора — #if 0
458   Объявляет — float ExaggerateMotion = 10.0;
459   Объявляет — float3 Delta = Intermediates.UnpackedPosition - PreviousPosition;
460   Записывает в PreviousPosition значение Intermediates.UnpackedPosition - Delta * ExaggerateMotion
462 Возвращает PreviousPosition
```

<a id="sym-920109"></a>

## VertexFactoryGetPreviousWorldPosition

Shaders/Private/GeometryCacheVertexFactory.ush, строка 466 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 466–469

```
468 Возвращает TransformPreviousLocalPositionToTranslatedWorld(CalcPreviousPosition(Input, Intermediates), GetPrimitiveData(Intermediates).PreviousLocalToWorld)
```

<a id="sym-920110"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/GeometryCacheVertexFactory.ush, строка 472 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат CalcPreviousPosition с аргументами Input, Intermediates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 472–475

```
474 Возвращает CalcPreviousPosition(Input, Intermediates)
```

<a id="sym-920111"></a>

## VertexFactoryGetRayTracingTextureCoordinate

Shaders/Private/GeometryCacheVertexFactory.ush, строка 478 · function

```
float2 VertexFactoryGetRayTracingTextureCoordinate(FVertexFactoryRayTracingInterpolants Interpolants)
```

AST · строки 478–485

```
480 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
481   Возвращает Interpolants.InterpolantsVSToPS.TexCoords[0].xy
482   Ветка препроцессора — #else // #if NUM_MATERIAL_TEXCOORDS
483     Возвращает float2(0,0)
```

<a id="sym-920112"></a>

## VertexFactoryAssignInterpolants

Shaders/Private/GeometryCacheVertexFactory.ush, строка 487 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryAssignInterpolants(FVertexFactoryRayTracingInterpolants Input)
```

AST · строки 487–490

```
489 Возвращает Input.InterpolantsVSToPS
```

<a id="sym-920113"></a>

## VertexFactoryGetRayTracingInterpolants

Shaders/Private/GeometryCacheVertexFactory.ush, строка 492 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryGetRayTracingInterpolants(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 492–499

```
494 Объявляет — FVertexFactoryRayTracingInterpolants Interpolants;
496 Записывает в Interpolants.InterpolantsVSToPS значение VertexFactoryGetInterpolantsVSToPS(Input, Intermediates, VertexParameters)
498 Возвращает Interpolants
```

<a id="sym-920114"></a>

## VertexFactoryInterpolate

Shaders/Private/GeometryCacheVertexFactory.ush, строка 501 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryInterpolate(FVertexFactoryRayTracingInterpolants a,float aInterp,FVertexFactoryRayTracingInterpolants b,float bInterp)
```

AST с фрагментами · строки 501–524

```
503 Объявляет — FVertexFactoryRayTracingInterpolants O;
505 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld0.xyz)
506 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld2)
507 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
508   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.Color)
511 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
512   Объявляет — UNROLL for(int tc = 0;
513   Операция — tc < (NUM_TEX_COORD_INTERPOLATORS + 1) / 2
513   Фрагмент с неоднозначным синтаксисом — ++tc)
515   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords[tc])
519 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
520   Записывает в O.InterpolantsVSToPS.PrimitiveId значение a.InterpolantsVSToPS.PrimitiveId
523 Возвращает O
```

<a id="sym-920115"></a>

## VertexFactoryGetTranslatedPrimitiveVolumeBounds

Shaders/Private/GeometryCacheVertexFactory.ush, строка 527 · function

```
float4 VertexFactoryGetTranslatedPrimitiveVolumeBounds(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 527–530

```
529 Возвращает 0
```

<a id="sym-920116"></a>

## VertexFactoryGetPrimitiveId

Shaders/Private/GeometryCacheVertexFactory.ush, строка 532 · function

```
uint VertexFactoryGetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 532–539

```
534 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
535   Возвращает Interpolants.PrimitiveId
536   Ветка препроцессора — #else // VF_USE_PRIMITIVE_SCENE_DATA
537     Возвращает 0
```

<a id="sym-920117"></a>

## VertexFactoryGetVertexFetchParameter

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 32 · function

```
int VertexFactoryGetVertexFetchParameter(int ParameterIndex)
```

Возвращает результат индексирования GeometryCollectionVF.VertexFetch_Parameters значением ParameterIndex. Проверка допустимости индекса внутри оператора [] зависит от типа GeometryCollectionVF.VertexFetch_Parameters.

AST · строки 32–35

```
34 Возвращает GeometryCollectionVF.VertexFetch_Parameters[ParameterIndex]
```

<a id="sym-920118"></a>

## FVertexFactoryInput::VF_INSTANCED_STEREO_DECLARE_INPUT_BLOCK

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 101 · prototype

```
FVertexFactoryInput::VF_INSTANCED_STEREO_DECLARE_INPUT_BLOCK()
```

[Одноимённые определения макроса](macros.md#macro-2016)

<a id="sym-920119"></a>

## FPositionOnlyVertexFactoryInput::VF_INSTANCED_STEREO_DECLARE_INPUT_BLOCK

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 125 · prototype

```
FPositionOnlyVertexFactoryInput::VF_INSTANCED_STEREO_DECLARE_INPUT_BLOCK()
```

[Одноимённые определения макроса](macros.md#macro-2016)

<a id="sym-920120"></a>

## FPositionAndNormalOnlyVertexFactoryInput::VF_INSTANCED_STEREO_DECLARE_INPUT_BLOCK

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 143 · prototype

```
FPositionAndNormalOnlyVertexFactoryInput::VF_INSTANCED_STEREO_DECLARE_INPUT_BLOCK()
```

[Одноимённые определения макроса](macros.md#macro-2016)

<a id="sym-920121"></a>

## GetPrimitiveData

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 168 · function

```
FPrimitiveSceneData GetPrimitiveData(FVertexFactoryIntermediates Intermediates)
```

AST · строки 168–171

```
170 Возвращает Intermediates.SceneData.Primitive
```

<a id="sym-920122"></a>

## GetMaterialPixelParameters

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 174 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST с фрагментами · строки 174–226

```
177 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
179 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
180   Объявляет — UNROLL for (int CoordinateIndex = 0;
181   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
181   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
183   Записывает в Result.TexCoords[CoordinateIndex] значение GetUV(Interpolants, CoordinateIndex)
187 Ветка препроцессора — #if USE_PARTICLE_SUBUVS
189   Записывает в Result.Particle.SubUVCoords[0] значение GetUV(Interpolants, 0)
190   Записывает в Result.Particle.SubUVCoords[1] значение GetUV(Interpolants, 0)
193 Объявляет — half3 TangentToWorld0 = GetTangentToWorld0(Interpolants).xyz;
194 Объявляет — half4 TangentToWorld2 = GetTangentToWorld2(Interpolants);
195 Записывает в Result.UnMirrored значение TangentToWorld2.w
197 Записывает в Result.VertexColor значение GetColor(Interpolants)
200 Записывает в Result.TangentToWorld значение AssembleTangentToWorld( TangentToWorld0, TangentToWorld2 )
201 Ветка препроцессора — #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION
202   Записывает в Result.WorldVertexNormal_Center значение Interpolants.TangentToWorld2_Center.xyz
205 Ветка препроцессора — #if LIGHTMAP_UV_ACCESS && NEEDS_LIGHTMAP_COORDINATE
206   Ветка препроцессора — #if (ES3_1_PROFILE)
208     Записывает в Result.LightmapUVs значение float2(0, 0)
209     Ветка препроцессора — #else
210       Записывает в Result.LightmapUVs значение Interpolants.LightMapCoordinate.xy
214 Записывает в Result.TwoSidedSign значение 1
215 Записывает в Result.PrimitiveId значение GetPrimitiveId(Interpolants)
217 Ветка препроцессора — #if NEEDS_PARTICLE_LOCAL_TO_WORLD
218   Записывает в Result.Particle.ParticleToWorld значение GetPrimitiveData(Result.PrimitiveId).LocalToWorld
221 Ветка препроцессора — #if NEEDS_PARTICLE_WORLD_TO_LOCAL
222   Записывает в Result.Particle.WorldToParticle значение GetPrimitiveData(Result.PrimitiveId).WorldToLocal
225 Возвращает Result
```

<a id="sym-920123"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 228 · prototype

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0921.md#sym-920141)

<a id="sym-920124"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 229 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0921.md#sym-920132)

<a id="sym-920125"></a>

## GetMaterialVertexParameters

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 232 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,half3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST с фрагментами · строки 232–313

```
239 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
240 Записывает в Result.SceneData значение Intermediates.SceneData
242 Записывает в Result.WorldPosition значение WorldPosition
243 Если (bIsPreviousFrame)
245   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
247 Иначе
249   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
251 Записывает в Result.PositionPrimitiveSpace значение Result.PositionInstanceSpace
253 Записывает в Result.VertexColor значение Intermediates.Color
254 Записывает в Result.TangentToWorld значение Intermediates.TangentToWorld
256 Записывает в Result.PrevFrameLocalToWorld значение Intermediates.PrevLocalToWorld
258 Записывает в Result.PreSkinnedPosition значение Input.Position.xyz
259 Записывает в Result.PreSkinnedNormal значение TangentToLocal[2]
261 Объявляет — const uint NumFetchTexCoords = GeometryCollectionVF.VertexFetch_Parameters[VF_NumTexcoords_Index];
262 Ветка препроцессора — #if MANUAL_VERTEX_FETCH && NUM_MATERIAL_TEXCOORDS_VERTEX
263   Объявляет — UNROLL for (uint CoordinateIndex = 0;
264   Операция — CoordinateIndex < NUM_MATERIAL_TEXCOORDS_VERTEX
264   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
267   Объявляет — uint ClampedCoordinateIndex = min(CoordinateIndex, NumFetchTexCoords - 1);
268   Записывает в Result.TexCoords[CoordinateIndex] значение GeometryCollectionVF.VertexFetch_TexCoordBuffer[NumFetchTexCoords * (GeometryCollectionVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId) + ClampedCoordinateIndex]
270   Ветка препроцессора — #elif NUM_MATERIAL_TEXCOORDS_VERTEX
271     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 0
272       Записывает в Result.TexCoords[0] значение Input.TexCoords0.xy
274     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 1
275       Записывает в Result.TexCoords[1] значение NumFetchTexCoords > 1 ? Input.TexCoords0.zw : Result.TexCoords[0]
277     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 2
278       Записывает в Result.TexCoords[2] значение NumFetchTexCoords > 2 ? Input.TexCoords1.xy : Result.TexCoords[1]
280     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 3
281       Записывает в Result.TexCoords[3] значение NumFetchTexCoords > 3 ? Input.TexCoords1.zw : Result.TexCoords[2]
283     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 4
284       Записывает в Result.TexCoords[4] значение NumFetchTexCoords > 4 ? Input.TexCoords2.xy : Result.TexCoords[3]
286     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 5
287       Записывает в Result.TexCoords[5] значение NumFetchTexCoords > 5 ? Input.TexCoords2.zw : Result.TexCoords[4]
289     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 6
290       Записывает в Result.TexCoords[6] значение NumFetchTexCoords > 6 ? Input.TexCoords3.xy : Result.TexCoords[5]
292     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 7
293       Записывает в Result.TexCoords[7] значение NumFetchTexCoords > 7 ? Input.TexCoords3.zw : Result.TexCoords[6]
297 Ветка препроцессора — #if NEEDS_PARTICLE_LOCAL_TO_WORLD
298   Записывает в Result.Particle.ParticleToWorld значение GetPrimitiveData(Intermediates).LocalToWorld
301 Ветка препроцессора — #if NEEDS_PARTICLE_WORLD_TO_LOCAL
302   Записывает в Result.Particle.WorldToParticle значение GetPrimitiveData(Intermediates).WorldToLocal
305 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
307 Ветка препроцессора — #if ENABLE_NEW_HLSL_GENERATOR
309   Вызывает EvaluateVertexMaterialAttributes(Result)
312 Возвращает Result
```

<a id="sym-920126"></a>

## LoadTangentToLocal

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 315 · function

```
half3x3 LoadTangentToLocal(FVertexFactoryInput Input,inout float TangentSignOut)
```

AST · строки 315–342

```
317 Ветка препроцессора — #if MANUAL_VERTEX_FETCH
318   Объявляет — half3 TangentInputX = GeometryCollectionVF.VertexFetch_PackedTangentsBuffer[2 * (GeometryCollectionVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId) + 0].xyz;
319   Объявляет — half4 TangentInputZ = GeometryCollectionVF.VertexFetch_PackedTangentsBuffer[2 * (GeometryCollectionVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId) + 1].xyzw;
320   Ветка препроцессора — #else
321     Объявляет — half3 TangentInputX = Input.TangentX;
322     Объявляет — half4 TangentInputZ = Input.TangentZ;
325 Объявляет — half3 TangentX = TangentBias(TangentInputX);
326 Объявляет — half4 TangentZ = TangentBias(TangentInputZ);
328 Записывает в TangentSignOut значение TangentZ.w
331 Объявляет — half3 TangentY = cross(TangentZ.xyz, TangentX) * TangentZ.w;
336 Объявляет — half3x3 Result;
337 Записывает в Result[0] значение cross(TangentY, TangentZ.xyz) * TangentZ.w
338 Записывает в Result[1] значение TangentY
339 Записывает в Result[2] значение TangentZ.xyz
341 Возвращает Result
```

<a id="sym-920127"></a>

## CalcTangentToWorld

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 344 · function

```
half3x3 CalcTangentToWorld(half3 InvScale,half3x3 TangentToLocal,FDFMatrix LocalToWorld)
```

AST · строки 344–351

```
346 Объявляет — half3x3 LocalToWorld3x3 = DFToFloat3x3(LocalToWorld);
347 Обновляет LocalToWorld3x3[0] операцией *= с InvScale.x
348 Обновляет LocalToWorld3x3[1] операцией *= с InvScale.y
349 Обновляет LocalToWorld3x3[2] операцией *= с InvScale.z
350 Возвращает mul(TangentToLocal, LocalToWorld3x3)
```

<a id="sym-920128"></a>

## LoadTransformData

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 365 · function

```
FTransformData LoadTransformData(FSceneDataIntermediates SceneData,uint VertexId)
```

AST · строки 365–397

```
367 Объявляет — FTransformData TransformData;
368 Записывает в TransformData.SceneData значение SceneData
369 Записывает в TransformData.InvScale значение TransformData.SceneData.InstanceData.InvNonUniformScale
370 Объявляет — FDFMatrix InstanceLocalToWorld = TransformData.SceneData.InstanceData.LocalToWorld;
371 Объявляет — FDFMatrix PrevInstanceLocalToWorld = TransformData.SceneData.InstanceData.PrevLocalToWorld;
373 Ветка препроцессора — #if MANUAL_VERTEX_FETCH || USE_SHADER_BONE_TRANSFORM
374   Объявляет — uint BoneIndex = GCBoneLooseParameters.VertexFetch_BoneMapBuffer[GeometryCollectionVF.VertexFetch_Parameters[VF_VertexOffset] + VertexId];
375   Объявляет — float4x4 LocalToInstance = float4x4( float4(GCBoneLooseParameters.VertexFetch_BoneTransformBuffer[4 * BoneIndex + 0].xyz, 0.0f), float4(GCBoneLooseParameters.VertexFetch_BoneTransformBuffer[4 * BoneIndex + 1].xyz, 0.0f), float4(GCBoneLooseParameters.VertexFetch_BoneTransformBuffer[4 * BoneIndex + 2].xyz, 0.0f), float4(GCBoneLooseParameters.VertexFetch_BoneTransformBuffer[4 * BoneIndex + 3].xyz, 1.0f));
381   Записывает в TransformData.LocalToWorld значение DFMultiply(LocalToInstance, InstanceLocalToWorld)
383   Объявляет — float4x4 PrevLocalToInstance = float4x4( float4(GCBoneLooseParameters.VertexFetch_BonePrevTransformBuffer[4 * BoneIndex + 0].xyz, 0.0f), float4(GCBoneLooseParameters.VertexFetch_BonePrevTransformBuffer[4 * BoneIndex + 1].xyz, 0.0f), float4(GCBoneLooseParameters.VertexFetch_BonePrevTransformBuffer[4 * BoneIndex + 2].xyz, 0.0f), float4(GCBoneLooseParameters.VertexFetch_BonePrevTransformBuffer[4 * BoneIndex + 3].xyz, 1.0f));
389   Записывает в TransformData.PrevLocalToWorld значение DFMultiply(PrevLocalToInstance, PrevInstanceLocalToWorld)
390   Ветка препроцессора — #else
393     Записывает в TransformData.LocalToWorld значение InstanceLocalToWorld
394     Записывает в TransformData.PrevLocalToWorld значение InstanceLocalToWorld
396 Возвращает TransformData
```

<a id="sym-920129"></a>

## GetVertexFactoryIntermediates

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 399 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST с фрагментами · строки 399–423

```
401 Объявляет — FVertexFactoryIntermediates Intermediates = (FVertexFactoryIntermediates)0;
402 Записывает в Intermediates.SceneData значение VF_GPUSCENE_GET_INTERMEDIATES(Input)
404 Объявляет — FTransformData TransformData = LoadTransformData(Intermediates.SceneData, GCVF_GET_INPUT_VERTEX_ID(Input));
405 Объявляет — float DeterminantSign = Intermediates.SceneData.InstanceData.DeterminantSign;
407 Записывает в Intermediates.LocalToWorld значение TransformData.LocalToWorld
408 Записывает в Intermediates.PrevLocalToWorld значение TransformData.PrevLocalToWorld
410 Ветка препроцессора — #if MANUAL_VERTEX_FETCH
411   Записывает в Intermediates.Color значение GeometryCollectionVF.VertexFetch_ColorComponentsBuffer[(GeometryCollectionVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId) & GeometryCollectionVF.VertexFetch_Parameters[VF_ColorIndexMask_Index]]
411   Операция — FMANUALFETCH_COLOR_COMPONENT_SWIZZLE
412   Ветка препроцессора — #else
413     Записывает в Intermediates.Color значение Input.Color
413     Операция — FCOLOR_COMPONENT_SWIZZLE
416 Объявляет — float TangentSign = 1.0;
417 Записывает в Intermediates.TangentToLocal значение LoadTangentToLocal(Input, TangentSign)
418 Записывает в Intermediates.TangentToWorld значение CalcTangentToWorld(TransformData.InvScale, Intermediates.TangentToLocal, Intermediates.LocalToWorld)
420 Записывает в Intermediates.TangentToWorldSign значение TangentSign * DeterminantSign
422 Возвращает Intermediates
```

<a id="sym-920130"></a>

## VertexFactoryGetTangentToLocal

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 432 · function

```
half3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 432–435

```
434 Возвращает Intermediates.TangentToLocal
```

<a id="sym-920131"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 438 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат TransformLocalToTranslatedWorld с аргументами Input.Position.xyz, Intermediates.LocalToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–441

```
440 Возвращает TransformLocalToTranslatedWorld(Input.Position.xyz, Intermediates.LocalToWorld)
```

<a id="sym-920132"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 443 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 443–446

```
445 Возвращает Input.Position.xyz
```

<a id="sym-920133"></a>

## VertexFactoryGetRasterizedWorldPosition

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 448 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 InWorldPosition)
```

AST · строки 448–451

```
450 Возвращает InWorldPosition
```

<a id="sym-920134"></a>

## VertexFactoryGetPositionForVertexLighting

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 453 · function

```
float3 VertexFactoryGetPositionForVertexLighting(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 TranslatedWorldPosition)
```

AST · строки 453–456

```
455 Возвращает TranslatedWorldPosition
```

<a id="sym-920135"></a>

## VertexFactoryGetInterpolantsVSToPS

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 458 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST с фрагментами · строки 458–516

```
460 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
464 Записывает в Interpolants значение (FVertexFactoryInterpolantsVSToPS)0
466 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
467   Объявляет — float2 CustomizedUVs[NUM_TEX_COORD_INTERPOLATORS];
468   Вызывает GetMaterialCustomizedUVs(VertexParameters, CustomizedUVs)
469   Вызывает GetCustomInterpolators(VertexParameters, CustomizedUVs)
471   Объявляет — UNROLL for (int CoordinateIndex = 0;
472   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
472   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
474   Вызывает SetUV(Interpolants, CoordinateIndex, CustomizedUVs[CoordinateIndex])
477   Ветка препроцессора — #elif NUM_MATERIAL_TEXCOORDS_VERTEX == 0 && USE_PARTICLE_SUBUVS
478     Ветка препроцессора — #if MANUAL_VERTEX_FETCH
479       Вызывает SetUV(Interpolants, 0, GeometryCollectionVF.VertexFetch_TexCoordBuffer[GeometryCollectionVF.VertexFetch_Parameters[VF_NumTexcoords_Index] * (GeometryCollectionVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId)])
480       Ветка препроцессора — #else
481         Вызывает SetUV(Interpolants, 0, Input.TexCoords[0])
485 Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
486   Объявляет — float2 LightMapCoordinate = 0;
487   Объявляет — float2 ShadowMapCoordinate = 0;
488   Ветка препроцессора — #if MANUAL_VERTEX_FETCH
489     Объявляет — float2 LightMapCoordinateInput = GeometryCollectionVF.VertexFetch_TexCoordBuffer[GeometryCollectionVF.VertexFetch_Parameters[VF_NumTexcoords_Index] * (GeometryCollectionVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId) + GeometryCollectionVF.VertexFetch_Parameters[FV_LightMapIndex_Index]];
490     Ветка препроцессора — #else
491       Объявляет — float2 LightMapCoordinateInput = Input.LightMapCoordinate;
494   Объявляет — uint LightmapDataIndex = GetPrimitiveData(Intermediates).LightmapDataIndex + GeometryCollectionVF.LODLightmapDataIndex;
495   Объявляет — uint LightmapUVIndex = GetPrimitiveData(Intermediates).LightmapUVIndex;
497   Объявляет — float4 LightMapCoordinateScaleBias = VF_GPUSCENE_GET_LIGHTMAP_UV_SCALE_BIAS(Input, LightmapDataIndex);
498   Записывает в LightMapCoordinate значение LightMapCoordinateInput * LightMapCoordinateScaleBias.xy + LightMapCoordinateScaleBias.zw
500   Ветка препроцессора — #if STATICLIGHTING_TEXTUREMASK
501     Объявляет — float4 ShadowMapCoordinateScaleBias = VF_GPUSCENE_GET_SHADOWMAP_UV_SCALE_BIAS(Input, LightmapDataIndex);
502     Записывает в ShadowMapCoordinate значение LightMapCoordinateInput * ShadowMapCoordinateScaleBias.xy + ShadowMapCoordinateScaleBias.zw
505   Вызывает SetLightMapCoordinate(Interpolants, LightMapCoordinate, ShadowMapCoordinate)
506   Вызывает SetLightmapDataIndex(Interpolants, LightmapDataIndex)
510 Вызывает SetTangents(Interpolants, Intermediates.TangentToWorld[0], Intermediates.TangentToWorld[2], Intermediates.TangentToWorldSign)
511 Вызывает SetColor(Interpolants, Intermediates.Color)
513 Вызывает SetSceneData(Interpolants, Intermediates.SceneData)
515 Возвращает Interpolants
```

<a id="sym-920136"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 519 · function

```
float4 VertexFactoryGetWorldPosition(FPositionOnlyVertexFactoryInput Input)
```

AST · строки 519–523

```
521 Объявляет — FTransformData TransformData = LoadTransformData(VF_GPUSCENE_GET_INTERMEDIATES(Input), GCVF_GET_INPUT_VERTEX_ID(Input));
522 Возвращает TransformLocalToTranslatedWorld(Input.Position.xyz, TransformData.LocalToWorld)
```

<a id="sym-920137"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 526 · function

```
float4 VertexFactoryGetWorldPosition(FPositionAndNormalOnlyVertexFactoryInput Input)
```

AST · строки 526–530

```
528 Объявляет — FTransformData TransformData = LoadTransformData(VF_GPUSCENE_GET_INTERMEDIATES(Input), GCVF_GET_INPUT_VERTEX_ID(Input));
529 Возвращает TransformLocalToTranslatedWorld(Input.Position.xyz, TransformData.LocalToWorld)
```

<a id="sym-920138"></a>

## VertexFactoryGetWorldNormal

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 532 · function

```
float3 VertexFactoryGetWorldNormal(FPositionAndNormalOnlyVertexFactoryInput Input)
```

AST · строки 532–536

```
534 Объявляет — FTransformData TransformData = LoadTransformData(VF_GPUSCENE_GET_INTERMEDIATES(Input), GCVF_GET_INPUT_VERTEX_ID(Input));
535 Возвращает RotateLocalToWorld(Input.Position.xyz, TransformData.LocalToWorld, TransformData.InvScale).xyz
```

<a id="sym-920139"></a>

## VertexFactoryGetWorldNormal

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 538 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат индексирования Intermediates.TangentToWorld значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа Intermediates.TangentToWorld.

AST · строки 538–541

```
540 Возвращает Intermediates.TangentToWorld[2]
```

<a id="sym-920140"></a>

## VertexFactoryGetPreviousWorldPosition

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 544 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат TransformPreviousLocalPositionToTranslatedWorld с аргументами Input.Position.xyz, Intermediates.PrevLocalToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
546 Возвращает TransformPreviousLocalPositionToTranslatedWorld(Input.Position.xyz, Intermediates.PrevLocalToWorld)
```

<a id="sym-920141"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 550 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 550–553

```
552 Возвращает Input.Position.xyz
```

<a id="sym-920142"></a>

## VertexFactoryGetTranslatedPrimitiveVolumeBounds

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 555 · function

```
float4 VertexFactoryGetTranslatedPrimitiveVolumeBounds(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 555–559

```
557 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(GetPrimitiveId(Interpolants));
558 Возвращает float4(DFFastToTranslatedWorld(PrimitiveData.ObjectWorldPosition, ResolvedView.PreViewTranslation), PrimitiveData.ObjectRadius)
```

<a id="sym-920143"></a>

## VertexFactoryGetPrimitiveId

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 561 · function

```
uint VertexFactoryGetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

Возвращает результат GetPrimitiveId с аргументами Interpolants. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–564

```
563 Возвращает GetPrimitiveId(Interpolants)
```

<a id="sym-920144"></a>

## VertexFactoryGetRayTracingTextureCoordinate

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 573 · function

```
float2 VertexFactoryGetRayTracingTextureCoordinate(FVertexFactoryRayTracingInterpolants Interpolants)
```

AST · строки 573–580

```
575 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
576   Возвращает Interpolants.InterpolantsVSToPS.TexCoords[0].xy
577   Ветка препроцессора — #else // #if NUM_MATERIAL_TEXCOORDS
578     Возвращает float2(0, 0)
```

<a id="sym-920145"></a>

## VertexFactoryAssignInterpolants

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 582 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryAssignInterpolants(FVertexFactoryRayTracingInterpolants Input)
```

AST · строки 582–585

```
584 Возвращает Input.InterpolantsVSToPS
```

<a id="sym-920146"></a>

## VertexFactoryGetRayTracingInterpolants

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 587 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryGetRayTracingInterpolants(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 587–594

```
589 Объявляет — FVertexFactoryRayTracingInterpolants Interpolants;
591 Записывает в Interpolants.InterpolantsVSToPS значение VertexFactoryGetInterpolantsVSToPS(Input, Intermediates, VertexParameters)
593 Возвращает Interpolants
```

<a id="sym-920147"></a>

## VertexFactoryInterpolate

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 596 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryInterpolate(FVertexFactoryRayTracingInterpolants a,float aInterp,FVertexFactoryRayTracingInterpolants b,float bInterp)
```

AST с фрагментами · строки 596–636

```
601 Объявляет — FVertexFactoryRayTracingInterpolants O = (FVertexFactoryRayTracingInterpolants)0;
603 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
604   Записывает в O.InterpolantsVSToPS.InstanceId значение a.InterpolantsVSToPS.InstanceId
605   Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
606     Записывает в O.InterpolantsVSToPS.LightmapDataIndex значение a.InterpolantsVSToPS.LightmapDataIndex
612 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld0.xyz)
613 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld2)
614 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
615   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.Color)
617 Ветка препроцессора — #if NEEDS_PER_INSTANCE_PARAMS
618   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.PerInstanceParams)
621 Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
622   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.LightMapCoordinate)
625 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
626   Объявляет — UNROLL for (int tc = 0;
627   Операция — tc < (NUM_TEX_COORD_INTERPOLATORS + 1) / 2
627   Фрагмент с неоднозначным синтаксисом — ++tc)
629   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords[tc])
631   Ветка препроцессора — #elif USE_PARTICLE_SUBUVS
632     Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords[0])
635 Возвращает O
```

<a id="sym-920148"></a>

## LoadVertexFactoryInputForHGS

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 642 · function

```
FVertexFactoryInput LoadVertexFactoryInputForHGS(uint TriangleIndex,int VertexIndex)
```

AST · строки 642–655

```
644 Объявляет — FVertexFactoryInput Input = (FVertexFactoryInput)0;
646 Объявляет — FTriangleBaseAttributes Tri = LoadTriangleBaseAttributes(TriangleIndex);
648 Записывает в Input.VertexId значение Tri.Indices[VertexIndex]
649 Записывает в Input.Position значение float4(Tri.LocalPositions[VertexIndex], 1.0f)
652 Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, GetInstanceUserData(), 0U)
654 Возвращает Input
```

<a id="sym-920149"></a>

## GetNumRayTracingDynamicMeshVerticesIndirect

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 660 · function

```
uint GetNumRayTracingDynamicMeshVerticesIndirect()
```

AST · строки 660–663

```
662 Возвращает 0
```

<a id="sym-920150"></a>

## LoadVertexFactoryInputForDynamicUpdate

Shaders/Private/GeometryCollectionVertexFactory.ush, строка 667 · function

```
FVertexFactoryInput LoadVertexFactoryInputForDynamicUpdate(uint TriangleIndex,int VertexIndex,uint PrimitiveId,uint DrawInstanceId)
```

AST · строки 667–683

```
669 Объявляет — FVertexFactoryInput Input = (FVertexFactoryInput)0;
671 Ветка препроцессора — #if MANUAL_VERTEX_FETCH
672   Записывает в Input.VertexId значение TriangleIndex * 3 + VertexIndex
673   Объявляет — uint VertexOffset = GeometryCollectionVF.VertexFetch_Parameters[VF_VertexOffset] + Input.VertexId * 3;
674   Записывает в Input.Position.x значение GeometryCollectionVF.VertexFetch_PositionBuffer[VertexOffset + 0]
675   Записывает в Input.Position.y значение GeometryCollectionVF.VertexFetch_PositionBuffer[VertexOffset + 1]
676   Записывает в Input.Position.z значение GeometryCollectionVF.VertexFetch_PositionBuffer[VertexOffset + 2]
679 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(PrimitiveId);
680 Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, PrimitiveData.InstanceSceneDataOffset + DrawInstanceId, DrawInstanceId)
682 Возвращает Input
```

<a id="sym-920151"></a>

## GetMorphBuffer

Shaders/Private/GpuSkinCacheComputeShader.usf, строка 34 · function

```
void GetMorphBuffer(uint VertexIndex,out float3 DeltaPosition,out half3 DeltaTangentZ)
```

AST · строки 34–50

```
39 Объявляет — uint Offset = VertexIndex * (3 + 3);
41 Записывает в DeltaPosition значение float3( MorphBuffer[Offset + 0], MorphBuffer[Offset + 1], MorphBuffer[Offset + 2])
46 Записывает в DeltaTangentZ значение half3( MorphBuffer[Offset + 3], MorphBuffer[Offset + 4], MorphBuffer[Offset + 5])
```

<a id="sym-920152"></a>

## GetClothBuffer

Shaders/Private/GpuSkinCacheComputeShader.usf, строка 81 · function

```
void GetClothBuffer(uint VertexIndex,uint ClothIndexOffset,out FVertexTriangleInfluence Influences[NUM_INFLUENCES_PER_VERTEX])
```

AST с фрагментами · строки 81–99

```
83 Объявляет — const uint VertexOffset = ClothNumInfluencesPerVertex * VertexIndex + ClothIndexOffset;
84 Вызывает UNROLL_N(NUM_INFLUENCES_PER_VERTEX)
85 Цикл — for (int i = 0; i < ClothNumInfluencesPerVertex; ++i )
87   Объявляет — const uint Offset = (VertexOffset + i) * NUM_FLOAT4S_PER_VERTEX_INFLUENCE;
89   Записывает в Influences[i].PositionBaryCoordsAndDist значение ClothBuffer[Offset]
90   Записывает в Influences[i].NormalBaryCoordsAndDist значение ClothBuffer[Offset + 1]
91   Записывает в Influences[i].TangentBaryCoordsAndDist значение ClothBuffer[Offset + 2]
93   Объявляет — uint4 PackedIndices = asuint(ClothBuffer[Offset + 3]);
94   Записывает в Influences[i].SourceMeshVertIndices.yw значение (PackedIndices.xy >> 16) & 0xffff
95   Записывает в Influences[i].SourceMeshVertIndices.xz значение PackedIndices.xy & 0xffff
97   Записывает в Influences[i].Weight значение asfloat(PackedIndices[2])
```

<a id="sym-920153"></a>

## UnpackedVertex

Shaders/Private/GpuSkinCacheComputeShader.usf, строка 163 · function

```
FVertexUnpacked UnpackedVertex(uint MorphIndex,uint ClothIndex,uint ClothIndexOffset,uint VertexIndex,uint WeightOffset)
```

AST · строки 163–182

```
165 Объявляет — FVertexUnpacked Unpacked;
167 Записывает в Unpacked.TangentX значение TangentBias_SkinCache(TangentInputBuffer[2 * VertexIndex + GPUSKIN_VB_OFFSET_TANGENT_X])
168 Записывает в Unpacked.TangentZ значение TangentBias_SkinCache(TangentInputBuffer[2 * VertexIndex + GPUSKIN_VB_OFFSET_TANGENT_Z])
170 Ветка препроцессора — #if !GPUSKIN_UNLIMITED_BONE_INFLUENCE
171   Записывает в Unpacked.IndexAndWeights значение GetBlendIndicesAndWeights(InputWeightStream, WeightOffset)
174 Ветка препроцессора — #if GPUSKIN_MORPH_BLEND
175   Вызывает GetMorphBuffer(MorphIndex, Unpacked.DeltaPosition, Unpacked.DeltaTangentZ)
178 Ветка препроцессора — #if GPUSKIN_APEX_CLOTH
179   Вызывает GetClothBuffer(ClothIndex, ClothIndexOffset, Unpacked.Influences)
181 Возвращает Unpacked
```

<a id="sym-920154"></a>

## SkinPosition

Shaders/Private/GpuSkinCacheComputeShader.usf, строка 185 · function

```
float3 SkinPosition(FVertexFactoryIntermediates Intermediates)
```

AST · строки 185–192

```
187 Объявляет — float4 Position = float4(Intermediates.UnpackedPosition,1);
191 Возвращает mul( Intermediates.BlendMatrix, Position )
```

<a id="sym-920155"></a>

## UnpackU8x4

Shaders/Private/GpuSkinCommon.ush, строка 59 · function

```
uint4 UnpackU8x4(uint Packed)
```

AST · строки 59–67

```
61 Объявляет — uint4 Unpacked;
62 Записывает в Unpacked.x значение (Packed >> 0) & 0xff
63 Записывает в Unpacked.y значение (Packed >> 8) & 0xff
64 Записывает в Unpacked.z значение (Packed >> 16) & 0xff
65 Записывает в Unpacked.w значение (Packed >> 24) & 0xff
66 Возвращает Unpacked
```

<a id="sym-920156"></a>

## UnpackU8x4N

Shaders/Private/GpuSkinCommon.ush, строка 70 · function

```
half4 UnpackU8x4N(uint Packed)
```

AST · строки 70–73

```
72 Возвращает UnpackU8x4(Packed) / 255.0f
```

<a id="sym-920157"></a>

## UnpackS8x4N

Shaders/Private/GpuSkinCommon.ush, строка 76 · function

```
half4 UnpackS8x4N(uint Packed)
```

AST · строки 76–79

```
78 Возвращает UnpackU8x4(Packed) / 127.5f - 1
```

<a id="sym-920158"></a>

## PackS8x4N

Shaders/Private/GpuSkinCommon.ush, строка 83 · function

```
uint PackS8x4N(half4 Unpacked)
```

AST · строки 83–91

```
85 Объявляет — uint Packed = asuint( (uint((Unpacked.x + 1.0f) * 127.499f) << 0) | (uint((Unpacked.y + 1.0f) * 127.499f) << 8) | (uint((Unpacked.z + 1.0f) * 127.499f) << 16) | (uint((Unpacked.w + 1.0f) * 127.499f) << 24));
90 Возвращает Packed
```

<a id="sym-920159"></a>

## PackS8x3N

Shaders/Private/GpuSkinCommon.ush, строка 95 · function

```
uint PackS8x3N(half3 Unpacked)
```

AST · строки 95–102

```
97 Объявляет — uint Packed = asuint( (uint((Unpacked.x + 1.0f) * 127.499f) << 0) | (uint((Unpacked.y + 1.0f) * 127.499f) << 8) | (uint((Unpacked.z + 1.0f) * 127.499f) << 16));
101 Возвращает Packed
```

<a id="sym-920160"></a>

## GetBlendIndices

Shaders/Private/GpuSkinCommon.ush, строка 118 · function

```
int4 GetBlendIndices(Buffer<uint> InWeightBuffer,uint StreamOffset,uint ExtraInfluenceIndex)
```

AST · строки 118–131

```
120 Объявляет — int4 UnpackedBlendIndices = 0;
122 Ветка препроцессора — #if GPUSKIN_BONE_INDEX_UINT16
123   Обновляет StreamOffset операцией += с GPUSKIN_VB_OFFSET_INFLUENCEBONES + 2 * ExtraInfluenceIndex
124   Записывает в UnpackedBlendIndices.xy значение UnpackUInt2FromUInt(InWeightBuffer[StreamOffset ])
125   Записывает в UnpackedBlendIndices.zw значение UnpackUInt2FromUInt(InWeightBuffer[StreamOffset + 1])
126   Ветка препроцессора — #else // GPUSKIN_BONE_INDEX_UINT16
127     Обновляет StreamOffset операцией += с GPUSKIN_VB_OFFSET_INFLUENCEBONES + ExtraInfluenceIndex
128     Записывает в UnpackedBlendIndices значение UnpackUintToUint4(InWeightBuffer[StreamOffset])
130 Возвращает UnpackedBlendIndices
```

<a id="sym-920161"></a>

## GetBlendWeights

Shaders/Private/GpuSkinCommon.ush, строка 133 · function

```
half4 GetBlendWeights(Buffer<uint> InWeightBuffer,uint StreamOffset,uint ExtraInfluenceIndex,uint InNumBoneInfluences)
```

AST · строки 133–147

```
135 Обновляет StreamOffset операцией += с ((InNumBoneInfluences + 3) / 4) * (1 + GPUSKIN_BONE_INDEX_UINT16)
137 Объявляет — half4 UnpackedBlendWeights = 0;
138 Ветка препроцессора — #if GPUSKIN_BONE_WEIGHTS_UINT16
139   Обновляет StreamOffset операцией += с ExtraInfluenceIndex * 2
140   Записывает в UnpackedBlendWeights.xy значение UnpackUnorm2x16(InWeightBuffer[StreamOffset ])
141   Записывает в UnpackedBlendWeights.zw значение UnpackUnorm2x16(InWeightBuffer[StreamOffset + 1])
142   Ветка препроцессора — #else
143     Обновляет StreamOffset операцией += с ExtraInfluenceIndex
144     Записывает в UnpackedBlendWeights значение UnpackRGBA8(InWeightBuffer[StreamOffset])
146 Возвращает UnpackedBlendWeights
```

<a id="sym-920162"></a>

## GetBlendIndicesAndWeights

Shaders/Private/GpuSkinCommon.ush, строка 160 · function

```
FGPUSkinIndexAndWeight GetBlendIndicesAndWeights(Buffer<uint> InWeightBuffer,uint InWeightOffset)
```

AST · строки 160–195

```
162 Объявляет — FGPUSkinIndexAndWeight Out = (FGPUSkinIndexAndWeight)0;
165 Ветка препроцессора — #if GPUSKIN_BONE_INDEX_UINT16
166   Записывает в Out.BlendIndices.xy значение UnpackUInt2FromUInt(InWeightBuffer[InWeightOffset + GPUSKIN_VB_OFFSET_INFLUENCEBONES ])
167   Записывает в Out.BlendIndices.zw значение UnpackUInt2FromUInt(InWeightBuffer[InWeightOffset + GPUSKIN_VB_OFFSET_INFLUENCEBONES + 1])
168   Ветка препроцессора — #if GPUSKIN_USE_EXTRA_INFLUENCES
169     Записывает в Out.BlendIndices2.xy значение UnpackUInt2FromUInt(InWeightBuffer[InWeightOffset + GPUSKIN_VB_OFFSET_INFLUENCEBONES + 2])
170     Записывает в Out.BlendIndices2.zw значение UnpackUInt2FromUInt(InWeightBuffer[InWeightOffset + GPUSKIN_VB_OFFSET_INFLUENCEBONES + 3])
172   Ветка препроцессора — #else // GPUSKIN_BONE_INDEX_UINT16
173     Записывает в Out.BlendIndices значение UnpackUintToUint4(InWeightBuffer[InWeightOffset + GPUSKIN_VB_OFFSET_INFLUENCEBONES])
174     Ветка препроцессора — #if GPUSKIN_USE_EXTRA_INFLUENCES
175       Записывает в Out.BlendIndices2 значение UnpackUintToUint4(InWeightBuffer[InWeightOffset + GPUSKIN_VB_OFFSET_INFLUENCEBONES + 1])
180 Ветка препроцессора — #if GPUSKIN_BONE_WEIGHTS_UINT16
181   Записывает в Out.BlendWeights.xy значение UnpackUnorm2x16(InWeightBuffer[InWeightOffset + GPUSKIN_VB_OFFSET_INFLUENCEWEIGHTS ])
182   Записывает в Out.BlendWeights.zw значение UnpackUnorm2x16(InWeightBuffer[InWeightOffset + GPUSKIN_VB_OFFSET_INFLUENCEWEIGHTS + 1])
183   Ветка препроцессора — #if GPUSKIN_USE_EXTRA_INFLUENCES
184     Записывает в Out.BlendWeights2.xy значение UnpackUnorm2x16(InWeightBuffer[InWeightOffset + GPUSKIN_VB_OFFSET_INFLUENCEWEIGHTS + 2])
185     Записывает в Out.BlendWeights2.zw значение UnpackUnorm2x16(InWeightBuffer[InWeightOffset + GPUSKIN_VB_OFFSET_INFLUENCEWEIGHTS + 3])
187   Ветка препроцессора — #else // GPUSKIN_BONE_WEIGHTS_UINT16
188     Записывает в Out.BlendWeights значение UnpackRGBA8(InWeightBuffer[InWeightOffset + GPUSKIN_VB_OFFSET_INFLUENCEWEIGHTS])
189     Ветка препроцессора — #if GPUSKIN_USE_EXTRA_INFLUENCES
190       Записывает в Out.BlendWeights2 значение UnpackRGBA8(InWeightBuffer[InWeightOffset + GPUSKIN_VB_OFFSET_INFLUENCEWEIGHTS + 1])
194 Возвращает Out
```

<a id="sym-920163"></a>

## GetComputeBoneMatrixInputs

Shaders/Private/GpuSkinCommon.ush, строка 209 · function

```
FComputeBoneMatrixInputs GetComputeBoneMatrixInputs(FCompressedBoneTransformBuffer BoneMatrices)
```

AST · строки 209–218

```
211 Объявляет — FComputeBoneMatrixInputs Inputs;
212 Записывает в Inputs.BoneMatrices значение BoneMatrices
213 Записывает в Inputs.SectionBoneOffset значение 0
214 Записывает в Inputs.BoneTransformOffset значение 0
215 Записывает в Inputs.TransformStorageMode значение GPUSKIN_TRANSFORM_STORAGE_BONE_MAP
216 Записывает в Inputs.bIsRefPose значение false
217 Возвращает Inputs
```

<a id="sym-920164"></a>

## GetSkinningBoneTransformOffset

Shaders/Private/GpuSkinCommon.ush, строка 220 · function

```
uint GetSkinningBoneTransformOffset(uint TransformBufferOffset,uint InstanceOffset,uint CurrentTransformSlot,uint MaxTransformCount,bool bPreviousTransform)
```

AST · строки 220–223

```
222 Возвращает TransformBufferOffset + (InstanceOffset + (bPreviousTransform ^ CurrentTransformSlot)) * MaxTransformCount
```

<a id="sym-920165"></a>

## LoadSkinningBoneTransform

Shaders/Private/GpuSkinCommon.ush, строка 225 · function

```
FBoneMatrix LoadSkinningBoneTransform(FComputeBoneMatrixInputs Inputs,uint TransformIndex)
```

AST · строки 225–230

```
227 Объявляет — uint TransformBufferIndex = Inputs.BoneTransformOffset + Inputs.SectionBoneOffset + TransformIndex;
229 Возвращает LoadCompressedBoneTransformTransposed(Inputs.BoneMatrices, 0, TransformBufferIndex)
```

<a id="sym-920166"></a>

## ComputeBoneMatrixWithLimitedInfluences

Shaders/Private/GpuSkinCommon.ush, строка 232 · function

```
FBoneMatrix ComputeBoneMatrixWithLimitedInfluences(FComputeBoneMatrixInputs Inputs,FGPUSkinIndexAndWeight In,bool bExtraInfluences=GPUSKIN_USE_EXTRA_INFLUENCES)
```

AST · строки 232–254

```
234 Если (Inputs.bIsRefPose)
236   Возвращает FBoneMatrix(float4(1, 0, 0, 0), float4(0, 1, 0, 0), float4(0, 0, 1, 0))
239 Объявляет — FBoneMatrix BoneMatrix = In.BlendWeights.x * LoadSkinningBoneTransform(Inputs, In.BlendIndices.x);
241 Обновляет BoneMatrix операцией += с In.BlendWeights.y * LoadSkinningBoneTransform(Inputs, In.BlendIndices.y)
242 Ветка препроцессора — #if !GPUSKIN_LIMIT_2BONE_INFLUENCES
243   Обновляет BoneMatrix операцией += с In.BlendWeights.z * LoadSkinningBoneTransform(Inputs, In.BlendIndices.z)
244   Обновляет BoneMatrix операцией += с In.BlendWeights.w * LoadSkinningBoneTransform(Inputs, In.BlendIndices.w)
245   Если (bExtraInfluences)
247     Обновляет BoneMatrix операцией += с In.BlendWeights2.x * LoadSkinningBoneTransform(Inputs, In.BlendIndices2.x)
248     Обновляет BoneMatrix операцией += с In.BlendWeights2.y * LoadSkinningBoneTransform(Inputs, In.BlendIndices2.y)
249     Обновляет BoneMatrix операцией += с In.BlendWeights2.z * LoadSkinningBoneTransform(Inputs, In.BlendIndices2.z)
250     Обновляет BoneMatrix операцией += с In.BlendWeights2.w * LoadSkinningBoneTransform(Inputs, In.BlendIndices2.w)
253 Возвращает BoneMatrix
```

<a id="sym-920167"></a>

## ComputeBoneMatrixWithUnlimitedInfluences

Shaders/Private/GpuSkinCommon.ush, строка 256 · function

```
FBoneMatrix ComputeBoneMatrixWithUnlimitedInfluences(FComputeBoneMatrixInputs Inputs,Buffer<uint> InVertexWeights,uint InWeightIndexSize,uint InBlendOffsetCount)
```

AST · строки 256–306

```
258 Если (Inputs.bIsRefPose)
260   Возвращает FBoneMatrix(float4(1, 0, 0, 0), float4(0, 1, 0, 0), float4(0, 0, 1, 0))
263 Объявляет — int NumBoneInfluences = InBlendOffsetCount & 0xff;
264 Объявляет — int StreamOffset = InBlendOffsetCount >> 8;
265 Объявляет — int BoneIndexSize = InWeightIndexSize & 0xff;
266 Объявляет — int BoneWeightSize = InWeightIndexSize >> 8;
267 Объявляет — int WeightsOffset = StreamOffset + (BoneIndexSize * NumBoneInfluences);
269 Объявляет — FBoneMatrix BoneMatrix = FBoneMatrix(float4(0,0,0,0), float4(0,0,0,0), float4(0,0,0,0));
270 Цикл — for (int InfluenceIdx = 0; InfluenceIdx < NumBoneInfluences; InfluenceIdx++)
272   Объявляет — int BoneIndexOffset = StreamOffset + (BoneIndexSize * InfluenceIdx);
273   Объявляет — int BoneWeightOffset = WeightsOffset + InfluenceIdx * BoneWeightSize;
274   Объявляет — int BoneIndex = InVertexWeights[BoneIndexOffset];
275   Если (BoneIndexSize > 1)
277     Записывает в BoneIndex значение InVertexWeights[BoneIndexOffset + 1] << 8 | BoneIndex
279     Объявляет — half BoneWeight;
280     Если (BoneWeightSize > 1)
282       Записывает в BoneWeight значение half( (InVertexWeights[BoneWeightOffset + 1] << 8 | InVertexWeights[BoneWeightOffset]) / 65535.0 )
284     Иначе
286       Записывает в BoneWeight значение half(InVertexWeights[BoneWeightOffset]) / 255.0f
288     Обновляет BoneMatrix операцией += с BoneWeight * LoadSkinningBoneTransform(Inputs, BoneIndex)
290   Иначе
293     Объявляет — half BoneWeight;
294     Если (BoneWeightSize > 1)
296       Записывает в BoneWeight значение half( (InVertexWeights[BoneWeightOffset + 1] << 8 | InVertexWeights[BoneWeightOffset]) / 65535.0 )
298     Иначе
300       Записывает в BoneWeight значение half(InVertexWeights[BoneWeightOffset]) / 255.0f
302     Обновляет BoneMatrix операцией += с BoneWeight * LoadSkinningBoneTransform(Inputs, BoneIndex)
305 Возвращает BoneMatrix
```

<a id="sym-920168"></a>

## ComputeBoneMatrixWithLimitedInfluences

Shaders/Private/GpuSkinCommon.ush, строка 308 · function

```
FBoneMatrix ComputeBoneMatrixWithLimitedInfluences(FCompressedBoneTransformBuffer BoneMatrices,FGPUSkinIndexAndWeight In,bool bExtraInfluences=GPUSKIN_USE_EXTRA_INFLUENCES)
```

AST · строки 308–312

```
310 Объявляет — FComputeBoneMatrixInputs Inputs = GetComputeBoneMatrixInputs(BoneMatrices);
311 Возвращает ComputeBoneMatrixWithLimitedInfluences(Inputs, In, bExtraInfluences)
```

<a id="sym-920169"></a>

## ComputeBoneMatrixWithUnlimitedInfluences

Shaders/Private/GpuSkinCommon.ush, строка 314 · function

```
FBoneMatrix ComputeBoneMatrixWithUnlimitedInfluences(FCompressedBoneTransformBuffer BoneMatrices,Buffer<uint> InVertexWeights,uint InWeightIndexSize,uint InBlendOffsetCount)
```

AST · строки 314–318

```
316 Объявляет — FComputeBoneMatrixInputs Inputs = GetComputeBoneMatrixInputs(BoneMatrices);
317 Возвращает ComputeBoneMatrixWithUnlimitedInfluences(Inputs, InVertexWeights, InWeightIndexSize, InBlendOffsetCount)
```

<a id="sym-920170"></a>

## IsMorphTarget

Shaders/Private/GpuSkinVertexFactory.ush, строка 38 · function

```
bool IsMorphTarget()
```

AST · строки 38–46

```
40 Ветка препроцессора — #if GPUSKIN_MORPH_BLEND
41   Возвращает GPUSkinVF.bIsMorphTarget
42   Ветка препроцессора — #else
44     Возвращает false
```

<a id="sym-920171"></a>

## SetupClothVertex

Shaders/Private/GpuSkinVertexFactory.ush, строка 136 · function

```
void SetupClothVertex(uint VertexIndex,out FClothVertex ClothVertexInfluences[NUM_INFLUENCES_PER_VERTEX])
```

AST с фрагментами · строки 136–157

```
138 Объявляет — const uint MinVertexIndex = GPUSkinAPEXClothVF.GPUSkinApexClothStartIndexOffset.x;
139 Объявляет — const uint ClothIndexOffset = GPUSkinAPEXClothVF.GPUSkinApexClothStartIndexOffset.y;
140 Записывает в VertexIndex значение GPUSkinAPEXClothVF.ClothNumInfluencesPerVertex * (VertexIndex - MinVertexIndex) + ClothIndexOffset
142 Вызывает UNROLL_N(NUM_INFLUENCES_PER_VERTEX)
143 Цикл — for (int i = 0; i < GPUSkinAPEXClothVF.ClothNumInfluencesPerVertex; ++i )
145   Объявляет — const uint Offset = (VertexIndex + i) * NUM_FLOAT4S_PER_VERTEX_INFLUENCE;
147   Записывает в ClothVertexInfluences[i].BaryCoordPos значение GPUSkinAPEXClothVF.GPUSkinApexCloth[Offset]
148   Записывает в ClothVertexInfluences[i].BaryCoordNormal значение GPUSkinAPEXClothVF.GPUSkinApexCloth[Offset + 1]
149   Записывает в ClothVertexInfluences[i].BaryCoordTangent значение GPUSkinAPEXClothVF.GPUSkinApexCloth[Offset + 2]
151   Объявляет — uint4 PackedIndices = asuint(GPUSkinAPEXClothVF.GPUSkinApexCloth[Offset + 3]);
152   Записывает в ClothVertexInfluences[i].SimulIndices.yw значение (PackedIndices.xy >> 16) & 0xffff
153   Записывает в ClothVertexInfluences[i].SimulIndices.xz значение PackedIndices.xy & 0xffff
155   Записывает в ClothVertexInfluences[i].Weight значение asfloat(PackedIndices[2])
```

<a id="sym-920172"></a>

## GetUV

Shaders/Private/GpuSkinVertexFactory.ush, строка 185 · function

```
float2 GetUV(FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex)
```

AST · строки 185–189

```
187 Объявляет — float4 UVVector = Interpolants.TexCoords[UVIndex / 2];
188 Возвращает UVIndex % 2 ? UVVector.zw : UVVector.xy
```

<a id="sym-920173"></a>

## SetUV

Shaders/Private/GpuSkinVertexFactory.ush, строка 191 · function

```
void SetUV(inout FVertexFactoryInterpolantsVSToPS Interpolants,int UVIndex,float2 InValue)
```

AST с фрагментами · строки 191–202

```
193 Объявляет — FLATTEN if (UVIndex % 2)
196 Записывает в Interpolants.TexCoords[UVIndex / 2].zw значение InValue
198 Операция — else { Interpolants.TexCoords[UVIndex / 2].xy = InValue; }
```

<a id="sym-920174"></a>

## GetMaterialPixelParameters

Shaders/Private/GpuSkinVertexFactory.ush, строка 206 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST с фрагментами · строки 206–254

```
209 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
211 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
212   Объявляет — UNROLL for(int CoordinateIndex = 0;
213   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
213   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
215   Записывает в Result.TexCoords[CoordinateIndex] значение GetUV(Interpolants, CoordinateIndex)
219 Объявляет — half3 TangentToWorld0 = Interpolants.TangentToWorld0.xyz;
220 Объявляет — half4 TangentToWorld2 = Interpolants.TangentToWorld2;
221 Записывает в Result.TangentToWorld значение AssembleTangentToWorld( TangentToWorld0, TangentToWorld2 )
222 Ветка препроцессора — #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION
223   Записывает в Result.WorldVertexNormal_Center значение Interpolants.TangentToWorld2_Center.xyz
225 Записывает в Result.UnMirrored значение TangentToWorld2.w
226 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
227   Записывает в Result.VertexColor значение Interpolants.Color
228   Ветка препроцессора — #else
229     Записывает в Result.VertexColor значение 0
231 Записывает в Result.TwoSidedSign значение 1
233 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
234   Объявляет — FInstanceSceneData InstanceData = GetInstanceSceneData(Interpolants.InstanceId);
235   Записывает в Result.PrimitiveId значение InstanceData.PrimitiveId
237   Ветка препроцессора — #if USES_PER_INSTANCE_CUSTOM_DATA
238     Записывает в Result.CustomDataOffset значение InstanceData.CustomDataOffset
239     Записывает в Result.CustomDataCount значение InstanceData.CustomDataCount
241   Записывает в Result.PerInstanceRandom значение InstanceData.RandomID
243   Ветка препроцессора — #if HAS_INSTANCE_LOCAL_TO_WORLD_PS
244     Записывает в Result.InstanceLocalToWorld значение InstanceData.LocalToWorld
246   Ветка препроцессора — #if HAS_INSTANCE_WORLD_TO_LOCAL_PS
247     Записывает в Result.InstanceWorldToLocal значение InstanceData.WorldToLocal
249   Ветка препроцессора — #else
250     Записывает в Result.PrimitiveId значение 0
253 Возвращает Result
```

<a id="sym-920175"></a>

## GetPrimitiveData

Shaders/Private/GpuSkinVertexFactory.ush, строка 295 · function

```
FPrimitiveSceneData GetPrimitiveData(FVertexFactoryIntermediates Intermediates)
```

AST · строки 295–298

```
297 Возвращает Intermediates.SceneData.Primitive
```

<a id="sym-920176"></a>

## GetInstanceData

Shaders/Private/GpuSkinVertexFactory.ush, строка 300 · function

```
FInstanceSceneData GetInstanceData(FVertexFactoryIntermediates Intermediates)
```

AST · строки 300–303

```
302 Возвращает Intermediates.SceneData.InstanceData
```

<a id="sym-920177"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/GpuSkinVertexFactory.ush, строка 305 · prototype

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0921.md#sym-920203)

<a id="sym-920178"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/GpuSkinVertexFactory.ush, строка 306 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0921.md#sym-920196)

<a id="sym-920179"></a>

## GetMaterialVertexParameters

Shaders/Private/GpuSkinVertexFactory.ush, строка 309 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,float3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST · строки 309–378

```
316 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
317 Записывает в Result.SceneData значение Intermediates.SceneData
318 Записывает в Result.PrimitiveId значение Intermediates.SceneData.PrimitiveId
320 Записывает в Result.WorldPosition значение WorldPosition
321 Если (bIsPreviousFrame)
323   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
325 Иначе
327   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
329 Записывает в Result.PositionPrimitiveSpace значение Result.PositionInstanceSpace
331 Записывает в Result.VertexColor значение Intermediates.Color
333 Объявляет — float3x3 LocalToWorldNoScale = DFToFloat3x3(Intermediates.LocalToWorld);
334 Обновляет LocalToWorldNoScale[0] операцией *= с Intermediates.InvNonUniformScale.x
335 Обновляет LocalToWorldNoScale[1] операцией *= с Intermediates.InvNonUniformScale.y
336 Обновляет LocalToWorldNoScale[2] операцией *= с Intermediates.InvNonUniformScale.z
337 Записывает в Result.TangentToWorld значение mul(TangentToLocal, LocalToWorldNoScale)
339 Записывает в Result.PreSkinnedPosition значение Intermediates.UnpackedPosition.xyz
340 Записывает в Result.PreSkinnedNormal значение Input.TangentZ.xyz
341 Ветка препроцессора — #if USE_INSTANCE_CULLING
342   Записывает в Result.InstanceLocalToWorld значение Intermediates.SceneData.InstanceData.LocalToWorld
343   Записывает в Result.InstanceWorldToLocal значение Intermediates.SceneData.InstanceData.WorldToLocal
345 Ветка препроцессора — #if USES_PER_INSTANCE_CUSTOM_DATA && VF_USE_PRIMITIVE_SCENE_DATA
346   Записывает в Result.CustomDataOffset значение Intermediates.SceneData.InstanceData.CustomDataOffset
347   Записывает в Result.CustomDataCount значение Intermediates.SceneData.InstanceData.CustomDataCount
349 Записывает в Result.PerInstanceRandom значение Intermediates.SceneData.InstanceData.RandomID
350 Записывает в Result.PrevFrameLocalToWorld значение Intermediates.PrevLocalToWorld
351 Записывает в Result.bEvaluateWorldPositionOffset значение Intermediates.bEvaluateWorldPositionOffset
353 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX
355   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 0
356     Записывает в Result.TexCoords[0] значение Input.TexCoords0.xy
358   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 1
359     Записывает в Result.TexCoords[1] значение Input.TexCoords0.zw
361   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 2
362     Записывает в Result.TexCoords[2] значение Input.TexCoords1.xy
364   Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 3
365     Записывает в Result.TexCoords[3] значение Input.TexCoords1.zw
370 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
372 Ветка препроцессора — #if ENABLE_NEW_HLSL_GENERATOR
374   Вызывает EvaluateVertexMaterialAttributes(Result)
377 Возвращает Result
```

<a id="sym-920180"></a>

## IsSimulatedVertex

Shaders/Private/GpuSkinVertexFactory.ush, строка 383 · function

```
bool IsSimulatedVertex(FClothVertex Input)
```

AST · строки 383–386

```
385 Возвращает (Input.SimulIndices.w < FIXED_VERTEX_INDEX)
```

<a id="sym-920181"></a>

## GetClothSimulWeight

Shaders/Private/GpuSkinVertexFactory.ush, строка 388 · function

```
float GetClothSimulWeight(uint StaticAlpha)
```

AST · строки 388–391

```
390 Возвращает 1.0f - (StaticAlpha / 65535.0f)
```

<a id="sym-920182"></a>

## GetClothSimulPosition

Shaders/Private/GpuSkinVertexFactory.ush, строка 393 · function

```
float3 GetClothSimulPosition(int Index,bool bPrevious)
```

AST · строки 393–404

```
395 Объявляет — float3 Position;
396 Если (bPrevious)
398   Возвращает float3(GPUSkinAPEXClothVF.PreviousClothSimulVertsPositionsNormals[Index * 3], GPUSkinAPEXClothVF.PreviousClothSimulVertsPositionsNormals[Index * 3 + 1].x)
400 Иначе
402   Возвращает float3(GPUSkinAPEXClothVF.ClothSimulVertsPositionsNormals[Index * 3], GPUSkinAPEXClothVF.ClothSimulVertsPositionsNormals[Index * 3 + 1].x)
```

<a id="sym-920183"></a>

## GetClothSimulNormal

Shaders/Private/GpuSkinVertexFactory.ush, строка 406 · function

```
float3 GetClothSimulNormal(int Index,bool bPrevious)
```

AST · строки 406–417

```
408 Объявляет — float3 Normal;
409 Если (bPrevious)
411   Возвращает float3(GPUSkinAPEXClothVF.PreviousClothSimulVertsPositionsNormals[Index * 3 + 1].y, GPUSkinAPEXClothVF.PreviousClothSimulVertsPositionsNormals[Index * 3 + 2])
413 Иначе
415   Возвращает float3(GPUSkinAPEXClothVF.ClothSimulVertsPositionsNormals[Index * 3 + 1].y, GPUSkinAPEXClothVF.ClothSimulVertsPositionsNormals[Index * 3 + 2])
```

<a id="sym-920184"></a>

## ClothingPosition

Shaders/Private/GpuSkinVertexFactory.ush, строка 419 · function

```
float4 ClothingPosition(FClothVertex ClothVertexInfluences[NUM_INFLUENCES_PER_VERTEX],bool bPrevious)
```

AST с фрагментами · строки 419–489

```
421 Объявляет — int NumInfluences = 0;
422 Объявляет — float SumWeights = 0.0f;
423 Объявляет — float SimulWeight = 0.0f;
424 Объявляет — float3 AveragedSimulatedPosition = float3(0, 0, 0);
426 Объявляет — const float3 WorldScaleAbs = abs(GPUSkinAPEXClothVF.WorldScale);
428 Вызывает UNROLL_N(NUM_INFLUENCES_PER_VERTEX)
429 Цикл — for (int i = 0; i < GPUSkinAPEXClothVF.ClothNumInfluencesPerVertex; ++i )
431   Объявляет — const FClothVertex Influence = ClothVertexInfluences[i];
433   Если ( IsSimulatedVertex(Influence) )
435     Операция — ++NumInfluences
437     Объявляет — float3 A = GetClothSimulPosition(Influence.SimulIndices.x, bPrevious);
438     Объявляет — float3 B = GetClothSimulPosition(Influence.SimulIndices.y, bPrevious);
439     Объявляет — float3 C = GetClothSimulPosition(Influence.SimulIndices.z, bPrevious);
441     Объявляет — float3 NA = GetClothSimulNormal(Influence.SimulIndices.x, bPrevious);
442     Объявляет — float3 NB = GetClothSimulNormal(Influence.SimulIndices.y, bPrevious);
443     Объявляет — float3 NC = GetClothSimulNormal(Influence.SimulIndices.z, bPrevious);
445     Обновляет SimulWeight операцией += с GetClothSimulWeight(Influence.SimulIndices.w)
447     Объявляет — float Weight = 1.0f;
448     Если ( GPUSkinAPEXClothVF.ClothNumInfluencesPerVertex > 1 )
450       Записывает в Weight значение Influence.Weight
451       Обновляет SumWeights операцией += с Weight
453     Иначе
456       Записывает в Weight значение 1.0f
457       Записывает в SumWeights значение 1.0f
460     Объявляет — float3 TriangleBary = float3(Influence.BaryCoordPos.x, Influence.BaryCoordPos.y, 1.0f - Influence.BaryCoordPos.x - Influence.BaryCoordPos.y);
464     Объявляет — float3 SimPosition = TriangleBary.x * (A + NA * Influence.BaryCoordPos.w * WorldScaleAbs.x) + TriangleBary.y * (B + NB * Influence.BaryCoordPos.w * WorldScaleAbs.y) + TriangleBary.z * (C + NC * Influence.BaryCoordPos.w * WorldScaleAbs.z);
468     Обновляет AveragedSimulatedPosition операцией += с Weight * SimPosition
472 Если ( NumInfluences > 0 && SumWeights > 1e-4f )
474   Объявляет — float InvWeight = 1.0f / SumWeights;
475   Обновляет AveragedSimulatedPosition операцией *= с InvWeight
477 Иначе
479   Записывает в AveragedSimulatedPosition значение float3(0, 0, 0)
480   Записывает в SimulWeight значение 0.0f
483 Если (GPUSkinAPEXClothVF.ClothNumInfluencesPerVertex > 1)
485   Обновляет SimulWeight операцией /= с GPUSkinAPEXClothVF.ClothNumInfluencesPerVertex
488 Возвращает float4(AveragedSimulatedPosition, SimulWeight)
```

<a id="sym-920185"></a>

## UnpackedPosition

Shaders/Private/GpuSkinVertexFactory.ush, строка 496 · function

```
float3 UnpackedPosition(FVertexFactoryInput Input)
```

Возвращает результат float3 с аргументами Input.Position.xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает float3(Input.Position.xyz)
```

<a id="sym-920186"></a>

## MorphPosition

Shaders/Private/GpuSkinVertexFactory.ush, строка 506 · function

```
float3 MorphPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 506–509

```
508 Возвращает Intermediates.UnpackedPosition + Input.DeltaPosition
```

<a id="sym-920187"></a>

## MorphPreviousPosition

Shaders/Private/GpuSkinVertexFactory.ush, строка 511 · function

```
float3 MorphPreviousPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 511–526

```
513 Если (ResolvedView.FrameCounter == GPUSkinVF.MorphUpdatedFrameNumber && ResolvedView.WorldIsPaused == 0)
516   Объявляет — uint Offset = Input.VertexID * (3 + 3);
518   Объявляет — float3 PreviousDeltaPosition = float3( GPUSkinVF.PreviousMorphBuffer[Offset + 0], GPUSkinVF.PreviousMorphBuffer[Offset + 1], GPUSkinVF.PreviousMorphBuffer[Offset + 2]);
523   Возвращает Intermediates.UnpackedPosition + PreviousDeltaPosition
525 Возвращает Intermediates.UnpackedPosition + Input.DeltaPosition
```

<a id="sym-920188"></a>

## GetComputeBoneMatrixInputs

Shaders/Private/GpuSkinVertexFactory.ush, строка 529 · function

```
FComputeBoneMatrixInputs GetComputeBoneMatrixInputs(FInstanceSceneData SceneData,FCompressedBoneTransformBuffer BoneMatrices,bool bPreviousTransform)
```

AST · строки 529–539

```
531 Объявляет — FComputeBoneMatrixInputs Inputs;
532 Записывает в Inputs.BoneMatrices значение BoneMatrices
533 Записывает в Inputs.SectionBoneMap значение GPUSkinVF.SectionBoneMap
534 Записывает в Inputs.BoneTransformOffset значение GetSkinningBoneTransformOffset(GPUSkinVF.TransformBufferOffset, SceneData.SkinningData * (GPUSkinVF.bIsRefPose ? 0 : 1), GPUSkinVF.CurrentTransformSlot, GPUSkinVF.MaxTransformCount, bPreviousTransform)
535 Записывает в Inputs.TransformStorageMode значение GPUSkinVF.TransformStorageMode
536 Записывает в Inputs.SectionBoneOffset значение GPUSkinVF.SectionBoneOffset
537 Записывает в Inputs.bIsRefPose значение GPUSkinVF.bIsRefPose != 0
538 Возвращает Inputs
```

<a id="sym-920189"></a>

## CalcBoneMatrix

Shaders/Private/GpuSkinVertexFactory.ush, строка 541 · function

```
FBoneMatrix CalcBoneMatrix(FVertexFactoryInput Input,FInstanceSceneData SceneData)
```

AST · строки 541–559

```
543 Объявляет — FComputeBoneMatrixInputs BoneMatrixInputs = GetComputeBoneMatrixInputs(SceneData, GPUSkinVF.BoneMatrices, false);
545 Ветка препроцессора — #if GPUSKIN_UNLIMITED_BONE_INFLUENCE
546   Возвращает ComputeBoneMatrixWithUnlimitedInfluences(BoneMatrixInputs, GPUSkinVF.InputWeightStream, GPUSkinVF.InputWeightIndexSize, Input.BlendOffsetCount)
547   Ветка препроцессора — #else
548     Объявляет — const bool bHasExtraInfluences = GPUSkinVF.NumBoneInfluencesParam > MAX_INFLUENCES_PER_STREAM;
549     Объявляет — FGPUSkinIndexAndWeight In = (FGPUSkinIndexAndWeight)0;
550     Записывает в In.BlendIndices значение Input.BlendIndices
551     Записывает в In.BlendWeights значение Input.BlendWeights
552     Если (bHasExtraInfluences)
554       Записывает в In.BlendIndices2 значение Input.BlendIndicesExtra
555       Записывает в In.BlendWeights2 значение Input.BlendWeightsExtra
557     Возвращает ComputeBoneMatrixWithLimitedInfluences(BoneMatrixInputs, In, bHasExtraInfluences)
```

<a id="sym-920190"></a>

## CalcPreviousBoneMatrix

Shaders/Private/GpuSkinVertexFactory.ush, строка 561 · function

```
FBoneMatrix CalcPreviousBoneMatrix(FVertexFactoryInput Input,FInstanceSceneData SceneData)
```

AST · строки 561–579

```
563 Объявляет — FComputeBoneMatrixInputs BoneMatrixInputs = GetComputeBoneMatrixInputs(SceneData, GPUSkinVF.PreviousBoneMatrices, true);
565 Ветка препроцессора — #if GPUSKIN_UNLIMITED_BONE_INFLUENCE
566   Возвращает ComputeBoneMatrixWithUnlimitedInfluences(BoneMatrixInputs, GPUSkinVF.InputWeightStream, GPUSkinVF.InputWeightIndexSize, Input.BlendOffsetCount)
567   Ветка препроцессора — #else
568     Объявляет — const bool bHasExtraInfluences = GPUSkinVF.NumBoneInfluencesParam > MAX_INFLUENCES_PER_STREAM;
569     Объявляет — FGPUSkinIndexAndWeight In = (FGPUSkinIndexAndWeight)0;
570     Записывает в In.BlendIndices значение Input.BlendIndices
571     Записывает в In.BlendWeights значение Input.BlendWeights
572     Если (bHasExtraInfluences)
574       Записывает в In.BlendIndices2 значение Input.BlendIndicesExtra
575       Записывает в In.BlendWeights2 значение Input.BlendWeightsExtra
577     Возвращает ComputeBoneMatrixWithLimitedInfluences(BoneMatrixInputs, In, bHasExtraInfluences)
```

<a id="sym-920191"></a>

## SkinPosition

Shaders/Private/GpuSkinVertexFactory.ush, строка 582 · function

```
float3 SkinPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 582–601

```
584 Объявляет — float3 Position;
585 Если (IsMorphTarget())
587   Ветка препроцессора — #if GPUSKIN_MORPH_BLEND
588     Записывает в Position значение MorphPosition(Input, Intermediates)
591 Иначе
593   Записывает в Position значение Intermediates.UnpackedPosition
598 Записывает в Position значение mul(Intermediates.BlendMatrix, float4(Position, 1))
600 Возвращает Position
```

<a id="sym-920192"></a>

## SkinPreviousPosition

Shaders/Private/GpuSkinVertexFactory.ush, строка 604 · function

```
float3 SkinPreviousPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 604–637

```
606 Объявляет — float3 Position;
607 Если (IsMorphTarget())
609   Ветка препроцессора — #if GPUSKIN_MORPH_BLEND
610     Записывает в Position значение MorphPreviousPosition(Input, Intermediates)
613 Иначе
615   Записывает в Position значение Intermediates.UnpackedPosition
618 Объявляет — FBoneMatrix BlendMatrix = Intermediates.BlendMatrix;
621 Если (GPUSkinVF.BoneUpdatedFrameNumber == ~0u || (ResolvedView.FrameCounter == GPUSkinVF.BoneUpdatedFrameNumber && ResolvedView.WorldIsPaused == 0))
623   Ветка препроцессора — #if defined(IS_VELOCITY_SHADER) && STEREO_MOTION_VECTORS
624     Объявляет — FBoneMatrix PrevBlendMatrix = CalcPreviousBoneMatrix(Input, Intermediates.SceneData.InstanceData);
625     Если (IsSmoothRotation(PrevBlendMatrix._11_21_31, PrevBlendMatrix._12_22_32, BlendMatrix._11_21_31, BlendMatrix._12_22_32))
626       Записывает в BlendMatrix значение PrevBlendMatrix
627     Ветка препроцессора — #else
628       Записывает в BlendMatrix значение CalcPreviousBoneMatrix(Input, Intermediates.SceneData.InstanceData)
634 Записывает в Position значение mul(BlendMatrix, float4(Position, 1))
636 Возвращает Position
```

<a id="sym-920193"></a>

## SkinTangents

Shaders/Private/GpuSkinVertexFactory.ush, строка 639 · function

```
float3x3 SkinTangents(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 639–769

```
641 Объявляет — float3x3 TangentToLocal;
645 Объявляет — half3 LocalTangentX = Input.TangentX;
647 Объявляет — half4 LocalTangentZ = Input.TangentZ;
649 Ветка препроцессора — #if GPUSKIN_APEX_CLOTH
650   Объявляет — float TempClothBlendWeight = 0.0f;
651   Объявляет — float3x3 ClothTangent = float3x3(1,0,0, 0,1,0, 0,0,1);
652   Если (GPUSkinAPEXClothVF.bEnabled && IsSimulatedVertex(Intermediates.ClothVertexInfluences[0]))
654     Записывает в TempClothBlendWeight значение GPUSkinAPEXClothVF.ClothBlendWeight
655     Объявляет — bool bPrevious = false;
657     Объявляет — float3 NormalPosition = float3(0,0,0);
658     Объявляет — float3 TangentPosition = float3(0,0,0);
659     Объявляет — int NumInfluences = 0;
660     Объявляет — float SumWeights = 0.0;
661     Объявляет — float SimulWeight = 0.0;
663     Объявляет — const float3 WorldScaleAbs = abs(GPUSkinAPEXClothVF.WorldScale);
665     Цикл — for (int i = 0; i < GPUSkinAPEXClothVF.ClothNumInfluencesPerVertex; ++i )
667       Объявляет — const FClothVertex Influence = Intermediates.ClothVertexInfluences[i];
669       Если ( IsSimulatedVertex(Influence) )
671         Операция — ++NumInfluences
672         Записывает в TempClothBlendWeight значение GPUSkinAPEXClothVF.ClothBlendWeight
674         Объявляет — float3 A = GetClothSimulPosition(Influence.SimulIndices.x, bPrevious);
675         Объявляет — float3 B = GetClothSimulPosition(Influence.SimulIndices.y, bPrevious);
676         Объявляет — float3 C = GetClothSimulPosition(Influence.SimulIndices.z, bPrevious);
678         Объявляет — float3 NA = GetClothSimulNormal(Influence.SimulIndices.x, bPrevious);
679         Объявляет — float3 NB = GetClothSimulNormal(Influence.SimulIndices.y, bPrevious);
680         Объявляет — float3 NC = GetClothSimulNormal(Influence.SimulIndices.z, bPrevious);
682         Обновляет SimulWeight операцией += с GetClothSimulWeight(Influence.SimulIndices.w)
684         Объявляет — float Weight = 1.0f;
685         Если ( GPUSkinAPEXClothVF.ClothNumInfluencesPerVertex > 1 )
688           Записывает в Weight значение Influence.Weight
689           Обновляет SumWeights операцией += с Weight
691         Иначе
694           Записывает в Weight значение 1.0f
695           Записывает в SumWeights значение 1.0f
698         Обновляет NormalPosition операцией += с Weight * (Influence.BaryCoordNormal.x * (A + NA * Influence.BaryCoordNormal.w * WorldScaleAbs.x) + Influence.BaryCoordNormal.y * (B + NB * Influence.BaryCoordNormal.w * WorldScaleAbs.y) + Influence.BaryCoordNormal.z * (C + NC * Influence.BaryCoordNormal.w * WorldScaleAbs.z))
702         Обновляет TangentPosition операцией += с Weight * (Influence.BaryCoordTangent.x * (A + NA * Influence.BaryCoordTangent.w * WorldScaleAbs.x) + Influence.BaryCoordTangent.y * (B + NB * Influence.BaryCoordTangent.w * WorldScaleAbs.y) + Influence.BaryCoordTangent.z * (C + NC * Influence.BaryCoordTangent.w * WorldScaleAbs.z))
708     Если (GPUSkinAPEXClothVF.ClothNumInfluencesPerVertex > 1)
710       Обновляет SimulWeight операцией /= с GPUSkinAPEXClothVF.ClothNumInfluencesPerVertex
713     Если ( NumInfluences > 0 && SumWeights > 1e-4f )
715       Объявляет — float InvWeight = 1.0f / SumWeights;
716       Обновляет TangentPosition операцией *= с InvWeight
717       Обновляет NormalPosition операцией *= с InvWeight
719       Записывает в TangentToLocal[0] значение normalize(TangentPosition - Intermediates.SimulatedPosition.xyz)
720       Записывает в TangentToLocal[2] значение normalize(NormalPosition - Intermediates.SimulatedPosition.xyz)
723       Записывает в TangentToLocal[0] значение mul(float4(TangentToLocal[0], 0.0f), GPUSkinAPEXClothVF.ClothToLocal).xyz
724       Записывает в TangentToLocal[2] значение mul(float4(TangentToLocal[2], 0.0f), GPUSkinAPEXClothVF.ClothToLocal).xyz
728       Записывает в TangentToLocal[1] значение cross(TangentToLocal[2], TangentToLocal[0]) * LocalTangentZ.w
730       Записывает в ClothTangent значение TangentToLocal
732     Иначе
734       Записывает в SimulWeight значение 0.0f
737     Обновляет TempClothBlendWeight операцией *= с SimulWeight
739   Ветка препроцессора — #else
740     Если (IsMorphTarget())
742       Ветка препроцессора — #if GPUSKIN_MORPH_BLEND
744         Записывает в LocalTangentZ.xyz значение normalize(LocalTangentZ.xyz + Input.DeltaTangentZ)
747         Записывает в LocalTangentX значение normalize(LocalTangentX - dot(LocalTangentX, LocalTangentZ.xyz) * LocalTangentZ.xyz)
755 Записывает в TangentToLocal[0] значение normalize(mul( Intermediates.BlendMatrix, float4(LocalTangentX, 0) ))
756 Записывает в TangentToLocal[2] значение normalize(mul( Intermediates.BlendMatrix, float4(LocalTangentZ.xyz, 0) ))
760 Записывает в TangentToLocal[1] значение normalize(cross(TangentToLocal[2], TangentToLocal[0]) * LocalTangentZ.w)
762 Ветка препроцессора — #if GPUSKIN_APEX_CLOTH
763   Если (GPUSkinAPEXClothVF.bEnabled)
765     Возвращает ClothTangent * TempClothBlendWeight + TangentToLocal * (1.0f - TempClothBlendWeight)
768 Возвращает TangentToLocal
```

<a id="sym-920194"></a>

## GetVertexFactoryIntermediates

Shaders/Private/GpuSkinVertexFactory.ush, строка 771 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST с фрагментами · строки 771–827

```
773 Объявляет — FVertexFactoryIntermediates Intermediates;
774 Записывает в Intermediates.SceneData значение VF_GPUSCENE_GET_INTERMEDIATES(Input)
775 Записывает в Intermediates.InvNonUniformScale значение GetInstanceData(Intermediates).InvNonUniformScale
776 Записывает в Intermediates.DeterminantSign значение GetInstanceData(Intermediates).DeterminantSign
777 Записывает в Intermediates.LocalToWorld значение GetInstanceData(Intermediates).LocalToWorld
778 Записывает в Intermediates.WorldToLocal значение GetInstanceData(Intermediates).WorldToLocal
779 Записывает в Intermediates.PrevLocalToWorld значение GetInstanceData(Intermediates).PrevLocalToWorld
780 Записывает в Intermediates.UnpackedPosition значение UnpackedPosition(Input)
783 Записывает в Intermediates.bEvaluateWorldPositionOffset значение true
784 Ветка препроцессора — #if USE_INSTANCE_CULLING
785   Записывает в Intermediates.bEvaluateWorldPositionOffset значение (Intermediates.SceneData.CullingFlags & INSTANCE_CULLING_FLAG_EVALUATE_WPO) != 0
786   Ветка препроцессора — #elif USES_WORLD_POSITION_OFFSET && !ALWAYS_EVALUATE_WORLD_POSITION_OFFSET && (FEATURE_LEVEL > FEATURE_LEVEL_ES3_1)
788     Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(Intermediates);
789     Объявляет — const bool bPrimEvalWPO = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_EVALUATE_WORLD_POSITION_OFFSET) != 0;
790     Объявляет — const bool bWPODisableDistance = (PrimitiveData.Flags & PRIMITIVE_SCENE_DATA_FLAG_WPO_DISABLE_DISTANCE) != 0;
793     Объявляет — const float InstanceViewDistSq = length2(DFFastToTranslatedWorld(PrimitiveData.ObjectWorldPosition, ResolvedView.PreViewTranslation));
795     Если (!bPrimEvalWPO || (bWPODisableDistance && InstanceViewDistSq >= PrimitiveData.InstanceWPODisableDistanceSquared))
797       Записывает в Intermediates.bEvaluateWorldPositionOffset значение false
802 Ветка препроцессора — #if GPUSKIN_APEX_CLOTH
803   Если (GPUSkinAPEXClothVF.bEnabled)
805     Вызывает SetupClothVertex(Input.VertexID, Intermediates.ClothVertexInfluences)
806     Если ( IsSimulatedVertex(Intermediates.ClothVertexInfluences[0]) )
808       Записывает в Intermediates.SimulatedPosition значение ClothingPosition(Intermediates.ClothVertexInfluences, false)
809       Записывает в Intermediates.PreviousSimulatedPosition значение ClothingPosition(Intermediates.ClothVertexInfluences, true)
811     Иначе
813       Записывает в Intermediates.PreviousSimulatedPosition значение Intermediates.SimulatedPosition = float4(Intermediates.UnpackedPosition, 0.0f)
818 Записывает в Intermediates.BlendMatrix значение CalcBoneMatrix(Input, Intermediates.SceneData.InstanceData)
821 Записывает в Intermediates.TangentToLocal значение SkinTangents(Input, Intermediates)
824 Записывает в Intermediates.Color значение Input.Color
824 Операция — FCOLOR_COMPONENT_SWIZZLE
826 Возвращает Intermediates
```

<a id="sym-920195"></a>

## VertexFactoryGetTangentToLocal

Shaders/Private/GpuSkinVertexFactory.ush, строка 835 · function

```
float3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 835–838

```
837 Возвращает Intermediates.TangentToLocal
```

<a id="sym-920196"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/GpuSkinVertexFactory.ush, строка 840 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 840–852

```
842 Объявляет — float3 SkinnedPosition = SkinPosition(Input, Intermediates);
843 Ветка препроцессора — #if GPUSKIN_APEX_CLOTH
844   Если (GPUSkinAPEXClothVF.bEnabled && IsSimulatedVertex(Intermediates.ClothVertexInfluences[0]))
847     Объявляет — float4 TransformedSimulatedPos = mul(float4(Intermediates.SimulatedPosition.xyz, 1), GPUSkinAPEXClothVF.ClothToLocal);
848     Записывает в SkinnedPosition значение lerp(SkinnedPosition, TransformedSimulatedPos.xyz, GPUSkinAPEXClothVF.ClothBlendWeight * Intermediates.SimulatedPosition.w)
851 Возвращает SkinnedPosition
```

<a id="sym-920197"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/GpuSkinVertexFactory.ush, строка 854 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 854–857

```
856 Возвращает TransformLocalToTranslatedWorld(VertexFactoryGetInstanceSpacePosition(Input, Intermediates), Intermediates.LocalToWorld)
```

<a id="sym-920198"></a>

## VertexFactoryGetRasterizedWorldPosition

Shaders/Private/GpuSkinVertexFactory.ush, строка 859 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 InWorldPosition)
```

AST · строки 859–862

```
861 Возвращает InWorldPosition
```

<a id="sym-920199"></a>

## VertexFactoryGetPositionForVertexLighting

Shaders/Private/GpuSkinVertexFactory.ush, строка 864 · function

```
float3 VertexFactoryGetPositionForVertexLighting(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 TranslatedWorldPosition)
```

AST · строки 864–867

```
866 Возвращает TranslatedWorldPosition
```

<a id="sym-920200"></a>

## CalcTangentToWorld

Shaders/Private/GpuSkinVertexFactory.ush, строка 869 · function

```
void CalcTangentToWorld(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,out float3 TangentToWorld0,out float4 TangentToWorld2)
```

AST · строки 869–883

```
871 Объявляет — float3x3 LocalToWorld = DFToFloat3x3(Intermediates.LocalToWorld);
874 Объявляет — half3 InvScale = Intermediates.InvNonUniformScale;
875 Обновляет LocalToWorld[0] операцией *= с InvScale.x
876 Обновляет LocalToWorld[1] операцией *= с InvScale.y
877 Обновляет LocalToWorld[2] операцией *= с InvScale.z
879 Объявляет — float3x3 TangentToWorld = mul(Intermediates.TangentToLocal, LocalToWorld);
881 Записывает в TangentToWorld0 значение TangentToWorld[0]
882 Записывает в TangentToWorld2 значение float4(TangentToWorld[2], Input.TangentZ.w * Intermediates.DeterminantSign)
```

<a id="sym-920201"></a>

## VertexFactoryGetWorldNormal

Shaders/Private/GpuSkinVertexFactory.ush, строка 885 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 885–892

```
887 Объявляет — float3 TangentToWorld0;
888 Объявляет — float4 TangentToWorld2;
889 Вызывает CalcTangentToWorld(Input, Intermediates, TangentToWorld0, TangentToWorld2)
891 Возвращает TangentToWorld2.xyz
```

<a id="sym-920202"></a>

## VertexFactoryGetInterpolantsVSToPS

Shaders/Private/GpuSkinVertexFactory.ush, строка 894 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST с фрагментами · строки 894–935

```
896 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
897 Записывает в Interpolants значение (FVertexFactoryInterpolantsVSToPS)0
899 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
900   Объявляет — float2 CustomizedUVs[NUM_TEX_COORD_INTERPOLATORS];
903   Записывает в CustomizedUVs[NUM_TEX_COORD_INTERPOLATORS - 1] значение float2(0, 0)
905   Вызывает GetMaterialCustomizedUVs(VertexParameters, CustomizedUVs)
906   Вызывает GetCustomInterpolators(VertexParameters, CustomizedUVs)
908   Объявляет — UNROLL for (int CoordinateIndex = 0;
909   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
909   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
911   Вызывает SetUV(Interpolants, CoordinateIndex, CustomizedUVs[CoordinateIndex])
915 Записывает в Interpolants.TangentToWorld0.w значение 0
916 Вызывает CalcTangentToWorld(Input, Intermediates, Interpolants.TangentToWorld0.xyz, Interpolants.TangentToWorld2)
917 Ветка препроцессора — #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION
918   Записывает в Interpolants.TangentToWorld2_Center значение Interpolants.TangentToWorld2
921 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
922   Записывает в Interpolants.Color значение Intermediates.Color
925 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
926   Ветка препроцессора — #if SHADER_USES_PRIMITIVE_UBO
928     Записывает в Interpolants.InstanceId значение Intermediates.SceneData.PrimitiveId
929     Ветка препроцессора — #else
930       Записывает в Interpolants.InstanceId значение Intermediates.SceneData.InstanceId
934 Возвращает Interpolants
```

<a id="sym-920203"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/GpuSkinVertexFactory.ush, строка 938 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 938–950

```
940 Объявляет — float3 PrevSkinnedPosition = SkinPreviousPosition(Input, Intermediates);
941 Ветка препроцессора — #if GPUSKIN_APEX_CLOTH
942   Если (GPUSkinAPEXClothVF.bEnabled && IsSimulatedVertex(Intermediates.ClothVertexInfluences[0]))
945     Объявляет — float4 PrevTransformedSimulatedPos = mul(float4(Intermediates.PreviousSimulatedPosition.xyz, 1), GPUSkinAPEXClothVF.PreviousClothToLocal);
946     Записывает в PrevSkinnedPosition значение lerp(PrevSkinnedPosition, PrevTransformedSimulatedPos.xyz, GPUSkinAPEXClothVF.ClothBlendWeight * Intermediates.PreviousSimulatedPosition.w)
949 Возвращает PrevSkinnedPosition
```

<a id="sym-920204"></a>

## VertexFactoryGetPreviousWorldPosition

Shaders/Private/GpuSkinVertexFactory.ush, строка 953 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 953–957

```
955 Объявляет — float3 PrevSkinnedPosition = VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates);
956 Возвращает TransformPreviousLocalPositionToTranslatedWorld(PrevSkinnedPosition, Intermediates.PrevLocalToWorld)
```

<a id="sym-920205"></a>

## VertexFactoryGetRayTracingTextureCoordinate

Shaders/Private/GpuSkinVertexFactory.ush, строка 961 · function

```
float2 VertexFactoryGetRayTracingTextureCoordinate(FVertexFactoryRayTracingInterpolants Interpolants)
```

AST · строки 961–968

```
963 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
964   Возвращает Interpolants.InterpolantsVSToPS.TexCoords[0].xy
965   Ветка препроцессора — #else // #if NUM_MATERIAL_TEXCOORDS
966     Возвращает float2(0,0)
```

<a id="sym-920206"></a>

## VertexFactoryAssignInterpolants

Shaders/Private/GpuSkinVertexFactory.ush, строка 970 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryAssignInterpolants(FVertexFactoryRayTracingInterpolants Input)
```

AST · строки 970–973

```
972 Возвращает Input.InterpolantsVSToPS
```

<a id="sym-920207"></a>

## VertexFactoryGetRayTracingInterpolants

Shaders/Private/GpuSkinVertexFactory.ush, строка 975 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryGetRayTracingInterpolants(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 975–982

```
977 Объявляет — FVertexFactoryRayTracingInterpolants Interpolants;
979 Записывает в Interpolants.InterpolantsVSToPS значение VertexFactoryGetInterpolantsVSToPS(Input, Intermediates, VertexParameters)
981 Возвращает Interpolants
```

<a id="sym-920208"></a>

## VertexFactoryInterpolate

Shaders/Private/GpuSkinVertexFactory.ush, строка 984 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryInterpolate(FVertexFactoryRayTracingInterpolants a,float aInterp,FVertexFactoryRayTracingInterpolants b,float bInterp)
```

AST с фрагментами · строки 984–1011

```
989 Объявляет — FVertexFactoryRayTracingInterpolants O = (FVertexFactoryRayTracingInterpolants)0;
991 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld0.xyz)
992 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld2)
993 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
994   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.Color)
997 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
998   Объявляет — UNROLL // TexCoords in VSToPS are a float4 array with 2 coords packed together for(int tc = 0;
1000   Операция — tc < (NUM_TEX_COORD_INTERPOLATORS+1)/2
1000   Фрагмент с неоднозначным синтаксисом — ++tc)
1002   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords[tc])
1006 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
1007   Записывает в O.InterpolantsVSToPS.InstanceId значение a.InterpolantsVSToPS.InstanceId
1010 Возвращает O
```

<a id="sym-920209"></a>

## VertexFactoryGetTranslatedPrimitiveVolumeBounds

Shaders/Private/GpuSkinVertexFactory.ush, строка 1014 · function

```
float4 VertexFactoryGetTranslatedPrimitiveVolumeBounds(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 1014–1017

```
1016 Возвращает 0
```

<a id="sym-920210"></a>

## VertexFactoryGetPrimitiveId

Shaders/Private/GpuSkinVertexFactory.ush, строка 1019 · function

```
uint VertexFactoryGetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 1019–1032

```
1021 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
1022   Ветка препроцессора — #if SHADER_USES_PRIMITIVE_UBO
1024     Возвращает Interpolants.InstanceId
1025     Ветка препроцессора — #else
1026       Объявляет — FInstanceSceneData InstanceData = GetInstanceSceneData(Interpolants.InstanceId);
1027       Возвращает InstanceData.PrimitiveId
1029   Ветка препроцессора — #else // VF_USE_PRIMITIVE_SCENE_DATA
1030     Возвращает 0
```

<a id="sym-920211"></a>

## ComputeTileOffset

Shaders/Private/HTileEncoding.ush, строка 13 · function

```
uint ComputeTileOffset(uint2 PixelPos,uint PixelsWide,uint PlatformConfig)
```

AST · строки 13–16

```
15 Возвращает 0
```

<a id="sym-920212"></a>

## EncodeTileMinMaxDepth

Shaders/Private/HTileEncoding.ush, строка 27 · function

```
uint EncodeTileMinMaxDepth(float MinDepth,float MaxDepth)
```

AST · строки 27–42

```
30 Ветка препроцессора — #if COMPILER_SUPPORTS_PACK_INTRINSICS
31   Объявляет — const uint HTileValue = PackFloat32ToUNorm16(MinDepth - 0.5 / 65535.0, MaxDepth + 3.5 / 65535.0);
33   Ветка препроцессора — #else
34     Объявляет — const float MaxDepthRange = float((1 << 14) - 1);
35     Объявляет — const uint ZMin = uint(floor(MinDepth * MaxDepthRange));
36     Объявляет — const uint ZMax = uint( ceil(MaxDepth * MaxDepthRange));
37     Объявляет — const uint HTileValue = (ZMin << 18) | (ZMax << 4);
41 Возвращает BitFieldInsertU32(BitFieldMaskU32(14, 18), HTileValue, HTileValue << 2) | HTILE_ZMASK_EXPANDED
```

<a id="sym-920213"></a>

## EncodeZRangeDelta

Shaders/Private/HTileEncoding.ush, строка 44 · function

```
uint EncodeZRangeDelta(uint ZBase,uint ZOther)
```

AST · строки 44–61

```
46 Объявляет — uint Delta = abs(int(ZBase) - int(ZOther));
47 Если (Delta < 16u)
49   Возвращает Delta
52 Объявляет — const uint LeadingZeros = (31u - firstbithigh(Delta)) - 18u;
53 Если (LeadingZeros >= 8)
55   Возвращает ((11u - LeadingZeros) << 3u) | ((Delta >> (10u - LeadingZeros)) & 7u)
57 Иначе
59   Возвращает ((15u - LeadingZeros) << 2u) | ((Delta >> (11u - LeadingZeros)) & 3u)
```

<a id="sym-920214"></a>

## EncodeTileStencilZBaseDelta

Shaders/Private/HTileEncoding.ush, строка 63 · function

```
uint EncodeTileStencilZBaseDelta(float MinDepth,float MaxDepth,uint XX,uint SMem,uint SR0,uint SR1,bool bZCompareGE)
```

AST · строки 63–84

```
65 Объявляет — const float MaxDepthRange = float((1 << 14) - 1);
67 Объявляет — const uint ZMask = HTILE_ZMASK_EXPANDED;
68 Объявляет — const uint ZMin = uint(floor(MinDepth * MaxDepthRange));
69 Объявляет — const uint ZMax = uint( ceil(MaxDepth * MaxDepthRange));
72 Объявляет — const uint ZBase = select(bZCompareGE, ZMax, ZMin);
73 Объявляет — const uint ZDelta = EncodeZRangeDelta(ZMin, ZMax);
75 Объявляет — uint HTileValue = 0;
76 Обновляет HTileValue операцией |= с ZMask
77 Обновляет HTileValue операцией |= с (SR0 << 4)
78 Обновляет HTileValue операцией |= с (SR1 << 6)
79 Обновляет HTileValue операцией |= с (SMem << 8)
80 Обновляет HTileValue операцией |= с (XX << 10)
81 Обновляет HTileValue операцией |= с (ZDelta << 12)
82 Обновляет HTileValue операцией |= с (ZBase << 18)
83 Возвращает HTileValue
```

<a id="sym-920215"></a>

## DecodeDepthDelta

Shaders/Private/HTileEncoding.ush, строка 87 · function

```
uint DecodeDepthDelta(uint DeltaZ)
```

AST · строки 87–113

```
102 Объявляет — const bool TwoBitDelta = BitFieldExtractU32(DeltaZ, 1, 5);
103 Объявляет — const uint DeltaBits = TwoBitDelta ? 2 : 3;
104 Объявляет — const uint Delta = BitFieldExtractU32(DeltaZ, DeltaBits, 0);
105 Объявляет — const uint Code = BitFieldExtractU32(DeltaZ, 3, DeltaBits);
107 Объявляет — const uint LeadingOne = Code + (TwoBitDelta ? 6 : 2);
108 Объявляет — const uint Ones = (1u << (LeadingOne + 1)) - 1;
109 Объявляет — const uint DeltaStart = (LeadingOne >= DeltaBits) ? (LeadingOne - DeltaBits) : 0;
111 Объявляет — const uint Mask = BitFieldMaskU32(DeltaBits, DeltaStart);
112 Возвращает BitFieldInsertU32(Mask, Delta << DeltaStart, Ones)
```

<a id="sym-920216"></a>

## DecodeTileMinMax

Shaders/Private/HTileEncoding.ush, строка 116 · function

```
uint2 DecodeTileMinMax(uint HTileValue,bool HiStencil,bool CompareMinZ)
```

AST · строки 116–138

```
118 Объявляет — uint MinZ;
119 Объявляет — uint MaxZ;
121 Если (HiStencil)
123   Объявляет — const uint ZBase = BitFieldExtractU32(HTileValue, 14, 18);
124   Объявляет — const uint ZDelta = BitFieldExtractU32(HTileValue, 6, 12);
127   Записывает в MinZ значение CompareMinZ ? (ZBase - DecodeDepthDelta(ZDelta)) : ZBase
128   Записывает в MaxZ значение CompareMinZ ? ZBase : (ZBase + DecodeDepthDelta(ZDelta))
130 Иначе
133   Записывает в MinZ значение BitFieldExtractU32(HTileValue, 14, 4)
134   Записывает в MaxZ значение BitFieldExtractU32(HTileValue, 14, 18)
137 Возвращает uint2(MinZ, MaxZ)
```

<a id="sym-920217"></a>

## ExtractTileHiStencil

Shaders/Private/HTileEncoding.ush, строка 141 · function

```
uint2 ExtractTileHiStencil(uint HTileValue,bool HiStencil)
```

AST · строки 141–158

```
143 Объявляет — uint HiStencil0;
144 Объявляет — uint HiStencil1;
146 Если (HiStencil)
148   Записывает в HiStencil0 значение BitFieldExtractU32(HTileValue, 2, 4)
149   Записывает в HiStencil1 значение BitFieldExtractU32(HTileValue, 2, 6)
151 Иначе
153   Записывает в HiStencil0 значение 0
154   Записывает в HiStencil1 значение 0
157 Возвращает uint2(HiStencil0, HiStencil1)
```

<a id="sym-920218"></a>

## GetZPlaneCount

Shaders/Private/HTileEncoding.ush, строка 160 · function

```
uint GetZPlaneCount(uint ZMask)
```

AST · строки 160–174

```
162 Объявляет — uint PlaneCount = ZMask;
164 Если (PlaneCount >= 11u)
166   Обновляет PlaneCount операцией += с 2u
168 Иначе
168   Если (PlaneCount >= 9u)
170     Операция — ++PlaneCount
173 Возвращает PlaneCount
```

<a id="sym-920219"></a>

## PackZLayout

Shaders/Private/HTileEncoding.ush, строка 177 · function

```
uint PackZLayout(uint ZMask,bool IsTcc)
```

AST · строки 177–207

```
179 Объявляет — const uint ZPlaneCount = GetZPlaneCount(ZMask);
180 Объявляет — const uint ZPlaneSize = ZPlaneCount * 12u;
181 Объявляет — const uint ZPlanePaddedSize = Padding(ZPlaneSize, 32u);
182 Объявляет — const uint PMaskBitCount = CeilLog2(ZPlaneCount);
183 Объявляет — const uint PMaskSize = 64u * PMaskBitCount / 8u;
184 Объявляет — const uint PMaskPaddedSize = Padding(PMaskSize, 32u);
185 Объявляет — const uint DepthPaddedSize = ZPlanePaddedSize + PMaskPaddedSize;
186 Объявляет — const uint DepthPackedSize = Padding(ZPlaneSize + PMaskSize, 32u);
193 Объявляет — const uint PMaskOffset = Padding( select(DepthPackedSize < DepthPaddedSize, ZPlaneSize, ZPlanePaddedSize), select(DepthPackedSize > 256u, 256u, 8u)) + select(IsTcc && (ZMask == 3), 8u, 0u);
199 Объявляет — const uint ZPlaneWordCount = (PMaskOffset + PMaskSize) >> 2u;
201 Объявляет — uint ZLayout = ZPlaneCount;
202 Обновляет ZLayout операцией |= с PMaskBitCount << 5
203 Обновляет ZLayout операцией |= с select(DepthPackedSize <= 32, 1u, 0u) << 16
204 Обновляет ZLayout операцией |= с (PMaskOffset >> 2u) << 17u
205 Обновляет ZLayout операцией |= с ZPlaneWordCount << 24u
206 Возвращает ZLayout
```

<a id="sym-920220"></a>

## UnpackZLayout

Shaders/Private/HTileEncoding.ush, строка 218 · function

```
ZLayout UnpackZLayout(uint ZMask,bool IsTcc)
```

AST · строки 218–257

```
220 Объявляет — const uint ZLayoutTable[21u] = { PackZLayout(0x0, false), PackZLayout(0x1, false), PackZLayout(0x2, false), PackZLayout(0x3, false), PackZLayout(0x4, false), PackZLayout(0x5, false), PackZLayout(0x6, false), PackZLayout(0x7, false), PackZLayout(0x8, false), PackZLayout(0x9, false), PackZLayout(0xA, false), PackZLayout(0xB, false), PackZLayout(0xC, false), PackZLayout(0xD, false), PackZLayout(0xE, false), PackZLayout(0xF, false), // TCC-depth is limited to 4 planes PackZLayout(0x0, true), PackZLayout(0x1, true), PackZLayout(0x2, true), PackZLayout(0x3, true), PackZLayout(0x4, true), };
247 Объявляет — const uint LayoutOffset = IsTcc ? 16u : 0u;
248 Объявляет — const uint PackedZLayout = ZLayoutTable[LayoutOffset + ZMask];
250 Объявляет — ZLayout Layout;
251 Записывает в Layout.ZPlaneCount значение BitFieldExtractU32(PackedZLayout, 5u, 0u)
252 Записывает в Layout.IndexBitCount значение BitFieldExtractU32(PackedZLayout, 3u, 5u)
253 Записывает в Layout.Is32BytePadded значение BitFieldExtractU32(PackedZLayout, 4u, 13u)
254 Записывает в Layout.PMaskOffset значение BitFieldExtractU32(PackedZLayout, 7u, 17u)
255 Записывает в Layout.ZPlaneWordCount значение BitFieldExtractU32(PackedZLayout, 8u, 24u)
256 Возвращает Layout
```

<a id="sym-920221"></a>

## DecompressDepthValue_Internal

Shaders/Private/HTileEncoding.ush, строка 262 · function

```
float DecompressDepthValue_Internal(ZLayout Layout,uint ZOffset,uint ZMask,uint2 PixelPos,uint ThreadIndex,float ClearValue,uint PlatformConfig)
```

AST с фрагментами · строки 262–318

```
264 Вызывает GroupMemoryBarrierWithGroupSync()
266 Объявляет — uint ZPlaneIndex = 0;
268 Объявляет — BRANCH if (Layout.ZPlaneCount > 1) // scalarized
271 Объявляет — const uint BitOffset = MulU24(ThreadIndex, Layout.IndexBitCount);
272 Объявляет — const uint IndexOffset = ZOffset + Layout.PMaskOffset + (BitOffset >> 5);
273 Записывает в ZPlaneIndex значение BitAlignU32(CompressedDepthData[IndexOffset + 1], CompressedDepthData[IndexOffset], BitOffset)
274 Записывает в ZPlaneIndex значение BitFieldExtractU32(ZPlaneIndex, Layout.IndexBitCount, 0)
277 Объявляет — uint ZPlaneOffset = (ZPlaneIndex * 3) + ZOffset;
278 Объявляет — uint3 ZPlane = uint3( CompressedDepthData[ZPlaneOffset + 0u], CompressedDepthData[ZPlaneOffset + 1u], CompressedDepthData[ZPlaneOffset + 2u] );
284 Объявляет — int Exponent = BitFieldExtractU32(ZPlane.y, 8u, 24u);
285 Объявляет — int ZCenter = BitFieldExtractI32(ZPlane.z, 31u, 0u) << 1;
287 Объявляет — int2 AdjustedPixelPos = PixelPos & 7;
288 Записывает в AdjustedPixelPos значение AdjustedPixelPos * 2 - 7
290 Объявляет — int DepthValue = 0;
291 Записывает в DepthValue значение MadI24(ZPlane.x >> 4, AdjustedPixelPos.x, DepthValue )
292 Записывает в DepthValue значение MadI24(ZPlane.y, AdjustedPixelPos.y, DepthValue )
293 Записывает в DepthValue значение MadI24(ZPlane.x & 0xF, AdjustedPixelPos.x, DepthValue << 4)
294 Записывает в DepthValue значение MadI24(ZPlane.x >> 28, AdjustedPixelPos.y, DepthValue )
296 Если (DepthValue <= -ZCenter)
298   Возвращает 0.0f
301 Обновляет DepthValue операцией += с ZCenter
303 Объявляет — uint DepthValueUnsigned = DepthValue;
304 Объявляет — int Shift = firstbithigh(DepthValueUnsigned) - 23;
305 Обновляет Exponent операцией += с Shift
307 Объявляет — const bool bHandleDenorms = true;
308 Объявляет — const bool bFlushDenorms = true;
310 Если (bHandleDenorms && Exponent < 1)
312   Возвращает select(bFlushDenorms, 0.0f, asfloat((DepthValueUnsigned << (8 - Shift)) >> (9 - Exponent)))
314 Иначе
316   Возвращает min(1.0f, asfloat(Exponent << 23 | (DepthValueUnsigned << (9 - Shift)) >> 9))
```

<a id="sym-920222"></a>

## DecompressDepthValue

Shaders/Private/HTileEncoding.ush, строка 320 · function

```
float DecompressDepthValue(Texture2D<float> DepthBuffer,uint ZMask,uint2 PixelPos,uint ThreadIndex,float ClearValue,uint PlatformConfig)
```

AST · строки 320–343

```
322 Если (IsZTileClear(ZMask))
324   Возвращает ClearValue
327 Если (ZMask == HTILE_ZMASK_EXPANDED)
330   Возвращает DepthBuffer[PixelPos]
333 Объявляет — const ZLayout Layout = UnpackZLayout(ZMask, IsTccTileConfig(PlatformConfig));
334 Объявляет — const uint ZOffset = select(Is32BytePaddedTileConfig(PlatformConfig), Layout.Is32BytePadded & PixelPos.x, 0u);
335 Объявляет — const uint MaxThreadIndex = ZOffset + Layout.ZPlaneWordCount;
337 Если (ThreadIndex < MaxThreadIndex)
339   Записывает в CompressedDepthData[ThreadIndex] значение asuint(DepthBuffer[PixelPos])
342 Возвращает DecompressDepthValue_Internal(Layout, ZOffset, ZMask, PixelPos, ThreadIndex, ClearValue, PlatformConfig)
```

<a id="sym-920223"></a>

## DecompressDepthValue

Shaders/Private/HTileEncoding.ush, строка 345 · function

```
float DecompressDepthValue(RWTexture2D<float> DepthBuffer,uint ZMask,uint2 PixelPos,uint ThreadIndex,float ClearValue,uint PlatformConfig)
```

AST · строки 345–368

```
347 Если (IsZTileClear(ZMask))
349   Возвращает ClearValue
352 Если (ZMask == HTILE_ZMASK_EXPANDED)
355   Возвращает DepthBuffer[PixelPos]
358 Объявляет — const ZLayout Layout = UnpackZLayout(ZMask, IsTccTileConfig(PlatformConfig));
359 Объявляет — const uint ZOffset = select(Is32BytePaddedTileConfig(PlatformConfig), Layout.Is32BytePadded & PixelPos.x, 0u);
360 Объявляет — const uint MaxThreadIndex = ZOffset + Layout.ZPlaneWordCount;
362 Если (ThreadIndex < MaxThreadIndex)
364   Записывает в CompressedDepthData[ThreadIndex] значение asuint(DepthBuffer[PixelPos])
367 Возвращает DecompressDepthValue_Internal(Layout, ZOffset, ZMask, PixelPos, ThreadIndex, ClearValue, PlatformConfig)
```

<a id="sym-920224"></a>

## DecompressStencilValue

Shaders/Private/HTileEncoding.ush, строка 370 · function

```
uint DecompressStencilValue(Texture2D<uint> StencilBuffer,uint SMem,uint2 PixelPos,uint ClearValue)
```

AST · строки 370–389

```
377 Если ((SMem & 0x1) == 0)
379   Возвращает ClearValue
382 Если (SMem == 1)
384   Возвращает StencilBuffer[PixelPos & (uint2)~7u]
388 Возвращает StencilBuffer[PixelPos]
```

<a id="sym-920225"></a>

## DecompressStencilValue

Shaders/Private/HTileEncoding.ush, строка 391 · function

```
uint DecompressStencilValue(RWTexture2D<uint> StencilBuffer,uint SMem,uint2 PixelPos,uint ClearValue)
```

AST · строки 391–410

```
398 Если ((SMem & 0x1) == 0)
400   Возвращает ClearValue
403 Если (SMem == 1)
405   Возвращает StencilBuffer[PixelPos & (uint2)~7u]
409 Возвращает StencilBuffer[PixelPos]
```

<a id="sym-920226"></a>

## PixelFromThreadIndex

Shaders/Private/HTileEncoding.ush, строка 412 · function

```
uint2 PixelFromThreadIndex(uint Element)
```

AST · строки 412–418

```
414 Объявляет — uint2 PixelPos;
415 Записывает в PixelPos.x значение ((Element >> 0u) & 1u) | ((Element >> 1u) & 2u) | ((Element >> 2u) & 4u)
416 Записывает в PixelPos.y значение ((Element >> 1u) & 1u) | ((Element >> 2u) & 2u) | ((Element >> 3u) & 4u)
417 Возвращает PixelPos
```

<a id="sym-920227"></a>

## SwizzleThreadIndex

Shaders/Private/HTileEncoding.ush, строка 420 · function

```
uint2 SwizzleThreadIndex(uint ThreadIndex)
```

AST · строки 420–496

```
422 Ветка препроцессора — #if 1
424   Возвращает PixelFromThreadIndex(ThreadIndex)
425   Ветка препроцессора — #else
426     Объявляет — const uint2 LookupTable[64] = { PixelFromThreadIndex(8 * 0 + 0), PixelFromThreadIndex(8 * 0 + 1), PixelFromThreadIndex(8 * 0 + 2), PixelFromThreadIndex(8 * 0 + 3), PixelFromThreadIndex(8 * 0 + 4), PixelFromThreadIndex(8 * 0 + 5), PixelFromThreadIndex(8 * 0 + 6), PixelFromThreadIndex(8 * 0 + 7), PixelFromThreadIndex(8 * 1 + 0), PixelFromThreadIndex(8 * 1 + 1), PixelFromThreadIndex(8 * 1 + 2), PixelFromThreadIndex(8 * 1 + 3), PixelFromThreadIndex(8 * 1 + 4), PixelFromThreadIndex(8 * 1 + 5), PixelFromThreadIndex(8 * 1 + 6), PixelFromThreadIndex(8 * 1 + 7), PixelFromThreadIndex(8 * 2 + 0), PixelFromThreadIndex(8 * 2 + 1), PixelFromThreadIndex(8 * 2 + 2), PixelFromThreadIndex(8 * 2 + 3), PixelFromThreadIndex(8 * 2 + 4), PixelFromThreadIndex(8 * 2 + 5), PixelFromThreadIndex(8 * 2 + 6), PixelFromThreadIndex(8 * 2 + 7), PixelFromThreadIndex(8 * 3 + 0), PixelFromThreadIndex(8 * 3 + 1), PixelFromThreadIndex(8 * 3 + 2), PixelFromThreadIndex(8 * 3 + 3), PixelFromThreadIndex(8 * 3 + 4), PixelFromThreadIndex(8 * 3 + 5), PixelFromThreadIndex(8 * 3 + 6), PixelFromThreadIndex(8 * 3 + 7), PixelFromThreadIndex(8 * 4 + 0), PixelFromThreadIndex(8 * 4 + 1), PixelFromThreadIndex(8 * 4 + 2), PixelFromThreadIndex(8 * 4 + 3), PixelFromThreadIndex(8 * 4 + 4), PixelFromThreadIndex(8 * 4 + 5), PixelFromThreadIndex(8 * 4 + 6), PixelFromThreadIndex(8 * 4 + 7), PixelFromThreadIndex(8 * 5 + 0), PixelFromThreadIndex(8 * 5 + 1), PixelFromThreadIndex(8 * 5 + 2), PixelFromThreadIndex(8 * 5 + 3), PixelFromThreadIndex(8 * 5 + 4), PixelFromThreadIndex(8 * 5 + 5), PixelFromThreadIndex(8 * 5 + 6), PixelFromThreadIndex(8 * 5 + 7), PixelFromThreadIndex(8 * 6 + 0), PixelFromThreadIndex(8 * 6 + 1), PixelFromThreadIndex(8 * 6 + 2), PixelFromThreadIndex(8 * 6 + 3), PixelFromThreadIndex(8 * 6 + 4), PixelFromThreadIndex(8 * 6 + 5), PixelFromThreadIndex(8 * 6 + 6), PixelFromThreadIndex(8 * 6 + 7), PixelFromThreadIndex(8 * 7 + 0), PixelFromThreadIndex(8 * 7 + 1), PixelFromThreadIndex(8 * 7 + 2), PixelFromThreadIndex(8 * 7 + 3), PixelFromThreadIndex(8 * 7 + 4), PixelFromThreadIndex(8 * 7 + 5), PixelFromThreadIndex(8 * 7 + 6), PixelFromThreadIndex(8 * 7 + 7), };
494     Возвращает LookupTable[ThreadIndex]
```

<a id="sym-920228"></a>

## Gather4

Shaders/Private/HZB.usf, строка 27 · function

```
float4 Gather4(Texture2D Texture,SamplerState TextureSampler,float2 BufferUV)
```

AST · строки 27–43

```
31 Объявляет — float2 UV = min(BufferUV + float2(-0.25f, -0.25f) * InvSize, InputViewportMaxBound - InvSize);
33 Ветка препроцессора — #if (PIXELSHADER && DIM_USE_MIPINDEX)
34   Объявляет — float4 UVRect = float4(UV, UV + InvSize);
35   Возвращает float4( Texture.SampleLevel(TextureSampler, UVRect.xw, SourceMipIndex).r, Texture.SampleLevel(TextureSampler, UVRect.zw, SourceMipIndex).r, Texture.SampleLevel(TextureSampler, UVRect.zy, SourceMipIndex).r, Texture.SampleLevel(TextureSampler, UVRect.xy, SourceMipIndex).r)
40   Ветка препроцессора — #else
41     Возвращает Texture.GatherRed(TextureSampler, UV)
```

<a id="sym-920229"></a>

## ConvertFromDeviceZ

Shaders/Private/HZB.usf, строка 60 · function

```
float ConvertFromDeviceZ(float DeviceZ,float4 InvDeviceZToWorldZTransform)
```

AST · строки 60–64

```
63 Возвращает DeviceZ * InvDeviceZToWorldZTransform[0] + InvDeviceZToWorldZTransform[1] + 1.0f / (DeviceZ * InvDeviceZToWorldZTransform[2] - InvDeviceZToWorldZTransform[3])
```

<a id="sym-920230"></a>

## ConvertToDeviceZ

Shaders/Private/HZB.usf, строка 66 · function

```
float ConvertToDeviceZ(float SceneDepth,float4 InvDeviceZToWorldZTransform)
```

AST · строки 66–74

```
69 Если (InvDeviceZToWorldZTransform[0] != 0.0f)
71   Возвращает (SceneDepth - InvDeviceZToWorldZTransform[1] + 1.0f) / InvDeviceZToWorldZTransform[0]
73 Возвращает 1.0f / ((SceneDepth + InvDeviceZToWorldZTransform[3]) * InvDeviceZToWorldZTransform[2])
```

<a id="sym-920231"></a>

## RoundUpF16

Shaders/Private/HZB.usf, строка 76 · function

```
float RoundUpF16(float DeviceZ)
```

AST · строки 76–80

```
79 Возвращает f16tof32(f32tof16(DeviceZ) + 1)
```

<a id="sym-920232"></a>

## OutputMipLevel

Shaders/Private/HZB.usf, строка 82 · function

```
void OutputMipLevel(uint MipLevel,uint2 OutputPixelPos,float FurthestDeviceZ,float ClosestDeviceZ)
```

AST с фрагментами · строки 82–117

```
84 Ветка препроцессора — #if DIM_MIP_LEVEL_COUNT >= 2
85   Если (MipLevel == 1)
87     Ветка препроцессора — #if DIM_FURTHEST
88       Записывает в FurthestHZBOutput_1[OutputPixelPos] значение FurthestDeviceZ
90     Ветка препроцессора — #if DIM_CLOSEST
91       Записывает в ClosestHZBOutput_1[OutputPixelPos] значение RoundUpF16(ClosestDeviceZ)
95 Ветка препроцессора — #if DIM_MIP_LEVEL_COUNT >= 3
96   Объявляет — else if (MipLevel == 2)
98   Ветка препроцессора — #if DIM_FURTHEST
99     Записывает в FurthestHZBOutput_2[OutputPixelPos] значение FurthestDeviceZ
101   Ветка препроцессора — #if DIM_CLOSEST
102     Записывает в ClosestHZBOutput_2[OutputPixelPos] значение RoundUpF16(ClosestDeviceZ)
106 Ветка препроцессора — #if DIM_MIP_LEVEL_COUNT >= 4
107   Объявляет — else if (MipLevel == 3)
109   Ветка препроцессора — #if DIM_FURTHEST
110     Записывает в FurthestHZBOutput_3[OutputPixelPos] значение FurthestDeviceZ
112   Ветка препроцессора — #if DIM_CLOSEST
113     Записывает в ClosestHZBOutput_3[OutputPixelPos] значение RoundUpF16(ClosestDeviceZ)
```

<a id="sym-920233"></a>

## Gather4VisZ

Shaders/Private/HZB.usf, строка 123 · function

```
float4 Gather4VisZ(float2 BufferUV,uint2 PixelCoord)
```

AST · строки 123–139

```
125 Ветка препроцессора — #if COMPILER_SUPPORTS_GATHER_UINT
126   Объявляет — float2 ClampedBufferUV = min( BufferUV + float2(-0.25f, -0.25f) * InvSize, InputViewportMaxBound - InvSize );
127   Возвращает asfloat(VisBufferTexture.GatherGreen(ParentTextureMipSampler, ClampedBufferUV, 0))
128   Ветка препроцессора — #else
130     Объявляет — uint2 ClampedPixelCoord = min(PixelCoord.xy, PixelViewPortMinMax.zw - 1);
131     Объявляет — uint4 ClampedPixelCoord4 = uint4(ClampedPixelCoord.xy, ClampedPixelCoord.xy + 1);
132     Объявляет — uint4 Out;
133     Записывает в Out.x значение VisBufferTexture[ClampedPixelCoord4.xw].g
134     Записывает в Out.y значение VisBufferTexture[ClampedPixelCoord4.zw].g
135     Записывает в Out.z значение VisBufferTexture[ClampedPixelCoord4.zy].g
136     Записывает в Out.w значение VisBufferTexture[ClampedPixelCoord4.xy].g
137     Возвращает asfloat(Out)
```

<a id="sym-920234"></a>

## Gather4VisZ

Shaders/Private/HZB.usf, строка 146 · function

```
float4 Gather4VisZ(float2 BufferUV,uint2 PixelCoord)
```

AST · строки 146–158

```
149 Объявляет — uint2 ClampedPixelCoord = min(PixelCoord.xy, PixelViewPortMinMax.zw - 1);
150 Объявляет — uint4 ClampedPixelCoord4 = uint4(ClampedPixelCoord.xy, ClampedPixelCoord.xy + 1);
152 Объявляет — uint4 Out;
153 Записывает в Out.x значение UnpackUlongType(VisBufferTexture[ClampedPixelCoord4.xw]).g
154 Записывает в Out.y значение UnpackUlongType(VisBufferTexture[ClampedPixelCoord4.zw]).g
155 Записывает в Out.z значение UnpackUlongType(VisBufferTexture[ClampedPixelCoord4.zy]).g
156 Записывает в Out.w значение UnpackUlongType(VisBufferTexture[ClampedPixelCoord4.xy]).g
157 Возвращает asfloat(Out)
```

<a id="sym-920235"></a>

## Gather4VisZ

Shaders/Private/HZB.usf, строка 168 · function

```
float4 Gather4VisZ(float2 BufferUV,uint2 PixelCoord)
```

AST · строки 168–183

```
170 Ветка препроцессора — #if COMPILER_SUPPORTS_GATHER_UINT
171   Объявляет — float2 ClampedBufferUV = min( BufferUV + float2(-0.25f, -0.25f) * InvSize, InputViewportMaxBound - InvSize );
172   Возвращает asfloat(VisBufferTexture.Gather(ParentTextureMipSampler, ClampedBufferUV, 0))
173   Ветка препроцессора — #else
174     Объявляет — uint2 ClampedPixelCoord = min(PixelCoord.xy, PixelViewPortMinMax.zw - 1);
175     Объявляет — uint4 ClampedPixelCoord4 = uint4(ClampedPixelCoord.xy, ClampedPixelCoord.xy + 1);
176     Объявляет — uint4 Out;
177     Записывает в Out.x значение VisBufferTexture[ClampedPixelCoord4.xw].r
178     Записывает в Out.y значение VisBufferTexture[ClampedPixelCoord4.zw].r
179     Записывает в Out.z значение VisBufferTexture[ClampedPixelCoord4.zy].r
180     Записывает в Out.w значение VisBufferTexture[ClampedPixelCoord4.xy].r
181     Возвращает asfloat(Out)
```

<a id="sym-920236"></a>

## SampleVisZ

Shaders/Private/HZB.usf, строка 187 · function

```
float SampleVisZ(uint2 PixelCoord)
```

AST · строки 187–192

```
189 Объявляет — uint2 ClampedPixelCoord = min(PixelCoord.xy, PixelViewPortMinMax.zw - 1);
190 Объявляет — uint Out = VisBufferTexture[ClampedPixelCoord.xy].r;
191 Возвращает asfloat(Out)
```

<a id="sym-920237"></a>

## HashBuildFroxelsFromDeviceZ

Shaders/Private/HZB.usf, строка 269 · prototype

```
HashBuildFroxelsFromDeviceZ(DeviceZ,GroupThreadIndex,LocalLinearTileId,GroupTileOffset)
```

Вхождение вызова · строки 269–269

```
269 В теле другой функции вызывается HashBuildFroxelsFromDeviceZ(DeviceZ, GroupThreadIndex, LocalLinearTileId, GroupTileOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920238"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HZB.usf, строка 308 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920239"></a>

## OutputMipLevel

Shaders/Private/HZB.usf, строка 331 · prototype

```
OutputMipLevel(MipLevel,OutputPixelPos,MinDeviceZ,MaxDeviceZ)
```

Вхождение вызова · строки 331–331

```
331 В теле другой функции вызывается OutputMipLevel(MipLevel, OutputPixelPos, MinDeviceZ, MaxDeviceZ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920240"></a>

## TraceHZB

Shaders/Private/HZBTracing.ush, строка 33 · function

```
void TraceHZB(Texture2D InSceneDepthTexture,Texture2D InClosestHZBTexture,float2 InHZBBaseTexelSize,float4 InHZBUVToScreenUVScaleBias,float3 RayTranslatedWorldOrigin,float3 RayWorldDirection,float MaxWorldTraceDistance,float4 InHZBUvFactorAndInvFactor,float MaxIterations,float RelativeDepthThickness,float NumThicknessStepsToDetermineCertainty,uint MinimumTracingThreadOccupancy,inout bool bHit,inout bool bUncertain,inout float3 OutScreenUV,inout float3 OutLastVisibleScreenUV,inout float OutHitTileZ)
```

AST с фрагментами · строки 33–251

```
52 Объявляет — float3 RayStartScreenUV;
54 Объявляет — float4 RayStartClip = mul(float4(RayTranslatedWorldOrigin, 1.0f), View.TranslatedWorldToClip);
55 Объявляет — float3 RayStartScreenPosition = RayStartClip.xyz / max(RayStartClip.w, 1.0f);
56 Записывает в RayStartScreenUV значение float3((RayStartScreenPosition.xy * float2(0.5f, -0.5f) + 0.5f) * InHZBUvFactorAndInvFactor.xy, RayStartScreenPosition.z)
59 Объявляет — float3 RayEndScreenUV;
61 Объявляет — float3 ViewRayDirection = mul(float4(RayWorldDirection, 0.0), View.TranslatedWorldToView).xyz;
62 Объявляет — float SceneDepth = mul(float4(RayTranslatedWorldOrigin, 1.0f), View.TranslatedWorldToView).z;
64 Объявляет — float RayEndWorldDistance = ViewRayDirection.z < 0.0 ? min(-0.99f * SceneDepth / ViewRayDirection.z, MaxWorldTraceDistance) : MaxWorldTraceDistance;
66 Объявляет — float3 RayWorldEnd = RayTranslatedWorldOrigin + RayWorldDirection * RayEndWorldDistance;
67 Объявляет — float4 RayEndClip = mul(float4(RayWorldEnd, 1.0f), View.TranslatedWorldToClip);
68 Объявляет — float3 RayEndScreenPosition = RayEndClip.xyz / RayEndClip.w;
69 Записывает в RayEndScreenUV значение float3((RayEndScreenPosition.xy * float2(0.5f, -0.5f) + 0.5f) * InHZBUvFactorAndInvFactor.xy, RayEndScreenPosition.z)
71 Объявляет — float2 ScreenEdgeIntersections = LineBoxIntersect(RayStartScreenUV, RayEndScreenUV, float3(0, 0, 0), float3(InHZBUvFactorAndInvFactor.xy, 1));
74 Записывает в RayEndScreenUV значение RayStartScreenUV + (RayEndScreenUV - RayStartScreenUV) * ScreenEdgeIntersections.y
77 Объявляет — float BaseMipLevel = HZB_TRACE_INCLUDE_FULL_RES_DEPTH ? -1 : 0;
78 Объявляет — float MipLevel = BaseMipLevel;
80 Объявляет — float3 RayDirectionScreenUV = RayEndScreenUV - RayStartScreenUV;
81 Объявляет — float CurrentIntersectionTime = 0;
82 Объявляет — float LastAboveSurfaceTime = 0;
85 Объявляет — float2 FloorOffset = select(RayDirectionScreenUV.xy < 0, 0.0, 1.0);
87 Объявляет — float3 RayScreenUV = RayStartScreenUV;
90 Объявляет — bool bStepOutOfCurrentTile = true;
92 Если (bStepOutOfCurrentTile)
94   Объявляет — float MipLevelForStepOut = MipLevel;
95   Объявляет — float2 CurrentMipTexelSize = exp2(MipLevelForStepOut) * InHZBBaseTexelSize;
96   Объявляет — float2 CurrentMipResolution = 1.0f / CurrentMipTexelSize;
98   Объявляет — float2 UVOffset = .005f * CurrentMipTexelSize;
99   Записывает в UVOffset значение select(RayDirectionScreenUV.xy < 0, -UVOffset, UVOffset)
101   Объявляет — float2 XYPlane = floor(RayScreenUV.xy * CurrentMipResolution) + FloorOffset;
102   Записывает в XYPlane значение XYPlane * CurrentMipTexelSize + UVOffset
104   Объявляет — float2 PlaneIntersectionTimes = (XYPlane - RayStartScreenUV.xy) / RayDirectionScreenUV.xy;
105   Объявляет — float IntersectionTime = min(PlaneIntersectionTimes.x, PlaneIntersectionTimes.y);
106   Записывает в CurrentIntersectionTime значение IntersectionTime
107   Записывает в RayScreenUV значение RayStartScreenUV + CurrentIntersectionTime * RayDirectionScreenUV
110 Если (CurrentIntersectionTime >= 1.0f)
113   Записывает в RayScreenUV значение RayStartScreenUV
116 Объявляет — float NumIterations = 0;
117 Записывает в bHit значение false
118 Записывает в bUncertain значение false
119 Записывает в OutHitTileZ значение 0
122 Цикл с условием — while (MipLevel >= BaseMipLevel && NumIterations < MaxIterations && CurrentIntersectionTime < 1.0f #if TERMINATE_ON_LOW_OCCUPANCY && WaveActiveCountBits(true) > MinimumTracingThreadOccupancy #endif )
130   Объявляет — float2 CurrentMipTexelSize = exp2(MipLevel) * InHZBBaseTexelSize;
131   Объявляет — float2 CurrentMipResolution = 1.0f / CurrentMipTexelSize;
133   Объявляет — float2 UVOffset = .005f * CurrentMipTexelSize;
134   Записывает в UVOffset значение select(RayDirectionScreenUV.xy < 0, -UVOffset, UVOffset)
136   Объявляет — float2 XYPlane = floor(RayScreenUV.xy * CurrentMipResolution) + FloorOffset;
137   Записывает в XYPlane значение XYPlane * CurrentMipTexelSize + UVOffset
139   Объявляет — float TileZ;
141   Ветка препроцессора — #if HZB_TRACE_INCLUDE_FULL_RES_DEPTH
142     Если (MipLevel < 0)
144       Записывает в TileZ значение InSceneDepthTexture.SampleLevel(GlobalPointClampedSampler, RayScreenUV.xy * InHZBUVToScreenUVScaleBias.xy + InHZBUVToScreenUVScaleBias.zw, 0).r
146       Ветка препроцессора — # if HZB_TRACE_USE_BILINEAR_SAMPLED_DEPTH
147         Объявляет — float TileZFiltered = InSceneDepthTexture.SampleLevel(GlobalBilinearClampedSampler, RayScreenUV.xy * InHZBUVToScreenUVScaleBias.xy + InHZBUVToScreenUVScaleBias.zw, 0).r;
150         Записывает в TileZ значение min(TileZ, TileZFiltered)
153     Фрагмент с неоднозначным синтаксисом — else
156   Записывает в TileZ значение InClosestHZBTexture.SampleLevel(GlobalPointClampedSampler, RayScreenUV.xy, MipLevel).x
157   Ветка препроцессора — #if !HZB_TRACE_INCLUDE_FULL_RES_DEPTH
158     Обновляет TileZ операцией *= с lerp(.99f, 1.0f, saturate(CurrentIntersectionTime * 10.0f))
162   Объявляет — float3 BoundaryPlanes = float3(XYPlane, TileZ);
164   Объявляет — float3 PlaneIntersectionTimes = (BoundaryPlanes - RayStartScreenUV) / RayDirectionScreenUV;
165   Записывает в PlaneIntersectionTimes.z значение RayDirectionScreenUV.z < 0 ? PlaneIntersectionTimes.z : 1.0f
166   Объявляет — float IntersectionTime = min(PlaneIntersectionTimes.x, PlaneIntersectionTimes.y);
168   Объявляет — bool bAboveSurface = RayScreenUV.z > TileZ;
169   Объявляет — bool bSkippedTile = bAboveSurface;
171   Ветка препроцессора — #if HZB_TRACE_USE_BILINEAR_SAMPLED_DEPTH
172     Если (MipLevel > BaseMipLevel)
172       Операция — 
175   Записывает в IntersectionTime значение min(IntersectionTime, PlaneIntersectionTimes.z)
176   Записывает в bSkippedTile значение bSkippedTile && (IntersectionTime != PlaneIntersectionTimes.z)
179   Если (bSkippedTile)
181     Записывает в LastAboveSurfaceTime значение IntersectionTime
184   Записывает в CurrentIntersectionTime значение bAboveSurface ? IntersectionTime : CurrentIntersectionTime
185   Записывает в RayScreenUV значение RayStartScreenUV + min(CurrentIntersectionTime, 1.0f) * RayDirectionScreenUV
186   Обновляет MipLevel операцией += с bSkippedTile ? 1 : -1
188   Операция — NumIterations++
191 Если (MipLevel < BaseMipLevel && CurrentIntersectionTime < 1.0f)
193   Объявляет — float TileZ;
195   Ветка препроцессора — #if HZB_TRACE_INCLUDE_FULL_RES_DEPTH
196     Записывает в TileZ значение InSceneDepthTexture.SampleLevel(GlobalPointClampedSampler, RayScreenUV.xy * InHZBUVToScreenUVScaleBias.xy + InHZBUVToScreenUVScaleBias.zw, 0).r
197     Ветка препроцессора — #else
198       Записывает в TileZ значение InClosestHZBTexture.SampleLevel(GlobalPointClampedSampler, RayScreenUV.xy, 0).x
201   Записывает в OutHitTileZ значение TileZ
203   Объявляет — float HitSceneDepth = ConvertFromDeviceZ(TileZ);
204   Объявляет — float RaySceneDepth = ConvertFromDeviceZ(RayScreenUV.z);
206   Записывает в bHit значение (RaySceneDepth - HitSceneDepth) < RelativeDepthThickness * max(HitSceneDepth, .00001f)
208   Если (!bHit)
211     Записывает в RayScreenUV значение RayStartScreenUV + LastAboveSurfaceTime * RayDirectionScreenUV
216 Если (bHit && !bUncertain && NumThicknessStepsToDetermineCertainty > 0)
218   Объявляет — float ThicknessSearchMipLevel = 0.0f;
219   Объявляет — float MipNumTexels = exp2(ThicknessSearchMipLevel);
220   Объявляет — float2 HZBTileSize = MipNumTexels * InHZBBaseTexelSize;
221   Объявляет — float NumSteps = NumThicknessStepsToDetermineCertainty / MipNumTexels;
222   Объявляет — float ThicknessSearchEndTime = min(length(RayDirectionScreenUV.xy * HZBTileSize * NumSteps) / length(RayEndScreenUV.xy - RayScreenUV.xy), 1.0f);
224   Цикл — for (float I = 0; I < NumSteps; I++)
226     Объявляет — float3 SampleUV = RayScreenUV + (I / NumSteps) * ThicknessSearchEndTime * (RayEndScreenUV - RayScreenUV);
228     Если (all(and (SampleUV.xy > 0, SampleUV.xy < InHZBUvFactorAndInvFactor.xy)))
230       Объявляет — float SampleTileZ = InClosestHZBTexture.SampleLevel(GlobalPointClampedSampler, SampleUV.xy, ThicknessSearchMipLevel).x;
232       Если (SampleUV.z > SampleTileZ)
234         Записывает в bUncertain значение true
245 Записывает в OutScreenUV.xy значение RayScreenUV.xy * InHZBUVToScreenUVScaleBias.xy + InHZBUVToScreenUVScaleBias.zw
246 Записывает в OutScreenUV.z значение RayScreenUV.z
248 Объявляет — float3 LastVisibleScreenUV = RayStartScreenUV + LastAboveSurfaceTime * RayDirectionScreenUV;
249 Записывает в OutLastVisibleScreenUV.xy значение LastVisibleScreenUV.xy * InHZBUVToScreenUVScaleBias.xy + InHZBUVToScreenUVScaleBias.zw
250 Записывает в OutLastVisibleScreenUV.z значение LastVisibleScreenUV.z
```

<a id="sym-920241"></a>

## Hair_g

Shaders/Private/HairBsdf.ush, строка 10 · function

```
float Hair_g(float B,float Theta,bool bClampBSDFValue)
```

AST · строки 10–17

```
15 Объявляет — const float DenominatorB = bClampBSDFValue ? max(B, 0.01f) : B;
16 Возвращает exp(-0.5 * Pow2(Theta) / (B * B)) / (sqrt(2 * PI) * DenominatorB)
```

<a id="sym-920242"></a>

## Hair_F

Shaders/Private/HairBsdf.ush, строка 19 · function

```
float Hair_F(float CosTheta)
```

AST · строки 19–24

```
21 Объявляет — const float n = 1.55;
22 Объявляет — const float F0 = Pow2((1 - n) / (1 + n));
23 Возвращает F0 + (1 - F0) * Pow5(1 - CosTheta)
```

<a id="sym-920243"></a>

## KajiyaKayDiffuseAttenuation

Shaders/Private/HairBsdf.ush, строка 26 · function

```
float3 KajiyaKayDiffuseAttenuation(FGBufferData GBuffer,float3 L,float3 V,half3 N,float Shadow)
```

AST · строки 26–44

```
29 Объявляет — float KajiyaDiffuse = 1 - abs(dot(N, L));
31 Объявляет — float3 FakeNormal = normalize(V - N * dot(V, N));
33 Записывает в N значение FakeNormal
36 Объявляет — float MinValue = 0.0001f;
37 Объявляет — float Wrap = 1;
38 Объявляет — float NoL = saturate((dot(N, L) + Wrap) / Square(1 + Wrap));
39 Объявляет — float DiffuseScatter = (1 / PI) * lerp(NoL, KajiyaDiffuse, 0.33) * GBuffer.Metallic;
40 Объявляет — float Luma = Luminance(GBuffer.BaseColor);
41 Объявляет — float3 BaseOverLuma = abs(GBuffer.BaseColor / max(Luma, MinValue));
42 Объявляет — float3 ScatterTint = Shadow < 1 ? pow(BaseOverLuma, 1 - Shadow) : 1;
43 Возвращает sqrt(abs(GBuffer.BaseColor)) * DiffuseScatter * ScatterTint
```

<a id="sym-920244"></a>

## EvaluateHairMultipleScattering

Shaders/Private/HairBsdf.ush, строка 46 · function

```
float3 EvaluateHairMultipleScattering(const FHairTransmittanceData TransmittanceData,const float Roughness,const float3 Fs)
```

AST · строки 46–52

```
51 Возвращает TransmittanceData.GlobalScattering * (Fs + TransmittanceData.LocalScattering) * TransmittanceData.OpaqueVisibility
```

<a id="sym-920245"></a>

## I0

Shaders/Private/HairBsdf.ush, строка 73 · function

```
float I0(float x)
```

AST · строки 73–104

```
75 Записывает в x значение abs(x)
76 Объявляет — float a;
77 Если (x < 3.75)
79   Объявляет — float t = x / 3.75;
80   Объявляет — float t2 = t * t;
81   Записывает в a значение +0.0045813
82   Записывает в a значение a * t2 + 0.0360768
83   Записывает в a значение a * t2 + 0.2659732
84   Записывает в a значение a * t2 + 1.2067492
85   Записывает в a значение a * t2 + 3.0899424
86   Записывает в a значение a * t2 + 3.5156229
87   Записывает в a значение a * t2 + 1.0
89 Иначе
91   Объявляет — float t = 3.75 / x;
92   Записывает в a значение +0.00392377
93   Записывает в a значение a * t - 0.01647633
94   Записывает в a значение a * t + 0.02635537
95   Записывает в a значение a * t - 0.02057706
96   Записывает в a значение a * t + 0.00916281
97   Записывает в a значение a * t - 0.00157565
98   Записывает в a значение a * t + 0.00225319
99   Записывает в a значение a * t + 0.01328592
100   Записывает в a значение a * t + 0.39894228
101   Обновляет a операцией *= с exp(x) * rsqrt(x)
103 Возвращает a
```

<a id="sym-920246"></a>

## LongitudinalScattering

Shaders/Private/HairBsdf.ush, строка 106 · function

```
float LongitudinalScattering(float B,float SinThetaL,float SinThetaV)
```

AST · строки 106–125

```
108 Объявляет — float v = B * B;
109 Объявляет — float CosThetaL2 = 1 - SinThetaL * SinThetaL;
110 Объявляет — float CosThetaV2 = 1 - SinThetaV * SinThetaV;
111 Объявляет — float Mp = 0;
112 Если (v < 0.1)
114   Объявляет — float a = sqrt(CosThetaL2 * CosThetaV2) / v;
115   Объявляет — float b = -SinThetaL * SinThetaV / v;
116   Объявляет — float logI0a = a > 12 ? a + 0.5 * (-log(2 * PI) + log(1 / a) + 0.125 / a) : log(I0(a));
117   Записывает в Mp значение exp(logI0a + b - rcp(v) + 0.6931 + log(0.5 / v))
119 Иначе
121   Записывает в Mp значение rcp(exp(2 / v) * v - v) * exp((1 - SinThetaL * SinThetaV) / v) * I0(sqrt(CosThetaL2 * CosThetaV2) / v)
124 Возвращает Mp
```

<a id="sym-920247"></a>

## GaussianDetector

Shaders/Private/HairBsdf.ush, строка 127 · function

```
float GaussianDetector(float Bp,float Phi)
```

AST · строки 127–136

```
129 Объявляет — float Dp = 0;
130 Цикл — for (int k = -4; k <= 4; k++)
133   Обновляет Dp операцией += с Hair_g(Bp, Phi - (2 * PI) * k, false)
135 Возвращает Dp
```

<a id="sym-920248"></a>

## Attenuation

Shaders/Private/HairBsdf.ush, строка 138 · function

```
float3 Attenuation(uint p,float h,float3 Color,FHairTemp HairTemp)
```

AST · строки 138–169

```
140 Объявляет — float3 A;
141 Если (p == 0)
144   Записывает в A значение Hair_F(sqrt(0.5 + 0.5 * HairTemp.VoL))
146 Иначе
150   Объявляет — float3 Sigma_ae = { 0.419, 0.697, 1.37 };
151   Объявляет — float3 Sigma_ap = { 0.187, 0.4, 1.05 };
153   Объявляет — float3 ua = -0.25 * log(Color);
154   Объявляет — float3 ua_prime = ua / HairTemp.CosThetaT;
157   Объявляет — float yi = asin(h);
158   Объявляет — float yt = asin(h / HairTemp.n_prime);
160   Объявляет — float f = Hair_F(HairTemp.CosThetaD * sqrt(1 - h * h));
162   Объявляет — float3 T = exp(-2 * ua_prime * cos(yt));
163   Если (p == 1)
164     Записывает в A значение Pow2(1 - f) * T
165   Иначе
166     Записывает в A значение Pow2(1 - f) * f * T * T
168 Возвращает A
```

<a id="sym-920249"></a>

## Omega

Shaders/Private/HairBsdf.ush, строка 171 · function

```
float Omega(uint p,float h,FHairTemp HairTemp)
```

AST · строки 171–176

```
173 Объявляет — float yi = asin(h);
174 Объявляет — float yt = asin(h / HairTemp.n_prime);
175 Возвращает 2 * p * yt - 2 * yi + p * PI
```

<a id="sym-920250"></a>

## AzimuthalScattering

Shaders/Private/HairBsdf.ush, строка 178 · function

```
float3 AzimuthalScattering(uint p,float Bp,float3 Color,FHairTemp HairTemp,uint2 Random)
```

AST · строки 178–196

```
180 Объявляет — float Phi = acos(HairTemp.CosPhi);
184 Объявляет — float Offset = float(Random.x & 0xffff) / (1 << 16);
186 Объявляет — uint Num = 16;
187 Объявляет — float3 Np = 0;
188 Цикл — for (uint i = 0; i < Num; i++)
190   Объявляет — float h = ((float)(i + Offset) / Num) * 2 - 1;
191   Обновляет Np операцией += с Attenuation(p, h, Color, HairTemp) * GaussianDetector(Bp, Phi - Omega(p, h, HairTemp))
193 Обновляет Np операцией *= с 2.0 / Num
195 Возвращает 0.5 * Np
```

<a id="sym-920251"></a>

## HairShadingRef

Shaders/Private/HairBsdf.ush, строка 200 · function

```
float3 HairShadingRef(FGBufferData GBuffer,float3 L,float3 V,half3 N,uint2 Random,uint HairComponents)
```

AST с фрагментами · строки 200–267

```
205 Объявляет — float ClampedRoughness = clamp(GBuffer.Roughness, 1 / 255.0f, 1.0f);
207 Объявляет — float n = 1.55;
209 Объявляет — FHairTemp HairTemp;
212 Записывает в HairTemp.VoL значение dot(V, L)
213 Записывает в HairTemp.SinThetaL значение dot(N, L)
214 Записывает в HairTemp.SinThetaV значение dot(N, V)
216 Записывает в HairTemp.CosThetaT значение sqrt(1 - Pow2((1 / n) * HairTemp.SinThetaL))
217 Записывает в HairTemp.CosThetaD значение cos(0.5 * abs(asin(HairTemp.SinThetaV) - asin(HairTemp.SinThetaL)))
219 Объявляет — float3 Lp = L - HairTemp.SinThetaL * N;
220 Объявляет — float3 Vp = V - HairTemp.SinThetaV * N;
221 Записывает в HairTemp.CosPhi значение dot(Lp, Vp) * rsqrt(dot(Lp, Lp) * dot(Vp, Vp))
222 Записывает в HairTemp.CosHalfPhi значение sqrt(0.5 + 0.5 * HairTemp.CosPhi)
224 Записывает в HairTemp.n_prime значение sqrt(n * n - 1 + Pow2(HairTemp.CosThetaD)) / HairTemp.CosThetaD
226 Объявляет — float Shift = 0.035;
227 Объявляет — float Alpha[] = { -Shift * 2, Shift, Shift * 4, };
233 Объявляет — float B[] = { Pow2(ClampedRoughness), Pow2(ClampedRoughness) / 2, Pow2(ClampedRoughness) * 2, };
240 Объявляет — float3 S = 0;
241 Объявляет — UNROLL for (uint p = 0;
241 Операция — p < 3
241 Фрагмент с неоднозначным синтаксисом — p++)
243 Если (p == 0 && (HairComponents & HAIR_COMPONENT_R) == 0)
243   Переходит к следующей итерации — continue;
244 Если (p == 1 && (HairComponents & HAIR_COMPONENT_TT) == 0)
244   Переходит к следующей итерации — continue;
245 Если (p == 2 && (HairComponents & HAIR_COMPONENT_TRT) == 0)
245   Переходит к следующей итерации — continue;
247 Объявляет — float SinThetaV = HairTemp.SinThetaV;
248 Объявляет — float Bp = B[p];
249 Если (p == 0)
251   Обновляет Bp операцией *= с sqrt(2.0) * HairTemp.CosHalfPhi
252   Объявляет — float sa, ca;
253   Вызывает sincos(Alpha[p], sa, ca)
254   Обновляет SinThetaV операцией -= с 2 * sa * (HairTemp.CosHalfPhi * ca * sqrt(1 - SinThetaV * SinThetaV) + sa * SinThetaV)
256 Иначе
258   Записывает в SinThetaV значение sin(asin(SinThetaV) - Alpha[p])
260 Объявляет — float Mp = LongitudinalScattering(Bp, HairTemp.SinThetaL, SinThetaV);
261 Объявляет — float3 Np = AzimuthalScattering(p, B[p], GBuffer.BaseColor, HairTemp, Random);
263 Объявляет — float3 Sp = Mp * Np;
264 Обновляет S операцией += с Sp
266 Возвращает S
```

<a id="sym-920252"></a>

## HairShading

Shaders/Private/HairBsdf.ush, строка 277 · function

```
float3 HairShading(FGBufferData GBuffer,float3 L,float3 V,half3 N,float Shadow,FHairTransmittanceData HairTransmittance,float InBacklit,float Area,uint2 Random)
```

AST · строки 277–405

```
282 Объявляет — float ClampedRoughness = clamp(GBuffer.Roughness, 1/255.0f, 1.0f);
285 Объявляет — const float Backlit = min(InBacklit, HairTransmittance.bUseBacklit ? GBuffer.CustomData.z : 1);
287 Ветка препроцессора — #if HAIR_REFERENCE
289   Объявляет — float3 S = HairShadingRef( GBuffer, L, V, N, Random );
291   Ветка препроцессора — #else
294     Объявляет — const float VoL = dot(V,L);
295     Объявляет — const float SinThetaL = clamp(dot(N,L), -1.f, 1.f);
296     Объявляет — const float SinThetaV = clamp(dot(N,V), -1.f, 1.f);
297     Объявляет — float CosThetaD = cos( 0.5 * abs( asinFast( SinThetaV ) - asinFast( SinThetaL ) ) );
301     Объявляет — const float3 Lp = L - SinThetaL * N;
302     Объявляет — const float3 Vp = V - SinThetaV * N;
303     Объявляет — const float CosPhi = dot(Lp,Vp) * rsqrt( dot(Lp,Lp) * dot(Vp,Vp) + 1e-4 );
304     Объявляет — const float CosHalfPhi = sqrt( saturate( 0.5 + 0.5 * CosPhi ) );
307     Объявляет — float n = 1.55;
309     Объявляет — float n_prime = 1.19 / CosThetaD + 0.36 * CosThetaD;
311     Объявляет — float Shift = 0.035;
312     Объявляет — float Alpha[] = { -Shift * 2, Shift, Shift * 4, };
318     Объявляет — float B[] = { Area + Pow2(ClampedRoughness), Area + Pow2(ClampedRoughness) / 2, Area + Pow2(ClampedRoughness) * 2, };
325     Объявляет — float3 S = 0;
326     Если (HairTransmittance.ScatteringComponent & HAIR_COMPONENT_R)
328       Объявляет — const float sa = sin(Alpha[0]);
329       Объявляет — const float ca = cos(Alpha[0]);
330       Объявляет — float ShiftR = 2 * sa * (ca * CosHalfPhi * sqrt(1 - SinThetaV * SinThetaV) + sa * SinThetaV);
331       Объявляет — float BScale = HairTransmittance.bUseSeparableR ? sqrt(2.0) * CosHalfPhi : 1;
332       Объявляет — float Mp = Hair_g(B[0] * BScale, SinThetaL + SinThetaV - ShiftR, HairTransmittance.bClampBSDFValue);
333       Объявляет — float Np = 0.25 * CosHalfPhi;
334       Объявляет — float Fp = Hair_F(sqrt(saturate(0.5 + 0.5 * VoL)));
335       Обновляет S операцией += с Mp * Np * Fp * (GBuffer.Specular * 2) * lerp(1, Backlit, saturate(-VoL))
339     Если (HairTransmittance.ScatteringComponent & HAIR_COMPONENT_TT)
341       Объявляет — float Mp = Hair_g( B[1], SinThetaL + SinThetaV - Alpha[1], HairTransmittance.bClampBSDFValue);
343       Объявляет — float a = 1 / n_prime;
346       Объявляет — float h = CosHalfPhi * ( 1 + a * ( 0.6 - 0.8 * CosPhi ) );
351       Объявляет — float f = Hair_F( CosThetaD * sqrt( saturate( 1 - h*h ) ) );
352       Объявляет — float Fp = Pow2(1 - f);
355       Объявляет — float3 Tp = 0;
356       Если (HairTransmittance.bUseLegacyAbsorption)
358         Записывает в Tp значение pow(abs(GBuffer.BaseColor), 0.5 * sqrt(1 - Pow2(h * a)) / CosThetaD)
360       Иначе
363         Объявляет — const float3 AbsorptionColor = HairColorToAbsorption(GBuffer.BaseColor);
364         Записывает в Tp значение exp(-AbsorptionColor * 2 * abs(1 - Pow2(h * a) / CosThetaD))
373       Объявляет — float Np = exp( -3.65 * CosPhi - 3.98 );
375       Обновляет S операцией += с Mp * Np * Fp * Tp * Backlit
379     Если (HairTransmittance.ScatteringComponent & HAIR_COMPONENT_TRT)
381       Объявляет — float Mp = Hair_g( B[2], SinThetaL + SinThetaV - Alpha[2], HairTransmittance.bClampBSDFValue);
384       Объявляет — float f = Hair_F( CosThetaD * 0.5 );
385       Объявляет — float Fp = Pow2(1 - f) * f;
387       Объявляет — float3 Tp = pow(abs(GBuffer.BaseColor), 0.8 / CosThetaD );
391       Объявляет — float Np = exp( 17 * CosPhi - 16.78 );
393       Обновляет S операцией += с Mp * Np * Fp * Tp
397 Если (HairTransmittance.ScatteringComponent & HAIR_COMPONENT_MULTISCATTER)
399   Записывает в S значение EvaluateHairMultipleScattering(HairTransmittance, ClampedRoughness, S)
400   Обновляет S операцией += с KajiyaKayDiffuseAttenuation(GBuffer, L, V, N, Shadow)
403 Записывает в S значение -min(-S, 0.0)
404 Возвращает S
```

<a id="sym-920253"></a>

## InitHairTransmittanceData

Shaders/Private/HairShadingCommon.ush, строка 34 · function

```
FHairTransmittanceData InitHairTransmittanceData(bool bMultipleScatterEnable=true)
```

AST · строки 34–48

```
36 Объявляет — FHairTransmittanceData o;
37 Записывает в o.bUseLegacyAbsorption значение true
38 Записывает в o.bUseSeparableR значение true
39 Записывает в o.bUseBacklit значение false
40 Записывает в o.bClampBSDFValue значение true
42 Записывает в o.OpaqueVisibility значение 1
43 Записывает в o.LocalScattering значение 0
44 Записывает в o.GlobalScattering значение 1
45 Записывает в o.ScatteringComponent значение HAIR_COMPONENT_R | HAIR_COMPONENT_TT | HAIR_COMPONENT_TRT | (bMultipleScatterEnable ? HAIR_COMPONENT_MULTISCATTER : 0)
47 Возвращает o
```

<a id="sym-920254"></a>

## InitHairStrandsTransmittanceData

Shaders/Private/HairShadingCommon.ush, строка 50 · function

```
FHairTransmittanceData InitHairStrandsTransmittanceData(bool bMultipleScatterEnable=false)
```

AST · строки 50–56

```
52 Объявляет — FHairTransmittanceData o = InitHairTransmittanceData(bMultipleScatterEnable);
53 Записывает в o.bUseLegacyAbsorption значение false
54 Записывает в o.bUseBacklit значение true
55 Возвращает o
```

<a id="sym-920255"></a>

## HairAbsorptionToColor

Shaders/Private/HairShadingCommon.ush, строка 62 · function

```
float3 HairAbsorptionToColor(float3 A,float B=0.3f)
```

AST · строки 62–70

```
64 Объявляет — const float b2 = B * B;
65 Объявляет — const float b3 = B * b2;
66 Объявляет — const float b4 = b2 * b2;
67 Объявляет — const float b5 = B * b4;
68 Объявляет — const float D = (5.969f - 0.215f * B + 2.532f * b2 - 10.73f * b3 + 5.574f * b4 + 0.245f * b5);
69 Возвращает exp(-sqrt(A) * D)
```

<a id="sym-920256"></a>

## HairColorToAbsorption

Shaders/Private/HairShadingCommon.ush, строка 73 · function

```
float3 HairColorToAbsorption(float3 C,float B=0.3f)
```

AST · строки 73–81

```
75 Объявляет — const float b2 = B * B;
76 Объявляет — const float b3 = B * b2;
77 Объявляет — const float b4 = b2 * b2;
78 Объявляет — const float b5 = B * b4;
79 Объявляет — const float D = (5.969f - 0.215f * B + 2.532f * b2 - 10.73f * b3 + 5.574f * b4 + 0.245f * b5);
80 Возвращает Pow2(log(C) / D)
```

<a id="sym-920257"></a>

## GetHairColorFromMelanin

Shaders/Private/HairShadingCommon.ush, строка 85 · function

```
float3 GetHairColorFromMelanin(float InMelanin,float InRedness,float3 InDyeColor)
```

AST · строки 85–97

```
87 Записывает в InMelanin значение saturate(InMelanin)
88 Записывает в InRedness значение saturate(InRedness)
89 Объявляет — const float Melanin = -log(max(1 - InMelanin, 0.0001f));
90 Объявляет — const float Eumelanin = Melanin * (1 - InRedness);
91 Объявляет — const float Pheomelanin = Melanin * InRedness;
93 Объявляет — const float3 DyeAbsorption = HairColorToAbsorption(saturate(InDyeColor));
94 Объявляет — const float3 Absorption = Eumelanin * float3(0.506f, 0.841f, 1.653f) + Pheomelanin * float3(0.343f, 0.733f, 1.924f);
96 Возвращает HairAbsorptionToColor(Absorption + DyeAbsorption)
```

<a id="sym-920258"></a>

## SampleMp

Shaders/Private/HairStrands/HairBsdfSample.ush, строка 13 · function

```
float2 SampleMp(float2 u,float Roughness,float cosThetaO,float sinThetaO)
```

AST · строки 13–26

```
15 Объявляет — const float v = Pow2(Roughness);
17 Записывает в u.x значение max(u.x, float(1e-5))
19 Объявляет — float cosTheta = 1 + v * log(u.x + (1 - u.x) * exp(-2 / v));
20 Объявляет — float sinTheta = sqrt(max(0.f, 1 - Pow2(cosTheta)));
21 Объявляет — float cosPhi = cos(2 * PI * u.y);
22 Объявляет — float sinThetaI = -cosTheta * sinThetaO + sinTheta * cosPhi * cosThetaO;
23 Объявляет — float cosThetaI = sqrt(max(0.f, 1 - Pow2(sinThetaI)));
25 Возвращает float2(cosThetaI, sinThetaI)
```

<a id="sym-920259"></a>

## Phi

Shaders/Private/HairStrands/HairBsdfSample.ush, строка 28 · function

```
float Phi(int p,float gammaO,float gammaT)
```

AST · строки 28–31

```
30 Возвращает 2 * p * gammaT - 2 * gammaO + p * PI
```

<a id="sym-920260"></a>

## SampleNp

Shaders/Private/HairStrands/HairBsdfSample.ush, строка 33 · function

```
float3 SampleNp(float h,float cosThetaO,float sinThetaO)
```

AST · строки 33–48

```
35 Объявляет — const float eta = 1.55f;
36 Объявляет — const float s = 0.11715981f;
37 Объявляет — const float gammaO = asin(h);
40 Объявляет — float etap = sqrt(eta * eta - Pow2(sinThetaO)) / cosThetaO;
41 Объявляет — float sinGammaT = h / etap;
42 Объявляет — float gammaT = asin(sinGammaT);
43 Возвращает float3( Phi(0, gammaO, gammaT), Phi(1, gammaO, gammaT), Phi(2, gammaO, gammaT))
```

<a id="sym-920261"></a>

## asinFast3

Shaders/Private/HairStrands/HairBsdfSample.ush, строка 50 · function

```
float3 asinFast3(float3 a)
```

AST · строки 50–56

```
52 Возвращает float3( asinFast(a.x), asinFast(a.y), asinFast(a.z))
```

<a id="sym-920262"></a>

## SampleHair

Shaders/Private/HairStrands/HairBsdfSample.ush, строка 58 · function

```
void SampleHair(float Roughness,float3 BaseColor,float Specular,float Backlit,float3 V,float3 T,float2 u0,float2 u1,uint HairComponents,inout float3 OutDirection,inout float3 OutWeight)
```

AST · строки 58–180

```
72 Объявляет — const float h = clamp(u1.x * 2 - 1, -1, 1);
74 Объявляет — const float Area = 0;
75 Объявляет — const float ClampedRoughness = clamp(Roughness, 1 / 255.0f, 1.0f);
77 Объявляет — const float SinThetaV = dot(T, V);
78 Объявляет — const float CosThetaV = sqrt(1 - SinThetaV * SinThetaV);
79 Объявляет — const float phiO = atan2(V.z, V.y);
81 Объявляет — const float3 dPhiL = SampleNp(h, CosThetaV, SinThetaV);
82 Объявляет — const float3 CosPhi = cos(dPhiL);
83 Объявляет — const float3 CosHalfPhi = cos(0.5f * dPhiL);
85 Объявляет — float Shift = 0.035;
87 Объявляет — const float sa = sin(-Shift * 2);
88 Объявляет — const float ca = cos(-Shift * 2);
89 Объявляет — const float ShiftR = 2 * sa* (ca * CosHalfPhi[0] * sqrt(1 - SinThetaV * SinThetaV) + sa * SinThetaV);
91 Объявляет — float3 Alpha = float3 ( ShiftR, Shift, Shift * 4 );
97 Объявляет — float B[] = { Area + Pow2(ClampedRoughness),// * sqrt(CosHalfPhi[0] * sqrt(2)), Area + Pow2(ClampedRoughness) / 2, Area + Pow2(ClampedRoughness) * 2, };
105 Объявляет — const float3 SinThetaL = sin(asin(SinThetaV) + Alpha);
106 Объявляет — const float3 CosThetaD = cos(0.5 * abs(asinFast(SinThetaV).xxx - asinFast3(SinThetaL)));
109 Объявляет — uint p = 0;
110 Объявляет — float3 Ap[3];
111 Записывает в Ap[0] значение 0.0
112 Записывает в Ap[1] значение 0.0
113 Записывает в Ap[2] значение 0.0
117 Если (HairComponents & HAIR_COMPONENT_R)
119   Объявляет — const float VoL = cos(abs(asinFast(SinThetaV) - asinFast(SinThetaL[0])));
121   Объявляет — float Np = 0.25 * CosHalfPhi[0];
122   Объявляет — float Fp = Hair_F(sqrt(saturate(0.5 + 0.5 * VoL)));
124   Записывает в Ap[0] значение Np * Fp * (Specular * 2)
127 Если (HairComponents & HAIR_COMPONENT_TT)
129   Объявляет — const float n = 1.55;
130   Объявляет — const float n_prime = 1.19 / CosThetaD[1] + 0.36 * CosThetaD[1];
131   Объявляет — float a = 1 / n_prime;
132   Объявляет — float h = CosHalfPhi[1] * (1 + a * (0.6 - 0.8 * CosPhi[1]));
133   Объявляет — float f = Hair_F(CosThetaD[1] * sqrt(saturate(1 - h * h)));
134   Объявляет — float Fp = Pow2(1 - f);
135   Объявляет — float3 Tp = pow(BaseColor, 0.5 * sqrt(1 - Pow2(h * a)) / CosThetaD[1]);
136   Объявляет — float Np = exp(-3.65 * CosPhi[1] - 3.98);
138   Записывает в Ap[1] значение Np * Fp * Tp * Backlit
141 Если (HairComponents & HAIR_COMPONENT_TRT)
144   Объявляет — float f = Hair_F(CosThetaD[2] * 0.5);
145   Объявляет — float Fp = Pow2(1 - f) * f;
146   Объявляет — float3 Tp = pow(BaseColor, 0.8 / CosThetaD[2]);
147   Объявляет — float Np = exp(17 * CosPhi[2] - 16.78);
149   Записывает в Ap[2] значение Np * Fp * Tp
152 Объявляет — const float3 AverageAp = float3(dot(Ap[0],0.333f), dot(Ap[1],0.333f), dot(Ap[2],0.333f));
153 Объявляет — const float Wp = max(1e-4, AverageAp.x + AverageAp.y + AverageAp.z);
154 Объявляет — const float3 LobePdf = AverageAp / Wp;
155 Если (u1.y <= LobePdf.x)
157   Записывает в p значение 0
159 Иначе
159   Если (u1.y < (LobePdf.x + LobePdf.y))
161     Записывает в p значение 1
163   Иначе
165     Записывает в p значение 2
170 Объявляет — const float SinThetaVp = sin(asin(SinThetaV) - Alpha[p]);
171 Объявляет — const float CosThetaVp = cos(acos(CosThetaV) - Alpha[p]);
173 Объявляет — const float2 CosSinThetaL = SampleMp(u0, B[p], CosThetaVp, SinThetaVp);
174 Объявляет — const float PhiL = phiO + dPhiL[p];
178 Записывает в OutWeight значение clamp(Ap[p] / Wp, 0, 2)
179 Записывает в OutDirection значение float3(CosSinThetaL.y, CosSinThetaL.x * cos(PhiL), CosSinThetaL.x * sin(PhiL))
```

<a id="sym-920263"></a>

## GetHairCardTextureIndex

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 36 · function

```
uint GetHairCardTextureIndex(uint InLayoutIndex,uint InAttribute)
```

AST · строки 36–53

```
39 Выбор ветви — switch (InAttribute)
41   Ветка EHairCardsVFAttribute_Depth
41     Возвращает LAYOUT_VALUES(InLayoutIndex, 0, 0, 1, 1)
42   Ветка EHairCardsVFAttribute_Seed
42     Возвращает LAYOUT_VALUES(InLayoutIndex, 3, 3, 1, 2)
43   Ветка EHairCardsVFAttribute_CoordU
43     Возвращает LAYOUT_VALUES(InLayoutIndex, 3, 3, 0, 0)
44   Ветка EHairCardsVFAttribute_GroupIndex
44     Возвращает LAYOUT_VALUES(InLayoutIndex, 9, 4, 9, 1)
45   Ветка EHairCardsVFAttribute_Roughness
45     Возвращает LAYOUT_VALUES(InLayoutIndex, 9, 9, 9, 9)
46   Ветка EHairCardsVFAttribute_RootUV
46     Возвращает LAYOUT_VALUES(InLayoutIndex, 9, 3, 9, 2)
47   Ветка EHairCardsVFAttribute_Color
47     Возвращает LAYOUT_VALUES(InLayoutIndex, 9, 4, 9, 1)
48   Ветка EHairCardsVFAttribute_Tangent
48     Возвращает LAYOUT_VALUES(InLayoutIndex, 2, 2, 0, 0)
49   Ветка EHairCardsVFAttribute_Coverage
49     Возвращает LAYOUT_VALUES(InLayoutIndex, 1, 1, 1, 2)
50   Ветка EHairCardsVFAttribute_Auxilary
50     Возвращает LAYOUT_VALUES(InLayoutIndex, 5, 5, 9, 9)
52 Возвращает 0
```

<a id="sym-920264"></a>

## IsHairCardTextureIndexValid

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 55 · function

```
bool IsHairCardTextureIndexValid(uint InLayoutIndex,uint InAttribute)
```

AST · строки 55–58

```
57 Возвращает GetHairCardTextureIndex(InLayoutIndex, InAttribute) < HAIR_CARDS_MAX_TEXTURE_COUNT
```

<a id="sym-920265"></a>

## GetHairCardChannelIndex

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 60 · function

```
uint GetHairCardChannelIndex(uint InLayoutIndex,uint InAttribute)
```

AST · строки 60–77

```
63 Выбор ветви — switch (InAttribute)
65   Ветка EHairCardsVFAttribute_Depth
65     Возвращает LAYOUT_VALUES(InLayoutIndex, 0, 0, 1, 2)
66   Ветка EHairCardsVFAttribute_Seed
66     Возвращает LAYOUT_VALUES(InLayoutIndex, 3, 3, 2, 2)
67   Ветка EHairCardsVFAttribute_CoordU
67     Возвращает LAYOUT_VALUES(InLayoutIndex, 2, 2, 3, 3)
68   Ветка EHairCardsVFAttribute_GroupIndex
68     Возвращает LAYOUT_VALUES(InLayoutIndex, 3, 3, 0, 3)
69   Ветка EHairCardsVFAttribute_Roughness
69     Возвращает LAYOUT_VALUES(InLayoutIndex, 3, 0, 3, 3)
70   Ветка EHairCardsVFAttribute_RootUV
70     Возвращает LAYOUT_VALUES(InLayoutIndex, 0, 0, 0, 0)
71   Ветка EHairCardsVFAttribute_Color
71     Возвращает LAYOUT_VALUES(InLayoutIndex, 0, 0, 0, 0)
72   Ветка EHairCardsVFAttribute_Tangent
72     Возвращает LAYOUT_VALUES(InLayoutIndex, 0, 0, 0, 0)
73   Ветка EHairCardsVFAttribute_Coverage
73     Возвращает LAYOUT_VALUES(InLayoutIndex, 0, 0, 0, 3)
74   Ветка EHairCardsVFAttribute_Auxilary
74     Возвращает LAYOUT_VALUES(InLayoutIndex, 0, 0, 0, 0)
76 Возвращает 0
```

<a id="sym-920266"></a>

## GetAtlasUV

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 90 · function

```
float2 GetAtlasUV(float2 In)
```

AST · строки 90–90

```
90 Возвращает float2(In.x, (HairCardsVF.Flags & EHairCardsVFlags_InvertedUV) ? 1 - In.y : In.y)
```

<a id="sym-920267"></a>

## HasHairCardsVertexColor

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 91 · function

```
bool HasHairCardsVertexColor()
```

AST · строки 91–91

```
91 Возвращает (HairCardsVF.Flags & EHairCardsVFlags_VertexColor)
```

<a id="sym-920268"></a>

## HasTextureBound

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 93 · function

```
bool HasTextureBound(uint In)
```

AST · строки 93–98

```
96 Объявляет — const uint TextureIndex = GetHairCardTextureIndex(HairCardsVF.LayoutIndex, In);
97 Возвращает (TextureIndex < HairCardsVF.TextureCount) && (HairCardsVF.Flags & (1u << TextureIndex)) != 0
```

<a id="sym-920269"></a>

## FetchAttributeTexture

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 101 · function

```
float4 FetchAttributeTexture(uint InTextureIndex,float2 InAtlasUV,float InBias)
```

AST · строки 101–111

```
103 Объявляет — float4 Out = 0;
104 Если (InTextureIndex == 0)
104   Записывает в Out значение Texture2DSampleBias(HairCardsVF.Texture0Texture, HairCardsVF.Texture0Sampler, InAtlasUV, InBias)
105 Иначе
105   Если (InTextureIndex == 1)
105     Записывает в Out значение Texture2DSampleBias(HairCardsVF.Texture1Texture, HairCardsVF.Texture1Sampler, InAtlasUV, InBias)
106   Иначе
106     Если (InTextureIndex == 2)
106       Записывает в Out значение Texture2DSampleBias(HairCardsVF.Texture2Texture, HairCardsVF.Texture2Sampler, InAtlasUV, InBias)
107     Иначе
107       Если (InTextureIndex == 3)
107         Записывает в Out значение Texture2DSampleBias(HairCardsVF.Texture3Texture, HairCardsVF.Texture3Sampler, InAtlasUV, InBias)
108       Иначе
108         Если (InTextureIndex == 4)
108           Записывает в Out значение Texture2DSampleBias(HairCardsVF.Texture4Texture, HairCardsVF.Texture4Sampler, InAtlasUV, InBias)
109         Иначе
109           Если (InTextureIndex == 5)
109             Записывает в Out значение Texture2DSampleBias(HairCardsVF.Texture5Texture, HairCardsVF.Texture5Sampler, InAtlasUV, InBias)
110 Возвращает Out
```

<a id="sym-920270"></a>

## FetchAttributeTexture

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 113 · function

```
float4 FetchAttributeTexture(uint InTextureIndex,float2 InAtlasUV)
```

AST · строки 113–123

```
115 Объявляет — float4 Out = 0;
116 Если (InTextureIndex == 0)
116   Записывает в Out значение Texture2DSample(HairCardsVF.Texture0Texture, HairCardsVF.Texture0Sampler, InAtlasUV)
117 Иначе
117   Если (InTextureIndex == 1)
117     Записывает в Out значение Texture2DSample(HairCardsVF.Texture1Texture, HairCardsVF.Texture1Sampler, InAtlasUV)
118   Иначе
118     Если (InTextureIndex == 2)
118       Записывает в Out значение Texture2DSample(HairCardsVF.Texture2Texture, HairCardsVF.Texture2Sampler, InAtlasUV)
119     Иначе
119       Если (InTextureIndex == 3)
119         Записывает в Out значение Texture2DSample(HairCardsVF.Texture3Texture, HairCardsVF.Texture3Sampler, InAtlasUV)
120       Иначе
120         Если (InTextureIndex == 4)
120           Записывает в Out значение Texture2DSample(HairCardsVF.Texture4Texture, HairCardsVF.Texture4Sampler, InAtlasUV)
121         Иначе
121           Если (InTextureIndex == 5)
121             Записывает в Out значение Texture2DSample(HairCardsVF.Texture5Texture, HairCardsVF.Texture5Sampler, InAtlasUV)
122 Возвращает Out
```

<a id="sym-920271"></a>

## FetchAttribute1

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 126 · function

```
float FetchAttribute1(uint In,float2 InAtlasUV,float InBias)
```

AST · строки 126–126

```
126 Объявляет — const float4 Value = FetchAttributeTexture(GetHairCardTextureIndex(HairCardsVF.LayoutIndex, In), InAtlasUV, InBias);
126 Возвращает Value[GetHairCardChannelIndex(HairCardsVF.LayoutIndex, In)]
```

<a id="sym-920272"></a>

## FetchAttribute1

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 127 · function

```
float FetchAttribute1(uint In,float2 InAtlasUV)
```

AST · строки 127–127

```
127 Объявляет — const float4 Value = FetchAttributeTexture(GetHairCardTextureIndex(HairCardsVF.LayoutIndex, In), InAtlasUV);
127 Возвращает Value[GetHairCardChannelIndex(HairCardsVF.LayoutIndex, In)]
```

<a id="sym-920273"></a>

## FetchAttribute2

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 128 · function

```
float2 FetchAttribute2(uint In,float2 InAtlasUV)
```

AST · строки 128–128

```
128 Объявляет — const float4 Value = FetchAttributeTexture(GetHairCardTextureIndex(HairCardsVF.LayoutIndex, In), InAtlasUV);
128 Возвращает GetHairCardChannelIndex(HairCardsVF.LayoutIndex, In) == 0 ? Value.xy : Value.zw
```

<a id="sym-920274"></a>

## FetchAttribute3

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 129 · function

```
float3 FetchAttribute3(uint In,float2 InAtlasUV)
```

AST · строки 129–129

```
129 Объявляет — const float4 Value = FetchAttributeTexture(GetHairCardTextureIndex(HairCardsVF.LayoutIndex, In), InAtlasUV);
129 Возвращает Value.xyz
```

<a id="sym-920275"></a>

## FetchAttribute4

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 130 · function

```
float4 FetchAttribute4(uint In,float2 InAtlasUV)
```

AST · строки 130–130

```
130 Объявляет — const float4 Value = FetchAttributeTexture(GetHairCardTextureIndex(HairCardsVF.LayoutIndex, In), InAtlasUV);
130 Возвращает Value
```

<a id="sym-920276"></a>

## GetDepthOffset

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 133 · function

```
float GetDepthOffset(float2 InAtlasUV)
```

AST · строки 133–133

```
133 Объявляет — float Out = 0;
133 Если (HasTextureBound(EHairCardsVFAttribute_Depth))
133   Записывает в Out значение FetchAttribute1(EHairCardsVFAttribute_Depth, InAtlasUV)
133 Возвращает Out
```

<a id="sym-920277"></a>

## GetSeed

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 134 · function

```
float GetSeed(float2 InAtlasUV)
```

AST · строки 134–134

```
134 Объявляет — float Out = 0;
134 Если (HasTextureBound(EHairCardsVFAttribute_Seed))
134   Записывает в Out значение FetchAttribute1(EHairCardsVFAttribute_Seed, InAtlasUV)
134 Возвращает Out
```

<a id="sym-920278"></a>

## GetCoordU

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 135 · function

```
float GetCoordU(float2 InAtlasUV)
```

AST · строки 135–135

```
135 Объявляет — float Out = 0;
135 Если (HasTextureBound(EHairCardsVFAttribute_CoordU))
135   Записывает в Out значение FetchAttribute1(EHairCardsVFAttribute_CoordU, InAtlasUV)
135 Возвращает Out
```

<a id="sym-920279"></a>

## GetGroupIndex

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 136 · function

```
float GetGroupIndex(float2 InAtlasUV,float InDefault)
```

AST · строки 136–136

```
136 Объявляет — float Out = InDefault;
136 Если (HasTextureBound(EHairCardsVFAttribute_GroupIndex))
136   Записывает в Out значение FetchAttribute1(EHairCardsVFAttribute_GroupIndex,InAtlasUV)
136   Обновляет Out операцией *= с 255.f
136 Возвращает Out
```

<a id="sym-920280"></a>

## GetRoughness

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 137 · function

```
float GetRoughness(float2 InAtlasUV,float InDefault)
```

AST · строки 137–137

```
137 Объявляет — float Out = InDefault;
137 Если (HasTextureBound(EHairCardsVFAttribute_Roughness))
137   Записывает в Out значение FetchAttribute1(EHairCardsVFAttribute_Roughness, InAtlasUV)
137 Возвращает Out
```

<a id="sym-920281"></a>

## GetCoverage

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 138 · function

```
float GetCoverage(float2 InAtlasUV,float InDefault)
```

AST · строки 138–138

```
138 Объявляет — float Out = InDefault;
138 Если (HasTextureBound(EHairCardsVFAttribute_Coverage))
138   Записывает в Out значение FetchAttribute1(EHairCardsVFAttribute_Coverage, InAtlasUV, HairCardsVF.CoverageBias)
138 Возвращает Out
```

<a id="sym-920282"></a>

## GetRootUV

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 139 · function

```
float2 GetRootUV(float2 InAtlasUV,float2 InDefault)
```

AST · строки 139–139

```
139 Объявляет — float2 Out = InDefault;
139 Если (HasTextureBound(EHairCardsVFAttribute_RootUV))
139   Записывает в Out значение FetchAttribute2(EHairCardsVFAttribute_RootUV, InAtlasUV)
139 Возвращает Out
```

<a id="sym-920283"></a>

## GetColor

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 140 · function

```
float3 GetColor(float2 InAtlasUV,float3 InDefault)
```

AST · строки 140–140

```
140 Объявляет — float3 Out = InDefault;
140 Если (HasTextureBound(EHairCardsVFAttribute_Color))
140   Записывает в Out значение FetchAttribute3(EHairCardsVFAttribute_Color, InAtlasUV)
140   Записывает в Out значение Pow2(Out)
140 Возвращает Out
```

<a id="sym-920284"></a>

## GetTangent

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 141 · function

```
float3 GetTangent(float2 InAtlasUV,float3 InDefault)
```

AST · строки 141–141

```
141 Объявляет — float3 Out = InDefault;
141 Если (HasTextureBound(EHairCardsVFAttribute_Tangent))
141   Записывает в Out значение FetchAttribute3(EHairCardsVFAttribute_Tangent, InAtlasUV)
141   Записывает в Out значение Out*2-1.f
141 Возвращает Out
```

<a id="sym-920285"></a>

## GetAuxilary

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 142 · function

```
float4 GetAuxilary(float2 InAtlasUV,float4 InDefault)
```

AST · строки 142–142

```
142 Объявляет — float4 Out = InDefault;
142 Если (HasTextureBound(EHairCardsVFAttribute_Auxilary))
142   Записывает в Out значение FetchAttribute4(EHairCardsVFAttribute_Auxilary, InAtlasUV)
142 Возвращает Out
```

<a id="sym-920286"></a>

## GetHairCardsDepth

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 147 · function

```
float GetHairCardsDepth(float2 InAtlasUV,float InDeviceZ)
```

AST · строки 147–152

```
149 Объявляет — const float SceneDepthOffset = GetDepthOffset(InAtlasUV);
150 Объявляет — const float SceneDepth = ConvertFromDeviceZ(InDeviceZ);
151 Возвращает ConvertToDeviceZ(SceneDepth + SceneDepthOffset)
```

<a id="sym-920287"></a>

## GetHairCardsTangent

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 154 · function

```
float3 GetHairCardsTangent(float2 InAtlasUV,half3x3 TangentToWorld,bool bUseTangentSpace)
```

AST · строки 154–159

```
156 Объявляет — const float3 LocalTangent = GetTangent(InAtlasUV, float3(0, 1, 0));
157 Объявляет — const float3 WorldTangent = mul(LocalTangent, TangentToWorld);
158 Возвращает bUseTangentSpace ? LocalTangent : WorldTangent
```

<a id="sym-920288"></a>

## GetHairCardsCoverage

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 161 · function

```
float GetHairCardsCoverage(float2 InAtlasUV)
```

Возвращает результат GetCoverage с аргументами InAtlasUV, 1.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает GetCoverage(InAtlasUV, 1.f)
```

<a id="sym-920289"></a>

## GetHairCardsAuxilaryData

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 166 · function

```
float4 GetHairCardsAuxilaryData(float2 InAtlasUV)
```

Возвращает результат GetAuxilary с аргументами InAtlasUV, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает GetAuxilary(InAtlasUV, 0.f)
```

<a id="sym-920290"></a>

## GetHairCardsUV

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 171 · function

```
float2 GetHairCardsUV(float2 InAtlasUV)
```

AST · строки 171–174

```
173 Возвращает float2(GetCoordU(InAtlasUV), 0.5f)
```

<a id="sym-920291"></a>

## GetHairCardsDimensions

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 176 · function

```
float2 GetHairCardsDimensions(float2 InAtlasUV,float HairPrimitiveLength)
```

Возвращает результат float2 с аргументами HairPrimitiveLength, 0.01f/*WorldRadius*/. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает float2(HairPrimitiveLength, 0.01f/*WorldRadius*/)
```

<a id="sym-920292"></a>

## GetHairCardsRootUV

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 181 · function

```
float2 GetHairCardsRootUV(float2 InAtlasUV,float2 InRootUV)
```

AST · строки 181–186

```
185 Возвращает GetRootUV(InAtlasUV, float2(InRootUV.x, 1.0 - InRootUV.y))
```

<a id="sym-920293"></a>

## GetHairCardsSeed

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 188 · function

```
float GetHairCardsSeed(float2 InAtlasUV)
```

Возвращает результат GetSeed с аргументами InAtlasUV. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает GetSeed(InAtlasUV)
```

<a id="sym-920294"></a>

## GetHairCardsClumpID

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 193 · function

```
uint3 GetHairCardsClumpID(float2 InAtlasUV)
```

AST · строки 193–196

```
195 Возвращает 0
```

<a id="sym-920295"></a>

## GetHairCardsColor

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 198 · function

```
float3 GetHairCardsColor(float2 InAtlasUV,float3 InColor)
```

AST · строки 198–202

```
200 Объявляет — float3 OutColor = GetColor(InAtlasUV, InColor);
201 Возвращает HairCardsVF.LayoutIndex == 3 ? float3(OutColor.xy, 0) : OutColor
```

<a id="sym-920296"></a>

## GetHairCardsRoughness

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 204 · function

```
float GetHairCardsRoughness(float2 InAtlasUV,float InCardRoughness)
```

AST · строки 204–208

```
207 Возвращает (HairCardsVF.Flags & EHairCardsVFAttribute_Roughness) ? 0 : InCardRoughness
```

<a id="sym-920297"></a>

## GetHairCardsAO

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 210 · function

```
float GetHairCardsAO(float2 InAtlasUV,float InAO)
```

AST · строки 210–213

```
212 Возвращает 1.0f
```

<a id="sym-920298"></a>

## GetHairCardsGroupIndex

Shaders/Private/HairStrands/HairCardsAttributeCommon.ush, строка 215 · function

```
float GetHairCardsGroupIndex(float2 InAtlasUV,float InCardGroupIndex)
```

Возвращает результат GetGroupIndex с аргументами InAtlasUV, InCardGroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–220

```
219 Возвращает GetGroupIndex(InAtlasUV, InCardGroupIndex)
```

<a id="sym-920299"></a>

## ComputeDynamicGeometryOffset

Shaders/Private/HairStrands/HairCardsDeformation.usf, строка 44 · function

```
float3 ComputeDynamicGeometryOffset(uint GuideIndex,float GuideVertexWeight,FHairMeshBasis RestBasis,FHairMeshBasis DeformedBasis,float3 GuideDeformedPositionOffset)
```

AST · строки 44–58

```
51 Объявляет — const float3 RestGuidePoint = ReadHairControlPointPosition(GuideRestPositionBuffer, GuideIndex, GuideRestPositionOffset);
52 Объявляет — const float3 LocalRestGuidePoint = ToTriangle(RestGuidePoint, RestBasis);
54 Объявляет — const float3 DeformedGuidePoint = ReadHairControlPointPosition(GuideDeformedPositionBuffer, GuideIndex, GuideDeformedPositionOffset);
55 Объявляет — const float3 LocalDeformedGuidePoint = ToTriangle(DeformedGuidePoint, DeformedBasis);
57 Возвращает (LocalDeformedGuidePoint - LocalRestGuidePoint) * GuideVertexWeight
```

<a id="sym-920300"></a>

## TransformTangent

Shaders/Private/HairStrands/HairCardsDeformation.usf, строка 61 · function

```
void TransformTangent(uint InVertexId,uint InOffset,FHairMeshBasis InRestBasis,FHairMeshBasis InDeformedBasis)
```

AST · строки 61–71

```
67 Объявляет — float4 Rest = CardsRestTangentBuffer[InVertexId * 2 + InOffset];
68 Объявляет — float3 Local = VectorToTriangle(Rest.xyz, InRestBasis);
69 Объявляет — float3 Deformed = VectorToWorld(Local, InDeformedBasis);
70 Записывает в CardsDeformedTangentBuffer[InVertexId * 2 + InOffset] значение float4(Deformed, Rest.w)
```

<a id="sym-920301"></a>

## CopyTangent

Shaders/Private/HairStrands/HairCardsDeformation.usf, строка 73 · function

```
void CopyTangent(uint InVertexId,uint InOffset)
```

AST · строки 73–76

```
75 Записывает в CardsDeformedTangentBuffer[InVertexId * 2 + InOffset] значение CardsRestTangentBuffer[InVertexId * 2 + InOffset]
```

<a id="sym-920302"></a>

## ConstructBasis

Shaders/Private/HairStrands/HairCardsDeformation.usf, строка 78 · function

```
const FHairMeshBasis ConstructBasis(float3 GuideP0,float3 GuideP1,float3 P)
```

AST · строки 78–95

```
80 Объявляет — FHairMeshBasis Out;
82 Объявляет — const float3 V0 = P;
83 Объявляет — const float3 V1 = GuideP0;
84 Объявляет — const float3 V2 = GuideP1;
86 Объявляет — const float3 E0 = (V1 - V0).xyz;
87 Объявляет — const float3 E1 = (V2 - V0).xyz;
90 Записывает в Out.BaseO значение P
91 Записывает в Out.BaseN значение normalize(cross(E1, E0))
92 Записывает в Out.BaseT значение normalize(E0)
93 Записывает в Out.BaseB значение normalize(cross(Out.BaseT, Out.BaseN))
94 Возвращает Out
```

<a id="sym-920303"></a>

## AddLineTriangle

Shaders/Private/HairStrands/HairCardsDeformation.usf, строка 192 · prototype

```
AddLineTriangle(WP0,WP1,WP2,ColorOrange)
```

Вхождение вызова · строки 192–192

```
192 В теле другой функции вызывается AddLineTriangle(WP0, WP1, WP2, ColorOrange). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920304"></a>

## GetPixelWorldRadius

Shaders/Private/HairStrands/HairCardsGeneration.usf, строка 40 · function

```
float GetPixelWorldRadius()
```

AST · строки 40–43

```
42 Возвращает select(IsOrthoProjection(), 0.5f, 0.5f * max(length(Raster_AxisX) / float(Atlas_RectResolution.x), length(Raster_AxisY) / float(Atlas_RectResolution.y)))
```

<a id="sym-920305"></a>

## AddAABBWS

Shaders/Private/HairStrands/HairCardsGeneration.usf, строка 207 · prototype

```
AddAABBWS(Raster_MinBound,Raster_MaxBound,Color)
```

Вхождение вызова · строки 207–207

```
207 В теле другой функции вызывается AddAABBWS(Raster_MinBound, Raster_MaxBound, Color). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920306"></a>

## AddLineWS

Shaders/Private/HairStrands/HairCardsGeneration.usf, строка 252 · prototype

```
AddLineWS(CP0,CP1,Color,Color)
```

Вхождение вызова · строки 252–252

```
252 В теле другой функции вызывается AddLineWS(CP0, CP1, Color, Color). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920307"></a>

## AddLineWS

Shaders/Private/HairStrands/HairCardsGeneration.usf, строка 278 · prototype

```
AddLineWS(RayP0,RayP1,Color,Color)
```

Вхождение вызова · строки 278–278

```
278 В теле другой функции вызывается AddLineWS(RayP0, RayP1, Color, Color). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920308"></a>

## LineLineIntersect

Shaders/Private/HairStrands/HairCardsTextureCommon.ush, строка 8 · function

```
float2 LineLineIntersect(float3 p1,float3 p2,float3 p3,float3 p4)
```

AST · строки 8–33

```
10 Объявляет — float3 p13, p43, p21;
11 Объявляет — float d1343, d4321, d1321, d4343, d2121;
12 Объявляет — float numer, denom;
13 Объявляет — float mua;
15 Записывает в p13 значение p1 - p3
16 Записывает в p43 значение p4 - p3
17 Записывает в p21 значение p2 - p1
19 Записывает в d1343 значение dot(p13, p43)
20 Записывает в d4321 значение dot(p43, p21)
21 Записывает в d1321 значение dot(p13, p21)
22 Записывает в d4343 значение dot(p43, p43)
23 Записывает в d2121 значение dot(p21, p21)
25 Записывает в denom значение d2121 * d4343 - d4321 * d4321
28 Записывает в numer значение d1343 * d4321 - d1321 * d4343
30 Записывает в mua значение numer / denom
31 Записывает в mua значение clamp(mua, 0.0, 1.0)
32 Возвращает float2(mua, (d1343 + d4321 * mua) / d4343)
```

<a id="sym-920309"></a>

## Intersection

Shaders/Private/HairStrands/HairCardsTextureCommon.ush, строка 35 · function

```
float Intersection(float3 InP0,float3 InP1,float3 RayP0,float3 RayP1,float Radius,inout float OutU)
```

AST · строки 35–54

```
37 Объявляет — float3 P1 = InP0;
38 Объявляет — float3 P2 = InP1;
39 Объявляет — float3 P3 = RayP0;
40 Объявляет — float3 P4 = RayP1;
43 Объявляет — float2 muab = LineLineIntersect(P1, P2, P3, P4);
46 Объявляет — float3 pa = P1 + muab.x * (P2 - P1);
47 Объявляет — float3 pb = P3 + muab.y * (P4 - P3);
50 Объявляет — const float sample = length(pa - pb) / Radius;
51 Записывает в OutU значение muab.x
53 Возвращает sample < 1 ? muab.y : -1
```

<a id="sym-920310"></a>

## LoadVertexFactoryInputForHGS

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 78 · function

```
FVertexFactoryInput LoadVertexFactoryInputForHGS(uint TriangleIndex,int VertexIndex)
```

AST · строки 78–91

```
80 Объявляет — FTriangleBaseAttributes TriangleAttributes = LoadTriangleBaseAttributes(TriangleIndex);
82 Объявляет — FVertexFactoryInput Input = (FVertexFactoryInput)0;
83 Ветка препроцессора — #if MANUAL_VERTEX_FETCH
84   Записывает в Input.VertexId значение TriangleAttributes.Indices[VertexIndex]
88 Вызывает VF_GPUSCENE_SET_INPUT_FOR_RT(Input, GetInstanceUserData(), 0U)
90 Возвращает Input
```

<a id="sym-920311"></a>

## GetPrimitiveData

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 111 · function

```
FPrimitiveSceneData GetPrimitiveData(FVertexFactoryIntermediates Intermediates)
```

AST · строки 111–114

```
113 Возвращает Intermediates.SceneData.Primitive
```

<a id="sym-920312"></a>

## GetHairVertexFetchId

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 116 · function

```
uint GetHairVertexFetchId(FVertexFactoryInput Input)
```

AST · строки 116–123

```
118 Ветка препроцессора — #if MANUAL_VERTEX_FETCH
119   Возвращает min(Input.VertexId, HairCardsVF.MaxVertexCount - 1u)
120   Ветка препроцессора — #else
121     Возвращает 0u
```

<a id="sym-920313"></a>

## GetVertexPosition

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 134 · function

```
FHairCardsPoint GetVertexPosition(FVertexFactoryInput Input)
```

AST с фрагментами · строки 134–163

```
136 Объявляет — half4 VertexColors = 0;
137 Ветка препроцессора — #if MANUAL_VERTEX_FETCH
138   Объявляет — const uint VertexFetchId = GetHairVertexFetchId(Input);
139   Объявляет — const float4 Data = HairCardsVF.PositionBuffer[VertexFetchId];
140   Объявляет — const float4 Materials = HairCardsVF.MaterialsBuffer[VertexFetchId];
141   Если (HasHairCardsVertexColor())
143     Записывает в VertexColors значение HairCardsVF.VertexColorsBuffer[VertexFetchId]
143     Операция — FMANUALFETCH_COLOR_COMPONENT_SWIZZLE
145   Ветка препроцессора — #else
146     Объявляет — const float4 Data = Input.Position;
147     Объявляет — const float4 Materials = Input.Materials;
148     Если (HasHairCardsVertexColor())
150       Записывает в VertexColors значение Input.VertexColors
150       Операция — FCOLOR_COMPONENT_SWIZZLE
154 Объявляет — const uint EncodedW = asuint(Data.w);
156 Объявляет — FHairCardsPoint Out;
157 Записывает в Out.Position значение Data.xyz
158 Записывает в Out.CardLength значение f16tof32(EncodedW & 0xFFFF)
159 Записывает в Out.GroupIndex значение (EncodedW>>16u)
160 Записывает в Out.Materials значение float4(Materials.xyz*Materials.xyz, Materials.w)
161 Записывает в Out.VertexColors значение VertexColors
162 Возвращает Out
```

<a id="sym-920314"></a>

## GetVertexPreviousPosition

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 165 · function

```
float3 GetVertexPreviousPosition(FVertexFactoryInput Input)
```

AST · строки 165–174

```
167 Ветка препроцессора — #if MANUAL_VERTEX_FETCH
168   Объявляет — const uint VertexFetchId = GetHairVertexFetchId(Input);
169   Объявляет — const float4 Data = HairCardsVF.PreviousPositionBuffer[VertexFetchId];
170   Ветка препроцессора — #else
171     Объявляет — const float4 Data = Input.PrevPosition;
173 Возвращает Data.xyz
```

<a id="sym-920315"></a>

## GetSegmentUVCoord

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 177 · function

```
float2 GetSegmentUVCoord(FVertexFactoryInput Input)
```

AST · строки 177–184

```
183 Возвращает 0
```

<a id="sym-920316"></a>

## GetMaterialPixelParameters

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 187 · function

```
FMaterialPixelParameters GetMaterialPixelParameters(FVertexFactoryInterpolantsVSToPS Interpolants,float4 SvPosition)
```

AST с фрагментами · строки 187–219

```
190 Объявляет — FMaterialPixelParameters Result = MakeInitializedMaterialPixelParameters();
192 Объявляет — half3 TangentToWorld0 = GetTangentToWorld0(Interpolants).xyz;
193 Объявляет — half4 TangentToWorld2 = GetTangentToWorld2(Interpolants);
194 Записывает в Result.UnMirrored значение TangentToWorld2.w
196 Записывает в Result.TangentToWorld значение AssembleTangentToWorld( TangentToWorld0, TangentToWorld2 )
197 Ветка препроцессора — #if USE_WORLDVERTEXNORMAL_CENTER_INTERPOLATION
198   Записывает в Result.WorldVertexNormal_Center значение Interpolants.TangentToWorld2_Center.xyz
201 Записывает в Result.TwoSidedSign значение 1
202 Записывает в Result.PrimitiveId значение ToScalarMemory(GetPrimitiveId(Interpolants))
203 Записывает в Result.HairPrimitiveUV значение float2(Interpolants.HairPrimitiveUV)
204 Записывает в Result.HairPrimitiveRootUV значение float2(Interpolants.HairPrimitiveRootUV)
205 Записывает в Result.HairPrimitiveLength значение Interpolants.HairPrimitiveLength
206 Записывает в Result.HairPrimitiveGroupIndex значение Interpolants.HairPrimitiveGroupIndex
207 Записывает в Result.HairPrimitiveMaterial значение Interpolants.HairPrimitiveMaterial
208 Записывает в Result.VertexColor значение GetColor(Interpolants)
210 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
211   Объявляет — UNROLL for (int CoordinateIndex = 0;
212   Операция — CoordinateIndex < NUM_TEX_COORD_INTERPOLATORS
212   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
214   Записывает в Result.TexCoords[CoordinateIndex] значение GetUV(Interpolants, CoordinateIndex)
218 Возвращает Result
```

<a id="sym-920317"></a>

## CalcTangentToWorldNoScale

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 221 · function

```
half3x3 CalcTangentToWorldNoScale(FVertexFactoryIntermediates Intermediates,half3x3 TangentToLocal)
```

AST · строки 221–229

```
223 Объявляет — half3x3 LocalToWorld = DFToFloat3x3(GetPrimitiveData(Intermediates).LocalToWorld);
224 Объявляет — half3 InvScale = GetPrimitiveData(Intermediates).InvNonUniformScale;
225 Обновляет LocalToWorld[0] операцией *= с InvScale.x
226 Обновляет LocalToWorld[1] операцией *= с InvScale.y
227 Обновляет LocalToWorld[2] операцией *= с InvScale.z
228 Возвращает mul(TangentToLocal, LocalToWorld)
```

<a id="sym-920318"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 231 · prototype

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0921.md#sym-920336)

<a id="sym-920319"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 232 · prototype

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

[Разбор связанной реализации](symbols-0921.md#sym-920329)

<a id="sym-920320"></a>

## GetRootUVsAtlasUVs

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 234 · function

```
void GetRootUVsAtlasUVs(FVertexFactoryInput Input,inout float2 OutAtlasUV,inout float2 OutRootUV)
```

AST · строки 234–246

```
236 Ветка препроцессора — #if MANUAL_VERTEX_FETCH
237   Объявляет — const uint NumFetchUVs = DivideAndRoundUp2(HairCardsVF.NumUVs);
238   Объявляет — const uint UVFetchIndex = Input.VertexId * NumFetchUVs;
239   Объявляет — const float4 UVs = HairCardsVF.UVsBuffer[UVFetchIndex];
240   Записывает в OutRootUV значение UVs.xy
241   Записывает в OutAtlasUV значение UVs.zw
242   Ветка препроцессора — #else
243     Записывает в OutRootUV значение Input.UVs.xy
244     Записывает в OutAtlasUV значение Input.UVs.zw
```

<a id="sym-920321"></a>

## GetTexCoords

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 249 · function

```
void GetTexCoords(FVertexFactoryInput Input,inout float2 OutTexCoords[NUM_MATERIAL_TEXCOORDS_VERTEX])
```

AST с фрагментами · строки 249–291

```
251 Ветка препроцессора — #if MANUAL_VERTEX_FETCH
252   Объявляет — const uint NumFetchUVs = DivideAndRoundUp2(HairCardsVF.NumUVs);
253   Объявляет — UNROLL for (uint CoordIndex = 0;
254   Операция — CoordIndex < NUM_MATERIAL_TEXCOORDS_VERTEX
254   Фрагмент с неоднозначным синтаксисом — ++CoordIndex)
256   Записывает в OutTexCoords[CoordIndex] значение 0
257   Объявляет — const uint ReadCoordIndex = CoordIndex + 1;
258   Если (ReadCoordIndex < HairCardsVF.NumUVs)
260     Объявляет — const uint FetchIndex = Input.VertexId * NumFetchUVs + (ReadCoordIndex >> 1u);
261     Объявляет — const float4 PackedUVs = HairCardsVF.UVsBuffer[FetchIndex];
262     Записывает в OutTexCoords[CoordIndex] значение (CoordIndex & 1) == 0 ? PackedUVs.zw : PackedUVs.xy
265   Ветка препроцессора — #else // MANUAL_VERTEX_FETCH
266     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 0
267       Записывает в OutTexCoords[0] значение Input.TexCoords0.xy
269     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 1
270       Записывает в OutTexCoords[1] значение Input.TexCoords0.zw
272     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 2
273       Записывает в OutTexCoords[2] значение Input.TexCoords1.xy
275     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 3
276       Записывает в OutTexCoords[3] значение Input.TexCoords1.zw
278     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 4
279       Записывает в OutTexCoords[4] значение Input.TexCoords2.xy
281     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 5
282       Записывает в OutTexCoords[5] значение Input.TexCoords2.zw
284     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 6
285       Записывает в OutTexCoords[6] значение Input.TexCoords3.xy
287     Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX > 7
288       Записывает в OutTexCoords[7] значение Input.TexCoords3.zw
```

<a id="sym-920322"></a>

## GetMaterialVertexParameters

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 295 · function

```
FMaterialVertexParameters GetMaterialVertexParameters(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 WorldPosition,half3x3 TangentToLocal,bool bIsPreviousFrame=false)
```

AST · строки 295–332

```
302 Объявляет — FMaterialVertexParameters Result = MakeInitializedMaterialVertexParameters();
303 Записывает в Result.SceneData значение Intermediates.SceneData
305 Записывает в Result.WorldPosition значение WorldPosition
306 Если (bIsPreviousFrame)
308   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetPreviousInstanceSpacePosition(Input, Intermediates)
310 Иначе
312   Записывает в Result.PositionInstanceSpace значение VertexFactoryGetInstanceSpacePosition(Input, Intermediates)
314 Записывает в Result.PositionPrimitiveSpace значение Result.PositionInstanceSpace
316 Записывает в Result.VertexColor значение Intermediates.VertexColors
319 Записывает в Result.TangentToWorld значение Intermediates.TangentToWorld
321 Записывает в Result.PrevFrameLocalToWorld значение GetPrimitiveData(Intermediates).PreviousLocalToWorld
322 Записывает в Result.PreSkinnedPosition значение GetVertexPreviousPosition(Input)
323 Записывает в Result.PreSkinnedNormal значение TangentToLocal[2]
325 Записывает в Result.LWCData значение MakeMaterialLWCData(Result)
327 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS_VERTEX
328   Вызывает GetTexCoords(Input, Result.TexCoords)
331 Возвращает Result
```

<a id="sym-920323"></a>

## CalcWorldPosition

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 334 · function

```
float4 CalcWorldPosition(float3 Position,FDFMatrix LocalToWorld)
```

Возвращает результат TransformLocalToTranslatedWorld с аргументами Position, LocalToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает TransformLocalToTranslatedWorld(Position, LocalToWorld)
```

<a id="sym-920324"></a>

## CalcTangentToLocal

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 339 · function

```
half3x3 CalcTangentToLocal(FVertexFactoryInput Input,inout float TangentSign)
```

AST · строки 339–366

```
341 Ветка препроцессора — #if MANUAL_VERTEX_FETCH
342   Объявляет — const uint VertexFetchId = GetHairVertexFetchId(Input);
343   Объявляет — const half3 TangentInputX = HairCardsVF.NormalsBuffer[VertexFetchId * 2 + 0].xyz;
344   Объявляет — const half4 TangentInputZ = HairCardsVF.NormalsBuffer[VertexFetchId * 2 + 1];
345   Ветка препроцессора — #else
346     Объявляет — const half3 TangentInputX = Input.TangentX.xyz;
347     Объявляет — const half4 TangentInputZ = Input.TangentZ;
350 Объявляет — half3 TangentX = TangentBias(TangentInputX);
351 Объявляет — half4 TangentZ = TangentBias(TangentInputZ);
352 Записывает в TangentSign значение TangentZ.w
355 Объявляет — half3 TangentY = cross(TangentZ.xyz, TangentX) * TangentZ.w;
360 Объявляет — half3x3 Result;
361 Записывает в Result[0] значение cross(TangentY, TangentZ.xyz) * TangentZ.w
362 Записывает в Result[1] значение TangentY
363 Записывает в Result[2] значение TangentZ.xyz
365 Возвращает Result
```

<a id="sym-920325"></a>

## CalcTangentToWorld

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 368 · function

```
half3x3 CalcTangentToWorld(FVertexFactoryIntermediates Intermediates,half3x3 TangentToLocal)
```

AST · строки 368–372

```
370 Объявляет — half3x3 TangentToWorld = CalcTangentToWorldNoScale(Intermediates, TangentToLocal);
371 Возвращает TangentToWorld
```

<a id="sym-920326"></a>

## GetVertexFactoryIntermediates

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 374 · function

```
FVertexFactoryIntermediates GetVertexFactoryIntermediates(FVertexFactoryInput Input)
```

AST · строки 374–390

```
376 Объявляет — FHairCardsPoint CardsPoint = GetVertexPosition(Input);
378 Объявляет — FVertexFactoryIntermediates Intermediates;
379 Записывает в Intermediates.SceneData значение VF_GPUSCENE_GET_INTERMEDIATES(Input)
380 Записывает в Intermediates.HairPrimitiveLength значение CardsPoint.CardLength
381 Записывает в Intermediates.HairPrimitiveGroupIndex значение CardsPoint.GroupIndex
382 Записывает в Intermediates.HairPrimitiveMaterial значение CardsPoint.Materials
383 Записывает в Intermediates.VertexColors значение CardsPoint.VertexColors
385 Объявляет — float TangentSign;
386 Записывает в Intermediates.TangentToLocal значение CalcTangentToLocal(Input, TangentSign)
387 Записывает в Intermediates.TangentToWorld значение CalcTangentToWorld(Intermediates,Intermediates.TangentToLocal)
388 Записывает в Intermediates.TangentToWorldSign значение TangentSign * GetPrimitive_DeterminantSign_FromFlags(GetPrimitiveData(Intermediates).Flags)
389 Возвращает Intermediates
```

<a id="sym-920327"></a>

## VertexFactoryGetTangentToLocal

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 399 · function

```
half3x3 VertexFactoryGetTangentToLocal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 399–402

```
401 Возвращает Intermediates.TangentToLocal
```

<a id="sym-920328"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 405 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 405–410

```
407 Объявляет — const float3 VertexPosition = GetVertexPosition(Input).Position;
408 Объявляет — const float4 WorldPosition = CalcWorldPosition(VertexPosition, GetPrimitiveData(Intermediates).LocalToWorld);
409 Возвращает WorldPosition
```

<a id="sym-920329"></a>

## VertexFactoryGetInstanceSpacePosition

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 412 · function

```
float3 VertexFactoryGetInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 412–415

```
414 Возвращает GetVertexPosition(Input).Position
```

<a id="sym-920330"></a>

## VertexFactoryGetRasterizedWorldPosition

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 417 · function

```
float4 VertexFactoryGetRasterizedWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float4 InWorldPosition)
```

AST · строки 417–420

```
419 Возвращает InWorldPosition
```

<a id="sym-920331"></a>

## VertexFactoryGetPositionForVertexLighting

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 422 · function

```
float3 VertexFactoryGetPositionForVertexLighting(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,float3 TranslatedWorldPosition)
```

AST · строки 422–425

```
424 Возвращает TranslatedWorldPosition
```

<a id="sym-920332"></a>

## VertexFactoryGetInterpolantsVSToPS

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 427 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryGetInterpolantsVSToPS(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST с фрагментами · строки 427–462

```
429 Объявляет — FVertexFactoryInterpolantsVSToPS Interpolants;
433 Записывает в Interpolants значение (FVertexFactoryInterpolantsVSToPS)0
435 Вызывает SetTangents(Interpolants, Intermediates.TangentToWorld[0], Intermediates.TangentToWorld[2], Intermediates.TangentToWorldSign)
436 Вызывает SetColor(Interpolants, Intermediates.VertexColors)
438 Объявляет — FHairCardsPoint CardsPoint = GetVertexPosition(Input);
439 Записывает в Interpolants.HairPrimitiveLength значение CardsPoint.CardLength
440 Записывает в Interpolants.HairPrimitiveGroupIndex значение CardsPoint.GroupIndex
441 Записывает в Interpolants.HairPrimitiveMaterial значение CardsPoint.Materials
443 Вызывает GetRootUVsAtlasUVs(Input, Interpolants.HairPrimitiveUV, Interpolants.HairPrimitiveRootUV)
445 Вызывает SetSceneData(Interpolants, Intermediates.SceneData)
447 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS && NUM_MATERIAL_TEXCOORDS_VERTEX
448   Объявляет — float2 TexCoords[NUM_MATERIAL_TEXCOORDS_VERTEX];
449   Вызывает GetTexCoords(Input, TexCoords)
450   Объявляет — UNROLL for (int CoordinateIndex = 0;
451   Операция — CoordinateIndex < min(NUM_MATERIAL_TEXCOORDS_VERTEX, NUM_TEX_COORD_INTERPOLATORS)
451   Фрагмент с неоднозначным синтаксисом — CoordinateIndex++)
453   Вызывает SetUV(Interpolants, CoordinateIndex, TexCoords[CoordinateIndex])
457 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
458   Вызывает SetUV(Interpolants, 0, Interpolants.HairPrimitiveUV)
461 Возвращает Interpolants
```

<a id="sym-920333"></a>

## VertexFactoryGetWorldPosition

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 465 · function

```
float4 VertexFactoryGetWorldPosition(FVertexFactoryInput Input)
```

AST · строки 465–468

```
467 Возвращает 0
```

<a id="sym-920334"></a>

## VertexFactoryGetWorldPositionRaw

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 471 · function

```
float4 VertexFactoryGetWorldPositionRaw(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 471–474

```
473 Возвращает TransformLocalToTranslatedWorld(GetVertexPosition(Input).Position, GetPrimitiveData(Intermediates).LocalToWorld)
```

<a id="sym-920335"></a>

## VertexFactoryGetPreviousWorldPosition

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 477 · function

```
float4 VertexFactoryGetPreviousWorldPosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

AST · строки 477–481

```
479 Объявляет — const float3 VertexPosition = GetVertexPreviousPosition(Input);
480 Возвращает DFTransformLocalToTranslatedWorld(VertexPosition, GetPrimitiveData(Intermediates).PreviousLocalToWorld, ResolvedView.PrevPreViewTranslation)
```

<a id="sym-920336"></a>

## VertexFactoryGetPreviousInstanceSpacePosition

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 484 · function

```
float3 VertexFactoryGetPreviousInstanceSpacePosition(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат GetVertexPreviousPosition с аргументами Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–487

```
486 Возвращает GetVertexPreviousPosition(Input)
```

<a id="sym-920337"></a>

## VertexFactoryGetTranslatedPrimitiveVolumeBounds

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 489 · function

```
float4 VertexFactoryGetTranslatedPrimitiveVolumeBounds(FVertexFactoryInterpolantsVSToPS Interpolants)
```

AST · строки 489–493

```
491 Объявляет — FPrimitiveSceneData PrimitiveData = GetPrimitiveData(GetPrimitiveId(Interpolants));
492 Возвращает float4(DFFastToTranslatedWorld(PrimitiveData.ObjectWorldPosition, ResolvedView.PreViewTranslation), PrimitiveData.ObjectRadius)
```

<a id="sym-920338"></a>

## VertexFactoryGetPrimitiveId

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 495 · function

```
uint VertexFactoryGetPrimitiveId(FVertexFactoryInterpolantsVSToPS Interpolants)
```

Возвращает результат GetPrimitiveId с аргументами Interpolants. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает GetPrimitiveId(Interpolants)
```

<a id="sym-920339"></a>

## VertexFactoryGetWorldNormal

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 500 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input)
```

Возвращает результат float3 с аргументами 0, 0, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–503

```
502 Возвращает float3(0, 0, 1)
```

<a id="sym-920340"></a>

## VertexFactoryGetWorldNormal

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 505 · function

```
float3 VertexFactoryGetWorldNormal(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates)
```

Возвращает результат float3 с аргументами 0,0,1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 505–508

```
507 Возвращает float3(0,0,1)
```

<a id="sym-920341"></a>

## VertexFactoryGetRayTracingTextureCoordinate

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 519 · function

```
float2 VertexFactoryGetRayTracingTextureCoordinate(FVertexFactoryRayTracingInterpolants Interpolants)
```

AST · строки 519–526

```
521 Ветка препроцессора — #if NUM_MATERIAL_TEXCOORDS
522   Возвращает Interpolants.InterpolantsVSToPS.TexCoords[0].xy
523   Ветка препроцессора — #else // #if NUM_MATERIAL_TEXCOORDS
524     Возвращает float2(0, 0)
```

<a id="sym-920342"></a>

## VertexFactoryAssignInterpolants

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 528 · function

```
FVertexFactoryInterpolantsVSToPS VertexFactoryAssignInterpolants(FVertexFactoryRayTracingInterpolants Input)
```

AST · строки 528–531

```
530 Возвращает Input.InterpolantsVSToPS
```

<a id="sym-920343"></a>

## VertexFactoryGetRayTracingInterpolants

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 533 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryGetRayTracingInterpolants(FVertexFactoryInput Input,FVertexFactoryIntermediates Intermediates,FMaterialVertexParameters VertexParameters)
```

AST · строки 533–538

```
535 Объявляет — FVertexFactoryRayTracingInterpolants Interpolants;
536 Записывает в Interpolants.InterpolantsVSToPS значение VertexFactoryGetInterpolantsVSToPS(Input, Intermediates, VertexParameters)
537 Возвращает Interpolants
```

<a id="sym-920344"></a>

## VertexFactoryInterpolate

Shaders/Private/HairStrands/HairCardsVertexFactory.ush, строка 540 · function

```
FVertexFactoryRayTracingInterpolants VertexFactoryInterpolate(FVertexFactoryRayTracingInterpolants a,float aInterp,FVertexFactoryRayTracingInterpolants b,float bInterp)
```

AST с фрагментами · строки 540–588

```
545 Объявляет — FVertexFactoryRayTracingInterpolants O = (FVertexFactoryRayTracingInterpolants)0;
547 Ветка препроцессора — #if VF_USE_PRIMITIVE_SCENE_DATA
548   Записывает в O.InterpolantsVSToPS.InstanceId значение a.InterpolantsVSToPS.InstanceId
549   Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
550     Записывает в O.InterpolantsVSToPS.LightmapDataIndex значение a.InterpolantsVSToPS.LightmapDataIndex
556 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld0.xyz)
557 Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TangentToWorld2)
558 Ветка препроцессора — #if INTERPOLATE_VERTEX_COLOR
559   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.Color)
561 Ветка препроцессора — #if NEEDS_PER_INSTANCE_PARAMS
562   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.PerInstanceParams)
565 Ветка препроцессора — #if NEEDS_LIGHTMAP_COORDINATE
566   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.LightMapCoordinate)
569 Ветка препроцессора — #if NUM_TEX_COORD_INTERPOLATORS
570   Объявляет — UNROLL for (int tc = 0;
571   Операция — tc < (NUM_TEX_COORD_INTERPOLATORS + 1) / 2
571   Фрагмент с неоднозначным синтаксисом — ++tc)
573   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords[tc])
575   Ветка препроцессора — #elif USE_PARTICLE_SUBUVS
576     Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.TexCoords[0])
579 Ветка препроцессора — #if HAIR_CARD_MESH_FACTORY
580   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.HairPrimitiveUV)
581   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.HairPrimitiveRootUV)
582   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.HairPrimitiveLength)
583   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.HairPrimitiveGroupIndex)
584   Вызывает INTERPOLATE_MEMBER(InterpolantsVSToPS.HairPrimitiveMaterial)
587 Возвращает O
```

<a id="sym-920345"></a>

## UpdateValue

Shaders/Private/HairStrands/HairStrandsAABB.usf, строка 24 · function

```
void UpdateValue(inout FHairAABB B,in uint Index,in Buffer<int> InBuffer)
```

AST · строки 24–28

```
26 Объявляет — FHairAABB A = ReadHairAABB(Index, InBuffer);
27 Записывает в B значение UnionHairAABB(A, B)
```

<a id="sym-920346"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsAABB.usf, строка 65 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920347"></a>

## WriteHairAABB

Shaders/Private/HairStrands/HairStrandsAABB.usf, строка 86 · prototype

```
WriteHairAABB(MacroGroupId,Bound,OutMacroGroupAABBBuffer)
```

Вхождение вызова · строки 86–86

```
86 В теле другой функции вызывается WriteHairAABB(MacroGroupId, Bound, OutMacroGroupAABBBuffer). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920348"></a>

## GetCenter

Shaders/Private/HairStrands/HairStrandsAABBCommon.ush, строка 11 · function

```
float3 GetCenter(const FHairAABB In)
```

AST · строки 11–14

```
13 Возвращает (In.Min + In.Max) * 0.5f
```

<a id="sym-920349"></a>

## GetExtents

Shaders/Private/HairStrands/HairStrandsAABBCommon.ush, строка 16 · function

```
float3 GetExtents(const FHairAABB In)
```

AST · строки 16–19

```
18 Возвращает (In.Max - In.Min) * 0.5f
```

<a id="sym-920350"></a>

## InitHairAABB

Shaders/Private/HairStrands/HairStrandsAABBCommon.ush, строка 21 · function

```
FHairAABB InitHairAABB()
```

AST · строки 21–27

```
23 Объявляет — FHairAABB O;
24 Записывает в O.Min значение float3(2147483647, 2147483647, 2147483647)
25 Записывает в O.Max значение float3(-2147483647, -2147483647, -2147483647)
26 Возвращает O
```

<a id="sym-920351"></a>

## Transform

Shaders/Private/HairStrands/HairStrandsAABBCommon.ush, строка 30 · function

```
FHairAABB Transform(const FHairAABB In,float4x4 T)
```

AST · строки 30–59

```
32 Объявляет — float4 P00 = float4(In.Min.x, In.Min.y, In.Min.z, 1);
33 Объявляет — float4 P10 = float4(In.Max.x, In.Min.y, In.Min.z, 1);
34 Объявляет — float4 P20 = float4(In.Max.x, In.Max.y, In.Min.z, 1);
35 Объявляет — float4 P30 = float4(In.Min.x, In.Max.y, In.Min.z, 1);
37 Объявляет — float4 P01 = float4(In.Min.x, In.Min.y, In.Max.z, 1);
38 Объявляет — float4 P11 = float4(In.Max.x, In.Min.y, In.Max.z, 1);
39 Объявляет — float4 P21 = float4(In.Max.x, In.Max.y, In.Max.z, 1);
40 Объявляет — float4 P31 = float4(In.Min.x, In.Max.y, In.Max.z, 1);
42 Записывает в P00 значение mul(P00, T)
42 Обновляет P00 операцией /= с P00.w
43 Записывает в P10 значение mul(P10, T)
43 Обновляет P10 операцией /= с P10.w
44 Записывает в P20 значение mul(P20, T)
44 Обновляет P20 операцией /= с P20.w
45 Записывает в P30 значение mul(P30, T)
45 Обновляет P30 операцией /= с P30.w
47 Записывает в P01 значение mul(P01, T)
47 Обновляет P01 операцией /= с P01.w
48 Записывает в P11 значение mul(P11, T)
48 Обновляет P11 операцией /= с P11.w
49 Записывает в P21 значение mul(P21, T)
49 Обновляет P21 операцией /= с P21.w
50 Записывает в P31 значение mul(P31, T)
50 Обновляет P31 операцией /= с P31.w
52 Объявляет — FHairAABB Out;
53 Записывает в Out.Min значение min(P00.xyz, min(P10.xyz, min(P20.xyz, P30.xyz)))
54 Записывает в Out.Min значение min(P01.xyz, min(P11.xyz, min(P21.xyz, min(P31.xyz, Out.Min))))
56 Записывает в Out.Max значение max(P00.xyz, max(P10.xyz, max(P20.xyz, P30.xyz)))
57 Записывает в Out.Max значение max(P01.xyz, max(P11.xyz, max(P21.xyz, max(P31.xyz, Out.Max))))
58 Возвращает Out
```

<a id="sym-920352"></a>

## ReadHairAABB

Shaders/Private/HairStrands/HairStrandsAABBCommon.ush, строка 61 · function

```
FHairAABB ReadHairAABB(uint Index,RWBuffer<int> InBuffer,float PrecisionScale=HAIR_AABB_PRECISION_SCALE)
```

AST · строки 61–73

```
63 Объявляет — const uint Index6 = Index * 6;
64 Объявляет — FHairAABB O;
65 Записывает в O.Min.x значение InBuffer[Index6 + 0] / PrecisionScale
66 Записывает в O.Min.y значение InBuffer[Index6 + 1] / PrecisionScale
67 Записывает в O.Min.z значение InBuffer[Index6 + 2] / PrecisionScale
69 Записывает в O.Max.x значение InBuffer[Index6 + 3] / PrecisionScale
70 Записывает в O.Max.y значение InBuffer[Index6 + 4] / PrecisionScale
71 Записывает в O.Max.z значение InBuffer[Index6 + 5] / PrecisionScale
72 Возвращает O
```

<a id="sym-920353"></a>

## ReadHairAABB

Shaders/Private/HairStrands/HairStrandsAABBCommon.ush, строка 75 · function

```
FHairAABB ReadHairAABB(uint Index,Buffer<int> InBuffer,float PrecisionScale=HAIR_AABB_PRECISION_SCALE)
```

AST · строки 75–87

```
77 Объявляет — const uint Index6 = Index * 6;
78 Объявляет — FHairAABB O;
79 Записывает в O.Min.x значение InBuffer[Index6 + 0] / PrecisionScale
80 Записывает в O.Min.y значение InBuffer[Index6 + 1] / PrecisionScale
81 Записывает в O.Min.z значение InBuffer[Index6 + 2] / PrecisionScale
83 Записывает в O.Max.x значение InBuffer[Index6 + 3] / PrecisionScale
84 Записывает в O.Max.y значение InBuffer[Index6 + 4] / PrecisionScale
85 Записывает в O.Max.z значение InBuffer[Index6 + 5] / PrecisionScale
86 Возвращает O
```

<a id="sym-920354"></a>

## WriteHairAABB

Shaders/Private/HairStrands/HairStrandsAABBCommon.ush, строка 89 · function

```
void WriteHairAABB(uint Index,FHairAABB In,RWBuffer<int> OutBuffer,float PrecisionScale=HAIR_AABB_PRECISION_SCALE)
```

AST · строки 89–99

```
91 Объявляет — const uint Index6 = Index * 6;
92 Записывает в OutBuffer[Index6 + 0] значение int(In.Min.x * PrecisionScale)
93 Записывает в OutBuffer[Index6 + 1] значение int(In.Min.y * PrecisionScale)
94 Записывает в OutBuffer[Index6 + 2] значение int(In.Min.z * PrecisionScale)
96 Записывает в OutBuffer[Index6 + 3] значение int(In.Max.x * PrecisionScale)
97 Записывает в OutBuffer[Index6 + 4] значение int(In.Max.y * PrecisionScale)
98 Записывает в OutBuffer[Index6 + 5] значение int(In.Max.z * PrecisionScale)
```

<a id="sym-920355"></a>

## UnionHairAABB

Shaders/Private/HairStrands/HairStrandsAABBCommon.ush, строка 101 · function

```
FHairAABB UnionHairAABB(FHairAABB A,FHairAABB B)
```

AST · строки 101–112

```
103 Объявляет — FHairAABB O;
104 Записывает в O.Min.x значение min(A.Min.x, B.Min.x)
105 Записывает в O.Min.y значение min(A.Min.y, B.Min.y)
106 Записывает в O.Min.z значение min(A.Min.z, B.Min.z)
108 Записывает в O.Max.x значение max(A.Max.x, B.Max.x)
109 Записывает в O.Max.y значение max(A.Max.y, B.Max.y)
110 Записывает в O.Max.z значение max(A.Max.z, B.Max.z)
111 Возвращает O
```

<a id="sym-920356"></a>

## InterlockHairAABB

Shaders/Private/HairStrands/HairStrandsAABBCommon.ush, строка 114 · function

```
void InterlockHairAABB(uint Index,FHairAABB In,RWBuffer<int> OutBuffer,float PrecisionScale=HAIR_AABB_PRECISION_SCALE)
```

AST · строки 114–124

```
116 Объявляет — const uint Index6 = Index * 6;
117 Вызывает InterlockedMin(OutBuffer[Index6 + 0], int(In.Min.x * PrecisionScale))
118 Вызывает InterlockedMin(OutBuffer[Index6 + 1], int(In.Min.y * PrecisionScale))
119 Вызывает InterlockedMin(OutBuffer[Index6 + 2], int(In.Min.z * PrecisionScale))
121 Вызывает InterlockedMax(OutBuffer[Index6 + 3], int(In.Max.x * PrecisionScale))
122 Вызывает InterlockedMax(OutBuffer[Index6 + 4], int(In.Max.y * PrecisionScale))
123 Вызывает InterlockedMax(OutBuffer[Index6 + 5], int(In.Max.z * PrecisionScale))
```

<a id="sym-920357"></a>

## InternalGetHairStrandsAttributes

Shaders/Private/HairStrands/HairStrandsAttributeCommon.ush, строка 33 · function

```
uint InternalGetHairStrandsAttributes(uint Index,uint AttributeOffsetInBytes,uint AttributeStrideInBytes,ByteAddressBuffer InAttributeBuffer,uint InIndexToChunkDivAsShift,uint InChunkElementCount,uint InChunkStrideInBytes)
```

AST · строки 33–48

```
36 Объявляет — const uint ChunkIndex = Index >> InIndexToChunkDivAsShift;
37 Обновляет Index операцией -= с ChunkIndex * InChunkElementCount
38 Обновляет AttributeOffsetInBytes операцией += с ChunkIndex * InChunkStrideInBytes
41 Объявляет — const uint Address = AttributeOffsetInBytes + Index * AttributeStrideInBytes;
42 Объявляет — const uint Address_4BytesAligned = Address & (~0x3);
43 Объявляет — const uint Packed = InAttributeBuffer.Load(Address_4BytesAligned);
46 Объявляет — const uint ElementIndex = Address - Address_4BytesAligned;
47 Возвращает Packed >> (8u * ElementIndex)
```

<a id="sym-920358"></a>

## InternalGetHairStrandsAttributes64

Shaders/Private/HairStrands/HairStrandsAttributeCommon.ush, строка 50 · function

```
uint2 InternalGetHairStrandsAttributes64(uint Index,uint AttributeOffsetInBytes,uint AttributeStrideInBytes,ByteAddressBuffer InAttributeBuffer,uint InIndexToChunkDivAsShift,uint InChunkElementCount,uint InChunkStrideInBytes)
```

AST · строки 50–65

```
52 Объявляет — const uint ChunkIndex = Index >> InIndexToChunkDivAsShift;
53 Обновляет Index операцией -= с ChunkIndex * InChunkElementCount
54 Обновляет AttributeOffsetInBytes операцией += с ChunkIndex * InChunkStrideInBytes
57 Объявляет — const uint Address = AttributeOffsetInBytes + Index * AttributeStrideInBytes;
58 Объявляет — const uint Address_4BytesAligned = Address & (~0x3);
61 Объявляет — uint2 OutPacked = 0;
62 Записывает в OutPacked.x значение InAttributeBuffer.Load(Address_4BytesAligned)
63 Записывает в OutPacked.y значение InAttributeBuffer.Load(Address_4BytesAligned + 4u)
64 Возвращает OutPacked
```

<a id="sym-920359"></a>

## InternalGetHairStrandsAttributesPerCurve

Shaders/Private/HairStrands/HairStrandsAttributeCommon.ush, строка 67 · function

```
uint InternalGetHairStrandsAttributesPerCurve(uint HairControlPointId,uint AttributeOffsetInBytes,uint AttributeStrideInBytes,ByteAddressBuffer InAttributeBuffer,ByteAddressBuffer InPointToCurveBuffer,uint InIndexToChunkDivAsShift,uint InChunkElementCount,uint InChunkStrideInBytes)
```

AST · строки 67–71

```
69 Объявляет — const uint CurveIndex = ReadHairPointToCurveIndex(InPointToCurveBuffer, HairControlPointId);
70 Возвращает InternalGetHairStrandsAttributes(CurveIndex, AttributeOffsetInBytes, AttributeStrideInBytes, InAttributeBuffer, InIndexToChunkDivAsShift, InChunkElementCount, InChunkStrideInBytes)
```

<a id="sym-920360"></a>

## InternalGetHairStrandsAttributesPerCurve64

Shaders/Private/HairStrands/HairStrandsAttributeCommon.ush, строка 73 · function

```
uint2 InternalGetHairStrandsAttributesPerCurve64(uint HairControlPointId,uint AttributeOffsetInBytes,uint AttributeStrideInBytes,ByteAddressBuffer InAttributeBuffer,ByteAddressBuffer InPointToCurveBuffer,uint InIndexToChunkDivAsShift,uint InChunkElementCount,uint InChunkStrideInBytes)
```

AST · строки 73–77

```
75 Объявляет — const uint CurveIndex = ReadHairPointToCurveIndex(InPointToCurveBuffer, HairControlPointId);
76 Возвращает InternalGetHairStrandsAttributes64(CurveIndex, AttributeOffsetInBytes, AttributeStrideInBytes, InAttributeBuffer, InIndexToChunkDivAsShift, InChunkElementCount, InChunkStrideInBytes)
```

<a id="sym-920361"></a>

## InternalGetHairStrandsAttributesPerVertex

Shaders/Private/HairStrands/HairStrandsAttributeCommon.ush, строка 79 · function

```
uint InternalGetHairStrandsAttributesPerVertex(uint HairControlPointId,uint AttributeOffsetInBytes,uint AttributeStrideInBytes,ByteAddressBuffer InAttributeBuffer,uint InIndexToChunkDivAsShift,uint InChunkElementCount,uint InChunkStrideInBytes)
```

Возвращает результат InternalGetHairStrandsAttributes с аргументами HairControlPointId, AttributeOffsetInBytes, AttributeStrideInBytes, InAttributeBuffer, InIndexToChunkDivAsShift, InChunkElementCount, InChunkStrideInBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает InternalGetHairStrandsAttributes(HairControlPointId, AttributeOffsetInBytes, AttributeStrideInBytes, InAttributeBuffer, InIndexToChunkDivAsShift, InChunkElementCount, InChunkStrideInBytes)
```

<a id="sym-920362"></a>

## InternalGetHairStrandsCoordU

Shaders/Private/HairStrands/HairStrandsAttributeCommon.ush, строка 84 · function

```
float InternalGetHairStrandsCoordU(ByteAddressBuffer InPositionBuffer,uint InPointIndex,float InRadius,float InRootScale,float InTipScale)
```

AST · строки 84–87

```
86 Возвращает ReadHairControlPoint(InPositionBuffer, InPointIndex, float3(0, 0, 0), InRadius, InRootScale, InTipScale).UCoord
```

<a id="sym-920363"></a>

## InternalGetHairStrandsWorldRadius

Shaders/Private/HairStrands/HairStrandsAttributeCommon.ush, строка 89 · function

```
float InternalGetHairStrandsWorldRadius(ByteAddressBuffer InPositionBuffer,uint InPointIndex,float InRadius,float InRootScale,float InTipScale)
```

AST · строки 89–92

```
91 Возвращает ReadHairControlPoint(InPositionBuffer, InPointIndex, float3(0, 0, 0), InRadius, InRootScale, InTipScale).WorldRadius
```

<a id="sym-920364"></a>

## IsAttributeValid

Shaders/Private/HairStrands/HairStrandsAttributeCommon.ush, строка 94 · function

```
bool IsAttributeValid(uint InOffset)
```

Результат определяет оператор != для левого операнда InOffset и правого операнда HAIR_ATTRIBUTE_INVALID_OFFSET.

AST · строки 94–97

```
96 Возвращает InOffset != HAIR_ATTRIBUTE_INVALID_OFFSET
```

<a id="sym-920365"></a>

## GetHairStrandsUV

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 13 · function

```
float2 GetHairStrandsUV(uint InControlPointId,float2 InSegmentUV)
```

AST · строки 13–22

```
15 Объявляет — const float CoordU0 = InternalGetHairStrandsCoordU(PREFIX(PositionBuffer), InControlPointId, PREFIX(Radius), PREFIX(RootScale), PREFIX(TipScale));
16 Объявляет — const float CoordU1 = InternalGetHairStrandsCoordU(PREFIX(PositionBuffer), InControlPointId+1, PREFIX(Radius), PREFIX(RootScale), PREFIX(TipScale));
18 Объявляет — float2 Out;
19 Записывает в Out.x значение lerp(CoordU0, CoordU1, InSegmentUV.x)
20 Записывает в Out.y значение InSegmentUV.y
21 Возвращает Out
```

<a id="sym-920366"></a>

## GetHairStrandsDimensions

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 23 · function

```
float2 GetHairStrandsDimensions(uint InControlPointId,float InSegmentU)
```

AST · строки 23–36

```
25 Объявляет — const float CurveLength = UnpackHairLength(InternalGetHairStrandsAttributesPerCurve(InControlPointId, HAIR_CURVE_ATTRIBUTE_OFFSET_LENGTH(PREFIX(CurveAttributeOffsets)), HAIR_CURVE_ATTRIBUTE_STRIDE_LENGTH, PREFIX(CurveAttributeBuffer), PREFIX(PointToCurveBuffer), PREFIX(CurveAttributeIndexToChunkDivAsShift), PREFIX(CurveAttributeChunkElementCount), PREFIX(CurveAttributeChunkStrideInBytes)));
27 Объявляет — const float CoordU0 = InternalGetHairStrandsCoordU(PREFIX(PositionBuffer), InControlPointId, PREFIX(Radius), PREFIX(RootScale), PREFIX(TipScale));
28 Объявляет — const float CoordU1 = InternalGetHairStrandsCoordU(PREFIX(PositionBuffer), InControlPointId+1, PREFIX(Radius), PREFIX(RootScale), PREFIX(TipScale));
29 Объявляет — const float CoordU = lerp(CoordU0, CoordU1, InSegmentU);
31 Объявляет — const float Radius0 = InternalGetHairStrandsWorldRadius(PREFIX(PositionBuffer), InControlPointId, PREFIX(Radius), PREFIX(RootScale), PREFIX(TipScale));
32 Объявляет — const float Radius1 = InternalGetHairStrandsWorldRadius(PREFIX(PositionBuffer), InControlPointId+1, PREFIX(Radius), PREFIX(RootScale), PREFIX(TipScale));
33 Объявляет — const float Radius = lerp(Radius0, Radius1, InSegmentU);
35 Возвращает float2(CurveLength * CoordU, Radius)
```

<a id="sym-920367"></a>

## GetHairStrandsRootUV

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 37 · function

```
float2 GetHairStrandsRootUV(uint InControlPointId)
```

AST · строки 37–48

```
39 Объявляет — const uint RootUVOffset = HAIR_CURVE_ATTRIBUTE_OFFSET_ROOTUV(PREFIX(CurveAttributeOffsets));
40 Если (IsAttributeValid(RootUVOffset))
42   Возвращает UnpackHairRootUV(InternalGetHairStrandsAttributesPerCurve(InControlPointId, RootUVOffset, HAIR_CURVE_ATTRIBUTE_STRIDE_ROOTUV, PREFIX(CurveAttributeBuffer), PREFIX(PointToCurveBuffer), PREFIX(CurveAttributeIndexToChunkDivAsShift), PREFIX(CurveAttributeChunkElementCount), PREFIX(CurveAttributeChunkStrideInBytes)))
44 Иначе
46   Возвращает 0
```

<a id="sym-920368"></a>

## GetHairStrandsSeed

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 49 · function

```
float GetHairStrandsSeed(uint InControlPointId)
```

AST · строки 49–52

```
51 Возвращает UnpackHairSeed(InternalGetHairStrandsAttributesPerCurve(InControlPointId, HAIR_CURVE_ATTRIBUTE_OFFSET_SEED(PREFIX(CurveAttributeOffsets)), HAIR_CURVE_ATTRIBUTE_STRIDE_SEED, PREFIX(CurveAttributeBuffer), PREFIX(PointToCurveBuffer), PREFIX(CurveAttributeIndexToChunkDivAsShift), PREFIX(CurveAttributeChunkElementCount), PREFIX(CurveAttributeChunkStrideInBytes)))
```

<a id="sym-920369"></a>

## GetHairStrandsClumpID

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 53 · function

```
uint3 GetHairStrandsClumpID(uint InControlPointId)
```

AST · строки 53–69

```
55 Объявляет — const uint ClumpIdOffset = HAIR_CURVE_ATTRIBUTE_OFFSET_CLUMPID(PREFIX(CurveAttributeOffsets));
56 Объявляет — const uint ClumpId3Offset = HAIR_CURVE_ATTRIBUTE_OFFSET_CLUMPID3(PREFIX(CurveAttributeOffsets));
57 Если (IsAttributeValid(ClumpIdOffset))
59   Возвращает UnpackHairClumpID(InternalGetHairStrandsAttributesPerCurve(InControlPointId, ClumpIdOffset, HAIR_CURVE_ATTRIBUTE_STRIDE_CLUMPID, PREFIX(CurveAttributeBuffer), PREFIX(PointToCurveBuffer), PREFIX(CurveAttributeIndexToChunkDivAsShift), PREFIX(CurveAttributeChunkElementCount), PREFIX(CurveAttributeChunkStrideInBytes)))
61 Иначе
61   Если (IsAttributeValid(ClumpId3Offset))
63     Возвращает UnpackHairClumpID(InternalGetHairStrandsAttributesPerCurve64(InControlPointId, ClumpId3Offset, HAIR_CURVE_ATTRIBUTE_STRIDE_CLUMPID3, PREFIX(CurveAttributeBuffer), PREFIX(PointToCurveBuffer), PREFIX(CurveAttributeIndexToChunkDivAsShift), PREFIX(CurveAttributeChunkElementCount), PREFIX(CurveAttributeChunkStrideInBytes)))
65   Иначе
67     Возвращает 0
```

<a id="sym-920370"></a>

## GetHairStrandsColor

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 70 · function

```
float3 GetHairStrandsColor(uint InControlPointId,float InSegmentU)
```

AST · строки 70–83

```
72 Объявляет — const uint ColorOffset = HAIR_POINT_ATTRIBUTE_OFFSET_COLOR(PREFIX(PointAttributeOffsets));
73 Если (IsAttributeValid(ColorOffset))
75   Объявляет — const float3 Color0 = UnpackHairColor(InternalGetHairStrandsAttributesPerVertex(InControlPointId, ColorOffset, HAIR_POINT_ATTRIBUTE_STRIDE_COLOR, PREFIX(PointAttributeBuffer), PREFIX(PointAttributeIndexToChunkDivAsShift), PREFIX(PointAttributeChunkElementCount), PREFIX(PointAttributeChunkStrideInBytes)));
76   Объявляет — const float3 Color1 = UnpackHairColor(InternalGetHairStrandsAttributesPerVertex(InControlPointId+1, ColorOffset, HAIR_POINT_ATTRIBUTE_STRIDE_COLOR, PREFIX(PointAttributeBuffer), PREFIX(PointAttributeIndexToChunkDivAsShift), PREFIX(PointAttributeChunkElementCount), PREFIX(PointAttributeChunkStrideInBytes)));
77   Возвращает lerp(Color0, Color1, InSegmentU)
79 Иначе
81   Возвращает 0
```

<a id="sym-920371"></a>

## GetHairStrandsRoughness

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 84 · function

```
float GetHairStrandsRoughness(uint InControlPointId,float InSegmentU)
```

AST · строки 84–97

```
86 Объявляет — const uint RoughnessOffset = HAIR_POINT_ATTRIBUTE_OFFSET_ROUGHNESS(PREFIX(PointAttributeOffsets));
87 Если (IsAttributeValid(RoughnessOffset))
89   Объявляет — const float Roughness0 = UnpackHairRoughness(InternalGetHairStrandsAttributesPerVertex(InControlPointId, RoughnessOffset, HAIR_POINT_ATTRIBUTE_STRIDE_ROUGHNESS, PREFIX(PointAttributeBuffer), PREFIX(PointAttributeIndexToChunkDivAsShift), PREFIX(PointAttributeChunkElementCount), PREFIX(PointAttributeChunkStrideInBytes)));
90   Объявляет — const float Roughness1 = UnpackHairRoughness(InternalGetHairStrandsAttributesPerVertex(InControlPointId+1, RoughnessOffset, HAIR_POINT_ATTRIBUTE_STRIDE_ROUGHNESS, PREFIX(PointAttributeBuffer), PREFIX(PointAttributeIndexToChunkDivAsShift), PREFIX(PointAttributeChunkElementCount), PREFIX(PointAttributeChunkStrideInBytes)));
91   Возвращает lerp(Roughness0, Roughness1, InSegmentU)
93 Иначе
95   Возвращает 0
```

<a id="sym-920372"></a>

## GetHairStrandsAO

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 98 · function

```
float GetHairStrandsAO(uint InControlPointId,float InSegmentU)
```

AST · строки 98–111

```
100 Объявляет — const uint AoOffset = HAIR_POINT_ATTRIBUTE_OFFSET_AO(PREFIX(PointAttributeOffsets));
101 Если (IsAttributeValid(AoOffset))
103   Объявляет — const float AO0 = UnpackHairAO(InternalGetHairStrandsAttributesPerVertex(InControlPointId, AoOffset, HAIR_POINT_ATTRIBUTE_STRIDE_AO, PREFIX(PointAttributeBuffer), PREFIX(PointAttributeIndexToChunkDivAsShift), PREFIX(PointAttributeChunkElementCount), PREFIX(PointAttributeChunkStrideInBytes)));
104   Объявляет — const float AO1 = UnpackHairAO(InternalGetHairStrandsAttributesPerVertex(InControlPointId+1, AoOffset, HAIR_POINT_ATTRIBUTE_STRIDE_AO, PREFIX(PointAttributeBuffer), PREFIX(PointAttributeIndexToChunkDivAsShift), PREFIX(PointAttributeChunkElementCount), PREFIX(PointAttributeChunkStrideInBytes)));
105   Возвращает lerp(AO0, AO1, InSegmentU)
107 Иначе
109   Возвращает 1.f
```

<a id="sym-920373"></a>

## GetHairStrandsDepth

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 112 · function

```
float GetHairStrandsDepth()
```

AST · строки 112–115

```
114 Возвращает 0.f
```

<a id="sym-920374"></a>

## GetHairStrandsCoverage

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 116 · function

```
float GetHairStrandsCoverage()
```

AST · строки 116–119

```
118 Возвращает 1
```

<a id="sym-920375"></a>

## GetHairStrandsGroupIndex

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 120 · function

```
float GetHairStrandsGroupIndex()
```

Возвращает результат PREFIX с аргументами GroupIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает PREFIX(GroupIndex)
```

<a id="sym-920376"></a>

## HasHairStrandsRootUV

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 124 · function

```
bool HasHairStrandsRootUV()
```

AST · строки 124–124

```
124 Возвращает IsAttributeValid(HAIR_CURVE_ATTRIBUTE_OFFSET_ROOTUV(PREFIX(CurveAttributeOffsets)))
```

<a id="sym-920377"></a>

## HasHairStrandsClumpId

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 125 · function

```
bool HasHairStrandsClumpId()
```

AST · строки 125–125

```
125 Возвращает IsAttributeValid(HAIR_CURVE_ATTRIBUTE_OFFSET_CLUMPID(PREFIX(CurveAttributeOffsets)))
```

<a id="sym-920378"></a>

## HasHairStrandsClumpId3

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 126 · function

```
bool HasHairStrandsClumpId3()
```

AST · строки 126–126

```
126 Возвращает IsAttributeValid(HAIR_CURVE_ATTRIBUTE_OFFSET_CLUMPID3(PREFIX(CurveAttributeOffsets)))
```

<a id="sym-920379"></a>

## HasHairStrandsColor

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 127 · function

```
bool HasHairStrandsColor()
```

AST · строки 127–127

```
127 Возвращает IsAttributeValid(HAIR_POINT_ATTRIBUTE_OFFSET_COLOR(PREFIX(PointAttributeOffsets)))
```

<a id="sym-920380"></a>

## HasHairStrandsRoughness

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 128 · function

```
bool HasHairStrandsRoughness()
```

AST · строки 128–128

```
128 Возвращает IsAttributeValid(HAIR_POINT_ATTRIBUTE_OFFSET_ROUGHNESS(PREFIX(PointAttributeOffsets)))
```

<a id="sym-920381"></a>

## HasHairStrandsAO

Shaders/Private/HairStrands/HairStrandsAttributeTemplate.ush, строка 129 · function

```
bool HasHairStrandsAO()
```

AST · строки 129–129

```
129 Возвращает IsAttributeValid(HAIR_POINT_ATTRIBUTE_OFFSET_AO(PREFIX(PointAttributeOffsets)))
```

<a id="sym-920382"></a>

## FHairMeshBasis::HAIR_MESH_BASIS_PAD

Shaders/Private/HairStrands/HairStrandsBindingCommon.ush, строка 15 · prototype

```
FHairMeshBasis::HAIR_MESH_BASIS_PAD(float _Pad0;)
```

[Одноимённые определения макроса](macros.md#macro-614)

<a id="sym-920383"></a>

## FHairMeshBasis::HAIR_MESH_BASIS_PAD

Shaders/Private/HairStrands/HairStrandsBindingCommon.ush, строка 17 · prototype

```
FHairMeshBasis::HAIR_MESH_BASIS_PAD(float _Pad1;)
```

[Одноимённые определения макроса](macros.md#macro-614)

<a id="sym-920384"></a>

## FHairMeshBasis::HAIR_MESH_BASIS_PAD

Shaders/Private/HairStrands/HairStrandsBindingCommon.ush, строка 19 · prototype

```
FHairMeshBasis::HAIR_MESH_BASIS_PAD(float _Pad2;)
```

[Одноимённые определения макроса](macros.md#macro-614)

<a id="sym-920385"></a>

## GetVertexPosition

Shaders/Private/HairStrands/HairStrandsBindingCommon.ush, строка 35 · function

```
float3 GetVertexPosition(uint VId,Buffer<float> InPositionBuffer,Buffer<uint> InIndexBuffer,uint InIndexOffset,uint InMaxIndexCount,uint InMaxVertexCount)
```

AST · строки 35–46

```
37 Объявляет — const uint Index = min(InIndexOffset + VId, InMaxIndexCount-1);
38 Объявляет — uint VertexIndex = InIndexBuffer.Load(Index);
39 Записывает в VertexIndex значение min(VertexIndex, InMaxVertexCount-1)
41 Объявляет — float3 P = 0;
42 Записывает в P.x значение InPositionBuffer.Load(VertexIndex*3 + 0)
43 Записывает в P.y значение InPositionBuffer.Load(VertexIndex*3 + 1)
44 Записывает в P.z значение InPositionBuffer.Load(VertexIndex*3 + 2)
45 Возвращает P
```

<a id="sym-920386"></a>

## GetVertexNormal

Shaders/Private/HairStrands/HairStrandsBindingCommon.ush, строка 48 · function

```
float3 GetVertexNormal(uint VId,Buffer<float4> InTangentBuffer,Buffer<uint> InIndexBuffer,uint InIndexOffset,uint InMaxIndexCount,uint InMaxVertexCount,uint InTangentFormat)
```

AST · строки 48–64

```
50 Объявляет — const uint Index = min(InIndexOffset + VId, InMaxIndexCount-1);
51 Объявляет — uint VertexIndex = InIndexBuffer.Load(Index);
52 Записывает в VertexIndex значение min(VertexIndex, InMaxVertexCount-1)
54 Объявляет — float4 TangentZ = 0;
55 Если (InTangentFormat == 1)
57   Записывает в TangentZ значение float4(InTangentBuffer[VertexIndex].xyz,0)
59 Иначе
61   Записывает в TangentZ значение TangentBias(InTangentBuffer[VertexIndex * 2 + 1].xyzw)
63 Возвращает TangentZ.xyz
```

<a id="sym-920387"></a>

## GetHairMeshTriangle

Shaders/Private/HairStrands/HairStrandsBindingCommon.ush, строка 67 · function

```
FHairMeshTriangle GetHairMeshTriangle(uint TriangleIndex,Buffer<float> InPositionBuffer,Buffer<float4> InTangentBuffer,Buffer<uint> InIndexBuffer,uint InIndexOffset,uint InMaxIndexCount,uint InMaxVertexCount,uint InTangentFormat,bool bUseVertexTangent)
```

AST · строки 67–87

```
69 Объявляет — const uint BaseVertexId = TriangleIndex * 3;
70 Объявляет — const uint VId0 = BaseVertexId;
71 Объявляет — const uint VId1 = BaseVertexId + 1;
72 Объявляет — const uint VId2 = BaseVertexId + 2;
74 Объявляет — FHairMeshTriangle Out = (FHairMeshTriangle)0;
75 Записывает в Out.P0 значение GetVertexPosition(VId0, InPositionBuffer, InIndexBuffer, InIndexOffset, InMaxIndexCount, InMaxVertexCount)
76 Записывает в Out.P1 значение GetVertexPosition(VId1, InPositionBuffer, InIndexBuffer, InIndexOffset, InMaxIndexCount, InMaxVertexCount)
77 Записывает в Out.P2 значение GetVertexPosition(VId2, InPositionBuffer, InIndexBuffer, InIndexOffset, InMaxIndexCount, InMaxVertexCount)
79 Если (bUseVertexTangent)
81   Записывает в Out.N0 значение GetVertexNormal(VId0, InTangentBuffer, InIndexBuffer, InIndexOffset, InMaxIndexCount, InMaxVertexCount, InTangentFormat)
82   Записывает в Out.N1 значение GetVertexNormal(VId1, InTangentBuffer, InIndexBuffer, InIndexOffset, InMaxIndexCount, InMaxVertexCount, InTangentFormat)
83   Записывает в Out.N2 значение GetVertexNormal(VId2, InTangentBuffer, InIndexBuffer, InIndexOffset, InMaxIndexCount, InMaxVertexCount, InTangentFormat)
86 Возвращает Out
```

<a id="sym-920388"></a>

## GetHairMeshTriangle

Shaders/Private/HairStrands/HairStrandsBindingCommon.ush, строка 90 · function

```
FHairMeshTriangle GetHairMeshTriangle(uint TriangleIndex,Buffer<float4> InPositionBuffer)
```

AST · строки 90–103

```
92 Объявляет — FHairMeshTriangle Out;
93 Объявляет — const float4 V0 = InPositionBuffer[TriangleIndex * 3 + 0];
94 Объявляет — const float4 V1 = InPositionBuffer[TriangleIndex * 3 + 1];
95 Объявляет — const float4 V2 = InPositionBuffer[TriangleIndex * 3 + 2];
96 Записывает в Out.P0 значение V0.xyz
97 Записывает в Out.P1 значение V1.xyz
98 Записывает в Out.P2 значение V2.xyz
99 Записывает в Out.N0 значение UnpackVertexNormal(V0.w)
100 Записывает в Out.N1 значение UnpackVertexNormal(V1.w)
101 Записывает в Out.N2 значение UnpackVertexNormal(V2.w)
102 Возвращает Out
```

<a id="sym-920389"></a>

## GetHairMeshBasis

Shaders/Private/HairStrands/HairStrandsBindingCommon.ush, строка 106 · function

```
FHairMeshBasis GetHairMeshBasis(uint TriangleIndex,Buffer<float4> InPositionBuffer,float3 B)
```

AST · строки 106–138

```
111 Объявляет — FHairMeshBasis Out;
113 Объявляет — const float4 V0 = InPositionBuffer[TriangleIndex * 3 + 0];
114 Объявляет — const float4 V1 = InPositionBuffer[TriangleIndex * 3 + 1];
115 Объявляет — const float4 V2 = InPositionBuffer[TriangleIndex * 3 + 2];
117 Объявляет — const float3 N0 = UnpackVertexNormal(V0.w);
118 Объявляет — const float3 N1 = UnpackVertexNormal(V1.w);
119 Объявляет — const float3 N2 = UnpackVertexNormal(V2.w);
121 Объявляет — const float3 E0 = (V1 - V0).xyz;
122 Объявляет — const float3 E1 = (V2 - V0).xyz;
125 Записывает в Out.BaseO значение (V0 * B.x + V1 * B.y + V2 * B.z).xyz
126 Записывает в Out.BaseN значение normalize(N0 * B.x + N1 * B.y + N2 * B.z)
127 Записывает в Out.BaseT значение normalize(cross(Out.BaseN, E1))
128 Записывает в Out.BaseB значение normalize(cross(Out.BaseT, Out.BaseN))
130 Объявляет — const bool bUseFaceNormal = false;
131 Если (bUseFaceNormal)
133   Записывает в Out.BaseN значение normalize(cross(E1, E0))
134   Записывает в Out.BaseT значение normalize(E0)
135   Записывает в Out.BaseB значение normalize(cross(Out.BaseT, Out.BaseN))
137 Возвращает Out
```

<a id="sym-920390"></a>

## ToTriangle

Shaders/Private/HairStrands/HairStrandsBindingCommon.ush, строка 140 · function

```
float3 ToTriangle(const float3 P,const FHairMeshBasis T)
```

AST · строки 140–149

```
142 Объявляет — const float3 LocalP = P - T.BaseO;
144 Объявляет — float3 Out;
145 Записывает в Out.x значение dot(LocalP, T.BaseT)
146 Записывает в Out.y значение dot(LocalP, T.BaseB)
147 Записывает в Out.z значение dot(LocalP, T.BaseN)
148 Возвращает Out
```

<a id="sym-920391"></a>

## ToWorld

Shaders/Private/HairStrands/HairStrandsBindingCommon.ush, строка 151 · function

```
float3 ToWorld(const float3 P,const FHairMeshBasis T)
```

AST · строки 151–157

```
153 Объявляет — const float3 Rotation = P.x * T.BaseT + P.y * T.BaseB + P.z * T.BaseN;
154 Объявляет — const float3 Translation = T.BaseO;
155 Возвращает Rotation + Translation
```

<a id="sym-920392"></a>

## VectorToWorld

Shaders/Private/HairStrands/HairStrandsBindingCommon.ush, строка 159 · function

```
float3 VectorToWorld(const float3 P,const FHairMeshBasis T)
```

AST · строки 159–163

```
161 Объявляет — const float3 Rotation = P.x * T.BaseT + P.y * T.BaseB + P.z * T.BaseN;
162 Возвращает Rotation
```

<a id="sym-920393"></a>

## VectorToTriangle

Shaders/Private/HairStrands/HairStrandsBindingCommon.ush, строка 165 · function

```
float3 VectorToTriangle(const float3 P,const FHairMeshBasis T)
```

AST · строки 165–172

```
167 Объявляет — float3 Out;
168 Записывает в Out.x значение dot(P, T.BaseT)
169 Записывает в Out.y значение dot(P, T.BaseB)
170 Записывает в Out.z значение dot(P, T.BaseN)
171 Возвращает Out
```

<a id="sym-920394"></a>

## TransformPoint

Shaders/Private/HairStrands/HairStrandsBindingCommon.ush, строка 174 · function

```
float3 TransformPoint(float3 P,const FHairMeshBasis RestBasis,const FHairMeshBasis DeformedBasis)
```

AST · строки 174–178

```
176 Объявляет — float3 LocalP = ToTriangle(P, RestBasis);
177 Возвращает ToWorld(LocalP, DeformedBasis)
```

<a id="sym-920395"></a>

## ApplyRBF

Shaders/Private/HairStrands/HairStrandsBindingCommon.ush, строка 181 · function

```
float3 ApplyRBF(float3 RestControlPoint,int InMaxSampleCount,StructuredBuffer<float4> InRestSamplePositionsBuffer,StructuredBuffer<float4> InMeshSampleWeightsBuffer,StructuredBuffer<float4> InDeformedSamplePositionsBuffer,uint RBFLocalSpace)
```

AST · строки 181–208

```
189 Объявляет — const bool bEnableLocalSpace = (InMaxSampleCount > 0) && (RBFLocalSpace == 1);
190 Объявляет — const float4 RestSampleOffset = bEnableLocalSpace ? InRestSamplePositionsBuffer[0] : float4(0,0,0,0);
191 Объявляет — const float4 DeformedSampleOffset = bEnableLocalSpace ? InDeformedSamplePositionsBuffer[0] : float4(0,0,0,0);
193 Объявляет — float3 ControlPoint = RestControlPoint-RestSampleOffset.xyz;
195 Цикл — for (int i = 0; i < InMaxSampleCount; ++i)
197   Объявляет — const float3 PositionDelta = RestControlPoint - InRestSamplePositionsBuffer[i].xyz;
198   Объявляет — const float FunctionValue = sqrt(dot(PositionDelta, PositionDelta) + 1);
199   Обновляет ControlPoint операцией += с FunctionValue * InMeshSampleWeightsBuffer[i].xyz
201 Обновляет ControlPoint операцией += с InMeshSampleWeightsBuffer[InMaxSampleCount].xyz
202 Обновляет ControlPoint операцией += с InMeshSampleWeightsBuffer[InMaxSampleCount + 1].xyz * (RestControlPoint.x-RestSampleOffset.x)
203 Обновляет ControlPoint операцией += с InMeshSampleWeightsBuffer[InMaxSampleCount + 2].xyz * (RestControlPoint.y-RestSampleOffset.y)
204 Обновляет ControlPoint операцией += с InMeshSampleWeightsBuffer[InMaxSampleCount + 3].xyz * (RestControlPoint.z-RestSampleOffset.z)
206 Обновляет ControlPoint операцией += с DeformedSampleOffset.xyz
207 Возвращает ControlPoint
```

<a id="sym-920396"></a>

## GetHairStrandsVertexFetchIndex

Shaders/Private/HairStrands/HairStrandsClusterCommon.ush, строка 22 · function

```
uint GetHairStrandsVertexFetchIndex(uint2 InDispatchThreadId,uint InGroupSize,uint InGroupCountX)
```

AST · строки 22–25

```
24 Возвращает InDispatchThreadId.x + InDispatchThreadId.y * InGroupSize * InGroupCountX
```

<a id="sym-920397"></a>

## GetHairStrandsVertexFetchIndex_Culled

Shaders/Private/HairStrands/HairStrandsClusterCommon.ush, строка 28 · function

```
uint GetHairStrandsVertexFetchIndex_Culled(uint2 InDispatchThreadId,uint InGroupSize)
```

AST · строки 28–31

```
30 Возвращает InDispatchThreadId.x + InDispatchThreadId.y * InGroupSize * INDIRECT_GROUP_COUNT_X
```

<a id="sym-920398"></a>

## UnpackHairClusterInfo

Shaders/Private/HairStrands/HairStrandsClusterCommon.ush, строка 69 · function

```
FHairClusterInfo UnpackHairClusterInfo(FPackedHairClusterInfo In,float4 InParameters)
```

AST · строки 69–101

```
71 Объявляет — const float4 Screen0 = UnpackRGBA8(In.ScreenSizeX123);
72 Объявляет — const float4 Screen1 = UnpackRGBA8(In.ScreenSize4567);
74 Объявляет — const float4 Radius0 = UnpackRGBA8(In.RadiusScaleX123);
75 Объявляет — const float4 Radius1 = UnpackRGBA8(In.RadiusScale4567);
78 Объявляет — FHairClusterInfo Out;
79 Записывает в Out.LOD0_ScreenSize значение 1.f
80 Записывает в Out.LOD1_ScreenSize значение Screen0.y * InParameters.x + InParameters.y
81 Записывает в Out.LOD2_ScreenSize значение Screen0.z * InParameters.x + InParameters.y
82 Записывает в Out.LOD3_ScreenSize значение Screen0.w * InParameters.x + InParameters.y
83 Записывает в Out.LOD4_ScreenSize значение Screen1.x * InParameters.x + InParameters.y
84 Записывает в Out.LOD5_ScreenSize значение Screen1.y * InParameters.x + InParameters.y
85 Записывает в Out.LOD6_ScreenSize значение Screen1.z * InParameters.x + InParameters.y
86 Записывает в Out.LOD7_ScreenSize значение Screen1.w * InParameters.x + InParameters.y
88 Записывает в Out.LOD0_RadiusScale значение 1.f
89 Записывает в Out.LOD1_RadiusScale значение Radius0.y * InParameters.z + InParameters.w
90 Записывает в Out.LOD2_RadiusScale значение Radius0.z * InParameters.z + InParameters.w
91 Записывает в Out.LOD3_RadiusScale значение Radius0.w * InParameters.z + InParameters.w
92 Записывает в Out.LOD4_RadiusScale значение Radius1.x * InParameters.z + InParameters.w
93 Записывает в Out.LOD5_RadiusScale значение Radius1.y * InParameters.z + InParameters.w
94 Записывает в Out.LOD6_RadiusScale значение Radius1.z * InParameters.z + InParameters.w
95 Записывает в Out.LOD7_RadiusScale значение Radius1.w * InParameters.z + InParameters.w
97 Записывает в Out.LODCount значение In.ScreenSizeX123 & 0xFFu
98 Записывает в Out.LOD_bIsVisible значение In.RadiusScaleX123 & 0xFFu
100 Возвращает Out
```

<a id="sym-920399"></a>

## IsLODVisible

Shaders/Private/HairStrands/HairStrandsClusterCommon.ush, строка 125 · function

```
bool IsLODVisible(FHairClusterInfo InInfo,float LOD)
```

AST · строки 125–129

```
127 Объявляет — const uint iLOD = clamp(floor(LOD), 0, InInfo.LODCount - 1);
128 Возвращает InInfo.LOD_bIsVisible & (1u << iLOD)
```

<a id="sym-920400"></a>

## GetLOD

Shaders/Private/HairStrands/HairStrandsClusterCommon.ush, строка 132 · function

```
float GetLOD(FHairClusterInfo InInfo,float InScreenSize,float InLODBias)
```

AST · строки 132–173

```
134 Объявляет — float OutLOD = 0;
136 Если (InScreenSize < InInfo.LOD0_ScreenSize && InInfo.LODCount > 1)
138   Объявляет — float ScreenSize[MAX_HAIR_LOD] = { InInfo.LOD0_ScreenSize, InInfo.LOD1_ScreenSize, InInfo.LOD2_ScreenSize, InInfo.LOD3_ScreenSize, InInfo.LOD4_ScreenSize, InInfo.LOD5_ScreenSize, InInfo.LOD6_ScreenSize, InInfo.LOD7_ScreenSize };
150   Цикл — for (uint LODIt = 1; LODIt < InInfo.LODCount; ++LODIt)
152     Если (InScreenSize >= ScreenSize[LODIt])
154       Объявляет — uint PrevLODIt = LODIt - 1;
156       Объявляет — const float S_Delta = abs(ScreenSize[PrevLODIt] - ScreenSize[LODIt]);
157       Объявляет — const float S = S_Delta > 0 ? saturate(abs(InScreenSize - ScreenSize[LODIt]) / S_Delta) : 0;
158       Записывает в OutLOD значение PrevLODIt + (1-S)
159       Выходит из ближайшего цикла или switch — break;
161     Иначе
161       Если (LODIt == InInfo.LODCount - 1)
163         Записывает в OutLOD значение LODIt
168 Если (InLODBias != 0)
170   Записывает в OutLOD значение clamp(OutLOD + InLODBias, 0, InInfo.LODCount - 1)
172 Возвращает OutLOD
```

<a id="sym-920401"></a>

## GetHairClusterLOD

Shaders/Private/HairStrands/HairStrandsClusterCommon.ush, строка 176 · function

```
FHairClusterLOD GetHairClusterLOD(FPackedHairClusterInfo InPacked,float4 InClusterInfoParameters,float LOD)
```

AST · строки 176–203

```
181 Объявляет — const FHairClusterInfo InInfo = UnpackHairClusterInfo(InPacked, InClusterInfoParameters);
183 Объявляет — float RadiusScale[MAX_HAIR_LOD] = { InInfo.LOD0_RadiusScale, InInfo.LOD1_RadiusScale, InInfo.LOD2_RadiusScale, InInfo.LOD3_RadiusScale, InInfo.LOD4_RadiusScale, InInfo.LOD5_RadiusScale, InInfo.LOD6_RadiusScale, InInfo.LOD7_RadiusScale };
195 Объявляет — const uint iLOD = clamp(floor(LOD), 0, InInfo.LODCount-1);
196 Объявляет — const float S = LOD - iLOD;
198 Объявляет — FHairClusterLOD Out;
199 Записывает в Out.RadiusScale значение lerp(RadiusScale[iLOD], RadiusScale[uint(min(iLOD + 1, InInfo.LODCount - 1))], S)
200 Записывает в Out.LOD значение LOD
201 Записывает в Out.LODCount значение InInfo.LODCount
202 Возвращает Out
```

<a id="sym-920402"></a>

## ComputeBoundsScreenSize

Shaders/Private/HairStrands/HairStrandsClusterCommon.ush, строка 207 · function

```
float ComputeBoundsScreenSize(float3 InSphereOrigin,float InSphereRadius,float3 InViewOrigin,float4x4 InProjMatrix)
```

AST · строки 207–219

```
209 Объявляет — const float Dist = distance(InSphereOrigin, InViewOrigin);
212 Объявляет — const float ScreenMultiple = max(0.5f * InProjMatrix[0].x, 0.5f * InProjMatrix[1].y);
215 Объявляет — const float ScreenRadius = ScreenMultiple * InSphereRadius / max(1.0f, Dist);
218 Возвращает ScreenRadius * 2.0f
```

<a id="sym-920403"></a>

## UnpackPointLOD

Shaders/Private/HairStrands/HairStrandsClusterCommon.ush, строка 224 · function

```
uint UnpackPointLOD(uint InPacked,uint InIndex)
```

AST · строки 224–227

```
226 Возвращает (InPacked >> (InIndex * HAIR_POINT_LOD_BIT_COUNT)) & 0xF
```

<a id="sym-920404"></a>

## GetHairControlPointMinLOD

Shaders/Private/HairStrands/HairStrandsClusterCommon.ush, строка 229 · function

```
uint GetHairControlPointMinLOD(uint InPointIndex,Buffer<uint> InPointLODBuffer)
```

AST · строки 229–236

```
231 Объявляет — const uint BlockIt = InPointIndex >> HAIR_POINT_LOD_COUNT_PER_UINT_DIV_AS_SHIFT;
232 Объявляет — const uint LocalPointIt = InPointIndex - BlockIt * HAIR_POINT_LOD_COUNT_PER_UINT;
233 Объявляет — const uint Packed = InPointLODBuffer[BlockIt];
234 Объявляет — const uint MinLOD = UnpackPointLOD(Packed, LocalPointIt);
235 Возвращает MinLOD
```

<a id="sym-920405"></a>

## IsHairControlPointActive

Shaders/Private/HairStrands/HairStrandsClusterCommon.ush, строка 238 · function

```
bool IsHairControlPointActive(uint InMinLOD,float InLODIndex)
```

AST · строки 238–241

```
240 Возвращает uint(floor(InLODIndex)) <= InMinLOD
```

<a id="sym-920406"></a>

## IsHairControlPointActive

Shaders/Private/HairStrands/HairStrandsClusterCommon.ush, строка 243 · function

```
bool IsHairControlPointActive(uint InPointIndex,Buffer<uint> InPointLODBuffer,float InLODIndex)
```

AST · строки 243–247

```
245 Объявляет — const uint MinLOD = GetHairControlPointMinLOD(InPointIndex, InPointLODBuffer);
246 Возвращает IsHairControlPointActive(MinLOD, InLODIndex)
```

<a id="sym-920407"></a>

## ComputeDispatchGroupCount2D

Shaders/Private/HairStrands/HairStrandsClusterCulling.usf, строка 28 · function

```
uint3 ComputeDispatchGroupCount2D(uint GroupCount)
```

AST · строки 28–34

```
30 Объявляет — const uint DispatchCountX = int(floor(sqrt(float(GroupCount))));
31 Объявляет — const uint DispatchCountY = DispatchCountX + DivideAndRoundUp(GroupCount - DispatchCountX * DispatchCountX, DispatchCountX);
33 Возвращает uint3(DispatchCountX, DispatchCountY, 1)
```

<a id="sym-920408"></a>

## GetGlobalCurveIndex

Shaders/Private/HairStrands/HairStrandsClusterCulling.usf, строка 91 · function

```
uint GetGlobalCurveIndex(uint ThreadIndex,uint2 GroupIndex)
```

AST · строки 91–99

```
93 Объявляет — const uint LinearGroupIndex = GroupIndex.x + GroupIndex.y * DispatchCountX;
94 Ветка препроцессора — #if PERMUTATION_POINT_PER_CURVE == 64
95   Возвращает LinearGroupIndex
96   Ветка препроцессора — #else
97     Возвращает ThreadIndex + LinearGroupIndex * CURVE_PER_GROUP
```

<a id="sym-920409"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsClusterCulling.usf, строка 160 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920410"></a>

## InterlockedAdd

Shaders/Private/HairStrands/HairStrandsClusterCulling.usf, строка 209 · prototype

```
InterlockedAdd(OutPointCounter[ClusterGroupIndex],AllocationCount,AllocationOffset)
```

Вхождение вызова · строки 209–209

```
209 В теле другой функции вызывается InterlockedAdd(OutPointCounter[ClusterGroupIndex], AllocationCount, AllocationOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920411"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsClusterCulling.usf, строка 211 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920412"></a>

## WriteHairCurve

Shaders/Private/HairStrands/HairStrandsClusterCulling.usf, строка 230 · prototype

```
WriteHairCurve(OutCulledCurveBuffer,GlobalCurveIndex,CulledCurve)
```

Вхождение вызова · строки 230–230

```
230 В теле другой функции вызывается WriteHairCurve(OutCulledCurveBuffer, GlobalCurveIndex, CulledCurve). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920413"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsClusterCulling.usf, строка 281 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920414"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsClusterCulling.usf, строка 321 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920415"></a>

## InterlockedAdd

Shaders/Private/HairStrands/HairStrandsClusterCulling.usf, строка 328 · prototype

```
InterlockedAdd(OutPointCounter[ClusterGroupIndex],AllocationCount,AllocationOffset)
```

Вхождение вызова · строки 328–328

```
328 В теле другой функции вызывается InterlockedAdd(OutPointCounter[ClusterGroupIndex], AllocationCount, AllocationOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920416"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsClusterCulling.usf, строка 330 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920417"></a>

## WriteHairCurve

Shaders/Private/HairStrands/HairStrandsClusterCulling.usf, строка 352 · prototype

```
WriteHairCurve(OutCulledCurveBuffer,CurveIndex,CulledCurve)
```

Вхождение вызова · строки 352–352

```
352 В теле другой функции вызывается WriteHairCurve(OutCulledCurveBuffer, CurveIndex, CulledCurve). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920418"></a>

## WriteHairAABB

Shaders/Private/HairStrands/HairStrandsClusterCulling.usf, строка 435 · prototype

```
WriteHairAABB(InstanceRegisteredIndex,Bound,OutGroupAABBBuffer)
```

Вхождение вызова · строки 435–435

```
435 В теле другой функции вызывается WriteHairAABB(InstanceRegisteredIndex, Bound, OutGroupAABBBuffer). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920419"></a>

## FromLinearAbsorption

Shaders/Private/HairStrands/HairStrandsCommon.ush, строка 18 · function

```
float3 FromLinearAbsorption(float3 In)
```

Возвращает результат sqrt с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает sqrt(In)
```

<a id="sym-920420"></a>

## ToLinearAbsorption

Shaders/Private/HairStrands/HairStrandsCommon.ush, строка 19 · function

```
float3 ToLinearAbsorption(float3 In)
```

AST · строки 19–19

```
19 Возвращает In*In
```

<a id="sym-920421"></a>

## SampleHairLUT

Shaders/Private/HairStrands/HairStrandsCommon.ush, строка 21 · function

```
FHairAverageScattering SampleHairLUT(Texture3D<float4> LUTTexture,SamplerState LUTSampler,float3 InAbsorption,float Roughness,float SinViewAngle)
```

AST · строки 21–32

```
23 Объявляет — const float3 RemappedAbsorption = FromLinearAbsorption(InAbsorption);
24 Объявляет — const float2 LUTValue_R = LUTTexture.SampleLevel(LUTSampler, float3(saturate(abs(SinViewAngle)), saturate(Roughness), saturate(RemappedAbsorption.x)), 0).xy;
25 Объявляет — const float2 LUTValue_G = LUTTexture.SampleLevel(LUTSampler, float3(saturate(abs(SinViewAngle)), saturate(Roughness), saturate(RemappedAbsorption.y)), 0).xy;
26 Объявляет — const float2 LUTValue_B = LUTTexture.SampleLevel(LUTSampler, float3(saturate(abs(SinViewAngle)), saturate(Roughness), saturate(RemappedAbsorption.z)), 0).xy;
28 Объявляет — FHairAverageScattering Output;
29 Записывает в Output.A_front значение float3(LUTValue_R.x, LUTValue_G.x, LUTValue_B.x)
30 Записывает в Output.A_back значение float3(LUTValue_R.y, LUTValue_G.y, LUTValue_B.y)
31 Возвращает Output
```

<a id="sym-920422"></a>

## SampleHairEnergyLUT

Shaders/Private/HairStrands/HairStrandsCommon.ush, строка 34 · function

```
FHairAverageEnergy SampleHairEnergyLUT(Texture3D<float4> LUTTexture,SamplerState LUTSampler,float3 InAbsorption,float Roughness,float SinViewAngle)
```

AST · строки 34–46

```
36 Объявляет — const float3 RemappedAbsorption = FromLinearAbsorption(InAbsorption);
37 Объявляет — const float3 LUTValue_R = LUTTexture.SampleLevel(LUTSampler, float3(saturate(abs(SinViewAngle)), saturate(Roughness), saturate(RemappedAbsorption.x)), 0).xyz;
38 Объявляет — const float3 LUTValue_G = LUTTexture.SampleLevel(LUTSampler, float3(saturate(abs(SinViewAngle)), saturate(Roughness), saturate(RemappedAbsorption.y)), 0).xyz;
39 Объявляет — const float3 LUTValue_B = LUTTexture.SampleLevel(LUTSampler, float3(saturate(abs(SinViewAngle)), saturate(Roughness), saturate(RemappedAbsorption.z)), 0).xyz;
41 Объявляет — FHairAverageEnergy Output;
42 Записывает в Output.A_R значение float3(LUTValue_R.x, LUTValue_G.x, LUTValue_B.x)
43 Записывает в Output.A_TT значение float3(LUTValue_R.y, LUTValue_G.y, LUTValue_B.y)
44 Записывает в Output.A_TRT значение float3(LUTValue_R.z, LUTValue_G.z, LUTValue_B.z)
45 Возвращает Output
```

<a id="sym-920423"></a>

## FastResolvePS

Shaders/Private/HairStrands/HairStrandsComposition.usf, строка 14 · function

```
void FastResolvePS(in FScreenVertexOutput Input)
```

AST · строки 14–21

```
16 Объявляет — const uint2 PixelCoord = floor(Input.Position.xy);
17 Объявляет — const bool bNeedFastResolve = ResolveMaskTexture.Load(uint3(PixelCoord, 0)) > 0;
19 Если (!bNeedFastResolve)
20   Операция — discard
```

<a id="sym-920424"></a>

## EvaluateVolumetric

Shaders/Private/HairStrands/HairStrandsComposition.usf, строка 32 · function

```
float4 EvaluateVolumetric(float3 WorldPosition,float SceneDepth)
```

AST · строки 32–69

```
34 Объявляет — const float3 CameraRelative_WorldPosition = WorldPosition - DFHackToFloat(PrimaryView.WorldCameraOrigin);
35 Объявляет — float4 HeightFogging = CalculateHeightFog(CameraRelative_WorldPosition);
36 Объявляет — float4 Fogging = HeightFogging;
38 Если (FogStruct.ApplyVolumetricFog > 0)
40   Объявляет — const uint EyeIndex = 0;
41   Объявляет — float3 VolumeUV = ComputeVolumeUV_DEPRECATED(WorldPosition, DFHackToFloat(PrimaryView.WorldToClip));
42   Записывает в Fogging значение CombineVolumetricFog(HeightFogging, VolumeUV, EyeIndex, SceneDepth)
45 Если (View.SkyAtmosphereApplyCameraAerialPerspectiveVolume > 0.0f)
47   Объявляет — float4 NDCPosition = mul(float4(WorldPosition.xyz, 1), DFHackToFloat(PrimaryView.WorldToClip));
50   Записывает в Fogging значение GetAerialPerspectiveLuminanceTransmittanceWithFogOver( View.RealTimeReflectionCapture, View.SkyAtmosphereCameraAerialPerspectiveVolumeSizeAndInvSize, NDCPosition, CameraRelative_WorldPosition * CM_TO_SKY_UNIT, View.CameraAerialPerspectiveVolume, View.CameraAerialPerspectiveVolumeSampler, View.SkyAtmosphereCameraAerialPerspectiveVolumeDepthResolutionInv, View.SkyAtmosphereCameraAerialPerspectiveVolumeDepthResolution, View.SkyAtmosphereAerialPerspectiveStartDepthKm, View.SkyAtmosphereCameraAerialPerspectiveVolumeDepthSliceLengthKm, View.SkyAtmosphereCameraAerialPerspectiveVolumeDepthSliceLengthKmInv, View.OneOverPreExposure, Fogging)
66 Обновляет Fogging.rgb операцией *= с View.PreExposure
68 Возвращает Fogging
```

<a id="sym-920425"></a>

## WriteHair

Shaders/Private/HairStrands/HairStrandsComposition.usf, строка 467 · prototype

```
WriteHair(SubstratePixelHeader,SubstrateAddressing,HairBSDF,bWriteHairData,TopLayerData,RWSubstrateMaterialContainer,RWMaterialTextureArray)
```

Вхождение вызова · строки 467–474

```
467 В теле другой функции вызывается WriteHair( SubstratePixelHeader, SubstrateAddressing, HairBSDF, bWriteHairData, TopLayerData, RWSubstrateMaterialContainer, RWMaterialTextureArray). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920426"></a>

## WriteGBuffer

Shaders/Private/HairStrands/HairStrandsComposition.usf, строка 489 · prototype

```
WriteGBuffer(Samples_Tangent,Samples_Specular,Samples_BaseColor,Samples_Roughness,Samples_LightChannelMask,Samples_Backlit,Samples_Depth,OutGBufferA,OutGBufferB,OutGBufferC,OutGBufferD,OutGBufferE,OutDepth)
```

Вхождение вызова · строки 489–502

```
489 В теле другой функции вызывается WriteGBuffer( Samples_Tangent, Samples_Specular, Samples_BaseColor, Samples_Roughness, Samples_LightChannelMask, Samples_Backlit, Samples_Depth, OutGBufferA, OutGBufferB, OutGBufferC, OutGBufferD, OutGBufferE, OutDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920427"></a>

## GetGPUSceneBoundColor

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 15 · function

```
float4 GetGPUSceneBoundColor()
```

AST · строки 15–15

```
15 Возвращает ColorDarkGreen
```

<a id="sym-920428"></a>

## GetInstanceGroupScreenBoundColor

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 16 · function

```
float4 GetInstanceGroupScreenBoundColor()
```

AST · строки 16–16

```
16 Возвращает ColorGreen
```

<a id="sym-920429"></a>

## GetGPUAABBInstanceGroupBoundColor

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 18 · function

```
float4 GetGPUAABBInstanceGroupBoundColor()
```

AST · строки 18–18

```
18 Возвращает ColorDarkOrange
```

<a id="sym-920430"></a>

## GetGPUAABBMacroGroupBoundColor

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 19 · function

```
float4 GetGPUAABBMacroGroupBoundColor()
```

AST · строки 19–19

```
19 Возвращает ColorRed
```

<a id="sym-920431"></a>

## GetGPUAABBMacroGroupBoundVoxelAlignedColor

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 20 · function

```
float4 GetGPUAABBMacroGroupBoundVoxelAlignedColor()
```

AST · строки 20–20

```
20 Возвращает ColorLightRed
```

<a id="sym-920432"></a>

## PrintNumberAlignedRight

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 23 · function

```
void PrintNumberAlignedRight(inout FShaderPrintContext Context,float Value,FFontColor InColor)
```

AST · строки 23–39

```
25 Если (Value >= 100.f)
27   Вызывает Print(Context, Value, InColor, 5, 1)
29 Иначе
29   Если (Value >= 10.f)
31     Вызывает Print(Context, TEXT(" "), InColor)
32     Вызывает Print(Context, Value, InColor, 4, 1)
34   Иначе
36     Вызывает Print(Context, TEXT("  "), InColor)
37     Вызывает Print(Context, Value, InColor, 3, 1)
```

<a id="sym-920433"></a>

## PrintLargeNumber

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 42 · function

```
void PrintLargeNumber(inout FShaderPrintContext Context,uint Value,FFontColor InColor)
```

AST · строки 42–70

```
44 Если (Value > 1000000000)
46   Объявляет — const float fValue = Value / 1000000000.f;
48   Вызывает PrintNumberAlignedRight(Context, fValue, InColor)
49   Вызывает Print(Context, TEXT("B"), InColor)
51 Иначе
51   Если (Value > 1000000)
53     Объявляет — const float fValue = Value / 1000000.f;
55     Вызывает PrintNumberAlignedRight(Context, fValue, InColor)
56     Вызывает Print(Context, TEXT("M"), InColor)
58   Иначе
58     Если (Value > 1000)
60       Объявляет — const float fValue = Value / 1000.f;
62       Вызывает PrintNumberAlignedRight(Context, fValue, InColor)
63       Вызывает Print(Context, TEXT("k"), InColor)
65     Иначе
67       Вызывает Print(Context, TEXT("   "), InColor)
68       Вызывает Print(Context, Value, InColor, 3)
```

<a id="sym-920434"></a>

## PrintPercentage

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 72 · function

```
void PrintPercentage(inout FShaderPrintContext Context,float Value,FFontColor InColor)
```

AST · строки 72–90

```
74 Объявляет — const uint iValue = ceil(clamp(Value * 100.f, 0.f, 100.f));
75 Если (iValue < 10)
77   Вызывает Print(Context, TEXT("  "), InColor)
78   Вызывает Print(Context, iValue, InColor, 1)
80 Иначе
80   Если (iValue < 100)
82     Вызывает Print(Context, TEXT(" "), InColor)
83     Вызывает Print(Context, iValue, InColor, 2)
85   Иначе
87     Вызывает Print(Context, iValue, InColor, 3)
89 Вызывает Print(Context, TEXT("% "), InColor)
```

<a id="sym-920435"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 280 · prototype

```
Newline(CtxWidget)
```

Вхождение вызова · строки 280–280

```
280 В теле другой функции вызывается Newline(CtxWidget). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920436"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 281 · prototype

```
Newline(CtxWidget)
```

Вхождение вызова · строки 281–281

```
281 В теле другой функции вызывается Newline(CtxWidget). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920437"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 282 · prototype

```
Newline(CtxWidget)
```

Вхождение вызова · строки 282–282

```
282 В теле другой функции вызывается Newline(CtxWidget). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920438"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 283 · prototype

```
Newline(CtxWidget)
```

Вхождение вызова · строки 283–283

```
283 В теле другой функции вызывается Newline(CtxWidget). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920439"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 284 · prototype

```
Newline(CtxWidget)
```

Вхождение вызова · строки 284–284

```
284 В теле другой функции вызывается Newline(CtxWidget). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920440"></a>

## Move

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 393 · function

```
void Move(inout FShaderPrintContext Ctx,uint2 InPos)
```

AST · строки 393–401

```
395 Если (Ctx.bIsActive)
397   Объявляет — float2 fPos = float2(InPos) / float2(Ctx.Config.Resolution);
398   Записывает в Ctx.StartPos значение fPos
399   Записывает в Ctx.Pos значение fPos
```

<a id="sym-920441"></a>

## ToScreenUV

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 403 · function

```
float2 ToScreenUV(float3 TWSPos)
```

AST · строки 403–408

```
405 Объявляет — const float4 NDC = mul(float4(TWSPos.xyz, 1), View.TranslatedWorldToClip);
406 Объявляет — const float2 ScreenUv = (NDC.xy / NDC.ww) * float2(0.5f, -0.5f) + 0.5f;
407 Возвращает ScreenUv
```

<a id="sym-920442"></a>

## GetScreenMinMax

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 410 · function

```
float4 GetScreenMinMax(float3 WP0,float3 WP1,float3 WP2)
```

AST · строки 410–428

```
412 Объявляет — const float3 PreViewTranslation = DFDemote(MakeDFVector3(View.PreViewTranslationHigh, View.PreViewTranslationLow));
413 Объявляет — const float3 TWSP0 = WP0 + PreViewTranslation;
414 Объявляет — const float3 TWSP1 = WP1 + PreViewTranslation;
415 Объявляет — const float3 TWSP2 = WP2 + PreViewTranslation;
417 Объявляет — const float2 UV0 = ToScreenUV(TWSP0);
418 Объявляет — const float2 UV1 = ToScreenUV(TWSP1);
419 Объявляет — const float2 UV2 = ToScreenUV(TWSP2);
421 Объявляет — float2 MinUV;
422 Объявляет — float2 MaxUV;
423 Записывает в MinUV.x значение min3(UV0.x, UV1.x, UV2.x)
424 Записывает в MinUV.y значение min3(UV0.y, UV1.y, UV2.y)
425 Записывает в MaxUV.x значение max3(UV0.x, UV1.x, UV2.x)
426 Записывает в MaxUV.y значение max3(UV0.y, UV1.y, UV2.y)
427 Возвращает float4(MinUV, MaxUV)
```

<a id="sym-920443"></a>

## IsInRect

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 430 · function

```
bool IsInRect(float4 MinMaxUV,float2 UV)
```

AST · строки 430–433

```
432 Возвращает all(UV >= MinMaxUV.xy) && all(UV <= MinMaxUV.zw)
```

<a id="sym-920444"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 465 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 465–465

```
465 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920445"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 474 · prototype

```
PrintBool(Ctx,bRest)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920446"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 474 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 474–474

```
474 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920447"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 475 · prototype

```
PrintBool(Ctx,bDeform)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920448"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 475 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 475–475

```
475 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920449"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 476 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 476–476

```
476 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920450"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 478 · prototype

```
PrintBool(Ctx,bTriangle)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920451"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 478 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 478–478

```
478 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920452"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 479 · prototype

```
PrintBool(Ctx,bNormal)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920453"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 479 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 479–479

```
479 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920454"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 480 · prototype

```
PrintBool(Ctx,bRoot)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920455"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 480 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 480–480

```
480 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920456"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 481 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 481–481

```
481 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920457"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 486 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 486–486

```
486 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920458"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 487 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 487–487

```
487 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920459"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 488 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 488–488

```
488 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920460"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 490 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 490–490

```
490 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920461"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 491 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 491–491

```
491 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920462"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 492 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 492–492

```
492 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920463"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 493 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 493–493

```
493 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920464"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 519 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 519–519

```
519 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920465"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 528 · prototype

```
PrintBool(Ctx,bRest)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920466"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 528 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 528–528

```
528 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920467"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 529 · prototype

```
PrintBool(Ctx,bDeform)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920468"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 529 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 529–529

```
529 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920469"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 530 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 530–530

```
530 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920470"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 532 · prototype

```
PrintBool(Ctx,bTriangle)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920471"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 532 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 532–532

```
532 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920472"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 533 · prototype

```
PrintBool(Ctx,bNormal)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920473"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 533 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 533–533

```
533 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920474"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 534 · prototype

```
PrintBool(Ctx,bRoot)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920475"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 534 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 534–534

```
534 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920476"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 535 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 535–535

```
535 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920477"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 539 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 539–539

```
539 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920478"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 540 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 540–540

```
540 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920479"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 541 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 541–541

```
541 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920480"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 543 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 543–543

```
543 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920481"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 544 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 544–544

```
544 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920482"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 545 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 545–545

```
545 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920483"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 546 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 546–546

```
546 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920484"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 568 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 568–568

```
568 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920485"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 574 · prototype

```
PrintBool(Ctx,bRest)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920486"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 575 · prototype

```
PrintBool(Ctx,bDeform)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920487"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 576 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 576–576

```
576 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920488"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 580 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 580–580

```
580 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920489"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 581 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 581–581

```
581 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920490"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 582 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 582–582

```
582 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920491"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 601 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 601–601

```
601 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920492"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 603 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 603–603

```
603 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920493"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 604 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 604–604

```
604 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920494"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 605 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 605–605

```
605 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920495"></a>

## AddCrossWS

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 613 · prototype

```
AddCrossWS(PositionOffset,NormalScale,ColorCyan)
```

Вхождение вызова · строки 613–613

```
613 В теле другой функции вызывается AddCrossWS(PositionOffset, NormalScale, ColorCyan). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920496"></a>

## AddCrossWS

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 619 · prototype

```
AddCrossWS(PositionOffset,NormalScale,ColorMagenta)
```

Вхождение вызова · строки 619–619

```
619 В теле другой функции вызывается AddCrossWS(PositionOffset, NormalScale, ColorMagenta). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920497"></a>

## AddLineWS

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 682 · prototype

```
AddLineWS(WP0,WP1,ColorYellow)
```

Вхождение вызова · строки 682–682

```
682 В теле другой функции вызывается AddLineWS(WP0, WP1, ColorYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920498"></a>

## AddLineWS

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 683 · prototype

```
AddLineWS(WP1,WP2,ColorYellow)
```

Вхождение вызова · строки 683–683

```
683 В теле другой функции вызывается AddLineWS(WP1, WP2, ColorYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920499"></a>

## AddLineWS

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 684 · prototype

```
AddLineWS(WP2,WP0,ColorYellow)
```

Вхождение вызова · строки 684–684

```
684 В теле другой функции вызывается AddLineWS(WP2, WP0, ColorYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920500"></a>

## AddLineWS

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 713 · prototype

```
AddLineWS(WP0,WP1,ColorWhite)
```

Вхождение вызова · строки 713–713

```
713 В теле другой функции вызывается AddLineWS(WP0, WP1, ColorWhite). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920501"></a>

## AddLineWS

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 714 · prototype

```
AddLineWS(WP1,WP2,ColorWhite)
```

Вхождение вызова · строки 714–714

```
714 В теле другой функции вызывается AddLineWS(WP1, WP2, ColorWhite). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920502"></a>

## AddLineWS

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 715 · prototype

```
AddLineWS(WP2,WP0,ColorWhite)
```

Вхождение вызова · строки 715–715

```
715 В теле другой функции вызывается AddLineWS(WP2, WP0, ColorWhite). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920503"></a>

## GetOccupancyColor

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 775 · function

```
FFontColor GetOccupancyColor(float In)
```

AST · строки 775–779

```
777 Объявляет — float3 Color = lerp(float3(0, 1, 0), float3(1, 0, 0), saturate(In));
778 Возвращает InitFontColor(Color)
```

<a id="sym-920504"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 832 · prototype

```
Print(Context,PPLLMeanListElementCountPerPixel,FontEmerald)
```

Вхождение вызова · строки 832–832

```
832 В теле другой функции вызывается Print(Context, PPLLMeanListElementCountPerPixel, FontEmerald). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920505"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 833 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 833–833

```
833 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920506"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 837 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 837–837

```
837 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920507"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 840 · prototype

```
Print(Context,PPLLListElementcount,FontSilver)
```

Вхождение вызова · строки 840–840

```
840 В теле другой функции вызывается Print(Context, PPLLListElementcount, FontSilver). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920508"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 841 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 841–841

```
841 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920509"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 844 · prototype

```
Print(Context,PPLLMaxTotalListElementCount * PPLLNodeSizeInMb,FontSilver)
```

Вхождение вызова · строки 844–844

```
844 В теле другой функции вызывается Print(Context, PPLLMaxTotalListElementCount * PPLLNodeSizeInMb, FontSilver). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920510"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 845 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 845–845

```
845 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920511"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 848 · prototype

```
Print(Context,PPLLMaxTotalListElementCount,FontOrange)
```

Вхождение вызова · строки 848–848

```
848 В теле другой функции вызывается Print(Context, PPLLMaxTotalListElementCount, FontOrange). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920512"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 849 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 849–849

```
849 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920513"></a>

## IsInsideRect

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 873 · function

```
bool IsInsideRect(float4 Rect,float2 PixelPos,inout float2 LocalUV)
```

AST · строки 873–879

```
875 Записывает в LocalUV значение (PixelPos - Rect.xy) / Rect.zw
877 Возвращает PixelPos.x > Rect.x && PixelPos.x < Rect.x + Rect.z && PixelPos.y > Rect.y && PixelPos.y < Rect.y + Rect.w
```

<a id="sym-920514"></a>

## IsOnBorder

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 881 · function

```
bool IsOnBorder(float2 LocalUV,float4 Rect)
```

AST · строки 881–889

```
883 Объявляет — float2 PixelPos = LocalUV * Rect.zw;
884 Объявляет — float BorderThickness = 1;
886 Возвращает PixelPos.x < BorderThickness || PixelPos.x > Rect.z - 1 - BorderThickness || PixelPos.y < BorderThickness || PixelPos.y > Rect.w - 1 - BorderThickness
```

<a id="sym-920515"></a>

## AddBorder

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 891 · function

```
float3 AddBorder(float2 LocalUV,float4 Rect)
```

AST · строки 891–895

```
893 Объявляет — const bool bIsOnBorder = IsOnBorder(LocalUV, Rect);
894 Возвращает bIsOnBorder ? float3(1,1,0) : float3(0,0,0)
```

<a id="sym-920516"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1007 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1007–1007

```
1007 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920517"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1008 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1008–1008

```
1008 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920518"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1009 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1009–1009

```
1009 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920519"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1010 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1010–1010

```
1010 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920520"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1011 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1011–1011

```
1011 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920521"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1012 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1012–1012

```
1012 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920522"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1013 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1013–1013

```
1013 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920523"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1015 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1015–1015

```
1015 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920524"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1016 · prototype

```
PrintBool(Context,bVoxelizationEnabled)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920525"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1016 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1016–1016

```
1016 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920526"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1017 · prototype

```
PrintBool(Context,bViewRectOptimizeEnabled)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920527"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1017 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1017–1017

```
1017 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920528"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1018 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1018–1018

```
1018 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920529"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1020 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1020–1020

```
1020 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920530"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1021 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1021–1021

```
1021 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920531"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1022 · prototype

```
Print(Context,AllocatedSlotCount,FontColor)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920532"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1022 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1022–1022

```
1022 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920533"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1023 · prototype

```
PrintBool(Context,true)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920534"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1023 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1023–1023

```
1023 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920535"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1024 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1024–1024

```
1024 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920536"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1026 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1026–1026

```
1026 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920537"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1027 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1027–1027

```
1027 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920538"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1028 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1028–1028

```
1028 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920539"></a>

## GetOccupancyColor

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1130 · function

```
FFontColor GetOccupancyColor(float In)
```

AST · строки 1130–1134

```
1132 Объявляет — float3 Color = lerp(float3(0, 1, 0), float3(1, 0, 0), saturate(In));
1133 Возвращает InitFontColor(Color)
```

<a id="sym-920540"></a>

## DrawInstanceAABB

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1136 · function

```
void DrawInstanceAABB(uint PrimitiveId)
```

AST · строки 1136–1158

```
1140 Объявляет — uint InstanceID = ~0;
1141 Объявляет — const uint TotalInstanceCount = min(8192u, uint(GetSceneData().MaxAllocatedInstanceId));
1142 Цикл — for (uint LocalInstanceID = 0; LocalInstanceID < TotalInstanceCount; ++LocalInstanceID)
1144   Объявляет — FInstanceSceneData InstanceData = GetInstanceSceneData(LocalInstanceID);
1145   Если (InstanceData.PrimitiveId == PrimitiveId)
1147     Записывает в InstanceID значение LocalInstanceID
1148     Выходит из ближайшего цикла или switch — break;
1152 Если (InstanceID != ~0)
1154   Объявляет — FInstanceSceneData InstanceData = GetInstanceSceneData(InstanceID);
1155   Вызывает AddOBBWS(InstanceData.LocalBoundsCenter - InstanceData.LocalBoundsExtent, InstanceData.LocalBoundsCenter + InstanceData.LocalBoundsExtent, GetGPUSceneBoundColor(), DFHackToFloat(InstanceData.LocalToWorld))
1156   Вызывает AddReferentialWS(DFHackToFloat(InstanceData.LocalToWorld), 50.f)
```

<a id="sym-920541"></a>

## LoadInstanceData

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1168 · function

```
FData LoadInstanceData(uint InIndex)
```

AST · строки 1168–1181

```
1170 Объявляет — const uint Index8 = InIndex*8;
1171 Объявляет — FData Out;
1172 Записывает в Out.InstanceID значение HairInstanceDataBuffer[Index8+0]
1173 Записывает в Out.RegisteredIndex значение HairInstanceDataBuffer[Index8+1]
1174 Записывает в Out.GeometryType значение HairInstanceDataBuffer[Index8+2]
1176 Записывает в Out.InstanceScreenSphereBound.x значение asfloat(HairInstanceDataBuffer[Index8+4])
1177 Записывает в Out.InstanceScreenSphereBound.y значение asfloat(HairInstanceDataBuffer[Index8+5])
1178 Записывает в Out.InstanceScreenSphereBound.z значение asfloat(HairInstanceDataBuffer[Index8+6])
1179 Записывает в Out.InstanceScreenSphereBound.w значение asfloat(HairInstanceDataBuffer[Index8+7])
1180 Возвращает Out
```

<a id="sym-920542"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1199 · prototype

```
Newline(CtxL)
```

Вхождение вызова · строки 1199–1199

```
1199 В теле другой функции вызывается Newline(CtxL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920543"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1200 · prototype

```
Newline(CtxL)
```

Вхождение вызова · строки 1200–1200

```
1200 В теле другой функции вызывается Newline(CtxL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920544"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1201 · prototype

```
Newline(CtxL)
```

Вхождение вызова · строки 1201–1201

```
1201 В теле другой функции вызывается Newline(CtxL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920545"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1202 · prototype

```
Newline(CtxL)
```

Вхождение вызова · строки 1202–1202

```
1202 В теле другой функции вызывается Newline(CtxL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920546"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1203 · prototype

```
Newline(CtxL)
```

Вхождение вызова · строки 1203–1203

```
1203 В теле другой функции вызывается Newline(CtxL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920547"></a>

## PrintLargeNumber

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1267 · prototype

```
PrintLargeNumber(Context,UsedSampleCount,FontCyan)
```

Вхождение вызова · строки 1267–1267

```
1267 В теле другой функции вызывается PrintLargeNumber(Context, UsedSampleCount, FontCyan). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920548"></a>

## PrintLargeNumber

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1269 · prototype

```
PrintLargeNumber(Context,AllocatedSampleCount,FontCyan)
```

Вхождение вызова · строки 1269–1269

```
1269 В теле другой функции вызывается PrintLargeNumber(Context, AllocatedSampleCount, FontCyan). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920549"></a>

## PrintPercentage

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1273 · prototype

```
PrintPercentage(Context,AllocationPercentage,GetOccupancyColor (AllocationPercentage))
```

Вхождение вызова · строки 1273–1273

```
1273 В теле другой функции вызывается PrintPercentage(Context, AllocationPercentage, GetOccupancyColor(AllocationPercentage)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920550"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1275 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1275–1275

```
1275 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920551"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1285 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1285–1285

```
1285 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920552"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1288 · prototype

```
Print(Context,HairMacroGroupCount,FontYellow)
```

Вхождение вызова · строки 1288–1288

```
1288 В теле другой функции вызывается Print(Context, HairMacroGroupCount, FontYellow). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920553"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1289 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1289–1289

```
1289 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920554"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1317 · prototype

```
Print(Context,PixelCoord,FontTurquoise)
```

Вхождение вызова · строки 1317–1317

```
1317 В теле другой функции вызывается Print(Context, PixelCoord, FontTurquoise). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920555"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1318 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1318–1318

```
1318 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920556"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1323 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1323–1323

```
1323 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920557"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1328 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1328–1328

```
1328 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920558"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1332 · prototype

```
Print(Context,ViewHairCount)
```

Вхождение вызова · строки 1332–1332

```
1332 В теле другой функции вызывается Print(Context, ViewHairCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920559"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1333 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1333–1333

```
1333 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920560"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1337 · prototype

```
Print(Context,ViewHairCountUint)
```

Вхождение вызова · строки 1337–1337

```
1337 В теле другой функции вызывается Print(Context, ViewHairCountUint). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920561"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1338 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1338–1338

```
1338 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920562"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1342 · prototype

```
Print(Context,HairPixelCoverage,FontOrange)
```

Вхождение вызова · строки 1342–1342

```
1342 В теле другой функции вызывается Print(Context, HairPixelCoverage, FontOrange). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920563"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1343 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1343–1343

```
1343 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920564"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1347 · prototype

```
Print(Context,Total8BitCoverage)
```

Вхождение вызова · строки 1347–1347

```
1347 В теле другой функции вызывается Print(Context, Total8BitCoverage). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920565"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1348 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1348–1348

```
1348 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920566"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1364 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1364–1364

```
1364 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920567"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1365 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1365–1365

```
1365 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920568"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1371 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1371–1371

```
1371 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920569"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1373 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1373–1373

```
1373 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920570"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1374 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1374–1374

```
1374 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920571"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1375 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1375–1375

```
1375 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920572"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1376 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1376–1376

```
1376 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920573"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1378 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1378–1378

```
1378 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920574"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1379 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1379–1379

```
1379 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920575"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1380 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1380–1380

```
1380 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920576"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1381 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1381–1381

```
1381 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920577"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1383 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1383–1383

```
1383 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920578"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1384 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1384–1384

```
1384 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920579"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1385 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1385–1385

```
1385 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920580"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1386 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1386–1386

```
1386 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920581"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1389 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1389–1389

```
1389 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920582"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1390 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1390–1390

```
1390 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920583"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1391 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1391–1391

```
1391 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920584"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1392 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1392–1392

```
1392 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920585"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1394 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1394–1394

```
1394 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920586"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1395 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1395–1395

```
1395 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920587"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1397 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1397–1397

```
1397 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920588"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1408 · prototype

```
Print(Context2,SampleIt,FontWhite)
```

Вхождение вызова · строки 1408–1408

```
1408 В теле другой функции вызывается Print(Context2, SampleIt, FontWhite). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920589"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1408 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1408–1408

```
1408 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920590"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1411 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1411–1411

```
1411 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920591"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1412 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1412–1412

```
1412 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920592"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1413 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1413–1413

```
1413 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920593"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1414 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1414–1414

```
1414 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920594"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1416 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1416–1416

```
1416 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920595"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1417 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1417–1417

```
1417 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920596"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1418 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1418–1418

```
1418 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920597"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1419 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1419–1419

```
1419 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920598"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1421 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1421–1421

```
1421 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920599"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1422 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1422–1422

```
1422 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920600"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1423 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1423–1423

```
1423 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920601"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1424 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1424–1424

```
1424 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920602"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1438 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1438–1438

```
1438 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920603"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1442 · prototype

```
Newline(Context2)
```

Употребления имени в той же области · [строка 1957](symbols-0921.md#sym-920633) · [строка 241](symbols-0921.md#sym-920777) · [строка 1096](symbols-0921.md#sym-920888) · [строка 1144](symbols-0921.md#sym-920890)

Комментарий исходника

```
Print(Context2,(Sample.LightChannelMask & 0x1) ? 1u : 0u);				Newline(Context2);
Print(Context2,(Sample.LightChannelMask & 0x2) ? 1u : 0u);				Newline(Context2);
Print(Context2,(Sample.LightChannelMask & 0x4) ? 1u : 0u);				Newline(Context2);
```

<a id="sym-920604"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1443 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1443–1443

```
1443 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920605"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1444 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1444–1444

```
1444 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920606"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1446 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1446–1446

```
1446 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920607"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1447 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1447–1447

```
1447 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920608"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1449 · prototype

```
Newline(Context2)
```

Вхождение вызова · строки 1449–1449

```
1449 В теле другой функции вызывается Newline(Context2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920609"></a>

## ReadInstanceInfo

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1523 · function

```
FInstanceInfo ReadInstanceInfo(uint Index)
```

AST · строки 1523–1604

```
1525 Объявляет — const uint Index20 = Index * 20u;
1527 Объявляет — uint4 Data0 = 0;
1528 Записывает в Data0.x значение Infos[Index20 + 0]
1529 Записывает в Data0.y значение Infos[Index20 + 1]
1530 Записывает в Data0.z значение Infos[Index20 + 2]
1531 Записывает в Data0.w значение Infos[Index20 + 3]
1533 Объявляет — uint4 Data1 = 0;
1534 Записывает в Data1.x значение Infos[Index20 + 4]
1535 Записывает в Data1.y значение Infos[Index20 + 5]
1536 Записывает в Data1.z значение Infos[Index20 + 6]
1537 Записывает в Data1.w значение Infos[Index20 + 7]
1539 Объявляет — uint4 Data2 = 0;
1540 Записывает в Data2.x значение Infos[Index20 + 8]
1541 Записывает в Data2.y значение Infos[Index20 + 9]
1542 Записывает в Data2.z значение Infos[Index20 + 10]
1543 Записывает в Data2.w значение Infos[Index20 + 11]
1545 Объявляет — uint4 Data3 = 0;
1546 Записывает в Data3.x значение Infos[Index20 + 12]
1547 Записывает в Data3.y значение Infos[Index20 + 13]
1548 Записывает в Data3.z значение Infos[Index20 + 14]
1549 Записывает в Data3.w значение Infos[Index20 + 15]
1551 Объявляет — uint4 Data4 = 0;
1552 Записывает в Data4.x значение Infos[Index20 + 16]
1553 Записывает в Data4.y значение Infos[Index20 + 17]
1554 Записывает в Data4.z значение Infos[Index20 + 18]
1555 Записывает в Data4.w значение Infos[Index20 + 19]
1557 Объявляет — FInstanceInfo Out = (FInstanceInfo)0;
1558 Записывает в Out.GroupIndex значение (Data0.x >> 0) & 0xFF
1559 Записывает в Out.GroupCount значение (Data0.x >> 8) & 0xFF
1560 Записывает в Out.LODCount значение (Data0.x >> 16) & 0xFF
1561 Записывает в Out.GeometryType значение (Data0.x >> 24) & 0x7
1562 Записывает в Out.BindingType значение (Data0.x >> 27) & 0x7
1563 Записывает в Out.bHasSim значение (Data0.x >> 30) & 0x1
1564 Записывает в Out.bHasRBF значение (Data0.x >> 31) & 0x1
1566 Записывает в Out.LOD значение f16tof32((Data0.y >> 0) & 0xFFFF)
1567 Записывает в Out.ClipValue значение f16tof32((Data0.y >> 16) & 0xFFFF)
1569 Записывает в Out.StrandsCount значение Data0.z
1570 Записывает в Out.VertexCount значение Data0.w
1573 Записывает в Out.UniqueSection значение Data1.x
1574 Записывает в Out.UniqueTriangle значение Data1.y
1575 Записывает в Out.RootCount значение Data1.z
1576 Записывает в Out.ControlPointCount значение Data1.w
1578 Записывает в Out.bIsVisibleInPrimaryView значение Data2.x & 0x1
1579 Записывает в Out.bIsVisibleInShadowView значение Data2.x & 0x2
1580 Записывает в Out.Voxel значение Data2.x & 0x4
1581 Записывает в Out.CacheSim значение Data2.x & 0x8
1582 Записывает в Out.CacheRen значение Data2.x & 0x10
1583 Записывает в Out.Flags значение (Data2.x>>8) & 0xFF
1584 Записывает в Out.ScreenSize значение f16tof32((Data2.x>>16) & 0xFFFF)
1585 Записывает в Out.ActivePointCount значение Data2.y
1586 Записывает в Out.ActiveCurveCount значение Data2.z
1587 Записывает в Out.Attributes значение Data2.w
1588 Записывает в Out.bAutoLOD значение (Data3.w >> 16u) & 0x1
1589 Записывает в Out.bCurveRemapping значение (Data3.w >> 17u) & 0x1
1590 Записывает в Out.bPointRemapping значение (Data3.w >> 18u) & 0x1
1592 Записывает в Out.Radius значение f16tof32(Data3.x & 0xFFFF)
1593 Записывает в Out.Density значение f16tof32(Data3.x >> 16u)
1594 Записывает в Out.RootScale значение f16tof32(Data3.y & 0xFFFF)
1595 Записывает в Out.TipScale значение f16tof32(Data3.y >> 16u)
1596 Записывает в Out.Length значение f16tof32(Data3.z & 0xFFFF)
1597 Записывает в Out.LengthScale значение f16tof32(Data3.z >> 16u)
1598 Записывает в Out.CoverageScale значение f16tof32(Data3.w & 0xFFFF)
1600 Записывает в Out.bHasLODSwitched значение Data4.x & 0x1
1601 Записывает в Out.bHasRTGeom значение Data4.x & 0x2
1603 Возвращает Out
```

<a id="sym-920610"></a>

## HasAttribute

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1606 · function

```
bool HasAttribute(FInstanceInfo In,uint InAttributeIt)
```

AST · строки 1606–1609

```
1608 Возвращает (In.Attributes & (1u<< InAttributeIt)) != 0
```

<a id="sym-920611"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1640 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1640–1640

```
1640 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920612"></a>

## PrintLargeNumber

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1643 · prototype

```
PrintLargeNumber(Context,TotalStrandsCount,FontOrange)
```

Вхождение вызова · строки 1643–1643

```
1643 В теле другой функции вызывается PrintLargeNumber(Context,TotalStrandsCount, FontOrange). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920613"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1644 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1644–1644

```
1644 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920614"></a>

## PrintLargeNumber

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1647 · prototype

```
PrintLargeNumber(Context,TotalVertexCount,FontSilver)
```

Вхождение вызова · строки 1647–1647

```
1647 В теле другой функции вызывается PrintLargeNumber(Context,TotalVertexCount, FontSilver). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920615"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1648 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1648–1648

```
1648 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920616"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1650 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1650–1650

```
1650 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920617"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1658 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1658–1658

```
1658 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920618"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1665 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1665–1665

```
1665 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920619"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1669 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1669–1669

```
1669 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920620"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1671 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1671–1671

```
1671 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920621"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1677 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1677–1677

```
1677 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920622"></a>

## PrintPercentage

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1744 · prototype

```
PrintPercentage(Context,CurveRatio,InitFontColor (ColorMapTurbo (CurveRatio)))
```

Вхождение вызова · строки 1744–1744

```
1744 В теле другой функции вызывается PrintPercentage(Context, CurveRatio, InitFontColor(ColorMapTurbo(CurveRatio))). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920623"></a>

## PrintPercentage

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1752 · prototype

```
PrintPercentage(Context,VertexRatio,InitFontColor (ColorMapTurbo (VertexRatio)))
```

Вхождение вызова · строки 1752–1752

```
1752 В теле другой функции вызывается PrintPercentage(Context, VertexRatio, InitFontColor(ColorMapTurbo(VertexRatio))). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920624"></a>

## PrintInstanceNames

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1782 · prototype

```
PrintInstanceNames(Context,InstanceIndex,FontWhite)
```

Комментарий исходника

```
Name
```

<a id="sym-920625"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1784 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1784–1784

```
1784 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920626"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1786 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1786–1786

```
1786 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920627"></a>

## PrintAttributeNames

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1805 · prototype

```
PrintAttributeNames(Context,AttributeIt,FontWhite)
```

Вхождение вызова · строки 1805–1805

```
1805 В теле другой функции вызывается PrintAttributeNames(Context, AttributeIt, FontWhite). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920628"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1808 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1808–1808

```
1808 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920629"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1840 · prototype

```
PrintBool(Context,HasAttribute (Info,AttributeIt))
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920630"></a>

## PrintInstanceNames

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1852 · prototype

```
PrintInstanceNames(Context,StrandInstanceIndex,FontWhite)
```

Вхождение вызова · строки 1852–1852

```
1852 В теле другой функции вызывается PrintInstanceNames(Context, StrandInstanceIndex, FontWhite). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920631"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1854 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 1854–1854

```
1854 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920632"></a>

## AddTangentPlot

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1890 · function

```
FTangentDesc AddTangentPlot(uint2 PixelCoord,float2 UV)
```

AST · строки 1890–1944

```
1892 Объявляет — FTangentDesc Out = (FTangentDesc)0;
1895 Объявляет — const float HairDeviceZ = HairStrands.HairOnlyDepthTexture.Load(uint3(PixelCoord,0)).x;
1896 Если (HairDeviceZ > 0)
1899   Объявляет — float3 Closest_Tangent = 0;
1900   Объявляет — float Closest_Depth = 0;
1902   Объявляет — uint Total8BitCoverage = 0;
1903   Объявляет — const FNodeDesc NodeDesc = DecodeNodeDesc(HairStrands.HairSampleOffset.Load(uint3(PixelCoord, 0)));
1904   Цикл — for (uint SampleIt0 = 0; SampleIt0 < NodeDesc.Count; SampleIt0++)
1906     Объявляет — const uint LocalOffset = NodeDesc.Offset + SampleIt0;
1907     Объявляет — const FPackedHairSample NodeData = HairStrands.HairSampleData[LocalOffset];
1908     Объявляет — const FHairSample Sample = UnpackHairSample(NodeData);
1910     Если (Sample.Depth > Closest_Depth)
1912       Записывает в Closest_Depth значение Sample.Depth
1913       Записывает в Closest_Tangent значение Sample.Tangent
1918   Если (NodeDesc.Count > 0)
1920     Объявляет — const float SceneDepth = ConvertFromDeviceZ(Closest_Depth);
1921     Объявляет — const float3 WorldPosition = ReconstructTranslatedWorldPositionFromDepth(UV, SceneDepth);
1922     Вызывает AddLineTWS(WorldPosition, WorldPosition + Closest_Tangent, ColorRed, ColorYellow)
1923     Записывает в Out.Type значение 1
1924     Записывает в Out.Tangent значение Closest_Tangent
1929 Если (Out.Type == 0)
1931   Объявляет — FScreenSpaceData ScreenSpaceData = GetScreenSpaceData(UV);
1932   Объявляет — const float SceneDepth = CalcSceneDepth(UV);
1933   Объявляет — const float3 WorldPosition = ReconstructTranslatedWorldPositionFromDepth(UV, SceneDepth);
1934   Если (ScreenSpaceData.GBuffer.ShadingModelID == SHADINGMODELID_HAIR)
1936     Объявляет — const float3 Tangent = ScreenSpaceData.GBuffer.WorldNormal;
1937     Вызывает AddLineTWS(WorldPosition, WorldPosition + Tangent, ColorPurple, ColorYellow)
1938     Записывает в Out.Type значение 2
1939     Записывает в Out.Tangent значение Tangent
1943 Возвращает Out
```

<a id="sym-920633"></a>

## AddTangentText

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1946 · function

```
void AddTangentText(float2 UV,float3 Tangent,uint TangentType)
```

AST · строки 1946–1962

```
1948 Объявляет — FShaderPrintContext Context = InitShaderPrintContext(true, UV);
1950 Если (TangentType == HAIR_TANGENT_STRANDS)
1951   Вызывает Print(Context, TEXT("Strands"), FontYellow)
1952 Иначе
1952   Если (TangentType == HAIR_TANGENT_CARDS)
1953     Вызывает Print(Context, TEXT("Cards "), FontYellow)
1954   Иначе
1954     Если (TangentType == HAIR_TANGENT_CARDS)
1955       Вызывает Print(Context, TEXT("Invalid"), FontRed)
1957 Вызывает Newline(Context)
1959 Вызывает Print(Context, Tangent.x, FontRed)
1959 Вызывает Newline(Context)
1960 Вызывает Print(Context, Tangent.y, FontGreen)
1960 Вызывает Newline(Context)
1961 Вызывает Print(Context, Tangent.z, FontBlue)
1961 Вызывает Newline(Context)
```

<a id="sym-920634"></a>

## AddTangentPlot

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 1992 · prototype

```
AddTangentPlot(PixelCoord,UV)
```

Вхождение вызова · строки 1992–1992

```
1992 В теле другой функции вызывается AddTangentPlot(PixelCoord, UV). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920635"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2022 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2022–2022

```
2022 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920636"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2051 · prototype

```
Print(Ctx,saturate (ScreenSize),FontWhite)
```

Вхождение вызова · строки 2051–2051

```
2051 В теле другой функции вызывается Print(Ctx, saturate(ScreenSize), FontWhite). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920637"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2052 · prototype

```
Print(Ctx,CurveCount,FontWhite)
```

Вхождение вызова · строки 2052–2052

```
2052 В теле другой функции вызывается Print(Ctx, CurveCount, FontWhite). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920638"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2053 · prototype

```
Print(Ctx,PointCount,FontWhite)
```

Вхождение вызова · строки 2053–2053

```
2053 В теле другой функции вызывается Print(Ctx, PointCount, FontWhite). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920639"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2054 · prototype

```
Print(Ctx,CoverageScale,FontWhite)
```

Вхождение вызова · строки 2054–2054

```
2054 В теле другой функции вызывается Print(Ctx, CoverageScale, FontWhite). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920640"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2055 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2055–2055

```
2055 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920641"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2124 · prototype

```
Context,TEXT ("Atlas Resolution: ") Print(Context,AtlasResolution)
```

Вхождение вызова · строки 2124–2124

```
2124 В теле другой функции вызывается Print(Context, AtlasResolution). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920642"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2125 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2125–2125

```
2125 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920643"></a>

## AddFrustumWS

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2317 · function

```
void AddFrustumWS(float4x4 In,float4 InColor,bool bInv)
```

AST · строки 2317–2351

```
2319 Объявляет — const float Near = 0.0001f;
2320 Объявляет — const float Far = 0.9999f;
2322 Объявляет — float4x4 T = In;
2323 Если (bInv)
2325   Записывает в T значение Inverse(In)
2327 Объявляет — float4 P00 = mul(float4(-1, -1, Near, 1), T);
2327 Обновляет P00 операцией /= с P00.w
2328 Объявляет — float4 P10 = mul(float4( 1, -1, Near, 1), T);
2328 Обновляет P10 операцией /= с P10.w
2329 Объявляет — float4 P20 = mul(float4( 1, 1, Near, 1), T);
2329 Обновляет P20 операцией /= с P20.w
2330 Объявляет — float4 P30 = mul(float4(-1, 1, Near, 1), T);
2330 Обновляет P30 операцией /= с P30.w
2332 Объявляет — float4 P01 = mul(float4(-1, -1, Far, 1), T);
2332 Обновляет P01 операцией /= с P01.w
2333 Объявляет — float4 P11 = mul(float4( 1, -1, Far, 1), T);
2333 Обновляет P11 операцией /= с P11.w
2334 Объявляет — float4 P21 = mul(float4( 1, 1, Far, 1), T);
2334 Обновляет P21 операцией /= с P21.w
2335 Объявляет — float4 P31 = mul(float4(-1, 1, Far, 1), T);
2335 Обновляет P31 операцией /= с P31.w
2337 Вызывает AddLineWS(P00.xyz, P10.xyz, InColor)
2338 Вызывает AddLineWS(P10.xyz, P20.xyz, InColor)
2339 Вызывает AddLineWS(P20.xyz, P30.xyz, InColor)
2340 Вызывает AddLineWS(P30.xyz, P00.xyz, InColor)
2342 Вызывает AddLineWS(P01.xyz, P11.xyz, InColor)
2343 Вызывает AddLineWS(P11.xyz, P21.xyz, InColor)
2344 Вызывает AddLineWS(P21.xyz, P31.xyz, InColor)
2345 Вызывает AddLineWS(P31.xyz, P01.xyz, InColor)
2347 Вызывает AddLineWS(P00.xyz, P01.xyz, InColor)
2348 Вызывает AddLineWS(P10.xyz, P11.xyz, InColor)
2349 Вызывает AddLineWS(P20.xyz, P21.xyz, InColor)
2350 Вызывает AddLineWS(P30.xyz, P31.xyz, InColor)
```

<a id="sym-920644"></a>

## AddFrustumWS

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2380 · prototype

```
AddFrustumWS(ViewWorldToProj,ColorBlue,true)
```

Комментарий исходника

```
View Frustum
AddFrustumWS(ViewProjToWorld, ColorBlue, false);
```

<a id="sym-920645"></a>

## AddAABBWS

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2401 · prototype

```
AddAABBWS(MinP,MaxP,ColorRed)
```

Вхождение вызова · строки 2401–2401

```
2401 В теле другой функции вызывается AddAABBWS(MinP, MaxP, ColorRed). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920646"></a>

## HAIR_STRANDS_INSTANCE_PARAMETERS

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2416 · prototype

```
HAIR_STRANDS_INSTANCE_PARAMETERS(HairInstance)
```

[Одноимённые определения макроса](macros.md#macro-615)

<a id="sym-920647"></a>

## Print

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2464 · prototype

```
Print(Ctx,GetHairStrandsGroupIndex (),FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920648"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2464 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2464–2464

```
2464 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920649"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2465 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2465–2465

```
2465 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920650"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2466 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2466–2466

```
2466 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920651"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2467 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2467–2467

```
2467 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920652"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2468 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2468–2468

```
2468 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920653"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2470 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2470–2470

```
2470 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920654"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2471 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2471–2471

```
2471 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920655"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2472 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2472–2472

```
2472 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920656"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2473 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2473–2473

```
2473 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920657"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2474 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2474–2474

```
2474 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920658"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2475 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2475–2475

```
2475 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920659"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2476 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2476–2476

```
2476 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920660"></a>

## FSTRINGS

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2490 · prototype

```
GroomNames FSTRINGS(BindingNames)
```

[Одноимённые определения макроса](macros.md#macro-562)

<a id="sym-920661"></a>

## ReadInfo

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2510 · function

```
FInfo ReadInfo(uint Index,Buffer<uint> InBuffer)
```

AST · строки 2510–2535

```
2512 Объявляет — const uint Index20 = Index * 20u;
2513 Объявляет — FInfo Out;
2514 Записывает в Out.Data0.x значение InBuffer[Index20 + 0]
2515 Записывает в Out.Data0.y значение InBuffer[Index20 + 1]
2516 Записывает в Out.Data0.z значение InBuffer[Index20 + 2]
2517 Записывает в Out.Data0.w значение InBuffer[Index20 + 3]
2518 Записывает в Out.Data1.x значение InBuffer[Index20 + 4]
2519 Записывает в Out.Data1.y значение InBuffer[Index20 + 5]
2520 Записывает в Out.Data1.z значение InBuffer[Index20 + 6]
2521 Записывает в Out.Data1.w значение InBuffer[Index20 + 7]
2522 Записывает в Out.Data2.x значение InBuffer[Index20 + 8]
2523 Записывает в Out.Data2.y значение InBuffer[Index20 + 9]
2524 Записывает в Out.Data2.z значение InBuffer[Index20 + 10]
2525 Записывает в Out.Data2.w значение InBuffer[Index20 + 11]
2526 Записывает в Out.Data3.x значение InBuffer[Index20 + 12]
2527 Записывает в Out.Data3.y значение InBuffer[Index20 + 13]
2528 Записывает в Out.Data3.z значение InBuffer[Index20 + 14]
2529 Записывает в Out.Data3.w значение InBuffer[Index20 + 15]
2530 Записывает в Out.Data4.x значение InBuffer[Index20 + 16]
2531 Записывает в Out.Data4.y значение InBuffer[Index20 + 17]
2532 Записывает в Out.Data4.z значение InBuffer[Index20 + 18]
2533 Записывает в Out.Data4.w значение InBuffer[Index20 + 19]
2534 Возвращает Out
```

<a id="sym-920662"></a>

## GetComponent

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2550 · function

```
FComponent GetComponent(uint Index)
```

AST · строки 2550–2566

```
2552 Объявляет — const FInfo In = ReadInfo(Index, ComponentBuffer);
2554 Объявляет — FComponent Out;
2555 Записывает в Out.GroupIndex значение In.Data0.x
2556 Записывает в Out.GroupCount значение In.Data0.y
2557 Записывает в Out.ActiveCurve значение In.Data0.z
2558 Записывает в Out.RestCurve значение In.Data0.w
2560 Записывает в Out.GPU_Guides значение In.Data1.x
2561 Записывает в Out.GPU_Strands значение In.Data1.y
2562 Записывает в Out.GPU_Cards значение In.Data1.z
2563 Записывает в Out.GPU_Meshes значение In.Data1.w
2565 Возвращает Out
```

<a id="sym-920663"></a>

## GetGroom

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2596 · function

```
FGroom GetGroom(uint Index)
```

AST · строки 2596–2627

```
2598 Объявляет — const FInfo In = ReadInfo(Index, GroomBuffer);
2600 Объявляет — FGroom Out;
2601 Записывает в Out.GroupIndex значение In.Data0.x
2602 Записывает в Out.GroupCount значение In.Data0.y
2603 Записывает в Out.ActiveCurve значение In.Data0.z
2604 Записывает в Out.RestCurve значение In.Data0.w
2606 Записывает в Out.CPU_Guides значение In.Data1.x
2607 Записывает в Out.CPU_Strands значение In.Data1.y
2608 Записывает в Out.CPU_Cards значение In.Data1.z
2609 Записывает в Out.CPU_Meshes значение In.Data1.w
2611 Записывает в Out.GPU_Guides значение In.Data2.x
2612 Записывает в Out.GPU_Strands значение In.Data2.y
2613 Записывает в Out.GPU_Cards значение In.Data2.z
2614 Записывает в Out.GPU_Meshes значение In.Data2.w
2616 Записывает в Out.GPU_Rest значение In.Data3.x
2617 Записывает в Out.GPU_Interpolation значение In.Data3.y
2618 Записывает в Out.GPU_Cluster значение In.Data3.z
2619 Записывает в Out.GPU_Raytracing значение In.Data3.w
2621 Записывает в Out.Curve_Rest значение In.Data4.x
2622 Записывает в Out.Curve_Interpolation значение In.Data4.x
2623 Записывает в Out.Curve_Cluster значение In.Data4.x
2624 Записывает в Out.Curve_Raytracing значение In.Data4.x
2626 Возвращает Out
```

<a id="sym-920664"></a>

## GetBinding

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2647 · function

```
FBinding GetBinding(uint Index)
```

AST · строки 2647–2667

```
2649 Объявляет — const FInfo In = ReadInfo(Index, BindingBuffer);
2651 Объявляет — FBinding Out;
2652 Записывает в Out.GroupIndex значение In.Data0.x
2653 Записывает в Out.GroupCount значение In.Data0.y
2654 Записывает в Out.ActiveCurve значение In.Data0.z
2655 Записывает в Out.RestCurve значение In.Data0.w
2657 Записывает в Out.CPU_Guides значение In.Data1.x
2658 Записывает в Out.CPU_Strands значение In.Data1.y
2659 Записывает в Out.CPU_Cards значение In.Data1.z
2660 Записывает в Out.CPU_Meshes значение In.Data1.w
2662 Записывает в Out.GPU_Guides значение In.Data2.x
2663 Записывает в Out.GPU_Strands значение In.Data2.y
2664 Записывает в Out.GPU_Cards значение In.Data2.z
2665 Записывает в Out.GPU_Meshes значение In.Data2.w
2666 Возвращает Out
```

<a id="sym-920665"></a>

## PrintGroup

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2669 · function

```
void PrintGroup(inout FShaderPrintContext Ctx,uint GroupIndex,uint GroupCount)
```

AST · строки 2669–2674

```
2671 Вызывает Print(Ctx, GroupIndex, FontEmerald, 2, 0)
2672 Вызывает Print(Ctx, TEXT("/"), FontWhite)
2673 Вызывает Print(Ctx, GroupCount, FontEmerald, 2, 0)
```

<a id="sym-920666"></a>

## GetOccupancyColor

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2676 · function

```
FFontColor GetOccupancyColor(float In)
```

AST · строки 2676–2680

```
2678 Объявляет — float3 Color = lerp(float3(0, 1, 0), float3(1, 0, 0), saturate(In));
2679 Возвращает InitFontColor(Color)
```

<a id="sym-920667"></a>

## PrintCurve

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2682 · function

```
void PrintCurve(inout FShaderPrintContext Ctx,uint ActiveCurve,uint RestCurve)
```

AST · строки 2682–2689

```
2684 Объявляет — const float Curve = float(ActiveCurve) / float(RestCurve);
2685 Вызывает PrintPercentage(Ctx, Curve, GetOccupancyColor(Curve))
```

<a id="sym-920668"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2702 · prototype

```
Newline(Ctx2)
```

Вхождение вызова · строки 2702–2702

```
2702 В теле другой функции вызывается Newline(Ctx2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920669"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2703 · prototype

```
Newline(Ctx2)
```

Вхождение вызова · строки 2703–2703

```
2703 В теле другой функции вызывается Newline(Ctx2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920670"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2704 · prototype

```
Newline(Ctx2)
```

Вхождение вызова · строки 2704–2704

```
2704 В теле другой функции вызывается Newline(Ctx2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920671"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2705 · prototype

```
Newline(Ctx2)
```

Вхождение вызова · строки 2705–2705

```
2705 В теле другой функции вызывается Newline(Ctx2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920672"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2706 · prototype

```
Newline(Ctx2)
```

Вхождение вызова · строки 2706–2706

```
2706 В теле другой функции вызывается Newline(Ctx2). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920673"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2713 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2713–2713

```
2713 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920674"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2715 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2715–2715

```
2715 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920675"></a>

## PrintLargeNumber

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2732 · prototype

```
PrintLargeNumber(Ctx,Total,FontOrange)
```

Вхождение вызова · строки 2732–2732

```
2732 В теле другой функции вызывается PrintLargeNumber(Ctx, Total, FontOrange). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920676"></a>

## PrintComponentNames

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2735 · prototype

```
PrintComponentNames(Ctx,It,FontWhite)
```

Вхождение вызова · строки 2735–2735

```
2735 В теле другой функции вызывается PrintComponentNames(Ctx, It, FontWhite). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920677"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2736 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2736–2736

```
2736 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920678"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2739 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2739–2739

```
2739 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920679"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2745 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2745–2745

```
2745 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920680"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2748 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2748–2748

```
2748 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920681"></a>

## PrintGroomNames

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2760 · prototype

```
PrintGroomNames(Ctx,It,FontWhite)
```

Вхождение вызова · строки 2760–2760

```
2760 В теле другой функции вызывается PrintGroomNames(Ctx, It, FontWhite). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920682"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2761 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2761–2761

```
2761 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920683"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2769 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2769–2769

```
2769 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920684"></a>

## PrintLargeNumber

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2786 · prototype

```
PrintLargeNumber(Ctx,GPUStrandsTotal,FontOrange)
```

Вхождение вызова · строки 2786–2786

```
2786 В теле другой функции вызывается PrintLargeNumber(Ctx, GPUStrandsTotal, FontOrange). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920685"></a>

## PrintGroomNames

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2788 · prototype

```
PrintGroomNames(Ctx,It,FontMemory)
```

Вхождение вызова · строки 2788–2788

```
2788 В теле другой функции вызывается PrintGroomNames(Ctx, It, FontMemory). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920686"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2789 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2789–2789

```
2789 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920687"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2802 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2802–2802

```
2802 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920688"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2808 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2808–2808

```
2808 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920689"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2809 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2809–2809

```
2809 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920690"></a>

## PrintLargeNumber

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2826 · prototype

```
PrintLargeNumber(Ctx,Total,FontOrange)
```

Вхождение вызова · строки 2826–2826

```
2826 В теле другой функции вызывается PrintLargeNumber(Ctx, Total, FontOrange). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920691"></a>

## PrintBindingNames

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2828 · prototype

```
PrintBindingNames(Ctx,It,FontWhite)
```

Вхождение вызова · строки 2828–2828

```
2828 В теле другой функции вызывается PrintBindingNames(Ctx, It, FontWhite). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920692"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2829 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2829–2829

```
2829 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920693"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2831 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2831–2831

```
2831 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920694"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2872 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2872–2872

```
2872 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920695"></a>

## PrintLargeNumber

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2876 · prototype

```
PrintLargeNumber(Context,CurveCount,FontValue)
```

Вхождение вызова · строки 2876–2876

```
2876 В теле другой функции вызывается PrintLargeNumber(Context, CurveCount, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920696"></a>

## PrintLargeNumber

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2878 · prototype

```
PrintLargeNumber(Context,PointCount,FontValue)
```

Вхождение вызова · строки 2878–2878

```
2878 В теле другой функции вызывается PrintLargeNumber(Context, PointCount, FontValue). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920697"></a>

## ReadInstanceInfo

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2926 · function

```
FInstanceInfo ReadInstanceInfo(uint Index)
```

AST · строки 2926–2952

```
2928 Объявляет — const uint Index8 = Index * 8u;
2930 Объявляет — uint4 Data0 = 0;
2931 Записывает в Data0.x значение Infos[Index8 + 0]
2932 Записывает в Data0.y значение Infos[Index8 + 1]
2933 Записывает в Data0.z значение Infos[Index8 + 2]
2934 Записывает в Data0.w значение Infos[Index8 + 3]
2936 Объявляет — uint4 Data1 = 0;
2937 Записывает в Data1.x значение Infos[Index8 + 4]
2938 Записывает в Data1.y значение Infos[Index8 + 5]
2939 Записывает в Data1.z значение Infos[Index8 + 6]
2940 Записывает в Data1.w значение Infos[Index8 + 7]
2942 Объявляет — FInstanceInfo Out = (FInstanceInfo)0;
2943 Записывает в Out.InstanceIndex значение Data0.x
2944 Записывает в Out.GeometryType значение Data0.y
2945 Записывает в Out.CacheType значение Data0.z
2946 Записывает в Out.InstanceCount значение Data0.w
2947 Записывает в Out.ActiveSectionCount значение Data1.x
2948 Записывает в Out.TotalSectionCount значение Data1.y
2949 Записывает в Out.LOD значение Data1.z
2950 Записывает в Out.Pad значение Data1.w
2951 Возвращает Out
```

<a id="sym-920698"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2970 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2970–2970

```
2970 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920699"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2974 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2974–2974

```
2974 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920700"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2977 · prototype

```
PrintBool(Ctx,GPUSkinCacheEnable)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920701"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2978 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2978–2978

```
2978 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920702"></a>

## PrintBool

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2981 · prototype

```
PrintBool(Ctx,HairSkinCacheEnable)
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-920703"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2982 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2982–2982

```
2982 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920704"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2985 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2985–2985

```
2985 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920705"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2987 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2987–2987

```
2987 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920706"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 2993 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 2993–2993

```
2993 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920707"></a>

## PrintUniqueMeshNames

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 3036 · prototype

```
PrintUniqueMeshNames(Ctx,UniqueMeshIndex,FontWhite)
```

Комментарий исходника

```
Name
```

<a id="sym-920708"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 3038 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 3038–3038

```
3038 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920709"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsDebug.usf, строка 3040 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 3040–3040

```
3040 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920710"></a>

## ComputeTranslatedWorldToLight

Shaders/Private/HairStrands/HairStrandsDeepShadowAllocation.usf, строка 16 · function

```
float4x4 ComputeTranslatedWorldToLight(const FHairAABB TranslatedAABB,const float3 LightDirection,const float3 TranslatedLightPosition,const bool bIsDirectional)
```

AST · строки 16–34

```
22 Объявляет — const float3 Extents = GetExtents(TranslatedAABB);
23 Объявляет — const float3 Center = GetCenter(TranslatedAABB);
24 Объявляет — const float Radius = length(Extents);
26 Если (bIsDirectional)
28   Возвращает LookAtMatrix(Center - LightDirection * Radius, Center, float3(0, 0, 1))
30 Иначе
32   Возвращает LookAtMatrix(TranslatedLightPosition, Center, float3(0, 0, 1))
```

<a id="sym-920711"></a>

## DegreesToRadians

Shaders/Private/HairStrands/HairStrandsDeepShadowAllocation.usf, строка 72 · function

```
float DegreesToRadians(float InDeg)
```

AST · строки 72–75

```
74 Возвращает InDeg / 180.f * PI
```

<a id="sym-920712"></a>

## ComputeMinStrandRadiusAtDepth1

Shaders/Private/HairStrands/HairStrandsDeepShadowAllocation.usf, строка 77 · function

```
float ComputeMinStrandRadiusAtDepth1(const int2 Resolution,const float InFOVInRad,const float InRasterizationScale)
```

AST · строки 77–83

```
79 Объявляет — const float DiameterToRadius = 0.5f;
80 Объявляет — const float vFOV = InFOVInRad;
81 Объявляет — const float StrandDiameterAtDepth1 = tan(vFOV * 0.5f) / (0.5f * Resolution.y);
82 Возвращает DiameterToRadius * InRasterizationScale * StrandDiameterAtDepth1
```

<a id="sym-920713"></a>

## ComputeTranslatedWorldToLightClip

Shaders/Private/HairStrands/HairStrandsDeepShadowAllocation.usf, строка 86 · function

```
void ComputeTranslatedWorldToLightClip(inout float4x4 OutTranslatedWorldToClipTransform,inout float OutMinStrandRadiusAtDepth1,inout float3 OutLightDirection,const FHairAABB TranslatedWorld_AABB,const FLightData LightData)
```

AST · строки 86–134

```
93 Объявляет — float3 Center = GetCenter(TranslatedWorld_AABB);
94 Записывает в OutLightDirection значение LightData.bIsLightDirectional ? LightData.LightDirection : -normalize(LightData.TranslatedLightPosition - Center)
96 Объявляет — const float4x4 Coarse_TranslatedWorldToLight = ComputeTranslatedWorldToLight(TranslatedWorld_AABB, LightData.LightDirection, LightData.TranslatedLightPosition, LightData.bIsLightDirectional);
98 Объявляет — const FHairAABB Light_AABB = Transform(TranslatedWorld_AABB, Coarse_TranslatedWorldToLight);
99 Объявляет — const float3 Light_Extents = GetExtents(Light_AABB);
101 Объявляет — const float Radius = length(GetExtents(TranslatedWorld_AABB)) * AABBScale;
102 Объявляет — float MinZ = -Light_Extents.z * AABBScale;
103 Объявляет — float MaxZ = +Light_Extents.z * AABBScale;
105 Объявляет — const float StrandHairStableRasterizationScale = max(RasterizationScale, 1.0f);
106 Записывает в OutMinStrandRadiusAtDepth1 значение 1
107 Записывает в OutTranslatedWorldToClipTransform значение 0
109 Если (LightData.bIsLightDirectional)
111   Объявляет — const float4x4 TranslatedWorldToLight = LookAtMatrix(Center - LightData.LightDirection * abs(MinZ), Center, float3(0, 0, 1));
112   Объявляет — const float4x4 ProjMatrix = ReversedZOrthoMatrix(Radius, Radius, 1.f / (MaxZ-MinZ), 0);
113   Записывает в OutTranslatedWorldToClipTransform значение mul(TranslatedWorldToLight, ProjMatrix)
115   Объявляет — const float RadiusAtDepth1 = Radius / min(SlotResolution.x, SlotResolution.y);
116   Записывает в OutMinStrandRadiusAtDepth1 значение RadiusAtDepth1 * RasterizationScale
118 Иначе
120   Объявляет — const float LightDistanceToCenter = length(LightData.TranslatedLightPosition - Center);
121   Записывает в MaxZ значение max(0.2f, LightDistanceToCenter) + MaxZ
122   Записывает в MinZ значение max(0.1f, LightDistanceToCenter) + MinZ
123   Записывает в MinZ значение max(1.0f, MinZ)
125   Объявляет — const float SphereDistance = length(LightData.TranslatedLightPosition - Center);
126   Объявляет — const float HalfFov = min(MaxHafFovInRad, atan(Radius / SphereDistance));
128   Объявляет — const float4x4 TranslatedWorldToLight = LookAtMatrix(LightData.TranslatedLightPosition, Center, float3(0, 0, 1));
129   Объявляет — const float4x4 ProjMatrix = ReversedZPerspectiveMatrix(HalfFov, 1, 1, MinZ, MaxZ);
130   Записывает в OutTranslatedWorldToClipTransform значение mul(TranslatedWorldToLight, ProjMatrix)
132   Записывает в OutMinStrandRadiusAtDepth1 значение ComputeMinStrandRadiusAtDepth1(SlotResolution, 2 * HalfFov, RasterizationScale)
```

<a id="sym-920714"></a>

## ComputeProjectedScreenSize

Shaders/Private/HairStrands/HairStrandsDeepShadowAllocation.usf, строка 136 · function

```
float2 ComputeProjectedScreenSize(float4x4 TranslatedWorldToLightClipTransform)
```

AST с фрагментами · строки 136–160

```
138 Объявляет — float4x4 LightClipToTranslatedWorld = Inverse(TranslatedWorldToLightClipTransform);
139 Объявляет — float4x4 LightClipToScreenClip = mul(LightClipToTranslatedWorld, View.TranslatedWorldToClip);
140 Объявляет — float2 ProjectedMinUV = 99999.0f;
141 Объявляет — float2 ProjectedMaxUV = -99999.0f;
143 Объявляет — UNROLL for (int Y = 0;
144 Операция — Y < 2
144 Фрагмент с неоднозначным синтаксисом — ++Y)
146 Объявляет — UNROLL for (int X = 0;
147 Операция — X < 2
147 Фрагмент с неоднозначным синтаксисом — ++X)
149 Объявляет — float4 LightClip = float4(X * 2.0f - 1.0f, Y * 2.0f - 1.0f, 0.0f, 1.0f);
150 Объявляет — float4 ScreenProjected = mul(LightClip, LightClipToScreenClip);
151 Объявляет — float2 ScreenProjectedUV = (ScreenProjected.xy / ScreenProjected.w) * float2(0.5f, -0.5f) + 0.5f;
153 Записывает в ProjectedMinUV значение min(ProjectedMinUV, ScreenProjectedUV)
154 Записывает в ProjectedMaxUV значение max(ProjectedMaxUV, ScreenProjectedUV)
158 Объявляет — float2 ProjectedSize = max(ProjectedMaxUV - ProjectedMinUV, 0.0f) * View.ViewSizeAndInvSize.xy;
159 Возвращает ProjectedSize
```

<a id="sym-920715"></a>

## AddToAtlasTileBin

Shaders/Private/HairStrands/HairStrandsDeepShadowAllocation.usf, строка 162 · function

```
void AddToAtlasTileBin(float2 ProjectedShadowSize,uint SlotIndex)
```

AST · строки 162–180

```
164 Объявляет — float ProjectedShadowSizeMaxDim = ceil(max(ProjectedShadowSize.x, ProjectedShadowSize.y));
166 Объявляет — uint RequestedShadowSizeLog2 = ProjectedShadowSizeMaxDim > 0.0f ? (uint)ceil(log2(ProjectedShadowSizeMaxDim)) : 0;
167 Записывает в RequestedShadowSizeLog2 значение clamp(RequestedShadowSizeLog2, MinAtlasTileResolutionLog2, (MinAtlasTileResolutionLog2 + NUM_ATLAS_TILE_BINS - 1))
168 Объявляет — uint BinIndex = RequestedShadowSizeLog2 - MinAtlasTileResolutionLog2;
171 Объявляет — uint WriteIndex = 0;
172 Вызывает InterlockedAdd(AtlasTileBinElementCounts[BinIndex], 1, WriteIndex)
176 Записывает в AtlasTileBins[BinIndex][WriteIndex] значение SlotIndex
179 Записывает в AtlasTileDesiredResolutions[SlotIndex] значение max(MinAtlasTileResolution, (uint)ProjectedShadowSizeMaxDim)
```

<a id="sym-920716"></a>

## AllocateAtlasTiles

Shaders/Private/HairStrands/HairStrandsDeepShadowAllocation.usf, строка 182 · function

```
void AllocateAtlasTiles()
```

AST · строки 182–240

```
184 Объявляет — uint MaxAllowedTileResolution = 1u << (MinAtlasTileResolutionLog2 + NUM_ATLAS_TILE_BINS - 1);
187 Цикл — for (uint NumRetries = 0; NumRetries < NUM_ATLAS_TILE_BINS; ++NumRetries)
189   Объявляет — uint2 CurrentOffset = 0;
190   Объявляет — uint CurrentRowHeight = 0;
192   Объявляет — uint MaxActualTileResolution = 0;
195   Цикл — for (uint i = 0; i < NUM_ATLAS_TILE_BINS; ++i)
197     Объявляет — const uint BinIndex = NUM_ATLAS_TILE_BINS - 1 - i;
198     Объявляет — const uint NumElements = AtlasTileBinElementCounts[BinIndex];
201     Если (NumElements == 0)
203       Переходит к следующей итерации — continue;
206     Объявляет — uint BinResolution = 1u << (BinIndex + MinAtlasTileResolutionLog2);
207     Записывает в BinResolution значение min(BinResolution, MaxAllowedTileResolution)
208     Записывает в MaxActualTileResolution значение max(MaxActualTileResolution, BinResolution)
211     Цикл — for (uint ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex)
213       Объявляет — const uint SlotIndex = AtlasTileBins[BinIndex][ElementIndex];
214       Объявляет — const uint DesiredResolution = AtlasTileDesiredResolutions[SlotIndex];
215       Объявляет — const uint ActualResolution = min(DesiredResolution, BinResolution);
218       Если ((CurrentOffset.x + ActualResolution) > AtlasResolution.x)
220         Записывает в CurrentOffset.x значение 0
221         Обновляет CurrentOffset.y операцией += с CurrentRowHeight
222         Записывает в CurrentRowHeight значение 0
225       Записывает в AtlasTileAllocations[SlotIndex] значение uint4(CurrentOffset, ActualResolution.xx)
226       Обновляет CurrentOffset.x операцией += с ActualResolution
227       Записывает в CurrentRowHeight значение max(CurrentRowHeight, ActualResolution)
231   Если ((CurrentOffset.y + CurrentRowHeight) <= AtlasResolution.y)
233     Выходит из ближайшего цикла или switch — break;
238   Записывает в MaxAllowedTileResolution значение MaxActualTileResolution / 2
```

<a id="sym-920717"></a>

## ApplyAtlasTileScaleBias

Shaders/Private/HairStrands/HairStrandsDeepShadowAllocation.usf, строка 242 · function

```
void ApplyAtlasTileScaleBias(float4x4 ShadowMatrix,uint SlotIndex,out float4x4 ModifiedTranslatedWorldToClip,out float4 AtlasScaleBias)
```

AST · строки 242–285

```
244 Объявляет — uint4 TileOffsetSize = AtlasTileAllocations[SlotIndex];
245 Объявляет — float2 Scale = TileOffsetSize.zw * AtlasTexelSize;
246 Объявляет — float2 Bias = TileOffsetSize.xy * AtlasTexelSize;
248 Записывает в AtlasScaleBias значение float4(Scale, Bias)
250 Ветка препроцессора — #if 1
251   Записывает в Bias значение Bias * float2(2.0f, -2.0f) - float2(1.0f, -1.0f) + float2(Scale.x, -Scale.y)
253   Объявляет — float4x4 ScaleBias = float4x4( Scale.x, 0.0f, 0.0f, 0.0f, 0.0f, Scale.y, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, Bias.x, Bias.y, 0.0f, 1.0f );
260   Записывает в ModifiedTranslatedWorldToClip значение mul(ShadowMatrix, ScaleBias)
261   Ветка препроцессора — #else
262     Объявляет — float4x4 ClipToUV = float4x4( 0.5f, 0.0f, 0.0f, 0.0f, 0.0f, -0.5f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.5f, 0.5f, 0.0f, 1.0f );
269     Объявляет — float4x4 UVToClip = float4x4( 2.0f, 0.0f, 0.0f, 0.0f, 0.0f, -2.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, -1.0f, 1.0f, 0.0f, 1.0f );
276     Объявляет — float4x4 ScaleBias = float4x4( Scale.x, 0.0f, 0.0f, 0.0f, 0.0f, Scale.y, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, Bias.x, Bias.y, 0.0f, 1.0f );
283     Записывает в ModifiedTranslatedWorldToClip значение mul(ShadowMatrix, mul(ClipToUV, mul(ScaleBias, UVToClip)))
```

<a id="sym-920718"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsDeepShadowAllocation.usf, строка 305 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920719"></a>

## AddToAtlasTileBin

Shaders/Private/HairStrands/HairStrandsDeepShadowAllocation.usf, строка 321 · prototype

```
AddToAtlasTileBin(ProjectedShadowSize,SlotIndex)
```

Вхождение вызова · строки 321–321

```
321 В теле другой функции вызывается AddToAtlasTileBin(ProjectedShadowSize, SlotIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920720"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsDeepShadowAllocation.usf, строка 324 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920721"></a>

## AllocateAtlasTiles

Shaders/Private/HairStrands/HairStrandsDeepShadowAllocation.usf, строка 327 · prototype

```
AllocateAtlasTiles()
```

Вхождение вызова · строки 327–327

```
327 В теле другой функции вызывается AllocateAtlasTiles(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920722"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsDeepShadowAllocation.usf, строка 329 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920723"></a>

## IsDepthCloser

Shaders/Private/HairStrands/HairStrandsDeepShadowCommon.ush, строка 10 · function

```
bool IsDepthCloser(float a,float b)
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 10–13

```
12 Возвращает a < b
```

<a id="sym-920724"></a>

## ComputeDOMWeight

Shaders/Private/HairStrands/HairStrandsDeepShadowCommon.ush, строка 15 · function

```
float ComputeDOMWeight(float DistanceToFrontDepth,float LayerDepth)
```

AST · строки 15–18

```
17 Возвращает IsDepthCloser(DistanceToFrontDepth, LayerDepth) ? 1 : 0
```

<a id="sym-920725"></a>

## ComputeDOMWeights

Shaders/Private/HairStrands/HairStrandsDeepShadowCommon.ush, строка 20 · function

```
float4 ComputeDOMWeights(float DistanceToFrontDepth,float4 InLayerDepths)
```

AST · строки 20–28

```
22 Объявляет — float4 Weigths = 0;
23 Записывает в Weigths[0] значение ComputeDOMWeight(DistanceToFrontDepth, InLayerDepths[0])
24 Записывает в Weigths[1] значение ComputeDOMWeight(DistanceToFrontDepth, InLayerDepths[1])
25 Записывает в Weigths[2] значение ComputeDOMWeight(DistanceToFrontDepth, InLayerDepths[2])
26 Записывает в Weigths[3] значение ComputeDOMWeight(DistanceToFrontDepth, InLayerDepths[3])
27 Возвращает Weigths
```

<a id="sym-920726"></a>

## HairDebugColor

Shaders/Private/HairStrands/HairStrandsDeepShadowCommon.ush, строка 30 · function

```
float3 HairDebugColor(float DistanceToFrontDepth,float4 InLayerDepths)
```

AST · строки 30–38

```
32 Объявляет — float3 color = 0;
33 Если (DistanceToFrontDepth < InLayerDepths[3])
33   Записывает в color значение float3(0, 0, 1)
34 Если (DistanceToFrontDepth < InLayerDepths[2])
34   Записывает в color значение float3(0, 1, 0)
35 Если (DistanceToFrontDepth < InLayerDepths[1])
35   Записывает в color значение float3(1, 1, 0)
36 Если (DistanceToFrontDepth < InLayerDepths[0])
36   Записывает в color значение float3(1,0,0)
37 Возвращает color
```

<a id="sym-920727"></a>

## InterpolateCount

Shaders/Private/HairStrands/HairStrandsDeepShadowCommon.ush, строка 40 · function

```
float InterpolateCount(float DepthToFrontDepth,float Layer0Depth,float Layer1Depth)
```

AST · строки 40–43

```
42 Возвращает saturate((DepthToFrontDepth - Layer0Depth) / (Layer1Depth - Layer0Depth))
```

<a id="sym-920728"></a>

## ComputeHairCount

Shaders/Private/HairStrands/HairStrandsDeepShadowCommon.ush, строка 45 · function

```
float ComputeHairCount(float4 DomValue,float DistanceToFrontDepth,float4 InLayerDepths)
```

AST · строки 45–60

```
47 Объявляет — float OutCount = 0;
49 Если (DistanceToFrontDepth < InLayerDepths[0])
50   Записывает в OutCount значение lerp( 0, DomValue[0], InterpolateCount(DistanceToFrontDepth, 0, InLayerDepths[0]))
51 Иначе
51   Если (DistanceToFrontDepth < InLayerDepths[1])
52     Записывает в OutCount значение lerp(DomValue[0], DomValue[1], InterpolateCount(DistanceToFrontDepth, InLayerDepths[0], InLayerDepths[1]))
53   Иначе
53     Если (DistanceToFrontDepth < InLayerDepths[2])
54       Записывает в OutCount значение lerp(DomValue[1], DomValue[2], InterpolateCount(DistanceToFrontDepth, InLayerDepths[1], InLayerDepths[2]))
55     Иначе
55       Если (DistanceToFrontDepth < InLayerDepths[3])
56         Записывает в OutCount значение lerp(DomValue[2], DomValue[3], InterpolateCount(DistanceToFrontDepth, InLayerDepths[2], InLayerDepths[3]))
57       Иначе
58         Записывает в OutCount значение DomValue[3]
59 Возвращает OutCount
```

<a id="sym-920729"></a>

## GetDomDistanceToFrontDepth

Shaders/Private/HairStrands/HairStrandsDeepShadowCommon.ush, строка 62 · function

```
float GetDomDistanceToFrontDepth(float FrontDepth,float LightSpaceZ)
```

Возвращает результат max с аргументами 0.0f, FrontDepth - LightSpaceZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает max(0.0f, FrontDepth - LightSpaceZ)
```

<a id="sym-920730"></a>

## GetDomDistanceToFrontDepthWithBias

Shaders/Private/HairStrands/HairStrandsDeepShadowCommon.ush, строка 67 · function

```
float GetDomDistanceToFrontDepthWithBias(float FrontDepth,float LightSpaceZ,float DepthBias)
```

Возвращает результат max с аргументами 0.0f, FrontDepth - LightSpaceZ - DepthBias. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает max(0.0f, FrontDepth - LightSpaceZ - DepthBias)
```

<a id="sym-920731"></a>

## SampleDOM_PCF2x2

Shaders/Private/HairStrands/HairStrandsDeepShadowCommon.ush, строка 72 · function

```
float SampleDOM_PCF2x2(float3 LightSpacePosition,float DepthBias,const float4 InLayerDepths,Texture2D<float> FrontDepthTexture,Texture2D<float4> DomTexture)
```

AST · строки 72–106

```
80 Объявляет — const float2 PBottomLeft = floor(LightSpacePosition.xy - float(0.5f).xx);
81 Объявляет — const uint2 C0 = uint2(PBottomLeft);
82 Объявляет — const uint2 C1 = C0 + uint2(1,0);
83 Объявляет — const uint2 C2 = C0 + uint2(0,1);
84 Объявляет — const uint2 C3 = C0 + uint2(1,1);
87 Объявляет — const float FrontDepth0 = FrontDepthTexture.Load(uint3(C0, 0)).x;
88 Объявляет — const float FrontDepth1 = FrontDepthTexture.Load(uint3(C1, 0)).x;
89 Объявляет — const float FrontDepth2 = FrontDepthTexture.Load(uint3(C2, 0)).x;
90 Объявляет — const float FrontDepth3 = FrontDepthTexture.Load(uint3(C3, 0)).x;
92 Объявляет — const float4 DOMValue0 = DomTexture.Load(uint3(C0, 0));
93 Объявляет — const float4 DOMValue1 = DomTexture.Load(uint3(C1, 0));
94 Объявляет — const float4 DOMValue2 = DomTexture.Load(uint3(C2, 0));
95 Объявляет — const float4 DOMValue3 = DomTexture.Load(uint3(C3, 0));
97 Объявляет — const float HairCount0 = ComputeHairCount(DOMValue0, GetDomDistanceToFrontDepthWithBias(FrontDepth0, LightSpacePosition.z, DepthBias), InLayerDepths);
98 Объявляет — const float HairCount1 = ComputeHairCount(DOMValue1, GetDomDistanceToFrontDepthWithBias(FrontDepth1, LightSpacePosition.z, DepthBias), InLayerDepths);
99 Объявляет — const float HairCount2 = ComputeHairCount(DOMValue2, GetDomDistanceToFrontDepthWithBias(FrontDepth2, LightSpacePosition.z, DepthBias), InLayerDepths);
100 Объявляет — const float HairCount3 = ComputeHairCount(DOMValue3, GetDomDistanceToFrontDepthWithBias(FrontDepth3, LightSpacePosition.z, DepthBias), InLayerDepths);
102 Объявляет — const float2 S = frac(LightSpacePosition.xy - (PBottomLeft + 0.5f));
103 Объявляет — const float HairCount01 = lerp(HairCount0, HairCount1, S.x);
104 Объявляет — const float HairCount23 = lerp(HairCount2, HairCount3, S.x);
105 Возвращает lerp(HairCount01, HairCount23, S.y)
```

<a id="sym-920732"></a>

## SampleDOM_PCF

Shaders/Private/HairStrands/HairStrandsDeepShadowCommon.ush, строка 108 · function

```
float SampleDOM_PCF(float3 LightSpacePosition,float DepthBias,const float4 InLayerDepths,Texture2D<float> FrontDepthTexture,Texture2D<float4> DomTexture)
```

AST · строки 108–132

```
116 Объявляет — float HairCount = 0;
117 Объявляет — float w = 1;
118 Обновляет HairCount операцией += с w * SampleDOM_PCF2x2(LightSpacePosition + float3(-2,-2, 0), DepthBias, InLayerDepths, FrontDepthTexture, DomTexture)
119 Обновляет HairCount операцией += с w * SampleDOM_PCF2x2(LightSpacePosition + float3( 0,-2, 0), DepthBias, InLayerDepths, FrontDepthTexture, DomTexture)
120 Обновляет HairCount операцией += с w * SampleDOM_PCF2x2(LightSpacePosition + float3( 2,-2, 0), DepthBias, InLayerDepths, FrontDepthTexture, DomTexture)
122 Обновляет HairCount операцией += с w * SampleDOM_PCF2x2(LightSpacePosition + float3(-2, 0, 0), DepthBias, InLayerDepths, FrontDepthTexture, DomTexture)
123 Обновляет HairCount операцией += с w * SampleDOM_PCF2x2(LightSpacePosition + float3( 0, 0, 0), DepthBias, InLayerDepths, FrontDepthTexture, DomTexture)
124 Обновляет HairCount операцией += с w * SampleDOM_PCF2x2(LightSpacePosition + float3( 2, 0, 0), DepthBias, InLayerDepths, FrontDepthTexture, DomTexture)
126 Обновляет HairCount операцией += с w * SampleDOM_PCF2x2(LightSpacePosition + float3(-2, 2, 0), DepthBias, InLayerDepths, FrontDepthTexture, DomTexture)
127 Обновляет HairCount операцией += с w * SampleDOM_PCF2x2(LightSpacePosition + float3( 0, 2, 0), DepthBias, InLayerDepths, FrontDepthTexture, DomTexture)
128 Обновляет HairCount операцией += с w * SampleDOM_PCF2x2(LightSpacePosition + float3( 2, 2, 0), DepthBias, InLayerDepths, FrontDepthTexture, DomTexture)
130 Обновляет HairCount операцией /= с w * 9
131 Возвращает HairCount
```

<a id="sym-920733"></a>

## ComputeJitteredSample

Shaders/Private/HairStrands/HairStrandsDeepShadowCommon.ush, строка 136 · function

```
float2 ComputeJitteredSample(float2 Sample,float2 Jitter)
```

AST · строки 136–145

```
138 Ветка препроцессора — #if 0
139   Объявляет — const float2 NormSample = (Sample + float2(1, 1)) * 0.5f;
140   Объявляет — const float2 JitteredNormSample = frac(NormSample + Jitter);
141   Возвращает JitteredNormSample *2 - float2(1, 1)
142   Ветка препроцессора — #else
143     Возвращает Sample
```

<a id="sym-920734"></a>

## SampleDOM_PCSS

Shaders/Private/HairStrands/HairStrandsDeepShadowCommon.ush, строка 147 · function

```
float SampleDOM_PCSS(float3 LightSpacePosition,uint2 DeepShadowAtlasResolution,float DepthBias,float4 InLayerDepths,Texture2D<float> FrontDepthTexture,Texture2D<float4> DomTexture,float ApexAngleInDegree,float2 Jitter)
```

AST · строки 147–219

```
158 Объявляет — float2 PoissonDisk[16] = { float2(-0.94201624, -0.39906216), float2(0.94558609, -0.76890725), float2(-0.094184101, -0.92938870), float2(0.34495938, 0.29387760), float2(-0.91588581, 0.45771432), float2(-0.81544232, -0.87912464), float2(-0.38277543, 0.27676845), float2(0.97484398, 0.75648379), float2(0.44323325, -0.97511554), float2(0.53742981, -0.47373420), float2(-0.26496911, -0.41893023), float2(0.79197514, 0.19090188), float2(-0.24188840, 0.99706507), float2(-0.81409955, 0.91437590), float2(0.19984126, 0.78641367), float2(0.14383161, -0.14100790) };
179 Объявляет — const uint OccluderCount = 5;
180 Объявляет — float OccluderDistance = 0;
181 Цикл — for (uint OccluderIt = 0; OccluderIt < OccluderCount; ++OccluderIt)
183   Объявляет — const float2 Offset = ComputeJitteredSample(PoissonDisk[OccluderIt], Jitter) * DeepShadowAtlasResolution;
184   Объявляет — const float2 SamplePosition = LightSpacePosition.xy + Offset;
185   Объявляет — const float2 P = floor(SamplePosition - float(0.5f).xx);
186   Объявляет — const uint2 C0 = P;
187   Объявляет — const uint2 C1 = C0 + uint2(1, 0);
188   Объявляет — const uint2 C2 = C0 + uint2(0, 1);
189   Объявляет — const uint2 C3 = C0 + uint2(1, 1);
192   Объявляет — const float FrontDepth0 = FrontDepthTexture.Load(uint3(C0, 0)).x;
193   Объявляет — const float FrontDepth1 = FrontDepthTexture.Load(uint3(C1, 0)).x;
194   Объявляет — const float FrontDepth2 = FrontDepthTexture.Load(uint3(C2, 0)).x;
195   Объявляет — const float FrontDepth3 = FrontDepthTexture.Load(uint3(C3, 0)).x;
197   Объявляет — const float Distance0 = GetDomDistanceToFrontDepth(FrontDepth0, LightSpacePosition.z);
198   Объявляет — const float Distance1 = GetDomDistanceToFrontDepth(FrontDepth1, LightSpacePosition.z);
199   Объявляет — const float Distance2 = GetDomDistanceToFrontDepth(FrontDepth2, LightSpacePosition.z);
200   Объявляет — const float Distance3 = GetDomDistanceToFrontDepth(FrontDepth3, LightSpacePosition.z);
202   Записывает в OccluderDistance значение max(OccluderDistance, max(Distance0, max(Distance1, max(Distance2, Distance3))))
206 Объявляет — float HairCount = 0;
207 Объявляет — const uint SampleCount = 16;
208 Объявляет — const float ApexAngleInRad = ApexAngleInDegree / 180.f * 3.141592653f;
209 Объявляет — const float ApexHalfAngleInRad = ApexAngleInRad * 0.5f;
210 Объявляет — const float SampleRadius = OccluderDistance * tan(ApexHalfAngleInRad);
211 Цикл — for (uint SampleIt = 0; SampleIt < SampleCount; ++SampleIt)
213   Объявляет — const float2 Offset = ComputeJitteredSample(PoissonDisk[SampleIt], Jitter) * SampleRadius * DeepShadowAtlasResolution;
214   Обновляет HairCount операцией += с SampleDOM_PCF2x2(LightSpacePosition + float3(Offset,0), DepthBias, InLayerDepths, FrontDepthTexture, DomTexture)
217 Обновляет HairCount операцией /= с SampleCount
218 Возвращает HairCount
```

<a id="sym-920735"></a>

## ToLightPosition

Shaders/Private/HairStrands/HairStrandsDeepShadowCommon.ush, строка 221 · function

```
float3 ToLightPosition(float3 WorldPosition,float4x4 WorldToLightTransform)
```

AST · строки 221–227

```
223 Объявляет — float4 LightPos = mul(float4(WorldPosition, 1), WorldToLightTransform);
224 Обновляет LightPos.xyz операцией /= с LightPos.w
225 Объявляет — const float2 LightUV = (LightPos.xy + float(1).xx) * 0.5f;
226 Возвращает float3(LightUV.x, 1 - LightUV.y, LightPos.z)
```

<a id="sym-920736"></a>

## ComputeDomDebugColor

Shaders/Private/HairStrands/HairStrandsDeepShadowCommon.ush, строка 229 · function

```
float3 ComputeDomDebugColor(float3 WorldPosition,float4x4 WorldToLightTransform,float4 InLayerDepths,Texture2D<float> FrontDepthTexture,SamplerState LinearSampler)
```

AST · строки 229–240

```
236 Объявляет — const float3 LightSpacePosition = ToLightPosition(WorldPosition, WorldToLightTransform);
237 Объявляет — const float FrontDepth = FrontDepthTexture.SampleLevel(LinearSampler, LightSpacePosition.xy, 0).x;
238 Объявляет — const float DistanceToFrontDepth = GetDomDistanceToFrontDepth(FrontDepth, LightSpacePosition.z);
239 Возвращает HairDebugColor(DistanceToFrontDepth, InLayerDepths)
```

<a id="sym-920737"></a>

## ComputeHairCountDebugColor

Shaders/Private/HairStrands/HairStrandsDeepShadowCommon.ush, строка 242 · function

```
float3 ComputeHairCountDebugColor(float3 WorldPosition,float4x4 WorldToLightTransform,float4 InLayerDepths,Texture2D<float> FrontDepthTexture,Texture2D<float4> DomTexture,SamplerState LinearSampler,float MaxHairCount)
```

AST · строки 242–257

```
251 Объявляет — const float3 LightSpacePosition = ToLightPosition(WorldPosition, WorldToLightTransform);
252 Объявляет — const float FrontDepth = FrontDepthTexture.SampleLevel(LinearSampler, LightSpacePosition.xy, 0).x;
253 Объявляет — const float4 DOMValue = DomTexture.SampleLevel(LinearSampler, LightSpacePosition.xy, 0);
254 Объявляет — const float DistanceToFrontDepth = GetDomDistanceToFrontDepth(FrontDepth, LightSpacePosition.z);
255 Объявляет — const float HairCount = ComputeHairCount(DOMValue, DistanceToFrontDepth, InLayerDepths);
256 Возвращает GetHSVDebugColor(HairCount / MaxHairCount)
```

<a id="sym-920738"></a>

## WriteShadowMaskOutput

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 12 · function

```
float4 WriteShadowMaskOutput(const float InFadedShadow,uint InEncodingType)
```

AST · строки 12–24

```
16 Объявляет — const float EncodedShadow = EncodeLightAttenuation(InFadedShadow);
17 Выбор ветви — switch (InEncodingType)
19   Ветка 0
19     Возвращает EncodedShadow
20   Ветка 1
20     Возвращает float4(EncodedShadow, 1.f, 1.f, 1.f)
21   Ветка 2
21     Возвращает float4(1.f, 1.f, EncodedShadow, 1.f)
23 Возвращает EncodedShadow
```

<a id="sym-920739"></a>

## GetTranslatedWorldPosition

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 35 · function

```
float3 GetTranslatedWorldPosition(float2 UV,float SceneDepth)
```

AST · строки 35–39

```
37 Объявляет — const float2 ScreenPosition = (UV - View.ScreenPositionScaleBias.wz) / View.ScreenPositionScaleBias.xy;
38 Возвращает mul(float4(GetScreenPositionForProjectionType(ScreenPosition, SceneDepth), SceneDepth, 1), View.ScreenToTranslatedWorld).xyz
```

<a id="sym-920740"></a>

## ToLightPosition

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 66 · function

```
float4 ToLightPosition(float3 InTranslatedWorldPosition,uint InAtlasSlotIndex,out float4 AtlasScaleBias)
```

AST · строки 66–76

```
68 Объявляет — FDeepShadowViewInfo ShadowViewInfo = DeepShadow_ViewInfoBuffer[InAtlasSlotIndex];
69 Объявляет — float4x4 TranslatedWorldToLightTransform = ShadowViewInfo.TranslatedWorldToClip;
70 Записывает в AtlasScaleBias значение ShadowViewInfo.AtlasScaleBias
72 Объявляет — float4 LightPos = mul(float4(InTranslatedWorldPosition,1), TranslatedWorldToLightTransform);
73 Обновляет LightPos.xyz операцией /= с LightPos.w
74 Объявляет — const float2 LightUV = (LightPos.xy + float(1).xx) * 0.5f;
75 Возвращает float4(LightUV.x, 1-LightUV.y, LightPos.z, sign(LightPos.w))
```

<a id="sym-920741"></a>

## IsCloser

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 78 · function

```
bool IsCloser(float DepthA,float DepthB)
```

Результат определяет оператор > для левого операнда DepthA и правого операнда DepthB.

AST · строки 78–82

```
81 Возвращает DepthA > DepthB
```

<a id="sym-920742"></a>

## InternalFetchRowOfThree

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 99 · function

```
void InternalFetchRowOfThree(float2 Sample00TexelCenter,float VerticalOffset,inout float3 Values0,FHairSamplingSettings Settings)
```

AST · строки 99–105

```
101 Записывает в Values0.x значение Settings.ShadowDepthTexture.SampleLevel(Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(0, VerticalOffset)) * Settings.ShadowAtlasInvResolution, 0).r
102 Записывает в Values0.y значение Settings.ShadowDepthTexture.SampleLevel(Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(1, VerticalOffset)) * Settings.ShadowAtlasInvResolution, 0).r
103 Записывает в Values0.z значение Settings.ShadowDepthTexture.SampleLevel(Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(2, VerticalOffset)) * Settings.ShadowAtlasInvResolution, 0).r
104 Записывает в Values0 значение float3(Settings.SceneDepth < Values0)
```

<a id="sym-920743"></a>

## FetchRowOfFour

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 107 · function

```
void FetchRowOfFour(float2 Sample00TexelCenter,float VerticalOffset,inout float4 Values0,FHairSamplingSettings Settings)
```

AST · строки 107–114

```
109 Записывает в Values0.x значение Settings.ShadowDepthTexture.SampleLevel(Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(0, VerticalOffset)) * Settings.ShadowAtlasInvResolution, 0).r
110 Записывает в Values0.y значение Settings.ShadowDepthTexture.SampleLevel(Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(1, VerticalOffset)) * Settings.ShadowAtlasInvResolution, 0).r
111 Записывает в Values0.z значение Settings.ShadowDepthTexture.SampleLevel(Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(2, VerticalOffset)) * Settings.ShadowAtlasInvResolution, 0).r
112 Записывает в Values0.w значение Settings.ShadowDepthTexture.SampleLevel(Settings.ShadowDepthTextureSampler, (Sample00TexelCenter + float2(3, VerticalOffset)) * Settings.ShadowAtlasInvResolution, 0).r
113 Записывает в Values0 значение float4(Settings.SceneDepth < Values0)
```

<a id="sym-920744"></a>

## InternalPCF2x2

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 116 · function

```
float InternalPCF2x2(float2 Fraction,float3 Values0,float3 Values1,float3 Values2)
```

AST · строки 116–131

```
118 Объявляет — float3 Results;
120 Записывает в Results.x значение Values0.x * (1.0f - Fraction.x)
121 Записывает в Results.y значение Values1.x * (1.0f - Fraction.x)
122 Записывает в Results.z значение Values2.x * (1.0f - Fraction.x)
123 Обновляет Results.x операцией += с Values0.y
124 Обновляет Results.y операцией += с Values1.y
125 Обновляет Results.z операцией += с Values2.y
126 Обновляет Results.x операцией += с Values0.z * Fraction.x
127 Обновляет Results.y операцией += с Values1.z * Fraction.x
128 Обновляет Results.z операцией += с Values2.z * Fraction.x
130 Возвращает saturate(0.25f * dot(Results, half3(1.0f - Fraction.y, 1.0f, Fraction.y)))
```

<a id="sym-920745"></a>

## InternalPCF3x3

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 133 · function

```
float InternalPCF3x3(float2 Fraction,float4 Values0,float4 Values1,float4 Values2,float4 Values3)
```

AST · строки 133–155

```
135 Объявляет — float4 Results;
137 Записывает в Results.x значение Values0.x * (1.0f - Fraction.x)
138 Записывает в Results.y значение Values1.x * (1.0f - Fraction.x)
139 Записывает в Results.z значение Values2.x * (1.0f - Fraction.x)
140 Записывает в Results.w значение Values3.x * (1.0f - Fraction.x)
141 Обновляет Results.x операцией += с Values0.y
142 Обновляет Results.y операцией += с Values1.y
143 Обновляет Results.z операцией += с Values2.y
144 Обновляет Results.w операцией += с Values3.y
145 Обновляет Results.x операцией += с Values0.z
146 Обновляет Results.y операцией += с Values1.z
147 Обновляет Results.z операцией += с Values2.z
148 Обновляет Results.w операцией += с Values3.z
149 Обновляет Results.x операцией += с Values0.w * Fraction.x
150 Обновляет Results.y операцией += с Values1.w * Fraction.x
151 Обновляет Results.z операцией += с Values2.w * Fraction.x
152 Обновляет Results.w операцией += с Values3.w * Fraction.x
154 Возвращает saturate(dot(Results, float4(1.0f - Fraction.y, 1.0f, 1.0f, Fraction.y)) * (1.0f / 9.0f))
```

<a id="sym-920746"></a>

## InternalManual2x2PCF

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 157 · function

```
float InternalManual2x2PCF(float2 ShadowPosition,FHairSamplingSettings Settings)
```

AST · строки 157–170

```
159 Объявляет — float2 TexelPos = ShadowPosition * Settings.ShadowAtlasResolution;
160 Объявляет — float2 Fraction = frac(TexelPos);
161 Объявляет — float2 TexelCenter = floor(TexelPos) + 0.5f;
162 Объявляет — float2 Sample00TexelCenter = TexelCenter - float2(1, 1);
164 Объявляет — float3 SamplesValues0, SamplesValues1, SamplesValues2;
165 Вызывает InternalFetchRowOfThree(Sample00TexelCenter, 0, SamplesValues0, Settings)
166 Вызывает InternalFetchRowOfThree(Sample00TexelCenter, 1, SamplesValues1, Settings)
167 Вызывает InternalFetchRowOfThree(Sample00TexelCenter, 2, SamplesValues2, Settings)
169 Возвращает InternalPCF2x2(Fraction, SamplesValues0, SamplesValues1, SamplesValues2)
```

<a id="sym-920747"></a>

## InternalManual4x4PCF

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 172 · function

```
float InternalManual4x4PCF(float2 ShadowPosition,FHairSamplingSettings Settings)
```

AST · строки 172–185

```
174 Объявляет — float2 TexelPos = ShadowPosition * Settings.ShadowAtlasResolution - 0.5f;
175 Объявляет — float2 Fraction = frac(TexelPos);
176 Объявляет — float2 TexelCenter = floor(TexelPos) + 0.5f;
177 Объявляет — float2 Sample00TexelCenter = TexelCenter - float2(1, 1);
179 Объявляет — float4 SampleValues0, SampleValues1, SampleValues2, SampleValues3;
180 Вызывает FetchRowOfFour(Sample00TexelCenter, 0, SampleValues0, Settings)
181 Вызывает FetchRowOfFour(Sample00TexelCenter, 1, SampleValues1, Settings)
182 Вызывает FetchRowOfFour(Sample00TexelCenter, 2, SampleValues2, Settings)
183 Вызывает FetchRowOfFour(Sample00TexelCenter, 3, SampleValues3, Settings)
184 Возвращает InternalPCF3x3(Fraction, SampleValues0, SampleValues1, SampleValues2, SampleValues3)
```

<a id="sym-920748"></a>

## InternalHorizontalPCF5x2

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 187 · function

```
float2 InternalHorizontalPCF5x2(float2 Fraction,float4 Values00,float4 Values20,float4 Values40)
```

AST · строки 187–206

```
189 Объявляет — float Results0;
190 Объявляет — float Results1;
192 Записывает в Results0 значение Values00.w * (1.0 - Fraction.x)
193 Записывает в Results1 значение Values00.x * (1.0 - Fraction.x)
194 Обновляет Results0 операцией += с Values00.z
195 Обновляет Results1 операцией += с Values00.y
196 Обновляет Results0 операцией += с Values20.w
197 Обновляет Results1 операцией += с Values20.x
198 Обновляет Results0 операцией += с Values20.z
199 Обновляет Results1 операцией += с Values20.y
200 Обновляет Results0 операцией += с Values40.w
201 Обновляет Results1 операцией += с Values40.x
202 Обновляет Results0 операцией += с Values40.z * Fraction.x
203 Обновляет Results1 операцией += с Values40.y * Fraction.x
205 Возвращает float2(Results0, Results1)
```

<a id="sym-920749"></a>

## InternalGather4

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 208 · function

```
float4 InternalGather4(float2 SamplePos,int2 Offset,FHairSamplingSettings Settings)
```

AST · строки 208–216

```
210 Объявляет — float4 Values = Settings.ShadowDepthTexture.Gather(Settings.ShadowDepthTextureSampler, SamplePos, Offset);
211 Возвращает float4( Settings.SceneDepth < Values.x, Settings.SceneDepth < Values.y, Settings.SceneDepth < Values.z, Settings.SceneDepth < Values.w)
```

<a id="sym-920750"></a>

## InternalManual7x7PCF

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 219 · function

```
float InternalManual7x7PCF(float2 ShadowPosition,FHairSamplingSettings Settings)
```

AST · строки 219–256

```
221 Ветка препроцессора — #if 1
222   Объявляет — float2 TexelPos = ShadowPosition * Settings.ShadowAtlasResolution - 0.5f;
223   Объявляет — float2 Fraction = frac(TexelPos);
224   Объявляет — float2 TexelCenter = floor(TexelPos);
225   Объявляет — float2 SamplePos = (TexelCenter + 0.5f) / Settings.ShadowAtlasResolution;
226   Ветка препроцессора — #else
227     Объявляет — float2 TexelPos = ShadowPosition * Settings.ShadowAtlasResolution;
228     Объявляет — float2 Fraction = frac(TexelPos);
229     Объявляет — float2 TexelCenter = floor(TexelPos) + 0.5f;
230     Объявляет — float2 SamplePos = (TexelCenter - float2(1, 1)) / Settings.ShadowAtlasResolution;
232 Объявляет — float Results;
234 Объявляет — float4 Values00 = InternalGather4(SamplePos, int2(-2,-2), Settings);
235 Объявляет — float4 Values20 = InternalGather4(SamplePos, int2( 0,-2), Settings);
236 Объявляет — float4 Values40 = InternalGather4(SamplePos, int2( 2,-2), Settings);
238 Объявляет — float2 Row0 = InternalHorizontalPCF5x2(Fraction, Values00, Values20, Values40);
239 Записывает в Results значение Row0.x * (1.0f - Fraction.y) + Row0.y
241 Объявляет — float4 Values02 = InternalGather4(SamplePos, int2(-2,0), Settings);
242 Объявляет — float4 Values22 = InternalGather4(SamplePos, int2( 0,0), Settings);
243 Объявляет — float4 Values42 = InternalGather4(SamplePos, int2( 2,0), Settings);
245 Объявляет — float2 Row1 = InternalHorizontalPCF5x2(Fraction, Values02, Values22, Values42);
246 Обновляет Results операцией += с Row1.x + Row1.y
248 Объявляет — float4 Values04 = InternalGather4(SamplePos, int2(-2,2), Settings);
249 Объявляет — float4 Values24 = InternalGather4(SamplePos, int2( 0,2), Settings);
250 Объявляет — float4 Values44 = InternalGather4(SamplePos, int2( 2,2), Settings);
252 Объявляет — float2 Row2 = InternalHorizontalPCF5x2(Fraction, Values04, Values24, Values44);
253 Обновляет Results операцией += с Row2.x + Row2.y * Fraction.y
255 Возвращает 0.04f * Results
```

<a id="sym-920751"></a>

## InternalGaussianFilter

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 258 · function

```
float InternalGaussianFilter(float2 ShadowPosition,FHairSamplingSettings Settings,uint SampleCount)
```

AST · строки 258–292

```
261 Объявляет — float2 PoissonDisk[16] = { float2(-0.94201624, -0.39906216), float2(0.94558609, -0.76890725), float2(-0.094184101, -0.92938870), float2(0.34495938, 0.29387760), float2(-0.91588581, 0.45771432), float2(-0.81544232, -0.87912464), float2(-0.38277543, 0.27676845), float2(0.97484398, 0.75648379), float2(0.44323325, -0.97511554), float2(0.53742981, -0.47373420), float2(-0.26496911, -0.41893023), float2(0.79197514, 0.19090188), float2(-0.24188840, 0.99706507), float2(-0.81409955, 0.91437590), float2(0.19984126, 0.78641367), float2(0.14383161, -0.14100790) };
281 Объявляет — const float SampleRadius = 3.f * Settings.ShadowAtlasInvResolution.x;
282 Объявляет — float AccShadow = 0;
283 Цикл — for (uint SampleIt = 0; SampleIt < SampleCount; ++SampleIt)
285   Объявляет — const float2 Offset = PoissonDisk[SampleIt] * SampleRadius;
286   Объявляет — const float2 SamplePosition = ShadowPosition + Offset;
287   Обновляет AccShadow операцией += с InternalManual2x2PCF(SamplePosition, Settings)
290 Обновляет AccShadow операцией /= с SampleCount
291 Возвращает AccShadow
```

<a id="sym-920752"></a>

## InternalGaussianTransmissionFilter

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 294 · function

```
float InternalGaussianTransmissionFilter(float3 ShadowPosition,FHairSamplingSettings Settings,uint SampleCount)
```

AST · строки 294–330

```
297 Объявляет — float2 PoissonDisk[16] = { float2(-0.94201624, -0.39906216), float2(0.94558609, -0.76890725), float2(-0.094184101, -0.92938870), float2(0.34495938, 0.29387760), float2(-0.91588581, 0.45771432), float2(-0.81544232, -0.87912464), float2(-0.38277543, 0.27676845), float2(0.97484398, 0.75648379), float2(0.44323325, -0.97511554), float2(0.53742981, -0.47373420), float2(-0.26496911, -0.41893023), float2(0.79197514, 0.19090188), float2(-0.24188840, 0.99706507), float2(-0.81409955, 0.91437590), float2(0.19984126, 0.78641367), float2(0.14383161, -0.14100790) };
317 Объявляет — const float SampleRadius = 3.f * Settings.ShadowAtlasInvResolution.x;
318 Объявляет — float AccHairCount = 0;
319 Цикл — for (uint SampleIt = 0; SampleIt < SampleCount; ++SampleIt)
321   Объявляет — const float2 Offset = PoissonDisk[SampleIt] * SampleRadius;
322   Объявляет — const float DepthBias = DeepShadow_LayerDepths[0] * DeepShadow_DepthBiasScale;
323   Объявляет — const float3 LightSpacePositionInAtlas = (ShadowPosition+float3(Offset,0)) * float3(DeepShadow_AtlasResolution, 1);
324   Объявляет — const float HairCount = SampleDOM_PCF2x2(LightSpacePositionInAtlas.xyz, DepthBias, DeepShadow_LayerDepths, Settings.ShadowDepthTexture, Settings.ShadowDomTexture);
325   Обновляет AccHairCount операцией += с saturate(HairCount)
328 Обновляет AccHairCount операцией /= с SampleCount
329 Возвращает AccHairCount
```

<a id="sym-920753"></a>

## ComputeRandom4_0

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 429 · function

```
float4 ComputeRandom4_0(uint2 PixelPosition,uint InSeed,uint JitterMode)
```

AST · строки 429–435

```
431 Записывает в InSeed значение JitterMode > 1 ? 0 : InSeed
432 Объявляет — const float2 U0 = InterleavedGradientNoise(PixelPosition, InSeed);
433 Объявляет — const float2 U1 = InterleavedGradientNoise(PixelPosition + 17, InSeed);
434 Возвращает JitterMode > 0 ? float4(U0.x, U0.y, U1.x, U1.y) : float4(0,0,0,0)
```

<a id="sym-920754"></a>

## GetShadowMaskRandom

Shaders/Private/HairStrands/HairStrandsDeepShadowMask.usf, строка 437 · function

```
float3 GetShadowMaskRandom(uint2 PixelPosition)
```

AST · строки 437–457

```
439 Объявляет — float3 Random = 0.5f;
440 Если (Voxel_RandomType == 0)
442   Записывает в Random значение GetHairVoxelJitter(PixelPosition.xy, View.StateFrameIndexMod8, VirtualVoxel.JitterMode)
444 Иначе
444   Если (Voxel_RandomType == 1)
446     Записывает в Random значение ComputeRandom4_0(PixelPosition, View.StateFrameIndexMod8, VirtualVoxel.JitterMode).xyz
448   Иначе
448     Если (Voxel_RandomType == 2)
450       Ветка препроцессора — #if USE_BLUE_NOISE
451         Записывает в Random значение GetHairBlueNoiseJitter(PixelPosition, 0 /*SampleIndex*/, 1 /*MaxSampleCount*/, View.StateFrameIndexMod8/*TimeIndex*/).xyz
452         Ветка препроцессора — #else
453           Записывает в Random значение GetHairVoxelJitter2(PixelPosition, View.StateFrameIndexMod8, VirtualVoxel.JitterMode).xyz
456 Возвращает Random
```

<a id="sym-920755"></a>

## CalcMaterialParameters

Shaders/Private/HairStrands/HairStrandsDeepShadowPS.usf, строка 24 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,SvPosition,bIsFrontFace)
```

Вхождение вызова · строки 24–24

```
24 В теле другой функции вызывается CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPosition, bIsFrontFace). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920756"></a>

## clip

Shaders/Private/HairStrands/HairStrandsDeepShadowPS.usf, строка 25 · prototype

```
clip(GetMaterialMask (PixelMaterialInputs))
```

Вхождение вызова · строки 25–25

```
25 В теле другой функции вызывается clip(GetMaterialMask(PixelMaterialInputs)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920757"></a>

## CalcMaterialParameters

Shaders/Private/HairStrands/HairStrandsDeepShadowPS.usf, строка 39 · prototype

```
CalcMaterialParameters(MaterialParameters,PixelMaterialInputs,SvPosition,bIsFrontFace)
```

Вхождение вызова · строки 39–39

```
39 В теле другой функции вызывается CalcMaterialParameters(MaterialParameters, PixelMaterialInputs, SvPosition, bIsFrontFace). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920758"></a>

## clip

Shaders/Private/HairStrands/HairStrandsDeepShadowPS.usf, строка 40 · prototype

```
clip(GetMaterialMask (PixelMaterialInputs))
```

Вхождение вызова · строки 40–40

```
40 В теле другой функции вызывается clip(GetMaterialMask(PixelMaterialInputs)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920759"></a>

## Main

Shaders/Private/HairStrands/HairStrandsDeepShadowVS.usf, строка 33 · function

```
void Main(FVertexFactoryInput Input,out VS_OUTPUT_TYPE Output)
```

AST · строки 33–74

```
38 Записывает в ResolvedView значение ResolveView()
40 Объявляет — FVertexFactoryIntermediates VFIntermediates = GetVertexFactoryIntermediates(Input);
42 Ветка препроцессора — #ifdef HAIR_STRAND_MESH_FACTORY
43   Объявляет — const FHairRenderInfo HairRenderInfo = GetHairRenderInfo(ResolvedView.HairRenderInfo, ResolvedView.HairRenderInfoBits);
44   Объявляет — const FDeepShadowViewInfo DeepShadowViewInfo = DeepRasterPass.DeepShadowViewInfoBuffer[DeepRasterPass.AtlasSlotIndex];
46   Объявляет — FHairViewInfo HairViewInfo;
47   Записывает в HairViewInfo.TranslatedWorldCameraOrigin значение ResolvedView.TranslatedWorldCameraOrigin
48   Записывает в HairViewInfo.ViewForward значение DeepShadowViewInfo.ViewForward
49   Записывает в HairViewInfo.RadiusAtDepth1 значение DeepShadowViewInfo.MinRadiusAtDepth1
50   Записывает в HairViewInfo.bIsOrthoView значение HairRenderInfo.bIsOrthoView
52   Объявляет — const float4x4 TranslatedWorldToClipMatrix = DeepShadowViewInfo.TranslatedWorldToClipScaledBiased;
53   Объявляет — const float4 TranslatedWorldPosition = VertexFactoryGetWorldPosition(Input, VFIntermediates, HairViewInfo);
54   Ветка препроцессора — #else
55     Объявляет — const float4x4 TranslatedWorldToClipMatrix = 0;
56     Объявляет — const float4 TranslatedWorldPosition = VertexFactoryGetWorldPosition(Input, VFIntermediates);
59 Записывает в Output.Position значение mul(TranslatedWorldPosition, TranslatedWorldToClipMatrix)
61 Ветка препроцессора — #ifdef HAIR_STRAND_MESH_FACTORY
62   Объявляет — const float CurrentDepth = Output.Position.z / Output.Position.w;
63   Объявляет — const float PixelRadius = HairRenderInfo.bIsOrthoView ? HairRenderInfo.RadiusAtDepth1Primary : (CurrentDepth * HairRenderInfo.RadiusAtDepth1Primary);
64   Объявляет — const float StrandRealRadius = VFIntermediates.HairDimensions.y;
65   Объявляет — const float Coverage = StrandRealRadius / max(StrandRealRadius, PixelRadius);
66   Объявляет — const float HairCoverage = Coverage * VFIntermediates.HairDensity;
67   Ветка препроцессора — #else
68     Объявляет — const float HairCoverage = 1;
71 Ветка препроцессора — #if MESH_RENDER_MODE == MESH_RENDER_DOM
72   Записывает в Output.HairCoverage значение HairCoverage
```

<a id="sym-920760"></a>

## InitHairTransmittanceMask

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceCommon.ush, строка 13 · function

```
FHairTransmittanceMask InitHairTransmittanceMask()
```

AST · строки 13–19

```
15 Объявляет — FHairTransmittanceMask Out;
16 Записывает в Out.HairCount значение 0
17 Записывает в Out.Visibility значение 1
18 Возвращает Out
```

<a id="sym-920761"></a>

## InitHairTransmittanceMask

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceCommon.ush, строка 21 · function

```
FHairTransmittanceMask InitHairTransmittanceMask(float HairCount,float Visibility)
```

AST · строки 21–27

```
23 Объявляет — FHairTransmittanceMask Out;
24 Записывает в Out.HairCount значение HairCount
25 Записывает в Out.Visibility значение Visibility
26 Возвращает Out
```

<a id="sym-920762"></a>

## PackTransmittanceMask

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceCommon.ush, строка 29 · function

```
uint PackTransmittanceMask(FHairTransmittanceMask In)
```

AST · строки 29–32

```
31 Возвращает min(uint(In.HairCount * 1000), uint(0x00FFFFFF)) | (min(uint(In.Visibility * 0xFF), uint(0xFF)) << 24)
```

<a id="sym-920763"></a>

## InitNullPackedHairTransmittanceMask

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceCommon.ush, строка 34 · function

```
uint InitNullPackedHairTransmittanceMask()
```

AST · строки 34–37

```
36 Возвращает 0
```

<a id="sym-920764"></a>

## UnpackTransmittanceMask

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceCommon.ush, строка 39 · function

```
FHairTransmittanceMask UnpackTransmittanceMask(uint In)
```

AST · строки 39–45

```
41 Объявляет — FHairTransmittanceMask Out;
42 Записывает в Out.HairCount значение float(In & 0x00FFFFFF) / 1000.f
43 Записывает в Out.Visibility значение float((In & 0xFF000000) >> 24) / 255.f
44 Возвращает Out
```

<a id="sym-920765"></a>

## IsLightDirectional

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceCommon.ush, строка 47 · function

```
bool IsLightDirectional(float4 InTranslatedLightPosition_LightDirection)
```

Результат определяет оператор == для левого операнда InTranslatedLightPosition_LightDirection.w и правого операнда 0.

AST · строки 47–50

```
49 Возвращает InTranslatedLightPosition_LightDirection.w == 0
```

<a id="sym-920766"></a>

## GetTranslatedLightDirection

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceCommon.ush, строка 53 · function

```
float3 GetTranslatedLightDirection(float4 InTranslatedLightPosition_LightDirection,float3 InTranslatedWorldPosition)
```

AST · строки 53–57

```
55 Объявляет — const bool bIsDirectional = InTranslatedLightPosition_LightDirection.w == 0;
56 Возвращает bIsDirectional ? -InTranslatedLightPosition_LightDirection.xyz : normalize(InTranslatedLightPosition_LightDirection.xyz - InTranslatedWorldPosition)
```

<a id="sym-920767"></a>

## GetTranslatedLightPosition

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceCommon.ush, строка 59 · function

```
float3 GetTranslatedLightPosition(float4 InTranslatedLightPosition_LightDirection,float3 InTranslatedWorldPosition)
```

AST · строки 59–66

```
61 Объявляет — const float VoxelShadowMaxDistance = 100000.0;
62 Объявляет — const float3 TranslatedLightDirection = GetTranslatedLightDirection(InTranslatedLightPosition_LightDirection, InTranslatedWorldPosition);
64 Объявляет — const bool bIsDirectional = InTranslatedLightPosition_LightDirection.w == 0;
65 Возвращает bIsDirectional ? InTranslatedWorldPosition + TranslatedLightDirection * VoxelShadowMaxDistance : InTranslatedLightPosition_LightDirection.xyz
```

<a id="sym-920768"></a>

## Hair_g2

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceDualScattering.ush, строка 18 · function

```
float Hair_g2(float Variance,float Theta)
```

AST · строки 18–23

```
21 Объявляет — const float A = 1.f;
22 Возвращает A * exp(-0.5 * Pow2(Theta) / Variance)
```

<a id="sym-920769"></a>

## ComputeDualScatteringTerms

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceDualScattering.ush, строка 26 · function

```
FHairTransmittanceData ComputeDualScatteringTerms(const FHairTransmittanceMask TransmittanceMask,const FHairAverageScattering AverageScattering,float Roughness,const float Backlit,const float3 V,const float3 L,const float3 T,const uint HairComponents)
```

AST · строки 26–122

```
36 Объявляет — const float SinThetaL = clamp(dot(T, L), -1, 1);
37 Объявляет — const float SinThetaV = clamp(dot(T, V), -1, 1);
38 Объявляет — const float CosThetaL = sqrt(1 - SinThetaL * SinThetaL);
39 Объявляет — const float MaxAverageScatteringValue = 0.99f;
42 Объявляет — const float3 af = min(MaxAverageScatteringValue.xxx, AverageScattering.A_front);
43 Объявляет — const float3 af2 = Pow2(af);
44 Объявляет — const float3 ab = min(MaxAverageScatteringValue.xxx, AverageScattering.A_back);
45 Объявляет — const float3 ab2 = Pow2(ab);
46 Объявляет — const float3 OneMinusAf2 = 1 - af2;
48 Объявляет — const float3 A1 = ab * af2 / OneMinusAf2;
49 Объявляет — const float3 A3 = ab * ab2 * af2 / (OneMinusAf2*Pow2(OneMinusAf2));
50 Объявляет — const float3 Ab = A1 + A3;
55 Записывает в Roughness значение clamp(Roughness, 0.18f, 0.6f)
56 Объявляет — const float Beta_R = Pow2( Roughness );
57 Объявляет — const float Beta_TT = Pow2( Roughness / 2 );
58 Объявляет — const float Beta_TRT = Pow2( Roughness * 2 );
60 Объявляет — const float Shift = 0.035;
61 Объявляет — const float Shift_R =-0.035*2;
62 Объявляет — const float Shift_TT = 0.035;
63 Объявляет — const float Shift_TRT = 0.035*4;
66 Объявляет — const float df = 0.7f;
67 Объявляет — const float db = 0.7f;
71 Объявляет — const float HairCount = max(0, TransmittanceMask.HairCount - 1);
75 Объявляет — const float3 af_weights = af / (af.r + af.g + af.b);
76 Объявляет — const float3 Beta_f = dot(float3(Beta_R, Beta_TT, Beta_TRT), af_weights);
77 Объявляет — const float3 Beta_f2 = Beta_f*Beta_f;
78 Объявляет — const float3 sigma_f2 = Beta_f2 * max(1.f, HairCount);
80 Объявляет — const float Theta_d = asin(SinThetaL) + asin(SinThetaV);
81 Объявляет — const float Theta_h = Theta_d * 0.5f;
84 Объявляет — float3 Sf = float3( Hair_g2(sigma_f2.r, Theta_h), Hair_g2(sigma_f2.g, Theta_h), Hair_g2(sigma_f2.b, Theta_h)) / PI;
87 Объявляет — const float3 Tf = pow(AverageScattering.A_front, HairCount);
90 Объявляет — const float3 shift_f = dot(float3(Shift_R, Shift_TT, Shift_TRT), af_weights);
91 Объявляет — const float3 shift_b = shift_f;
92 Объявляет — const float3 delta_b = shift_b * (1 - 2*ab2 / Pow2(1 - af2)) * shift_f * (2 * Pow2(1 - af2) + 4*af2*ab2)/Pow3(1-af2);
94 Объявляет — const float3 ab_weights = ab / (ab.r + ab.g + ab.b);
95 Объявляет — const float3 Beta_b = dot(float3(Beta_R, Beta_TT, Beta_TRT), ab_weights);
96 Объявляет — const float3 Beta_b2 = Beta_b * Beta_b;
98 Объявляет — const float3 sigma_b = (1 + db*af2) * (ab*sqrt(2*Beta_f2 + Beta_b2) + ab*ab2*sqrt(2*Beta_f2 + Beta_b2)) / (ab + ab*ab2*(2*Beta_f + 3*Beta_b));
99 Объявляет — const float3 sigma_b2 = sigma_b * sigma_b;
103 Объявляет — float3 Sb = float3( Hair_g2(sigma_f2.r + sigma_b2.r, Theta_h - delta_b.r), Hair_g2(sigma_f2.g + sigma_b2.g, Theta_h - delta_b.g), Hair_g2(sigma_f2.b + sigma_b2.b, Theta_h - delta_b.b)) / PI;
109 Объявляет — const float3 GlobalScattering = lerp(1, Tf * Sf * df, saturate(HairCount));
110 Объявляет — const float3 LocalScattering = 2 * Ab * Sb * db;
113 Объявляет — FHairTransmittanceData Out = InitHairStrandsTransmittanceData();
114 Записывает в Out.ScatteringComponent значение HairComponents | HAIR_COMPONENT_MULTISCATTER
115 Записывает в Out.GlobalScattering значение (HairComponents & HAIR_COMPONENT_GS) > 0 ? GlobalScattering : 1
116 Записывает в Out.LocalScattering значение (HairComponents & HAIR_COMPONENT_LS) > 0 ? LocalScattering : 0
117 Записывает в Out.bUseLegacyAbsorption значение (HairComponents & HAIR_COMPONENT_TT_MODEL) == 0
118 Записывает в Out.OpaqueVisibility значение TransmittanceMask.Visibility
119 Возвращает Out
```

<a id="sym-920770"></a>

## GetHairTransmittance

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceDualScattering.ush, строка 124 · function

```
FHairTransmittanceData GetHairTransmittance(const float3 V,const float3 L,FGBufferData GBuffer,FHairTransmittanceMask TransmittanceMask,Texture3D<float4> HairLUTTexture,SamplerState HairLUTSampler,const uint HairComponents)
```

AST · строки 124–153

```
134 Объявляет — const float Roughness = GBuffer.CustomData.x > 0 ? GBuffer.CustomData.x : GBuffer.Roughness;
135 Объявляет — const float Backlit = GBuffer.CustomData.z;
138 Объявляет — const float3 T = GBuffer.WorldNormal;
139 Объявляет — const float SinLightAngle = dot(L, T);
140 Объявляет — const FHairAverageScattering AverageScattering = SampleHairLUT(HairLUTTexture, HairLUTSampler, GBuffer.BaseColor, Roughness, SinLightAngle);
142 Объявляет — FHairTransmittanceData Out = ComputeDualScatteringTerms( TransmittanceMask, AverageScattering, Roughness, Backlit, V, L, T, HairComponents);
152 Возвращает Out
```

<a id="sym-920771"></a>

## GetHairTransmittanceOnly

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceDualScattering.ush, строка 155 · function

```
float3 GetHairTransmittanceOnly(FHairTransmittanceMask TransmittanceMask,FGBufferData GBuffer,float SinLightAngle,Texture3D<float4> InHairScatteringLUTTexture,SamplerState InHairLUTSampler)
```

AST · строки 155–163

```
159 Объявляет — const float HairCount = max(0.f, TransmittanceMask.HairCount - 1.f);
161 Объявляет — const FHairAverageScattering AbsorptionData = SampleHairLUT(InHairScatteringLUTTexture, InHairLUTSampler, GBuffer.BaseColor, GBuffer.Roughness, SinLightAngle);
162 Возвращает pow(AbsorptionData.A_front, HairCount) * TransmittanceMask.Visibility
```

<a id="sym-920772"></a>

## EvaluateDualScattering

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceDualScattering.ush, строка 166 · function

```
FHairTransmittanceData EvaluateDualScattering(inout float3 BaseColor,float3 WorldNormal,float Roughness,float3 V,float3 L)
```

AST · строки 166–184

```
169 Записывает в BaseColor значение max(0.0001f, BaseColor)
172 Объявляет — const float SinLightAngle = dot(L, WorldNormal);
173 Объявляет — const FHairAverageScattering AverageScattering = SampleHairLUT(View.HairScatteringLUTTexture, HairScatteringLUTSampler, BaseColor, Roughness, SinLightAngle);
175 Возвращает ComputeDualScatteringTerms( InitHairTransmittanceMask(), AverageScattering, Roughness, 1, // Backlit / GBuffer.CustomData.z; V, L, WorldNormal, View.HairComponents)
```

<a id="sym-920773"></a>

## EvaluateDualScattering

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceDualScattering.ush, строка 186 · function

```
FHairTransmittanceData EvaluateDualScattering(inout FGBufferData GBuffer,float3 V,float3 L)
```

AST · строки 186–190

```
188 Вызывает checkSlow(GBuffer.ShadingModelID == SHADINGMODELID_HAIR)
189 Возвращает EvaluateDualScattering(GBuffer.BaseColor, GBuffer.WorldNormal, GBuffer.Roughness, V, L)
```

<a id="sym-920774"></a>

## GetViewVector

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceMask.usf, строка 42 · function

```
float3 GetViewVector(float3 InTranslatedWorldPosition)
```

AST · строки 42–47

```
44 Объявляет — float3 CameraToPixel = GetCameraVectorFromTranslatedWorldPosition(InTranslatedWorldPosition);
45 Объявляет — float3 V = -CameraToPixel;
46 Возвращает V
```

<a id="sym-920775"></a>

## GetTranslatedWorldPosition

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceMask.usf, строка 49 · function

```
float3 GetTranslatedWorldPosition(float2 UV,float SceneDepth)
```

AST · строки 49–53

```
51 Объявляет — const float2 ScreenPosition = (UV - View.ScreenPositionScaleBias.wz) / View.ScreenPositionScaleBias.xy;
52 Возвращает mul(float4(GetScreenPositionForProjectionType(ScreenPosition, SceneDepth), SceneDepth, 1), View.ScreenToTranslatedWorld).xyz
```

<a id="sym-920776"></a>

## ComputeTransmittance

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceMask.usf, строка 94 · function

```
FHairTransmittanceMask ComputeTransmittance(float3 TranslatedWorldPosition,FTransmittanceSettings Settings,float4 InLayerDepths,Texture2D<float> FrontDepthTexture,Texture2D<float4> DomTexture)
```

AST · строки 94–154

```
101 Объявляет — FHairTransmittanceMask Out = InitHairTransmittanceMask();
104 Объявляет — const float3 LightSpacePosition = ToLightPosition(TranslatedWorldPosition, Settings.TranslatedWorldToLightTransform) * float3(Settings.AtlasScaleBias.xy, 1) + float3(Settings.AtlasScaleBias.zw, 0);
106 Объявляет — float DepthBias = 0;
107 Если (Settings.DeepShadowDepthBiasScale > 0)
109   Ветка препроцессора — #if 0
110     Объявляет — const float DephtBiasSlope = 6;
111     Объявляет — const float DefaultDepthBias = LAYER_DEPTH0 * Settings.DeepShadowDepthBiasScale;
112     Записывает в DepthBias значение (CosLightAngle*DephtBiasSlope + 1) * DefaultDepthBias
113     Ветка препроцессора — #else
114       Записывает в DepthBias значение InLayerDepths[0] * Settings.DeepShadowDepthBiasScale
119 Если (Settings.TransmittanceKernelType == 4)
122   Записывает в Out.HairCount значение 0
123   Записывает в Out.Visibility значение 1
125 Иначе
127   Объявляет — float HairCount = 0;
128   Если (Settings.TransmittanceKernelType == 3)
130     Записывает в HairCount значение SampleDOM_PCSS(LightSpacePosition.xyz, Settings.AtlasResolution, DepthBias, InLayerDepths, FrontDepthTexture, DomTexture, Settings.TransmittanceKernelApertureInDegree, Settings.Random.xy)
132   Иначе
132     Если (Settings.TransmittanceKernelType == 2)
134       Записывает в HairCount значение SampleDOM_PCF(LightSpacePosition.xyz, DepthBias, InLayerDepths, FrontDepthTexture, DomTexture)
136     Иначе
136       Если (Settings.TransmittanceKernelType == 1)
138         Записывает в HairCount значение SampleDOM_PCF2x2(LightSpacePosition.xyz, DepthBias, InLayerDepths, FrontDepthTexture, DomTexture)
140       Иначе
142         Записывает в HairCount значение 0
144   Записывает в Out.HairCount значение HairCount * Settings.DeepShadowDensityScale
145   Записывает в Out.Visibility значение 1
148 Если (Settings.DebugMode != 0)
150   Записывает в Out.HairCount значение 1
153 Возвращает Out
```

<a id="sym-920777"></a>

## PrintInfo

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceMask.usf, строка 230 · function

```
void PrintInfo(uint Index,uint2 PixelCoord,FHairTransmittanceMask TransmittanceMask)
```

AST · строки 230–248

```
232 Ветка препроцессора — #if 0
233   Объявляет — const uint2 OutputResolution = uint2(1024, 1024);
234   Объявляет — float2 Origin = (PixelCoord) / float2(OutputResolution);
235   Обновляет Origin.y операцией += с (Index % 8) * 2 * ShaderPrintUniform.FontSize.w
237   Объявляет — FShaderPrintContext Context = InitShaderPrintContext(true, Origin);
239   Вызывает Print(Context, TEXT("Hair Count "))
240   Вызывает Print(Context, TransmittanceMask.HairCount)
241   Вызывает Newline(Context)
243   Вызывает Print(Context, TEXT("Visibility "))
244   Вызывает Print(Context, TransmittanceMask.Visibility)
245   Вызывает Newline(Context)
```

<a id="sym-920778"></a>

## InternalGetHairVoxelJitter

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceMask.usf, строка 271 · function

```
float3 InternalGetHairVoxelJitter(uint2 PixelCoord,uint SampleIndex,uint MaxSampleCount,uint TimeIndex,uint JitterMode)
```

AST · строки 271–281

```
274 Ветка препроцессора — #if USE_BLUE_NOISE
275   Объявляет — float3 RandomSample = GetHairBlueNoiseJitter(PixelCoord, SampleIndex, MaxSampleCount, JitterMode > 1 ? 0 : TimeIndex).xyz;
276   Ветка препроцессора — #else
277     Объявляет — float3 RandomSample = GetHairVoxelJitter(PixelCoord, View.StateFrameIndexMod8, JitterMode);
280 Возвращает JitterMode > 0 ? RandomSample : float3(0,0,0)
```

<a id="sym-920779"></a>

## ComputeTransmittanceVoxel

Shaders/Private/HairStrands/HairStrandsDeepTransmittanceMask.usf, строка 283 · function

```
FHairTransmittanceMask ComputeTransmittanceVoxel(const uint2 PixelCoord,const float PixelRadius,const float SceneDepth,float3 TranslatedWorldPosition,uint MacroGroupId,FTransmittanceSettings Settings,bool bDebugEnabled)
```

AST с фрагментами · строки 283–358

```
293 Объявляет — const float TanLightAngle = 0;
295 Объявляет — const FVirtualVoxelNodeDesc NodeDesc = UnpackVoxelNode(VirtualVoxel.NodeDescBuffer[MacroGroupId], VirtualVoxel.PageResolution);
297 Объявляет — FVirtualVoxelCommonDesc CommonDesc;
298 Записывает в CommonDesc.PageCountResolution значение VirtualVoxel.PageCountResolution
299 Записывает в CommonDesc.PageTextureResolution значение VirtualVoxel.PageTextureResolution
300 Записывает в CommonDesc.PageResolution значение VirtualVoxel.PageResolution
301 Записывает в CommonDesc.PageResolutionLog2 значение VirtualVoxel.PageResolutionLog2
304 Объявляет — const float DistanceThreshold = 100000;
305 Объявляет — float AvgHairCount = 0;
306 Объявляет — float AvgHairVisility = 0;
307 Ветка препроцессора — #if PERMUTATION_SUPERSAMPLING
308   Объявляет — const uint SampleCount = 8;
309   Цикл — for (uint SampleIt = 0; SampleIt < SampleCount; ++SampleIt)
309     Операция — 
310   Ветка препроцессора — #else
311     Объявляет — const uint SampleCount = 1;
312     Объявляет — const uint SampleIt = 0;
315 Объявляет — float3 SampleRandom = InternalGetHairVoxelJitter(PixelCoord, SampleIt, SampleCount, View.StateFrameIndexMod8, VirtualVoxel.JitterMode);
317 Объявляет — const float PositionBiasScale = 0.5f;
318 Объявляет — const float3 DepthBias = NodeDesc.VoxelWorldSize * (VirtualVoxel.DepthBiasScale_Transmittance * Settings.LightDirection + PositionBiasScale*(SampleRandom*2-1));
319 Объявляет — const float3 SampleTranslatedWorldPosition = TranslatedWorldPosition + DepthBias;
321 Объявляет — FHairTraversalSettings TraversalSettings = InitHairTraversalSettings();
322 Записывает в TraversalSettings.DensityScale значение VirtualVoxel.DensityScale_Transmittance
323 Записывает в TraversalSettings.CountThreshold значение GetOpaqueVoxelValue()
324 Записывает в TraversalSettings.DistanceThreshold значение DistanceThreshold
325 Записывает в TraversalSettings.bDebugEnabled значение bDebugEnabled
326 Записывает в TraversalSettings.SteppingScale значение VirtualVoxel.SteppingScale_Transmittance
327 Записывает в TraversalSettings.Random значение SampleRandom
328 Записывает в TraversalSettings.TanConeAngle значение TanLightAngle
329 Записывает в TraversalSettings.PixelRadius значение PixelRadius
331 Объявляет — const FHairTraversalResult Result = ComputeHairCountVirtualVoxel( SampleTranslatedWorldPosition, Settings.TranslatedLightPosition, CommonDesc, NodeDesc, VirtualVoxel.PageIndexBuffer, VirtualVoxel.PageTexture, TraversalSettings);
340 Если (bUseScreenTrace)
342   Обновляет AvgHairCount операцией += с ComputeScreenTraceHairCount(PixelCoord, PixelRadius, SceneDepth, TranslatedWorldPosition, Settings.LightDirection, SampleIt, SampleCount, VirtualVoxel.JitterMode > 0)
345 Обновляет AvgHairCount операцией += с Result.HairCount
346 Обновляет AvgHairVisility операцией += с Result.Visibility
349 Ветка препроцессора — #if PERMUTATION_SUPERSAMPLING
350   Обновляет AvgHairCount операцией /= с max(1u, SampleCount)
351   Обновляет AvgHairVisility операцией /= с max(1u, SampleCount)
354 Объявляет — FHairTransmittanceMask Out;
355 Записывает в Out.HairCount значение AvgHairCount
356 Записывает в Out.Visibility значение AvgHairVisility
357 Возвращает Out
```

<a id="sym-920780"></a>

## TraceAO

Shaders/Private/HairStrands/HairStrandsEnvironmentAO.usf, строка 28 · function

```
float TraceAO(float3 TranslatedWorldPosition,float3 WorldNormal,float2 SvPosition,float PixelRadius)
```

AST · строки 28–111

```
30 Объявляет — const bool bDebugEnabled = all(uint2(SvPosition) == uint2(GetCursorPos()));
32 Объявляет — float3 UnoccludedN = 0;
33 Объявляет — uint TotalHairCount = 0;
34 Ветка препроцессора — #if PERMUTATION_SAMPLESET == 0
36   Объявляет — float2 PoissonDisk[16] = { float2(-0.94201624, -0.39906216), float2(0.94558609, -0.76890725), float2(-0.094184101, -0.92938870), float2(0.34495938, 0.29387760), float2(-0.91588581, 0.45771432), float2(-0.81544232, -0.87912464), float2(-0.38277543, 0.27676845), float2(0.97484398, 0.75648379), float2(0.44323325, -0.97511554), float2(0.53742981, -0.47373420), float2(-0.26496911, -0.41893023), float2(0.79197514, 0.19090188), float2(-0.24188840, 0.99706507), float2(-0.81409955, 0.91437590), float2(0.19984126, 0.78641367), float2(0.14383161, -0.14100790) };
55   Объявляет — const uint SampleCount = clamp(AO_SampleCount, 1u, 16u);
56   Ветка препроцессора — #else
57     Объявляет — const uint SampleCount = max(AO_SampleCount, 1u);
60 Объявляет — FVirtualVoxelCommonDesc CommonDesc;
61 Записывает в CommonDesc.PageCountResolution значение VirtualVoxel.PageCountResolution
62 Записывает в CommonDesc.PageTextureResolution значение VirtualVoxel.PageTextureResolution
63 Записывает в CommonDesc.PageResolution значение VirtualVoxel.PageResolution
64 Записывает в CommonDesc.PageResolutionLog2 значение VirtualVoxel.PageResolutionLog2
66 Объявляет — const FVirtualVoxelNodeDesc NodeDesc = UnpackVoxelNode(VirtualVoxel.NodeDescBuffer[Voxel_MacroGroupId], VirtualVoxel.PageResolution);
68 Объявляет — FHairTraversalSettings TraversalSettings = InitHairTraversalSettings();
69 Записывает в TraversalSettings.DensityScale значение VirtualVoxel.DensityScale_AO
70 Записывает в TraversalSettings.CountThreshold значение 1
71 Записывает в TraversalSettings.DistanceThreshold значение AO_DistanceThreshold
72 Записывает в TraversalSettings.bDebugEnabled значение bDebugEnabled
73 Записывает в TraversalSettings.SteppingScale значение VirtualVoxel.SteppingScale_Environment
74 Записывает в TraversalSettings.bUseOpaqueVisibility значение false
75 Объявляет — const float VoxelAOMaxDistance = 1000.0;
76 Объявляет — float3 BentNormal = 0;
77 Объявляет — float Visibility = 0;
78 Цикл — for (uint SampleIt = 0; SampleIt < SampleCount; ++SampleIt)
80   Объявляет — const float4 Random4 = ComputeRandom4(SvPosition, SampleIt, SampleCount, View.StateFrameIndexMod8);
82   Объявляет — const float3 LocalL = CosineSampleHemisphere(frac(Random4.xy)).xyz;
83   Объявляет — const float3 SampleL = TangentToWorld(LocalL.xyz, WorldNormal);
84   Объявляет — const float3 SampleBias = ComputePositionBias(SampleL, SampleL * Random4.z, NodeDesc.VoxelWorldSize, VirtualVoxel.DepthBiasScale_Environment);
87   Объявляет — const float3 SampleTranslatedWorldPosition = TranslatedWorldPosition + SampleBias;
88   Объявляет — const float3 SampleTranslatedLightPosition = SampleTranslatedWorldPosition + SampleL * VoxelAOMaxDistance;
92   Объявляет — const FHairTraversalResult Result = ComputeHairCountVirtualVoxel( SampleTranslatedWorldPosition, SampleTranslatedLightPosition, CommonDesc, NodeDesc, VirtualVoxel.PageIndexBuffer, VirtualVoxel.PageTexture, TraversalSettings);
101   Объявляет — const float StepVisibility = saturate(1 - Result.HairCount) * Result.Visibility;
102   Обновляет BentNormal операцией += с SampleL * StepVisibility
103   Обновляет Visibility операцией += с StepVisibility
105 Обновляет Visibility операцией /= с SampleCount
106 Обновляет BentNormal операцией /= с SampleCount
109 Объявляет — const float AO = 1 - (1 - pow(saturate(Visibility), AO_Power)) * AO_Intensity;
110 Возвращает saturate(AO)
```

<a id="sym-920781"></a>

## GetPrecomputedIndirectLighting

Shaders/Private/HairStrands/HairStrandsEnvironmentLighting.usf, строка 111 · function

```
float3 GetPrecomputedIndirectLighting(float3 AbsoluteWorldPosition,float3 DiffuseDir)
```

AST · строки 111–129

```
113 Объявляет — float3 OutDiffuseLighting = 0;
115 Ветка препроцессора — #if PRECOMPUTED_IRRADIANCE_VOLUME_LIGHTING
116   Объявляет — const float3 VolumetricLightmapBrickTextureUVs = ComputeVolumetricLightmapBrickTextureUVs(AbsoluteWorldPosition);
117   Объявляет — FThreeBandSHVectorRGB IrradianceSH = GetVolumetricLightmapSH3(VolumetricLightmapBrickTextureUVs);
120   Объявляет — FThreeBandSHVector DiffuseTransferSH = CalcDiffuseTransferSH3(DiffuseDir, 1);
121   Записывает в OutDiffuseLighting значение max(float3(0,0,0), DotSH3(IrradianceSH, DiffuseTransferSH)) / PI
125 Обновляет OutDiffuseLighting операцией *= с View.PrecomputedIndirectLightingColorScale
128 Возвращает OutDiffuseLighting
```

<a id="sym-920782"></a>

## GetStaticLighting

Shaders/Private/HairStrands/HairStrandsEnvironmentLighting.usf, строка 132 · function

```
float3 GetStaticLighting(in FGBufferData GBuffer,float3 CameraDirection,float3 AbsoluteWorldPosition)
```

AST · строки 132–152

```
134 Объявляет — float3 OutStaticLighting = 0;
136 Ветка препроцессора — #if PERMUTATION_STATIC_LIGHTING
138   Если (bHasStaticLighting)
140     Объявляет — float3 N = GBuffer.WorldNormal;
141     Объявляет — float3 V = CameraDirection;
142     Объявляет — float3 L = 0;
143     Объявляет — const float3 DiffuseColorForIndirect = EvaluateEnvHair(GBuffer, V, N, L /*out*/);
144     Объявляет — const float3 DiffuseIndirectLighting = GetPrecomputedIndirectLighting(AbsoluteWorldPosition, L);
146     Объявляет — const float MaterialAO = 1;
147     Объявляет — const float DiffOcclusion = MaterialAO;
148     Записывает в OutStaticLighting значение (DiffuseIndirectLighting * DiffuseColorForIndirect) * AOMultiBounce(GBuffer.BaseColor, DiffOcclusion)
151 Возвращает OutStaticLighting * View.PreExposure
```

<a id="sym-920783"></a>

## GatherRadiance

Shaders/Private/HairStrands/HairStrandsEnvironmentLighting.usf, строка 157 · function

```
float3 GatherRadiance(float3 RayDirection,float Roughness,uint2 PixelPosition,float PixelSceneDepth,float3 TranslatedWorldPosition)
```

AST · строки 157–210

```
159 Объявляет — const float ConeHalfAngle = saturate(Roughness * .8f);
160 Ветка препроцессора — #if PERMUTATION_LUMEN == 1
162   Объявляет — FRadianceCacheCoverage Coverage = GetRadianceCacheCoverage(TranslatedWorldPosition, RayDirection, .5f);
163   Если (Coverage.bValid)
165     Возвращает SampleRadianceCacheInterpolated(Coverage, TranslatedWorldPosition, RayDirection, ConeHalfAngle, /*RandomScalarForStochasticInterpolation*/ 0.5f).Radiance
167   Возвращает 0
168   Ветка препроцессора — #elif PERMUTATION_LUMEN == 2
170     Объявляет — const float3 Material_WorldNormal = RayDirection;
171     Объявляет — const float3 WorldNormalForReflection = Material_WorldNormal;
173     Объявляет — float3 DiffuseLighting = 0;
174     Объявляет — float3 SpecularLighting = 0;
175     Вызывает GetIrradianceFieldInterpolatedLighting( PixelPosition, TranslatedWorldPosition, Material_WorldNormal, Roughness, WorldNormalForReflection, false /*bHasBackfaceDiffuse*/, false /*bPixelShouldProcessFeedback*/, DiffuseLighting, SpecularLighting)
185     Возвращает SpecularLighting
187     Ветка препроцессора — #else
188       Объявляет — const float IndirectIrradiance = 1;
189       Объявляет — const int SingleCaptureIndex = 0;
191       Объявляет — const uint EyeIndex = 0;
192       Объявляет — const uint GridIndex = ComputeLightGridCellIndex(PixelPosition, PixelSceneDepth, EyeIndex);
194       Объявляет — FCulledReflectionCapturesGridHeader CulledReflectionCapturesGridHeader = GetCulledReflectionCapturesGridHeader(GridIndex);
196       Объявляет — const bool bCompositeSkylight = true;
197       Возвращает CompositeReflectionCapturesAndSkylightTWS( 1.0f, TranslatedWorldPosition, RayDirection, Roughness, IndirectIrradiance, 1.0f, 0.0f, CulledReflectionCapturesGridHeader.NumReflectionCaptures, CulledReflectionCapturesGridHeader.DataStartIndex, SingleCaptureIndex, bCompositeSkylight)
```

<a id="sym-920784"></a>

## AddShadingPoint

Shaders/Private/HairStrands/HairStrandsEnvironmentLighting.usf, строка 225 · function

```
uint AddShadingPoint(const FGBufferData GB,const float3 V,uint SampleCount)
```

AST · строки 225–245

```
227 Объявляет — uint SampleOffset = 0;
228 Вызывает InterlockedAdd(Debug_SampleCounter[0], SampleCount, SampleOffset)
230 Объявляет — uint PointOffset = 0;
231 Вызывает InterlockedAdd(Debug_ShadingPointCounter[0], 1, PointOffset)
232 Если (PointOffset < Debug_MaxShadingPointCount)
234   Объявляет — FDebugShadingInfo Out;
235   Записывает в Out.BaseColor значение GB.BaseColor
236   Записывает в Out.Roughness значение GB.Roughness
237   Записывает в Out.V значение V
238   Записывает в Out.T значение GB.WorldNormal
239   Записывает в Out.SampleCount значение SampleCount
240   Записывает в Out.SampleOffset значение SampleOffset
241   Записывает в Debug_ShadingPointBuffer[PointOffset] значение Out
244 Возвращает SampleOffset
```

<a id="sym-920785"></a>

## AddSample

Shaders/Private/HairStrands/HairStrandsEnvironmentLighting.usf, строка 247 · function

```
void AddSample(uint SampleOffset,uint SampleIt,const float3 D,const float3 W)
```

AST · строки 247–254

```
249 Объявляет — FDebugSample Out = (FDebugSample)0;
250 Записывает в Out.Direction значение D
251 Записывает в Out.Weight значение W
252 Записывает в Out.Pdf значение 1
253 Записывает в Debug_SampleBuffer[SampleOffset + SampleIt] значение Out
```

<a id="sym-920786"></a>

## InternalComputeHairCountVoxel

Shaders/Private/HairStrands/HairStrandsEnvironmentLighting.usf, строка 266 · function

```
FHairTraversalResult InternalComputeHairCountVoxel(const FVirtualVoxelNodeDesc NodeDesc,float3 TranslatedWorldPosition,float3 TranslatedLightPosition,float ExtraDensityScale,float CountThreshold,float DistanceThreshold,float PixelRadius,bool bUseConeTracing,bool bDebugEnabled)
```

AST · строки 266–299

```
277 Объявляет — FVirtualVoxelCommonDesc CommonDesc;
278 Записывает в CommonDesc.PageCountResolution значение VirtualVoxel.PageCountResolution
279 Записывает в CommonDesc.PageTextureResolution значение VirtualVoxel.PageTextureResolution
280 Записывает в CommonDesc.PageResolution значение VirtualVoxel.PageResolution
281 Записывает в CommonDesc.PageResolutionLog2 значение VirtualVoxel.PageResolutionLog2
283 Объявляет — FHairTraversalSettings TraversalSettings = InitHairTraversalSettings();
284 Записывает в TraversalSettings.DensityScale значение VirtualVoxel.DensityScale_Environment * ExtraDensityScale
285 Записывает в TraversalSettings.CountThreshold значение GetOpaqueVoxelValue()
286 Записывает в TraversalSettings.DistanceThreshold значение DistanceThreshold
287 Записывает в TraversalSettings.bDebugEnabled значение bDebugEnabled
288 Записывает в TraversalSettings.SteppingScale значение VirtualVoxel.SteppingScale_Environment
289 Записывает в TraversalSettings.PixelRadius значение PixelRadius
291 Возвращает ComputeHairCountVirtualVoxel( TranslatedWorldPosition, TranslatedLightPosition, CommonDesc, NodeDesc, VirtualVoxel.PageIndexBuffer, VirtualVoxel.PageTexture, TraversalSettings)
```

<a id="sym-920787"></a>

## MaxComponent3

Shaders/Private/HairStrands/HairStrandsEnvironmentLighting.usf, строка 316 · function

```
float MaxComponent3(float3 In)
```

AST · строки 316–319

```
318 Возвращает max(In.x, max(In.y, In.z))
```

<a id="sym-920788"></a>

## ReflectionEnvironment

Shaders/Private/HairStrands/HairStrandsEnvironmentLighting.usf, строка 321 · function

```
float3 ReflectionEnvironment(FGBufferData GBuffer,float2 ScreenPosition,float2 SvPosition,uint ControlPointId,uint MacroGroupId)
```

AST с фрагментами · строки 321–625

```
323 Объявляет — const float3 TranslatedWorldPosition = mul(float4(GetScreenPositionForProjectionType(ScreenPosition, GBuffer.Depth), GBuffer.Depth, 1), PrimaryView.ScreenToTranslatedWorld).xyz;
324 Объявляет — const float3 CameraToPixel = GetCameraVectorFromTranslatedWorldPosition(TranslatedWorldPosition);
325 Объявляет — const uint2 PixelPosition = SvPosition - ResolvedView.ViewRectMin.xy;
326 Объявляет — const float PixelSceneDepth = GBuffer.Depth;
327 Объявляет — const float PixelRadius = ConvertGivenDepthRadiusForProjectionType(VirtualVoxel.HairCoveragePixelRadiusAtDepth1, PixelSceneDepth);
329 Объявляет — const uint ControlPointIdMod8 = (ControlPointId % 8);
330 Объявляет — const float3 VoxelOffset = GetHairVoxelJitter(SvPosition, View.StateFrameIndexMod8 + ControlPointIdMod8, VirtualVoxel.JitterMode);
332 Объявляет — const float3 V = -CameraToPixel;
333 Объявляет — const float3 T = GBuffer.WorldNormal;
334 Объявляет — const bool bDebugEnabled = all(PixelPosition == uint2(GetCursorPos()));
336 Объявляет — const FVirtualVoxelNodeDesc NodeDesc = UnpackVoxelNode(VirtualVoxel.NodeDescBuffer[MacroGroupId], VirtualVoxel.PageResolution);
343 Объявляет — float3 UnoccludedN = -V;
344 Объявляет — float3 AvgDualScattering = 0;
345 Объявляет — const float MaxSearchDistance = HairDistanceThreshold;
346 Ветка препроцессора — #if ADHOC_SAMPLING_MS || ADHOC_SAMPLING_R || ADHOC_SAMPLING_TT || ADHOC_SAMPLING_TRT
347   Если ((View.HairComponents & HAIR_COMPONENT_R) || (View.HairComponents & HAIR_COMPONENT_TRT) || (View.HairComponents & HAIR_COMPONENT_TT))
349     Ветка препроцессора — #if PERMUTATION_SAMPLESET == 0
351       Объявляет — float2 PoissonDisk[16] = { float2(-0.94201624, -0.39906216), float2(0.94558609, -0.76890725), float2(-0.094184101, -0.92938870), float2(0.34495938, 0.29387760), float2(-0.91588581, 0.45771432), float2(-0.81544232, -0.87912464), float2(-0.38277543, 0.27676845), float2(0.97484398, 0.75648379), float2(0.44323325, -0.97511554), float2(0.53742981, -0.47373420), float2(-0.26496911, -0.41893023), float2(0.79197514, 0.19090188), float2(-0.24188840, 0.99706507), float2(-0.81409955, 0.91437590), float2(0.19984126, 0.78641367), float2(0.14383161, -0.14100790) };
370       Объявляет — const uint SampleCount = clamp(MultipleScatterSampleCount, uint(1), uint(16));
371       Ветка препроцессора — #else
372         Объявляет — const uint SampleCount = max(MultipleScatterSampleCount, uint(1));
375     Объявляет — float3 AvgR = 0;
376     Цикл — for (uint SampleIt = 0; SampleIt < SampleCount; ++SampleIt)
378       Объявляет — const float4 Random4 = ComputeRandom4(PixelPosition, SampleIt, SampleCount, View.StateFrameIndexMod8);
380       Объявляет — const float3 SampleL = UniformSampleSphere(frac(Random4.xy)).xyz;
381       Объявляет — const float3 SampleBias = ComputePositionBias(SampleL, SampleL * Random4.z, NodeDesc.VoxelWorldSize, VirtualVoxel.DepthBiasScale_Environment);
382       Объявляет — const float3 SampleTranslateWorldPosition = TranslatedWorldPosition + SampleBias;
383       Объявляет — const float3 SampleTranslateLightPosition = SampleTranslateWorldPosition + SampleL* MaxSearchDistance;
386       Объявляет — const float SinLightAngle = dot(SampleL, T);
387       Объявляет — const FHairTraversalResult Result = InternalComputeHairCountVoxel(NodeDesc, SampleTranslateWorldPosition, SampleTranslateLightPosition, 1, 0, MaxSearchDistance, PixelRadius, true, bDebugEnabled);
389       Объявляет — const uint ScatteringComponent = (View.HairComponents & HAIR_COMPONENT_R) | (View.HairComponents & HAIR_COMPONENT_TRT) | HAIR_COMPONENT_LS | HAIR_COMPONENT_GS;
390       Объявляет — const FHairTransmittanceData TransmittanceData = GetHairTransmittance(V, SampleL, GBuffer, InitHairTransmittanceMask(Result.HairCount, Result.Visibility), View.HairScatteringLUTTexture, HairScatteringLUTSampler, ScatteringComponent);
392       Объявляет — const float Area = 0.2;
393       Объявляет — const float BackLit = 1;
395       Обновляет AvgDualScattering операцией += с TransmittanceData.LocalScattering * TransmittanceData.GlobalScattering * Result.Visibility
397       Объявляет — const float TransmittedVisibility = MaxComponent3(TransmittanceData.GlobalScattering * Result.Visibility);
398       Обновляет AvgR операцией += с SampleL * TransmittedVisibility
400     Объявляет — const float SphereInt = 4 * PI;
401     Обновляет AvgDualScattering операцией *= с SphereInt
402     Обновляет AvgDualScattering операцией /= с SampleCount
405     Объявляет — const float NormR = sqrt(dot(AvgR, AvgR));
406     Записывает в UnoccludedN значение AvgR / NormR
408     Ветка препроцессора — #if VOXEL_TRAVERSAL_DEBUG
409       Если (bDebugEnabled)
411         Вызывает AddLineTWS(TranslatedWorldPosition, TranslatedWorldPosition + UnoccludedN * 50, float4(1, 0, 1, 1), float4(1, 0, 1, 1))
430 Объявляет — float3 ColorMS = 0;
431 Ветка препроцессора — #if ADHOC_SAMPLING_MS
432   Если ((View.HairComponents & HAIR_COMPONENT_R) || (View.HairComponents & HAIR_COMPONENT_TRT) || (View.HairComponents & HAIR_COMPONENT_TT))
434     Объявляет — float3 N = UnoccludedN;
435     Объявляет — float3 R = 2 * dot(V, N) * N - V;
436     Записывает в R значение UnoccludedN
438     Ветка препроцессора — #if 1
440       Записывает в N значение GBuffer.WorldNormal
441       Записывает в N значение normalize(V - N * dot(V, N))
442       Объявляет — float3 R_b = 2 * dot(V, N) * N - V;
443       Объявляет — const float alpha = 0.4f;
444       Записывает в R значение normalize(lerp(R_b, R, alpha))
449     Объявляет — const float FudgeScale = 2;
450     Объявляет — const float GGXRoughness = HairToGGXRoughness_TT(GBuffer.Roughness) * FudgeScale;
451     Обновляет ColorMS.rgb операцией += с View.PreExposure * GatherRadiance(R, GGXRoughness, PixelPosition, PixelSceneDepth, TranslatedWorldPosition)
453     Обновляет ColorMS.rgb операцией *= с AvgDualScattering
456     Ветка препроцессора — #if 0
458       Объявляет — const float SinViewAngle = dot(T, R);
459       Объявляет — FHairAverageEnergy Energy = SampleHairEnergyLUT(HairEnergyLUTTexture, HairScatteringLUTSampler, GBuffer.BaseColor, GBuffer.Roughness, SinViewAngle);
460       Обновляет ColorMS.rgb операцией *= с Energy.A_R + Energy.A_TT + Energy.A_TRT
471 Объявляет — float3 ColorR = 0;
472 Ветка препроцессора — #if ADHOC_SAMPLING_R || ADHOC_SAMPLING_TRT
473   Если ((View.HairComponents & HAIR_COMPONENT_R) || (View.HairComponents & HAIR_COMPONENT_TRT))
475     Объявляет — float3 R = 0;
478     Объявляет — float3 N = UnoccludedN;
479     Записывает в R значение 2 * dot( V, N ) * N - V
482     Ветка препроцессора — #if 1
484       Записывает в N значение GBuffer.WorldNormal
485       Записывает в N значение normalize(V - N * dot(V, N))
486       Объявляет — float3 R_b = 2 * dot(V, N) * N - V;
487       Объявляет — const float alpha = 0.4f;
488       Записывает в R значение normalize(lerp(R_b, R, alpha))
496     Объявляет — const float GGXRoughness = HairToGGXRoughness_TRT(GBuffer.Roughness);
497     Обновляет ColorR.rgb операцией += с View.PreExposure * GatherRadiance(R, GGXRoughness, PixelPosition, PixelSceneDepth, TranslatedWorldPosition)
500     Объявляет — const float3 L = R;
501     Объявляет — const float SinLightAngle = dot(L, T);
502     Объявляет — const float SinViewAngle = dot(V, T);
505     Объявляет — float3 Transmittance = 1;
506     Объявляет — float Visibility = 1;
508     Объявляет — const float3 SampleBias = ComputePositionBias(L, VoxelOffset, NodeDesc.VoxelWorldSize, VirtualVoxel.DepthBiasScale_Environment);
509     Объявляет — const float3 SampleTranslatedWorldPosition = TranslatedWorldPosition + SampleBias;
510     Объявляет — const float3 SampleTranslatedLightPosition = SampleTranslatedWorldPosition + L * MaxSearchDistance;
513     Объявляет — const FHairTraversalResult Result = InternalComputeHairCountVoxel(NodeDesc, SampleTranslatedWorldPosition, SampleTranslatedLightPosition, 1, 0, MaxSearchDistance, PixelRadius, true, bDebugEnabled);
514     Записывает в Transmittance значение GetHairTransmittanceOnly(InitHairTransmittanceMask(Result.HairCount, Result.Visibility), GBuffer, SinLightAngle, View.HairScatteringLUTTexture, HairScatteringLUTSampler)
515     Записывает в Visibility значение Result.Visibility
520     Ветка препроцессора — #if 0
522       Объявляет — FHairAverageEnergy Energy = SampleHairEnergyLUT(HairEnergyLUTTexture, HairScatteringLUTSampler, GBuffer.BaseColor, GBuffer.Roughness, SinViewAngle);
523       Обновляет ColorR.rgb операцией *= с (Energy.A_TRT + Energy.A_R) * Transmittance.xyz * Visibility
528     Ветка препроцессора — #if 1
530       Объявляет — FHairTransmittanceData TransmittanceData = InitHairStrandsTransmittanceData();
531       Записывает в TransmittanceData.OpaqueVisibility значение Visibility
532       Записывает в TransmittanceData.GlobalScattering значение Transmittance
533       Записывает в TransmittanceData.ScatteringComponent значение (View.HairComponents & HAIR_COMPONENT_R) | (View.HairComponents & HAIR_COMPONENT_TRT) | HAIR_COMPONENT_MULTISCATTER
535       Объявляет — const float Area = 0.2;
536       Объявляет — const float BackLit = 0;
537       Обновляет ColorR.rgb операцией *= с HairShading(GBuffer, L, V, T, 1, TransmittanceData, BackLit, Area, uint2(0, 0)) * Visibility
548 Объявляет — float3 ColorTT = 0;
549 Ветка препроцессора — #if ADHOC_SAMPLING_TT
550   Если (View.HairComponents & HAIR_COMPONENT_TT)
552     Объявляет — const float3 L = -V;
553     Объявляет — const float SinLightAngle = dot(L, T);
554     Объявляет — const float SinViewAngle = dot(V, T);
556     Объявляет — const float GGXRoughness = HairToGGXRoughness_TT(GBuffer.Roughness);
557     Обновляет ColorTT.rgb операцией += с View.PreExposure * GatherRadiance(L, GGXRoughness, PixelPosition, PixelSceneDepth, TranslatedWorldPosition)
561     Объявляет — float3 Transmittance = 1;
562     Объявляет — float Visibility = 1;
564     Объявляет — const float3 SampleBias = ComputePositionBias(L, VoxelOffset, NodeDesc.VoxelWorldSize, VirtualVoxel.DepthBiasScale_Environment);
565     Объявляет — const float3 SampleTranslatedWorldPosition = TranslatedWorldPosition + SampleBias;
566     Объявляет — const float3 SampleTranslatedLightPosition = SampleTranslatedWorldPosition + L * MaxSearchDistance;
570     Объявляет — const float DistanceThresholdTT = 100000;
571     Объявляет — FHairTraversalResult Result;
572     Если (bHairUseViewHairCount)
574       Записывает в Result.HairCount значение HairCountTexture.Load(uint3(SvPosition.xy, 0)) * max(TransmissionDensityScaleFactor, 0)
575       Записывает в Result.Visibility значение 1
577     Иначе
579       Записывает в Result значение InternalComputeHairCountVoxel(NodeDesc, SampleTranslatedWorldPosition, SampleTranslatedLightPosition, TransmissionDensityScaleFactor, 0, DistanceThresholdTT, PixelRadius, false, bDebugEnabled)
581     Записывает в Transmittance значение GetHairTransmittanceOnly(Result.HairCount, Result.Visibility, GBuffer, SinLightAngle, View.HairScatteringLUTTexture, HairScatteringLUTSampler)
582     Записывает в Visibility значение Result.Visibility
586     Ветка препроцессора — #if 0
588       Объявляет — Error the Transmittance.w does not contain the correct hair count when we hit opaque geometry: TODO const uint HairComponent = HAIR_COMPONENT_TT | HAIR_COMPONENT_LS | HAIR_COMPONENT_GS;
590       Объявляет — const FHairTransmittanceData TransmittanceData = GetHairTransmittance(V, L, GBuffer, Transmittance, View.HairScatteringLUTTexture, HairScatteringLUTSampler, HairComponent);
591       Объявляет — const float Area = 0.2;
592       Обновляет ColorTT.rgb операцией *= с HairShading(GBuffer, L, V, T, 1, TransmittanceData, 1, Area, uint2(0, 0)) * Visibility
597     Ветка препроцессора — #if 1
599       Объявляет — const float Backlit = GBuffer.CustomData.z;
600       Объявляет — FHairAverageEnergy Energy = SampleHairEnergyLUT(HairEnergyLUTTexture, HairScatteringLUTSampler, GBuffer.BaseColor, GBuffer.Roughness, SinViewAngle);
601       Обновляет ColorTT.rgb операцией *= с Energy.A_TT * Transmittance * Visibility * Backlit
606     Ветка препроцессора — #if 0
608       Объявляет — FHairTransmittanceData TransmittanceData = InitHairStrandsTransmittanceData();
609       Записывает в TransmittanceData.MultipleScattering значение 1
610       Записывает в TransmittanceData.GlobalScattering значение Transmittance.xyz
611       Записывает в TransmittanceData.LocalScattering значение 0
612       Записывает в TransmittanceData.ScatteringComponent значение HAIR_COMPONENT_TT | HAIR_COMPONENT_MULTISCATTER
614       Объявляет — const float Area = 0.2;
615       Обновляет ColorTT.rgb операцией *= с HairShading(GBuffer, L, V, T, 1, TransmittanceData, 0, Area, uint2(0, 0)) * Visibility
621 Объявляет — const float3 Color = ColorR + ColorTT + ColorMS;
624 Возвращает -min(-Color.rgb, 0.0)
```

<a id="sym-920789"></a>

## ReflectionEnvironmentUniformSampling

Shaders/Private/HairStrands/HairStrandsEnvironmentLighting.usf, строка 632 · function

```
float3 ReflectionEnvironmentUniformSampling(FGBufferData GBuffer,float2 ScreenPosition,float2 SvPosition,uint HairControlPointId,uint MacroGroupId,bool bDebugEnabled)
```

AST · строки 632–734

```
640 Объявляет — const float3 TranslatedWorldPosition = mul(float4(GetScreenPositionForProjectionType(ScreenPosition, GBuffer.Depth), GBuffer.Depth, 1), PrimaryView.ScreenToTranslatedWorld).xyz;
641 Объявляет — const float3 CameraToPixel = GetCameraVectorFromTranslatedWorldPosition(TranslatedWorldPosition);
642 Объявляет — const uint2 PixelPosition = SvPosition - ResolvedView.ViewRectMin.xy;
643 Объявляет — const float PixelSceneDepth = GBuffer.Depth;
644 Объявляет — const float PixelRadius = ConvertGivenDepthRadiusForProjectionType(VirtualVoxel.HairCoveragePixelRadiusAtDepth1, PixelSceneDepth);
646 Объявляет — const float3 V = -CameraToPixel;
647 Объявляет — const float3 T = GBuffer.WorldNormal;
650 Объявляет — const float MaxSearchDistance = HairDistanceThreshold;
651 Объявляет — const uint SampleCount = max(MultipleScatterSampleCount, uint(1));
653 Ветка препроцессора — #if PERMUTATION_DEBUG
654   Объявляет — uint SampleOffset = 0;
655   Если (bDebugEnabled)
657     Записывает в SampleOffset значение AddShadingPoint(GBuffer, V, SampleCount)
661 Объявляет — const FVirtualVoxelNodeDesc NodeDesc = UnpackVoxelNode(VirtualVoxel.NodeDescBuffer[MacroGroupId], VirtualVoxel.PageResolution);
663 Объявляет — float3 AccLighting = 0;
664 Цикл — for (uint SampleIt = 0; SampleIt < SampleCount; ++SampleIt)
666   Ветка препроцессора — #if USE_BLUE_NOISE
667     Объявляет — const float4 Random4 = GetHairBlueNoiseJitter(PixelPosition, SampleIt, SampleCount, View.StateFrameIndexMod8);
668     Ветка препроцессора — #else
669       Объявляет — const float4 Random4 = ComputeRandom4(PixelPosition, SampleIt, SampleCount, View.StateFrameIndexMod8);
673   Объявляет — const float3 SampleL = UniformSampleSphere(frac(Random4.xy)).xyz;
674   Объявляет — const float3 SampleBias = ComputePositionBias(SampleL, Random4.z * SampleL, NodeDesc.VoxelWorldSize, VirtualVoxel.DepthBiasScale_Environment);
676   Объявляет — const float3 SampleTranslatedWorldPosition = TranslatedWorldPosition + SampleBias;
677   Объявляет — const float3 SampleTranslatedLightPosition = SampleTranslatedWorldPosition + SampleL * MaxSearchDistance;
679   Ветка препроцессора — #if PERMUTATION_DEBUG
680     Если (bDebugEnabled)
682       Вызывает AddSample(SampleOffset, SampleIt, SampleL, 1)
686   Объявляет — const float SinLightAngle = dot(SampleL, T);
687   Объявляет — FHairTraversalResult Result = InternalComputeHairCountVoxel( NodeDesc, SampleTranslatedWorldPosition, SampleTranslatedLightPosition, 1, 0, MaxSearchDistance, PixelRadius, true, false/*bDebugEnabled*/);
698   Объявляет — FHairTransmittanceData TransmittanceData = GetHairTransmittance( V, SampleL, GBuffer, InitHairTransmittanceMask(Result.HairCount, Result.Visibility), View.HairScatteringLUTTexture, HairScatteringLUTSampler, View.HairComponents);
707   Если (Result.Visibility > 0 && bScreenTrace)
709     Обновляет Result.Visibility операцией *= с GetRayVisibility(TranslatedWorldPosition, PixelSceneDepth, SampleL, PixelPosition, SampleIt, SampleCount, VirtualVoxel.JitterMode > 0)
712   Объявляет — const float Area = 0;
713   Объявляет — const float Backlit = 1;
714   Объявляет — const float RoughnessBias = 0.1f;
715   Обновляет AccLighting операцией += с HairShading(GBuffer, SampleL, V, T, 1, TransmittanceData, Backlit, Area, uint2(0, 0)) * Result.Visibility * GatherRadiance(SampleL, RoughnessBias, PixelPosition, PixelSceneDepth, TranslatedWorldPosition)
720   Ветка препроцессора — #if PERMUTATION_DEBUG
721     Если (bDebugEnabled)
723       Вызывает AddLineTWS(SampleTranslatedWorldPosition, SampleTranslatedLightPosition, float4(1, 0, 1, 1), float4(1, 0, 1, 1))
727 Объявляет — const float SphereInt = 4 * PI;
728 Объявляет — float3 FinalColor = SphereInt * AccLighting / SampleCount;
730 Обновляет FinalColor операцией *= с View.PreExposure
733 Возвращает -min(-FinalColor, 0.0)
```

<a id="sym-920790"></a>

## ReflectionEnvironmentSH

Shaders/Private/HairStrands/HairStrandsEnvironmentLighting.usf, строка 742 · function

```
float3 ReflectionEnvironmentSH(FGBufferData GBuffer,float2 ScreenPosition,float2 SvPosition,uint HairControlPointId,uint MacroGroupId,bool bDebugEnabled)
```

AST · строки 742–811

```
750 Объявляет — const float3 TranslatedWorldPosition = mul(float4(GetScreenPositionForProjectionType(ScreenPosition, GBuffer.Depth), GBuffer.Depth, 1), PrimaryView.ScreenToTranslatedWorld).xyz;
751 Объявляет — const float3 AbsoluteWorldPosition = TranslatedWorldPosition + DFHackToFloat(PrimaryView.WorldCameraOrigin);
752 Объявляет — const float3 CameraToPixel = GetCameraVectorFromTranslatedWorldPosition(TranslatedWorldPosition);
753 Объявляет — const float3 V = -CameraToPixel;
755 Ветка препроцессора — #if PERMUTATION_LUMEN
756   Объявляет — const float3 T = GBuffer.WorldNormal;
757   Объявляет — const float3 N = T;
758   Объявляет — const float3 L = normalize(V - N * dot(V, N));
760   Объявляет — FHairTransmittanceData TransmittanceData = GetHairTransmittance( V, L, GBuffer, InitHairTransmittanceMask(), View.HairScatteringLUTTexture, HairScatteringLUTSampler, View.HairComponents);
771   Объявляет — const float3 IndirectDiffuseColor = min(1.f, PI * HairShading(GBuffer, L, V, N, 1/*Shadow*/, TransmittanceData, 0.f /*Backlit*/, 0.2/*Area*/, uint2(0, 0)/*Random*/));
776   Объявляет — float3 Lighting = 0;
779   Объявляет — const uint2 PixelPosition = SvPosition - ResolvedView.ViewRectMin.xy;
780   Записывает в Lighting значение View.PreExposure * GatherRadiance(L, GBuffer.Roughness, PixelPosition, GBuffer.Depth, TranslatedWorldPosition) * IndirectDiffuseColor
783   Если (bScreenTrace)
785     Обновляет Lighting операцией *= с GetRayVisibility(TranslatedWorldPosition, GBuffer.Depth, L, SvPosition, 0, 1, VirtualVoxel.JitterMode > 0)
788   Ветка препроцессора — #else // PERMUTATION_LUMEN
789     Объявляет — const float AmbientOcclusion = 1.0f;
790     Объявляет — const float3 BentNormal = GBuffer.WorldNormal;
791     Объявляет — const float3 DiffuseColor = GBuffer.BaseColor;
792     Объявляет — const float2 BufferUV = SvPosition * View.BufferSizeAndInvSize.zw;
794     Объявляет — float3 Lighting = 0;
797     Если (bDynamicSkyLight)
799       Обновляет Lighting операцией += с SkyLightDiffuse(GBuffer, AmbientOcclusion, BufferUV, ScreenPosition, BentNormal, DiffuseColor)
803     Если (bHasStaticLighting)
805       Обновляет Lighting операцией += с GetStaticLighting(GBuffer, V, AbsoluteWorldPosition)
810 Возвращает -min(-Lighting, 0.0)
```

<a id="sym-920791"></a>

## ComputeThinTransmission

Shaders/Private/HairStrands/HairStrandsEnvironmentLighting.usf, строка 820 · function

```
float3 ComputeThinTransmission(FGBufferData GBuffer,float2 ScreenPosition,float2 SvPosition,uint HairControlPointId)
```

AST · строки 820–844

```
822 Объявляет — const float3 TranslatedWorldPosition = mul(float4(GetScreenPositionForProjectionType(ScreenPosition, GBuffer.Depth), GBuffer.Depth, 1), PrimaryView.ScreenToTranslatedWorld).xyz;
823 Объявляет — const float3 CameraToPixel = GetCameraVectorFromTranslatedWorldPosition(TranslatedWorldPosition);
824 Объявляет — const uint2 PixelPosition = SvPosition - ResolvedView.ViewRectMin.xy;
826 Объявляет — const float3 V = -CameraToPixel;
827 Объявляет — const float3 T = GBuffer.WorldNormal;
829 Объявляет — const float PixelCoverage = min(HairStrands.HairCoverageTexture.Load(uint3(PixelPosition, 0)), 1);
833 Объявляет — const float4 OccludedLuminance = SceneColorTexture.Load(uint3(PixelPosition, 0));
834 Объявляет — const float4 Luminance = OccludedLuminance / PixelCoverage;
837 Объявляет — const float SinViewAngle = dot(T, V);
838 Объявляет — const FHairAverageScattering Energy = SampleHairLUT(View.HairScatteringLUTTexture, HairScatteringLUTSampler, GBuffer.BaseColor, GBuffer.Roughness, SinViewAngle);
839 Объявляет — float3 FinalColor = Energy.A_front * Luminance.xyz * PixelCoverage;
843 Возвращает -min(-FinalColor, 0.0)
```

<a id="sym-920792"></a>

## HairToGGXRoughness_R

Shaders/Private/HairStrands/HairStrandsEnvironmentLightingCommon.ush, строка 8 · function

```
float HairToGGXRoughness_R(float R_Roughness)
```

AST · строки 8–12

```
10 Объявляет — const float X = saturate(R_Roughness) - 0.51f;
11 Возвращает clamp(X, 0.1f, 1)
```

<a id="sym-920793"></a>

## HairToGGXRoughness_TRT

Shaders/Private/HairStrands/HairStrandsEnvironmentLightingCommon.ush, строка 14 · function

```
float HairToGGXRoughness_TRT(float R_Roughness)
```

AST · строки 14–28

```
16 Объявляет — const float X = saturate(R_Roughness);
17 Объявляет — const float X2 = X * X;
18 Объявляет — const float X3 = X2 * X;
19 Объявляет — const float X4 = X2 * X2;
21 Объявляет — const float A = -0.207704f;
22 Объявляет — const float B = 6.95267f;
23 Объявляет — const float C = -10.1783f;
24 Объявляет — const float D = 4.24751f;
25 Объявляет — const float F = 3.37235f;
26 Объявляет — const float G = -1.96947f;
27 Возвращает (A * X + B * X2 + C * X3 + D * X4) / (G * X + F * X2)
```

<a id="sym-920794"></a>

## HairToGGXRoughness_TT

Shaders/Private/HairStrands/HairStrandsEnvironmentLightingCommon.ush, строка 30 · function

```
float HairToGGXRoughness_TT(float TT_Roughness)
```

AST · строки 30–41

```
32 Объявляет — const float X = saturate(TT_Roughness);
33 Объявляет — const float X2 = X * X;
34 Объявляет — const float X3 = X2 * X;
36 Объявляет — const float A = 0.70505f;
37 Объявляет — const float B = -0.117104f;
38 Объявляет — const float C = 0.0259047f;
40 Возвращает A * X + B * X2 + C * X3
```

<a id="sym-920795"></a>

## ComputeRandom4

Shaders/Private/HairStrands/HairStrandsEnvironmentLightingCommon.ush, строка 43 · function

```
float4 ComputeRandom4(uint2 PixelPosition,uint SampleIt,uint SampleCount,uint FrameIdMod8)
```

AST · строки 43–51

```
46 Объявляет — const uint2 Seed0 = Rand3DPCG16(int3(PixelPosition, FrameIdMod8)).xy;
47 Объявляет — const uint2 Seed1 = Rand3DPCG16(int3(PixelPosition + 17, FrameIdMod8)).xy;
48 Возвращает float4( Hammersley16(SampleIt, SampleCount, Seed0), Hammersley16(SampleIt, SampleCount, Seed1))
```

<a id="sym-920796"></a>

## ComputePositionBias

Shaders/Private/HairStrands/HairStrandsEnvironmentLightingCommon.ush, строка 55 · function

```
float3 ComputePositionBias(float3 SampleDirection,float3 SampleOffset,float VoxelWorldSize,float DepthBiasScale)
```

AST · строки 55–60

```
57 Объявляет — const float3 Bias_Constant = SampleOffset;
58 Объявляет — const float3 Bias_Directional = SampleDirection * DepthBiasScale;
59 Возвращает VoxelWorldSize * (Bias_Constant + Bias_Directional)
```

<a id="sym-920797"></a>

## EvaluateEnvHair

Shaders/Private/HairStrands/HairStrandsEnvironmentLightingCommon.ush, строка 72 · function

```
float3 EvaluateEnvHair(FGBufferData GBuffer,float3 V,float3 N,inout float3 OutL)
```

AST · строки 72–92

```
74 Объявляет — const float Shadow = 1;
75 Объявляет — const float Backlit = 0;
76 Объявляет — const float Area = 0.2f;
77 Объявляет — const uint2 Random = uint2(0, 0);
82 Записывает в OutL значение normalize(V - N * dot(V, N))
84 Объявляет — FHairTransmittanceData TransmittanceData = InitHairTransmittanceData(true);
85 Ветка препроцессора — #if USE_HAIR_COMPLEX_TRANSMITTANCE
86   Если (ShouldUseHairComplexTransmittance(GBuffer))
88     Записывает в TransmittanceData значение EvaluateDualScattering(GBuffer, V, OutL.xyz)
91 Возвращает min(1.f, 2 * PI * HairShading(GBuffer, OutL, V, N, Shadow, TransmittanceData, Backlit, Area, Random))
```

<a id="sym-920798"></a>

## Initialize3x3

Shaders/Private/HairStrands/HairStrandsFollicleMask.usf, строка 138 · function

```
Gaussian3x3 Initialize3x3()
```

AST · строки 138–149

```
140 Объявляет — Gaussian3x3 O;
141 Записывает в O.Weight[0] значение 1.0
141 Записывает в O.Weight[1] значение 2.0
141 Записывает в O.Weight[2] значение 1.0
142 Записывает в O.Weight[3] значение 2.0
142 Записывает в O.Weight[4] значение 4.0
142 Записывает в O.Weight[5] значение 2.0
143 Записывает в O.Weight[6] значение 1.0
143 Записывает в O.Weight[7] значение 2.0
143 Записывает в O.Weight[8] значение 1.0
145 Записывает в O.Offset значение 1
146 Записывает в O.Width значение 3
148 Возвращает O
```

<a id="sym-920799"></a>

## Initialize5x5

Shaders/Private/HairStrands/HairStrandsFollicleMask.usf, строка 158 · function

```
Gaussian5x5 Initialize5x5()
```

AST · строки 158–170

```
160 Объявляет — Gaussian5x5 O;
161 Записывает в O.Weight[0] значение 1
161 Записывает в O.Weight[1] значение 4
161 Записывает в O.Weight[2] значение 7
161 Записывает в O.Weight[3] значение 4
161 Записывает в O.Weight[4] значение 1
162 Записывает в O.Weight[5] значение 4
162 Записывает в O.Weight[6] значение 16
162 Записывает в O.Weight[7] значение 26
162 Записывает в O.Weight[8] значение 16
162 Записывает в O.Weight[9] значение 4
163 Записывает в O.Weight[10] значение 7
163 Записывает в O.Weight[11] значение 26
163 Записывает в O.Weight[12] значение 41
163 Записывает в O.Weight[13] значение 26
163 Записывает в O.Weight[14] значение 7
164 Записывает в O.Weight[15] значение 4
164 Записывает в O.Weight[16] значение 16
164 Записывает в O.Weight[17] значение 26
164 Записывает в O.Weight[18] значение 16
164 Записывает в O.Weight[19] значение 4
165 Записывает в O.Weight[20] значение 1
165 Записывает в O.Weight[21] значение 4
165 Записывает в O.Weight[22] значение 7
165 Записывает в O.Weight[23] значение 4
165 Записывает в O.Weight[24] значение 1
167 Записывает в O.Offset значение 2
168 Записывает в O.Width значение 5
169 Возвращает O
```

<a id="sym-920800"></a>

## NDCToPixelCoord

Shaders/Private/HairStrands/HairStrandsForwardCulling.usf, строка 37 · function

```
float3 NDCToPixelCoord(float4 InDC)
```

AST · строки 37–42

```
39 Объявляет — const float3 NDC = InDC.xyz / InDC.w;
40 Объявляет — float2 UV = NDC.xy * ResolvedView.ScreenPositionScaleBias.xy + ResolvedView.ScreenPositionScaleBias.wz;
41 Возвращает float3(UV * OutputResolution, NDC.z)
```

<a id="sym-920801"></a>

## IsViewportVisible

Shaders/Private/HairStrands/HairStrandsForwardCulling.usf, строка 45 · function

```
bool IsViewportVisible(inout float4 P0,inout float4 P1)
```

AST с фрагментами · строки 45–81

```
47 Объявляет — float2 T = float2(0.0f, 1.0f);
48 Объявляет — bool bIsRemoved = P0.w < 0.0f && P1.w < 0.0f;
50 Объявляет — bool bSign = false;
52 Объявляет — UNROLL for (uint PlaneIdx = 0;
53 Операция — PlaneIdx < 6
53 Фрагмент с неоднозначным синтаксисом — ++PlaneIdx)
56 Записывает в bSign значение !bSign
57 Объявляет — const uint CompIdx = PlaneIdx / 2;
58 Объявляет — const float Sign = bSign ? 1.0f : -1.0f;
59 Объявляет — const float WFactor = PlaneIdx != 4 ? 1.0f : 0.0f;
60 Объявляет — const float2 BC = WFactor * float2(P0.w, P1.w) + Sign * float2(P0[CompIdx], P1[CompIdx]);
62 Объявляет — float Num = BC.x;
63 Объявляет — float Denom = BC.x - BC.y;
64 Записывает в bIsRemoved значение bIsRemoved || (BC.x < 0.0f && BC.y < 0.0f)
65 Объявляет — float Alpha = Num / Denom;
70 Если (Denom < 0.0f)
72   Записывает в T.x значение max(T.x, Alpha)
74 Иначе
76   Записывает в T.y значение min(T.y, Alpha)
80 Возвращает !bIsRemoved
```

<a id="sym-920802"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardCulling.usf, строка 99 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920803"></a>

## InterlockedAdd

Shaders/Private/HairStrands/HairStrandsForwardCulling.usf, строка 156 · prototype

```
InterlockedAdd(s_ValidSegmentCount,VisiblePointCount,PrimWriteOffset)
```

Вхождение вызова · строки 156–156

```
156 В теле другой функции вызывается InterlockedAdd(s_ValidSegmentCount, VisiblePointCount, PrimWriteOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920804"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardCulling.usf, строка 158 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920805"></a>

## InterlockedAdd

Shaders/Private/HairStrands/HairStrandsForwardCulling.usf, строка 163 · prototype

```
InterlockedAdd(RWCounter[0],s_ValidSegmentCount,s_WriteOffset)
```

Вхождение вызова · строки 163–163

```
163 В теле другой функции вызывается InterlockedAdd(RWCounter[0], s_ValidSegmentCount, s_WriteOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920806"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardCulling.usf, строка 165 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920807"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardCulling.usf, строка 253 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920808"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardCulling.usf, строка 312 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920809"></a>

## InterlockedAdd

Shaders/Private/HairStrands/HairStrandsForwardCulling.usf, строка 317 · prototype

```
InterlockedAdd(RWCounter[0],s_ValidSegmentCount,s_WriteOffset)
```

Вхождение вызова · строки 317–317

```
317 В теле другой функции вызывается InterlockedAdd(RWCounter[0], s_ValidSegmentCount, s_WriteOffset). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920810"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardCulling.usf, строка 319 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920811"></a>

## PackTileCoord

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 18 · function

```
uint PackTileCoord(uint2 In)
```

AST · строки 18–21

```
20 Возвращает (In.x & 0xffff) | ((In.y & 0xffff) << 16)
```

<a id="sym-920812"></a>

## UnpackTileCoord

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 23 · function

```
uint2 UnpackTileCoord(uint In)
```

AST · строки 23–26

```
25 Возвращает uint2(In & 0xffff, (In >> 16) & 0xffff)
```

<a id="sym-920813"></a>

## PackDepth

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 28 · function

```
uint PackDepth(float In)
```

Возвращает результат asuint с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает asuint(In)
```

<a id="sym-920814"></a>

## UnpackDepth

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 33 · function

```
float UnpackDepth(uint In)
```

Возвращает результат asfloat с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает asfloat(In)
```

<a id="sym-920815"></a>

## PackDepthRange

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 44 · function

```
uint PackDepthRange(FDepthRange In)
```

Возвращает результат PackFloat2ToUInt с аргументами In.MinZ, In.MaxZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает PackFloat2ToUInt(In.MinZ, In.MaxZ)
```

<a id="sym-920816"></a>

## UnpackDepthRange

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 49 · function

```
FDepthRange UnpackDepthRange(uint In)
```

AST · строки 49–56

```
51 Объявляет — FDepthRange Out;
52 Объявляет — const float2 D = UnpackFloat2FromUInt(In);
53 Записывает в Out.MinZ значение D.x
54 Записывает в Out.MaxZ значение D.y
55 Возвращает Out
```

<a id="sym-920817"></a>

## PackWork

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 58 · function

```
uint PackWork(uint InTileIndex,uint InTileCount)
```

AST · строки 58–61

```
60 Возвращает InTileIndex | (InTileCount << 16)
```

<a id="sym-920818"></a>

## UnpackWork

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 63 · function

```
uint2 UnpackWork(uint In)
```

Возвращает результат uint2 с аргументами In & 0xFFFF, In >> 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает uint2(In & 0xFFFF, In >> 16)
```

<a id="sym-920819"></a>

## LinearTo2D_Common

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 84 · function

```
uint2 LinearTo2D_Common(uint In,uint InTileSize,float InRcpTileSize)
```

AST · строки 84–95

```
86 Объявляет — uint2 Out;
87 Ветка препроцессора — #if 0
88   Записывает в Out.y значение (In + 0.5f) * InRcpTileSize
89   Записывает в Out.x значение In - (Out.y * InTileSize)
90   Ветка препроцессора — #else
91     Записывает в Out.x значение In%InTileSize
92     Записывает в Out.y значение In/InTileSize
94 Возвращает Out
```

<a id="sym-920820"></a>

## LinearTo2D_Bin

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 97 · function

```
uint2 LinearTo2D_Bin(uint In)
```

Возвращает результат LinearTo2D_Common с аргументами In, BIN_TILE_SIZE, BIN_RCP_TILE_SIZE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает LinearTo2D_Common(In, BIN_TILE_SIZE, BIN_RCP_TILE_SIZE)
```

<a id="sym-920821"></a>

## LinearTo2D_Raster

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 98 · function

```
uint2 LinearTo2D_Raster(uint In)
```

Возвращает результат LinearTo2D_Common с аргументами In, RASTER_TILE_SIZE, RASTER_RCP_TILE_SIZE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает LinearTo2D_Common(In, RASTER_TILE_SIZE, RASTER_RCP_TILE_SIZE)
```

<a id="sym-920822"></a>

## DDACreateContext

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 114 · function

```
FDDAContext DDACreateContext(float2 RayStart,float2 RayDir)
```

AST · строки 114–125

```
116 Объявляет — const float2 RayDirRcp = 1.0f / RayDir;
118 Объявляет — FDDAContext Context;
119 Записывает в Context.Coord значение floor(RayStart)
120 Записывает в Context.DeltaDist значение abs(RayDirRcp)
121 Записывает в Context.Step значение sign(RayDir)
122 Записывает в Context.SideDist значение (Context.Coord - RayStart + max(Context.Step, 0.0f)) * RayDirRcp
124 Возвращает Context
```

<a id="sym-920823"></a>

## DDAAdvance

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 127 · function

```
void DDAAdvance(inout FDDAContext Context)
```

AST · строки 127–139

```
129 Если (Context.SideDist.x < Context.SideDist.y)
131   Обновляет Context.SideDist.x операцией += с Context.DeltaDist.x
132   Обновляет Context.Coord.x операцией += с Context.Step.x
134 Иначе
136   Обновляет Context.SideDist.y операцией += с Context.DeltaDist.y
137   Обновляет Context.Coord.y операцией += с Context.Step.y
```

<a id="sym-920824"></a>

## PackVisTileCoord

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 167 · function

```
uint PackVisTileCoord(uint2 In)
```

AST · строки 167–170

```
169 Возвращает (In.x & 0xff) | ((In.y & 0xff) << 8)
```

<a id="sym-920825"></a>

## UnpackVisTileCoord

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 172 · function

```
uint2 UnpackVisTileCoord(uint In)
```

AST · строки 172–175

```
174 Возвращает uint2(In & 0xff, (In >> 8) & 0xff)
```

<a id="sym-920826"></a>

## LoadOutVisTileData

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 177 · function

```
uint LoadOutVisTileData(RWByteAddressBuffer OutBuffer,uint Index,uint VTEntry)
```

Возвращает результат OutBuffer.Load с аргументами Index * VT_SIZE * 4 + VTEntry * 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–181

```
180 Возвращает OutBuffer.Load(Index * VT_SIZE * 4 + VTEntry * 4)
```

<a id="sym-920827"></a>

## StoreOutVisTileData

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 183 · function

```
void StoreOutVisTileData(RWByteAddressBuffer OutBuffer,uint Index,uint VTEntry,uint Value)
```

Передаёт управление OutBuffer.Store с аргументами Index * VT_SIZE * 4 + VTEntry * 4, Value. Сам вызов записан как отдельная инструкция.

AST · строки 183–187

```
186 Вызывает OutBuffer.Store(Index * VT_SIZE * 4 + VTEntry * 4, Value)
```

<a id="sym-920828"></a>

## LoadVisTileData

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 189 · function

```
uint LoadVisTileData(ByteAddressBuffer InBuffer,uint Index,uint VTEntry)
```

Возвращает результат InBuffer.Load с аргументами Index * VT_SIZE * 4 + VTEntry * 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает InBuffer.Load(Index * VT_SIZE * 4 + VTEntry * 4)
```

<a id="sym-920829"></a>

## Transparent

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 196 · function

```
float4 Transparent(float4 Color)
```

Возвращает результат float4 с аргументами Color.xyz, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает float4(Color.xyz, 0.5f)
```

<a id="sym-920830"></a>

## GetControlPointCount

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 220 · function

```
uint GetControlPointCount()
```

Возвращает результат индексирования ControlPointCount значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа ControlPointCount.

AST · строки 220–223

```
222 Возвращает ControlPointCount[0]
```

<a id="sym-920831"></a>

## UnpackHairControlPoint

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 226 · function

```
FHairControlPoint UnpackHairControlPoint(uint InPrimId)
```

AST · строки 226–240

```
228 Объявляет — const float4 Packed = ControlPoints[InPrimId];
229 Объявляет — const uint W = asuint(Packed.w);
230 Объявляет — const float R = f16tof32(W & 0xFFFF);
231 Объявляет — const float U = ((W >> 16) & 0xFF) * (1.f / 255.f);
232 Объявляет — const uint T = (W >> 24) & 0x3;
234 Объявляет — FHairControlPoint Out;
235 Записывает в Out.Position значение Packed.xyz
236 Записывает в Out.WorldRadius значение R
237 Записывает в Out.UCoord значение U
238 Записывает в Out.Type значение T
239 Возвращает Out
```

<a id="sym-920832"></a>

## NDCToPixelCoord

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 246 · function

```
float3 NDCToPixelCoord(float4 InDC)
```

AST · строки 246–251

```
248 Объявляет — const float3 NDC = InDC.xyz / InDC.w;
249 Объявляет — float2 UV = NDC.xy * ResolvedView.ScreenPositionScaleBias.xy + ResolvedView.ScreenPositionScaleBias.wz;
250 Возвращает float3(UV * OutputResolution, NDC.z)
```

<a id="sym-920833"></a>

## CalcHomogenousPos

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 253 · function

```
void CalcHomogenousPos(in uint PrimId,out float4 HP,out uint Type)
```

AST · строки 253–260

```
255 Объявляет — const FHairControlPoint CP = UnpackHairControlPoint(PrimId);
257 Объявляет — const float3 WP = CP.Position;
258 Записывает в HP значение mul(float4(WP, 1.0f), DFHackToFloat(PrimaryView.WorldToClip))
259 Записывает в Type значение CP.Type
```

<a id="sym-920834"></a>

## CalcHomogenousPosAndRad

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 262 · function

```
void CalcHomogenousPosAndRad(in uint PrimId,out float4 HP,out float Rad,out uint Type)
```

AST · строки 262–270

```
264 Объявляет — const FHairControlPoint CP = UnpackHairControlPoint(PrimId);
266 Объявляет — const float3 WP = CP.Position;
267 Записывает в HP значение mul(float4(WP, 1.0f), DFHackToFloat(PrimaryView.WorldToClip))
268 Записывает в Rad значение CP.WorldRadius
269 Записывает в Type значение CP.Type
```

<a id="sym-920835"></a>

## ComputeLerpAlpha

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 272 · function

```
float ComputeLerpAlpha(int2 Coord,float2 P0,float2 P1,float SegmentLenSqRcp)
```

AST · строки 272–282

```
279 Объявляет — const float2 P = Coord + 0.5f;
280 Объявляет — const float Alpha = saturate(dot(P - P0, P1 - P0) * SegmentLenSqRcp);
281 Возвращает Alpha
```

<a id="sym-920836"></a>

## ComputePerspectiveCorrectRadius

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 284 · function

```
float ComputePerspectiveCorrectRadius(float Rad0,float Rad1,float Alpha,float RcpW0,float RcpW1)
```

AST · строки 284–294

```
289 Объявляет — const float LerpedRcpW = lerp(RcpW0, RcpW1, Alpha);
290 Объявляет — const float PerspectiveAlpha = (Alpha * RcpW1) / LerpedRcpW;
292 Объявляет — const float Rad = lerp(Rad0, Rad1, PerspectiveAlpha) * LerpedRcpW;
293 Возвращает Rad
```

<a id="sym-920837"></a>

## BlinnLineClipping

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 297 · function

```
bool BlinnLineClipping(inout float4 P0,inout float4 P1)
```

AST с фрагментами · строки 297–341

```
299 Объявляет — float2 T = float2(0.0f, 1.0f);
300 Объявляет — bool bIsRemoved = P0.w < 0.0f && P1.w < 0.0f;
302 Объявляет — bool bSign = false;
304 Объявляет — UNROLL for (uint PlaneIdx = 0;
305 Операция — PlaneIdx < 6
305 Фрагмент с неоднозначным синтаксисом — ++PlaneIdx)
308 Записывает в bSign значение !bSign
309 Объявляет — const uint CompIdx = PlaneIdx / 2;
310 Объявляет — const float Sign = bSign ? 1.0f : -1.0f;
311 Объявляет — const float WFactor = PlaneIdx != 4 ? 1.0f : 0.0f;
312 Объявляет — const float2 BC = WFactor * float2(P0.w, P1.w) + Sign * float2(P0[CompIdx], P1[CompIdx]);
314 Объявляет — float Num = BC.x;
315 Объявляет — float Denom = BC.x - BC.y;
316 Записывает в bIsRemoved значение bIsRemoved || (BC.x < 0.0f && BC.y < 0.0f)
317 Объявляет — float Alpha = Num / Denom;
322 Если (Denom < 0.0f)
324   Записывает в T.x значение max(T.x, Alpha)
326 Иначе
328   Записывает в T.y значение min(T.y, Alpha)
332 Если (!bIsRemoved)
334   Объявляет — const float4 P0Clipped = lerp(P0, P1, T.x);
335   Объявляет — const float4 P1Clipped = lerp(P0, P1, T.y);
336   Записывает в P0 значение P0Clipped
337   Записывает в P1 значение P1Clipped
340 Возвращает !bIsRemoved
```

<a id="sym-920838"></a>

## ClipRaySegment

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 343 · function

```
bool ClipRaySegment(float2 AABBMin,float2 AABBMax,float4 P0,float4 P1,out float2 T,out bool2 bClipped)
```

AST · строки 343–381

```
345 Записывает в bClipped значение false
346 Записывает в T значение float2(0.0f, 1.0f)
347 Объявляет — const bool bP0Outside = any(P0.xy < AABBMin) || any(P0.xy > AABBMax);
348 Объявляет — const bool bP1Outside = any(P1.xy < AABBMin) || any(P1.xy > AABBMax);
349 Если (!bP0Outside && !bP1Outside)
351   Возвращает true
354 Объявляет — const float2 Origin = P0.xy;
355 Объявляет — const float2 Dir = P1.xy - P0.xy;
356 Объявляет — const float2 RcpDir = 1.0f / Dir;
358 Объявляет — const float2 T0 = (AABBMin - Origin) * RcpDir;
359 Объявляет — const float2 T1 = (AABBMax - Origin) * RcpDir;
361 Записывает в T.x значение max(min(T0.x, T1.x), min(T0.y, T1.y))
362 Записывает в T.y значение min(max(T0.x, T1.x), max(T0.y, T1.y))
365 Если (T.y < 0.0f || T.x > T.y || T.x > 1.f)
367   Записывает в bClipped значение true
368   Возвращает false
371 Если (bP0Outside && T.x > 0.0f && T.x < 1.0f)
373   Записывает в bClipped.x значение true
375 Если (bP1Outside && T.y > 0.0f && T.y < 1.0f)
377   Записывает в bClipped.y значение true
380 Возвращает true
```

<a id="sym-920839"></a>

## ClipRaySegment

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 383 · function

```
bool ClipRaySegment(float2 AABBMin,float2 AABBMax,inout float4 P0,inout float4 P1,inout float Rad0,inout float Rad1,inout float Alpha0,inout float Alpha1,out bool2 bClipped,out float2 T)
```

AST · строки 383–418

```
386 Объявляет — bool bIsValid = ClipRaySegment(AABBMin, AABBMax, P0, P1, T, bClipped);
388 Если (bIsValid)
390   Объявляет — const bool bP0Outside = any(P0.xy < AABBMin) || any(P0.xy > AABBMax);
391   Объявляет — const bool bP1Outside = any(P1.xy < AABBMin) || any(P1.xy > AABBMax);
393   Объявляет — float4 P0New = P0;
394   Объявляет — float4 P1New = P1;
395   Объявляет — float Rad0New = Rad0;
396   Объявляет — float Rad1New = Rad1;
397   Если (bP0Outside && T.x > 0.0f && T.x < 1.0f)
399     Записывает в Alpha0 значение T.x
400     Записывает в P0New значение lerp(P0, P1, T.x)
401     Записывает в Rad0New значение lerp(Rad0, Rad1, T.x)
402     Записывает в bClipped.x значение true
404   Если (bP1Outside && T.y > 0.0f && T.y < 1.0f)
406     Записывает в Alpha1 значение T.y
407     Записывает в P1New значение lerp(P0, P1, T.y)
408     Записывает в Rad1New значение lerp(Rad0, Rad1, T.y)
409     Записывает в bClipped.y значение true
411   Записывает в P0 значение P0New
412   Записывает в P1 значение P1New
413   Записывает в Rad0 значение Rad0New
414   Записывает в Rad1 значение Rad1New
417 Возвращает bIsValid
```

<a id="sym-920840"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 438 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920841"></a>

## WaveInterlockedMin

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 450 · prototype

```
WaveInterlockedMin(group_FurthestDepth,PackDepth (Depth))
```

[Одноимённые определения макроса](macros.md#macro-2042)

Комментарий исходника

```
Compute furthest depth inside this tile
```

<a id="sym-920842"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 454 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920843"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 504 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920844"></a>

## CalcHomogenousPos

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 539 · prototype

```
CalcHomogenousPos(PrimID,H0,Type)
```

Вхождение вызова · строки 539–539

```
539 В теле другой функции вызывается CalcHomogenousPos(PrimID, H0, Type). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920845"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 586 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920846"></a>

## InterlockedMin

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 608 · prototype

```
InterlockedMin(OutVisTileBinningGridMinZ[uint3 (TileCoord,SegmentCountLayerIdx)],MinZ)
```

Вхождение вызова · строки 608–608

```
608 В теле другой функции вызывается InterlockedMin(OutVisTileBinningGridMinZ[uint3(TileCoord, SegmentCountLayerIdx)], MinZ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920847"></a>

## InterlockedMax

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 609 · prototype

```
InterlockedMax(OutVisTileBinningGridMaxZ[uint3 (TileCoord,SegmentCountLayerIdx)],MaxZ)
```

Вхождение вызова · строки 609–609

```
609 В теле другой функции вызывается InterlockedMax(OutVisTileBinningGridMaxZ[uint3(TileCoord, SegmentCountLayerIdx)], MaxZ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920848"></a>

## DDAAdvance

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 644 · prototype

```
DDAAdvance(DDAContext)
```

Вхождение вызова · строки 644–644

```
644 В теле другой функции вызывается DDAAdvance(DDAContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920849"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 648 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920850"></a>

## StoreOutVisTileData

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 669 · prototype

```
StoreOutVisTileData(OutVisTileData,NewTile,VT_Coord,PackedTileCoord)
```

Вхождение вызова · строки 669–669

```
669 В теле другой функции вызывается StoreOutVisTileData(OutVisTileData, NewTile, VT_Coord, PackedTileCoord). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920851"></a>

## StoreOutVisTileData

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 674 · prototype

```
StoreOutVisTileData(OutVisTileData,NewTile,VT_MinMaxDepth,PackDepthRange (TileDepthRange))
```

Вхождение вызова · строки 674–674

```
674 В теле другой функции вызывается StoreOutVisTileData(OutVisTileData, NewTile, VT_MinMaxDepth, PackDepthRange(TileDepthRange)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920852"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 687 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920853"></a>

## DDAAdvance

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 731 · prototype

```
DDAAdvance(DDAContext)
```

Вхождение вызова · строки 731–731

```
731 В теле другой функции вызывается DDAAdvance(DDAContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920854"></a>

## GetDepthBinIndex

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 765 · function

```
uint GetDepthBinIndex(float InDepth)
```

AST · строки 765–773

```
768 Объявляет — const float MinDepth = UnpackDepth(group_MinZ);
769 Объявляет — const float MaxDepth = UnpackDepth(group_MaxZ);
770 Объявляет — const float InvDepthExtent = 1.f / max(MaxDepth - MinDepth, 1e-5f);
771 Объявляет — const uint DepthIt = clamp(saturate((InDepth - MinDepth) * InvDepthExtent) * COMPACTION_DEPTH_BUCKET, 0, COMPACTION_DEPTH_BUCKET - 1);
772 Возвращает (COMPACTION_DEPTH_BUCKET - 1) - DepthIt
```

<a id="sym-920855"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 794 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920856"></a>

## WaveInterlockedMax

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 824 · prototype

```
WaveInterlockedMax(group_MaxLDSTileIdx,TileIdx)
```

[Одноимённые определения макроса](macros.md#macro-2041)

<a id="sym-920857"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 829 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920858"></a>

## WaveInterlockedAdd

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 833 · prototype

```
WaveInterlockedAdd(group_TotalPrimCount,LocalPrimCount)
```

[Одноимённые определения макроса](macros.md#macro-2038)

Употребления имени в той же области · [строка 331](symbols-0926.md#sym-925377) · [строка 555](symbols-0926.md#sym-925425) · [строка 875](symbols-0926.md#sym-925543)

<a id="sym-920859"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 835 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920860"></a>

## InterlockedAdd

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 850 · prototype

```
InterlockedAdd(OutArgs[0],NumTilesToAllocate,FirstCompactedTile)
```

Вхождение вызова · строки 850–850

```
850 В теле другой функции вызывается InterlockedAdd(OutArgs[0], NumTilesToAllocate, FirstCompactedTile). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920861"></a>

## StoreOutVisTileData

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 864 · prototype

```
StoreOutVisTileData(OutData,CompactedTile,VT_PrimCount,PrimCount)
```

Вхождение вызова · строки 864–864

```
864 В теле другой функции вызывается StoreOutVisTileData(OutData, CompactedTile, VT_PrimCount, PrimCount). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920862"></a>

## StoreOutVisTileData

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 865 · prototype

```
StoreOutVisTileData(OutData,CompactedTile,VT_Coord,PackedCoord)
```

Вхождение вызова · строки 865–865

```
865 В теле другой функции вызывается StoreOutVisTileData(OutData, CompactedTile, VT_Coord, PackedCoord). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920863"></a>

## StoreOutVisTileData

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 870 · prototype

```
StoreOutVisTileData(OutData,CompactedTile,VT_MinMaxDepth,PackDepthRange (DepthRange))
```

Вхождение вызова · строки 870–870

```
870 В теле другой функции вызывается StoreOutVisTileData(OutData, CompactedTile, VT_MinMaxDepth, PackDepthRange(DepthRange)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920864"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 873 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920865"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 883 · prototype

```
Print(Ctx,TileCoord,FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920866"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 883 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 883–883

```
883 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920867"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 884 · prototype

```
Print(Ctx,TotalPrimCount,FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920868"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 884 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 884–884

```
884 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920869"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 885 · prototype

```
Print(Ctx,group_NumTiles,FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920870"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 885 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 885–885

```
885 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920871"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 886 · prototype

```
Print(Ctx,UnpackDepth (group_MinZ),FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920872"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 886 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 886–886

```
886 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920873"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 887 · prototype

```
Print(Ctx,UnpackDepth (group_MaxZ),FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920874"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 887 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 887–887

```
887 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920875"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 915 · prototype

```
Print(Ctx,Depth,FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920876"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 916 · prototype

```
Print(Ctx,BinIndex,FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920877"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 917 · prototype

```
Print(Ctx,UnpackDepth (group_MinZ),FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920878"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 918 · prototype

```
Print(Ctx,UnpackDepth (group_MaxZ),FontWhite)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920879"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 919 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 919–919

```
919 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920880"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 926 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920881"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 947 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 947–947

```
947 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920882"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 949 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 949–949

```
949 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920883"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 953 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920884"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 961 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920885"></a>

## ClearMask

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1074 · function

```
void ClearMask(uint2 In)
```

AST · строки 1074–1078

```
1076 Записывает в s_Mask[In.x][In.y] значение 0
```

<a id="sym-920886"></a>

## ReadMask

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1080 · function

```
uint ReadMask(uint2 In)
```

AST · строки 1080–1084

```
1082 Возвращает s_Mask[In.x][In.y]
```

<a id="sym-920887"></a>

## WriteMask

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1086 · function

```
void WriteMask(uint2 In,uint InValue)
```

Передаёт управление InterlockedOr с аргументами s_Mask[In.x][In.y], InValue. Сам вызов записан как отдельная инструкция.

AST · строки 1086–1090

```
1088 Вызывает InterlockedOr(s_Mask[In.x][In.y], InValue)
```

<a id="sym-920888"></a>

## PrintCoverage

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1093 · function

```
void PrintCoverage(inout FShaderPrintContext Ctx)
```

AST · строки 1093–1113

```
1095 Вызывает Print(Ctx, TEXT("Coverage"), FontWhite)
1096 Вызывает Newline(Ctx)
1097 Цикл — for (uint y = 0; y < RASTER_TILE_SIZE; ++y)
1099   Цикл — for (uint x = 0; x < RASTER_TILE_SIZE; ++x)
1101     Объявляет — const uint ValidSegments = ReadMask(uint2(x,y));
1102     Если (ValidSegments != 0)
1104       Вызывает Print(Ctx, TEXT("x "), FontGreen)
1106     Иначе
1108       Вызывает Print(Ctx, TEXT(". "), FontRed)
1111   Вызывает Newline(Ctx)
```

<a id="sym-920889"></a>

## PrintPixelMask

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1115 · function

```
void PrintPixelMask(inout FShaderPrintContext Ctx,uint InMask)
```

AST · строки 1115–1129

```
1117 Цикл — for (uint s = 0; s < RASTER_SEGMENT_COUNT; ++s)
1119   Объявляет — const bool bValid = ((1u<<s) & InMask) != 0u;
1120   Если (bValid)
1122     Вызывает Print(Ctx, TEXT("x"), FontGreen)
1124   Иначе
1126     Вызывает Print(Ctx, TEXT("."), FontRed)
```

<a id="sym-920890"></a>

## PrintOpaqueMask

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1131 · function

```
void PrintOpaqueMask(inout FShaderPrintContext Ctx,uint2 InOpaqueMask)
```

AST · строки 1131–1146

```
1133 Цикл — for (uint y = 0; y < RASTER_TILE_SIZE; ++y)
1134   Цикл — for (uint x = 0; x < RASTER_TILE_SIZE; ++x)
1136     Объявляет — const uint s = x + y * RASTER_TILE_SIZE;
1137     Объявляет — bool bValid = false;
1138     Если (s < 32)
1138       Записывает в bValid значение ((1u << s) & InOpaqueMask.x) != 0u
1139     Иначе
1139       Записывает в bValid значение ((1u << (s - 32)) & InOpaqueMask.y) != 0u
1141     Если (bValid)
1141       Вызывает Print(Ctx, TEXT("x "), FontGreen)
1142     Иначе
1142       Вызывает Print(Ctx, TEXT(". "), FontRed)
1144     Если (x == RASTER_TILE_SIZE-1)
1144       Вызывает Newline(Ctx)
```

<a id="sym-920891"></a>

## PackSampleData

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1156 · function

```
uint PackSampleData(FSampleData In)
```

AST · строки 1156–1159

```
1158 Возвращает f32tof16(In.Depth) | (uint(saturate(In.Coverage) * 0x3FF) << 16u) | ((In.Coord.x & 0x7) << 26u) | ((In.Coord.y & 0x7) << 29u)
```

<a id="sym-920892"></a>

## UnpackSampleData

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1161 · function

```
FSampleData UnpackSampleData(uint In)
```

AST · строки 1161–1168

```
1163 Объявляет — FSampleData Out;
1164 Записывает в Out.Depth значение f16tof32(In & 0xFFFF)
1165 Записывает в Out.Coverage значение ((In >> 16) & 0x3FF) * (1.f / 1023.f)
1166 Записывает в Out.Coord значение uint2((In >> 26) & 0x7, (In >> 29) & 0x7)
1167 Возвращает Out
```

<a id="sym-920893"></a>

## PackColorData

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1170 · function

```
uint PackColorData(float3 In)
```

Возвращает результат PackR11G11B10F с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1170–1173

```
1172 Возвращает PackR11G11B10F(In)
```

<a id="sym-920894"></a>

## UnpackColorData

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1175 · function

```
float3 UnpackColorData(uint In)
```

Возвращает результат UnpackR11G11B10F с аргументами In. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1175–1178

```
1177 Возвращает UnpackR11G11B10F(In)
```

<a id="sym-920895"></a>

## PackVelocityData

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1180 · function

```
uint2 PackVelocityData(float4 In)
```

AST · строки 1180–1183

```
1182 Возвращает uint2(PackFloat2ToUInt(In.xy), PackFloat2ToUInt(In.zw))
```

<a id="sym-920896"></a>

## UnpackVelocityData

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1185 · function

```
float4 UnpackVelocityData(uint2 In)
```

AST · строки 1185–1188

```
1187 Возвращает float4(UnpackFloat2FromUInt(In.x), UnpackFloat2FromUInt(In.y))
```

<a id="sym-920897"></a>

## LoadSampleColor

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1190 · function

```
float3 LoadSampleColor(uint InPrimId,uint2 InSampleResolution)
```

AST · строки 1190–1194

```
1192 Объявляет — const uint2 SampleCoord = GetHairSampleCoord(InPrimId, InSampleResolution);
1193 Возвращает SampleLightingTexture.Load(uint3(SampleCoord, 0)).xyz
```

<a id="sym-920898"></a>

## LoadSampleVelocity

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1196 · function

```
float4 LoadSampleVelocity(uint InPrimId)
```

Возвращает результат индексирования SampleVelocityBuffer значением InPrimId. Проверка допустимости индекса внутри оператора [] зависит от типа SampleVelocityBuffer.

AST · строки 1196–1201

```
1200 Возвращает SampleVelocityBuffer[InPrimId]
```

<a id="sym-920899"></a>

## GetDepthBinIndex

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1203 · function

```
uint GetDepthBinIndex(float InDepth,float InvDepthExtent)
```

AST · строки 1203–1210

```
1206 Объявляет — const float MinDepth = UnpackDepth(s_Segments_Min);
1207 Объявляет — const float MaxDepth = UnpackDepth(s_Segments_Max);
1208 Объявляет — const uint DepthIt = clamp(saturate((InDepth - MinDepth) * InvDepthExtent) * RASTER_DEPTH_BUCKET, 0, RASTER_DEPTH_BUCKET - 1);
1209 Возвращает (RASTER_DEPTH_BUCKET-1) - DepthIt
```

<a id="sym-920900"></a>

## ShiftX

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1213 · function

```
void ShiftX(inout FShaderPrintContext Out,uint InPixelCountX)
```

AST · строки 1213–1218

```
1215 Объявляет — const float fShift = float(InPixelCountX) / float(ShaderPrintData.Resolution.x);
1216 Обновляет Out.StartPos.x операцией += с fShift
1217 Обновляет Out.Pos.x операцией += с fShift
```

<a id="sym-920901"></a>

## ShiftY

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1220 · function

```
void ShiftY(inout FShaderPrintContext Out,uint InPixelCountY)
```

AST · строки 1220–1225

```
1222 Объявляет — const float fShift = float(InPixelCountY) / float(ShaderPrintData.Resolution.y);
1223 Обновляет Out.StartPos.y операцией += с fShift
1224 Обновляет Out.Pos.y операцией += с fShift
```

<a id="sym-920902"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1279 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920903"></a>

## ClearMask

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1319 · prototype

```
ClearMask(GroupThread2D)
```

Вхождение вызова · строки 1319–1319

```
1319 В теле другой функции вызывается ClearMask(GroupThread2D). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920904"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1341 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920905"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1388 · prototype

```
Print(Ctx,FrontToBackIndex,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920906"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1388 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1388–1388

```
1388 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920907"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1389 · prototype

```
Print(Ctx,s_BinTileOffset,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920908"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1389 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1389–1389

```
1389 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920909"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1390 · prototype

```
Print(Ctx,s_BinTileCount,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920910"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1390 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1390–1390

```
1390 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920911"></a>

## AddQuadSS

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1394 · prototype

```
AddQuadSS(BinTileMin,BinTileMax,Transparent (ColorLightGreen))
```

Употребления имени в той же области · [строка 1989](symbols-0921.md#sym-920945) · [строка 2010](symbols-0921.md#sym-920946) · [строка 1505](symbols-0922.md#sym-921353) · [строка 1530](symbols-0922.md#sym-921354)

Комментарий исходника

```
AddFilledQuadSS(BinTileMin, BinTileMax, Transparent(ColorLightGreen));
AddFilledQuadSS(RasterTileMin, RasterTileMax, Transparent(ColorLightGreen));
```

<a id="sym-920912"></a>

## AddQuadSS

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1395 · prototype

```
AddQuadSS(RasterTileMin,RasterTileMax,Transparent (ColorYellow))
```

Вхождение вызова · строки 1395–1395

```
1395 В теле другой функции вызывается AddQuadSS(RasterTileMin, RasterTileMax, Transparent(ColorYellow)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920913"></a>

## CalcHomogenousPosAndRad

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1419 · prototype

```
CalcHomogenousPosAndRad(PrimID,SP0,Rad0,TypeDummy)
```

Вхождение вызова · строки 1419–1419

```
1419 В теле другой функции вызывается CalcHomogenousPosAndRad(PrimID, SP0, Rad0, TypeDummy). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920914"></a>

## InterlockedMin

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1442 · prototype

```
InterlockedMin(s_Segments_Min,uDepth)
```

Вхождение вызова · строки 1442–1442

```
1442 В теле другой функции вызывается InterlockedMin(s_Segments_Min, uDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920915"></a>

## InterlockedMax

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1443 · prototype

```
InterlockedMax(s_Segments_Max,uDepth)
```

Вхождение вызова · строки 1443–1443

```
1443 В теле другой функции вызывается InterlockedMax(s_Segments_Max, uDepth). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920916"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1463 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920917"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1484 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920918"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1502 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1502–1502

```
1502 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920919"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1508 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920920"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1532 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920921"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1552 · prototype

```
Print(Ctx,s_WorkID,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920922"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1552 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1552–1552

```
1552 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920923"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1553 · prototype

```
Print(Ctx,s_Segments_ValidCount,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920924"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1553 · prototype

```
Print(Ctx,PrimCount,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920925"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1553 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1553–1553

```
1553 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920926"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1554 · prototype

```
Print(Ctx,LoopCount32,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920927"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1554 · prototype

```
Print(Ctx,LoopCount32_All,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920928"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1554 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1554–1554

```
1554 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920929"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1555 · prototype

```
Print(Ctx,LoopCount64,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920930"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1555 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1555–1555

```
1555 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920931"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1556 · prototype

```
Print(Ctx,UnpackDepth (s_Segments_Min),FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920932"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1556 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1556–1556

```
1556 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920933"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1557 · prototype

```
Print(Ctx,UnpackDepth (s_Segments_Max),FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920934"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1557 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1557–1557

```
1557 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920935"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1558 · prototype

```
Print(Ctx,RadiusAtDepth1,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920936"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1558 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1558–1558

```
1558 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920937"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1559 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1559–1559

```
1559 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920938"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1564 · prototype

```
Newline(Ctx)
```

Вхождение вызова · строки 1564–1564

```
1564 В теле другой функции вызывается Newline(Ctx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920939"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1602 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920940"></a>

## CalcHomogenousPosAndRad

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1621 · prototype

```
CalcHomogenousPosAndRad(PrimID,SP0,Rad0,TypeDummy)
```

Вхождение вызова · строки 1621–1621

```
1621 В теле другой функции вызывается CalcHomogenousPosAndRad(PrimID, SP0, Rad0, TypeDummy). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920941"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1834 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920942"></a>

## GroupMemoryBarrierWithGroupSync

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1907 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

Употребления имени в той же области · [строка 77](symbols-0919.md#sym-918409) · [строка 213](symbols-0919.md#sym-918530) · [строка 485](symbols-0919.md#sym-918531) · [строка 771](symbols-0919.md#sym-918536)

<a id="sym-920943"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1938 · prototype

```
Newline(GlobalCtx)
```

Вхождение вызова · строки 1938–1938

```
1938 В теле другой функции вызывается Newline(GlobalCtx). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920944"></a>

## PrintOpaqueMask

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1940 · prototype

```
PrintOpaqueMask(GlobalCtx,s_OpaqueMask)
```

Вхождение вызова · строки 1940–1940

```
1940 В теле другой функции вызывается PrintOpaqueMask(GlobalCtx, s_OpaqueMask). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920945"></a>

## GetTileTotalSegment

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 1968 · function

```
uint GetTileTotalSegment(uint2 TileCoord,bool bPrintDetails,uint InTileSize)
```

AST · строки 1968–2000

```
1970 Объявляет — const float TileDisplayScale = 1.5f;
1971 Объявляет — const uint DisplayTileSize = InTileSize * TileDisplayScale;
1972 Объявляет — uint2 InlinedTileCoord = uint2(0, 0);
1974 Объявляет — const uint TileCount = VisTileArgs[0];
1976 Объявляет — uint TotalSegments = 0;
1977 Цикл — for (uint TileIndex=0; TileIndex<TileCount; ++TileIndex)
1979   Объявляет — const uint PackedTileCoord = LoadVisTileData(VisTileData, TileIndex, VT_Coord);
1980   Объявляет — const uint2 VisTileCoord = UnpackVisTileCoord(PackedTileCoord);
1981   Если (all(VisTileCoord == TileCoord))
1983     Объявляет — const uint TileSegments = LoadVisTileData(VisTileData, TileIndex, VT_PrimCount);
1984     Обновляет TotalSegments операцией += с TileSegments
1986     Если (bPrintDetails)
1988       Вызывает AddFilledQuadSS(InlinedTileCoord * DisplayTileSize, (InlinedTileCoord + 1) * DisplayTileSize, TileSegments > 0 ? Transparent(ColorLightGreen) : Transparent(ColorLightRed))
1989       Вызывает AddQuadSS(InlinedTileCoord * DisplayTileSize, (InlinedTileCoord + 1) * DisplayTileSize, ColorYellow)
1991       Объявляет — const uint2 TilePrintOffset = InTileSize >> 1;
1993       Объявляет — FShaderPrintContext Context = InitShaderPrintContext(true, InlinedTileCoord * DisplayTileSize + TilePrintOffset);
1994       Вызывает Print(Context, TileSegments, FontWhite)
1995       Операция — ++InlinedTileCoord.x
1999 Возвращает TotalSegments
```

<a id="sym-920946"></a>

## PrintTile

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2002 · function

```
void PrintTile(uint2 TileCoord,uint TotalSegments,bool bPrintText,uint InTileSize)
```

AST · строки 2002–2012

```
2004 Вызывает AddFilledQuadSS(TileCoord * InTileSize, (TileCoord + 1) * InTileSize, TotalSegments > 0 ? Transparent(ColorLightGreen) : Transparent(ColorLightRed))
2005 Если (bPrintText)
2007   Объявляет — FShaderPrintContext Context = InitShaderPrintContext(true, TileCoord * InTileSize + uint2(0, InTileSize * 1.5f));
2008   Вызывает Print(Context, TotalSegments, FontWhite)
2010   Вызывает AddQuadSS(TileCoord * InTileSize, (TileCoord + 1) * InTileSize, ColorYellow)
```

<a id="sym-920947"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2026 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2026–2026

```
2026 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920948"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2027 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2027–2027

```
2027 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920949"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2028 · prototype

```
Print(Context,GetControlPointCount (),FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920950"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2028 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2028–2028

```
2028 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920951"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2029 · prototype

```
Print(Context,MaxControlPointCount,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920952"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2029 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2029–2029

```
2029 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920953"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2030 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2030–2030

```
2030 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920954"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2032 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2032–2032

```
2032 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920955"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2033 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2033–2033

```
2033 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920956"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2034 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2034–2034

```
2034 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920957"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2036 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2036–2036

```
2036 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920958"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2037 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2037–2037

```
2037 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920959"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2038 · prototype

```
Print(Context,NumBinners,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920960"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2038 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2038–2038

```
2038 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920961"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2039 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2039–2039

```
2039 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920962"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2041 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2041–2041

```
2041 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920963"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2042 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2042–2042

```
2042 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920964"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2043 · prototype

```
Print(Context,NumRasterizers,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920965"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2043 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2043–2043

```
2043 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920966"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2044 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2044–2044

```
2044 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920967"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2049 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2049–2049

```
2049 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920968"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2050 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2050–2050

```
2050 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920969"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2051 · prototype

```
Print(Context,NumRasterizers * MAX_WORK_COUNT,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920970"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2051 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2051–2051

```
2051 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920971"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2052 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2052–2052

```
2052 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920972"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2054 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2054–2054

```
2054 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920973"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2064 · prototype

```
Print(Context,HairCount,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920974"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2064 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2064–2064

```
2064 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920975"></a>

## Print

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2065 · prototype

```
Print(Context,RasterizedPixels,FontValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0921.md#sym-920060) · [строка 27](symbols-0921.md#sym-920432) · [строка 49](symbols-0921.md#sym-920433) · [строка 77](symbols-0921.md#sym-920434)

<a id="sym-920976"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2065 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2065–2065

```
2065 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920977"></a>

## Newline

Shaders/Private/HairStrands/HairStrandsForwardRaster.usf, строка 2066 · prototype

```
Newline(Context)
```

Вхождение вызова · строки 2066–2066

```
2066 В теле другой функции вызывается Newline(Context). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920978"></a>

## WriteGBuffer

Shaders/Private/HairStrands/HairStrandsGBufferCommon.ush, строка 6 · function

```
void WriteGBuffer(const float3 Tangent,const float Specular,const float3 BaseColor,const float Roughness,const float LightChannelMask,const float Backlit,const float Depth,const float2 Velocity,inout float4 OutGBufferA,inout float4 OutGBufferB,inout float4 OutGBufferC,inout float4 OutGBufferD,inout float4 OutGBufferE,inout float OutDepth,inout float4 OutVelocity)
```

AST · строки 6–34

```
23 Объявляет — const float SampleCoverage8bit = 1;
24 Объявляет — const float PerObjectData = 0;
25 Объявляет — const float Irradiance_AO = 0;
26 Объявляет — const float Metallic = 0;
27 Записывает в OutGBufferA значение float4(EncodeNormal(Tangent), PerObjectData)
28 Записывает в OutGBufferB значение float4(Metallic, Specular, Roughness, EncodeShadingModelIdAndSelectiveOutputMask(SHADINGMODELID_HAIR, LightChannelMask))
29 Записывает в OutGBufferC значение float4(BaseColor, Irradiance_AO)
30 Записывает в OutGBufferD значение float4(0, 0, Backlit, 0)
31 Записывает в OutGBufferE значение float4(1, 1, 1, 1)
32 Записывает в OutVelocity значение float4(Velocity, 0, 0)
33 Записывает в OutDepth значение Depth
```

<a id="sym-920979"></a>

## WriteGBuffer

Shaders/Private/HairStrands/HairStrandsGBufferCommon.ush, строка 36 · function

```
void WriteGBuffer(const float3 Tangent,const float Specular,const float3 BaseColor,const float Roughness,const float LightChannelMask,const float Backlit,const float Depth,inout float4 OutGBufferA,inout float4 OutGBufferB,inout float4 OutGBufferC,inout float4 OutGBufferD,inout float4 OutGBufferE,inout float OutDepth)
```

AST · строки 36–69

```
51 Объявляет — float2 InDummyVelocity = 0;
52 Объявляет — float4 OutDummyVelocity = 0;
53 Вызывает WriteGBuffer( Tangent, Specular, BaseColor, Roughness, LightChannelMask, Backlit, Depth, InDummyVelocity, OutGBufferA, OutGBufferB, OutGBufferC, OutGBufferD, OutGBufferE, OutDepth, OutDummyVelocity)
```

<a id="sym-920980"></a>

## DeformGuideByTriangle

Shaders/Private/HairStrands/HairStrandsGuideDeform.usf, строка 34 · function

```
float3 DeformGuideByTriangle(uint GuideIndex,FHairMeshBasis RestBasis,FHairMeshBasis DeformedBasis)
```

AST · строки 34–44

```
39 Объявляет — const float3 WorldRestGuidePoint = ReadHairControlPointPosition(SimRestPosePositionBuffer, GuideIndex, SimRestOffset);
40 Объявляет — const float3 LocalRestGuidePoint = ToTriangle(WorldRestGuidePoint, RestBasis);
41 Объявляет — const float3 WorldDeformedGuidePoint = ToWorld(LocalRestGuidePoint, DeformedBasis);
43 Возвращает WorldDeformedGuidePoint
```

<a id="sym-920981"></a>

## DisplacePosition

Shaders/Private/HairStrands/HairStrandsGuideDeform.usf, строка 63 · function

```
float3 DisplacePosition(uint VertexIndex,float3 Pos)
```

AST · строки 63–100

```
65 Объявляет — const float3 OutSimHairPositionOffset = ReadSimPositionOffset(SimDeformedOffsetBuffer, InstanceRegisteredIndex);
68 Ветка препроцессора — #if PERMUTATION_DEFORMATION == DEFORMATION_BYPASS
69   Возвращает Pos
72 Ветка препроцессора — #if PERMUTATION_DEFORMATION == DEFORMATION_OFFSET_GUIDE
73   Возвращает Pos + (SimRestOffset - OutSimHairPositionOffset)
76 Ветка препроцессора — #if PERMUTATION_DEFORMATION == DEFORMATION_OFFSET_GUIDE_DYNAMIC
77   Объявляет — const uint RootIndex = ReadHairPointToCurveIndex(SimPointToCurveBuffer, VertexIndex);
78   Объявляет — const float3 RootBarycentric = UnpackBarycentrics(SimRootBarycentricBuffer[RootIndex]);
80   Объявляет — const uint TriangleIndex = SimRootToUniqueTriangleIndexBuffer[RootIndex];
81   Объявляет — const FHairMeshBasis RestBasis = GetHairMeshBasis(TriangleIndex, SimRestPositionBuffer, RootBarycentric);
82   Объявляет — const FHairMeshBasis DeformedBasis = GetHairMeshBasis(TriangleIndex, SimDeformedPositionBuffer, RootBarycentric);
84   Возвращает DeformGuideByTriangle(VertexIndex, RestBasis, DeformedBasis) - OutSimHairPositionOffset
87 Ветка препроцессора — #if PERMUTATION_DEFORMATION == DEFORMATION_OFFSET_GUIDE_GLOBAL
88   Объявляет — const float3 RestControlPoint = Pos + SimRestOffset;
89   Объявляет — const float3 ControlPoint = ApplyRBF(RestControlPoint, SampleCount, RestSamplePositionsBuffer, MeshSampleWeightsBuffer, DeformedSamplePositionsBuffer, RBFLocalSpace);
90   Возвращает ControlPoint - OutSimHairPositionOffset
93 Ветка препроцессора — #if PERMUTATION_DEFORMATION == DEFORMATION_OFFSET_GUIDE_BONES
94   Объявляет — const float4 RestControlPoint = float4(Pos + SimRestOffset,1);
95   Объявляет — const int BufferOffset = 3 * (VertexIndex+1);
97   Объявляет — const float3x4 BoneMatrix = float3x4(BoneDeformedPositionBuffer[BufferOffset], BoneDeformedPositionBuffer[BufferOffset+1], BoneDeformedPositionBuffer[BufferOffset+2]);
98   Возвращает mul(BoneMatrix,RestControlPoint) - OutSimHairPositionOffset
```

<a id="sym-920982"></a>

## WritePackedHairControlPointPosition

Shaders/Private/HairStrands/HairStrandsGuideDeform.usf, строка 112 · prototype

```
WritePackedHairControlPointPosition(OutSimDeformedPositionBuffer,VertexIndex,PackedCP,DisplacedPosition)
```

Вхождение вызова · строки 112–112

```
112 В теле другой функции вызывается WritePackedHairControlPointPosition(OutSimDeformedPositionBuffer, VertexIndex, PackedCP, DisplacedPosition). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-920983"></a>

## DecodeVelocityFromTexture

Shaders/Private/HairStrands/HairStrandsHitProxy.usf, строка 4 · prototype

```
float3 DecodeVelocityFromTexture(float4 EncodedV)
```

Реализация для этой записи пока не установлена.

<a id="sym-920984"></a>

## GetGuideData

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 52 · function

```
FGuideDataWithOffset GetGuideData(FGuideCurveData InCurveData,FGuidePointData InPointData,float3 OutPositionOffset)
```

AST · строки 52–65

```
54 Ветка препроцессора — #if PERMUTATION_SIMULATION > 0
55   Объявляет — FGuideDataWithOffset Out;
56   Записывает в Out.RootPointIndices значение InCurveData.RootPointIndices
57   Записывает в Out.PointIndices значение InCurveData.RootPointIndices + InPointData.PointIndices
58   Записывает в Out.PointLerps значение InPointData.PointLerps
59   Записывает в Out.PointWeights значение InCurveData.CurveWeights
60   Записывает в Out.OutPositionOffset значение OutPositionOffset
61   Возвращает Out
62   Ветка препроцессора — #else
63     Возвращает (FGuideDataWithOffset)0
```

<a id="sym-920985"></a>

## GetSimPositionOffset

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 127 · function

```
float3 GetSimPositionOffset()
```

Возвращает результат ReadSimPositionOffset с аргументами OutSimHairPositionOffsetBuffer, InstanceRegisteredIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает ReadSimPositionOffset(OutSimHairPositionOffsetBuffer, InstanceRegisteredIndex)
```

<a id="sym-920986"></a>

## GetRenPositionOffset

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 128 · function

```
float3 GetRenPositionOffset()
```

Возвращает результат ReadRenPositionOffset с аргументами OutRenHairPositionOffsetBuffer, InstanceRegisteredIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает ReadRenPositionOffset(OutRenHairPositionOffsetBuffer, InstanceRegisteredIndex)
```

<a id="sym-920987"></a>

## ToGuideIndex

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 139 · function

```
FGuideIndex ToGuideIndex(FGuideDataWithOffset In,uint InK,uint InOffset)
```

AST · строки 139–145

```
141 Объявляет — FGuideIndex Out;
142 Записывает в Out.PointIndex значение In.PointIndices[InK] + InOffset
143 Записывает в Out.RootPointIndex значение In.RootPointIndices[InK]
144 Возвращает Out
```

<a id="sym-920988"></a>

## ComputeStaticGeometryOffset

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 148 · function

```
float3 ComputeStaticGeometryOffset(FGuideIndex GuideIndex,float GuideVertexWeight,float3 OutSimHairPositionOffset)
```

AST · строки 148–158

```
153 Объявляет — const float3 RestGuidePoint = ReadHairControlPointPosition(SimRestPosePositionBuffer, GuideIndex.PointIndex, InSimHairPositionOffset);
155 Объявляет — const float3 DeformedGuidePoint = ReadHairControlPointPosition(SimDeformedPositionBuffer, GuideIndex.PointIndex, OutSimHairPositionOffset);
157 Возвращает (DeformedGuidePoint - RestGuidePoint) * GuideVertexWeight
```

<a id="sym-920989"></a>

## ComputeLocalGeometryOffset

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 160 · function

```
float3 ComputeLocalGeometryOffset(FGuideIndex GuideIndex,float GuideVertexWeight)
```

AST · строки 160–169

```
164 Объявляет — const float3 RestGuidePoint = ReadHairControlPointPosition(SimRestPosePositionBuffer, GuideIndex.PointIndex) - ReadHairControlPointPosition(SimRestPosePositionBuffer, GuideIndex.RootPointIndex);
166 Объявляет — const float3 DeformedGuidePoint = ReadHairControlPointPosition(SimDeformedPositionBuffer, GuideIndex.PointIndex) - ReadHairControlPointPosition(SimDeformedPositionBuffer, GuideIndex.RootPointIndex);
168 Возвращает (DeformedGuidePoint - RestGuidePoint) * GuideVertexWeight
```

<a id="sym-920990"></a>

## ComputeDynamicGeometryOffset

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 171 · function

```
float3 ComputeDynamicGeometryOffset(FGuideIndex GuideIndex,float GuideVertexWeight,FHairMeshBasis RestBasis,FHairMeshBasis DeformedBasis,float3 OutSimHairPositionOffset)
```

AST · строки 171–185

```
178 Объявляет — const float3 RestGuidePoint = ReadHairControlPointPosition(SimRestPosePositionBuffer, GuideIndex.PointIndex, InSimHairPositionOffset);
179 Объявляет — const float3 LocalRestGuidePoint = ToTriangle(RestGuidePoint, RestBasis);
181 Объявляет — const float3 DeformedGuidePoint = ReadHairControlPointPosition(SimDeformedPositionBuffer, GuideIndex.PointIndex, OutSimHairPositionOffset);
182 Объявляет — const float3 LocalDeformedGuidePoint = ToTriangle(DeformedGuidePoint, DeformedBasis);
184 Возвращает (LocalDeformedGuidePoint - LocalRestGuidePoint) * GuideVertexWeight
```

<a id="sym-920991"></a>

## ComputeTranslateGeometryOffset

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 187 · function

```
float3 ComputeTranslateGeometryOffset(FGuideIndex GuideIndex,float GuideVertexWeight)
```

AST · строки 187–196

```
191 Объявляет — const float3 RestGuidePoint = ReadHairControlPointPosition(SimRestPosePositionBuffer, GuideIndex.PointIndex) - ReadHairControlPointPosition(SimRestPosePositionBuffer, GuideIndex.RootPointIndex);
193 Объявляет — const float3 DeformedGuidePoint = ReadHairControlPointPosition(SimDeformedPositionBuffer, GuideIndex.PointIndex) - ReadHairControlPointPosition(SimDeformedPositionBuffer, GuideIndex.RootPointIndex);
195 Возвращает (DeformedGuidePoint - RestGuidePoint) * GuideVertexWeight
```

<a id="sym-920992"></a>

## ComputeRotateGeometryOffset

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 198 · function

```
float3 ComputeRotateGeometryOffset(FGuideIndex GuideIndex,float GuideVertexWeight,FHairMeshBasis RestBasis,FHairMeshBasis DeformedBasis)
```

AST · строки 198–211

```
204 Объявляет — const float3 RestGuidePoint = ReadHairControlPointPosition(SimRestPosePositionBuffer, GuideIndex.PointIndex) - ReadHairControlPointPosition(SimRestPosePositionBuffer, GuideIndex.RootPointIndex);
205 Объявляет — const float3 LocalRestGuidePoint = VectorToTriangle(RestGuidePoint, RestBasis);
207 Объявляет — const float3 DeformedGuidePoint = ReadHairControlPointPosition(SimDeformedPositionBuffer, GuideIndex.PointIndex) - ReadHairControlPointPosition(SimDeformedPositionBuffer, GuideIndex.RootPointIndex);
208 Объявляет — const float3 LocalDeformedGuidePoint = VectorToTriangle(DeformedGuidePoint, DeformedBasis);
210 Возвращает (LocalDeformedGuidePoint - LocalRestGuidePoint) * GuideVertexWeight
```

<a id="sym-920993"></a>

## GetRootBasis

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 222 · function

```
FRootBasis GetRootBasis(uint CurveIndex,bool bSim)
```

AST · строки 222–242

```
224 Объявляет — FRootBasis Out = (FRootBasis)0;
225 Ветка препроцессора — #if PERMUTATION_DYNAMIC_GEOMETRY >= 1
226   Если (bSim)
228     Объявляет — const uint TriangleIndex = SimRootToUniqueTriangleIndexBuffer[CurveIndex];
229     Объявляет — const float3 RootBarycentric = UnpackBarycentrics(SimRootBarycentricBuffer[CurveIndex]);
230     Записывает в Out.RestBasis значение GetHairMeshBasis(TriangleIndex, SimRootRestPositionBuffer, RootBarycentric)
231     Записывает в Out.DeformedBasis значение GetHairMeshBasis(TriangleIndex, SimRootDeformedPositionBuffer, RootBarycentric)
233   Иначе
235     Объявляет — const uint TriangleIndex = RenRootToUniqueTriangleIndexBuffer[CurveIndex];
236     Объявляет — const float3 RootBarycentric = UnpackBarycentrics(RenRootBarycentricBuffer[CurveIndex]);
237     Записывает в Out.RestBasis значение GetHairMeshBasis(TriangleIndex, RenRootRestPositionBuffer, RootBarycentric)
238     Записывает в Out.DeformedBasis значение GetHairMeshBasis(TriangleIndex, RenRootDeformedPositionBuffer, RootBarycentric)
241 Возвращает Out
```

<a id="sym-920994"></a>

## ApplyRigidInterpolation

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 246 · function

```
float3 ApplyRigidInterpolation(FGuideDataWithOffset GuideData,float3 InPosition)
```

AST с фрагментами · строки 246–265

```
248 Объявляет — float3 CurrOffset = 0;
249 Ветка препроцессора — #if PERMUTATION_SIMULATION == 1
250   Ветка препроцессора — #if PERMUTATION_USE_SINGLE_GUIDE == 1
251     Объявляет — const uint K = 0;
252     Ветка препроцессора — #else
253       Фрагмент с неоднозначным синтаксисом — [unroll]
254       Цикл — for (uint K = 0; K < HAIR_INTERPOLATION_MAX_GUIDE_COUNT; ++K)
254         Операция — 
257   Объявляет — const float3 Offset0 = ComputeStaticGeometryOffset(ToGuideIndex(GuideData, K, 0), GuideData.PointWeights[K], GuideData.OutPositionOffset);
258   Объявляет — const float3 Offset1 = ComputeStaticGeometryOffset(ToGuideIndex(GuideData, K, 1), GuideData.PointWeights[K], GuideData.OutPositionOffset);
260   Обновляет CurrOffset операцией += с lerp(Offset0, Offset1, GuideData.PointLerps[K])
264 Возвращает InPosition + CurrOffset
```

<a id="sym-920995"></a>

## ApplySkinningWithOffset

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 269 · function

```
float3 ApplySkinningWithOffset(const FGuideDataWithOffset GuideData,const FRootBasis RenTri,const FRootBasis SimTris[2],float3 InPosition)
```

AST с фрагментами · строки 269–295

```
271 Объявляет — float3 CurrOffset = 0;
274 Ветка препроцессора — #if PERMUTATION_SIMULATION == 1
275   Ветка препроцессора — #if PERMUTATION_USE_SINGLE_GUIDE == 1
276     Объявляет — const uint K = 0;
277     Ветка препроцессора — #else
278       Фрагмент с неоднозначным синтаксисом — [unroll]
279       Цикл — for (uint K = 0; K < HAIR_INTERPOLATION_MAX_GUIDE_COUNT; ++K)
279         Операция — 
282   Объявляет — const FRootBasis SimTri = SimTris[K];
284   Объявляет — const float3 Offset0 = ComputeDynamicGeometryOffset(ToGuideIndex(GuideData, K, 0), GuideData.PointWeights[K], SimTri.RestBasis, SimTri.DeformedBasis, GuideData.OutPositionOffset);
285   Объявляет — const float3 Offset1 = ComputeDynamicGeometryOffset(ToGuideIndex(GuideData, K, 1), GuideData.PointWeights[K], SimTri.RestBasis, SimTri.DeformedBasis, GuideData.OutPositionOffset);
287   Обновляет CurrOffset операцией += с VectorToWorld(lerp(Offset0, Offset1, GuideData.PointLerps[K]), SimTri.DeformedBasis)
291 Записывает в InPosition значение ToTriangle(InPosition, RenTri.RestBasis)
292 Записывает в InPosition значение ToWorld(InPosition, RenTri.DeformedBasis) + CurrOffset
294 Возвращает InPosition
```

<a id="sym-920996"></a>

## ApplySkinningWithTranslation

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 299 · function

```
float3 ApplySkinningWithTranslation(const FGuideDataWithOffset GuideData,const FRootBasis RenTri,float3 InPosition)
```

AST с фрагментами · строки 299–322

```
301 Обновляет InPosition операцией -= с RenTri.RestBasis.BaseO
303 Объявляет — float3 CurrOffset = 0;
305 Ветка препроцессора — #if PERMUTATION_SIMULATION == 1
306   Ветка препроцессора — #if PERMUTATION_USE_SINGLE_GUIDE == 1
307     Объявляет — const uint K = 0;
308     Ветка препроцессора — #else
309       Фрагмент с неоднозначным синтаксисом — [unroll]
310       Цикл — for (uint K = 0; K < HAIR_INTERPOLATION_MAX_GUIDE_COUNT; ++K)
310         Операция — 
313   Объявляет — const float3 Offset0 = ComputeTranslateGeometryOffset(ToGuideIndex(GuideData, K, 0), 1.0);
314   Объявляет — const float3 Offset1 = ComputeTranslateGeometryOffset(ToGuideIndex(GuideData, K, 1), 1.0);
316   Обновляет CurrOffset операцией += с GuideData.PointWeights[K] * lerp(Offset0, Offset1, GuideData.PointLerps[K])
320 Обновляет InPosition операцией += с RenTri.DeformedBasis.BaseO
321 Возвращает InPosition + CurrOffset
```

<a id="sym-920997"></a>

## ApplySkinningWithRotation

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 326 · function

```
float3 ApplySkinningWithRotation(const FGuideDataWithOffset GuideData,const FRootBasis RenTri,const FRootBasis SimTris[2],float3 InPosition)
```

AST с фрагментами · строки 326–353

```
328 Обновляет InPosition операцией -= с RenTri.RestBasis.BaseO
330 Объявляет — float3 CurrOffset = 0;
332 Ветка препроцессора — #if PERMUTATION_SIMULATION == 1
333   Ветка препроцессора — #if PERMUTATION_USE_SINGLE_GUIDE == 1
334     Объявляет — const uint K = 0;
335     Ветка препроцессора — #else
336       Фрагмент с неоднозначным синтаксисом — [unroll]
337       Цикл — for (uint K = 0; K < HAIR_INTERPOLATION_MAX_GUIDE_COUNT; ++K)
337         Операция — 
340   Объявляет — const FRootBasis SimTri = SimTris[K];
342   Объявляет — const float3 LocalPoint = VectorToTriangle(InPosition, SimTri.RestBasis);
344   Объявляет — const float3 Offset0 = ComputeRotateGeometryOffset(ToGuideIndex(GuideData, K, 0), 1.0, SimTri.RestBasis, SimTri.DeformedBasis/*, SimHairPositionOffset*/);
345   Объявляет — const float3 Offset1 = ComputeRotateGeometryOffset(ToGuideIndex(GuideData, K, 1), 1.0, SimTri.RestBasis, SimTri.DeformedBasis/*, SimHairPositionOffset*/);
347   Обновляет CurrOffset операцией += с GuideData.PointWeights[K] * VectorToWorld(lerp(Offset0, Offset1, GuideData.PointLerps[K]) + LocalPoint, SimTri.DeformedBasis)
351 Записывает в InPosition значение RenTri.DeformedBasis.BaseO
352 Возвращает InPosition + CurrOffset
```

<a id="sym-920998"></a>

## ApplySkinningWithTranslationAndRotation

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 357 · function

```
float3 ApplySkinningWithTranslationAndRotation(const FGuideDataWithOffset GuideData,const FRootBasis RenTri,const FRootBasis SimTris[2],float3 InPosition)
```

AST с фрагментами · строки 357–381

```
359 Объявляет — float3 CurrOffset = 0;
361 Ветка препроцессора — #if PERMUTATION_SIMULATION == 1
362   Ветка препроцессора — #if PERMUTATION_USE_SINGLE_GUIDE == 1
363     Объявляет — const uint K = 0;
364     Ветка препроцессора — #else
365       Фрагмент с неоднозначным синтаксисом — [unroll]
366       Цикл — for (uint K = 0; K < HAIR_INTERPOLATION_MAX_GUIDE_COUNT; ++K)
366         Операция — 
369   Объявляет — const FRootBasis SimTri = SimTris[K];
371   Объявляет — const float3 LocalPoint = ToTriangle(InPosition, SimTri.RestBasis);
373   Объявляет — const float3 Offset0 = ComputeDynamicGeometryOffset(ToGuideIndex(GuideData, K, 0), 1.0, SimTri.RestBasis, SimTri.DeformedBasis, GuideData.OutPositionOffset);
374   Объявляет — const float3 Offset1 = ComputeDynamicGeometryOffset(ToGuideIndex(GuideData, K, 1), 1.0, SimTri.RestBasis, SimTri.DeformedBasis, GuideData.OutPositionOffset);
376   Обновляет CurrOffset операцией += с GuideData.PointWeights[K] * ToWorld(lerp(Offset0, Offset1, GuideData.PointLerps[K]) + LocalPoint, SimTri.DeformedBasis)
380 Возвращает CurrOffset
```

<a id="sym-920999"></a>

## ApplyDeformer

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 385 · function

```
float3 ApplyDeformer(const FRootBasis RenTri,float3 InRestPostion,float3 InDeformerPosition,float3 InDeformedPosition)
```

AST · строки 385–401

```
387 Объявляет — float3 OutPosition = InDeformedPosition;
388 Ветка препроцессора — #if PERMUTATION_DEFORMER
389   Ветка препроцессора — #if PERMUTATION_DYNAMIC_GEOMETRY == 0
390     Записывает в OutPosition значение InDeformedPosition + (InDeformerPosition - InRestPostion)
391     Ветка препроцессора — #else
392       Объявляет — const float3 LocalRestPoint = ToTriangle(InRestPostion, RenTri.RestBasis);
393       Объявляет — const float3 LocalDeformerPoint = ToTriangle(InDeformerPosition, RenTri.RestBasis);
395       Объявляет — const float3 LocalOffset = LocalDeformerPoint - LocalRestPoint;
396       Объявляет — const float3 LocalDeformedPoint = ToTriangle(InDeformedPosition, RenTri.DeformedBasis);
397       Записывает в OutPosition значение ToWorld(LocalDeformedPoint + LocalOffset, RenTri.DeformedBasis)
400 Возвращает OutPosition
```

<a id="sym-921000"></a>

## GetGlobalCurveIndex

Shaders/Private/HairStrands/HairStrandsInterpolation.usf, строка 417 · function

```
uint GetGlobalCurveIndex(uint ThreadIndex,uint2 GroupIndex)
```

AST · строки 417–425

```
419 Объявляет — const uint LinearGroupIndex = GroupIndex.x + GroupIndex.y * DispatchCountX;
420 Ветка препроцессора — #if PERMUTATION_POINT_PER_CURVE == TOTALMAXPOINTPERCURVE
421   Возвращает LinearGroupIndex
422   Ветка препроцессора — #else
423     Возвращает ThreadIndex + LinearGroupIndex * CURVE_PER_GROUP
```

