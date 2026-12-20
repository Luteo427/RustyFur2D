# Записи 277001–278000

[По модулям](README.md) · [Предыдущий том](symbols-0277.md) · [Следующий том](symbols-0279.md)

<a id="sym-277001"></a>

## NFORRegressionSolverCPU::PrintEigenMatrix

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 122 · function

```
void NFORRegressionSolverCPU::PrintEigenMatrix(const MatrixType & matrix)
```

AST · строки 122–129

```
123 Цикл — for (int i = 0; i < matrix.rows(); ++i)
124   Цикл — for (int j = 0; j < matrix.cols(); ++j)
125     Вызывает UE_LOGF(LogTemp, Log, "%.5f ", static_cast<float>(matrix(i, j)))
127   Вызывает UE_LOGF(LogTemp, Log, "\n")
```

<a id="sym-277002"></a>

## NFORRegressionSolverCPU::NFORFirstOrderRegressionState::Update

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 131 · function

```
void NFORRegressionSolverCPU::NFORFirstOrderRegressionState::Update(const FWeightedLSRDesc & WeightedLSRDesc)
```

AST · строки 131–170

```
134 Объявляет — int NewSize = WeightedLSRDesc.TextureSize.X * WeightedLSRDesc.TextureSize.Y;
135 Объявляет — const bool bImageSizeChanged = Y.Num() != (NewSize * WeightedLSRDesc.NumOfFrames);
136 Объявляет — const bool bNumFeatureChannelChanged = CurrentNumChannels != WeightedLSRDesc.NumOfFeatureChannels;
137 Объявляет — const bool bNumWeightsChanged = CurrentNumWeights != WeightedLSRDesc.NumOfWeightsPerPixel;
138 Объявляет — const bool bOffsetChanged = CurrentOffset != WeightedLSRDesc.Offset;
140 Если (bImageSizeChanged)
142   Вызывает Y.SetNumUninitialized(NewSize * WeightedLSRDesc.NumOfFrames)
143   Вызывает Buffer.SetNumUninitialized(NewSize)
146 Если (bImageSizeChanged || bNumFeatureChannelChanged)
148   Вызывает X.SetNumUninitialized(NewSize * WeightedLSRDesc.NumOfFeatureChannels)
152 Объявляет — int WeightSize = NewSize;
153 Если (WeightedLSRDesc.SolverType == EWeightedLSRSolverType::Tiled)
155   Записывает в WeightSize значение WeightedLSRDesc.Width * WeightedLSRDesc.Height
159 Если (bImageSizeChanged || bNumWeightsChanged)
161   Вызывает W.SetNumUninitialized(WeightSize * WeightedLSRDesc.NumOfWeightsPerPixel)
164 Записывает в CurrentSize значение WeightedLSRDesc.TextureSize
165 Записывает в CurrentNumChannels значение WeightedLSRDesc.NumOfFeatureChannels
166 Записывает в CurrentNumWeights значение WeightedLSRDesc.NumOfWeightsPerPixel
167 Записывает в CurrentNumRadianceChannels значение WeightedLSRDesc.NumOfRadianceChannels
168 Записывает в CurrentOffset значение WeightedLSRDesc.Offset
169 Записывает в NumOfFrames значение WeightedLSRDesc.NumOfFrames
```

<a id="sym-277003"></a>

## NFORRegressionSolverCPU::ClampPointMirrored

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 172 · function

```
FIntPoint NFORRegressionSolverCPU::ClampPointMirrored(FIntPoint P,FIntPoint Size)
```

AST · строки 172–180

```
174 Объявляет — FIntPoint SizeMax = Size - 1;
176 Объявляет — int32 X = FMath::Abs(SizeMax.X - FMath::Abs(SizeMax.X - P.X));
177 Объявляет — int32 Y = FMath::Abs(SizeMax.Y - FMath::Abs(SizeMax.Y - P.Y));
179 Возвращает FIntPoint(X, Y)
```

<a id="sym-277004"></a>

## NFORRegressionSolverCPU::Apply

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 182 · function

```
void NFORRegressionSolverCPU::Apply(NFORFirstOrderRegressionState & FirstOrderRegressionState)
```

AST · строки 182–367

```
219 Объявляет — NFORFirstOrderRegressionState& Ctx = FirstOrderRegressionState;
220 Вызывает Ctx.Buffer.Init(FLinearColor::Transparent, Ctx.Y.Num())
222 Объявляет — int32 N = Ctx.CurrentNumWeights;
223 Объявляет — int32 D = Ctx.CurrentNumChannels;
224 Объявляет — int32 B = Ctx.CurrentNumRadianceChannels;
225 Объявляет — int32 T = Ctx.NumOfFrames;
226 Объявляет — int32 R = (FMath::Sqrt(float(N / T)) - 1) / 2;
227 Объявляет — int32 n = N / T;
229 Объявляет — Eigen::VectorXf W = Eigen::VectorXf::Zero(N);
230 Объявляет — Eigen::MatrixXf Y = Eigen::MatrixXf::Zero(N, 3);
231 Объявляет — Eigen::MatrixXf X = Eigen::MatrixXf::Zero(N, D / T);
233 Объявляет — int XPadding = Ctx.CurrentOffset.X;
234 Объявляет — int YPadding = Ctx.CurrentOffset.Y;
235 Объявляет — int32 SingleFrameSize = (Ctx.CurrentSize.X - 2 * XPadding) * (Ctx.CurrentSize.Y - 2 * XPadding);
237 Объявляет — ERecombineType RecombineType = GetRecombineType();
239 Объявляет — bool bPrintDebug = true;
242 Цикл — for (int Py = YPadding; Py < Ctx.CurrentSize.Y - YPadding; ++Py)
244   Цикл — for (int Px = XPadding; Px < Ctx.CurrentSize.X - XPadding; ++Px)
248     Объявляет — FIntPoint P = FIntPoint(Px, Py);
249     Объявляет — int32 PIndex = (P.X + P.Y * Ctx.CurrentSize.X);
253     Объявляет — FIntPoint WP = P - Ctx.CurrentOffset;
255     Объявляет — int32 WPIndex = (WP.X + WP.Y * (Ctx.CurrentSize.X - 2 * XPadding));
257     Цикл — for (int i = 0; i < N; ++i)
259       Объявляет — int32 WOffset = i % n;
260       Объявляет — int32 TOffset = i / n;
261       Объявляет — int32 SerializedWPIndex = SingleFrameSize * n * TOffset + WPIndex * n + WOffset;
263       Записывает в W(i) значение Ctx.W[SerializedWPIndex]
268     Цикл — for (int Qy = Py - R; Qy <= Py + R; ++Qy)
270       Цикл — for (int Qx = Px - R; Qx <= Px + R; ++Qx)
272         Объявляет — FIntPoint Q = FIntPoint(Qx, Qy);
273         Объявляет — FIntPoint QMirrored = ClampPointMirrored(Q, Ctx.CurrentSize);
274         Объявляет — int32 QIndex = (QMirrored.X + QMirrored.Y * Ctx.CurrentSize.X);
277         Объявляет — FIntPoint LocalQ = Q - (P - FIntPoint(R, R));
278         Объявляет — int LocalIndex = (LocalQ.X + LocalQ.Y * (2 * R + 1));
280         Цикл — for (int ti = 0; ti < T; ++ti)
282           Объявляет — float* YPtr = ((float*)Ctx.Y.GetData()) + (QIndex * T + ti) * B;
283           Записывает в Y(LocalIndex + ti * n, 0) значение *YPtr
284           Записывает в Y(LocalIndex + ti * n, 1) значение *(YPtr + 1)
285           Записывает в Y(LocalIndex + ti * n, 2) значение *(YPtr + 2)
290         Цикл — for (int di = 0; di < D; ++di)
292           Объявляет — int FOffset = di % (D / T);
293           Объявляет — int TOffset = di / (D / T);
294           Записывает в X(LocalIndex + TOffset * n, FOffset) значение Ctx.X[QIndex * D + di]
300     Объявляет — Eigen::VectorXf WSqrt = W.cwiseSqrt();
301     Объявляет — Eigen::MatrixXf WDiag = WSqrt.asDiagonal();
302     Объявляет — Eigen::MatrixXf AMatrix = X.transpose() * WDiag * X;
303     Объявляет — Eigen::MatrixXf BMatrix = X.transpose() * WDiag * Y;
304     Объявляет — Eigen::MatrixXf Beta = (AMatrix).colPivHouseholderQr().solve(BMatrix);
305     Объявляет — Eigen::MatrixXf Reconstruct = X * Beta;
316     Цикл — for (int Qy = Py - R; Qy <= Py + R; ++Qy)
318       Цикл — for (int Qx = Px - R; Qx <= Px + R; ++Qx)
320         Объявляет — FIntPoint Q = FIntPoint(Qx, Qy);
321         Объявляет — FIntPoint QMirrored = ClampPointMirrored(Q, Ctx.CurrentSize);
322         Объявляет — int32 QIndex = (QMirrored.X + QMirrored.Y * Ctx.CurrentSize.X);
324         Объявляет — FIntPoint LocalQ = Q - (P - FIntPoint(R, R));
325         Объявляет — int LocalIndex = (LocalQ.X + LocalQ.Y * (2 * R + 1));
327         Цикл — for (int i = 0; i < T; ++i)
329           Объявляет — int TemporalLocalIndex = LocalIndex + i * n;
331           Если (RecombineType == ERecombineType::Auto)
333             Если (i == T / 2)
335               Обновляет Ctx.Buffer[QIndex] операцией += с W(TemporalLocalIndex) * FLinearColor(Reconstruct(TemporalLocalIndex, 0), Reconstruct(TemporalLocalIndex, 1), Reconstruct(TemporalLocalIndex, 2), 1)
338             Иначе
340               Обновляет Ctx.Buffer[PIndex] операцией += с W(TemporalLocalIndex) * FLinearColor(Reconstruct(TemporalLocalIndex, 0), Reconstruct(TemporalLocalIndex, 1), Reconstruct(TemporalLocalIndex, 2), 1)
344           Иначе
346             Обновляет Ctx.Buffer[PIndex] операцией += с W(TemporalLocalIndex) * FLinearColor(Reconstruct(TemporalLocalIndex, 0), Reconstruct(TemporalLocalIndex, 1), Reconstruct(TemporalLocalIndex, 2), 1)
356 Цикл — for (int Py = 0; Py < Ctx.CurrentSize.Y; ++Py)
358   Цикл — for (int Px = 0; Px < Ctx.CurrentSize.X; ++Px)
360     Объявляет — FIntPoint P = FIntPoint(Px, Py);
361     Объявляет — int32 PIndex = (P.X + P.Y * Ctx.CurrentSize.X);
363     Записывает в Ctx.Y[PIndex] значение Ctx.Buffer[PIndex]
```

<a id="sym-277005"></a>

## NFORRegressionSolverCPU::FNFORLinearSolve::Update

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 369 · function

```
void NFORRegressionSolverCPU::FNFORLinearSolve::Update(int NumOfElements,int NumFeatureChannel,int NumRadianceChannels)
```

AST · строки 369–390

```
371 Если (CurrentNumElements != NumOfElements || CurrentNumFeatureChannel != NumFeatureChannel)
374   Записывает в CurrentNumElements значение NumOfElements
375   Записывает в CurrentNumFeatureChannel значение NumFeatureChannel
377   Вызывает A.SetNumUninitialized(CurrentNumElements * CurrentNumFeatureChannel * CurrentNumFeatureChannel)
380 Если (CurrentNumElements != NumOfElements || CurrentNumFeatureChannel != NumFeatureChannel || CurrentNumRadianceChannels != NumRadianceChannels)
384   Записывает в CurrentNumElements значение NumOfElements
385   Записывает в CurrentNumFeatureChannel значение NumFeatureChannel
386   Записывает в CurrentNumRadianceChannels значение NumRadianceChannels
388   Вызывает B.SetNumUninitialized(CurrentNumElements * CurrentNumFeatureChannel * CurrentNumRadianceChannels)
```

<a id="sym-277006"></a>

## NFORRegressionSolverCPU::Solve

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 392 · function

```
void NFORRegressionSolverCPU::Solve(FNFORLinearSolve & NFORLinearSolve)
```

AST · строки 392–424

```
395 Объявляет — const int F = NFORLinearSolve.CurrentNumFeatureChannel;
396 Объявляет — const int C = NFORLinearSolve.CurrentNumRadianceChannels;
397 Объявляет — const int N = NFORLinearSolve.CurrentNumElements;
399 Объявляет — const int ASize = F * F;
400 Объявляет — const int BSize = F * C;
402 Объявляет — Eigen::MatrixXf A = Eigen::MatrixXf::Zero(F, F);
403 Объявляет — Eigen::MatrixXf B = Eigen::MatrixXf::Zero(F, C);
405 Цикл — for (int i = 0; i < N; ++i)
407   Цикл — for (int j = 0; j < ASize; ++j)
409     Записывает в A(j / F, j % F) значение NFORLinearSolve.A[i * ASize + j]
412   Цикл — for (int j = 0; j < BSize; ++j)
414     Записывает в B(j / C, j % C) значение NFORLinearSolve.B[i * BSize + j]
417   Объявляет — Eigen::MatrixXf Beta = (A).colPivHouseholderQr().solve(B);
419   Цикл — for (int j = 0; j < BSize; ++j)
421     Записывает в NFORLinearSolve.B[i * BSize + j] значение Beta(j / C, j % C)
```

<a id="sym-277007"></a>

## CopyTextureFromGPUToCPU

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 428 · function

```
void CopyTextureFromGPUToCPU(FRHICommandListImmediate & RHICmdList,FRHITexture * SrcTexture,FIntPoint Size,TArray<PixelType> & DstArray)
```

AST · строки 428–444

```
430 Объявляет — FRHIGPUTextureReadback Readback(TEXT("NFOR::TextureReadback"));
431 Вызывает Readback.EnqueueCopy(RHICmdList, SrcTexture, FIntVector::ZeroValue, 0, FIntVector(Size.X, Size.Y, 1))
432 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
434 Объявляет — int32_t SrcStride = 0;
435 Объявляет — const PixelType* SrcBuffer = static_cast<PixelType*>(Readback.Lock(SrcStride, nullptr));
437 Объявляет — PixelType* DstBuffer = DstArray.GetData();
438 Цикл — for (int Y = 0; Y < Size.Y; Y++, DstBuffer += Size.X, SrcBuffer += SrcStride)
440   Вызывает FPlatformMemory::Memcpy(DstBuffer, SrcBuffer, Size.X * sizeof(PixelType))
443 Вызывает Readback.Unlock()
```

<a id="sym-277008"></a>

## CopyTextureFromCPUToGPU

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 447 · function

```
void CopyTextureFromCPUToGPU(FRHICommandListImmediate & RHICmdList,const TArray<PixelType> & SrcArray,FIntPoint Size,FRHITexture * DstTexture)
```

AST · строки 447–458

```
449 Объявляет — uint32_t DestStride;
450 Объявляет — FLinearColor* DstBuffer = static_cast<PixelType*>(RHICmdList.LockTexture2D(DstTexture, 0, RLM_WriteOnly, DestStride, false));
451 Обновляет DestStride операцией /= с sizeof(PixelType)
452 Объявляет — const FLinearColor* SrcBuffer = SrcArray.GetData();
453 Цикл — for (int Y = 0; Y < Size.Y; Y++, SrcBuffer += Size.X, DstBuffer += DestStride)
455   Вызывает FPlatformMemory::Memcpy(DstBuffer, SrcBuffer, Size.X * sizeof(PixelType))
457 Вызывает RHICmdList.UnlockTexture2D(DstTexture, 0, false)
```

<a id="sym-277009"></a>

## CopyBufferFromGPUToCPU

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 461 · function

```
void CopyBufferFromGPUToCPU(FRHICommandListImmediate & RHICmdList,FRHIBuffer * SrcBuffer,uint32 NumElement,TArray<ElementType> & DstArray)
```

AST · строки 461–473

```
463 Объявляет — FRHIGPUBufferReadback Readback(TEXT("NFOR::BufferReadBack"));
464 Объявляет — uint32_t NumBytes = NumElement * sizeof(ElementType);
465 Вызывает Readback.EnqueueCopy(RHICmdList, SrcBuffer, NumBytes)
466 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
468 Объявляет — const ElementType* SrcRawBuffer = static_cast<ElementType*>(Readback.Lock(NumBytes));
470 Объявляет — ElementType* DstBuffer = DstArray.GetData();
471 Вызывает FPlatformMemory::Memcpy(DstBuffer, SrcRawBuffer, NumBytes)
472 Вызывает Readback.Unlock()
```

<a id="sym-277010"></a>

## CopyBufferFromCPUToGPU

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 476 · function

```
void CopyBufferFromCPUToGPU(FRHICommandListImmediate & RHICmdList,TArray<ElementType> & SrcArray,uint32 NumElement,FRHIBuffer * DstBuffer)
```

AST · строки 476–485

```
478 Объявляет — uint32_t NumBytes = NumElement * sizeof(ElementType);
479 Объявляет — void* Data = RHICmdList.LockBuffer(DstBuffer, 0, NumBytes, RLM_WriteOnly);
480 Объявляет — ElementType* DstRawBuffer = static_cast<ElementType*>(Data);
482 Объявляет — const ElementType* SrcBuffer = SrcArray.GetData();
483 Вызывает FPlatformMemory::Memcpy(DstRawBuffer, SrcBuffer, NumBytes)
484 Вызывает RHICmdList.UnlockBuffer(DstBuffer)
```

<a id="sym-277011"></a>

## RDG_BUFFER_ACCESS

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 489 · prototype

```
FFirstOrderRegressionParameters, RDG_BUFFER_ACCESS(X,ERHIAccess::CopySrc)
```

[Одноимённые определения макроса](macros.md#macro-1711)

<a id="sym-277012"></a>

## SolveWeightedLSRCPU

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 506 · function

```
void SolveWeightedLSRCPU(FRDGBuilder & GraphBuilder,const FSceneView & View,const FRDGBufferRef & Feature,const FRDGTextureRef & Radiance,const FRDGBufferRef & NonLocalMeanWeightsBuffer,const FRDGTextureRef & FilteredRadiance,const FWeightedLSRDesc & WeightedLSRDesc,const FRDGBufferRef Radiances,const FRDGTextureRef & SourceAlbedo)
```

AST · строки 506–548

```
517 Объявляет — FIntPoint TextureSize = Radiance->Desc.Extent;
518 Объявляет — FFirstOrderRegressionParameters* FirstOrderRegressionParameters = GraphBuilder.AllocParameters<FFirstOrderRegressionParameters>();
521 Записывает в FirstOrderRegressionParameters->X значение Feature
522 Записывает в FirstOrderRegressionParameters->Y значение Radiance
523 Записывает в FirstOrderRegressionParameters->Ys значение Radiances
524 Записывает в FirstOrderRegressionParameters->W значение NonLocalMeanWeightsBuffer
525 Записывает в FirstOrderRegressionParameters->Reconstruct значение FilteredRadiance
529 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("SolvWeightedLSR (Eigen CPU Sequential)"), FirstOrderRegressionParameters, ERDGPassFlags::Readback, [FirstOrderRegressionParameters, WeightedLSRDesc, TextureSize](FRHICommandListImmediate& RHICmdList) { RegressionState.Update(WeightedLSRDesc); // Read W,Y and X to CPU CopyBufferFromGPUToCPU(RHICmdList, FirstOrderRegressionParameters->Ys->GetRHI(), FirstOrderRegressionParameters->Ys->GetSize() / FirstOrderRegressionParameters->Ys->GetStride(), RegressionState.Y); CopyBufferFromGPUToCPU(RHICmdList, FirstOrderRegressionParameters->X->GetRHI(), FirstOrderRegressionParameters->X->GetSize() / FirstOrderRegressionParameters->X->GetStride(), RegressionState.X); CopyBufferFromGPUToCPU(RHICmdList, FirstOrderRegressionParameters->W->GetRHI(), FirstOrderRegressionParameters->W->GetSize() / FirstOrderRegressionParameters->W->GetStride(), RegressionState.W); // Run the linear regression NFORRegressionSolverCPU::Apply(RegressionState); // Copy back CopyTextureFromCPUToGPU(RHICmdList, RegressionState.Y, TextureSize, FirstOrderRegressionParameters->Reconstruct->GetRHI()->GetTexture2D()); })
```

<a id="sym-277013"></a>

## SolveWeightedLSRCPU::__anon782ca8bd0102

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 531 · function

```
SolveWeightedLSRCPU::__anon782ca8bd0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 531–547

```
530 Захват лямбды — [FirstOrderRegressionParameters, WeightedLSRDesc, TextureSize]
532 Вызывает RegressionState.Update(WeightedLSRDesc)
535 Вызывает CopyBufferFromGPUToCPU(RHICmdList, FirstOrderRegressionParameters->Ys->GetRHI(), FirstOrderRegressionParameters->Ys->GetSize() / FirstOrderRegressionParameters->Ys->GetStride(), RegressionState.Y)
537 Вызывает CopyBufferFromGPUToCPU(RHICmdList, FirstOrderRegressionParameters->X->GetRHI(), FirstOrderRegressionParameters->X->GetSize() / FirstOrderRegressionParameters->X->GetStride(), RegressionState.X)
539 Вызывает CopyBufferFromGPUToCPU(RHICmdList, FirstOrderRegressionParameters->W->GetRHI(), FirstOrderRegressionParameters->W->GetSize() / FirstOrderRegressionParameters->W->GetStride(), RegressionState.W)
543 Вызывает NFORRegressionSolverCPU::Apply(RegressionState)
546 Вызывает CopyTextureFromCPUToGPU(RHICmdList, RegressionState.Y, TextureSize, FirstOrderRegressionParameters->Reconstruct->GetRHI()->GetTexture2D())
```

<a id="sym-277014"></a>

## SolveLinearEquationCPU

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 550 · function

```
void SolveLinearEquationCPU(FRDGBuilder & GraphBuilder,const FRDGBufferRef & A,const FRDGBufferRef & B,const int32 NumOfElements,const FIntPoint BDim,const FRDGBufferRef & X)
```

AST · строки 550–581

```
558 Объявляет — FLinearSolverParameters* LinearSolverParameters = GraphBuilder.AllocParameters<FLinearSolverParameters>();
559 Записывает в LinearSolverParameters->A значение A
560 Записывает в LinearSolverParameters->B значение B
561 Записывает в LinearSolverParameters->X значение X
563 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("ReconstructWeights (Eigen CPU Sequential)"), LinearSolverParameters, ERDGPassFlags::Readback, [LinearSolverParameters, NumOfElements, BDim](FRHICommandListImmediate& RHICmdList) { NFORLinearSolveState.Update(NumOfElements, BDim.X, BDim.Y); // Copy W,Y and X to CPU CopyBufferFromGPUToCPU(RHICmdList, LinearSolverParameters->A->GetRHI(), LinearSolverParameters->A->GetSize() / LinearSolverParameters->A->GetStride(), NFORLinearSolveState.A); CopyBufferFromGPUToCPU(RHICmdList, LinearSolverParameters->B->GetRHI(), LinearSolverParameters->B->GetSize() / LinearSolverParameters->B->GetStride(), NFORLinearSolveState.B); NFORRegressionSolverCPU::Solve(NFORLinearSolveState); // Copy back CopyBufferFromCPUToGPU(RHICmdList, NFORLinearSolveState.B, LinearSolverParameters->B->GetSize() / LinearSolverParameters->B->GetStride(), LinearSolverParameters->X->GetRHI()); })
```

<a id="sym-277015"></a>

## SolveLinearEquationCPU::__anon782ca8bd0202

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.cpp, строка 565 · function

```
SolveLinearEquationCPU::__anon782ca8bd0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 565–580

```
564 Захват лямбды — [LinearSolverParameters, NumOfElements, BDim]
566 Вызывает NFORLinearSolveState.Update(NumOfElements, BDim.X, BDim.Y)
569 Вызывает CopyBufferFromGPUToCPU(RHICmdList, LinearSolverParameters->A->GetRHI(), LinearSolverParameters->A->GetSize() / LinearSolverParameters->A->GetStride(), NFORLinearSolveState.A)
572 Вызывает CopyBufferFromGPUToCPU(RHICmdList, LinearSolverParameters->B->GetRHI(), LinearSolverParameters->B->GetSize() / LinearSolverParameters->B->GetStride(), NFORLinearSolveState.B)
575 Вызывает NFORRegressionSolverCPU::Solve(NFORLinearSolveState)
578 Вызывает CopyBufferFromCPUToGPU(RHICmdList, NFORLinearSolveState.B, LinearSolverParameters->B->GetSize() / LinearSolverParameters->B->GetStride(), LinearSolverParameters->X->GetRHI())
```

<a id="sym-277016"></a>

## SolveWeightedLSRCPU

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.h, строка 11 · prototype

```
void SolveWeightedLSRCPU(FRDGBuilder & GraphBuilder,const FSceneView & View,const FRDGBufferRef & Feature,const FRDGTextureRef & Radiance,const FRDGBufferRef & NonLocalMeanWeightsBuffer,const FRDGTextureRef & FilteredRadiance,const FWeightedLSRDesc & WeightedLSRDesc,const FRDGBufferRef Radiances,const FRDGTextureRef & SourceAlbedo)
```

[Разбор связанной реализации](symbols-0278.md#sym-277012)

<a id="sym-277017"></a>

## SolveLinearEquationCPU

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Private/NFORRegressionCPUSolver.h, строка 23 · prototype

```
void SolveLinearEquationCPU(FRDGBuilder & GraphBuilder,const FRDGBufferRef & A,const FRDGBufferRef & B,const int32 NumOfElements,const FIntPoint BDim,const FRDGBufferRef & X)
```

[Разбор связанной реализации](symbols-0278.md#sym-277014)

Комментарий исходника

```
Solve AX=B
```

<a id="sym-277018"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Public/NFORDenoise.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNFORDenoise,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-277019"></a>

## FNFORDenoiseModule::StartupModule

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Public/NFORDenoise.h, строка 16 · prototype

```
void FNFORDenoiseModule::StartupModule()
```

[Разбор связанной реализации](symbols-0277.md#sym-276833)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-277020"></a>

## FNFORDenoiseModule::ShutdownModule

Plugins/Experimental/NFORDenoise/Source/NFORDenoise/Public/NFORDenoise.h, строка 17 · prototype

```
void FNFORDenoiseModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0277.md#sym-276834)

<a id="sym-277021"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTests.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogNNEModelTests)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-277022"></a>

## UE::NNEModelTests::Private::InsertAdditionalFile

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTests.cpp, строка 24 · function

```
bool UE::NNEModelTests::Private::InsertAdditionalFile(const FString & RelativePath,const FString & AbsolutePath,TMap<FString,TArray<FString>> & AdditionalFiles)
```

AST · строки 24–49

```
26 Если (!FPaths::FileExists(AbsolutePath))
28   Вызывает UE_LOGF(LogNNEModelTests, Error, "Unable to find the file %ls", *AbsolutePath)
29   Возвращает false
32 Если (AdditionalFiles.Contains(RelativePath))
34   Объявляет — bool bFound = false;
35   Цикл — for (int32 i = 0; !bFound && i < AdditionalFiles[RelativePath].Num(); i++)
37     Обновляет bFound операцией |= с AdditionalFiles[RelativePath][i].Equals(AbsolutePath)
39   Если (!bFound)
41     Вызывает AdditionalFiles[RelativePath].Add(AbsolutePath)
44 Иначе
46   Вызывает AdditionalFiles.Add(RelativePath, { AbsolutePath })
48 Возвращает true
```

<a id="sym-277023"></a>

## UE::NNEModelTests::Private::InsertReferencedAsset

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTests.cpp, строка 51 · function

```
void UE::NNEModelTests::Private::InsertReferencedAsset(const FString & RelativePath,TArray<FSoftObjectPath> & AssetReferences)
```

AST · строки 51–66

```
53 Объявляет — bool bFound = false;
54 Цикл — for (int32 i = 0; !bFound && i < AssetReferences.Num(); i++)
56   Обновляет bFound операцией |= с AssetReferences[i].ToString().Equals(RelativePath)
58 Если (!bFound)
60   Вызывает AssetReferences.Add(RelativePath)
62 Иначе
64   Записывает в bFound значение false
```

<a id="sym-277024"></a>

## UE::NNEModelTests::Private::GetInputPathAndFileName

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTests.cpp, строка 68 · function

```
void UE::NNEModelTests::Private::GetInputPathAndFileName(const FInput & Input,FString & RelativePath,FString & FileName)
```

AST · строки 68–78

```
70 Записывает в RelativePath значение FPaths::Combine("Buffers", "Inputs")
71 Записывает в FileName значение FString("random_") + Input.Type
72 Объявляет — FString Initializer = Input.Initializer;
73 Если (!Initializer.Equals("random"))
75   Записывает в FileName значение FPaths::Combine(FPaths::GetPath(Initializer), FPaths::GetBaseFilename(Initializer))
77 Обновляет FileName операцией += с FString(".nned")
```

<a id="sym-277025"></a>

## UE::NNEModelTests::Private::GetOutputPath

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTests.cpp, строка 80 · function

```
FString UE::NNEModelTests::Private::GetOutputPath()
```

Возвращает результат FPaths::Combine с аргументами "Buffers", "Outputs". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает FPaths::Combine("Buffers", "Outputs")
```

<a id="sym-277026"></a>

## UNNEModelTests::InitializeFromFile

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTests.cpp, строка 86 · function

```
bool UNNEModelTests::InitializeFromFile(const FString & FilePath,TMap<FString,TArray<FString>> & AdditionalFiles,TMap<FString,TSet<FString>> & RuntimeFilters)
```

AST · строки 86–163

```
88 Объявляет — using namespace UE::NNEModelTests::Private;
91 Если (!FFileHelper::LoadFileToString(ModelTestsDescription, *FilePath))
93   Возвращает false
97 Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(ModelTestsDescription);
98 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
99 Объявляет — FModelTests ModelTests;
100 Если (!FJsonSerializer::Deserialize(JsonReader, JsonObject) || !JsonObject.IsValid() || !ModelTests.FromJson(JsonObject))
102   Возвращает false
106 Объявляет — FString BasePath = FPaths::GetPath(FilePath);
107 Перебор — for (const FModelTest& Test : ModelTests.Tests)
110   Объявляет — FString RelativePath = FPaths::GetPath(Test.Model);
111   Объявляет — FString AbsolutePath = FPaths::ConvertRelativePathToFull(BasePath, Test.Model);
112   Если (!InsertAdditionalFile(RelativePath, AbsolutePath, AdditionalFiles))
114     Возвращает false
116   Вызывает InsertReferencedAsset(GetAbsoluteAssetPath(Test.Model), TestAssetReferences)
119   Если (!RuntimeFilters.Contains(AbsolutePath))
121     Вызывает RuntimeFilters.Add(AbsolutePath, {})
123   Перебор — for (const FEnvironment& Environment : Test.Environments)
125     Вызывает RuntimeFilters[AbsolutePath].Add(Environment.Runtime)
129   Перебор — for (const FInput& Input : Test.Inputs)
131     Объявляет — FString FileName;
132     Вызывает GetInputPathAndFileName(Input, RelativePath, FileName)
133     Записывает в AbsolutePath значение FPaths::ConvertRelativePathToFull(BasePath, FPaths::Combine(RelativePath, FileName))
135     Если (!InsertAdditionalFile(RelativePath, AbsolutePath, AdditionalFiles))
137       Возвращает false
139     Вызывает InsertReferencedAsset(GetAbsoluteAssetPath(FPaths::Combine(RelativePath, FileName)), TestAssetReferences)
143   Записывает в RelativePath значение GetOutputPath()
144   Объявляет — FString BaseName = Test.Name.Replace(TEXT("."), TEXT("_")) + FString("_");
145   Объявляет — int32 OutputIndex = 0;
146   Объявляет — FString RelativeFilePath = FPaths::Combine(RelativePath, BaseName + FString::FromInt(OutputIndex) + FString(".nned"));
147   Записывает в AbsolutePath значение FPaths::ConvertRelativePathToFull(BasePath, RelativeFilePath)
148   Цикл с условием — while (FPaths::FileExists(AbsolutePath))
150     Если (!InsertAdditionalFile(RelativePath, AbsolutePath, AdditionalFiles))
152       Возвращает false
154     Вызывает InsertReferencedAsset(GetAbsoluteAssetPath(RelativeFilePath), TestAssetReferences)
156     Операция — OutputIndex++
157     Записывает в RelativeFilePath значение FPaths::Combine(RelativePath, BaseName + FString::FromInt(OutputIndex) + FString(".nned"))
158     Записывает в AbsolutePath значение FPaths::ConvertRelativePathToFull(BasePath, RelativeFilePath)
162 Возвращает true
```

<a id="sym-277027"></a>

## UNNEModelTests::GetFilteredModelTestParameters

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTests.cpp, строка 165 · function

```
bool UNNEModelTests::GetFilteredModelTestParameters(TArray<UE::NNEModelTests::FModelTestParameters> & ModelTestParameters)
```

AST · строки 165–272

```
167 Объявляет — using namespace UE::NNEModelTests::Private;
170 Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(ModelTestsDescription);
171 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
172 Объявляет — FModelTests ModelTests;
173 Если (!FJsonSerializer::Deserialize(JsonReader, JsonObject) || !JsonObject.IsValid() || !ModelTests.FromJson(JsonObject))
175   Возвращает false
179 Перебор — for (const FModelTest& Test : ModelTests.Tests)
182   Объявляет — UE::NNEModelTests::FModelTestParameters Parameters;
183   Перебор — for (const FEnvironment& Environment : Test.Environments)
185     Объявляет — const FRequirements& Requirements = Environment.Requirements;
186     Объявляет — bool bMeetsRequirements = true;
189     Если (Requirements.PlatformOr.Num() > 0)
191       Записывает в bMeetsRequirements значение false
192       Перебор — for (const FString& Platform : Requirements.PlatformOr)
194         Если (Platform.Equals(UGameplayStatics::GetPlatformName()))
196           Записывает в bMeetsRequirements значение true
200     Если (!bMeetsRequirements)
202       Вызывает Parameters.Runtimes.Add({ Environment.Interface, Environment.Runtime, Environment.AbsoluteTolerance, Environment.RelativeTolerance, FString::Printf(TEXT("Skipping %s on platform %s as not required"), *Test.Name, *UGameplayStatics::GetPlatformName()) })
203       Переходит к следующей итерации — continue;
207     Если (Requirements.NNEShaders.Len() > 0)
209       Если (Requirements.NNEShaders.Equals("yes"))
211         Обновляет bMeetsRequirements операцией &= с FDataDrivenShaderPlatformInfo::GetSupportsNNEShaders(GMaxRHIShaderPlatform)
214     Если (!bMeetsRequirements)
216       Вызывает Parameters.Runtimes.Add({ Environment.Interface, Environment.Runtime, Environment.AbsoluteTolerance, Environment.RelativeTolerance, FString::Printf(TEXT("Skipping %s due to missing NNE shader support on the current system"), *Test.Name) })
217       Переходит к следующей итерации — continue;
221     Если (Requirements.NPU.Len() > 0)
223       Если (Requirements.NPU.Equals("yes"))
225         Обновляет bMeetsRequirements операцией &= с UE::NNE::GetAllRuntimeNames<INNERuntimeNPU>().Num() > 0
228     Если (!bMeetsRequirements)
230       Вызывает Parameters.Runtimes.Add({ Environment.Interface, Environment.Runtime, Environment.AbsoluteTolerance, Environment.RelativeTolerance, FString::Printf(TEXT("Skipping %s due to missing NPU support on the current system"), *Test.Name) })
231       Переходит к следующей итерации — continue;
234     Вызывает Parameters.Runtimes.Add({ Environment.Interface, Environment.Runtime, Environment.AbsoluteTolerance, Environment.RelativeTolerance, FString("")})
237   Если (Parameters.Runtimes.Num() > 0)
240     Записывает в Parameters.TestName значение Test.Name
241     Записывает в Parameters.ModelPath значение GetAbsoluteAssetPath(Test.Model)
244     Перебор — for (const FInput& Input : Test.Inputs)
246       Объявляет — FString RelativePath;
247       Объявляет — FString FileName;
248       Вызывает GetInputPathAndFileName(Input, RelativePath, FileName)
249       Объявляет — FString InputPath = GetAbsoluteAssetPath(RelativePath + "/" + FileName);
250       Вызывает Parameters.Inputs.Add({ InputPath, Input.Shape, Input.Type })
254     Объявляет — FString OutputBasePath = (GetBasePath() + GetOutputPath() + "/").Replace(TEXT("//"), TEXT("/"));
255     Объявляет — FString OutputBaseName = Test.Name.Replace(TEXT("."), TEXT("_")) + FString("_");
256     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
257     Объявляет — int32 OutputIndex = 0;
258     Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(OutputBasePath + OutputBaseName + FString::FromInt(OutputIndex) + "." + OutputBaseName + FString::FromInt(OutputIndex));
259     Цикл с условием — while (AssetData.IsValid())
261       Вызывает Parameters.Outputs.Add(AssetData.GetObjectPathString())
262       Операция — OutputIndex++
263       Записывает в AssetData значение AssetRegistryModule.Get().GetAssetByObjectPath(OutputBasePath + OutputBaseName + FString::FromInt(OutputIndex) + "." + OutputBaseName + FString::FromInt(OutputIndex))
267     Вызывает ModelTestParameters.Add(Parameters)
271 Возвращает true
```

<a id="sym-277028"></a>

## UNNEModelTests::GetBasePath

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTests.cpp, строка 274 · function

```
FString UNNEModelTests::GetBasePath()
```

AST · строки 274–284

```
276 Объявляет — TArray<FString> PathParts;
277 Вызывает this->GetPathName().ParseIntoArray(PathParts, TEXT("/"))
278 Объявляет — FString BasePath = "/";
279 Цикл — for (int32 i = 0; i < PathParts.Num() - 1; i++)
281   Обновляет BasePath операцией += с PathParts[i] + "/"
283 Возвращает BasePath
```

<a id="sym-277029"></a>

## UNNEModelTests::GetAbsoluteAssetPath

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTests.cpp, строка 286 · function

```
FString UNNEModelTests::GetAbsoluteAssetPath(const FString & RelativeAssetPath)
```

AST · строки 286–294

```
288 Объявляет — FString BasePath = GetBasePath();
290 Объявляет — FString AbsoluteAssetPath = (BasePath + RelativeAssetPath).Replace(TEXT("//"), TEXT("/"));
291 Записывает в AbsoluteAssetPath значение FPaths::ChangeExtension(AbsoluteAssetPath, FPaths::GetBaseFilename(RelativeAssetPath))
293 Возвращает AbsoluteAssetPath
```

<a id="sym-277030"></a>

## UNNEModelTestData::Serialize

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTests.cpp, строка 296 · function

```
void UNNEModelTestData::Serialize(FArchive & Ar)
```

AST · строки 296–317

```
298 Если (Ar.IsSaving() || Ar.IsCountingMemory())
300   Объявляет — uint64 DataSize = Data.Num();
301   Операция — Ar << DataSize
302   Если (DataSize > 0)
304     Вызывает Ar.Serialize((void*)Data.GetData(), DataSize)
307 Иначе
307   Если (Ar.IsLoading())
309     Объявляет — uint64 DataSize = 0;
310     Операция — Ar << DataSize
311     Если (DataSize > 0)
313       Вызывает Data.SetNumUninitialized(DataSize)
314       Вызывает Ar.Serialize((void*)Data.GetData(), DataSize)
```

<a id="sym-277031"></a>

## UNNEModelTestData::InitializeFromFile

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTests.cpp, строка 319 · function

```
bool UNNEModelTestData::InitializeFromFile(const FString & FilePath)
```

AST · строки 319–325

```
321 Объявляет — TArray<uint8> UnalignedData;
322 Объявляет — bool bResult = FFileHelper::LoadFileToArray(UnalignedData, *FilePath);
323 Записывает в Data значение UnalignedData
324 Возвращает bResult
```

<a id="sym-277032"></a>

## UNNEModelTestData::GetData

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTests.cpp, строка 327 · function

```
TConstArrayView64<uint8> UNNEModelTestData::GetData()
```

AST · строки 327–330

```
329 Возвращает Data
```

<a id="sym-277033"></a>

## FNNEModelTestBase::GetTests

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 41 · function

```
IMPLEMENT_COMPLEX_AUTOMATION_TEST_PRIVATE (FNNEModelTestBase,FAutomationTestBase,"NNEModelTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter,__FILE__,__LINE__)void FNNEModelTestBase::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-277034"></a>

## FNNEModelTestBase::RunTest

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 42 · function

```
bool FNNEModelTestBase::RunTest(const FString & Parameters)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-277035"></a>

## UE::NNEModelTests::Private::__anon1bc292310102

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 54 · function

```
UE::NNEModelTests::Private::__anon1bc292310102()
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — []
55 Объявляет — FNNEModelTestsModule& ModelTestsModule = FModuleManager::LoadModuleChecked<FNNEModelTestsModule>("NNEModelTests");
56 Вызывает ModelTestsModule.ReloadModelTests()
```

<a id="sym-277036"></a>

## UE::NNEModelTests::Private::RDG_BUFFER_ACCESS_ARRAY

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 47 · prototype

```
FReadbackPassParameters, UE::NNEModelTests::Private::RDG_BUFFER_ACCESS_ARRAY(Buffers)
```

[Одноимённые определения макроса](macros.md#macro-1712)

<a id="sym-277037"></a>

## UE::NNEModelTests::Private::__anon1bc292310202

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 65 · function

```
UE::NNEModelTests::Private::__anon1bc292310202()
```

Лямбда AST · строки 65–81

```
64 Захват лямбды — []
66 Объявляет — FNNEModelTestsModule& ModelTestsModule = FModuleManager::LoadModuleChecked<FNNEModelTestsModule>("NNEModelTests");
68 Объявляет — int32 NumSuccesses = 0;
69 Объявляет — int32 NumSkipped = 0;
70 Объявляет — int32 Total = 0;
71 Если (ModelTestsModule.RunModelTests(NumSuccesses, NumSkipped, Total))
73   Вызывает UE_LOGF(LogNNEModelTests, Log, "SUCCESS")
74   Вызывает UE_LOGF(LogNNEModelTests, Log, "Summary: %d Tests / %d Fails / %d Skips", Total, Total - NumSuccesses - NumSkipped, NumSkipped)
76 Иначе
78   Вызывает UE_LOGF(LogNNEModelTests, Error, "FAIL")
79   Вызывает UE_LOGF(LogNNEModelTests, Error, "Summary: %d Tests / %d Fails / %d Skips", Total, Total - NumSuccesses - NumSkipped, NumSkipped)
```

<a id="sym-277038"></a>

## UE::NNEModelTests::Private::GetTypeFromString

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 85 · function

```
ENNETensorDataType UE::NNEModelTests::Private::GetTypeFromString(const FString & TypeString)
```

AST · строки 85–152

```
87 Если (TypeString.Equals("Char"))
89   Возвращает ENNETensorDataType::Char
91 Если (TypeString.Equals("Boolean"))
93   Возвращает ENNETensorDataType::Boolean
95 Если (TypeString.Equals("Half"))
97   Возвращает ENNETensorDataType::Half
99 Если (TypeString.Equals("Float"))
101   Возвращает ENNETensorDataType::Float
103 Если (TypeString.Equals("Double"))
105   Возвращает ENNETensorDataType::Double
107 Если (TypeString.Equals("Int8"))
109   Возвращает ENNETensorDataType::Int8
111 Если (TypeString.Equals("Int16"))
113   Возвращает ENNETensorDataType::Int16
115 Если (TypeString.Equals("Int32"))
117   Возвращает ENNETensorDataType::Int32
119 Если (TypeString.Equals("Int64"))
121   Возвращает ENNETensorDataType::Int64
123 Если (TypeString.Equals("UInt8"))
125   Возвращает ENNETensorDataType::UInt8
127 Если (TypeString.Equals("UInt16"))
129   Возвращает ENNETensorDataType::UInt16
131 Если (TypeString.Equals("UInt32"))
133   Возвращает ENNETensorDataType::UInt32
135 Если (TypeString.Equals("UInt64"))
137   Возвращает ENNETensorDataType::UInt64
139 Если (TypeString.Equals("Complex64"))
141   Возвращает ENNETensorDataType::Complex64
143 Если (TypeString.Equals("Complex128"))
145   Возвращает ENNETensorDataType::Complex128
147 Если (TypeString.Equals("BFloat16"))
149   Возвращает ENNETensorDataType::BFloat16
151 Возвращает ENNETensorDataType::None
```

<a id="sym-277039"></a>

## UE::NNEModelTests::Private::FDefaultElementConverter::operator ()

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 157 · function

```
double UE::NNEModelTests::Private::FDefaultElementConverter::operator ()(const T & Element)
```

AST · строки 157–160

```
159 Возвращает (double)Element
```

<a id="sym-277040"></a>

## UE::NNEModelTests::Private::FHalfElementConverter::operator ()

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 165 · function

```
double UE::NNEModelTests::Private::FHalfElementConverter::operator ()(const uint16 & Element)
```

AST · строки 165–168

```
167 Возвращает (double)FGenericPlatformMath::LoadHalf(&Element)
```

<a id="sym-277041"></a>

## UE::NNEModelTests::Private::CompareData

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 172 · function

```
bool UE::NNEModelTests::Private::CompareData(void * Result,void * Reference,int32 NumElements,double AbsoluteTolerance,double RelativeTolerance,bool & bContainsNaNs,double & AbsoluteError,double & RelativeError)
```

AST · строки 172–209

```
174 Объявляет — T* ResultBuffer = (T*)Result;
175 Объявляет — T* ReferenceBuffer = (T*)Reference;
177 Объявляет — F Converter;
179 Записывает в bContainsNaNs значение false
180 Записывает в AbsoluteError значение 0.0
181 Записывает в RelativeError значение 0.0
182 Объявляет — bool bResult = true;
183 Цикл — for (int32 i = 0; i < NumElements; i++)
185   Объявляет — double ResultElement = Converter(ResultBuffer[i]);
186   Объявляет — double ReferenceElement = Converter(ReferenceBuffer[i]);
188   Если (FMath::IsNaN(ResultElement))
190     Записывает в bContainsNaNs значение true
191     Возвращает false
195   Объявляет — double AbsDiff = FMath::Abs<double>(ResultElement - ReferenceElement);
196   Объявляет — double AbsRef = FMath::Abs<double>(ReferenceElement);
197   Объявляет — double Threshold = AbsoluteTolerance + RelativeTolerance * AbsRef;
198   Если (AbsDiff > Threshold)
200     Записывает в bResult значение false
203   Объявляет — double Temp = AbsDiff / AbsRef;
204   Записывает в RelativeError значение RelativeError > Temp ? RelativeError : Temp
205   Записывает в AbsoluteError значение AbsoluteError > AbsDiff ? AbsoluteError : AbsDiff
208 Возвращает bResult
```

<a id="sym-277042"></a>

## UE::NNEModelTests::Private::FDefaultElementStringConverter::operator ()

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 214 · function

```
FString UE::NNEModelTests::Private::FDefaultElementStringConverter::operator ()(const T & Element)
```

AST · строки 214–229

```
216 Если (std::is_floating_point_v<T>)
218   Возвращает FString::SanitizeFloat((float)Element)
220 Иначе
220   Если (std::is_integral_v<T>)
222     Возвращает FString::FromInt(Element)
224   Иначе
227     Возвращает {}
```

<a id="sym-277043"></a>

## UE::NNEModelTests::Private::FHalfElementStringConverter::operator ()

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 234 · function

```
FString UE::NNEModelTests::Private::FHalfElementStringConverter::operator ()(const uint16 & Element)
```

AST · строки 234–237

```
236 Возвращает FString::SanitizeFloat((float)FGenericPlatformMath::LoadHalf(&Element))
```

<a id="sym-277044"></a>

## UE::NNEModelTests::Private::DebugPrintBufferContentTyped

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 241 · function

```
void UE::NNEModelTests::Private::DebugPrintBufferContentTyped(const FString & Label,void * Buffer,int32 NumElements,int32 NumShow,int32 ShowOffset)
```

AST · строки 241–262

```
243 Объявляет — const int32 Num = FMath::Max(FMath::Min(ShowOffset + NumShow, NumElements) - ShowOffset, 0);
245 Объявляет — T* BufferAccess = (T*)Buffer;
246 Объявляет — FConverter Converter;
248 Объявляет — TArray<FString> ElementStrings;
249 Цикл — for (int32 i = 0; i < Num; i++)
251   Вызывает ElementStrings.Add(Converter(BufferAccess[ShowOffset + i]))
254 Если (LogError)
256   Вызывает UE_LOGF(LogNNEModelTests, Error, "%ls: %ls", *Label, *FString::Join(ElementStrings, TEXT(", ")))
258 Иначе
260   Вызывает UE_LOGF(LogNNEModelTests, Log, "%ls: %ls", *Label, *FString::Join(ElementStrings, TEXT(", ")))
```

<a id="sym-277045"></a>

## UE::NNEModelTests::Private::DebugPrintBufferContent

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 265 · function

```
void UE::NNEModelTests::Private::DebugPrintBufferContent(const FString & Label,void * Buffer,int32 NumElements,ENNETensorDataType Type,int32 NumShow=10,int32 ShowOffset=0)
```

AST · строки 265–312

```
267 Выбор ветви — switch (Type)
269   Ветка ENNETensorDataType::Double
270     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContentTyped<double, UE::NNEModelTests::Private::FDefaultElementStringConverter<double>, LogError>(Label, Buffer, NumElements, NumShow, ShowOffset)
271     Выходит из ближайшего цикла или switch — break;
272   Ветка ENNETensorDataType::Float
273     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContentTyped<float, UE::NNEModelTests::Private::FDefaultElementStringConverter<float>, LogError>(Label, Buffer, NumElements, NumShow, ShowOffset)
274     Выходит из ближайшего цикла или switch — break;
275   Ветка ENNETensorDataType::Half
276     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContentTyped<uint16, UE::NNEModelTests::Private::FHalfElementStringConverter, LogError>(Label, Buffer, NumElements, NumShow, ShowOffset)
277     Выходит из ближайшего цикла или switch — break;
278   Ветка ENNETensorDataType::Int64
279     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContentTyped<int64, UE::NNEModelTests::Private::FDefaultElementStringConverter<int64>, LogError>(Label, Buffer, NumElements, NumShow, ShowOffset)
280     Выходит из ближайшего цикла или switch — break;
281   Ветка ENNETensorDataType::Int32
282     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContentTyped<int32, UE::NNEModelTests::Private::FDefaultElementStringConverter<int32>, LogError>(Label, Buffer, NumElements, NumShow, ShowOffset)
283     Выходит из ближайшего цикла или switch — break;
284   Ветка ENNETensorDataType::Int16
285     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContentTyped<int16, UE::NNEModelTests::Private::FDefaultElementStringConverter<int16>, LogError>(Label, Buffer, NumElements, NumShow, ShowOffset)
286     Выходит из ближайшего цикла или switch — break;
287   Ветка ENNETensorDataType::Int8
288     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContentTyped<int8, UE::NNEModelTests::Private::FDefaultElementStringConverter<int8>, LogError>(Label, Buffer, NumElements, NumShow, ShowOffset)
289     Выходит из ближайшего цикла или switch — break;
290   Ветка ENNETensorDataType::UInt64
291     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContentTyped<uint64, UE::NNEModelTests::Private::FDefaultElementStringConverter<uint64>, LogError>(Label, Buffer, NumElements, NumShow, ShowOffset)
292     Выходит из ближайшего цикла или switch — break;
293   Ветка ENNETensorDataType::UInt32
294     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContentTyped<uint32, UE::NNEModelTests::Private::FDefaultElementStringConverter<uint32>, LogError>(Label, Buffer, NumElements, NumShow, ShowOffset)
295     Выходит из ближайшего цикла или switch — break;
296   Ветка ENNETensorDataType::UInt16
297     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContentTyped<uint16, UE::NNEModelTests::Private::FDefaultElementStringConverter<uint16>, LogError>(Label, Buffer, NumElements, NumShow, ShowOffset)
298     Выходит из ближайшего цикла или switch — break;
299   Ветка ENNETensorDataType::UInt8
300     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContentTyped<uint8, UE::NNEModelTests::Private::FDefaultElementStringConverter<uint8>, LogError>(Label, Buffer, NumElements, NumShow, ShowOffset)
301     Выходит из ближайшего цикла или switch — break;
302   Ветка ENNETensorDataType::Boolean
303     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContentTyped<bool, UE::NNEModelTests::Private::FDefaultElementStringConverter<bool>, LogError>(Label, Buffer, NumElements, NumShow, ShowOffset)
304     Выходит из ближайшего цикла или switch — break;
305   Ветка ENNETensorDataType::Char
306     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContentTyped<char, UE::NNEModelTests::Private::FDefaultElementStringConverter<char>, LogError>(Label, Buffer, NumElements, NumShow, ShowOffset)
307     Выходит из ближайшего цикла или switch — break;
308   Ветка default
309     Вызывает unimplemented()
310     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-277046"></a>

## FNNEModelTest::FNNEModelTest

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 318 · function

```
FNNEModelTest::FNNEModelTest(const UE::NNEModelTests::FModelTestParameters & InModelTestParameters)
```

AST · строки 318–318

```
318 Инициализирует — : FNNEModelTestBase(InModelTestParameters.TestName), ModelTestParameters(InModelTestParameters)
318 Пустое тело функции.
```

<a id="sym-277047"></a>

## FNNEModelTest::~FNNEModelTest

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 320 · function

```
FNNEModelTest::~FNNEModelTest()
```

AST · строки 320–320

```
320 Пустое тело функции.
```

<a id="sym-277048"></a>

## FNNEModelTest::GetBeautifiedTestName

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 323 · function

```
FString FNNEModelTest::GetBeautifiedTestName() const
```

AST · строки 323–326

```
325 Возвращает ModelTestParameters.TestName
```

<a id="sym-277049"></a>

## FNNEModelTest::CanRunInEnvironment

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 328 · function

```
bool FNNEModelTest::CanRunInEnvironment(const FString & TestParams,FString * OutReason,bool * OutWarn) const
```

AST · строки 328–337

```
330 Объявляет — const int32 RuntimeIndex = FCString::Atoi(*TestParams);
331 Вызывает check(RuntimeIndex >= 0 && RuntimeIndex < ModelTestParameters.Runtimes.Num())
333 Объявляет — UE::NNEModelTests::FRuntimeParameters Runtime = ModelTestParameters.Runtimes[RuntimeIndex];
334 Записывает в *OutReason значение Runtime.SkipReason
335 Записывает в *OutWarn значение false
336 Возвращает Runtime.SkipReason.Len() < 1
```

<a id="sym-277050"></a>

## FNNEModelTest::GetTests

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 339 · function

```
void FNNEModelTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 339–361

```
341 Объявляет — const int32 NumRuntimes = ModelTestParameters.Runtimes.Num();
342 Вызывает OutBeautifiedNames.Reserve(NumRuntimes)
343 Вызывает OutTestCommands.Reserve(NumRuntimes)
345 Объявляет — const FString& FullName = ModelTestParameters.TestName;
346 Объявляет — FString ShortName = FullName;
348 Объявляет — int32 LastDot = INDEX_NONE;
349 Если (FullName.FindLastChar(TEXT('.'), LastDot) && (LastDot + 1) < FullName.Len())
351   Записывает в ShortName значение FullName.Mid(LastDot + 1)
355 Цикл — for (int32 i = 0; i < NumRuntimes; i++)
357   Объявляет — const UE::NNEModelTests::FRuntimeParameters& Runtime = ModelTestParameters.Runtimes[i];
358   Вызывает OutBeautifiedNames.Add((FString::Printf(TEXT("%s::%s:%s"), *ShortName, *Runtime.RuntimeName, *Runtime.Interface)))
359   Вызывает OutTestCommands.Add(FString::FromInt(i))
```

<a id="sym-277051"></a>

## FNNEModelTest::RunTest

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 363 · function

```
bool FNNEModelTest::RunTest(const FString & Parameter)
```

AST с фрагментами · строки 363–878

```
366 Объявляет — TObjectPtr<UNNEModelData> ModelData = LoadObject<UNNEModelData>(GetTransientPackage(), *ModelTestParameters.ModelPath);
367 Если (!ModelData)
369   Вызывает UE_LOGF(LogNNEModelTests, Error, "Unable to load UNNEModelData from %ls", *ModelTestParameters.ModelPath)
370   Возвращает false
374 Объявляет — TArray<TObjectPtr<UNNEModelTestData>> Inputs;
375 Объявляет — TArray<int32> InputOffsets;
376 Объявляет — TArray<UE::NNE::FTensorShape> InputShapes;
377 Объявляет — TArray<ENNETensorDataType> InputTypes;
378 Объявляет — TMap<FString, int32> OffsetMap;
379 Перебор — for (const UE::NNEModelTests::FInput& Input : ModelTestParameters.Inputs)
381   Объявляет — TObjectPtr<UNNEModelTestData> InputData = LoadObject<UNNEModelTestData>(GetTransientPackage(), *Input.Path);
382   Если (!InputData)
384     Вызывает UE_LOGF(LogNNEModelTests, Error, "Unable to load UNNEModelTestData from %ls", *Input.Path)
385     Возвращает false
387   Вызывает Inputs.Add(InputData)
389   Если (OffsetMap.Contains(Input.Path))
391     Вызывает InputOffsets.Add(OffsetMap[Input.Path])
392     Обновляет OffsetMap[Input.Path] операцией += с NNEMODELTESTS_TENSOR_DATA_ALIGNMENT
394   Иначе
396     Вызывает InputOffsets.Add(0)
397     Вызывает OffsetMap.Add(Input.Path, NNEMODELTESTS_TENSOR_DATA_ALIGNMENT)
400   Объявляет — TArray<uint32> ShapeArray;
401   Перебор — for (int32 Dim : Input.Shape)
403     Если (Dim < 0)
405       Вызывает UE_LOGF(LogNNEModelTests, Error, "Invalid shape for input %ls", *Input.Path)
406       Возвращает false
408     Вызывает ShapeArray.Emplace(Dim)
410   Объявляет — UE::NNE::FTensorShape Shape = UE::NNE::FTensorShape::Make(ShapeArray);
411   Вызывает InputShapes.Add(Shape)
413   Объявляет — ENNETensorDataType Type = UE::NNEModelTests::Private::GetTypeFromString(Input.Type);
414   Если (Type == ENNETensorDataType::None)
416     Вызывает UE_LOGF(LogNNEModelTests, Error, "Invalid type %ls for input %ls", *Input.Type, *Input.Path)
417     Возвращает false
419   Вызывает InputTypes.Add(Type)
421   Если ((uint64)Shape.Volume() * (uint64)UE::NNE::GetTensorDataTypeSizeInBytes(Type) > (uint64)InputData->GetData().Num())
423     Вызывает UE_LOGF(LogNNEModelTests, Error, "Not enough input data for input %ls", *Input.Path)
424     Возвращает false
429 Объявляет — TArray<TObjectPtr<UNNEModelTestData>> ReferenceOutputs;
430 Объявляет — TArray<TArray<uint8, TAlignedHeapAllocator<NNEMODELTESTS_TENSOR_DATA_ALIGNMENT>>> Outputs;
431 Перебор — for (const FString& OutputPath : ModelTestParameters.Outputs)
433   Объявляет — TObjectPtr<UNNEModelTestData> OutputData = LoadObject<UNNEModelTestData>(GetTransientPackage(), *OutputPath);
434   Если (!OutputData)
436     Вызывает UE_LOGF(LogNNEModelTests, Error, "Unable to load UNNEModelTestData from %ls", *OutputPath)
437     Возвращает false
439   Вызывает ReferenceOutputs.Add(OutputData)
440   Объявляет — TArray<uint8, TAlignedHeapAllocator<NNEMODELTESTS_TENSOR_DATA_ALIGNMENT>> TempOutput;
441   Вызывает TempOutput.SetNumUninitialized(OutputData->GetData().Num())
442   Вызывает Outputs.Add(MoveTemp(TempOutput))
445 Объявляет — const int32 RuntimeIndex = FCString::Atoi(*Parameter);
446 Вызывает check(RuntimeIndex >= 0 && RuntimeIndex < ModelTestParameters.Runtimes.Num())
448 Объявляет — UE::NNEModelTests::FRuntimeParameters RuntimeParameters = ModelTestParameters.Runtimes[RuntimeIndex];
449 Вызывает checkf(RuntimeParameters.SkipReason.Len() < 1, TEXT("Trying to run a test that should be skipped (%s)"), *RuntimeParameters.SkipReason)
451 Объявляет — TSharedPtr<UE::NNE::IModelInstanceRunSync> ModelInstanceRunSync;
452 Объявляет — TSharedPtr<UE::NNE::IModelInstanceRDG> ModelInstanceRDG;
453 Если (RuntimeParameters.Interface.Equals("INNERuntimeCPU"))
455   Объявляет — TWeakInterfacePtr<INNERuntimeCPU> Runtime = UE::NNE::GetRuntime<INNERuntimeCPU>(RuntimeParameters.RuntimeName);
456   Если (!Runtime.IsValid())
458     Вызывает UE_LOGF(LogNNEModelTests, Error, "Could not find runtime %ls implementing interface %ls", *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
459     Возвращает false
462   Объявляет — TSharedPtr<UE::NNE::IModelCPU> Model = Runtime->CreateModelCPU(ModelData);
463   Если (!Model.IsValid())
465     Вызывает UE_LOGF(LogNNEModelTests, Error, "Could not create the model from %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath , *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
466     Возвращает false
469   Записывает в ModelInstanceRunSync значение Model->CreateModelInstanceCPU()
470   Если (!ModelInstanceRunSync.IsValid())
472     Вызывает UE_LOGF(LogNNEModelTests, Error, "Could not create the model instance from %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
473     Возвращает false
476 Иначе
476   Если (RuntimeParameters.Interface.Equals("INNERuntimeGPU"))
478     Объявляет — TWeakInterfacePtr<INNERuntimeGPU> Runtime = UE::NNE::GetRuntime<INNERuntimeGPU>(RuntimeParameters.RuntimeName);
479     Если (!Runtime.IsValid())
481       Вызывает UE_LOGF(LogNNEModelTests, Error, "Could not find runtime %ls implementing interface %ls", *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
482       Возвращает false
485     Объявляет — TSharedPtr<UE::NNE::IModelGPU> Model = Runtime->CreateModelGPU(ModelData);
486     Если (!Model.IsValid())
488       Вызывает UE_LOGF(LogNNEModelTests, Error, "Could not create the model from %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
489       Возвращает false
492     Записывает в ModelInstanceRunSync значение Model->CreateModelInstanceGPU()
493     Если (!ModelInstanceRunSync.IsValid())
495       Вызывает UE_LOGF(LogNNEModelTests, Error, "Could not create the model instance from %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
496       Возвращает false
499   Иначе
499     Если (RuntimeParameters.Interface.Equals("INNERuntimeNPU"))
501       Объявляет — TWeakInterfacePtr<INNERuntimeNPU> Runtime = UE::NNE::GetRuntime<INNERuntimeNPU>(RuntimeParameters.RuntimeName);
502       Если (!Runtime.IsValid())
504         Вызывает UE_LOGF(LogNNEModelTests, Error, "Could not find runtime %ls implementing interface %ls", *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
505         Возвращает false
508       Объявляет — TSharedPtr<UE::NNE::IModelNPU> Model = Runtime->CreateModelNPU(ModelData);
509       Если (!Model.IsValid())
511         Вызывает UE_LOGF(LogNNEModelTests, Error, "Could not create the model from %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
512         Возвращает false
515       Записывает в ModelInstanceRunSync значение Model->CreateModelInstanceNPU()
516       Если (!ModelInstanceRunSync.IsValid())
518         Вызывает UE_LOGF(LogNNEModelTests, Error, "Could not create the model instance from %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
519         Возвращает false
522     Иначе
522       Если (RuntimeParameters.Interface.Equals("INNERuntimeRDG"))
524         Объявляет — TWeakInterfacePtr<INNERuntimeRDG> Runtime = UE::NNE::GetRuntime<INNERuntimeRDG>(RuntimeParameters.RuntimeName);
525         Если (!Runtime.IsValid())
527           Вызывает UE_LOGF(LogNNEModelTests, Error, "Could not find runtime %ls implementing interface %ls", *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
528           Возвращает false
531         Объявляет — TSharedPtr<UE::NNE::IModelRDG> Model = Runtime->CreateModelRDG(ModelData);
532         Если (!Model.IsValid())
534           Вызывает UE_LOGF(LogNNEModelTests, Error, "Could not create the model from %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
535           Возвращает false
538         Записывает в ModelInstanceRDG значение Model->CreateModelInstanceRDG()
539         Если (!ModelInstanceRDG.IsValid())
541           Вызывает UE_LOGF(LogNNEModelTests, Error, "Could not create the model instance from %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
542           Возвращает false
545       Иначе
547         Вызывает UE_LOGF(LogNNEModelTests, Error, "Unknown interface %ls", *RuntimeParameters.Interface)
548         Возвращает false
552 Объявляет — TArray<UE::NNE::FTensorShape> OutputShapes;
553 Объявляет — TArray<ENNETensorDataType> OutputTypes;
554 Если (ModelInstanceRunSync.IsValid())
557   Если (ModelInstanceRunSync->SetInputTensorShapes(InputShapes) != UE::NNE::IModelInstanceRunSync::ESetInputTensorShapesStatus::Ok)
559     Вызывает UE_LOGF(LogNNEModelTests, Error, "Failed to set the input shapes of %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
560     Возвращает false
564   Объявляет — TArray<UE::NNE::FTensorBindingCPU> InputBindings;
565   Цикл — for (int32 i = 0; i < Inputs.Num(); i++)
567     Объявляет — UE::NNE::FTensorBindingCPU Binding;
568     Записывает в Binding.Data значение (void*)&Inputs[i]->GetData().GetData()[InputOffsets[i]]
569     Записывает в checkf((uint64)Binding.Data % NNEMODELTESTS_TENSOR_DATA_ALIGNMENT == 0, TEXT("Tensor input data must be aligned")) Binding.SizeInBytes значение (uint64)InputShapes[i].Volume() * (uint64)UE::NNE::GetTensorDataTypeSizeInBytes(InputTypes[i])
571     Вызывает InputBindings.Add(Binding)
573   Если (InputBindings.Num() < 1)
575     Вызывает UE_LOGF(LogNNEModelTests, Error, "Not enough input values to run %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
576     Возвращает false
580   Объявляет — TArray<UE::NNE::FTensorBindingCPU> OutputBindings;
581   Цикл — for (int32 i = 0; i < Outputs.Num(); i++)
583     Объявляет — UE::NNE::FTensorBindingCPU Binding;
584     Записывает в Binding.Data значение (void*)Outputs[i].GetData()
585     Записывает в checkf((uint64)Binding.Data % NNEMODELTESTS_TENSOR_DATA_ALIGNMENT == 0, TEXT("Tensor output data must be aligned")) Binding.SizeInBytes значение (uint64)Outputs[i].Num()
587     Вызывает OutputBindings.Add(Binding)
591   Если (ModelInstanceRunSync->RunSync(InputBindings, OutputBindings) != UE::NNE::IModelInstanceRunSync::ERunSyncStatus::Ok)
593     Вызывает UE_LOGF(LogNNEModelTests, Error, "Failed to run inference on %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
594     Возвращает false
598   Записывает в OutputShapes значение ModelInstanceRunSync->GetOutputTensorShapes()
599   Объявляет — TConstArrayView<UE::NNE::FTensorDesc> OutputDescs = ModelInstanceRunSync->GetOutputTensorDescs();
600   Если (OutputShapes.Num() != ReferenceOutputs.Num() || OutputShapes.Num() != OutputDescs.Num())
602     Вызывает UE_LOGF(LogNNEModelTests, Error, "Invalid number of outputs when running inference on %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
603     Возвращает false
607   Объявляет — bool bValidOutputs = true;
608   Цикл — for (int32 i = 0; i < OutputDescs.Num(); i++)
610     Объявляет — int32 NumOutputBytes = OutputShapes[i].Volume() * OutputDescs[i].GetElementByteSize();
611     Если (NumOutputBytes != ReferenceOutputs[i]->GetData().Num() || NumOutputBytes != Outputs[i].Num())
613       Вызывает UE_LOGF(LogNNEModelTests, Error, "Invalid number of outputs when running inference on %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
614       Записывает в bValidOutputs значение false
615       Переходит к следующей итерации — continue;
617     Вызывает OutputTypes.Add(OutputDescs[i].GetDataType())
619   Если (!bValidOutputs)
621     Возвращает false
624 Иначе
624   Если (ModelInstanceRDG.IsValid())
627     Если (ModelInstanceRDG->SetInputTensorShapes(InputShapes) != UE::NNE::IModelInstanceRDG::ESetInputTensorShapesStatus::Ok)
629       Вызывает UE_LOGF(LogNNEModelTests, Error, "Failed to set the input shapes of %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
630       Возвращает false
634     Объявляет — FString ModelName = ModelTestParameters.ModelPath;
635     Объявляет — FEvent* Signal = FGenericPlatformProcess::GetSynchEventFromPool(true);
637     Ветка препроцессора — #if UE_BUILD_DEBUG
638       Объявляет — TMap<FString, TUniquePtr<FString>>& RDGBufferDebugNamesRef = RDGBufferDebugNames;
640     Вызывает Signal->Reset()
642     Вызывает ENQUEUE_RENDER_COMMAND(NNEModelTests) ( [&ModelName, &Inputs, &InputShapes, &InputTypes, &InputOffsets, &Outputs, ModelInstanceRDG, &Signal #if UE_BUILD_DEBUG ,&RDGBufferDebugNamesRef #endif ](FRHICommandListImmediate& RHICmdList) { #if UE_BUILD_DEBUG // Need to keep dynamic names because RDG does not copy them internally auto GetRDGBufferDebugName = [&RDGBufferDebugNamesRef] (const FString& DebugName) -> const TCHAR* { if (!RDGBufferDebugNamesRef.Contains(DebugName)) { RDGBufferDebugNamesRef.Emplace(DebugName, MakeUnique<FString>(DebugName)); } return **RDGBufferDebugNamesRef[DebugName]; }; #endif // Make sure we run on on the graphics pipeline ERHIPipeline Pipeline = RHICmdList.GetPipeline(); if (Pipeline == ERHIPipeline::None) { RHICmdList.SwitchPipeline(ERHIPipeline::Graphics); } FRDGBuilder RDGBuilder(RHICmdList); // Create the input bindings TArray<UE::NNE::FTensorBindingRDG> InputBindings; for (int32 i = 0; i < Inputs.Num(); i++) { uint64 NumElements = (uint64)InputShapes[i].Volume(); uint64 ElementSizeInBytes = (uint64)UE::NNE::GetTensorDataTypeSizeInBytes(InputTypes[i]); checkf(NNEMODELTESTS_RDG_BUFFER_MULTIPLE% ElementSizeInBytes == 0 || ElementSizeInBytes % NNEMODELTESTS_RDG_BUFFER_MULTIPLE == 0, TEXT("Invalid element multiple")); uint64 MinSizeMultiple = ElementSizeInBytes > NNEMODELTESTS_RDG_BUFFER_MULTIPLE ? ElementSizeInBytes : NNEMODELTESTS_RDG_BUFFER_MULTIPLE; uint64 SizeInBytes = FMath::DivideAndRoundUp(NumElements * ElementSizeInBytes, MinSizeMultiple) * MinSizeMultiple; UE::NNE::FTensorBindingRDG Binding; FRDGBufferDesc Desc = FRDGBufferDesc::CreateBufferDesc(ElementSizeInBytes, FMath::DivideAndRoundUp(SizeInBytes, ElementSizeInBytes)); Desc.Usage = EBufferUsageFlags(Desc.Usage | BUF_Static); #if UE_BUILD_DEBUG const TCHAR* BufferNameTmpPtr = GetRDGBufferDebugName(ModelName + TEXT(".Input.") + FString::FromInt(i)); Binding.Buffer = RDGBuilder.CreateBuffer(Desc, BufferNameTmpPtr, ERDGBufferFlags::None); #else Binding.Buffer = RDGBuilder.CreateBuffer(Desc, TEXT("NNEModelTests.InputBuffer"), ERDGBufferFlags::None); #endif RDGBuilder.QueueBufferUpload(Binding.Buffer, &Inputs[i]->GetData().GetData()[InputOffsets[i]], NumElements * ElementSizeInBytes, ERDGInitialDataFlags::NoCopy); InputBindings.Add(Binding); } // Create output bindings UE::NNEModelTests::Private::FReadbackPassParameters* ReadbackParameters = RDGBuilder.AllocParameters<UE::NNEModelTests::Private::FReadbackPassParameters>(); TArray<UE::NNE::FTensorBindingRDG> OutputBindings; for (int32 i = 0; i < Outputs.Num(); i++) { UE::NNE::FTensorBindingRDG Binding; FRDGBufferDesc Desc = FRDGBufferDesc::CreateBufferDesc(1, FMath::DivideAndRoundUp(Outputs[i].Num(), NNEMODELTESTS_RDG_BUFFER_MULTIPLE) * NNEMODELTESTS_RDG_BUFFER_MULTIPLE); Desc.Usage = EBufferUsageFlags(Desc.Usage | BUF_Static); #if UE_BUILD_DEBUG const TCHAR* BufferNameTmpPtr = GetRDGBufferDebugName(ModelName + TEXT(".Output.") + FString::FromInt(i)); Binding.Buffer = RDGBuilder.CreateBuffer(Desc, BufferNameTmpPtr, ERDGBufferFlags::None); #else Binding.Buffer = RDGBuilder.CreateBuffer(Desc, TEXT("NNEModelTests.OutputBuffer"), ERDGBufferFlags::None); #endif ReadbackParameters->Buffers.Emplace(Binding.Buffer, ERHIAccess::CopySrc); OutputBindings.Add(Binding); } // Enqueue the neural network ModelInstanceRDG->EnqueueRDG(RDGBuilder, InputBindings, OutputBindings); // Enqueue the copy back pass, passing the output buffers as arguments to be read TArray<FRHIGPUBufferReadback> Readbacks; RDGBuilder.AddPass( RDG_EVENT_NAME("FReadbackManager_EnqueueReadbacks"), ReadbackParameters, ERDGPassFlags::Readback | ERDGPassFlags::NeverCull, [&ReadbackParameters, &Readbacks, &ModelName, &Outputs](FRHICommandListImmediate& AddPassRHICmdList) { for (int32 i = 0; i < ReadbackParameters->Buffers.Num(); i++) { FRHIGPUBufferReadback& Readback = Readbacks.Emplace_GetRef(*(ModelName + FString(".BufferReadback.") + FString::FromInt(i))); Readback.EnqueueCopy(AddPassRHICmdList, ReadbackParameters->Buffers[i]->GetRHI(), Outputs[i].Num()); } } ); // Execute the graph and wait for it to be done RDGBuilder.Execute(); RHICmdList.SubmitAndBlockUntilGPUIdle(); // Copy the results for (int32 i = 0; i < Readbacks.Num(); i++) { FGenericPlatformMemory::Memcpy(Outputs[i].GetData(), Readbacks[i].Lock(Outputs[i].Num()), Outputs[i].Num()); Readbacks[i].Unlock(); } // Signal that the data is available Signal->Trigger(); } )
749     Вызывает Signal->Wait()
750     Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(Signal)
753     Записывает в OutputShapes значение ModelInstanceRDG->GetOutputTensorShapes()
754     Объявляет — TConstArrayView<UE::NNE::FTensorDesc> OutputDescs = ModelInstanceRDG->GetOutputTensorDescs();
755     Если (OutputShapes.Num() != ReferenceOutputs.Num() || OutputShapes.Num() != OutputDescs.Num())
757       Вызывает UE_LOGF(LogNNEModelTests, Error, "Invalid number of outputs when running inference on %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
758       Возвращает false
762     Объявляет — bool bValidOutputs = true;
763     Цикл — for (int32 i = 0; i < OutputDescs.Num(); i++)
765       Объявляет — int32 NumOutputBytes = OutputShapes[i].Volume() * OutputDescs[i].GetElementByteSize();
766       Если (NumOutputBytes != ReferenceOutputs[i]->GetData().Num() || NumOutputBytes != Outputs[i].Num())
768         Вызывает UE_LOGF(LogNNEModelTests, Error, "Invalid number of outputs when running inference on %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
769         Записывает в bValidOutputs значение false
770         Переходит к следующей итерации — continue;
772       Вызывает OutputTypes.Add(OutputDescs[i].GetDataType())
774     Если (!bValidOutputs)
776       Возвращает false
779   Иначе
781     Вызывает UE_LOGF(LogNNEModelTests, Error, "Failed to create a model instance from %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
782     Возвращает false
786 Объявляет — bool bResult = true;
787 Цикл — for (int32 i = 0; i < Outputs.Num(); i++)
789   Объявляет — int32 NumElements = OutputShapes[i].Volume();
790   Объявляет — bool bContainsNaNs = false;
791   Объявляет — double AbsoluteError = 0.0;
792   Объявляет — double RelativeError = 0.0;
793   Объявляет — bool bCurrentResult = false;
794   Объявляет — bool bUnimplementedDataType = false;
795   Выбор ветви — switch (OutputTypes[i])
797     Ветка ENNETensorDataType::Double
798       Записывает в bCurrentResult значение UE::NNEModelTests::Private::CompareData<double, UE::NNEModelTests::Private::FDefaultElementConverter<double>>((void*)Outputs[i].GetData(), (void*)ReferenceOutputs[i]->GetData().GetData(), NumElements, RuntimeParameters.AbsoluteError, RuntimeParameters.RelativeError, bContainsNaNs, AbsoluteError, RelativeError)
799       Выходит из ближайшего цикла или switch — break;
800     Ветка ENNETensorDataType::Float
801       Записывает в bCurrentResult значение UE::NNEModelTests::Private::CompareData<float, UE::NNEModelTests::Private::FDefaultElementConverter<float>>((void*)Outputs[i].GetData(), (void*)ReferenceOutputs[i]->GetData().GetData(), NumElements, RuntimeParameters.AbsoluteError, RuntimeParameters.RelativeError, bContainsNaNs, AbsoluteError, RelativeError)
802       Выходит из ближайшего цикла или switch — break;
803     Ветка ENNETensorDataType::Half
804       Записывает в bCurrentResult значение UE::NNEModelTests::Private::CompareData<uint16, UE::NNEModelTests::Private::FHalfElementConverter>((void*)Outputs[i].GetData(), (void*)ReferenceOutputs[i]->GetData().GetData(), NumElements, RuntimeParameters.AbsoluteError, RuntimeParameters.RelativeError, bContainsNaNs, AbsoluteError, RelativeError)
805       Выходит из ближайшего цикла или switch — break;
806     Ветка ENNETensorDataType::Int64
807       Записывает в bCurrentResult значение UE::NNEModelTests::Private::CompareData<int64, UE::NNEModelTests::Private::FDefaultElementConverter<int64>>((void*)Outputs[i].GetData(), (void*)ReferenceOutputs[i]->GetData().GetData(), NumElements, RuntimeParameters.AbsoluteError, RuntimeParameters.RelativeError, bContainsNaNs, AbsoluteError, RelativeError)
808       Выходит из ближайшего цикла или switch — break;
809     Ветка ENNETensorDataType::Int32
810       Записывает в bCurrentResult значение UE::NNEModelTests::Private::CompareData<int32, UE::NNEModelTests::Private::FDefaultElementConverter<int32>>((void*)Outputs[i].GetData(), (void*)ReferenceOutputs[i]->GetData().GetData(), NumElements, RuntimeParameters.AbsoluteError, RuntimeParameters.RelativeError, bContainsNaNs, AbsoluteError, RelativeError)
811       Выходит из ближайшего цикла или switch — break;
812     Ветка ENNETensorDataType::Int16
813       Записывает в bCurrentResult значение UE::NNEModelTests::Private::CompareData<int16, UE::NNEModelTests::Private::FDefaultElementConverter<int16>>((void*)Outputs[i].GetData(), (void*)ReferenceOutputs[i]->GetData().GetData(), NumElements, RuntimeParameters.AbsoluteError, RuntimeParameters.RelativeError, bContainsNaNs, AbsoluteError, RelativeError)
814       Выходит из ближайшего цикла или switch — break;
815     Ветка ENNETensorDataType::Int8
816       Записывает в bCurrentResult значение UE::NNEModelTests::Private::CompareData<int8, UE::NNEModelTests::Private::FDefaultElementConverter<int8>>((void*)Outputs[i].GetData(), (void*)ReferenceOutputs[i]->GetData().GetData(), NumElements, RuntimeParameters.AbsoluteError, RuntimeParameters.RelativeError, bContainsNaNs, AbsoluteError, RelativeError)
817       Выходит из ближайшего цикла или switch — break;
818     Ветка ENNETensorDataType::UInt64
819       Записывает в bCurrentResult значение UE::NNEModelTests::Private::CompareData<uint64, UE::NNEModelTests::Private::FDefaultElementConverter<uint64>>((void*)Outputs[i].GetData(), (void*)ReferenceOutputs[i]->GetData().GetData(), NumElements, RuntimeParameters.AbsoluteError, RuntimeParameters.RelativeError, bContainsNaNs, AbsoluteError, RelativeError)
820       Выходит из ближайшего цикла или switch — break;
821     Ветка ENNETensorDataType::UInt32
822       Записывает в bCurrentResult значение UE::NNEModelTests::Private::CompareData<uint32, UE::NNEModelTests::Private::FDefaultElementConverter<uint32>>((void*)Outputs[i].GetData(), (void*)ReferenceOutputs[i]->GetData().GetData(), NumElements, RuntimeParameters.AbsoluteError, RuntimeParameters.RelativeError, bContainsNaNs, AbsoluteError, RelativeError)
823       Выходит из ближайшего цикла или switch — break;
824     Ветка ENNETensorDataType::UInt16
825       Записывает в bCurrentResult значение UE::NNEModelTests::Private::CompareData<uint16, UE::NNEModelTests::Private::FDefaultElementConverter<uint16>>((void*)Outputs[i].GetData(), (void*)ReferenceOutputs[i]->GetData().GetData(), NumElements, RuntimeParameters.AbsoluteError, RuntimeParameters.RelativeError, bContainsNaNs, AbsoluteError, RelativeError)
826       Выходит из ближайшего цикла или switch — break;
827     Ветка ENNETensorDataType::UInt8
828       Записывает в bCurrentResult значение UE::NNEModelTests::Private::CompareData<uint8, UE::NNEModelTests::Private::FDefaultElementConverter<uint8>>((void*)Outputs[i].GetData(), (void*)ReferenceOutputs[i]->GetData().GetData(), NumElements, RuntimeParameters.AbsoluteError, RuntimeParameters.RelativeError, bContainsNaNs, AbsoluteError, RelativeError)
829       Выходит из ближайшего цикла или switch — break;
830     Ветка ENNETensorDataType::Boolean
831       Записывает в bCurrentResult значение UE::NNEModelTests::Private::CompareData<bool, UE::NNEModelTests::Private::FDefaultElementConverter<bool>>((void*)Outputs[i].GetData(), (void*)ReferenceOutputs[i]->GetData().GetData(), NumElements, RuntimeParameters.AbsoluteError, RuntimeParameters.RelativeError, bContainsNaNs, AbsoluteError, RelativeError)
832       Выходит из ближайшего цикла или switch — break;
833     Ветка ENNETensorDataType::Char
834       Записывает в bCurrentResult значение UE::NNEModelTests::Private::CompareData<char, UE::NNEModelTests::Private::FDefaultElementConverter<char>>((void*)Outputs[i].GetData(), (void*)ReferenceOutputs[i]->GetData().GetData(), NumElements, RuntimeParameters.AbsoluteError, RuntimeParameters.RelativeError, bContainsNaNs, AbsoluteError, RelativeError)
835       Выходит из ближайшего цикла или switch — break;
836     Ветка default
837       Записывает в bUnimplementedDataType значение true
838       Выходит из ближайшего цикла или switch — break;
840   Если (bUnimplementedDataType)
842     Вызывает UE_LOGF(LogNNEModelTests, Error, "Unimplemented data type in %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
843     Записывает в bResult значение false
845   Иначе
845     Если (!bCurrentResult)
847       Вызывает UE_LOGF(LogNNEModelTests, Error, "Wrong results in output %d when running %ls using the runtime %ls implementing the interface %ls:\n\tContains NaNs: %ls\n\tMaximum absolute error: %lf\n\tMaximum relative error: %lf\n\tAbsolute error tolerance: %lf\n\tRelative error tolerance: %lf", i, *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface, bContainsNaNs ? TEXT("Yes") : TEXT("No"), AbsoluteError, RelativeError, RuntimeParameters.AbsoluteError, RuntimeParameters.RelativeError)
848       Записывает в bResult значение false
852 Если (bResult)
854   Вызывает UE_LOGF(LogNNEModelTests, Display, "Success running %ls using the runtime %ls implementing the interface %ls", *ModelTestParameters.ModelPath, *RuntimeParameters.RuntimeName, *RuntimeParameters.Interface)
856 Иначе
858   Объявляет — constexpr int32 NumShow = 10;
859   Объявляет — constexpr int32 ShowOffset = 0;
861   Вызывает UE_LOGF(LogNNEModelTests, Error, "Debug partial view of input buffers content at position %d:", ShowOffset)
863   Цикл — for (int32 i = 0; i < Inputs.Num(); i++)
865     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContent<true>(FString::Printf(TEXT("Input   [%d]"), i), (void*)&Inputs[i]->GetData().GetData()[InputOffsets[i]], InputShapes[i].Volume(), InputTypes[i], NumShow, ShowOffset)
868   Вызывает UE_LOGF(LogNNEModelTests, Error, "Debug partial view of output buffers content at position %d:", ShowOffset)
870   Цикл — for (int32 i = 0; i < Outputs.Num(); i++)
872     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContent<true>(FString::Printf(TEXT("Output   [%d]"), i), (void*)Outputs[i].GetData(), OutputShapes[i].Volume(), OutputTypes[i], NumShow, ShowOffset)
873     Вызывает UE::NNEModelTests::Private::DebugPrintBufferContent<true>(FString::Printf(TEXT("Reference[%d]"), i), (void*)ReferenceOutputs[i]->GetData().GetData(), OutputShapes[i].Volume(), OutputTypes[i], NumShow, ShowOffset)
877 Возвращает bResult
```

<a id="sym-277052"></a>

## FNNEModelTest::RunTest::__anon1bc292310302

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 649 · function

```
FNNEModelTest::RunTest::__anon1bc292310302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 649–747

```
644 Захват лямбды — [&ModelName, &Inputs, &InputShapes, &InputTypes, &InputOffsets, &Outputs, ModelInstanceRDG, &Signal #if UE_BUILD_DEBUG ,&RDGBufferDebugNamesRef #endif ]
650 Ветка препроцессора — #if UE_BUILD_DEBUG
652   Объявляет — auto GetRDGBufferDebugName = [&RDGBufferDebugNamesRef] (const FString& DebugName) -> const TCHAR* { if (!RDGBufferDebugNamesRef.Contains(DebugName)) { RDGBufferDebugNamesRef.Emplace(DebugName, MakeUnique<FString>(DebugName)); } return **RDGBufferDebugNamesRef[DebugName]; };
663 Объявляет — ERHIPipeline Pipeline = RHICmdList.GetPipeline();
664 Если (Pipeline == ERHIPipeline::None)
666   Вызывает RHICmdList.SwitchPipeline(ERHIPipeline::Graphics)
668 Объявляет — FRDGBuilder RDGBuilder(RHICmdList);
671 Объявляет — TArray<UE::NNE::FTensorBindingRDG> InputBindings;
672 Цикл — for (int32 i = 0; i < Inputs.Num(); i++)
674   Объявляет — uint64 NumElements = (uint64)InputShapes[i].Volume();
675   Объявляет — uint64 ElementSizeInBytes = (uint64)UE::NNE::GetTensorDataTypeSizeInBytes(InputTypes[i]);
676   Вызывает checkf(NNEMODELTESTS_RDG_BUFFER_MULTIPLE% ElementSizeInBytes == 0 || ElementSizeInBytes % NNEMODELTESTS_RDG_BUFFER_MULTIPLE == 0, TEXT("Invalid element multiple"))
677   Объявляет — uint64 MinSizeMultiple = ElementSizeInBytes > NNEMODELTESTS_RDG_BUFFER_MULTIPLE ? ElementSizeInBytes : NNEMODELTESTS_RDG_BUFFER_MULTIPLE;
678   Объявляет — uint64 SizeInBytes = FMath::DivideAndRoundUp(NumElements * ElementSizeInBytes, MinSizeMultiple) * MinSizeMultiple;
680   Объявляет — UE::NNE::FTensorBindingRDG Binding;
681   Объявляет — FRDGBufferDesc Desc = FRDGBufferDesc::CreateBufferDesc(ElementSizeInBytes, FMath::DivideAndRoundUp(SizeInBytes, ElementSizeInBytes));
682   Записывает в Desc.Usage значение EBufferUsageFlags(Desc.Usage | BUF_Static)
684   Ветка препроцессора — #if UE_BUILD_DEBUG
685     Объявляет — const TCHAR* BufferNameTmpPtr = GetRDGBufferDebugName(ModelName + TEXT(".Input.") + FString::FromInt(i));
686     Записывает в Binding.Buffer значение RDGBuilder.CreateBuffer(Desc, BufferNameTmpPtr, ERDGBufferFlags::None)
687     Ветка препроцессора — #else
688       Записывает в Binding.Buffer значение RDGBuilder.CreateBuffer(Desc, TEXT("NNEModelTests.InputBuffer"), ERDGBufferFlags::None)
691   Вызывает RDGBuilder.QueueBufferUpload(Binding.Buffer, &Inputs[i]->GetData().GetData()[InputOffsets[i]], NumElements * ElementSizeInBytes, ERDGInitialDataFlags::NoCopy)
692   Вызывает InputBindings.Add(Binding)
696 Объявляет — UE::NNEModelTests::Private::FReadbackPassParameters* ReadbackParameters = RDGBuilder.AllocParameters<UE::NNEModelTests::Private::FReadbackPassParameters>();
697 Объявляет — TArray<UE::NNE::FTensorBindingRDG> OutputBindings;
698 Цикл — for (int32 i = 0; i < Outputs.Num(); i++)
700   Объявляет — UE::NNE::FTensorBindingRDG Binding;
701   Объявляет — FRDGBufferDesc Desc = FRDGBufferDesc::CreateBufferDesc(1, FMath::DivideAndRoundUp(Outputs[i].Num(), NNEMODELTESTS_RDG_BUFFER_MULTIPLE) * NNEMODELTESTS_RDG_BUFFER_MULTIPLE);
702   Записывает в Desc.Usage значение EBufferUsageFlags(Desc.Usage | BUF_Static)
704   Ветка препроцессора — #if UE_BUILD_DEBUG
705     Объявляет — const TCHAR* BufferNameTmpPtr = GetRDGBufferDebugName(ModelName + TEXT(".Output.") + FString::FromInt(i));
706     Записывает в Binding.Buffer значение RDGBuilder.CreateBuffer(Desc, BufferNameTmpPtr, ERDGBufferFlags::None)
707     Ветка препроцессора — #else
708       Записывает в Binding.Buffer значение RDGBuilder.CreateBuffer(Desc, TEXT("NNEModelTests.OutputBuffer"), ERDGBufferFlags::None)
711   Вызывает ReadbackParameters->Buffers.Emplace(Binding.Buffer, ERHIAccess::CopySrc)
712   Вызывает OutputBindings.Add(Binding)
716 Вызывает ModelInstanceRDG->EnqueueRDG(RDGBuilder, InputBindings, OutputBindings)
719 Объявляет — TArray<FRHIGPUBufferReadback> Readbacks;
720 Вызывает RDGBuilder.AddPass( RDG_EVENT_NAME("FReadbackManager_EnqueueReadbacks"), ReadbackParameters, ERDGPassFlags::Readback | ERDGPassFlags::NeverCull, [&ReadbackParameters, &Readbacks, &ModelName, &Outputs](FRHICommandListImmediate& AddPassRHICmdList) { for (int32 i = 0; i < ReadbackParameters->Buffers.Num(); i++) { FRHIGPUBufferReadback& Readback = Readbacks.Emplace_GetRef(*(ModelName + FString(".BufferReadback.") + FString::FromInt(i))); Readback.EnqueueCopy(AddPassRHICmdList, ReadbackParameters->Buffers[i]->GetRHI(), Outputs[i].Num()); } } )
735 Вызывает RDGBuilder.Execute()
736 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
739 Цикл — for (int32 i = 0; i < Readbacks.Num(); i++)
741   Вызывает FGenericPlatformMemory::Memcpy(Outputs[i].GetData(), Readbacks[i].Lock(Outputs[i].Num()), Outputs[i].Num())
742   Вызывает Readbacks[i].Unlock()
746 Вызывает Signal->Trigger()
```

<a id="sym-277053"></a>

## FNNEModelTest::RunTest::__anon1bc292310302::__anon1bc292310402

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 653 · function

```
const TCHAR * FNNEModelTest::RunTest::__anon1bc292310302::__anon1bc292310402(const FString& DebugName)
```

Лямбда AST · строки 653–659

```
652 Захват лямбды — [&RDGBufferDebugNamesRef]
654 Если (!RDGBufferDebugNamesRef.Contains(DebugName))
656   Вызывает RDGBufferDebugNamesRef.Emplace(DebugName, MakeUnique<FString>(DebugName))
658 Возвращает **RDGBufferDebugNamesRef[DebugName]
```

<a id="sym-277054"></a>

## FNNEModelTest::RunTest::__anon1bc292310302::__anon1bc292310502

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 725 · function

```
FNNEModelTest::RunTest::__anon1bc292310302::__anon1bc292310502(FRHICommandListImmediate& AddPassRHICmdList)
```

Лямбда AST · строки 725–731

```
724 Захват лямбды — [&ReadbackParameters, &Readbacks, &ModelName, &Outputs]
726 Цикл — for (int32 i = 0; i < ReadbackParameters->Buffers.Num(); i++)
728   Объявляет — FRHIGPUBufferReadback& Readback = Readbacks.Emplace_GetRef(*(ModelName + FString(".BufferReadback.") + FString::FromInt(i)));
729   Вызывает Readback.EnqueueCopy(AddPassRHICmdList, ReadbackParameters->Buffers[i]->GetRHI(), Outputs[i].Num())
```

<a id="sym-277055"></a>

## FNNEModelTestsModule::StartupModule

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 891 · function

```
void FNNEModelTestsModule::StartupModule()
```

AST · строки 891–902

```
893 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
894 Если (AssetRegistry.IsLoadingAssets())
896   Записывает в FilesLoadedHandle значение AssetRegistry.OnFilesLoaded().AddRaw(this, &FNNEModelTestsModule::OnAssetRegistryReady)
898 Иначе
900   Вызывает ReloadModelTests()
```

<a id="sym-277056"></a>

## FNNEModelTestsModule::ShutdownModule

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 904 · function

```
void FNNEModelTestsModule::ShutdownModule()
```

AST · строки 904–914

```
906 Если (FilesLoadedHandle.IsValid() && FModuleManager::Get().IsModuleLoaded("AssetRegistry"))
908   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
910   Вызывает AssetRegistry.OnFilesLoaded().Remove(FilesLoadedHandle)
911   Вызывает FilesLoadedHandle.Reset()
913 Вызывает ModelTestsMap.Empty()
```

<a id="sym-277057"></a>

## FNNEModelTestsModule::OnAssetRegistryReady

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 916 · function

```
void FNNEModelTestsModule::OnAssetRegistryReady()
```

AST · строки 916–926

```
918 Если (FilesLoadedHandle.IsValid())
920   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
922   Вызывает AssetRegistry.OnFilesLoaded().Remove(FilesLoadedHandle)
923   Вызывает FilesLoadedHandle.Reset()
925 Вызывает ReloadModelTests()
```

<a id="sym-277058"></a>

## FNNEModelTestsModule::ReloadModelTests

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 928 · function

```
void FNNEModelTestsModule::ReloadModelTests()
```

AST · строки 928–949

```
930 Вызывает ModelTestsMap.Empty()
932 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
934 Объявляет — TArray<FAssetData> AssetDataArray;
935 Вызывает AssetRegistry.GetAssetsByClass(UNNEModelTests::StaticClass()->GetClassPathName(), AssetDataArray)
937 Перебор — for (const FAssetData& AssetData : AssetDataArray)
939   Объявляет — TObjectPtr<UNNEModelTests> ModelTests = Cast<UNNEModelTests>(AssetData.GetAsset());
940   Если (!ModelTests)
942     Переходит к следующей итерации — continue;
944   Если (!LoadModelTests(ModelTests))
946     Вызывает UE_LOGF(LogNNEModelTests, Warning, "Failed to load model tests for %ls", *ModelTests->GetPathName())
```

<a id="sym-277059"></a>

## FNNEModelTestsModule::RunModelTests

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 951 · function

```
bool FNNEModelTestsModule::RunModelTests(int32 & NumSuccesses,int32 & NumSkipped,int32 & Total)
```

AST · строки 951–1000

```
953 Записывает в NumSuccesses значение 0
954 Записывает в NumSkipped значение 0
955 Записывает в Total значение 0
957 Перебор — for (const TPair<FString, TSharedPtr<FNNEModelTest>>& KeyValuePair : ModelTestsMap)
959   Объявляет — FNNEModelTest& Test = *KeyValuePair.Value;
961   Объявляет — TArray<FString> BeautifiedNames;
962   Объявляет — TArray<FString> ParameterNames;
963   Вызывает Test.GetTests(BeautifiedNames, ParameterNames)
965   Обновляет Total операцией += с ParameterNames.Num()
967   Цикл — for (int32 i = 0; i < ParameterNames.Num(); i++)
969     Объявляет — const FString& BeautifiedName = BeautifiedNames[i];
970     Объявляет — const FString& Parameter = ParameterNames[i];
972     Объявляет — FString Reason;
973     Объявляет — bool bWarn = false;
975     Если (!Test.CanRunInEnvironment(Parameter, &Reason, &bWarn))
977       Объявляет — FString SkippingMessage = FString::Format(TEXT("Test Skipped. Name={{0}} Reason={{1}} Path={{2}}"), { *BeautifiedName, *Reason, TEXT("-") });
978       Если (bWarn)
980         Вызывает UE_LOGF(LogNNEModelTests, Warning, "%ls", *SkippingMessage)
982       Иначе
984         Вызывает UE_LOGF(LogNNEModelTests, Display, "%ls", *SkippingMessage)
987       Операция — NumSkipped++
989       Переходит к следующей итерации — continue;
992     Объявляет — const bool bTestResult = Test.RunTest(Parameter);
993     Если (bTestResult)
995       Операция — NumSuccesses++
999 Возвращает (NumSuccesses + NumSkipped) == Total
```

<a id="sym-277060"></a>

## FNNEModelTestsModule::LoadModelTests

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Private/NNEModelTestsModule.cpp, строка 1002 · function

```
bool FNNEModelTestsModule::LoadModelTests(TObjectPtr<UNNEModelTests> ModelTests)
```

AST · строки 1002–1019

```
1004 Объявляет — TArray<UE::NNEModelTests::FModelTestParameters> ModelTestParametersArray;
1005 Если (!ModelTests->GetFilteredModelTestParameters(ModelTestParametersArray))
1007   Возвращает false
1009 Перебор — for (const UE::NNEModelTests::FModelTestParameters& ModelTestParameters : ModelTestParametersArray)
1011   Если (ModelTestsMap.Contains(ModelTestParameters.TestName))
1013     Вызывает UE_LOGF(LogNNEModelTests, Warning, "Replacing existing test %ls", *ModelTestParameters.TestName)
1014     Вызывает ModelTestsMap.FindAndRemoveChecked(ModelTestParameters.TestName)
1016   Вызывает ModelTestsMap.Add(ModelTestParameters.TestName, MakeShared<FNNEModelTest>(ModelTestParameters))
1018 Возвращает true
```

<a id="sym-277061"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Public/NNEModelTests.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNNEModelTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-277062"></a>

## UNNEModelTests::InitializeFromFile

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Public/NNEModelTests.h, строка 26 · prototype

```
bool UNNEModelTests::InitializeFromFile(const FString & FilePath,TMap<FString,TArray<FString>> & AdditionalFiles,TMap<FString,TSet<FString>> & RuntimeFilters)
```

[Разбор связанной реализации](symbols-0278.md#sym-277026)

<a id="sym-277063"></a>

## UNNEModelTests::GetFilteredModelTestParameters

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Public/NNEModelTests.h, строка 27 · prototype

```
bool UNNEModelTests::GetFilteredModelTestParameters(TArray<UE::NNEModelTests::FModelTestParameters> & ModelTestParameters)
```

[Разбор связанной реализации](symbols-0278.md#sym-277027)

<a id="sym-277064"></a>

## UNNEModelTests::GetBasePath

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Public/NNEModelTests.h, строка 30 · prototype

```
FString UNNEModelTests::GetBasePath()
```

[Разбор связанной реализации](symbols-0278.md#sym-277028)

<a id="sym-277065"></a>

## UNNEModelTests::GetAbsoluteAssetPath

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Public/NNEModelTests.h, строка 31 · prototype

```
FString UNNEModelTests::GetAbsoluteAssetPath(const FString & RelativeAssetPath)
```

[Разбор связанной реализации](symbols-0278.md#sym-277029)

<a id="sym-277066"></a>

## UNNEModelTestData::Serialize

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Public/NNEModelTests.h, строка 50 · prototype

```
void UNNEModelTestData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0278.md#sym-277030)

Комментарий исходника

```
UObject interface
```

<a id="sym-277067"></a>

## UNNEModelTestData::InitializeFromFile

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Public/NNEModelTests.h, строка 54 · prototype

```
bool UNNEModelTestData::InitializeFromFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-0278.md#sym-277031)

<a id="sym-277068"></a>

## UNNEModelTestData::GetData

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Public/NNEModelTests.h, строка 55 · prototype

```
TConstArrayView64<uint8> UNNEModelTestData::GetData()
```

[Разбор связанной реализации](symbols-0278.md#sym-277032)

<a id="sym-277069"></a>

## FNNEModelTestsModule::StartupModule

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Public/NNEModelTestsModule.h, строка 18 · prototype

```
void FNNEModelTestsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0278.md#sym-277055)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-277070"></a>

## FNNEModelTestsModule::ShutdownModule

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Public/NNEModelTestsModule.h, строка 19 · prototype

```
void FNNEModelTestsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0278.md#sym-277056)

<a id="sym-277071"></a>

## FNNEModelTestsModule::ReloadModelTests

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Public/NNEModelTestsModule.h, строка 21 · prototype

```
void FNNEModelTestsModule::ReloadModelTests()
```

[Разбор связанной реализации](symbols-0278.md#sym-277058)

<a id="sym-277072"></a>

## FNNEModelTestsModule::RunModelTests

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Public/NNEModelTestsModule.h, строка 22 · prototype

```
bool FNNEModelTestsModule::RunModelTests(int32 & NumSuccesses,int32 & NumSkipped,int32 & Total)
```

[Разбор связанной реализации](symbols-0278.md#sym-277059)

<a id="sym-277073"></a>

## FNNEModelTestsModule::OnAssetRegistryReady

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Public/NNEModelTestsModule.h, строка 25 · prototype

```
void FNNEModelTestsModule::OnAssetRegistryReady()
```

[Разбор связанной реализации](symbols-0278.md#sym-277057)

<a id="sym-277074"></a>

## FNNEModelTestsModule::LoadModelTests

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTests/Public/NNEModelTestsModule.h, строка 26 · prototype

```
bool FNNEModelTestsModule::LoadModelTests(TObjectPtr<UNNEModelTests> ModelTests)
```

[Разбор связанной реализации](symbols-0278.md#sym-277060)

<a id="sym-277075"></a>

## FNNEModelTestsEditorModule::StartupModule

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Private/NNEModelTestsEditorModule.cpp, строка 7 · function

```
void FNNEModelTestsEditorModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-277076"></a>

## FNNEModelTestsEditorModule::ShutdownModule

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Private/NNEModelTestsEditorModule.cpp, строка 11 · function

```
void FNNEModelTestsEditorModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-277077"></a>

## FNNEModelTestsEditorModule::StartupModule

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Private/NNEModelTestsEditorModule.h, строка 11 · prototype

```
void FNNEModelTestsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0278.md#sym-277075)

<a id="sym-277078"></a>

## FNNEModelTestsEditorModule::ShutdownModule

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Private/NNEModelTestsEditorModule.h, строка 12 · prototype

```
void FNNEModelTestsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0278.md#sym-277076)

<a id="sym-277079"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Private/NNEModelTestsFactory.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogNNEModelTestsFactory)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-277080"></a>

## UNNEModelTestsFactory::UNNEModelTestsFactory

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Private/NNEModelTestsFactory.cpp, строка 19 · function

```
UNNEModelTestsFactory::UNNEModelTestsFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–26

```
19 Инициализирует — : UFactory(ObjectInitializer)
21 Записывает в bCreateNew значение false
22 Записывает в bEditorImport значение true
23 Записывает в SupportedClass значение UNNEModelTests::StaticClass()
24 Записывает в ImportPriority значение DefaultImportPriority
25 Вызывает Formats.Add("nnet;NNE Model Tests File")
```

<a id="sym-277081"></a>

## UNNEModelTestsFactory::FactoryCreateFile

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Private/NNEModelTestsFactory.cpp, строка 28 · function

```
UObject * UNNEModelTestsFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 28–134

```
30 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, TEXT("NNET"))
32 Объявляет — TObjectPtr<UNNEModelTests> ModelTests = NewObject<UNNEModelTests>(InParent, InClass, InName, Flags);
33 Объявляет — TMap<FString, TArray<FString>> AdditionalFiles;
34 Объявляет — TMap<FString, TSet<FString>> RuntimeFilters;
35 Если (!ModelTests->InitializeFromFile(Filename, AdditionalFiles, RuntimeFilters))
37   Возвращает nullptr
40 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, ModelTests)
42 Объявляет — auto MakeImportTask = [] (const FString& SourceFile, const FString& DestinationPath) -> UAssetImportTask* { UAssetImportTask* Task = NewObject<UAssetImportTask>(); Task->Filename = SourceFile; Task->DestinationPath = DestinationPath; Task->bAutomated = true; Task->bReplaceExisting = false; return Task; };
52 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools").Get();
53 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
55 Перебор — for (const TPair<FString, TArray<FString>>& KeyValue : AdditionalFiles)
57   Объявляет — const FString DestinationPath = FPackageName::GetLongPackagePath(InParent->GetOutermost()->GetPathName()) + TEXT("/") + KeyValue.Key + TEXT("/");
59   Объявляет — TArray<UAssetImportTask*> ImportTasks;
60   Цикл — for (int32 i = 0; i < KeyValue.Value.Num(); i++)
62     Вызывает ImportTasks.Add(MakeImportTask(KeyValue.Value[i], DestinationPath))
65   Вызывает AssetTools.ImportAssetTasks(ImportTasks)
67   Перебор — for (UAssetImportTask* Task : ImportTasks)
70     Если (!RuntimeFilters.Contains(Task->Filename) || RuntimeFilters[Task->Filename].Num() == 0)
72       Переходит к следующей итерации — continue;
75     Объявляет — UObject* ObjectPtr = nullptr;
77     Если (const auto& ImportedObjects = Task->GetObjects(); ImportedObjects.Num() > 0)
79       Записывает в ObjectPtr значение ImportedObjects[0]
81     Иначе
83       Объявляет — FString BaseName = FPaths::GetBaseFilename(*Task->Filename);
84       Вызывает AssetTools.SanitizeName(BaseName)
86       Объявляет — const FString PackageName = DestinationPath + BaseName;
87       Объявляет — const FString ObjectName = PackageName + TEXT(".") + BaseName;
89       Если (FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(ObjectName); AssetData.IsValid())
91         Вызывает UE_LOGF(LogNNEModelTestsFactory, Log, "Found already imported %ls", *Task->Filename)
93         Записывает в ObjectPtr значение AssetData.GetAsset()
95       Иначе
97         Вызывает UE_LOGF(LogNNEModelTestsFactory, Error, "Failed to import %ls", *Task->Filename)
98         Возвращает nullptr
102     Если (ObjectPtr)
104       Объявляет — UNNEModelData* ModelData = Cast<UNNEModelData>(ObjectPtr);
105       Если (!ModelData)
107         Вызывает UE_LOGF(LogNNEModelTestsFactory, Error, "Expected %ls to be UNNEModelData", *Task->Filename)
108         Возвращает nullptr
111       Объявляет — TSet<FString> TargetRuntimes = RuntimeFilters[Task->Filename];
114       Вызывает TargetRuntimes.Append(ModelData->GetTargetRuntimes())
116       Вызывает ModelData->Modify()
117       Вызывает ModelData->SetTargetRuntimes(TargetRuntimes.Array())
119       Вызывает ModelData->PostEditChange()
120       Вызывает ModelData->MarkPackageDirty()
122     Иначе
124       Вызывает UE_LOGF(LogNNEModelTestsFactory, Error, "Failed to load %ls", *Task->Filename)
125       Возвращает nullptr
130 Объявляет — FNNEModelTestsModule& ModelTestsModule = FModuleManager::LoadModuleChecked<FNNEModelTestsModule>("NNEModelTests");
131 Вызывает ModelTestsModule.ReloadModelTests()
133 Возвращает ModelTests
```

<a id="sym-277082"></a>

## UNNEModelTestsFactory::FactoryCreateFile::__anon1df3caca0102

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Private/NNEModelTestsFactory.cpp, строка 43 · function

```
UAssetImportTask * UNNEModelTestsFactory::FactoryCreateFile::__anon1df3caca0102(const FString& SourceFile, const FString& DestinationPath)
```

Лямбда AST · строки 43–50

```
42 Захват лямбды — []
44 Объявляет — UAssetImportTask* Task = NewObject<UAssetImportTask>();
45 Записывает в Task->Filename значение SourceFile
46 Записывает в Task->DestinationPath значение DestinationPath
47 Записывает в Task->bAutomated значение true
48 Записывает в Task->bReplaceExisting значение false
49 Возвращает Task
```

<a id="sym-277083"></a>

## UNNEModelTestsFactory::FactoryCanImport

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Private/NNEModelTestsFactory.cpp, строка 136 · function

```
bool UNNEModelTestsFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 136–139

```
138 Возвращает Filename.EndsWith(FString(".nnet"))
```

<a id="sym-277084"></a>

## UNNEModelTestsFactory::CanReimport

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Private/NNEModelTestsFactory.cpp, строка 141 · function

```
bool UNNEModelTestsFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 141–149

```
143 Объявляет — TObjectPtr<UNNEModelTests> ModelTests = Cast<UNNEModelTests>(Obj);
144 Если (ModelTests)
146   Возвращает true
148 Возвращает false
```

<a id="sym-277085"></a>

## UNNEModelTestsFactory::SetReimportPaths

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Private/NNEModelTestsFactory.cpp, строка 151 · function

```
void UNNEModelTestsFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 151–161

```
153 Если (NewReimportPaths.Num() > 0)
155   Объявляет — TObjectPtr<UNNEModelTests> ModelTests = Cast<UNNEModelTests>(Obj);
156   Если (ModelTests)
158     Записывает в ModelTests->ReimportPath значение NewReimportPaths[0]
```

<a id="sym-277086"></a>

## UNNEModelTestsFactory::Reimport

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Private/NNEModelTestsFactory.cpp, строка 163 · function

```
EReimportResult::Type UNNEModelTestsFactory::Reimport(UObject * Obj)
```

AST · строки 163–192

```
165 Если (!Obj || !Obj->IsA(UNNEModelTests::StaticClass()))
167   Возвращает EReimportResult::Failed
170 Объявляет — TObjectPtr<UNNEModelTests> ModelTests = Cast<UNNEModelTests>(Obj);
171 Если (!FPaths::FileExists(ModelTests->ReimportPath))
173   Возвращает EReimportResult::Failed
176 Объявляет — bool OutCanceled = false;
177 Если (ImportObject(ModelTests->GetClass(), ModelTests->GetOuter(), *ModelTests->GetName(), RF_Public | RF_Standalone, ModelTests->ReimportPath, nullptr, OutCanceled) != nullptr)
179   Если (ModelTests->GetOuter())
181     Вызывает ModelTests->GetOuter()->MarkPackageDirty()
183   Иначе
185     Вызывает ModelTests->MarkPackageDirty()
187   Записывает в ModelTests->ReimportPath значение ""
188   Возвращает EReimportResult::Succeeded
191 Возвращает EReimportResult::Failed
```

<a id="sym-277087"></a>

## UNNEModelTestsDataFactory::UNNEModelTestsDataFactory

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Private/NNEModelTestsFactory.cpp, строка 194 · function

```
UNNEModelTestsDataFactory::UNNEModelTestsDataFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 194–201

```
194 Инициализирует — : UFactory(ObjectInitializer)
196 Записывает в bCreateNew значение false
197 Записывает в bEditorImport значение true
198 Записывает в SupportedClass значение UNNEModelTestData::StaticClass()
199 Записывает в ImportPriority значение DefaultImportPriority
200 Вызывает Formats.Add("nned;NNE Model Test Data File")
```

<a id="sym-277088"></a>

## UNNEModelTestsDataFactory::FactoryCreateFile

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Private/NNEModelTestsFactory.cpp, строка 203 · function

```
UObject * UNNEModelTestsDataFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 203–216

```
205 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, TEXT("NNED"))
207 Объявляет — TObjectPtr<UNNEModelTestData> ModelTestData = NewObject<UNNEModelTestData>(InParent, InClass, InName, Flags);
208 Если (!ModelTestData->InitializeFromFile(Filename))
210   Возвращает nullptr
213 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, ModelTestData)
215 Возвращает ModelTestData
```

<a id="sym-277089"></a>

## UNNEModelTestsDataFactory::FactoryCanImport

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Private/NNEModelTestsFactory.cpp, строка 218 · function

```
bool UNNEModelTestsDataFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 218–221

```
220 Возвращает Filename.EndsWith(FString(".nned"))
```

<a id="sym-277090"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Public/NNEModelTestsFactory.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNNEModelTestsFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-277091"></a>

## UNNEModelTestsFactory::UNNEModelTestsFactory

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Public/NNEModelTestsFactory.h, строка 20 · prototype

```
UNNEModelTestsFactory::UNNEModelTestsFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277080)

<a id="sym-277092"></a>

## UNNEModelTestsFactory::FactoryCreateFile

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Public/NNEModelTestsFactory.h, строка 24 · prototype

```
UObject * UNNEModelTestsFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0278.md#sym-277081)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-277093"></a>

## UNNEModelTestsFactory::FactoryCanImport

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Public/NNEModelTestsFactory.h, строка 25 · prototype

```
bool UNNEModelTestsFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0278.md#sym-277083)

<a id="sym-277094"></a>

## UNNEModelTestsFactory::CanReimport

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Public/NNEModelTestsFactory.h, строка 29 · prototype

```
bool UNNEModelTestsFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0278.md#sym-277084)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-277095"></a>

## UNNEModelTestsFactory::SetReimportPaths

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Public/NNEModelTestsFactory.h, строка 30 · prototype

```
void UNNEModelTestsFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0278.md#sym-277085)

<a id="sym-277096"></a>

## UNNEModelTestsFactory::Reimport

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Public/NNEModelTestsFactory.h, строка 31 · prototype

```
EReimportResult::Type UNNEModelTestsFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0278.md#sym-277086)

<a id="sym-277097"></a>

## UNNEModelTestsDataFactory::UNNEModelTestsDataFactory

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Public/NNEModelTestsFactory.h, строка 41 · prototype

```
UNNEModelTestsDataFactory::UNNEModelTestsDataFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277087)

<a id="sym-277098"></a>

## UNNEModelTestsDataFactory::FactoryCreateFile

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Public/NNEModelTestsFactory.h, строка 45 · prototype

```
UObject * UNNEModelTestsDataFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0278.md#sym-277088)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-277099"></a>

## UNNEModelTestsDataFactory::FactoryCanImport

Plugins/Experimental/NNE/NNEModelTests/Source/NNEModelTestsEditor/Public/NNEModelTestsFactory.h, строка 46 · prototype

```
bool UNNEModelTestsDataFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0278.md#sym-277089)

<a id="sym-277100"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpu.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogNNERuntimeBasicCPU)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-277101"></a>

## UNNERuntimeBasicCpuImpl::CanCreateModelData

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpu.cpp, строка 18 · function

```
UNNERuntimeBasicCpuImpl::ECanCreateModelDataStatus UNNERuntimeBasicCpuImpl::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 18–58

```
20 Если (FileType.Compare("ubnne", ESearchCase::IgnoreCase) != 0)
22   Возвращает ECanCreateModelDataStatus::FailFileIdNotSupported
26 Если (FileData.Num() < 2 * sizeof(uint32))
28   Возвращает ECanCreateModelDataStatus::Fail
32 Объявляет — const uint32* FileMagicNumber = (const uint32*)&FileData[0 * sizeof(uint32)];
33 Если (*FileMagicNumber != UE::NNE::RuntimeBasic::FModelCPU::ModelMagicNumber)
35   Возвращает ECanCreateModelDataStatus::Fail
39 Объявляет — const uint32* FileVersionNumber = (const uint32*)&FileData[1 * sizeof(uint32)];
40 Если (*FileVersionNumber != UE::NNE::RuntimeBasic::FModelCPU::ModelVersionNumber)
42   Возвращает ECanCreateModelDataStatus::Fail
46 Если (!AdditionalFileData.IsEmpty())
48   Возвращает ECanCreateModelDataStatus::Fail
52 Если ((TArray<uint8>::SizeType)FileData.Num() != FileData.Num())
54   Возвращает ECanCreateModelDataStatus::Fail
57 Возвращает ECanCreateModelDataStatus::Ok
```

<a id="sym-277102"></a>

## UNNERuntimeBasicCpuImpl::CreateModelData

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpu.cpp, строка 60 · function

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeBasicCpuImpl::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

AST · строки 60–76

```
62 Если (CanCreateModelData(FileType, FileData, AdditionalFileData, FileId, TargetPlatform) != ECanCreateModelDataStatus::Ok)
64   Вызывает UE_LOGF(LogNNERuntimeBasicCPU, Warning, "Cannot create the model data with id %ls (Filetype: %ls)", *FileId.ToString(EGuidFormats::Digits).ToLower(), *FileType)
65   Возвращает nullptr
71 Объявляет — uint8* ModelData = (uint8*)FMemory::Malloc(FileData.Num(), Alignment);
72 Вызывает check(ModelData)
73 Вызывает FMemory::Memcpy(ModelData, FileData.GetData(), FileData.Num())
75 Возвращает MakeShared<UE::NNE::FSharedModelData>(FSharedBuffer::TakeOwnership(ModelData, FileData.Num(), FMemory::Free), Alignment)
```

<a id="sym-277103"></a>

## UNNERuntimeBasicCpuImpl::GetModelDataIdentifier

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpu.cpp, строка 78 · function

```
FString UNNERuntimeBasicCpuImpl::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 78–81

```
80 Возвращает FileId.ToString(EGuidFormats::Digits) + "-" + FString::FromInt(UE::NNE::RuntimeBasic::FModelCPU::ModelMagicNumber)
```

<a id="sym-277104"></a>

## UNNERuntimeBasicCpuImpl::CanCreateModelCPU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpu.cpp, строка 83 · function

```
UNNERuntimeBasicCpuImpl::ECanCreateModelCPUStatus UNNERuntimeBasicCpuImpl::CanCreateModelCPU(const TObjectPtr<UNNEModelData> ModelData) const
```

AST · строки 83–117

```
85 Вызывает check(ModelData != nullptr)
87 Объявляет — TSharedPtr<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(GetRuntimeName());
89 Если (!SharedData.IsValid())
91   Возвращает ECanCreateModelCPUStatus::Fail
94 Объявляет — TConstArrayView64<uint8> Data = SharedData->GetView();
97 Если (Data.Num() < 2 * sizeof(uint32))
99   Возвращает ECanCreateModelCPUStatus::Fail
103 Объявляет — const uint32* FileMagicNumber = (const uint32*)&Data[0 * sizeof(uint32)];
104 Если (*FileMagicNumber != UE::NNE::RuntimeBasic::FModelCPU::ModelMagicNumber)
106   Возвращает ECanCreateModelCPUStatus::Fail
110 Объявляет — const uint32* FileVersionNumber = (const uint32*)&Data[1 * sizeof(uint32)];
111 Если (*FileVersionNumber != UE::NNE::RuntimeBasic::FModelCPU::ModelVersionNumber)
113   Возвращает ECanCreateModelCPUStatus::Fail
116 Возвращает ECanCreateModelCPUStatus::Ok
```

<a id="sym-277105"></a>

## UNNERuntimeBasicCpuImpl::CreateModelCPU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpu.cpp, строка 119 · function

```
TSharedPtr<UE::NNE::IModelCPU> UNNERuntimeBasicCpuImpl::CreateModelCPU(const TObjectPtr<UNNEModelData> ModelData)
```

AST · строки 119–153

```
121 Вызывает check(ModelData != nullptr)
123 Если (CanCreateModelCPU(ModelData) != ECanCreateModelCPUStatus::Ok)
125   Вызывает UE_LOGF(LogNNERuntimeBasicCPU, Warning, "Cannot create a model from the model data with id %ls", *ModelData->GetFileId().ToString(EGuidFormats::Digits))
126   Возвращает nullptr
130 Объявляет — TSharedPtr<UE::NNE::RuntimeBasic::FModelCPU> Model = MakeShared<UE::NNE::RuntimeBasic::FModelCPU>();
133 Записывает в Model->WeakThis значение Model.ToWeakPtr()
136 Записывает в Model->ModelData значение ModelData->GetModelData(GetRuntimeName())
137 Вызывает check(Model->ModelData != nullptr)
140 Вызывает checkf(((UPTRINT)(Model->ModelData->GetView().GetData()) % Alignment) == 0, TEXT("Model data must be aligned to %i bytes."), Alignment)
144 Объявляет — uint64 Offset = 0;
145 Если (Model->SerializationLoad(Offset, Model->ModelData->GetView()))
147   Возвращает Model
149 Иначе
151   Возвращает nullptr
```

<a id="sym-277106"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpu.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNNERuntimeBasicCPU,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-277107"></a>

## UNNERuntimeBasicCpuImpl::GetRuntimeName

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpu.h, строка 31 · function

```
FString UNNERuntimeBasicCpuImpl::GetRuntimeName() const
```

Возвращает результат TEXT с аргументами "NNERuntimeBasicCpu". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TEXT("NNERuntimeBasicCpu")
```

<a id="sym-277108"></a>

## UNNERuntimeBasicCpuImpl::CanCreateModelData

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpu.h, строка 33 · prototype

```
UE_API ECanCreateModelDataStatus UNNERuntimeBasicCpuImpl::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277101)

<a id="sym-277109"></a>

## UNNERuntimeBasicCpuImpl::CreateModelData

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpu.h, строка 34 · prototype

```
UE_API TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeBasicCpuImpl::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0278.md#sym-277102)

<a id="sym-277110"></a>

## UNNERuntimeBasicCpuImpl::GetModelDataIdentifier

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpu.h, строка 35 · prototype

```
UE_API FString UNNERuntimeBasicCpuImpl::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277103)

<a id="sym-277111"></a>

## UNNERuntimeBasicCpuImpl::CanCreateModelCPU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpu.h, строка 37 · prototype

```
UE_API ECanCreateModelCPUStatus UNNERuntimeBasicCpuImpl::CanCreateModelCPU(const TObjectPtr<UNNEModelData> ModelData) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277104)

<a id="sym-277112"></a>

## UNNERuntimeBasicCpuImpl::CreateModelCPU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpu.h, строка 38 · prototype

```
UE_API TSharedPtr<UE::NNE::IModelCPU> UNNERuntimeBasicCpuImpl::CreateModelCPU(const TObjectPtr<UNNEModelData> ModelData)
```

[Разбор связанной реализации](symbols-0278.md#sym-277105)

<a id="sym-277113"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::NanCheck

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 51 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::NanCheck(TConstArrayView<float> In)
```

AST · строки 51–60

```
53 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_NAN_CHECK
54   Цикл — for (int32 Idx = 0; Idx < In.Num(); Idx++)
56     Вызывает checkf(FMath::IsFinite(In[Idx]) && In[Idx] != MAX_flt && In[Idx] != -MAX_flt, TEXT("Invalid value %f found in Array at index %i"), In[Idx], Idx)
```

<a id="sym-277114"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Align

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 64 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Align(uint64 & InOutOffset,const uint32 Alignment)
```

AST · строки 64–67

```
66 Записывает в InOutOffset значение ((InOutOffset + Alignment - 1) / Alignment) * Alignment
```

<a id="sym-277115"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Size

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 71 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Size(uint64 & InOutOffset,const uint32 & In)
```

AST · строки 71–75

```
73 Вызывает Align(InOutOffset, sizeof(uint32))
74 Обновляет InOutOffset операцией += с sizeof(uint32)
```

<a id="sym-277116"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Size

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 77 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Size(uint64 & InOutOffset,const float & In)
```

AST · строки 77–81

```
79 Вызывает Align(InOutOffset, sizeof(float))
80 Обновляет InOutOffset операцией += с sizeof(float)
```

<a id="sym-277117"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Size

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 83 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Size(uint64 & InOutOffset,const TConstArrayView<float> In)
```

AST · строки 83–87

```
85 Вызывает Align(InOutOffset, 64)
86 Обновляет InOutOffset операцией += с In.Num() * sizeof(float)
```

<a id="sym-277118"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Size

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 89 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Size(uint64 & InOutOffset,const TConstArrayView<uint16> In)
```

AST · строки 89–93

```
91 Вызывает Align(InOutOffset, 64)
92 Обновляет InOutOffset операцией += с In.Num() * sizeof(uint16)
```

<a id="sym-277119"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Size

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 95 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Size(uint64 & InOutOffset,const TConstArrayView<uint32> In)
```

AST · строки 95–99

```
97 Вызывает Align(InOutOffset, 64)
98 Обновляет InOutOffset операцией += с In.Num() * sizeof(uint32)
```

<a id="sym-277120"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Size

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 101 · prototype

```
void UE::NNE::RuntimeBasic::Private::Serialization::Size(uint64 & InOutOffset,const TSharedPtr<ILayer> & InLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277492)

<a id="sym-277121"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Size

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 102 · prototype

```
void UE::NNE::RuntimeBasic::Private::Serialization::Size(uint64 & InOutOffset,const TConstArrayView<TSharedPtr<ILayer>> InLayers)
```

[Разбор связанной реализации](symbols-0278.md#sym-277493)

<a id="sym-277122"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Load

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 106 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Load(uint64 & InOutOffset,uint32 & Out,TConstArrayView<uint8> Data)
```

AST · строки 106–111

```
108 Вызывает Align(InOutOffset, sizeof(uint32))
109 Записывает в Out значение *((uint32*)(Data.GetData() + InOutOffset))
110 Обновляет InOutOffset операцией += с sizeof(uint32)
```

<a id="sym-277123"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Load

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 113 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Load(uint64 & InOutOffset,float & Out,TConstArrayView<uint8> Data)
```

AST · строки 113–118

```
115 Вызывает Align(InOutOffset, sizeof(float))
116 Записывает в Out значение *((float*)(Data.GetData() + InOutOffset))
117 Обновляет InOutOffset операцией += с sizeof(float)
```

<a id="sym-277124"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Load

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 120 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Load(uint64 & InOutOffset,TConstArrayView<float> & Out,TConstArrayView<uint8> Data,int32 Size)
```

AST · строки 120–126

```
122 Вызывает Align(InOutOffset, 64)
123 Записывает в Out значение MakeArrayView<const float>((const float*)(Data.GetData() + InOutOffset), Size)
124 Обновляет InOutOffset операцией += с Size * sizeof(float)
125 Вызывает NanCheck(Out)
```

<a id="sym-277125"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Load

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 128 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Load(uint64 & InOutOffset,TConstArrayView<uint16> & Out,TConstArrayView<uint8> Data,int32 Size)
```

AST · строки 128–133

```
130 Вызывает Align(InOutOffset, 64)
131 Записывает в Out значение MakeArrayView<const uint16>((const uint16*)(Data.GetData() + InOutOffset), Size)
132 Обновляет InOutOffset операцией += с Size * sizeof(uint16)
```

<a id="sym-277126"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Load

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 135 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Load(uint64 & InOutOffset,TConstArrayView<uint32> & Out,TConstArrayView<uint8> Data,int32 Size)
```

AST · строки 135–140

```
137 Вызывает Align(InOutOffset, 64)
138 Записывает в Out значение MakeArrayView<const uint32>((const uint32*)(Data.GetData() + InOutOffset), Size)
139 Обновляет InOutOffset операцией += с Size * sizeof(uint32)
```

<a id="sym-277127"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Load

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 142 · prototype

```
void UE::NNE::RuntimeBasic::Private::Serialization::Load(uint64 & InOutOffset,TSharedPtr<ILayer> & OutLayer,TConstArrayView<uint8> Data)
```

[Разбор связанной реализации](symbols-0278.md#sym-277494)

<a id="sym-277128"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Load

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 143 · prototype

```
void UE::NNE::RuntimeBasic::Private::Serialization::Load(uint64 & InOutOffset,TArrayView<TSharedPtr<ILayer>> OutLayers,TConstArrayView<uint8> Data)
```

[Разбор связанной реализации](symbols-0278.md#sym-277495)

<a id="sym-277129"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Save

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 147 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Save(uint64 & InOutOffset,const uint32 In,TArrayView<uint8> Data)
```

AST · строки 147–152

```
149 Вызывает Align(InOutOffset, sizeof(uint32))
150 Записывает в *((uint32*)(Data.GetData() + InOutOffset)) значение In
151 Обновляет InOutOffset операцией += с sizeof(uint32)
```

<a id="sym-277130"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Save

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 154 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Save(uint64 & InOutOffset,const float In,TArrayView<uint8> Data)
```

AST · строки 154–159

```
156 Вызывает Align(InOutOffset, sizeof(float))
157 Записывает в *((float*)(Data.GetData() + InOutOffset)) значение In
158 Обновляет InOutOffset операцией += с sizeof(float)
```

<a id="sym-277131"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Save

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 161 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Save(uint64 & InOutOffset,TConstArrayView<float> In,TArrayView<uint8> Data)
```

AST · строки 161–167

```
163 Вызывает NanCheck(In)
164 Вызывает Align(InOutOffset, 64)
165 Вызывает FMemory::Memcpy(Data.GetData() + InOutOffset, In.GetData(), In.Num() * sizeof(float))
166 Обновляет InOutOffset операцией += с In.Num() * sizeof(float)
```

<a id="sym-277132"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Save

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 169 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Save(uint64 & InOutOffset,TConstArrayView<uint16> In,TArrayView<uint8> Data)
```

AST · строки 169–174

```
171 Вызывает Align(InOutOffset, 64)
172 Вызывает FMemory::Memcpy(Data.GetData() + InOutOffset, In.GetData(), In.Num() * sizeof(uint16))
173 Обновляет InOutOffset операцией += с In.Num() * sizeof(uint16)
```

<a id="sym-277133"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Save

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 176 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Save(uint64 & InOutOffset,TConstArrayView<uint32> In,TArrayView<uint8> Data)
```

AST · строки 176–181

```
178 Вызывает Align(InOutOffset, 64)
179 Вызывает FMemory::Memcpy(Data.GetData() + InOutOffset, In.GetData(), In.Num() * sizeof(uint32))
180 Обновляет InOutOffset операцией += с In.Num() * sizeof(uint32)
```

<a id="sym-277134"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Save

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 183 · prototype

```
void UE::NNE::RuntimeBasic::Private::Serialization::Save(uint64 & InOutOffset,const TSharedPtr<ILayer> & InLayer,TArrayView<uint8> Data)
```

[Разбор связанной реализации](symbols-0278.md#sym-277496)

<a id="sym-277135"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Save

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 184 · prototype

```
void UE::NNE::RuntimeBasic::Private::Serialization::Save(uint64 & InOutOffset,const TConstArrayView<TSharedPtr<ILayer>> InLayers,TArrayView<uint8> Data)
```

[Разбор связанной реализации](symbols-0278.md#sym-277497)

<a id="sym-277136"></a>

## UE::NNE::RuntimeBasic::Private::Sigmoid

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 191 · function

```
float UE::NNE::RuntimeBasic::Private::Sigmoid(const float X)
```

AST · строки 191–194

```
193 Возвращает 1.0f / (1.0f + FMath::Exp(-X))
```

<a id="sym-277137"></a>

## UE::NNE::RuntimeBasic::Private::OperatorNanCheck

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 200 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorNanCheck(const float * RESTRICT InputOutput,const uint32 BatchSize,const uint32 InputOutputSize,const uint32 InputOutputStride)
```

AST · строки 200–220

```
206 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_NAN_CHECK
208   Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorNanCheck)
210   Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
212     Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
214       Объявляет — const float Value = InputOutput[BatchIdx * InputOutputStride + Idx];
215       Вызывает checkf(FMath::IsFinite(Value) && Value != MAX_flt && Value != -MAX_flt, TEXT("Invalid value %f found in Batch %i, Value %i"), Value, BatchIdx, Idx)
```

<a id="sym-277138"></a>

## UE::NNE::RuntimeBasic::Private::OperatorCopy

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 222 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorCopy(float * RESTRICT Output,const float * RESTRICT Input,const uint32 BatchSize,const uint32 InputOutputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 222–251

```
230 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorCopy)
232 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, Input, InputOutputSize)
234 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
235   Вызывает ispc::NNERuntimeBasicCPUOperatorCopy( Output, Input, BatchSize, InputOutputSize, OutputStride, InputStride)
242   Ветка препроцессора — #else
243     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
245       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
247         Записывает в Output[BatchIdx * OutputStride + Idx] значение Input[BatchIdx * InputStride + Idx]
```

<a id="sym-277139"></a>

## UE::NNE::RuntimeBasic::Private::OperatorAddInplace

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 253 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorAddInplace(float * RESTRICT Output,const float * RESTRICT Input,const uint32 BatchSize,const uint32 InputOutputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 253–282

```
261 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorAddInplace)
263 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, Input, InputOutputSize)
265 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
266   Вызывает ispc::NNERuntimeBasicCPUOperatorAddInplace( Output, Input, BatchSize, InputOutputSize, OutputStride, InputStride)
273   Ветка препроцессора — #else
274     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
276       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
278         Обновляет Output[BatchIdx * OutputStride + Idx] операцией += с Input[BatchIdx * InputStride + Idx]
```

<a id="sym-277140"></a>

## UE::NNE::RuntimeBasic::Private::OperatorTile

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 284 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorTile(float * RESTRICT Output,const float * RESTRICT Input,const uint32 BatchSize,const uint32 InputSize,const uint32 Repeats,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 284–318

```
293 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorTile)
295 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(Output, Input, Repeats * InputSize, InputSize)
297 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
298   Вызывает ispc::NNERuntimeBasicCPUOperatorTile( Output, Input, BatchSize, InputSize, Repeats, OutputStride, InputStride)
306   Ветка препроцессора — #else
307     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
309       Цикл — for (uint32 Repeat = 0; Repeat < Repeats; Repeat++)
311         Цикл — for (uint32 Idx = 0; Idx < InputSize; Idx++)
313           Записывает в Output[BatchIdx * OutputStride + Repeat * InputSize + Idx] значение Input[BatchIdx * InputStride + Idx]
```

<a id="sym-277141"></a>

## UE::NNE::RuntimeBasic::Private::OperatorNormalize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 320 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorNormalize(float * RESTRICT Output,const float * RESTRICT Input,const float * RESTRICT Mean,const float * RESTRICT Std,const uint32 BatchSize,const uint32 InputOutputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 320–353

```
330 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorNormalize)
332 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, Input, InputOutputSize)
334 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
335   Вызывает ispc::NNERuntimeBasicCPUOperatorNormalize( Output, Input, Mean, Std, BatchSize, InputOutputSize, OutputStride, InputStride)
344   Ветка препроцессора — #else
345     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
347       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
349         Записывает в Output[BatchIdx * OutputStride + Idx] значение (Input[BatchIdx * InputStride + Idx] - Mean[Idx]) / Std[Idx]
```

<a id="sym-277142"></a>

## UE::NNE::RuntimeBasic::Private::OperatorDenormalize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 355 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorDenormalize(float * RESTRICT Output,const float * RESTRICT Input,const float * RESTRICT Mean,const float * RESTRICT Std,const uint32 BatchSize,const uint32 InputOutputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 355–388

```
365 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorDenormalize)
367 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, Input, InputOutputSize)
369 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
370   Вызывает ispc::NNERuntimeBasicCPUOperatorDenormalize( Output, Input, Mean, Std, BatchSize, InputOutputSize, OutputStride, InputStride)
379   Ветка препроцессора — #else
380     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
382       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
384         Записывает в Output[BatchIdx * OutputStride + Idx] значение (Input[BatchIdx * InputStride + Idx] * Std[Idx]) + Mean[Idx]
```

<a id="sym-277143"></a>

## UE::NNE::RuntimeBasic::Private::OperatorClamp

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 390 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorClamp(float * RESTRICT Output,const float * RESTRICT Input,const float * RESTRICT MinValues,const float * RESTRICT MaxValues,const uint32 BatchSize,const uint32 InputOutputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 390–423

```
400 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorClamp)
402 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, Input, InputOutputSize)
404 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
405   Вызывает ispc::NNERuntimeBasicCPUOperatorClamp( Output, Input, MinValues, MaxValues, BatchSize, InputOutputSize, OutputStride, InputStride)
414   Ветка препроцессора — #else
415     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
417       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
419         Записывает в Output[BatchIdx * OutputStride + Idx] значение FMath::Clamp(Input[BatchIdx * InputStride + Idx], MinValues[Idx], MaxValues[Idx])
```

<a id="sym-277144"></a>

## UE::NNE::RuntimeBasic::Private::OperatorConv1d

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 425 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorConv1d(float * RESTRICT Output,const float * RESTRICT Input,const float * RESTRICT Weights,const float * RESTRICT Biases,const uint32 BatchSize,const uint32 InChannels,const uint32 OutChannels,const uint32 InputLength,const uint32 KernelSize,const uint32 Padding,const FModelBuilder::EPaddingMode PaddingMode,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 425–522

```
440 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorConv1d)
441 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(Output, Input, (InputLength + 2 * Padding - KernelSize + 1) * OutChannels, InputLength * InChannels)
443 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
444   Вызывает ispc::NNERuntimeBasicCPUOperatorConv1d( Output, Input, Weights, Biases, BatchSize, InChannels, OutChannels, InputLength, KernelSize, Padding, static_cast<uint32>(PaddingMode), OutputStride, InputStride)
458   Ветка препроцессора — #else
459     Вызывает check(KernelSize <= InputLength + 2 * Padding)
460     Объявляет — const uint32 OutputLength = InputLength + 2 * Padding - KernelSize + 1;
461     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
463       Объявляет — const float* InputItr = Input + BatchIdx * InputStride;
464       Объявляет — float* OutputItr = Output + BatchIdx * OutputStride;
466       Цикл — for (uint32 OutChannelsIdx = 0; OutChannelsIdx < OutChannels; OutChannelsIdx++)
468         Объявляет — const float* WeightsItr = Weights + OutChannelsIdx * InChannels * KernelSize;
469         Объявляет — float* OutChannelsItr = OutputItr + OutChannelsIdx * OutputLength;
471         Цикл — for (uint32 OutputIdx = 0; OutputIdx < OutputLength; OutputIdx++)
473           Объявляет — float Sum = Biases[OutChannelsIdx];
475           Цикл — for (uint32 InChannelsIdx = 0; InChannelsIdx < InChannels; InChannelsIdx++)
477             Объявляет — const float* WeightsInChannelsItr = WeightsItr + InChannelsIdx * KernelSize;
478             Объявляет — const float* InChannelsItr = InputItr + InChannelsIdx * InputLength;
480             Цикл — for (uint32 KernelIdx = 0; KernelIdx < KernelSize; KernelIdx++)
482               Объявляет — int32 Idx = static_cast<int32_t>(OutputIdx) + static_cast<int32_t>(KernelIdx) - static_cast<int32_t>(Padding);
483               Объявляет — float Val;
485               Выбор ветви — switch (PaddingMode)
487                 Ветка FModelBuilder::EPaddingMode::Circular
489                   Записывает в Idx значение Idx % static_cast<int32_t>(InputLength)
490                   Если (Idx < 0)
492                     Обновляет Idx операцией += с static_cast<int32_t>(InputLength)
494                   Записывает в Val значение InChannelsItr[Idx]
495                   Выходит из ближайшего цикла или switch — break;
497                 Ветка FModelBuilder::EPaddingMode::Zeros
499                   Если (Idx < 0 or Idx >= static_cast<int32_t>(InputLength))
501                     Записывает в Val значение 0.f
503                   Иначе
505                     Записывает в Val значение InChannelsItr[Idx]
507                   Выходит из ближайшего цикла или switch — break;
509                 Ветка default
511                   Вызывает checkNoEntry()
514               Обновляет Sum операцией += с Val * WeightsInChannelsItr[KernelIdx]
517           Записывает в OutChannelsItr[OutputIdx] значение Sum
```

<a id="sym-277145"></a>

## UE::NNE::RuntimeBasic::Private::OperatorConv2d

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 524 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorConv2d(float * RESTRICT Output,const float * RESTRICT Input,const float * RESTRICT Weights,const float * RESTRICT Biases,const uint32 BatchSize,const uint32 InChannels,const uint32 OutChannels,const uint32 InputHeight,const uint32 InputWidth,const uint32 KernelSize,const uint32 Stride,const uint32 Padding,const FModelBuilder::EPaddingMode PaddingMode,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 524–606

```
541 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorConv2d)
542 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(Output, Input, ((InputHeight + 2 * Padding - KernelSize) / Stride + 1) * ((InputWidth + 2 * Padding - KernelSize) / Stride + 1) * OutChannels, InputHeight * InputWidth * InChannels)
544 Вызывает check(PaddingMode == FModelBuilder::EPaddingMode::Zeros)
546 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
547   Вызывает ispc::NNERuntimeBasicCPUOperatorConv2d( Output, Input, Weights, Biases, BatchSize, InChannels, OutChannels, InputHeight, InputWidth, KernelSize, Stride, Padding, static_cast<uint32>(PaddingMode), OutputStride, InputStride)
563   Ветка препроцессора — #else
564     Объявляет — const uint32 OutputHeight = (InputHeight + 2 * Padding - KernelSize) / Stride + 1;
565     Объявляет — const uint32 OutputWidth = (InputWidth + 2 * Padding - KernelSize) / Stride + 1;
567     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
569       Объявляет — const float* InputBatchItr = Input + BatchIdx * InputStride;
570       Объявляет — float* OutputBatchItr = Output + BatchIdx * OutputStride;
572       Цикл — for (uint32 OutChannelsIdx = 0; OutChannelsIdx < OutChannels; OutChannelsIdx++)
574         Объявляет — const float Bias = Biases[OutChannelsIdx];
575         Объявляет — const float* WeightsItr = Weights + OutChannelsIdx * InChannels * KernelSize * KernelSize;
577         Цикл — for (uint32 OutputHeightIdx = 0; OutputHeightIdx < OutputHeight; OutputHeightIdx++)
579           Цикл — for (uint32 OutputWidthIdx = 0; OutputWidthIdx < OutputWidth; OutputWidthIdx++)
581             Объявляет — float Sum = Bias;
583             Цикл — for (uint32 InChannelsIdx = 0; InChannelsIdx < InChannels; InChannelsIdx++)
585               Объявляет — const float* WeightsInChannelsItr = WeightsItr + InChannelsIdx * KernelSize * KernelSize;
586               Объявляет — const float* InChannelsItr = InputBatchItr + InChannelsIdx * InputHeight * InputWidth;
588               Цикл — for (uint32 KernelHeightIdx = 0; KernelHeightIdx < KernelSize; KernelHeightIdx++)
590                 Цикл — for (uint32 KernelWidthIdx = 0; KernelWidthIdx < KernelSize; KernelWidthIdx++)
592                   Объявляет — int32 HeightIdx = OutputHeightIdx * Stride + KernelHeightIdx - Padding;
593                   Объявляет — int32 WidthIdx = OutputWidthIdx * Stride + KernelWidthIdx - Padding;
595                   Объявляет — float Val = InChannelsItr[HeightIdx * InputWidth + WidthIdx];
596                   Обновляет Sum операцией += с Val * WeightsInChannelsItr[KernelHeightIdx * KernelSize + KernelWidthIdx]
600             Записывает в OutputBatchItr[OutChannelsIdx * OutputHeight * OutputWidth + OutputHeightIdx * OutputWidth + OutputWidthIdx] значение Sum
```

<a id="sym-277146"></a>

## UE::NNE::RuntimeBasic::Private::OperatorLinear

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 608 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorLinear(float * RESTRICT Output,const float * RESTRICT Input,const float * RESTRICT Weights,const float * RESTRICT Biases,const uint32 BatchSize,const uint32 OutputSize,const uint32 InputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 608–656

```
619 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorLinear)
621 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(Output, Input, OutputSize, InputSize)
623 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
624   Вызывает ispc::NNERuntimeBasicCPUOperatorLinear( Output, Input, Weights, Biases, BatchSize, OutputSize, InputSize, OutputStride, InputStride)
634   Ветка препроцессора — #else
635     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
637       Цикл — for (uint32 ColIdx = 0; ColIdx < OutputSize; ColIdx++)
639         Записывает в Output[BatchIdx * OutputStride + ColIdx] значение Biases[ColIdx]
642       Цикл — for (uint32 RowIdx = 0; RowIdx < InputSize; RowIdx++)
644         Объявляет — const float Value = Input[BatchIdx * InputStride + RowIdx];
646         Если (Value != 0.0)
648           Цикл — for (uint32 ColIdx = 0; ColIdx < OutputSize; ColIdx++)
650             Обновляет Output[BatchIdx * OutputStride + ColIdx] операцией += с Value * Weights[RowIdx * OutputSize + ColIdx]
```

<a id="sym-277147"></a>

## UE::NNE::RuntimeBasic::Private::OperatorCompressedLinear

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 658 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorCompressedLinear(float * RESTRICT Output,const float * RESTRICT Input,const uint16 * RESTRICT Weights,const float * RESTRICT WeightOffsets,const float * RESTRICT WeightScales,const float * RESTRICT Biases,const uint32 BatchSize,const uint32 OutputSize,const uint32 InputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 658–713

```
671 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorCompressedLinear)
673 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(Output, Input, OutputSize, InputSize)
675 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
676   Вызывает ispc::NNERuntimeBasicCPUOperatorCompressedLinear( Output, Input, Weights, WeightOffsets, WeightScales, Biases, BatchSize, OutputSize, InputSize, OutputStride, InputStride)
688   Ветка препроцессора — #else
689     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
691       Цикл — for (uint32 ColIdx = 0; ColIdx < OutputSize; ColIdx++)
693         Записывает в Output[BatchIdx * OutputStride + ColIdx] значение Biases[ColIdx]
696       Цикл — for (uint32 RowIdx = 0; RowIdx < InputSize; RowIdx++)
698         Объявляет — const float Value = Input[BatchIdx * InputStride + RowIdx];
700         Если (Value != 0.0)
702           Объявляет — const float Offset = Value * WeightOffsets[RowIdx];
703           Объявляет — const float Scales = Value * WeightScales[RowIdx];
705           Цикл — for (uint32 ColIdx = 0; ColIdx < OutputSize; ColIdx++)
707             Обновляет Output[BatchIdx * OutputStride + ColIdx] операцией += с Scales * Weights[RowIdx * OutputSize + ColIdx] + Offset
```

<a id="sym-277148"></a>

## UE::NNE::RuntimeBasic::Private::OperatorMultiLinear

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 715 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorMultiLinear(float * RESTRICT Output,const float * RESTRICT Input,const float * RESTRICT Weights,const float * RESTRICT Biases,const uint32 BatchSize,const uint32 BlockNum,const uint32 OutputSize,const uint32 InputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 715–757

```
727 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorMultiLinear)
729 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(Output, Input, OutputSize, InputSize)
734 Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
736   Цикл — for (uint32 BlockIdx = 0; BlockIdx < BlockNum; BlockIdx++)
738     Цикл — for (uint32 ColIdx = 0; ColIdx < OutputSize; ColIdx++)
740       Записывает в Output[BatchIdx * OutputStride + BlockIdx * OutputSize + ColIdx] значение Biases[BlockIdx * OutputSize + ColIdx]
743     Цикл — for (uint32 RowIdx = 0; RowIdx < InputSize; RowIdx++)
745       Объявляет — const float Value = Input[BatchIdx * InputStride + BlockIdx * InputSize + RowIdx];
747       Если (Value != 0.0)
749         Цикл — for (uint32 ColIdx = 0; ColIdx < OutputSize; ColIdx++)
751           Обновляет Output[BatchIdx * OutputStride + BlockIdx * OutputSize + ColIdx] операцией += с Value * Weights[BlockIdx * InputSize * OutputSize + RowIdx * OutputSize + ColIdx]
```

<a id="sym-277149"></a>

## UE::NNE::RuntimeBasic::Private::OperatorReLU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 759 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorReLU(float * RESTRICT Output,const float * RESTRICT Input,const uint32 BatchSize,const uint32 InputOutputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 759–788

```
767 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorReLU)
769 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, Input, InputOutputSize)
771 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
772   Вызывает ispc::NNERuntimeBasicCPUOperatorReLU( Output, Input, BatchSize, InputOutputSize, OutputStride, InputStride)
779   Ветка препроцессора — #else
780     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
782       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
784         Записывает в Output[BatchIdx * OutputStride + Idx] значение FMath::Max(Input[BatchIdx * InputStride + Idx], 0.0f)
```

<a id="sym-277150"></a>

## UE::NNE::RuntimeBasic::Private::OperatorELU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 790 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorELU(float * RESTRICT Output,const float * RESTRICT Input,const uint32 BatchSize,const uint32 InputOutputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 790–820

```
798 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorELU)
800 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, Input, InputOutputSize)
802 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
803   Вызывает ispc::NNERuntimeBasicCPUOperatorELU( Output, Input, BatchSize, InputOutputSize, OutputStride, InputStride)
810   Ветка препроцессора — #else
811     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
813       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
815         Объявляет — const float Value = Input[BatchIdx * InputStride + Idx];
816         Записывает в Output[BatchIdx * OutputStride + Idx] значение Value > 0.0f ? Value : FMath::InvExpApprox(-Value) - 1.0f
```

<a id="sym-277151"></a>

## UE::NNE::RuntimeBasic::Private::GELU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 822 · function

```
float UE::NNE::RuntimeBasic::Private::GELU(const float X)
```

AST · строки 822–825

```
824 Возвращает X * Sigmoid(1.702f * X)
```

<a id="sym-277152"></a>

## UE::NNE::RuntimeBasic::Private::OperatorGELU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 827 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorGELU(float * RESTRICT Output,const float * RESTRICT Input,const uint32 BatchSize,const uint32 InputOutputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 827–856

```
835 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorGELU)
837 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, Input, InputOutputSize)
839 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
840   Вызывает ispc::NNERuntimeBasicCPUOperatorGELU( Output, Input, BatchSize, InputOutputSize, OutputStride, InputStride)
847   Ветка препроцессора — #else
848     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
850       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
852         Записывает в Output[BatchIdx * OutputStride + Idx] значение GELU(Input[BatchIdx * InputStride + Idx])
```

<a id="sym-277153"></a>

## UE::NNE::RuntimeBasic::Private::OperatorTanH

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 858 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorTanH(float * RESTRICT Output,const float * RESTRICT Input,const uint32 BatchSize,const uint32 InputOutputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 858–887

```
866 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorTanH)
868 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, Input, InputOutputSize)
870 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
871   Вызывает ispc::NNERuntimeBasicCPUOperatorTanH( Output, Input, BatchSize, InputOutputSize, OutputStride, InputStride)
878   Ветка препроцессора — #else
879     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
881       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
883         Записывает в Output[BatchIdx * OutputStride + Idx] значение FMath::Tanh(Input[BatchIdx * InputStride + Idx])
```

<a id="sym-277154"></a>

## UE::NNE::RuntimeBasic::Private::OperatorPReLU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 889 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorPReLU(float * RESTRICT Output,const float * RESTRICT Input,const float * RESTRICT Alpha,const uint32 BatchSize,const uint32 InputOutputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 889–921

```
898 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorPReLU)
900 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, Input, InputOutputSize)
902 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
903   Вызывает ispc::NNERuntimeBasicCPUOperatorPReLU( Output, Input, Alpha, BatchSize, InputOutputSize, OutputStride, InputStride)
911   Ветка препроцессора — #else
912     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
914       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
916         Объявляет — const float Value = Input[BatchIdx * InputStride + Idx];
917         Записывает в Output[BatchIdx * OutputStride + Idx] значение Value > 0.0f ? Value : Alpha[Idx] * Value
```

<a id="sym-277155"></a>

## UE::NNE::RuntimeBasic::Private::OperatorSoftmax

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 923 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorSoftmax(float * RESTRICT Output,const float * RESTRICT Input,const uint32 BatchSize,const uint32 InputOutputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 923–965

```
931 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorSoftmax)
933 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, Input, InputOutputSize)
935 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
936   Вызывает ispc::NNERuntimeBasicCPUOperatorSoftmax( Output, Input, BatchSize, InputOutputSize, OutputStride, InputStride)
943   Ветка препроцессора — #else
944     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
946       Объявляет — float Max = 0.0f;
947       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
949         Записывает в Max значение FMath::Max(Max, Input[BatchIdx * InputStride + Idx])
952       Объявляет — float Denom = 0.0f;
953       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
955         Обновляет Denom операцией += с FMath::Exp(Input[BatchIdx * InputStride + Idx] - Max)
957       Записывает в Denom значение FMath::Max(Denom, 1e-8f)
959       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
961         Записывает в Output[BatchIdx * OutputStride + Idx] значение FMath::Exp(Input[BatchIdx * InputStride + Idx] - Max) / Denom
```

<a id="sym-277156"></a>

## UE::NNE::RuntimeBasic::Private::OperatorMemoryCellUpdateMemory

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 967 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorMemoryCellUpdateMemory(float * RESTRICT Output,const float * RESTRICT RememberGate,const float * RESTRICT Memory,const float * RESTRICT Update,const uint32 BatchSize,const uint32 MemorySize,const uint32 OutputStride,const uint32 RememberGateStride,const uint32 MemoryStride,const uint32 UpdateStride)
```

AST · строки 967–1010

```
979 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorMemoryCellUpdateMemory)
981 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, RememberGate, MemorySize)
982 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, Memory, MemorySize)
983 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, Update, MemorySize)
985 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
986   Вызывает ispc::NNERuntimeBasicCPUOperatorMemoryCellUpdateMemory( Output, RememberGate, Memory, Update, BatchSize, MemorySize, OutputStride, RememberGateStride, MemoryStride, UpdateStride)
997   Ветка препроцессора — #else
998     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1000       Цикл — for (uint32 Idx = 0; Idx < MemorySize; Idx++)
1002         Объявляет — const float Gate = Sigmoid(RememberGate[BatchIdx * RememberGateStride + Idx]);
1003         Объявляет — const float Prev = Memory[BatchIdx * MemoryStride + Idx];
1004         Объявляет — const float Targ = FMath::Tanh(Update[BatchIdx * UpdateStride + Idx]);
1006         Записывает в Output[BatchIdx * OutputStride + Idx] значение (1.0f - Gate) * Prev + Gate * Targ
```

<a id="sym-277157"></a>

## UE::NNE::RuntimeBasic::Private::OperatorMemoryCellUpdateOutput

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1012 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorMemoryCellUpdateOutput(float * RESTRICT Output,const float * RESTRICT PassthroughGate,const float * RESTRICT MemoryUpdate,const float * RESTRICT InputUpdate,const uint32 BatchSize,const uint32 OutputSize,const uint32 OutputStride,const uint32 PassthroughGateStride,const uint32 MemoryUpdateStride,const uint32 InputUpdateStride)
```

AST · строки 1012–1055

```
1024 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorMemoryCellUpdateOutput)
1026 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, PassthroughGate, OutputSize)
1027 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, MemoryUpdate, OutputSize)
1028 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, InputUpdate, OutputSize)
1030 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
1031   Вызывает ispc::NNERuntimeBasicCPUOperatorMemoryCellUpdateOutput( Output, PassthroughGate, MemoryUpdate, InputUpdate, BatchSize, OutputSize, OutputStride, PassthroughGateStride, MemoryUpdateStride, InputUpdateStride)
1042   Ветка препроцессора — #else
1043     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1045       Цикл — for (uint32 Idx = 0; Idx < OutputSize; Idx++)
1047         Объявляет — const float Gate = Sigmoid(PassthroughGate[BatchIdx * PassthroughGateStride + Idx]);
1048         Объявляет — const float MemTarg = FMath::Tanh(MemoryUpdate[BatchIdx * MemoryUpdateStride + Idx]);
1049         Объявляет — const float InTarg = FMath::Tanh(InputUpdate[BatchIdx * InputUpdateStride + Idx]);
1051         Записывает в Output[BatchIdx * OutputStride + Idx] значение (1.0f - Gate) * MemTarg + Gate * InTarg
```

<a id="sym-277158"></a>

## UE::NNE::RuntimeBasic::Private::OperatorGRUMaskInput

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1057 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorGRUMaskInput(float * RESTRICT Masked,const float * RESTRICT InputMemory,const float * RESTRICT RememberGate,const uint32 BatchSize,const uint32 OutputSize,const uint32 InputSize,const uint32 MaskedStride,const uint32 InputMemoryStride,const uint32 RememberGateStride)
```

AST · строки 1057–1101

```
1068 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorGRUMaskInput)
1070 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Masked, InputMemory, InputSize + OutputSize)
1071 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(Masked, RememberGate, InputSize + OutputSize, OutputSize)
1073 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
1074   Вызывает ispc::NNERuntimeBasicCPUOperatorGRUMaskInput( Masked, InputMemory, RememberGate, BatchSize, OutputSize, InputSize, MaskedStride, InputMemoryStride, RememberGateStride)
1084   Ветка препроцессора — #else
1085     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1087       Цикл — for (uint32 Idx = 0; Idx < InputSize; Idx++)
1089         Записывает в Masked[BatchIdx * MaskedStride + Idx] значение InputMemory[BatchIdx * InputMemoryStride + Idx]
1092       Цикл — for (uint32 Idx = 0; Idx < OutputSize; Idx++)
1094         Записывает в Masked[BatchIdx * MaskedStride + InputSize + Idx] значение Sigmoid(RememberGate[BatchIdx * RememberGateStride + Idx]) * InputMemory[BatchIdx * InputMemoryStride + InputSize + Idx]
```

<a id="sym-277159"></a>

## UE::NNE::RuntimeBasic::Private::OperatorGRUCellUpdateOutput

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1104 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorGRUCellUpdateOutput(float * RESTRICT OutputMemory,const float * RESTRICT InputMemory,const float * RESTRICT UpdateGate,const float * RESTRICT ActivationGate,const uint32 BatchSize,const uint32 OutputSize,const uint32 InputSize,const uint32 OutputMemoryStride,const uint32 InputMemoryStride,const uint32 UpdateGateStride,const uint32 ActivationGateStride)
```

AST · строки 1104–1151

```
1117 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorGRUCellUpdateOutput)
1119 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(OutputMemory, InputMemory, OutputSize + OutputSize, InputSize + OutputSize)
1120 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(OutputMemory, UpdateGate, OutputSize + OutputSize, OutputSize)
1121 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(OutputMemory, ActivationGate, OutputSize + OutputSize, OutputSize)
1123 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
1124   Вызывает ispc::NNERuntimeBasicCPUOperatorGRUCellUpdateOutput( OutputMemory, InputMemory, UpdateGate, ActivationGate, BatchSize, OutputSize, InputSize, OutputMemoryStride, InputMemoryStride, UpdateGateStride, ActivationGateStride)
1136   Ветка препроцессора — #else
1137     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1139       Цикл — for (uint32 Idx = 0; Idx < OutputSize; Idx++)
1141         Объявляет — const float MemoryValue = InputMemory[BatchIdx * InputMemoryStride + InputSize + Idx];
1142         Объявляет — const float UpdateGateValue = Sigmoid(UpdateGate[BatchIdx * UpdateGateStride + Idx]);
1143         Объявляет — const float ActivationGateValue = FMath::Tanh(ActivationGate[BatchIdx * ActivationGateStride + Idx]);
1144         Объявляет — const float OutputValue = (1.0f - UpdateGateValue) * MemoryValue + UpdateGateValue * ActivationGateValue;
1146         Записывает в OutputMemory[BatchIdx * OutputMemoryStride + Idx] значение OutputValue
1147         Записывает в OutputMemory[BatchIdx * OutputMemoryStride + OutputSize + Idx] значение OutputValue
```

<a id="sym-277160"></a>

## UE::NNE::RuntimeBasic::Private::OperatorAggregateGatherElements

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1153 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorAggregateGatherElements(float * RESTRICT OutputBuffer,const float * RESTRICT InputBuffer,const uint32 * RESTRICT ElementNums,const uint32 * RESTRICT ElementOffsets,const uint32 BatchSize,const uint32 ElementSize,const uint32 InputStride)
```

AST · строки 1153–1190

```
1162 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorAggregateGatherElements)
1164 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(OutputBuffer, InputBuffer, ElementSize)
1166 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
1167   Вызывает ispc::NNERuntimeBasicCPUOperatorAggregateGatherElements( OutputBuffer, InputBuffer, ElementNums, ElementOffsets, BatchSize, ElementSize, InputStride)
1175   Ветка препроцессора — #else
1176     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1178       Объявляет — const uint32 ElementNum = ElementNums[BatchIdx];
1179       Объявляет — const uint32 ElementOffset = ElementOffsets[BatchIdx];
1181       Цикл — for (uint32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
1183         Цикл — for (uint32 Idx = 0; Idx < ElementSize; Idx++)
1185           Записывает в OutputBuffer[(ElementOffset + ElementIdx) * ElementSize + Idx] значение InputBuffer[BatchIdx * InputStride + ElementIdx * ElementSize + Idx]
```

<a id="sym-277161"></a>

## UE::NNE::RuntimeBasic::Private::OperatorAggregateInsertOneHot

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1192 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorAggregateInsertOneHot(float * RESTRICT QueryBuffer,const uint32 Index,const uint32 BatchSize,const uint32 MaskSize,const uint32 QueryBufferStride)
```

AST · строки 1192–1219

```
1199 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorAggregateInsertOneHot)
1201 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
1202   Вызывает ispc::NNERuntimeBasicCPUOperatorAggregateInsertOneHot( QueryBuffer, Index, BatchSize, MaskSize, QueryBufferStride)
1208   Ветка препроцессора — #else
1209     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1211       Цикл — for (uint32 MaskIdx = 0; MaskIdx < MaskSize; MaskIdx++)
1213         Записывает в QueryBuffer[BatchIdx * QueryBufferStride + MaskIdx] значение 0.0f
1216       Записывает в QueryBuffer[BatchIdx * QueryBufferStride + Index] значение 1.0f
```

<a id="sym-277162"></a>

## UE::NNE::RuntimeBasic::Private::OperatorAggregateCountElementNum

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1221 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorAggregateCountElementNum(uint32 & TotalElementNum,uint32 * RESTRICT ElementNums,uint32 * RESTRICT ElementOffsets,const float * RESTRICT MaskBuffer,const uint32 BatchSize,const uint32 MaskSize,const uint32 MaskBufferStride)
```

AST · строки 1221–1257

```
1230 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorAggregateCountElementNum)
1232 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
1233   Вызывает ispc::NNERuntimeBasicCPUOperatorAggregateCountElementNum( TotalElementNum, ElementNums, ElementOffsets, MaskBuffer, BatchSize, MaskSize, MaskBufferStride)
1241   Ветка препроцессора — #else
1242     Записывает в TotalElementNum значение 0
1244     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1246       Объявляет — uint32 ElementSum = 0;
1247       Цикл — for (uint32 MaskIdx = 0; MaskIdx < MaskSize; MaskIdx++)
1249         Если (MaskBuffer[BatchIdx * MaskBufferStride + MaskIdx])
1249           Операция — ElementSum++
1252       Записывает в ElementOffsets[BatchIdx] значение TotalElementNum
1253       Записывает в ElementNums[BatchIdx] значение ElementSum
1254       Обновляет TotalElementNum операцией += с ElementSum
```

<a id="sym-277163"></a>

## UE::NNE::RuntimeBasic::Private::OperatorAggregateGatherFromSubLayers

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1259 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorAggregateGatherFromSubLayers(float * RESTRICT QueryBuffer,float * RESTRICT KeyBuffer,float * RESTRICT ValueBuffer,uint32 * RESTRICT ElementAccum,const uint32 * RESTRICT ElementNums,const uint32 * RESTRICT ElementOffsets,const TConstArrayView<TArray<uint32>> SubLayerBatchIndices,const TConstArrayView<TArray<float>> SubLayerQueryBuffers,const TConstArrayView<TArray<float>> SubLayerKeyBuffers,const TConstArrayView<TArray<float>> SubLayerValueBuffers,const uint32 BatchSize,const uint32 QuerySize,const uint32 KeySize,const uint32 ValueSize)
```

AST с фрагментами · строки 1259–1343

```
1275 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorAggregateGatherFromSubLayers)
1277 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(QueryBuffer, KeyBuffer, QuerySize, KeySize)
1278 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(QueryBuffer, ValueBuffer, QuerySize, ValueSize)
1279 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(KeyBuffer, ValueBuffer, KeySize, ValueSize)
1280 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(ElementAccum, ElementNums, BatchSize)
1281 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(ElementAccum, ElementOffsets, BatchSize)
1283 Объявляет — const uint32 SubLayerNum = SubLayerBatchIndices.Num();
1285 Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1287   Записывает в ElementAccum[BatchIdx] значение 0
1290 Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
1292   Объявляет — const float* RESTRICT SubLayerQueryBuffer = SubLayerQueryBuffers[SubLayerIdx].GetData();
1293   Объявляет — const float* RESTRICT SubLayerKeyBuffer = SubLayerKeyBuffers[SubLayerIdx].GetData();
1294   Объявляет — const float* RESTRICT SubLayerValueBuffer = SubLayerValueBuffers[SubLayerIdx].GetData();
1295   Объявляет — const uint32* RESTRICT SubLayerBatchIndicesBuffer = SubLayerBatchIndices[SubLayerIdx].GetData();
1296   Объявляет — const uint32 SubLayerBatchIndexNum = SubLayerBatchIndices[SubLayerIdx].Num();
1298   Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
1299     Вызывает ispc::NNERuntimeBasicCPUOperatorAggregateGatherQueryValueFromSubLayers( QueryBuffer, KeyBuffer, ValueBuffer, ElementAccum, ElementOffsets, SubLayerQueryBuffer, SubLayerKeyBuffer, SubLayerValueBuffer, SubLayerBatchIndicesBuffer, SubLayerBatchIndexNum, QuerySize, KeySize, ValueSize)
1313     Ветка препроцессора — #else
1314       Цикл — for (uint32 ElementIdx = 0; ElementIdx < SubLayerBatchIndexNum; ElementIdx++)
1316         Объявляет — const uint32 BatchIdx = SubLayerBatchIndicesBuffer[ElementIdx];
1317         Объявляет — const uint32 ElementOffset = ElementOffsets[BatchIdx] + ElementAccum[BatchIdx];
1319         Цикл — for (uint32 QueryIdx = 0; QueryIdx < QuerySize; QueryIdx++)
1321           Записывает в QueryBuffer[ElementOffset * QuerySize + QueryIdx] значение SubLayerQueryBuffer[ElementIdx * QuerySize + QueryIdx]
1324         Цикл — for (uint32 KeyIdx = 0; KeyIdx < KeySize; KeyIdx++)
1326           Записывает в KeyBuffer[ElementOffset * KeySize + KeyIdx] значение SubLayerKeyBuffer[ElementIdx * KeySize + KeyIdx]
1329         Цикл — for (uint32 ValueIdx = 0; ValueIdx < ValueSize; ValueIdx++)
1331           Записывает в ValueBuffer[ElementOffset * ValueSize + ValueIdx] значение SubLayerValueBuffer[ElementIdx * ValueSize + ValueIdx]
1334         Операция — ElementAccum[BatchIdx]++
1339 Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1341   Вызывает check(ElementAccum[BatchIdx] == ElementNums[BatchIdx])
```

<a id="sym-277164"></a>

## UE::NNE::RuntimeBasic::Private::OperatorAggregateDotProductAttention

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1345 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorAggregateDotProductAttention(float * RESTRICT Attention,const float * RESTRICT Queries,const float * RESTRICT Keys,const uint32 ElementNum,const uint32 AttentionEncodingSize,const uint32 AttentionHeadNum)
```

AST · строки 1345–1384

```
1353 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorAggregateDotProductAttention)
1355 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Attention, Queries, AttentionEncodingSize)
1356 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Attention, Keys, AttentionEncodingSize)
1358 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
1359   Вызывает ispc::NNERuntimeBasicCPUOperatorAggregateDotProductAttention( Attention, Queries, Keys, ElementNum, AttentionEncodingSize, AttentionHeadNum)
1366   Ветка препроцессора — #else
1367     Цикл — for (uint32 ElementIdx = 0; ElementIdx < ElementNum; ElementIdx++)
1369       Цикл — for (uint32 HeadIdx = 0; HeadIdx < AttentionHeadNum; HeadIdx++)
1371         Записывает в Attention[ElementIdx * AttentionHeadNum + HeadIdx] значение 0.0f
1373         Цикл — for (uint32 Idx = 0; Idx < AttentionEncodingSize; Idx++)
1375           Обновляет Attention[ElementIdx * AttentionHeadNum + HeadIdx] операцией += с ( Keys[ElementIdx * AttentionHeadNum * AttentionEncodingSize + HeadIdx * AttentionEncodingSize + Idx] * Queries[ElementIdx * AttentionHeadNum * AttentionEncodingSize + HeadIdx * AttentionEncodingSize + Idx])
1380         Обновляет Attention[ElementIdx * AttentionHeadNum + HeadIdx] операцией /= с FMath::Sqrt((float)AttentionEncodingSize)
```

<a id="sym-277165"></a>

## UE::NNE::RuntimeBasic::Private::OperatorEncodeElementNums

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1386 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorEncodeElementNums(float * RESTRICT OutputBuffer,const uint32 * RESTRICT ElementNums,const uint32 MaxElementNum,const uint32 BatchSize,const uint32 OutputStride)
```

AST · строки 1386–1397

```
1393 Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1395   Записывает в OutputBuffer[BatchIdx * OutputStride] значение (float)ElementNums[BatchIdx] / (float)MaxElementNum
```

<a id="sym-277166"></a>

## UE::NNE::RuntimeBasic::Private::OperatorAggregateSoftmaxPlusOneInplace

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1399 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorAggregateSoftmaxPlusOneInplace(float * RESTRICT AttentionMaxs,float * RESTRICT AttentionDenoms,float * RESTRICT Attention,const uint32 * RESTRICT ElementNums,const uint32 * RESTRICT ElementOffsets,const uint32 BatchSize,const uint32 AttentionHeadNum)
```

AST · строки 1399–1466

```
1408 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorAggregateSoftmaxPlusOneInplace)
1410 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(AttentionMaxs, AttentionDenoms, AttentionHeadNum)
1411 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(AttentionMaxs, Attention, AttentionHeadNum)
1412 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Attention, AttentionDenoms, AttentionHeadNum)
1420 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
1421   Вызывает ispc::NNERuntimeBasicCPUOperatorAggregateSoftmaxPlusOneInplace( AttentionMaxs, AttentionDenoms, Attention, ElementNums, ElementOffsets, BatchSize, AttentionHeadNum)
1429   Ветка препроцессора — #else
1430     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1432       Объявляет — const uint32 ElementNum = ElementNums[BatchIdx];
1433       Объявляет — const uint32 ElementOffset = ElementOffsets[BatchIdx];
1435       Цикл — for (uint32 HeadIdx = 0; HeadIdx < AttentionHeadNum; HeadIdx++)
1437         Записывает в AttentionMaxs[HeadIdx] значение 0.0f
1438         Записывает в AttentionDenoms[HeadIdx] значение 0.0f
1441       Цикл — for (uint32 ElementIdx = ElementOffset; ElementIdx < ElementOffset + ElementNum; ElementIdx++)
1443         Цикл — for (uint32 HeadIdx = 0; HeadIdx < AttentionHeadNum; HeadIdx++)
1445           Записывает в AttentionMaxs[HeadIdx] значение FMath::Max(AttentionMaxs[HeadIdx], Attention[ElementIdx * AttentionHeadNum + HeadIdx])
1449       Цикл — for (uint32 ElementIdx = ElementOffset; ElementIdx < ElementOffset + ElementNum; ElementIdx++)
1451         Цикл — for (uint32 HeadIdx = 0; HeadIdx < AttentionHeadNum; HeadIdx++)
1453           Обновляет AttentionDenoms[HeadIdx] операцией += с FMath::Exp(Attention[ElementIdx * AttentionHeadNum + HeadIdx] - AttentionMaxs[HeadIdx])
1457       Цикл — for (uint32 ElementIdx = ElementOffset; ElementIdx < ElementOffset + ElementNum; ElementIdx++)
1459         Цикл — for (uint32 HeadIdx = 0; HeadIdx < AttentionHeadNum; HeadIdx++)
1461           Записывает в Attention[ElementIdx * AttentionHeadNum + HeadIdx] значение FMath::Exp(Attention[ElementIdx * AttentionHeadNum + HeadIdx] - AttentionMaxs[HeadIdx]) / (AttentionDenoms[HeadIdx] + 1.0f)
```

<a id="sym-277167"></a>

## UE::NNE::RuntimeBasic::Private::OperatorAggregateAttentionSum

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1468 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorAggregateAttentionSum(float * RESTRICT Output,const float * RESTRICT Attention,const float * RESTRICT Values,const uint32 * RESTRICT ElementNums,const uint32 * RESTRICT ElementOffsets,const uint32 BatchSize,const uint32 EncodingSize,const uint32 AttentionHeadNum,const uint32 OutputStride)
```

AST · строки 1468–1526

```
1479 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorAggregateAttentionSum)
1481 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(Output, Attention, EncodingSize, AttentionHeadNum)
1482 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, Values, EncodingSize)
1484 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
1485   Вызывает ispc::NNERuntimeBasicCPUOperatorAggregateAttentionSum( Output, Attention, Values, ElementNums, ElementOffsets, BatchSize, EncodingSize, AttentionHeadNum, OutputStride)
1495   Ветка препроцессора — #else
1496     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1498       Цикл — for (uint32 HeadIdx = 0; HeadIdx < AttentionHeadNum; HeadIdx++)
1500         Цикл — for (uint32 Idx = 0; Idx < EncodingSize; Idx++)
1502           Записывает в Output[BatchIdx * OutputStride + HeadIdx * EncodingSize + Idx] значение 0.0f
1506       Объявляет — const uint32 ElementNum = ElementNums[BatchIdx];
1507       Объявляет — const uint32 ElementOffset = ElementOffsets[BatchIdx];
1509       Цикл — for (uint32 ElementIdx = ElementOffset; ElementIdx < ElementOffset + ElementNum; ElementIdx++)
1511         Цикл — for (uint32 HeadIdx = 0; HeadIdx < AttentionHeadNum; HeadIdx++)
1513           Объявляет — const float Scale = Attention[ElementIdx * AttentionHeadNum + HeadIdx];
1515           Если (Scale != 0.0f)
1517             Цикл — for (uint32 Idx = 0; Idx < EncodingSize; Idx++)
1519               Обновляет Output[BatchIdx * OutputStride + HeadIdx * EncodingSize + Idx] операцией += с Scale * Values[ElementIdx * AttentionHeadNum * EncodingSize + HeadIdx * EncodingSize + Idx]
```

<a id="sym-277168"></a>

## UE::NNE::RuntimeBasic::Private::OperatorGather

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1528 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorGather(float * RESTRICT OutputBuffer,const float * RESTRICT InputBuffer,const uint32 * RESTRICT BatchIndices,const uint32 BatchIndexNum,const uint32 InputOutputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 1528–1560

```
1537 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorGather)
1539 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(OutputBuffer, InputBuffer, InputOutputSize)
1541 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
1542   Вызывает ispc::NNERuntimeBasicCPUOperatorGather( OutputBuffer, InputBuffer, BatchIndices, BatchIndexNum, InputOutputSize, OutputStride, InputStride)
1550   Ветка препроцессора — #else
1551     Цикл — for (uint32 BatchIndexIdx = 0; BatchIndexIdx < BatchIndexNum; BatchIndexIdx++)
1553       Объявляет — const uint32 SrcBatchIdx = BatchIndices[BatchIndexIdx];
1554       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
1556         Записывает в OutputBuffer[BatchIndexIdx * OutputStride + Idx] значение InputBuffer[SrcBatchIdx * InputStride + Idx]
```

<a id="sym-277169"></a>

## UE::NNE::RuntimeBasic::Private::OperatorScatter

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1562 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorScatter(float * RESTRICT OutputBuffer,const float * RESTRICT InputBuffer,const uint32 * RESTRICT BatchIndices,const uint32 BatchIndexNum,const uint32 InputOutputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 1562–1594

```
1571 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorScatter)
1573 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(OutputBuffer, InputBuffer, InputOutputSize)
1575 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
1576   Вызывает ispc::NNERuntimeBasicCPUOperatorScatter( OutputBuffer, InputBuffer, BatchIndices, BatchIndexNum, InputOutputSize, OutputStride, InputStride)
1584   Ветка препроцессора — #else
1585     Цикл — for (uint32 BatchIndexIdx = 0; BatchIndexIdx < BatchIndexNum; BatchIndexIdx++)
1587       Объявляет — const uint32 DstBatchIdx = BatchIndices[BatchIndexIdx];
1588       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
1590         Записывает в OutputBuffer[DstBatchIdx * OutputStride + Idx] значение InputBuffer[BatchIndexIdx * InputStride + Idx]
```

<a id="sym-277170"></a>

## UE::NNE::RuntimeBasic::Private::OperatorGatherSubLayerBatchIndicesExclusive

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1596 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorGatherSubLayerBatchIndicesExclusive(TArrayView<TArray<uint32>> SubLayerBatchIndices,const float * RESTRICT SubLayerMaskBuffer,const uint32 BatchSize,const uint32 SubLayerMaskSize,const uint32 SubLayerMaskStride)
```

AST · строки 1596–1625

```
1603 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorGatherSubLayerBatchIndicesExclusive)
1605 Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerMaskSize; SubLayerIdx++)
1607   Вызывает SubLayerBatchIndices[SubLayerIdx].Reset()
1610 Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1612   Объявляет — bool bFound = false;
1613   Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerMaskSize; SubLayerIdx++)
1615     Если (SubLayerMaskBuffer[BatchIdx * SubLayerMaskStride + SubLayerIdx])
1617       Вызывает SubLayerBatchIndices[SubLayerIdx].Add(BatchIdx)
1618       Записывает в bFound значение true
1619       Выходит из ближайшего цикла или switch — break;
1623   Вызывает checkf(bFound, TEXT("SubLayer index not found."))
```

<a id="sym-277171"></a>

## UE::NNE::RuntimeBasic::Private::OperatorGatherSubLayerBatchIndicesInclusive

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1627 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorGatherSubLayerBatchIndicesInclusive(TArrayView<TArray<uint32>> SubLayerBatchIndices,const float * RESTRICT SubLayerMaskBuffer,const uint32 BatchSize,const uint32 SubLayerMaskSize,const uint32 SubLayerMaskStride)
```

AST · строки 1627–1651

```
1634 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorGatherSubLayerBatchIndicesInclusive)
1636 Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerMaskSize; SubLayerIdx++)
1638   Вызывает SubLayerBatchIndices[SubLayerIdx].Reset()
1641 Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1643   Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerMaskSize; SubLayerIdx++)
1645     Если (SubLayerMaskBuffer[BatchIdx * SubLayerMaskStride + SubLayerIdx])
1647       Вызывает SubLayerBatchIndices[SubLayerIdx].Add(BatchIdx)
```

<a id="sym-277172"></a>

## UE::NNE::RuntimeBasic::Private::OperatorGatherTopTwoSubLayerBatchIndices

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1653 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorGatherTopTwoSubLayerBatchIndices(TArrayView<TArray<uint32>> SubLayerBatchIndices,uint32 * RESTRICT BatchSubLayerIndex0,uint32 * RESTRICT BatchSubLayerIndex1,float * RESTRICT BatchSubLayerWeight0,float * RESTRICT BatchSubLayerWeight1,uint32 * RESTRICT BatchSubLayerOutputIndex0,uint32 * RESTRICT BatchSubLayerOutputIndex1,const float * RESTRICT SubLayerGateBuffer,const uint32 BatchSize,const uint32 SubLayerGateSize,const uint32 SubLayerGateStride)
```

AST · строки 1653–1717

```
1666 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorGatherTopTwoSubLayerBatchIndices)
1668 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(BatchSubLayerIndex0, BatchSubLayerIndex1, BatchSize)
1669 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(BatchSubLayerWeight0, BatchSubLayerWeight1, BatchSize)
1670 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(BatchSubLayerOutputIndex0, BatchSubLayerOutputIndex1, BatchSize)
1672 Вызывает check(SubLayerGateSize >= 2)
1674 Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerGateSize; SubLayerIdx++)
1676   Вызывает SubLayerBatchIndices[SubLayerIdx].Reset()
1679 Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1681   Объявляет — int32 BestIdx0 = INDEX_NONE;
1682   Объявляет — int32 BestIdx1 = INDEX_NONE;
1683   Объявляет — float BestVal0 = -FLT_MAX;
1684   Объявляет — float BestVal1 = -FLT_MAX;
1686   Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerGateSize; SubLayerIdx++)
1688     Объявляет — const float GateValue = SubLayerGateBuffer[BatchIdx * SubLayerGateStride + SubLayerIdx];
1690     Если (GateValue > BestVal0)
1692       Записывает в BestIdx1 значение BestIdx0
1693       Записывает в BestVal1 значение BestVal0
1694       Записывает в BestIdx0 значение SubLayerIdx
1695       Записывает в BestVal0 значение GateValue
1696       Переходит к следующей итерации — continue;
1699     Если (GateValue > BestVal1)
1701       Записывает в BestIdx1 значение SubLayerIdx
1702       Записывает в BestVal1 значение GateValue
1703       Переходит к следующей итерации — continue;
1707   Объявляет — const float ExpVal0 = FMath::Exp(BestVal0 - FMath::Max(BestVal0, BestVal1));
1708   Объявляет — const float ExpVal1 = FMath::Exp(BestVal1 - FMath::Max(BestVal0, BestVal1));
1710   Записывает в BatchSubLayerIndex0[BatchIdx] значение BestIdx0
1711   Записывает в BatchSubLayerIndex1[BatchIdx] значение BestIdx1
1712   Записывает в BatchSubLayerWeight0[BatchIdx] значение ExpVal0 / (ExpVal0 + ExpVal1)
1713   Записывает в BatchSubLayerWeight1[BatchIdx] значение ExpVal1 / (ExpVal0 + ExpVal1)
1714   Записывает в BatchSubLayerOutputIndex0[BatchIdx] значение SubLayerBatchIndices[BestIdx0].Add(BatchIdx)
1715   Записывает в BatchSubLayerOutputIndex1[BatchIdx] значение SubLayerBatchIndices[BestIdx1].Add(BatchIdx)
```

<a id="sym-277173"></a>

## UE::NNE::RuntimeBasic::Private::OperatorGatherTopTwoFromSubLayers

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1719 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorGatherTopTwoFromSubLayers(float * RESTRICT OutputBuffer,const uint32 * RESTRICT BatchSubLayerIndex0,const uint32 * RESTRICT BatchSubLayerIndex1,const float * RESTRICT BatchSubLayerWeight0,const float * RESTRICT BatchSubLayerWeight1,const uint32 * RESTRICT BatchSubLayerOutputIndex0,const uint32 * RESTRICT BatchSubLayerOutputIndex1,const TConstArrayView<TArray<float>> SubLayerOutputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 SubLayerOutputStride,const uint32 OutputBufferStride)
```

AST с фрагментами · строки 1719–1760

```
1733 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorGatherTopTwoFromSubLayers)
1735 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(OutputBuffer, BatchSubLayerWeight0, OutputBufferSize, BatchSize)
1736 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZES(OutputBuffer, BatchSubLayerWeight1, OutputBufferSize, BatchSize)
1738 Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1740   Объявляет — const uint32 SubLayerIndex0 = BatchSubLayerIndex0[BatchIdx];
1741   Объявляет — const uint32 SubLayerIndex1 = BatchSubLayerIndex1[BatchIdx];
1742   Объявляет — const float Weight0 = BatchSubLayerWeight0[BatchIdx];
1743   Объявляет — const float Weight1 = BatchSubLayerWeight1[BatchIdx];
1744   Объявляет — const uint32 SubLayerOutputIndex0 = BatchSubLayerOutputIndex0[BatchIdx];
1745   Объявляет — const uint32 SubLayerOutputIndex1 = BatchSubLayerOutputIndex1[BatchIdx];
1747   Объявляет — const float* RESTRICT SubLayerOutputBuffer0 = SubLayerOutputBuffer[SubLayerIndex0].GetData();
1748   Объявляет — const float* RESTRICT SubLayerOutputBuffer1 = SubLayerOutputBuffer[SubLayerIndex1].GetData();
1750   Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(OutputBuffer, SubLayerOutputBuffer0, OutputBufferSize)
1751   Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(OutputBuffer, SubLayerOutputBuffer1, OutputBufferSize)
1753   Цикл — for (uint32 OutputIdx = 0; OutputIdx < OutputBufferSize; OutputIdx++)
1755     Записывает в OutputBuffer[BatchIdx * OutputBufferStride + OutputIdx] значение Weight0 * SubLayerOutputBuffer0[SubLayerOutputIndex0 * SubLayerOutputStride + OutputIdx] + Weight1 * SubLayerOutputBuffer1[SubLayerOutputIndex1 * SubLayerOutputStride + OutputIdx]
```

<a id="sym-277174"></a>

## UE::NNE::RuntimeBasic::Private::OperatorLayerNorm

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1762 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorLayerNorm(float * RESTRICT Output,const float * RESTRICT Input,const float * RESTRICT Offset,const float * RESTRICT Scale,const float Epsilon,const uint32 BatchSize,const uint32 InputOutputSize,const uint32 OutputStride,const uint32 InputStride)
```

AST · строки 1762–1810

```
1773 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorLayerNorm)
1775 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(Output, Input, InputOutputSize)
1777 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
1778   Вызывает ispc::NNERuntimeBasicCPUOperatorLayerNorm( Output, Input, Offset, Scale, Epsilon, BatchSize, InputOutputSize, OutputStride, InputStride)
1788   Ветка препроцессора — #else
1789     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1791       Объявляет — float Mean = 0.0f;
1792       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
1794         Обновляет Mean операцией += с Input[BatchIdx * InputStride + Idx] / InputOutputSize
1797       Объявляет — float Std = 0.0f;
1798       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
1800         Обновляет Std операцией += с FMath::Square(Input[BatchIdx * InputStride + Idx] - Mean) / InputOutputSize
1802       Записывает в Std значение FMath::Sqrt(Std + Epsilon)
1804       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
1806         Записывает в Output[BatchIdx * OutputStride + Idx] значение ((Input[BatchIdx * InputStride + Idx] - Mean) / Std) * Scale[Idx] + Offset[Idx]
```

<a id="sym-277175"></a>

## UE::NNE::RuntimeBasic::Private::OperatorLayerFiLM

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1812 · function

```
void UE::NNE::RuntimeBasic::Private::OperatorLayerFiLM(float * RESTRICT InputOutput,const float * RESTRICT Condition,const uint32 BatchSize,const uint32 InputOutputSize,const uint32 InputOutputStride,const uint32 ConditionStride)
```

AST · строки 1812–1844

```
1820 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::OperatorLayerFiLM)
1822 Вызывает NNE_RUNTIME_BASIC_CHECK_ALIASING_SIZE(InputOutput, Condition, InputOutputSize)
1824 Ветка препроцессора — #if NNE_RUNTIME_BASIC_ENABLE_ISPC
1825   Вызывает ispc::NNERuntimeBasicCPUOperatorLayerFiLM( InputOutput, Condition, BatchSize, InputOutputSize, InputOutputStride, ConditionStride)
1832   Ветка препроцессора — #else
1833     Цикл — for (uint32 BatchIdx = 0; BatchIdx < BatchSize; BatchIdx++)
1835       Цикл — for (uint32 Idx = 0; Idx < InputOutputSize; Idx++)
1837         Записывает в InputOutput[BatchIdx * InputOutputStride + Idx] значение (InputOutput[BatchIdx * InputOutputStride + Idx] * Condition[BatchIdx * ConditionStride + Idx]) + Condition[BatchIdx * ConditionStride + InputOutputSize + Idx]
```

<a id="sym-277176"></a>

## UE::NNE::RuntimeBasic::Private::ILayerInstance::~ILayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1897 · prototype

```
UE::NNE::RuntimeBasic::Private::ILayerInstance::~ILayerInstance()
```

Явное объявление · строки 1897–1897

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277177"></a>

## UE::NNE::RuntimeBasic::Private::ILayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1900 · prototype

```
void UE::NNE::RuntimeBasic::Private::ILayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

Явное объявление · строки 1900–1900

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-277178"></a>

## UE::NNE::RuntimeBasic::Private::ILayerInstance::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1903 · prototype

```
ELayerType UE::NNE::RuntimeBasic::Private::ILayerInstance::GetLayerType() const
```

Явное объявление · строки 1903–1903

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-277179"></a>

## UE::NNE::RuntimeBasic::Private::ILayer::~ILayer

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1912 · prototype

```
UE::NNE::RuntimeBasic::Private::ILayer::~ILayer()
```

Явное объявление · строки 1912–1912

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277180"></a>

## UE::NNE::RuntimeBasic::Private::ILayer::MakeInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1915 · function

```
TSharedPtr<ILayerInstance> UE::NNE::RuntimeBasic::Private::ILayer::MakeInstance() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1915–1915

```
1915 Возвращает nullptr
```

<a id="sym-277181"></a>

## UE::NNE::RuntimeBasic::Private::ILayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1918 · prototype

```
ELayerType UE::NNE::RuntimeBasic::Private::ILayer::GetLayerType() const
```

Явное объявление · строки 1918–1918

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-277182"></a>

## UE::NNE::RuntimeBasic::Private::ILayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1921 · prototype

```
uint32 UE::NNE::RuntimeBasic::Private::ILayer::GetInputSize() const
```

Явное объявление · строки 1921–1921

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-277183"></a>

## UE::NNE::RuntimeBasic::Private::ILayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1924 · prototype

```
uint32 UE::NNE::RuntimeBasic::Private::ILayer::GetOutputSize() const
```

Явное объявление · строки 1924–1924

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-277184"></a>

## UE::NNE::RuntimeBasic::Private::ILayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1927 · prototype

```
void UE::NNE::RuntimeBasic::Private::ILayer::SerializationSize(uint64 & InOutOffset) const
```

Явное объявление · строки 1927–1927

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-277185"></a>

## UE::NNE::RuntimeBasic::Private::ILayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1930 · prototype

```
void UE::NNE::RuntimeBasic::Private::ILayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

Явное объявление · строки 1930–1930

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-277186"></a>

## UE::NNE::RuntimeBasic::Private::ILayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1933 · prototype

```
void UE::NNE::RuntimeBasic::Private::ILayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

Явное объявление · строки 1933–1933

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-277187"></a>

## UE::NNE::RuntimeBasic::Private::ILayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1947 · prototype

```
void UE::NNE::RuntimeBasic::Private::ILayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

Явное объявление · строки 1947–1947

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-277188"></a>

## UE::NNE::RuntimeBasic::Private::FSequenceLayerInstance::FSequenceLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1966 · prototype

```
UE::NNE::RuntimeBasic::Private::FSequenceLayerInstance::FSequenceLayerInstance(const FSequenceLayer & InSequenceLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277199)

<a id="sym-277189"></a>

## UE::NNE::RuntimeBasic::Private::FSequenceLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1968 · prototype

```
void UE::NNE::RuntimeBasic::Private::FSequenceLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277200)

<a id="sym-277190"></a>

## UE::NNE::RuntimeBasic::Private::FSequenceLayerInstance::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1969 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FSequenceLayerInstance::GetLayerType() const
```

AST · строки 1969–1969

```
1969 Возвращает ELayerType::Sequence
```

<a id="sym-277191"></a>

## UE::NNE::RuntimeBasic::Private::FSequenceLayer::MakeInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1980 · function

```
TSharedPtr<ILayerInstance> UE::NNE::RuntimeBasic::Private::FSequenceLayer::MakeInstance() const
```

AST · строки 1980–1980

```
1980 Возвращает MakeShared<FSequenceLayerInstance>(*this)
```

<a id="sym-277192"></a>

## UE::NNE::RuntimeBasic::Private::FSequenceLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1981 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FSequenceLayer::GetLayerType() const
```

AST · строки 1981–1981

```
1981 Возвращает ELayerType::Sequence
```

<a id="sym-277193"></a>

## UE::NNE::RuntimeBasic::Private::FSequenceLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1982 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FSequenceLayer::GetInputSize() const
```

AST · строки 1982–1982

```
1982 Возвращает Layers.Num() > 0 ? Layers[0]->GetInputSize() : 0
```

<a id="sym-277194"></a>

## UE::NNE::RuntimeBasic::Private::FSequenceLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1983 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FSequenceLayer::GetOutputSize() const
```

AST · строки 1983–1983

```
1983 Возвращает Layers.Num() > 0 ? Layers.Last()->GetOutputSize() : 0
```

<a id="sym-277195"></a>

## UE::NNE::RuntimeBasic::Private::FSequenceLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1985 · function

```
void UE::NNE::RuntimeBasic::Private::FSequenceLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 1985–1989

```
1987 Вызывает Serialization::Size(InOutOffset, (uint32)Layers.Num())
1988 Вызывает Serialization::Size(InOutOffset, Layers)
```

<a id="sym-277196"></a>

## UE::NNE::RuntimeBasic::Private::FSequenceLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 1991 · function

```
void UE::NNE::RuntimeBasic::Private::FSequenceLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 1991–2005

```
1993 Объявляет — uint32 LayerNum = 0;
1994 Вызывает Serialization::Load(InOutOffset, LayerNum, Data)
1995 Вызывает Layers.Init(nullptr, LayerNum)
1996 Вызывает Serialization::Load(InOutOffset, Layers, Data)
1998 Вызывает LayerInputSizes.SetNumUninitialized(LayerNum)
1999 Вызывает LayerOutputSizes.SetNumUninitialized(LayerNum)
2000 Цикл — for (uint32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
2002   Записывает в LayerInputSizes[LayerIdx] значение Layers[LayerIdx]->GetInputSize()
2003   Записывает в LayerOutputSizes[LayerIdx] значение Layers[LayerIdx]->GetOutputSize()
```

<a id="sym-277197"></a>

## UE::NNE::RuntimeBasic::Private::FSequenceLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2007 · function

```
void UE::NNE::RuntimeBasic::Private::FSequenceLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 2007–2011

```
2009 Вызывает Serialization::Save(InOutOffset, (uint32)Layers.Num(), Data)
2010 Вызывает Serialization::Save(InOutOffset, Layers, Data)
```

<a id="sym-277198"></a>

## UE::NNE::RuntimeBasic::Private::FSequenceLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2013 · function

```
void UE::NNE::RuntimeBasic::Private::FSequenceLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 2013–2103

```
2023 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FSequenceLayer::Evaluate)
2024 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
2025 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
2026 Вызывает check(Instance && Instance->GetLayerType() == GetLayerType())
2028 Объявляет — FSequenceLayerInstance* SequenceInstance = StaticCast<FSequenceLayerInstance*>(Instance);
2030 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
2032 Объявляет — const uint32 LayerNum = Layers.Num();
2036 Если (LayerNum == 1)
2038   Вызывает Layers[0]->Evaluate( SequenceInstance->Instances[0].Get(), OutputBuffer, InputBuffer, BatchSize, OutputBufferSize, InputBufferSize, OutputBufferStride, InputBufferStride)
2048   Завершает вызов без значения
2053 Вызывает Layers[0]->Evaluate( SequenceInstance->Instances[0].Get(), SequenceInstance->ActivationBufferFront.GetData(), InputBuffer, BatchSize, LayerOutputSizes[0], LayerInputSizes[0], SequenceInstance->ActivationStride, InputBufferStride)
2065 Цикл — for (uint32 LayerIdx = 1; LayerIdx < LayerNum - 1; LayerIdx++)
2067   Объявляет — TConstArrayView<float> LayerInput = LayerIdx % 2 == 0 ? SequenceInstance->ActivationBufferBack : SequenceInstance->ActivationBufferFront;
2071   Объявляет — TArrayView<float> LayerOutput = LayerIdx % 2 == 0 ? SequenceInstance->ActivationBufferFront : SequenceInstance->ActivationBufferBack;
2075   Вызывает Layers[LayerIdx]->Evaluate( SequenceInstance->Instances[LayerIdx].Get(), LayerOutput.GetData(), LayerInput.GetData(), BatchSize, LayerOutputSizes[LayerIdx], LayerInputSizes[LayerIdx], SequenceInstance->ActivationStride, SequenceInstance->ActivationStride)
2088 Объявляет — TConstArrayView<float> FinalLayerInput = LayerNum % 2 == 0 ? SequenceInstance->ActivationBufferFront : SequenceInstance->ActivationBufferBack;
2092 Вызывает Layers.Last()->Evaluate( SequenceInstance->Instances.Last().Get(), OutputBuffer, FinalLayerInput.GetData(), BatchSize, OutputBufferSize, LayerInputSizes.Last(), OutputBufferStride, SequenceInstance->ActivationStride)
2102 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277199"></a>

## UE::NNE::RuntimeBasic::Private::FSequenceLayerInstance::FSequenceLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2110 · function

```
UE::NNE::RuntimeBasic::Private::FSequenceLayerInstance::FSequenceLayerInstance(const FSequenceLayer & InSequenceLayer)
```

AST · строки 2110–2135

```
2111 Инициализирует — : SequenceLayer(InSequenceLayer)
2113 Объявляет — const uint32 LayerNum = SequenceLayer.Layers.Num();
2114 Вызывает Instances.Init(nullptr, LayerNum)
2116 Цикл — for (uint32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
2118   Записывает в Instances[LayerIdx] значение SequenceLayer.Layers[LayerIdx]->MakeInstance()
2123 Если (LayerNum == 0)
2125   Записывает в ActivationStride значение 0
2127 Иначе
2129   Записывает в ActivationStride значение SequenceLayer.Layers[0]->GetOutputSize()
2130   Цикл — for (uint32 LayerIdx = 1; LayerIdx < LayerNum - 1; LayerIdx++)
2132     Записывает в ActivationStride значение FMath::Max(ActivationStride, SequenceLayer.Layers[LayerIdx]->GetOutputSize())
```

<a id="sym-277200"></a>

## UE::NNE::RuntimeBasic::Private::FSequenceLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2137 · function

```
void UE::NNE::RuntimeBasic::Private::FSequenceLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

AST · строки 2137–2157

```
2139 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FSequenceLayerInstance::SetMaxBatchSize)
2143 Перебор — for (const TSharedPtr<ILayerInstance>& Instance : Instances)
2146   Если (Instance)
2148     Вызывает Instance->SetMaxBatchSize(MaxBatchSize)
2155 Вызывает ActivationBufferFront.SetNumUninitialized(MaxBatchSize * ActivationStride, EAllowShrinking::No)
2156 Вызывает ActivationBufferBack.SetNumUninitialized(MaxBatchSize * ActivationStride, EAllowShrinking::No)
```

<a id="sym-277201"></a>

## UE::NNE::RuntimeBasic::Private::FNormalizeLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2163 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FNormalizeLayer::GetLayerType() const
```

AST · строки 2163–2163

```
2163 Возвращает ELayerType::Normalize
```

<a id="sym-277202"></a>

## UE::NNE::RuntimeBasic::Private::FNormalizeLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2164 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FNormalizeLayer::GetInputSize() const
```

AST · строки 2164–2164

```
2164 Возвращает InputOutputSize
```

<a id="sym-277203"></a>

## UE::NNE::RuntimeBasic::Private::FNormalizeLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2165 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FNormalizeLayer::GetOutputSize() const
```

AST · строки 2165–2165

```
2165 Возвращает InputOutputSize
```

<a id="sym-277204"></a>

## UE::NNE::RuntimeBasic::Private::FNormalizeLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2167 · function

```
void UE::NNE::RuntimeBasic::Private::FNormalizeLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 2167–2172

```
2169 Вызывает Serialization::Size(InOutOffset, InputOutputSize)
2170 Вызывает Serialization::Size(InOutOffset, Mean)
2171 Вызывает Serialization::Size(InOutOffset, Std)
```

<a id="sym-277205"></a>

## UE::NNE::RuntimeBasic::Private::FNormalizeLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2174 · function

```
void UE::NNE::RuntimeBasic::Private::FNormalizeLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 2174–2179

```
2176 Вызывает Serialization::Load(InOutOffset, InputOutputSize, Data)
2177 Вызывает Serialization::Load(InOutOffset, Mean, Data, InputOutputSize)
2178 Вызывает Serialization::Load(InOutOffset, Std, Data, InputOutputSize)
```

<a id="sym-277206"></a>

## UE::NNE::RuntimeBasic::Private::FNormalizeLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2181 · function

```
void UE::NNE::RuntimeBasic::Private::FNormalizeLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 2181–2186

```
2183 Вызывает Serialization::Save(InOutOffset, InputOutputSize, Data)
2184 Вызывает Serialization::Save(InOutOffset, Mean, Data)
2185 Вызывает Serialization::Save(InOutOffset, Std, Data)
```

<a id="sym-277207"></a>

## UE::NNE::RuntimeBasic::Private::FNormalizeLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2188 · function

```
void UE::NNE::RuntimeBasic::Private::FNormalizeLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 2188–2215

```
2198 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FNormalizeLayer::Evaluate)
2199 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
2200 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
2201 Вызывает check(Instance == nullptr)
2202 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
2204 Вызывает OperatorNormalize( OutputBuffer, InputBuffer, Mean.GetData(), Std.GetData(), BatchSize, InputOutputSize, OutputBufferStride, InputBufferStride)
2214 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277208"></a>

## UE::NNE::RuntimeBasic::Private::FDenormalizeLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2226 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FDenormalizeLayer::GetLayerType() const
```

AST · строки 2226–2226

```
2226 Возвращает ELayerType::Denormalize
```

<a id="sym-277209"></a>

## UE::NNE::RuntimeBasic::Private::FDenormalizeLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2227 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FDenormalizeLayer::GetInputSize() const
```

AST · строки 2227–2227

```
2227 Возвращает InputOutputSize
```

<a id="sym-277210"></a>

## UE::NNE::RuntimeBasic::Private::FDenormalizeLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2228 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FDenormalizeLayer::GetOutputSize() const
```

AST · строки 2228–2228

```
2228 Возвращает InputOutputSize
```

<a id="sym-277211"></a>

## UE::NNE::RuntimeBasic::Private::FDenormalizeLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2230 · function

```
void UE::NNE::RuntimeBasic::Private::FDenormalizeLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 2230–2235

```
2232 Вызывает Serialization::Size(InOutOffset, InputOutputSize)
2233 Вызывает Serialization::Size(InOutOffset, Mean)
2234 Вызывает Serialization::Size(InOutOffset, Std)
```

<a id="sym-277212"></a>

## UE::NNE::RuntimeBasic::Private::FDenormalizeLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2237 · function

```
void UE::NNE::RuntimeBasic::Private::FDenormalizeLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 2237–2242

```
2239 Вызывает Serialization::Load(InOutOffset, InputOutputSize, Data)
2240 Вызывает Serialization::Load(InOutOffset, Mean, Data, InputOutputSize)
2241 Вызывает Serialization::Load(InOutOffset, Std, Data, InputOutputSize)
```

<a id="sym-277213"></a>

## UE::NNE::RuntimeBasic::Private::FDenormalizeLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2244 · function

```
void UE::NNE::RuntimeBasic::Private::FDenormalizeLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 2244–2249

```
2246 Вызывает Serialization::Save(InOutOffset, InputOutputSize, Data)
2247 Вызывает Serialization::Save(InOutOffset, Mean, Data)
2248 Вызывает Serialization::Save(InOutOffset, Std, Data)
```

<a id="sym-277214"></a>

## UE::NNE::RuntimeBasic::Private::FDenormalizeLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2251 · function

```
void UE::NNE::RuntimeBasic::Private::FDenormalizeLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 2251–2278

```
2261 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FDenormalizeLayer::Evaluate)
2262 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
2263 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
2264 Вызывает check(Instance == nullptr)
2265 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
2267 Вызывает OperatorDenormalize( OutputBuffer, InputBuffer, Mean.GetData(), Std.GetData(), BatchSize, InputOutputSize, OutputBufferStride, InputBufferStride)
2277 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277215"></a>

## UE::NNE::RuntimeBasic::Private::FLinearLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2289 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FLinearLayer::GetLayerType() const
```

AST · строки 2289–2289

```
2289 Возвращает ELayerType::Linear
```

<a id="sym-277216"></a>

## UE::NNE::RuntimeBasic::Private::FLinearLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2290 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FLinearLayer::GetInputSize() const
```

AST · строки 2290–2290

```
2290 Возвращает InputSize
```

<a id="sym-277217"></a>

## UE::NNE::RuntimeBasic::Private::FLinearLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2291 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FLinearLayer::GetOutputSize() const
```

AST · строки 2291–2291

```
2291 Возвращает OutputSize
```

<a id="sym-277218"></a>

## UE::NNE::RuntimeBasic::Private::FLinearLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2293 · function

```
void UE::NNE::RuntimeBasic::Private::FLinearLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 2293–2299

```
2295 Вызывает Serialization::Size(InOutOffset, InputSize)
2296 Вызывает Serialization::Size(InOutOffset, OutputSize)
2297 Вызывает Serialization::Size(InOutOffset, Biases)
2298 Вызывает Serialization::Size(InOutOffset, Weights)
```

<a id="sym-277219"></a>

## UE::NNE::RuntimeBasic::Private::FLinearLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2301 · function

```
void UE::NNE::RuntimeBasic::Private::FLinearLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 2301–2307

```
2303 Вызывает Serialization::Load(InOutOffset, InputSize, Data)
2304 Вызывает Serialization::Load(InOutOffset, OutputSize, Data)
2305 Вызывает Serialization::Load(InOutOffset, Biases, Data, OutputSize)
2306 Вызывает Serialization::Load(InOutOffset, Weights, Data, InputSize * OutputSize)
```

<a id="sym-277220"></a>

## UE::NNE::RuntimeBasic::Private::FLinearLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2309 · function

```
void UE::NNE::RuntimeBasic::Private::FLinearLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 2309–2315

```
2311 Вызывает Serialization::Save(InOutOffset, InputSize, Data)
2312 Вызывает Serialization::Save(InOutOffset, OutputSize, Data)
2313 Вызывает Serialization::Save(InOutOffset, Biases, Data)
2314 Вызывает Serialization::Save(InOutOffset, Weights, Data)
```

<a id="sym-277221"></a>

## UE::NNE::RuntimeBasic::Private::FLinearLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2317 · function

```
void UE::NNE::RuntimeBasic::Private::FLinearLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 2317–2345

```
2327 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FLinearLayer::Evaluate)
2328 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
2329 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
2330 Вызывает check(Instance == nullptr)
2331 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
2333 Вызывает OperatorLinear( OutputBuffer, InputBuffer, Weights.GetData(), Biases.GetData(), BatchSize, OutputSize, InputSize, OutputBufferStride, InputBufferStride)
2344 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277222"></a>

## UE::NNE::RuntimeBasic::Private::FCompressedLinearLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2357 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FCompressedLinearLayer::GetLayerType() const
```

AST · строки 2357–2357

```
2357 Возвращает ELayerType::CompressedLinear
```

<a id="sym-277223"></a>

## UE::NNE::RuntimeBasic::Private::FCompressedLinearLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2358 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FCompressedLinearLayer::GetInputSize() const
```

AST · строки 2358–2358

```
2358 Возвращает InputSize
```

<a id="sym-277224"></a>

## UE::NNE::RuntimeBasic::Private::FCompressedLinearLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2359 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FCompressedLinearLayer::GetOutputSize() const
```

AST · строки 2359–2359

```
2359 Возвращает OutputSize
```

<a id="sym-277225"></a>

## UE::NNE::RuntimeBasic::Private::FCompressedLinearLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2361 · function

```
void UE::NNE::RuntimeBasic::Private::FCompressedLinearLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 2361–2369

```
2363 Вызывает Serialization::Size(InOutOffset, InputSize)
2364 Вызывает Serialization::Size(InOutOffset, OutputSize)
2365 Вызывает Serialization::Size(InOutOffset, WeightOffsets)
2366 Вызывает Serialization::Size(InOutOffset, WeightScales)
2367 Вызывает Serialization::Size(InOutOffset, Biases)
2368 Вызывает Serialization::Size(InOutOffset, Weights)
```

<a id="sym-277226"></a>

## UE::NNE::RuntimeBasic::Private::FCompressedLinearLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2371 · function

```
void UE::NNE::RuntimeBasic::Private::FCompressedLinearLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 2371–2379

```
2373 Вызывает Serialization::Load(InOutOffset, InputSize, Data)
2374 Вызывает Serialization::Load(InOutOffset, OutputSize, Data)
2375 Вызывает Serialization::Load(InOutOffset, WeightOffsets, Data, InputSize)
2376 Вызывает Serialization::Load(InOutOffset, WeightScales, Data, InputSize)
2377 Вызывает Serialization::Load(InOutOffset, Biases, Data, OutputSize)
2378 Вызывает Serialization::Load(InOutOffset, Weights, Data, InputSize * OutputSize)
```

<a id="sym-277227"></a>

## UE::NNE::RuntimeBasic::Private::FCompressedLinearLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2381 · function

```
void UE::NNE::RuntimeBasic::Private::FCompressedLinearLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 2381–2389

```
2383 Вызывает Serialization::Save(InOutOffset, InputSize, Data)
2384 Вызывает Serialization::Save(InOutOffset, OutputSize, Data)
2385 Вызывает Serialization::Save(InOutOffset, WeightOffsets, Data)
2386 Вызывает Serialization::Save(InOutOffset, WeightScales, Data)
2387 Вызывает Serialization::Save(InOutOffset, Biases, Data)
2388 Вызывает Serialization::Save(InOutOffset, Weights, Data)
```

<a id="sym-277228"></a>

## UE::NNE::RuntimeBasic::Private::FCompressedLinearLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2391 · function

```
void UE::NNE::RuntimeBasic::Private::FCompressedLinearLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 2391–2421

```
2401 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FCompressedLinearLayer::Evaluate)
2402 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
2403 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
2404 Вызывает check(Instance == nullptr)
2405 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
2407 Вызывает OperatorCompressedLinear( OutputBuffer, InputBuffer, Weights.GetData(), WeightOffsets.GetData(), WeightScales.GetData(), Biases.GetData(), BatchSize, OutputSize, InputSize, OutputBufferStride, InputBufferStride)
2420 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277229"></a>

## UE::NNE::RuntimeBasic::Private::FMultiLinearLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2435 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FMultiLinearLayer::GetLayerType() const
```

AST · строки 2435–2435

```
2435 Возвращает ELayerType::MultiLinear
```

<a id="sym-277230"></a>

## UE::NNE::RuntimeBasic::Private::FMultiLinearLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2436 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FMultiLinearLayer::GetInputSize() const
```

AST · строки 2436–2436

```
2436 Возвращает BlockNum * InputSize
```

<a id="sym-277231"></a>

## UE::NNE::RuntimeBasic::Private::FMultiLinearLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2437 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FMultiLinearLayer::GetOutputSize() const
```

AST · строки 2437–2437

```
2437 Возвращает BlockNum * OutputSize
```

<a id="sym-277232"></a>

## UE::NNE::RuntimeBasic::Private::FMultiLinearLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2439 · function

```
void UE::NNE::RuntimeBasic::Private::FMultiLinearLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 2439–2446

```
2441 Вызывает Serialization::Size(InOutOffset, BlockNum)
2442 Вызывает Serialization::Size(InOutOffset, InputSize)
2443 Вызывает Serialization::Size(InOutOffset, OutputSize)
2444 Вызывает Serialization::Size(InOutOffset, Biases)
2445 Вызывает Serialization::Size(InOutOffset, Weights)
```

<a id="sym-277233"></a>

## UE::NNE::RuntimeBasic::Private::FMultiLinearLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2448 · function

```
void UE::NNE::RuntimeBasic::Private::FMultiLinearLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 2448–2455

```
2450 Вызывает Serialization::Load(InOutOffset, BlockNum, Data)
2451 Вызывает Serialization::Load(InOutOffset, InputSize, Data)
2452 Вызывает Serialization::Load(InOutOffset, OutputSize, Data)
2453 Вызывает Serialization::Load(InOutOffset, Biases, Data, BlockNum * OutputSize)
2454 Вызывает Serialization::Load(InOutOffset, Weights, Data, BlockNum * InputSize * OutputSize)
```

<a id="sym-277234"></a>

## UE::NNE::RuntimeBasic::Private::FMultiLinearLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2457 · function

```
void UE::NNE::RuntimeBasic::Private::FMultiLinearLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 2457–2464

```
2459 Вызывает Serialization::Save(InOutOffset, BlockNum, Data)
2460 Вызывает Serialization::Save(InOutOffset, InputSize, Data)
2461 Вызывает Serialization::Save(InOutOffset, OutputSize, Data)
2462 Вызывает Serialization::Save(InOutOffset, Biases, Data)
2463 Вызывает Serialization::Save(InOutOffset, Weights, Data)
```

<a id="sym-277235"></a>

## UE::NNE::RuntimeBasic::Private::FMultiLinearLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2466 · function

```
void UE::NNE::RuntimeBasic::Private::FMultiLinearLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 2466–2495

```
2476 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FMultiLinearLayer::Evaluate)
2477 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
2478 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
2479 Вызывает check(Instance == nullptr)
2480 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
2482 Вызывает OperatorMultiLinear( OutputBuffer, InputBuffer, Weights.GetData(), Biases.GetData(), BatchSize, BlockNum, OutputSize, InputSize, OutputBufferStride, InputBufferStride)
2494 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277236"></a>

## UE::NNE::RuntimeBasic::Private::FReLULayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2508 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FReLULayer::GetLayerType() const
```

AST · строки 2508–2508

```
2508 Возвращает ELayerType::ReLU
```

<a id="sym-277237"></a>

## UE::NNE::RuntimeBasic::Private::FReLULayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2509 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FReLULayer::GetInputSize() const
```

AST · строки 2509–2509

```
2509 Возвращает InputOutputSize
```

<a id="sym-277238"></a>

## UE::NNE::RuntimeBasic::Private::FReLULayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2510 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FReLULayer::GetOutputSize() const
```

AST · строки 2510–2510

```
2510 Возвращает InputOutputSize
```

<a id="sym-277239"></a>

## UE::NNE::RuntimeBasic::Private::FReLULayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2512 · function

```
void UE::NNE::RuntimeBasic::Private::FReLULayer::SerializationSize(uint64 & InOutOffset) const
```

Передаёт управление Serialization::Size с аргументами InOutOffset, InputOutputSize. Сам вызов записан как отдельная инструкция.

AST · строки 2512–2515

```
2514 Вызывает Serialization::Size(InOutOffset, InputOutputSize)
```

<a id="sym-277240"></a>

## UE::NNE::RuntimeBasic::Private::FReLULayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2517 · function

```
void UE::NNE::RuntimeBasic::Private::FReLULayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

Передаёт управление Serialization::Load с аргументами InOutOffset, InputOutputSize, Data. Сам вызов записан как отдельная инструкция.

AST · строки 2517–2520

```
2519 Вызывает Serialization::Load(InOutOffset, InputOutputSize, Data)
```

<a id="sym-277241"></a>

## UE::NNE::RuntimeBasic::Private::FReLULayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2522 · function

```
void UE::NNE::RuntimeBasic::Private::FReLULayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

Передаёт управление Serialization::Save с аргументами InOutOffset, InputOutputSize, Data. Сам вызов записан как отдельная инструкция.

AST · строки 2522–2525

```
2524 Вызывает Serialization::Save(InOutOffset, InputOutputSize, Data)
```

<a id="sym-277242"></a>

## UE::NNE::RuntimeBasic::Private::FReLULayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2527 · function

```
void UE::NNE::RuntimeBasic::Private::FReLULayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 2527–2552

```
2537 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FReLULayer::Evaluate)
2538 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
2539 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
2540 Вызывает check(Instance == nullptr)
2541 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
2543 Вызывает OperatorReLU( OutputBuffer, InputBuffer, BatchSize, InputOutputSize, OutputBufferStride, InputBufferStride)
2551 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277243"></a>

## UE::NNE::RuntimeBasic::Private::FELULayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2561 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FELULayer::GetLayerType() const
```

AST · строки 2561–2561

```
2561 Возвращает ELayerType::ELU
```

<a id="sym-277244"></a>

## UE::NNE::RuntimeBasic::Private::FELULayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2562 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FELULayer::GetInputSize() const
```

AST · строки 2562–2562

```
2562 Возвращает InputOutputSize
```

<a id="sym-277245"></a>

## UE::NNE::RuntimeBasic::Private::FELULayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2563 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FELULayer::GetOutputSize() const
```

AST · строки 2563–2563

```
2563 Возвращает InputOutputSize
```

<a id="sym-277246"></a>

## UE::NNE::RuntimeBasic::Private::FELULayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2565 · function

```
void UE::NNE::RuntimeBasic::Private::FELULayer::SerializationSize(uint64 & InOutOffset) const
```

Передаёт управление Serialization::Size с аргументами InOutOffset, InputOutputSize. Сам вызов записан как отдельная инструкция.

AST · строки 2565–2568

```
2567 Вызывает Serialization::Size(InOutOffset, InputOutputSize)
```

<a id="sym-277247"></a>

## UE::NNE::RuntimeBasic::Private::FELULayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2570 · function

```
void UE::NNE::RuntimeBasic::Private::FELULayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

Передаёт управление Serialization::Load с аргументами InOutOffset, InputOutputSize, Data. Сам вызов записан как отдельная инструкция.

AST · строки 2570–2573

```
2572 Вызывает Serialization::Load(InOutOffset, InputOutputSize, Data)
```

<a id="sym-277248"></a>

## UE::NNE::RuntimeBasic::Private::FELULayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2575 · function

```
void UE::NNE::RuntimeBasic::Private::FELULayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

Передаёт управление Serialization::Save с аргументами InOutOffset, InputOutputSize, Data. Сам вызов записан как отдельная инструкция.

AST · строки 2575–2578

```
2577 Вызывает Serialization::Save(InOutOffset, InputOutputSize, Data)
```

<a id="sym-277249"></a>

## UE::NNE::RuntimeBasic::Private::FELULayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2580 · function

```
void UE::NNE::RuntimeBasic::Private::FELULayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 2580–2605

```
2590 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FELULayer::Evaluate)
2591 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
2592 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
2593 Вызывает check(Instance == nullptr)
2594 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
2596 Вызывает OperatorELU( OutputBuffer, InputBuffer, BatchSize, InputOutputSize, OutputBufferStride, InputBufferStride)
2604 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277250"></a>

## UE::NNE::RuntimeBasic::Private::FGELULayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2614 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FGELULayer::GetLayerType() const
```

AST · строки 2614–2614

```
2614 Возвращает ELayerType::GELU
```

<a id="sym-277251"></a>

## UE::NNE::RuntimeBasic::Private::FGELULayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2615 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FGELULayer::GetInputSize() const
```

AST · строки 2615–2615

```
2615 Возвращает InputOutputSize
```

<a id="sym-277252"></a>

## UE::NNE::RuntimeBasic::Private::FGELULayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2616 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FGELULayer::GetOutputSize() const
```

AST · строки 2616–2616

```
2616 Возвращает InputOutputSize
```

<a id="sym-277253"></a>

## UE::NNE::RuntimeBasic::Private::FGELULayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2618 · function

```
void UE::NNE::RuntimeBasic::Private::FGELULayer::SerializationSize(uint64 & InOutOffset) const
```

Передаёт управление Serialization::Size с аргументами InOutOffset, InputOutputSize. Сам вызов записан как отдельная инструкция.

AST · строки 2618–2621

```
2620 Вызывает Serialization::Size(InOutOffset, InputOutputSize)
```

<a id="sym-277254"></a>

## UE::NNE::RuntimeBasic::Private::FGELULayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2623 · function

```
void UE::NNE::RuntimeBasic::Private::FGELULayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

Передаёт управление Serialization::Load с аргументами InOutOffset, InputOutputSize, Data. Сам вызов записан как отдельная инструкция.

AST · строки 2623–2626

```
2625 Вызывает Serialization::Load(InOutOffset, InputOutputSize, Data)
```

<a id="sym-277255"></a>

## UE::NNE::RuntimeBasic::Private::FGELULayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2628 · function

```
void UE::NNE::RuntimeBasic::Private::FGELULayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

Передаёт управление Serialization::Save с аргументами InOutOffset, InputOutputSize, Data. Сам вызов записан как отдельная инструкция.

AST · строки 2628–2631

```
2630 Вызывает Serialization::Save(InOutOffset, InputOutputSize, Data)
```

<a id="sym-277256"></a>

## UE::NNE::RuntimeBasic::Private::FGELULayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2633 · function

```
void UE::NNE::RuntimeBasic::Private::FGELULayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 2633–2658

```
2643 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FGELULayer::Evaluate)
2644 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
2645 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
2646 Вызывает check(Instance == nullptr)
2647 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
2649 Вызывает OperatorGELU( OutputBuffer, InputBuffer, BatchSize, InputOutputSize, OutputBufferStride, InputBufferStride)
2657 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277257"></a>

## UE::NNE::RuntimeBasic::Private::FTanHLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2667 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FTanHLayer::GetLayerType() const
```

AST · строки 2667–2667

```
2667 Возвращает ELayerType::TanH
```

<a id="sym-277258"></a>

## UE::NNE::RuntimeBasic::Private::FTanHLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2668 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FTanHLayer::GetInputSize() const
```

AST · строки 2668–2668

```
2668 Возвращает InputOutputSize
```

<a id="sym-277259"></a>

## UE::NNE::RuntimeBasic::Private::FTanHLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2669 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FTanHLayer::GetOutputSize() const
```

AST · строки 2669–2669

```
2669 Возвращает InputOutputSize
```

<a id="sym-277260"></a>

## UE::NNE::RuntimeBasic::Private::FTanHLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2671 · function

```
void UE::NNE::RuntimeBasic::Private::FTanHLayer::SerializationSize(uint64 & InOutOffset) const
```

Передаёт управление Serialization::Size с аргументами InOutOffset, InputOutputSize. Сам вызов записан как отдельная инструкция.

AST · строки 2671–2674

```
2673 Вызывает Serialization::Size(InOutOffset, InputOutputSize)
```

<a id="sym-277261"></a>

## UE::NNE::RuntimeBasic::Private::FTanHLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2676 · function

```
void UE::NNE::RuntimeBasic::Private::FTanHLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

Передаёт управление Serialization::Load с аргументами InOutOffset, InputOutputSize, Data. Сам вызов записан как отдельная инструкция.

AST · строки 2676–2679

```
2678 Вызывает Serialization::Load(InOutOffset, InputOutputSize, Data)
```

<a id="sym-277262"></a>

## UE::NNE::RuntimeBasic::Private::FTanHLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2681 · function

```
void UE::NNE::RuntimeBasic::Private::FTanHLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

Передаёт управление Serialization::Save с аргументами InOutOffset, InputOutputSize, Data. Сам вызов записан как отдельная инструкция.

AST · строки 2681–2684

```
2683 Вызывает Serialization::Save(InOutOffset, InputOutputSize, Data)
```

<a id="sym-277263"></a>

## UE::NNE::RuntimeBasic::Private::FTanHLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2686 · function

```
void UE::NNE::RuntimeBasic::Private::FTanHLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 2686–2711

```
2696 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FTanHLayer::Evaluate)
2697 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
2698 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
2699 Вызывает check(Instance == nullptr)
2700 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
2702 Вызывает OperatorTanH( OutputBuffer, InputBuffer, BatchSize, InputOutputSize, OutputBufferStride, InputBufferStride)
2710 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277264"></a>

## UE::NNE::RuntimeBasic::Private::FPReLULayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2720 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FPReLULayer::GetLayerType() const
```

AST · строки 2720–2720

```
2720 Возвращает ELayerType::PReLU
```

<a id="sym-277265"></a>

## UE::NNE::RuntimeBasic::Private::FPReLULayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2721 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FPReLULayer::GetInputSize() const
```

AST · строки 2721–2721

```
2721 Возвращает InputOutputSize
```

<a id="sym-277266"></a>

## UE::NNE::RuntimeBasic::Private::FPReLULayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2722 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FPReLULayer::GetOutputSize() const
```

AST · строки 2722–2722

```
2722 Возвращает InputOutputSize
```

<a id="sym-277267"></a>

## UE::NNE::RuntimeBasic::Private::FPReLULayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2724 · function

```
void UE::NNE::RuntimeBasic::Private::FPReLULayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 2724–2728

```
2726 Вызывает Serialization::Size(InOutOffset, InputOutputSize)
2727 Вызывает Serialization::Size(InOutOffset, Alpha)
```

<a id="sym-277268"></a>

## UE::NNE::RuntimeBasic::Private::FPReLULayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2730 · function

```
void UE::NNE::RuntimeBasic::Private::FPReLULayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 2730–2734

```
2732 Вызывает Serialization::Load(InOutOffset, InputOutputSize, Data)
2733 Вызывает Serialization::Load(InOutOffset, Alpha, Data, InputOutputSize)
```

<a id="sym-277269"></a>

## UE::NNE::RuntimeBasic::Private::FPReLULayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2736 · function

```
void UE::NNE::RuntimeBasic::Private::FPReLULayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 2736–2740

```
2738 Вызывает Serialization::Save(InOutOffset, InputOutputSize, Data)
2739 Вызывает Serialization::Save(InOutOffset, Alpha, Data)
```

<a id="sym-277270"></a>

## UE::NNE::RuntimeBasic::Private::FPReLULayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2742 · function

```
void UE::NNE::RuntimeBasic::Private::FPReLULayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 2742–2768

```
2752 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FPReLuLayer::Evaluate)
2753 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
2754 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
2755 Вызывает check(Instance == nullptr)
2756 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
2758 Вызывает OperatorPReLU( OutputBuffer, InputBuffer, Alpha.GetData(), BatchSize, InputOutputSize, OutputBufferStride, InputBufferStride)
2767 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277271"></a>

## UE::NNE::RuntimeBasic::Private::FMemoryCellInstance::FMemoryCellInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2780 · prototype

```
UE::NNE::RuntimeBasic::Private::FMemoryCellInstance::FMemoryCellInstance(const FMemoryCellLayer & InMemoryCellLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277282)

<a id="sym-277272"></a>

## UE::NNE::RuntimeBasic::Private::FMemoryCellInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2782 · prototype

```
void UE::NNE::RuntimeBasic::Private::FMemoryCellInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277283)

<a id="sym-277273"></a>

## UE::NNE::RuntimeBasic::Private::FMemoryCellInstance::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2783 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FMemoryCellInstance::GetLayerType() const
```

AST · строки 2783–2783

```
2783 Возвращает ELayerType::MemoryCell
```

<a id="sym-277274"></a>

## UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::MakeInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2800 · function

```
TSharedPtr<ILayerInstance> UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::MakeInstance() const
```

AST · строки 2800–2800

```
2800 Возвращает MakeShared<FMemoryCellInstance>(*this)
```

<a id="sym-277275"></a>

## UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2801 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::GetLayerType() const
```

AST · строки 2801–2801

```
2801 Возвращает ELayerType::MemoryCell
```

<a id="sym-277276"></a>

## UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2802 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::GetInputSize() const
```

AST · строки 2802–2802

```
2802 Возвращает InputSize + MemorySize
```

<a id="sym-277277"></a>

## UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2803 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::GetOutputSize() const
```

AST · строки 2803–2803

```
2803 Возвращает OutputSize + MemorySize
```

<a id="sym-277278"></a>

## UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2805 · function

```
void UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 2805–2815

```
2807 Вызывает Serialization::Size(InOutOffset, InputSize)
2808 Вызывает Serialization::Size(InOutOffset, OutputSize)
2809 Вызывает Serialization::Size(InOutOffset, MemorySize)
2810 Вызывает Serialization::Size(InOutOffset, RememberLayer)
2811 Вызывает Serialization::Size(InOutOffset, PassthroughLayer)
2812 Вызывает Serialization::Size(InOutOffset, MemoryUpdateLayer)
2813 Вызывает Serialization::Size(InOutOffset, OutputInputUpdateLayer)
2814 Вызывает Serialization::Size(InOutOffset, OutputMemoryUpdateLayer)
```

<a id="sym-277279"></a>

## UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2817 · function

```
void UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 2817–2827

```
2819 Вызывает Serialization::Load(InOutOffset, InputSize, Data)
2820 Вызывает Serialization::Load(InOutOffset, OutputSize, Data)
2821 Вызывает Serialization::Load(InOutOffset, MemorySize, Data)
2822 Вызывает Serialization::Load(InOutOffset, RememberLayer, Data)
2823 Вызывает Serialization::Load(InOutOffset, PassthroughLayer, Data)
2824 Вызывает Serialization::Load(InOutOffset, MemoryUpdateLayer, Data)
2825 Вызывает Serialization::Load(InOutOffset, OutputInputUpdateLayer, Data)
2826 Вызывает Serialization::Load(InOutOffset, OutputMemoryUpdateLayer, Data)
```

<a id="sym-277280"></a>

## UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2829 · function

```
void UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 2829–2839

```
2831 Вызывает Serialization::Save(InOutOffset, InputSize, Data)
2832 Вызывает Serialization::Save(InOutOffset, OutputSize, Data)
2833 Вызывает Serialization::Save(InOutOffset, MemorySize, Data)
2834 Вызывает Serialization::Save(InOutOffset, RememberLayer, Data)
2835 Вызывает Serialization::Save(InOutOffset, PassthroughLayer, Data)
2836 Вызывает Serialization::Save(InOutOffset, MemoryUpdateLayer, Data)
2837 Вызывает Serialization::Save(InOutOffset, OutputInputUpdateLayer, Data)
2838 Вызывает Serialization::Save(InOutOffset, OutputMemoryUpdateLayer, Data)
```

<a id="sym-277281"></a>

## UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2841 · function

```
void UE::NNE::RuntimeBasic::Private::FMemoryCellLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 2841–2949

```
2851 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FMemoryCellLayer::Evaluate)
2852 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
2853 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
2854 Вызывает check(Instance && Instance->GetLayerType() == GetLayerType())
2856 Объявляет — FMemoryCellInstance* MemoryCellInstance = StaticCast<FMemoryCellInstance*>(Instance);
2858 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
2862 Вызывает RememberLayer->Evaluate( MemoryCellInstance->RememberInstance.Get(), MemoryCellInstance->RememberGateBuffer.GetData(), InputBuffer, BatchSize, MemorySize, InputSize + MemorySize, MemorySize, InputBufferStride)
2874 Вызывает PassthroughLayer->Evaluate( MemoryCellInstance->PassthroughInstance.Get(), MemoryCellInstance->PassthroughGateBuffer.GetData(), InputBuffer, BatchSize, OutputSize, InputSize + MemorySize, OutputSize, InputBufferStride)
2886 Вызывает MemoryUpdateLayer->Evaluate( MemoryCellInstance->MemoryUpdateInstance.Get(), MemoryCellInstance->MemoryUpdateBuffer.GetData(), InputBuffer, BatchSize, MemorySize, InputSize + MemorySize, MemorySize, InputBufferStride)
2898 Вызывает OperatorMemoryCellUpdateMemory( OutputBuffer + OutputSize, MemoryCellInstance->RememberGateBuffer.GetData(), InputBuffer + InputSize, MemoryCellInstance->MemoryUpdateBuffer.GetData(), BatchSize, MemorySize, OutputBufferStride, MemorySize, InputBufferStride, MemorySize)
2912 Вызывает OutputInputUpdateLayer->Evaluate( MemoryCellInstance->OutputInputUpdateInstance.Get(), MemoryCellInstance->OutputInputUpdateBuffer.GetData(), InputBuffer, BatchSize, OutputSize, InputSize + MemorySize, OutputSize, InputBufferStride)
2924 Вызывает OutputMemoryUpdateLayer->Evaluate( MemoryCellInstance->OutputMemoryUpdateInstance.Get(), MemoryCellInstance->OutputMemoryUpdateBuffer.GetData(), OutputBuffer + OutputSize, BatchSize, OutputSize, MemorySize, OutputSize, OutputBufferStride)
2936 Вызывает OperatorMemoryCellUpdateOutput( OutputBuffer, MemoryCellInstance->PassthroughGateBuffer.GetData(), MemoryCellInstance->OutputMemoryUpdateBuffer.GetData(), MemoryCellInstance->OutputInputUpdateBuffer.GetData(), BatchSize, OutputSize, OutputBufferStride, OutputSize, OutputSize, OutputSize)
2948 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277282"></a>

## UE::NNE::RuntimeBasic::Private::FMemoryCellInstance::FMemoryCellInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2961 · function

```
UE::NNE::RuntimeBasic::Private::FMemoryCellInstance::FMemoryCellInstance(const FMemoryCellLayer & InMemoryCellLayer)
```

AST · строки 2961–2969

```
2962 Инициализирует — : MemoryCellLayer(InMemoryCellLayer)
2964 Записывает в RememberInstance значение MemoryCellLayer.RememberLayer->MakeInstance()
2965 Записывает в PassthroughInstance значение MemoryCellLayer.PassthroughLayer->MakeInstance()
2966 Записывает в MemoryUpdateInstance значение MemoryCellLayer.MemoryUpdateLayer->MakeInstance()
2967 Записывает в OutputInputUpdateInstance значение MemoryCellLayer.OutputInputUpdateLayer->MakeInstance()
2968 Записывает в OutputMemoryUpdateInstance значение MemoryCellLayer.OutputMemoryUpdateLayer->MakeInstance()
```

<a id="sym-277283"></a>

## UE::NNE::RuntimeBasic::Private::FMemoryCellInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2971 · function

```
void UE::NNE::RuntimeBasic::Private::FMemoryCellInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

AST · строки 2971–2986

```
2973 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FMemoryCellInstance::SetMaxBatchSize)
2975 Если (RememberInstance)
2975   Вызывает RememberInstance->SetMaxBatchSize(MaxBatchSize)
2976 Если (PassthroughInstance)
2976   Вызывает PassthroughInstance->SetMaxBatchSize(MaxBatchSize)
2977 Если (MemoryUpdateInstance)
2977   Вызывает MemoryUpdateInstance->SetMaxBatchSize(MaxBatchSize)
2978 Если (OutputInputUpdateInstance)
2978   Вызывает OutputInputUpdateInstance->SetMaxBatchSize(MaxBatchSize)
2979 Если (OutputMemoryUpdateInstance)
2979   Вызывает OutputMemoryUpdateInstance->SetMaxBatchSize(MaxBatchSize)
2981 Вызывает RememberGateBuffer.SetNumUninitialized(MaxBatchSize * MemoryCellLayer.MemorySize, EAllowShrinking::No)
2982 Вызывает PassthroughGateBuffer.SetNumUninitialized(MaxBatchSize * MemoryCellLayer.OutputSize, EAllowShrinking::No)
2983 Вызывает MemoryUpdateBuffer.SetNumUninitialized(MaxBatchSize * MemoryCellLayer.MemorySize, EAllowShrinking::No)
2984 Вызывает OutputInputUpdateBuffer.SetNumUninitialized(MaxBatchSize * MemoryCellLayer.OutputSize, EAllowShrinking::No)
2985 Вызывает OutputMemoryUpdateBuffer.SetNumUninitialized(MaxBatchSize * MemoryCellLayer.OutputSize, EAllowShrinking::No)
```

<a id="sym-277284"></a>

## UE::NNE::RuntimeBasic::Private::FCopyLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2992 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FCopyLayer::GetLayerType() const
```

AST · строки 2992–2992

```
2992 Возвращает ELayerType::Copy
```

<a id="sym-277285"></a>

## UE::NNE::RuntimeBasic::Private::FCopyLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2993 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FCopyLayer::GetInputSize() const
```

AST · строки 2993–2993

```
2993 Возвращает InputOutputSize
```

<a id="sym-277286"></a>

## UE::NNE::RuntimeBasic::Private::FCopyLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2994 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FCopyLayer::GetOutputSize() const
```

AST · строки 2994–2994

```
2994 Возвращает InputOutputSize
```

<a id="sym-277287"></a>

## UE::NNE::RuntimeBasic::Private::FCopyLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 2996 · function

```
void UE::NNE::RuntimeBasic::Private::FCopyLayer::SerializationSize(uint64 & InOutOffset) const
```

Передаёт управление Serialization::Size с аргументами InOutOffset, InputOutputSize. Сам вызов записан как отдельная инструкция.

AST · строки 2996–2999

```
2998 Вызывает Serialization::Size(InOutOffset, InputOutputSize)
```

<a id="sym-277288"></a>

## UE::NNE::RuntimeBasic::Private::FCopyLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3001 · function

```
void UE::NNE::RuntimeBasic::Private::FCopyLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

Передаёт управление Serialization::Load с аргументами InOutOffset, InputOutputSize, Data. Сам вызов записан как отдельная инструкция.

AST · строки 3001–3004

```
3003 Вызывает Serialization::Load(InOutOffset, InputOutputSize, Data)
```

<a id="sym-277289"></a>

## UE::NNE::RuntimeBasic::Private::FCopyLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3006 · function

```
void UE::NNE::RuntimeBasic::Private::FCopyLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

Передаёт управление Serialization::Save с аргументами InOutOffset, InputOutputSize, Data. Сам вызов записан как отдельная инструкция.

AST · строки 3006–3009

```
3008 Вызывает Serialization::Save(InOutOffset, InputOutputSize, Data)
```

<a id="sym-277290"></a>

## UE::NNE::RuntimeBasic::Private::FCopyLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3011 · function

```
void UE::NNE::RuntimeBasic::Private::FCopyLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 3011–3036

```
3021 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FCopyLayer::Evaluate)
3022 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
3023 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
3024 Вызывает check(Instance == nullptr)
3025 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
3027 Вызывает OperatorCopy( OutputBuffer, InputBuffer, BatchSize, InputOutputSize, OutputBufferStride, InputBufferStride)
3035 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277291"></a>

## UE::NNE::RuntimeBasic::Private::FConcatLayerInstance::FConcatLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3047 · prototype

```
UE::NNE::RuntimeBasic::Private::FConcatLayerInstance::FConcatLayerInstance(const FConcatLayer & InConcatLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277303)

<a id="sym-277292"></a>

## UE::NNE::RuntimeBasic::Private::FConcatLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3049 · prototype

```
void UE::NNE::RuntimeBasic::Private::FConcatLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277304)

<a id="sym-277293"></a>

## UE::NNE::RuntimeBasic::Private::FConcatLayerInstance::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3050 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FConcatLayerInstance::GetLayerType() const
```

AST · строки 3050–3050

```
3050 Возвращает ELayerType::Concat
```

<a id="sym-277294"></a>

## UE::NNE::RuntimeBasic::Private::FConcatLayer::MakeInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3058 · function

```
TSharedPtr<ILayerInstance> UE::NNE::RuntimeBasic::Private::FConcatLayer::MakeInstance() const
```

AST · строки 3058–3058

```
3058 Возвращает MakeShared<FConcatLayerInstance>(*this)
```

<a id="sym-277295"></a>

## UE::NNE::RuntimeBasic::Private::FConcatLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3059 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FConcatLayer::GetLayerType() const
```

AST · строки 3059–3059

```
3059 Возвращает ELayerType::Concat
```

<a id="sym-277296"></a>

## UE::NNE::RuntimeBasic::Private::FConcatLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3060 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FConcatLayer::GetInputSize() const
```

AST · строки 3060–3060

```
3060 Возвращает TotalInputSize
```

<a id="sym-277297"></a>

## UE::NNE::RuntimeBasic::Private::FConcatLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3061 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FConcatLayer::GetOutputSize() const
```

AST · строки 3061–3061

```
3061 Возвращает TotalOutputSize
```

<a id="sym-277298"></a>

## UE::NNE::RuntimeBasic::Private::FConcatLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3063 · function

```
void UE::NNE::RuntimeBasic::Private::FConcatLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 3063–3069

```
3065 Вызывает Serialization::Size(InOutOffset, (uint32)Layers.Num())
3066 Вызывает Serialization::Size(InOutOffset, InputSizes)
3067 Вызывает Serialization::Size(InOutOffset, OutputSizes)
3068 Вызывает Serialization::Size(InOutOffset, Layers)
```

<a id="sym-277299"></a>

## UE::NNE::RuntimeBasic::Private::FConcatLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3071 · function

```
void UE::NNE::RuntimeBasic::Private::FConcatLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 3071–3080

```
3073 Объявляет — uint32 LayerNum = 0;
3074 Вызывает Serialization::Load(InOutOffset, LayerNum, Data)
3075 Вызывает Serialization::Load(InOutOffset, InputSizes, Data, LayerNum)
3076 Вызывает Serialization::Load(InOutOffset, OutputSizes, Data, LayerNum)
3077 Вызывает Layers.Init(nullptr, LayerNum)
3078 Вызывает Serialization::Load(InOutOffset, Layers, Data)
3079 Вызывает PostLoad()
```

<a id="sym-277300"></a>

## UE::NNE::RuntimeBasic::Private::FConcatLayer::PostLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3082 · function

```
void UE::NNE::RuntimeBasic::Private::FConcatLayer::PostLoad()
```

AST · строки 3082–3097

```
3084 Объявляет — const uint32 LayerNum = Layers.Num();
3085 Вызывает InputOffsets.SetNumUninitialized(LayerNum)
3086 Вызывает OutputOffsets.SetNumUninitialized(LayerNum)
3088 Записывает в TotalInputSize значение 0
3089 Записывает в TotalOutputSize значение 0
3090 Цикл — for (uint32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
3092   Записывает в InputOffsets[LayerIdx] значение TotalInputSize
3093   Записывает в OutputOffsets[LayerIdx] значение TotalOutputSize
3094   Обновляет TotalInputSize операцией += с InputSizes[LayerIdx]
3095   Обновляет TotalOutputSize операцией += с OutputSizes[LayerIdx]
```

<a id="sym-277301"></a>

## UE::NNE::RuntimeBasic::Private::FConcatLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3099 · function

```
void UE::NNE::RuntimeBasic::Private::FConcatLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 3099–3105

```
3101 Вызывает Serialization::Save(InOutOffset, (uint32)Layers.Num(), Data)
3102 Вызывает Serialization::Save(InOutOffset, InputSizes, Data)
3103 Вызывает Serialization::Save(InOutOffset, OutputSizes, Data)
3104 Вызывает Serialization::Save(InOutOffset, Layers, Data)
```

<a id="sym-277302"></a>

## UE::NNE::RuntimeBasic::Private::FConcatLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3107 · function

```
void UE::NNE::RuntimeBasic::Private::FConcatLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 3107–3145

```
3117 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FConcatLayer::Evaluate)
3118 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
3119 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
3120 Вызывает check(Instance && Instance->GetLayerType() == GetLayerType())
3122 Объявляет — FConcatLayerInstance* ConcatInstance = StaticCast<FConcatLayerInstance*>(Instance);
3124 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
3126 Объявляет — const int32 LayerNum = Layers.Num();
3128 Цикл — for (int32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
3130   Вызывает check(InputOffsets[LayerIdx] + InputSizes[LayerIdx] <= InputBufferSize)
3131   Вызывает check(OutputOffsets[LayerIdx] + OutputSizes[LayerIdx] <= OutputBufferSize)
3133   Вызывает Layers[LayerIdx]->Evaluate( ConcatInstance->Instances[LayerIdx].Get(), OutputBuffer + OutputOffsets[LayerIdx], InputBuffer + InputOffsets[LayerIdx], BatchSize, OutputSizes[LayerIdx], InputSizes[LayerIdx], OutputBufferStride, InputBufferStride)
3144 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277303"></a>

## UE::NNE::RuntimeBasic::Private::FConcatLayerInstance::FConcatLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3157 · function

```
UE::NNE::RuntimeBasic::Private::FConcatLayerInstance::FConcatLayerInstance(const FConcatLayer & InConcatLayer)
```

AST · строки 3157–3167

```
3158 Инициализирует — : ConcatLayer(InConcatLayer)
3160 Объявляет — const uint32 LayerNum = ConcatLayer.Layers.Num();
3161 Вызывает Instances.Init(nullptr, LayerNum)
3163 Цикл — for (uint32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
3165   Записывает в Instances[LayerIdx] значение ConcatLayer.Layers[LayerIdx]->MakeInstance()
```

<a id="sym-277304"></a>

## UE::NNE::RuntimeBasic::Private::FConcatLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3169 · function

```
void UE::NNE::RuntimeBasic::Private::FConcatLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

AST · строки 3169–3182

```
3171 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FConcatLayerInstance::SetMaxBatchSize)
3175 Перебор — for (const TSharedPtr<ILayerInstance>& Instance : Instances)
3177   Если (Instance)
3179     Вызывает Instance->SetMaxBatchSize(MaxBatchSize)
```

<a id="sym-277305"></a>

## UE::NNE::RuntimeBasic::Private::FArrayLayerInstance::FArrayLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3190 · prototype

```
UE::NNE::RuntimeBasic::Private::FArrayLayerInstance::FArrayLayerInstance(const FArrayLayer & InArrayLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277316)

<a id="sym-277306"></a>

## UE::NNE::RuntimeBasic::Private::FArrayLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3192 · prototype

```
void UE::NNE::RuntimeBasic::Private::FArrayLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277317)

<a id="sym-277307"></a>

## UE::NNE::RuntimeBasic::Private::FArrayLayerInstance::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3193 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FArrayLayerInstance::GetLayerType() const
```

AST · строки 3193–3193

```
3193 Возвращает ELayerType::Array
```

<a id="sym-277308"></a>

## UE::NNE::RuntimeBasic::Private::FArrayLayer::MakeInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3203 · function

```
TSharedPtr<ILayerInstance> UE::NNE::RuntimeBasic::Private::FArrayLayer::MakeInstance() const
```

AST · строки 3203–3203

```
3203 Возвращает MakeShared<FArrayLayerInstance>(*this)
```

<a id="sym-277309"></a>

## UE::NNE::RuntimeBasic::Private::FArrayLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3204 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FArrayLayer::GetLayerType() const
```

AST · строки 3204–3204

```
3204 Возвращает ELayerType::Array
```

<a id="sym-277310"></a>

## UE::NNE::RuntimeBasic::Private::FArrayLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3205 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FArrayLayer::GetInputSize() const
```

AST · строки 3205–3205

```
3205 Возвращает ElementNum * ElementInputSize
```

<a id="sym-277311"></a>

## UE::NNE::RuntimeBasic::Private::FArrayLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3206 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FArrayLayer::GetOutputSize() const
```

AST · строки 3206–3206

```
3206 Возвращает ElementNum * ElementOutputSize
```

<a id="sym-277312"></a>

## UE::NNE::RuntimeBasic::Private::FArrayLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3208 · function

```
void UE::NNE::RuntimeBasic::Private::FArrayLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 3208–3214

```
3210 Вызывает Serialization::Size(InOutOffset, ElementNum)
3211 Вызывает Serialization::Size(InOutOffset, ElementInputSize)
3212 Вызывает Serialization::Size(InOutOffset, ElementOutputSize)
3213 Вызывает Serialization::Size(InOutOffset, SubLayer)
```

<a id="sym-277313"></a>

## UE::NNE::RuntimeBasic::Private::FArrayLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3216 · function

```
void UE::NNE::RuntimeBasic::Private::FArrayLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 3216–3222

```
3218 Вызывает Serialization::Load(InOutOffset, ElementNum, Data)
3219 Вызывает Serialization::Load(InOutOffset, ElementInputSize, Data)
3220 Вызывает Serialization::Load(InOutOffset, ElementOutputSize, Data)
3221 Вызывает Serialization::Load(InOutOffset, SubLayer, Data)
```

<a id="sym-277314"></a>

## UE::NNE::RuntimeBasic::Private::FArrayLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3224 · function

```
void UE::NNE::RuntimeBasic::Private::FArrayLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 3224–3230

```
3226 Вызывает Serialization::Save(InOutOffset, ElementNum, Data)
3227 Вызывает Serialization::Save(InOutOffset, ElementInputSize, Data)
3228 Вызывает Serialization::Save(InOutOffset, ElementOutputSize, Data)
3229 Вызывает Serialization::Save(InOutOffset, SubLayer, Data)
```

<a id="sym-277315"></a>

## UE::NNE::RuntimeBasic::Private::FArrayLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3232 · function

```
void UE::NNE::RuntimeBasic::Private::FArrayLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 3232–3302

```
3242 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FArrayLayer::Evaluate)
3243 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
3244 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
3245 Вызывает check(Instance && Instance->GetLayerType() == GetLayerType())
3247 Объявляет — FArrayLayerInstance* ArrayInstance = StaticCast<FArrayLayerInstance*>(Instance);
3249 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
3253 Если (InputBufferStride == ElementNum * ElementInputSize && OutputBufferStride == ElementNum * ElementOutputSize)
3256   Вызывает SubLayer->Evaluate( ArrayInstance->Instance.Get(), OutputBuffer, InputBuffer, BatchSize * ElementNum, ElementOutputSize, ElementInputSize, ElementOutputSize, ElementInputSize)
3266   Завершает вызов без значения
3271 Вызывает OperatorCopy( ArrayInstance->ElementInputBuffer.GetData(), InputBuffer, BatchSize, ElementNum * ElementInputSize, ElementNum * ElementInputSize, InputBufferStride)
3281 Вызывает SubLayer->Evaluate( ArrayInstance->Instance.Get(), ArrayInstance->ElementOutputBuffer.GetData(), ArrayInstance->ElementInputBuffer.GetData(), BatchSize * ElementNum, ElementOutputSize, ElementInputSize, ElementOutputSize, ElementInputSize)
3293 Вызывает OperatorCopy( OutputBuffer, ArrayInstance->ElementOutputBuffer.GetData(), BatchSize, ElementNum * ElementOutputSize, OutputBufferStride, ElementNum * ElementOutputSize)
3301 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277316"></a>

## UE::NNE::RuntimeBasic::Private::FArrayLayerInstance::FArrayLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3310 · function

```
UE::NNE::RuntimeBasic::Private::FArrayLayerInstance::FArrayLayerInstance(const FArrayLayer & InArrayLayer)
```

AST · строки 3310–3313

```
3310 Инициализирует — : ArrayLayer(InArrayLayer)
3312 Записывает в Instance значение ArrayLayer.SubLayer->MakeInstance()
```

<a id="sym-277317"></a>

## UE::NNE::RuntimeBasic::Private::FArrayLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3315 · function

```
void UE::NNE::RuntimeBasic::Private::FArrayLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

AST · строки 3315–3327

```
3317 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FArrayLayerInstance::SetMaxBatchSize)
3319 Если (Instance)
3322   Вызывает Instance->SetMaxBatchSize(MaxBatchSize * ArrayLayer.ElementNum)
3325 Вызывает ElementInputBuffer.SetNumUninitialized(MaxBatchSize * ArrayLayer.ElementNum * ArrayLayer.ElementInputSize, EAllowShrinking::No)
3326 Вызывает ElementOutputBuffer.SetNumUninitialized(MaxBatchSize * ArrayLayer.ElementNum * ArrayLayer.ElementOutputSize, EAllowShrinking::No)
```

<a id="sym-277318"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateSetLayerInstance::FAggregateSetLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3335 · prototype

```
UE::NNE::RuntimeBasic::Private::FAggregateSetLayerInstance::FAggregateSetLayerInstance(const FAggregateSetLayer & InAggregateSetLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277329)

<a id="sym-277319"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateSetLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3337 · prototype

```
void UE::NNE::RuntimeBasic::Private::FAggregateSetLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277330)

<a id="sym-277320"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateSetLayerInstance::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3338 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FAggregateSetLayerInstance::GetLayerType() const
```

AST · строки 3338–3338

```
3338 Возвращает ELayerType::AggregateSet
```

<a id="sym-277321"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::MakeInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3362 · function

```
TSharedPtr<ILayerInstance> UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::MakeInstance() const
```

AST · строки 3362–3362

```
3362 Возвращает MakeShared<FAggregateSetLayerInstance>(*this)
```

<a id="sym-277322"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3363 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::GetLayerType() const
```

AST · строки 3363–3363

```
3363 Возвращает ELayerType::AggregateSet
```

<a id="sym-277323"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3364 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::GetInputSize() const
```

AST · строки 3364–3364

```
3364 Возвращает MaxElementNum * ElementInputSize + MaxElementNum
```

<a id="sym-277324"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3365 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::GetOutputSize() const
```

AST · строки 3365–3365

```
3365 Возвращает AttentionHeadNum * OutputEncodingSize + 1
```

<a id="sym-277325"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3367 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 3367–3379

```
3369 Вызывает Serialization::Size(InOutOffset, MaxElementNum)
3370 Вызывает Serialization::Size(InOutOffset, ElementInputSize)
3371 Вызывает Serialization::Size(InOutOffset, ElementOutputSize)
3372 Вызывает Serialization::Size(InOutOffset, OutputEncodingSize)
3373 Вызывает Serialization::Size(InOutOffset, AttentionEncodingSize)
3374 Вызывает Serialization::Size(InOutOffset, AttentionHeadNum)
3375 Вызывает Serialization::Size(InOutOffset, SubLayer)
3376 Вызывает Serialization::Size(InOutOffset, QueryLayer)
3377 Вызывает Serialization::Size(InOutOffset, KeyLayer)
3378 Вызывает Serialization::Size(InOutOffset, ValueLayer)
```

<a id="sym-277326"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3381 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 3381–3393

```
3383 Вызывает Serialization::Load(InOutOffset, MaxElementNum, Data)
3384 Вызывает Serialization::Load(InOutOffset, ElementInputSize, Data)
3385 Вызывает Serialization::Load(InOutOffset, ElementOutputSize, Data)
3386 Вызывает Serialization::Load(InOutOffset, OutputEncodingSize, Data)
3387 Вызывает Serialization::Load(InOutOffset, AttentionEncodingSize, Data)
3388 Вызывает Serialization::Load(InOutOffset, AttentionHeadNum, Data)
3389 Вызывает Serialization::Load(InOutOffset, SubLayer, Data)
3390 Вызывает Serialization::Load(InOutOffset, QueryLayer, Data)
3391 Вызывает Serialization::Load(InOutOffset, KeyLayer, Data)
3392 Вызывает Serialization::Load(InOutOffset, ValueLayer, Data)
```

<a id="sym-277327"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3395 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 3395–3407

```
3397 Вызывает Serialization::Save(InOutOffset, MaxElementNum, Data)
3398 Вызывает Serialization::Save(InOutOffset, ElementInputSize, Data)
3399 Вызывает Serialization::Save(InOutOffset, ElementOutputSize, Data)
3400 Вызывает Serialization::Save(InOutOffset, OutputEncodingSize, Data)
3401 Вызывает Serialization::Save(InOutOffset, AttentionEncodingSize, Data)
3402 Вызывает Serialization::Save(InOutOffset, AttentionHeadNum, Data)
3403 Вызывает Serialization::Save(InOutOffset, SubLayer, Data)
3404 Вызывает Serialization::Save(InOutOffset, QueryLayer, Data)
3405 Вызывает Serialization::Save(InOutOffset, KeyLayer, Data)
3406 Вызывает Serialization::Save(InOutOffset, ValueLayer, Data)
```

<a id="sym-277328"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3409 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateSetLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 3409–3538

```
3419 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FAggregateSetLayer::Evaluate)
3420 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
3421 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
3422 Вызывает check(Instance && Instance->GetLayerType() == GetLayerType())
3424 Объявляет — FAggregateSetLayerInstance* AggregateSetInstance = StaticCast<FAggregateSetLayerInstance*>(Instance);
3426 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
3430 Вызывает OperatorAggregateCountElementNum( AggregateSetInstance->TotalElementNum, AggregateSetInstance->ElementNums.GetData(), AggregateSetInstance->ElementOffsets.GetData(), InputBuffer + MaxElementNum * ElementInputSize, BatchSize, MaxElementNum, InputBufferStride)
3441 Вызывает OperatorAggregateGatherElements( AggregateSetInstance->InputElementBuffer.GetData(), InputBuffer, AggregateSetInstance->ElementNums.GetData(), AggregateSetInstance->ElementOffsets.GetData(), BatchSize, ElementInputSize, InputBufferStride)
3452 Вызывает SubLayer->Evaluate( AggregateSetInstance->SubLayerInstance.Get(), AggregateSetInstance->OutputElementBuffer.GetData(), AggregateSetInstance->InputElementBuffer.GetData(), AggregateSetInstance->TotalElementNum, ElementOutputSize, ElementInputSize, ElementOutputSize, ElementInputSize)
3464 Вызывает QueryLayer->Evaluate( AggregateSetInstance->QueryInstance.Get(), AggregateSetInstance->QueryBuffer.GetData(), AggregateSetInstance->OutputElementBuffer.GetData(), AggregateSetInstance->TotalElementNum, AttentionHeadNum * AttentionEncodingSize, ElementOutputSize, AttentionHeadNum * AttentionEncodingSize, ElementOutputSize)
3476 Вызывает KeyLayer->Evaluate( AggregateSetInstance->KeyInstance.Get(), AggregateSetInstance->KeyBuffer.GetData(), AggregateSetInstance->OutputElementBuffer.GetData(), AggregateSetInstance->TotalElementNum, AttentionHeadNum * AttentionEncodingSize, ElementOutputSize, AttentionHeadNum * AttentionEncodingSize, ElementOutputSize)
3488 Вызывает ValueLayer->Evaluate( AggregateSetInstance->ValueInstance.Get(), AggregateSetInstance->ValueBuffer.GetData(), AggregateSetInstance->OutputElementBuffer.GetData(), AggregateSetInstance->TotalElementNum, AttentionHeadNum * OutputEncodingSize, ElementOutputSize, AttentionHeadNum * OutputEncodingSize, ElementOutputSize)
3500 Вызывает OperatorAggregateDotProductAttention( AggregateSetInstance->AttentionBuffer.GetData(), AggregateSetInstance->QueryBuffer.GetData(), AggregateSetInstance->KeyBuffer.GetData(), AggregateSetInstance->TotalElementNum, AttentionEncodingSize, AttentionHeadNum)
3508 Вызывает OperatorAggregateSoftmaxPlusOneInplace( AggregateSetInstance->AttentionMaxsBuffer.GetData(), AggregateSetInstance->AttentionDenomsBuffer.GetData(), AggregateSetInstance->AttentionBuffer.GetData(), AggregateSetInstance->ElementNums.GetData(), AggregateSetInstance->ElementOffsets.GetData(), BatchSize, AttentionHeadNum)
3517 Вызывает OperatorAggregateAttentionSum( OutputBuffer, AggregateSetInstance->AttentionBuffer.GetData(), AggregateSetInstance->ValueBuffer.GetData(), AggregateSetInstance->ElementNums.GetData(), AggregateSetInstance->ElementOffsets.GetData(), BatchSize, OutputEncodingSize, AttentionHeadNum, OutputBufferStride)
3530 Вызывает OperatorEncodeElementNums( OutputBuffer + AttentionHeadNum * OutputEncodingSize, AggregateSetInstance->ElementNums.GetData(), MaxElementNum, BatchSize, OutputBufferStride)
3537 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277329"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateSetLayerInstance::FAggregateSetLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3554 · function

```
UE::NNE::RuntimeBasic::Private::FAggregateSetLayerInstance::FAggregateSetLayerInstance(const FAggregateSetLayer & InAggregateSetLayer)
```

AST · строки 3554–3561

```
3555 Инициализирует — : AggregateSetLayer(InAggregateSetLayer)
3557 Записывает в SubLayerInstance значение AggregateSetLayer.SubLayer->MakeInstance()
3558 Записывает в QueryInstance значение AggregateSetLayer.QueryLayer->MakeInstance()
3559 Записывает в KeyInstance значение AggregateSetLayer.KeyLayer->MakeInstance()
3560 Записывает в ValueInstance значение AggregateSetLayer.ValueLayer->MakeInstance()
```

<a id="sym-277330"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateSetLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3563 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateSetLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

AST · строки 3563–3583

```
3565 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FAggregateSetLayerInstance::SetMaxBatchSize)
3567 Если (SubLayerInstance)
3567   Вызывает SubLayerInstance->SetMaxBatchSize(MaxBatchSize * AggregateSetLayer.MaxElementNum)
3568 Если (QueryInstance)
3568   Вызывает QueryInstance->SetMaxBatchSize(MaxBatchSize * AggregateSetLayer.MaxElementNum)
3569 Если (KeyInstance)
3569   Вызывает KeyInstance->SetMaxBatchSize(MaxBatchSize * AggregateSetLayer.MaxElementNum)
3570 Если (ValueInstance)
3570   Вызывает ValueInstance->SetMaxBatchSize(MaxBatchSize * AggregateSetLayer.MaxElementNum)
3572 Вызывает ElementNums.SetNumUninitialized(MaxBatchSize, EAllowShrinking::No)
3573 Вызывает ElementOffsets.SetNumUninitialized(MaxBatchSize, EAllowShrinking::No)
3575 Вызывает InputElementBuffer.SetNumUninitialized(MaxBatchSize * AggregateSetLayer.MaxElementNum * AggregateSetLayer.ElementInputSize, EAllowShrinking::No)
3576 Вызывает OutputElementBuffer.SetNumUninitialized(MaxBatchSize * AggregateSetLayer.MaxElementNum * AggregateSetLayer.ElementOutputSize, EAllowShrinking::No)
3577 Вызывает QueryBuffer.SetNumUninitialized(MaxBatchSize * AggregateSetLayer.MaxElementNum * AggregateSetLayer.AttentionHeadNum * AggregateSetLayer.AttentionEncodingSize, EAllowShrinking::No)
3578 Вызывает KeyBuffer.SetNumUninitialized(MaxBatchSize * AggregateSetLayer.MaxElementNum * AggregateSetLayer.AttentionHeadNum * AggregateSetLayer.AttentionEncodingSize, EAllowShrinking::No)
3579 Вызывает ValueBuffer.SetNumUninitialized(MaxBatchSize * AggregateSetLayer.MaxElementNum * AggregateSetLayer.AttentionHeadNum * AggregateSetLayer.OutputEncodingSize, EAllowShrinking::No)
3580 Вызывает AttentionMaxsBuffer.SetNumUninitialized(MaxBatchSize * AggregateSetLayer.AttentionHeadNum, EAllowShrinking::No)
3581 Вызывает AttentionDenomsBuffer.SetNumUninitialized(MaxBatchSize * AggregateSetLayer.AttentionHeadNum, EAllowShrinking::No)
3582 Вызывает AttentionBuffer.SetNumUninitialized(MaxBatchSize * AggregateSetLayer.MaxElementNum * AggregateSetLayer.AttentionHeadNum, EAllowShrinking::No)
```

<a id="sym-277331"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayerInstance::FAggregateOrExclusiveLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3591 · prototype

```
UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayerInstance::FAggregateOrExclusiveLayerInstance(const FAggregateOrExclusiveLayer & InAggregateOrExclusiveLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277343)

<a id="sym-277332"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3593 · prototype

```
void UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277344)

<a id="sym-277333"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayerInstance::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3594 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayerInstance::GetLayerType() const
```

AST · строки 3594–3594

```
3594 Возвращает ELayerType::AggregateOrExclusive
```

<a id="sym-277334"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::MakeInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3608 · function

```
TSharedPtr<ILayerInstance> UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::MakeInstance() const
```

AST · строки 3608–3608

```
3608 Возвращает MakeShared<FAggregateOrExclusiveLayerInstance>(*this)
```

<a id="sym-277335"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3609 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::GetLayerType() const
```

AST · строки 3609–3609

```
3609 Возвращает ELayerType::AggregateOrExclusive
```

<a id="sym-277336"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3610 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::GetInputSize() const
```

AST · строки 3610–3610

```
3610 Возвращает MaxSubLayerInputSize + SubLayers.Num()
```

<a id="sym-277337"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3611 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::GetOutputSize() const
```

AST · строки 3611–3611

```
3611 Возвращает OutputEncodingSize + SubLayers.Num()
```

<a id="sym-277338"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3613 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 3613–3621

```
3615 Вызывает Serialization::Size(InOutOffset, (uint32)SubLayers.Num())
3616 Вызывает Serialization::Size(InOutOffset, OutputEncodingSize)
3617 Вызывает Serialization::Size(InOutOffset, SubLayerInputSizes)
3618 Вызывает Serialization::Size(InOutOffset, SubLayerOutputSizes)
3619 Вызывает Serialization::Size(InOutOffset, SubLayers)
3620 Вызывает Serialization::Size(InOutOffset, Encoders)
```

<a id="sym-277339"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3623 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 3623–3635

```
3625 Объявляет — uint32 SubLayerNum = 0;
3626 Вызывает Serialization::Load(InOutOffset, SubLayerNum, Data)
3627 Вызывает Serialization::Load(InOutOffset, OutputEncodingSize, Data)
3628 Вызывает Serialization::Load(InOutOffset, SubLayerInputSizes, Data, SubLayerNum)
3629 Вызывает Serialization::Load(InOutOffset, SubLayerOutputSizes, Data, SubLayerNum)
3630 Вызывает SubLayers.Init(nullptr, SubLayerNum)
3631 Вызывает Serialization::Load(InOutOffset, SubLayers, Data)
3632 Вызывает Encoders.Init(nullptr, SubLayerNum)
3633 Вызывает Serialization::Load(InOutOffset, Encoders, Data)
3634 Вызывает PostLoad()
```

<a id="sym-277340"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::PostLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3637 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::PostLoad()
```

AST · строки 3637–3645

```
3639 Объявляет — const uint32 SubLayerNum = SubLayers.Num();
3640 Записывает в MaxSubLayerInputSize значение 0
3641 Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
3643   Записывает в MaxSubLayerInputSize значение FMath::Max(MaxSubLayerInputSize, SubLayerInputSizes[SubLayerIdx])
```

<a id="sym-277341"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3647 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 3647–3655

```
3649 Вызывает Serialization::Save(InOutOffset, (uint32)SubLayers.Num(), Data)
3650 Вызывает Serialization::Save(InOutOffset, OutputEncodingSize, Data)
3651 Вызывает Serialization::Save(InOutOffset, SubLayerInputSizes, Data)
3652 Вызывает Serialization::Save(InOutOffset, SubLayerOutputSizes, Data)
3653 Вызывает Serialization::Save(InOutOffset, SubLayers, Data)
3654 Вызывает Serialization::Save(InOutOffset, Encoders, Data)
```

<a id="sym-277342"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3657 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 3657–3745

```
3667 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayer::Evaluate)
3668 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
3669 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
3670 Вызывает check(Instance && Instance->GetLayerType() == GetLayerType())
3672 Объявляет — FAggregateOrExclusiveLayerInstance* AggregateOrExclusiveInstance = StaticCast<FAggregateOrExclusiveLayerInstance*>(Instance);
3674 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
3676 Объявляет — const uint32 SubLayerNum = SubLayers.Num();
3680 Вызывает OperatorGatherSubLayerBatchIndicesExclusive( AggregateOrExclusiveInstance->SubLayerBatchIndices, InputBuffer + MaxSubLayerInputSize, BatchSize, SubLayerNum, InputBufferStride)
3689 Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
3691   Объявляет — const uint32 SubLayerBatchSize = AggregateOrExclusiveInstance->SubLayerBatchIndices[SubLayerIdx].Num();
3693   Если (SubLayerBatchSize == 0)
3693     Переходит к следующей итерации — continue;
3695   Вызывает OperatorGather( AggregateOrExclusiveInstance->SubLayerInputBuffers[SubLayerIdx].GetData(), InputBuffer, AggregateOrExclusiveInstance->SubLayerBatchIndices[SubLayerIdx].GetData(), SubLayerBatchSize, SubLayerInputSizes[SubLayerIdx], SubLayerInputSizes[SubLayerIdx], InputBufferStride)
3704   Вызывает SubLayers[SubLayerIdx]->Evaluate( AggregateOrExclusiveInstance->SubLayerInstances[SubLayerIdx].Get(), AggregateOrExclusiveInstance->SubLayerOutputBuffers[SubLayerIdx].GetData(), AggregateOrExclusiveInstance->SubLayerInputBuffers[SubLayerIdx].GetData(), SubLayerBatchSize, SubLayerOutputSizes[SubLayerIdx], SubLayerInputSizes[SubLayerIdx], SubLayerOutputSizes[SubLayerIdx], SubLayerInputSizes[SubLayerIdx])
3714   Вызывает Encoders[SubLayerIdx]->Evaluate( AggregateOrExclusiveInstance->EncoderInstances[SubLayerIdx].Get(), AggregateOrExclusiveInstance->SubLayerEncodingBuffers[SubLayerIdx].GetData(), AggregateOrExclusiveInstance->SubLayerOutputBuffers[SubLayerIdx].GetData(), SubLayerBatchSize, OutputEncodingSize, SubLayerOutputSizes[SubLayerIdx], OutputEncodingSize, SubLayerOutputSizes[SubLayerIdx])
3724   Вызывает OperatorScatter( OutputBuffer, AggregateOrExclusiveInstance->SubLayerEncodingBuffers[SubLayerIdx].GetData(), AggregateOrExclusiveInstance->SubLayerBatchIndices[SubLayerIdx].GetData(), SubLayerBatchSize, OutputEncodingSize, OutputBufferStride, OutputEncodingSize)
3736 Вызывает OperatorCopy( OutputBuffer + OutputEncodingSize, InputBuffer + MaxSubLayerInputSize, BatchSize, SubLayerNum, OutputBufferStride, InputBufferStride)
3744 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277343"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayerInstance::FAggregateOrExclusiveLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3756 · function

```
UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayerInstance::FAggregateOrExclusiveLayerInstance(const FAggregateOrExclusiveLayer & InAggregateOrExclusiveLayer)
```

AST · строки 3756–3774

```
3757 Инициализирует — : AggregateOrExclusiveLayer(InAggregateOrExclusiveLayer)
3759 Объявляет — const uint32 SubLayerNum = AggregateOrExclusiveLayer.SubLayers.Num();
3761 Вызывает SubLayerInstances.Init(nullptr, SubLayerNum)
3762 Вызывает EncoderInstances.Init(nullptr, SubLayerNum)
3764 Вызывает SubLayerBatchIndices.SetNum(SubLayerNum)
3765 Вызывает SubLayerInputBuffers.SetNum(SubLayerNum)
3766 Вызывает SubLayerOutputBuffers.SetNum(SubLayerNum)
3767 Вызывает SubLayerEncodingBuffers.SetNum(SubLayerNum)
3769 Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
3771   Записывает в SubLayerInstances[SubLayerIdx] значение AggregateOrExclusiveLayer.SubLayers[SubLayerIdx]->MakeInstance()
3772   Записывает в EncoderInstances[SubLayerIdx] значение AggregateOrExclusiveLayer.Encoders[SubLayerIdx]->MakeInstance()
```

<a id="sym-277344"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3776 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

AST · строки 3776–3792

```
3778 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FAggregateOrExclusiveLayerInstance::SetMaxBatchSize)
3780 Объявляет — const uint32 SubLayerNum = AggregateOrExclusiveLayer.SubLayers.Num();
3782 Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
3784   Если (SubLayerInstances[SubLayerIdx])
3784     Вызывает SubLayerInstances[SubLayerIdx]->SetMaxBatchSize(MaxBatchSize)
3785   Если (EncoderInstances[SubLayerIdx])
3785     Вызывает EncoderInstances[SubLayerIdx]->SetMaxBatchSize(MaxBatchSize)
3787   Вызывает SubLayerBatchIndices[SubLayerIdx].Empty(MaxBatchSize)
3788   Вызывает SubLayerInputBuffers[SubLayerIdx].SetNumUninitialized(MaxBatchSize * AggregateOrExclusiveLayer.SubLayerInputSizes[SubLayerIdx], EAllowShrinking::No)
3789   Вызывает SubLayerOutputBuffers[SubLayerIdx].SetNumUninitialized(MaxBatchSize * AggregateOrExclusiveLayer.SubLayerOutputSizes[SubLayerIdx], EAllowShrinking::No)
3790   Вызывает SubLayerEncodingBuffers[SubLayerIdx].SetNumUninitialized(MaxBatchSize * AggregateOrExclusiveLayer.OutputEncodingSize, EAllowShrinking::No)
```

<a id="sym-277345"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayerInstance::FAggregateOrInclusiveLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3800 · prototype

```
UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayerInstance::FAggregateOrInclusiveLayerInstance(const FAggregateOrInclusiveLayer & InAggregateOrInclusiveLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277357)

<a id="sym-277346"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3802 · prototype

```
void UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277358)

<a id="sym-277347"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayerInstance::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3803 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayerInstance::GetLayerType() const
```

AST · строки 3803–3803

```
3803 Возвращает ELayerType::AggregateOrInclusive
```

<a id="sym-277348"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::MakeInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3833 · function

```
TSharedPtr<ILayerInstance> UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::MakeInstance() const
```

AST · строки 3833–3833

```
3833 Возвращает MakeShared<FAggregateOrInclusiveLayerInstance>(*this)
```

<a id="sym-277349"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3834 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::GetLayerType() const
```

AST · строки 3834–3834

```
3834 Возвращает ELayerType::AggregateOrInclusive
```

<a id="sym-277350"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3835 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::GetInputSize() const
```

AST · строки 3835–3835

```
3835 Возвращает TotalSubLayerInputSize + SubLayers.Num()
```

<a id="sym-277351"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3836 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::GetOutputSize() const
```

AST · строки 3836–3836

```
3836 Возвращает AttentionHeadNum * OutputEncodingSize + SubLayers.Num()
```

<a id="sym-277352"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3838 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 3838–3850

```
3840 Вызывает Serialization::Size(InOutOffset, (uint32)SubLayers.Num())
3841 Вызывает Serialization::Size(InOutOffset, OutputEncodingSize)
3842 Вызывает Serialization::Size(InOutOffset, AttentionEncodingSize)
3843 Вызывает Serialization::Size(InOutOffset, AttentionHeadNum)
3844 Вызывает Serialization::Size(InOutOffset, SubLayerInputSizes)
3845 Вызывает Serialization::Size(InOutOffset, SubLayerOutputSizes)
3846 Вызывает Serialization::Size(InOutOffset, SubLayers)
3847 Вызывает Serialization::Size(InOutOffset, QueryLayers)
3848 Вызывает Serialization::Size(InOutOffset, KeyLayers)
3849 Вызывает Serialization::Size(InOutOffset, ValueLayers)
```

<a id="sym-277353"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3852 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 3852–3870

```
3854 Объявляет — uint32 SubLayerNum = 0;
3855 Вызывает Serialization::Load(InOutOffset, SubLayerNum, Data)
3856 Вызывает Serialization::Load(InOutOffset, OutputEncodingSize, Data)
3857 Вызывает Serialization::Load(InOutOffset, AttentionEncodingSize, Data)
3858 Вызывает Serialization::Load(InOutOffset, AttentionHeadNum, Data)
3859 Вызывает Serialization::Load(InOutOffset, SubLayerInputSizes, Data, SubLayerNum)
3860 Вызывает Serialization::Load(InOutOffset, SubLayerOutputSizes, Data, SubLayerNum)
3861 Вызывает SubLayers.Init(nullptr, SubLayerNum)
3862 Вызывает Serialization::Load(InOutOffset, SubLayers, Data)
3863 Вызывает QueryLayers.Init(nullptr, SubLayerNum)
3864 Вызывает Serialization::Load(InOutOffset, QueryLayers, Data)
3865 Вызывает KeyLayers.Init(nullptr, SubLayerNum)
3866 Вызывает Serialization::Load(InOutOffset, KeyLayers, Data)
3867 Вызывает ValueLayers.Init(nullptr, SubLayerNum)
3868 Вызывает Serialization::Load(InOutOffset, ValueLayers, Data)
3869 Вызывает PostLoad()
```

<a id="sym-277354"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::PostLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3872 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::PostLoad()
```

AST · строки 3872–3882

```
3874 Объявляет — const uint32 SubLayerNum = SubLayers.Num();
3875 Записывает в TotalSubLayerInputSize значение 0
3876 Вызывает SubLayerInputOffsets.SetNumUninitialized(SubLayerNum)
3877 Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
3879   Записывает в SubLayerInputOffsets[SubLayerIdx] значение TotalSubLayerInputSize
3880   Обновляет TotalSubLayerInputSize операцией += с SubLayerInputSizes[SubLayerIdx]
```

<a id="sym-277355"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3884 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 3884–3896

```
3886 Вызывает Serialization::Save(InOutOffset, (uint32)SubLayers.Num(), Data)
3887 Вызывает Serialization::Save(InOutOffset, OutputEncodingSize, Data)
3888 Вызывает Serialization::Save(InOutOffset, AttentionEncodingSize, Data)
3889 Вызывает Serialization::Save(InOutOffset, AttentionHeadNum, Data)
3890 Вызывает Serialization::Save(InOutOffset, SubLayerInputSizes, Data)
3891 Вызывает Serialization::Save(InOutOffset, SubLayerOutputSizes, Data)
3892 Вызывает Serialization::Save(InOutOffset, SubLayers, Data)
3893 Вызывает Serialization::Save(InOutOffset, QueryLayers, Data)
3894 Вызывает Serialization::Save(InOutOffset, KeyLayers, Data)
3895 Вызывает Serialization::Save(InOutOffset, ValueLayers, Data)
```

<a id="sym-277356"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 3898 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 3898–4057

```
3908 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayer::Evaluate)
3909 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
3910 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
3911 Вызывает check(Instance && Instance->GetLayerType() == GetLayerType())
3913 Объявляет — FAggregateOrInclusiveLayerInstance* AggregateOrInclusiveInstance = StaticCast<FAggregateOrInclusiveLayerInstance*>(Instance);
3915 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
3917 Объявляет — const uint32 SubLayerNum = SubLayers.Num();
3921 Вызывает OperatorAggregateCountElementNum( AggregateOrInclusiveInstance->TotalElementNum, AggregateOrInclusiveInstance->ElementNums.GetData(), AggregateOrInclusiveInstance->ElementOffsets.GetData(), InputBuffer + TotalSubLayerInputSize, BatchSize, SubLayerNum, InputBufferStride)
3932 Вызывает OperatorGatherSubLayerBatchIndicesInclusive( AggregateOrInclusiveInstance->SubLayerBatchIndices, InputBuffer + TotalSubLayerInputSize, BatchSize, SubLayerNum, InputBufferStride)
3941 Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
3943   Объявляет — const uint32 SubLayerBatchSize = AggregateOrInclusiveInstance->SubLayerBatchIndices[SubLayerIdx].Num();
3945   Если (SubLayerBatchSize == 0)
3945     Переходит к следующей итерации — continue;
3947   Вызывает OperatorGather( AggregateOrInclusiveInstance->SubLayerInputBuffers[SubLayerIdx].GetData(), InputBuffer + SubLayerInputOffsets[SubLayerIdx], AggregateOrInclusiveInstance->SubLayerBatchIndices[SubLayerIdx].GetData(), SubLayerBatchSize, SubLayerInputSizes[SubLayerIdx], SubLayerInputSizes[SubLayerIdx], InputBufferStride)
3956   Вызывает SubLayers[SubLayerIdx]->Evaluate( AggregateOrInclusiveInstance->SubLayerInstances[SubLayerIdx].Get(), AggregateOrInclusiveInstance->SubLayerOutputBuffers[SubLayerIdx].GetData(), AggregateOrInclusiveInstance->SubLayerInputBuffers[SubLayerIdx].GetData(), SubLayerBatchSize, SubLayerOutputSizes[SubLayerIdx], SubLayerInputSizes[SubLayerIdx], SubLayerOutputSizes[SubLayerIdx], SubLayerInputSizes[SubLayerIdx])
3966   Вызывает QueryLayers[SubLayerIdx]->Evaluate( AggregateOrInclusiveInstance->QueryInstances[SubLayerIdx].Get(), AggregateOrInclusiveInstance->SubLayerQueryBuffers[SubLayerIdx].GetData(), AggregateOrInclusiveInstance->SubLayerOutputBuffers[SubLayerIdx].GetData(), SubLayerBatchSize, AttentionHeadNum * AttentionEncodingSize, SubLayerOutputSizes[SubLayerIdx], AttentionHeadNum * AttentionEncodingSize, SubLayerOutputSizes[SubLayerIdx])
3976   Вызывает KeyLayers[SubLayerIdx]->Evaluate( AggregateOrInclusiveInstance->KeyInstances[SubLayerIdx].Get(), AggregateOrInclusiveInstance->SubLayerKeyBuffers[SubLayerIdx].GetData(), AggregateOrInclusiveInstance->SubLayerOutputBuffers[SubLayerIdx].GetData(), SubLayerBatchSize, AttentionHeadNum * AttentionEncodingSize, SubLayerOutputSizes[SubLayerIdx], AttentionHeadNum * AttentionEncodingSize, SubLayerOutputSizes[SubLayerIdx])
3986   Вызывает ValueLayers[SubLayerIdx]->Evaluate( AggregateOrInclusiveInstance->ValueInstances[SubLayerIdx].Get(), AggregateOrInclusiveInstance->SubLayerValueBuffers[SubLayerIdx].GetData(), AggregateOrInclusiveInstance->SubLayerOutputBuffers[SubLayerIdx].GetData(), SubLayerBatchSize, AttentionHeadNum * OutputEncodingSize, SubLayerOutputSizes[SubLayerIdx], AttentionHeadNum * OutputEncodingSize, SubLayerOutputSizes[SubLayerIdx])
4000 Вызывает OperatorAggregateGatherFromSubLayers( AggregateOrInclusiveInstance->QueryBuffer.GetData(), AggregateOrInclusiveInstance->KeyBuffer.GetData(), AggregateOrInclusiveInstance->ValueBuffer.GetData(), AggregateOrInclusiveInstance->ElementAccum.GetData(), AggregateOrInclusiveInstance->ElementNums.GetData(), AggregateOrInclusiveInstance->ElementOffsets.GetData(), AggregateOrInclusiveInstance->SubLayerBatchIndices, AggregateOrInclusiveInstance->SubLayerQueryBuffers, AggregateOrInclusiveInstance->SubLayerKeyBuffers, AggregateOrInclusiveInstance->SubLayerValueBuffers, BatchSize, AttentionHeadNum * AttentionEncodingSize, AttentionHeadNum * AttentionEncodingSize, AttentionHeadNum * OutputEncodingSize)
4018 Вызывает OperatorAggregateDotProductAttention( AggregateOrInclusiveInstance->AttentionBuffer.GetData(), AggregateOrInclusiveInstance->QueryBuffer.GetData(), AggregateOrInclusiveInstance->KeyBuffer.GetData(), AggregateOrInclusiveInstance->TotalElementNum, AttentionEncodingSize, AttentionHeadNum)
4026 Вызывает OperatorAggregateSoftmaxPlusOneInplace( AggregateOrInclusiveInstance->AttentionMaxsBuffer.GetData(), AggregateOrInclusiveInstance->AttentionDenomsBuffer.GetData(), AggregateOrInclusiveInstance->AttentionBuffer.GetData(), AggregateOrInclusiveInstance->ElementNums.GetData(), AggregateOrInclusiveInstance->ElementOffsets.GetData(), BatchSize, AttentionHeadNum)
4035 Вызывает OperatorAggregateAttentionSum( OutputBuffer, AggregateOrInclusiveInstance->AttentionBuffer.GetData(), AggregateOrInclusiveInstance->ValueBuffer.GetData(), AggregateOrInclusiveInstance->ElementNums.GetData(), AggregateOrInclusiveInstance->ElementOffsets.GetData(), BatchSize, OutputEncodingSize, AttentionHeadNum, OutputBufferStride)
4048 Вызывает OperatorCopy( OutputBuffer + AttentionHeadNum * OutputEncodingSize, InputBuffer + TotalSubLayerInputSize, BatchSize, SubLayerNum, OutputBufferStride, InputBufferStride)
4056 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277357"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayerInstance::FAggregateOrInclusiveLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4073 · function

```
UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayerInstance::FAggregateOrInclusiveLayerInstance(const FAggregateOrInclusiveLayer & InAggregateOrInclusiveLayer)
```

AST · строки 4073–4097

```
4074 Инициализирует — : AggregateOrInclusiveLayer(InAggregateOrInclusiveLayer)
4076 Объявляет — const uint32 SubLayerNum = AggregateOrInclusiveLayer.SubLayers.Num();
4078 Вызывает SubLayerInstances.Init(nullptr, SubLayerNum)
4079 Вызывает QueryInstances.Init(nullptr, SubLayerNum)
4080 Вызывает KeyInstances.Init(nullptr, SubLayerNum)
4081 Вызывает ValueInstances.Init(nullptr, SubLayerNum)
4083 Вызывает SubLayerBatchIndices.SetNum(SubLayerNum)
4084 Вызывает SubLayerInputBuffers.SetNum(SubLayerNum)
4085 Вызывает SubLayerOutputBuffers.SetNum(SubLayerNum)
4086 Вызывает SubLayerQueryBuffers.SetNum(SubLayerNum)
4087 Вызывает SubLayerKeyBuffers.SetNum(SubLayerNum)
4088 Вызывает SubLayerValueBuffers.SetNum(SubLayerNum)
4090 Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
4092   Записывает в SubLayerInstances[SubLayerIdx] значение AggregateOrInclusiveLayer.SubLayers[SubLayerIdx]->MakeInstance()
4093   Записывает в QueryInstances[SubLayerIdx] значение AggregateOrInclusiveLayer.QueryLayers[SubLayerIdx]->MakeInstance()
4094   Записывает в KeyInstances[SubLayerIdx] значение AggregateOrInclusiveLayer.KeyLayers[SubLayerIdx]->MakeInstance()
4095   Записывает в ValueInstances[SubLayerIdx] значение AggregateOrInclusiveLayer.ValueLayers[SubLayerIdx]->MakeInstance()
```

<a id="sym-277358"></a>

## UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4099 · function

```
void UE::NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

AST · строки 4099–4131

```
4101 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FAggregateOrInclusiveLayerInstance::SetMaxBatchSize)
4103 Объявляет — const uint32 SubLayerNum = AggregateOrInclusiveLayer.SubLayers.Num();
4105 Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
4107   Если (SubLayerInstances[SubLayerIdx])
4107     Вызывает SubLayerInstances[SubLayerIdx]->SetMaxBatchSize(MaxBatchSize)
4108   Если (QueryInstances[SubLayerIdx])
4108     Вызывает QueryInstances[SubLayerIdx]->SetMaxBatchSize(MaxBatchSize)
4109   Если (KeyInstances[SubLayerIdx])
4109     Вызывает KeyInstances[SubLayerIdx]->SetMaxBatchSize(MaxBatchSize)
4110   Если (ValueInstances[SubLayerIdx])
4110     Вызывает ValueInstances[SubLayerIdx]->SetMaxBatchSize(MaxBatchSize)
4112   Вызывает SubLayerBatchIndices[SubLayerIdx].Empty(MaxBatchSize)
4113   Вызывает SubLayerInputBuffers[SubLayerIdx].SetNumUninitialized(MaxBatchSize * AggregateOrInclusiveLayer.SubLayerInputSizes[SubLayerIdx], EAllowShrinking::No)
4114   Вызывает SubLayerOutputBuffers[SubLayerIdx].SetNumUninitialized(MaxBatchSize * AggregateOrInclusiveLayer.SubLayerOutputSizes[SubLayerIdx], EAllowShrinking::No)
4115   Вызывает SubLayerQueryBuffers[SubLayerIdx].SetNumUninitialized(MaxBatchSize * AggregateOrInclusiveLayer.AttentionHeadNum * AggregateOrInclusiveLayer.AttentionEncodingSize, EAllowShrinking::No)
4116   Вызывает SubLayerKeyBuffers[SubLayerIdx].SetNumUninitialized(MaxBatchSize * AggregateOrInclusiveLayer.AttentionHeadNum * AggregateOrInclusiveLayer.AttentionEncodingSize, EAllowShrinking::No)
4117   Вызывает SubLayerValueBuffers[SubLayerIdx].SetNumUninitialized(MaxBatchSize * AggregateOrInclusiveLayer.AttentionHeadNum * AggregateOrInclusiveLayer.OutputEncodingSize, EAllowShrinking::No)
4120 Записывает в TotalElementNum значение 0
4121 Вызывает ElementAccum.SetNumUninitialized(MaxBatchSize, EAllowShrinking::No)
4122 Вызывает ElementNums.SetNumUninitialized(MaxBatchSize, EAllowShrinking::No)
4123 Вызывает ElementOffsets.SetNumUninitialized(MaxBatchSize, EAllowShrinking::No)
4125 Вызывает AttentionMaxsBuffer.SetNumUninitialized(MaxBatchSize * AggregateOrInclusiveLayer.AttentionHeadNum, EAllowShrinking::No)
4126 Вызывает AttentionDenomsBuffer.SetNumUninitialized(MaxBatchSize * AggregateOrInclusiveLayer.AttentionHeadNum, EAllowShrinking::No)
4127 Вызывает AttentionBuffer.SetNumUninitialized(MaxBatchSize * SubLayerNum * AggregateOrInclusiveLayer.AttentionHeadNum, EAllowShrinking::No)
4128 Вызывает QueryBuffer.SetNumUninitialized(MaxBatchSize * SubLayerNum * AggregateOrInclusiveLayer.AttentionHeadNum * AggregateOrInclusiveLayer.AttentionEncodingSize)
4129 Вызывает KeyBuffer.SetNumUninitialized(MaxBatchSize * SubLayerNum * AggregateOrInclusiveLayer.AttentionHeadNum * AggregateOrInclusiveLayer.AttentionEncodingSize)
4130 Вызывает ValueBuffer.SetNumUninitialized(MaxBatchSize * SubLayerNum * AggregateOrInclusiveLayer.AttentionHeadNum * AggregateOrInclusiveLayer.OutputEncodingSize)
```

<a id="sym-277359"></a>

## UE::NNE::RuntimeBasic::Private::FClampLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4138 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FClampLayer::GetLayerType() const
```

AST · строки 4138–4138

```
4138 Возвращает ELayerType::Clamp
```

<a id="sym-277360"></a>

## UE::NNE::RuntimeBasic::Private::FClampLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4139 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FClampLayer::GetInputSize() const
```

AST · строки 4139–4139

```
4139 Возвращает InputOutputSize
```

<a id="sym-277361"></a>

## UE::NNE::RuntimeBasic::Private::FClampLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4140 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FClampLayer::GetOutputSize() const
```

AST · строки 4140–4140

```
4140 Возвращает InputOutputSize
```

<a id="sym-277362"></a>

## UE::NNE::RuntimeBasic::Private::FClampLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4142 · function

```
void UE::NNE::RuntimeBasic::Private::FClampLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 4142–4147

```
4144 Вызывает Serialization::Size(InOutOffset, InputOutputSize)
4145 Вызывает Serialization::Size(InOutOffset, MinValues)
4146 Вызывает Serialization::Size(InOutOffset, MaxValues)
```

<a id="sym-277363"></a>

## UE::NNE::RuntimeBasic::Private::FClampLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4149 · function

```
void UE::NNE::RuntimeBasic::Private::FClampLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 4149–4154

```
4151 Вызывает Serialization::Load(InOutOffset, InputOutputSize, Data)
4152 Вызывает Serialization::Load(InOutOffset, MinValues, Data, InputOutputSize)
4153 Вызывает Serialization::Load(InOutOffset, MaxValues, Data, InputOutputSize)
```

<a id="sym-277364"></a>

## UE::NNE::RuntimeBasic::Private::FClampLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4156 · function

```
void UE::NNE::RuntimeBasic::Private::FClampLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 4156–4161

```
4158 Вызывает Serialization::Save(InOutOffset, InputOutputSize, Data)
4159 Вызывает Serialization::Save(InOutOffset, MinValues, Data)
4160 Вызывает Serialization::Save(InOutOffset, MaxValues, Data)
```

<a id="sym-277365"></a>

## UE::NNE::RuntimeBasic::Private::FClampLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4163 · function

```
void UE::NNE::RuntimeBasic::Private::FClampLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 4163–4190

```
4173 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FClampLayer::Evaluate)
4174 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
4175 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
4176 Вызывает check(Instance == nullptr)
4177 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
4179 Вызывает OperatorClamp( OutputBuffer, InputBuffer, MinValues.GetData(), MaxValues.GetData(), BatchSize, InputOutputSize, OutputBufferStride, InputBufferStride)
4189 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277366"></a>

## UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayerInstance::FSparseMixtureOfExpertsLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4203 · prototype

```
UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayerInstance::FSparseMixtureOfExpertsLayerInstance(const FSparseMixtureOfExpertsLayer & InSparseMixtureOfExpertsLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277377)

<a id="sym-277367"></a>

## UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4205 · prototype

```
void UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277378)

<a id="sym-277368"></a>

## UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayerInstance::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4206 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayerInstance::GetLayerType() const
```

AST · строки 4206–4206

```
4206 Возвращает ELayerType::SparseMixtureOfExperts
```

<a id="sym-277369"></a>

## UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::MakeInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4226 · function

```
TSharedPtr<ILayerInstance> UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::MakeInstance() const
```

AST · строки 4226–4226

```
4226 Возвращает MakeShared<FSparseMixtureOfExpertsLayerInstance>(*this)
```

<a id="sym-277370"></a>

## UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4227 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::GetLayerType() const
```

AST · строки 4227–4227

```
4227 Возвращает ELayerType::SparseMixtureOfExperts
```

<a id="sym-277371"></a>

## UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4228 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::GetInputSize() const
```

AST · строки 4228–4228

```
4228 Возвращает InputSize
```

<a id="sym-277372"></a>

## UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4229 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::GetOutputSize() const
```

AST · строки 4229–4229

```
4229 Возвращает OutputSize
```

<a id="sym-277373"></a>

## UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4231 · function

```
void UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 4231–4238

```
4233 Вызывает Serialization::Size(InOutOffset, InputSize)
4234 Вызывает Serialization::Size(InOutOffset, OutputSize)
4235 Вызывает Serialization::Size(InOutOffset, GatingLayer)
4236 Вызывает Serialization::Size(InOutOffset, (uint32)SubLayers.Num())
4237 Вызывает Serialization::Size(InOutOffset, SubLayers)
```

<a id="sym-277374"></a>

## UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4240 · function

```
void UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 4240–4249

```
4242 Вызывает Serialization::Load(InOutOffset, InputSize, Data)
4243 Вызывает Serialization::Load(InOutOffset, OutputSize, Data)
4244 Вызывает Serialization::Load(InOutOffset, GatingLayer, Data)
4245 Объявляет — uint32 SubLayerNum = 0;
4246 Вызывает Serialization::Load(InOutOffset, SubLayerNum, Data)
4247 Вызывает SubLayers.Init(nullptr, SubLayerNum)
4248 Вызывает Serialization::Load(InOutOffset, SubLayers, Data)
```

<a id="sym-277375"></a>

## UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4251 · function

```
void UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 4251–4258

```
4253 Вызывает Serialization::Save(InOutOffset, InputSize, Data)
4254 Вызывает Serialization::Save(InOutOffset, OutputSize, Data)
4255 Вызывает Serialization::Save(InOutOffset, GatingLayer, Data)
4256 Вызывает Serialization::Save(InOutOffset, (uint32)SubLayers.Num(), Data)
4257 Вызывает Serialization::Save(InOutOffset, SubLayers, Data)
```

<a id="sym-277376"></a>

## UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4260 · function

```
void UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 4260–4353

```
4270 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayer::Evaluate)
4271 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
4272 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
4273 Вызывает check(Instance && Instance->GetLayerType() == GetLayerType())
4275 Объявляет — FSparseMixtureOfExpertsLayerInstance* SparseMixtureOfExpertsInstance = StaticCast<FSparseMixtureOfExpertsLayerInstance*>(Instance);
4277 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
4279 Объявляет — const uint32 SubLayerNum = SubLayers.Num();
4283 Вызывает GatingLayer->Evaluate( SparseMixtureOfExpertsInstance->GatingInstance.Get(), SparseMixtureOfExpertsInstance->GatingOutputBuffer.GetData(), InputBuffer, BatchSize, SubLayerNum, InputBufferSize, SubLayerNum, InputBufferStride)
4295 Вызывает OperatorGatherTopTwoSubLayerBatchIndices( SparseMixtureOfExpertsInstance->SubLayerBatchIndices, SparseMixtureOfExpertsInstance->BatchSubLayerIndex0.GetData(), SparseMixtureOfExpertsInstance->BatchSubLayerIndex1.GetData(), SparseMixtureOfExpertsInstance->BatchSubLayerWeight0.GetData(), SparseMixtureOfExpertsInstance->BatchSubLayerWeight1.GetData(), SparseMixtureOfExpertsInstance->BatchSubLayerOutputIndex0.GetData(), SparseMixtureOfExpertsInstance->BatchSubLayerOutputIndex1.GetData(), SparseMixtureOfExpertsInstance->GatingOutputBuffer.GetData(), BatchSize, SubLayerNum, SubLayerNum)
4310 Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
4312   Объявляет — const uint32 SubLayerBatchSize = SparseMixtureOfExpertsInstance->SubLayerBatchIndices[SubLayerIdx].Num();
4314   Если (SubLayerBatchSize == 0)
4314     Переходит к следующей итерации — continue;
4316   Вызывает OperatorGather( SparseMixtureOfExpertsInstance->SubLayerInputBuffers[SubLayerIdx].GetData(), InputBuffer, SparseMixtureOfExpertsInstance->SubLayerBatchIndices[SubLayerIdx].GetData(), SubLayerBatchSize, InputSize, InputSize, InputBufferStride)
4325   Вызывает SubLayers[SubLayerIdx]->Evaluate( SparseMixtureOfExpertsInstance->SubLayerInstances[SubLayerIdx].Get(), SparseMixtureOfExpertsInstance->SubLayerOutputBuffers[SubLayerIdx].GetData(), SparseMixtureOfExpertsInstance->SubLayerInputBuffers[SubLayerIdx].GetData(), SubLayerBatchSize, OutputSize, InputSize, OutputSize, InputSize)
4338 Вызывает OperatorGatherTopTwoFromSubLayers( OutputBuffer, SparseMixtureOfExpertsInstance->BatchSubLayerIndex0.GetData(), SparseMixtureOfExpertsInstance->BatchSubLayerIndex1.GetData(), SparseMixtureOfExpertsInstance->BatchSubLayerWeight0.GetData(), SparseMixtureOfExpertsInstance->BatchSubLayerWeight1.GetData(), SparseMixtureOfExpertsInstance->BatchSubLayerOutputIndex0.GetData(), SparseMixtureOfExpertsInstance->BatchSubLayerOutputIndex1.GetData(), SparseMixtureOfExpertsInstance->SubLayerOutputBuffers, BatchSize, OutputBufferSize, OutputSize, OutputBufferStride)
4352 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277377"></a>

## UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayerInstance::FSparseMixtureOfExpertsLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4361 · function

```
UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayerInstance::FSparseMixtureOfExpertsLayerInstance(const FSparseMixtureOfExpertsLayer & InSparseMixtureOfExpertsLayer)
```

AST · строки 4361–4377

```
4362 Инициализирует — : SparseMixtureOfExpertsLayer(InSparseMixtureOfExpertsLayer)
4364 Записывает в GatingInstance значение SparseMixtureOfExpertsLayer.GatingLayer->MakeInstance()
4366 Объявляет — const uint32 SubLayerNum = SparseMixtureOfExpertsLayer.SubLayers.Num();
4368 Вызывает SubLayerBatchIndices.SetNum(SubLayerNum)
4369 Вызывает SubLayerInputBuffers.SetNum(SubLayerNum)
4370 Вызывает SubLayerOutputBuffers.SetNum(SubLayerNum)
4372 Вызывает SubLayerInstances.Init(nullptr, SubLayerNum)
4373 Цикл — for (uint32 LayerIdx = 0; LayerIdx < SubLayerNum; LayerIdx++)
4375   Записывает в SubLayerInstances[LayerIdx] значение SparseMixtureOfExpertsLayer.SubLayers[LayerIdx]->MakeInstance()
```

<a id="sym-277378"></a>

## UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4379 · function

```
void UE::NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

AST · строки 4379–4408

```
4381 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FSparseMixtureOfExpertsLayerInstance::SetMaxBatchSize)
4383 Объявляет — const uint32 SubLayerNum = SparseMixtureOfExpertsLayer.SubLayers.Num();
4385 Вызывает BatchSubLayerIndex0.SetNumUninitialized(MaxBatchSize, EAllowShrinking::No)
4386 Вызывает BatchSubLayerIndex1.SetNumUninitialized(MaxBatchSize, EAllowShrinking::No)
4387 Вызывает BatchSubLayerWeight0.SetNumUninitialized(MaxBatchSize, EAllowShrinking::No)
4388 Вызывает BatchSubLayerWeight1.SetNumUninitialized(MaxBatchSize, EAllowShrinking::No)
4389 Вызывает BatchSubLayerOutputIndex0.SetNumUninitialized(MaxBatchSize, EAllowShrinking::No)
4390 Вызывает BatchSubLayerOutputIndex1.SetNumUninitialized(MaxBatchSize, EAllowShrinking::No)
4391 Вызывает GatingOutputBuffer.SetNumUninitialized(MaxBatchSize * SubLayerNum, EAllowShrinking::No)
4395 Если (GatingInstance)
4397   Вызывает GatingInstance->SetMaxBatchSize(MaxBatchSize)
4400 Цикл — for (uint32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
4402   Если (SubLayerInstances[SubLayerIdx])
4402     Вызывает SubLayerInstances[SubLayerIdx]->SetMaxBatchSize(MaxBatchSize)
4404   Вызывает SubLayerBatchIndices[SubLayerIdx].Empty(MaxBatchSize)
4405   Вызывает SubLayerInputBuffers[SubLayerIdx].SetNumUninitialized(MaxBatchSize * SparseMixtureOfExpertsLayer.InputSize, EAllowShrinking::No)
4406   Вызывает SubLayerOutputBuffers[SubLayerIdx].SetNumUninitialized(MaxBatchSize * SparseMixtureOfExpertsLayer.OutputSize, EAllowShrinking::No)
```

<a id="sym-277379"></a>

## UE::NNE::RuntimeBasic::Private::FLayerNormLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4414 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FLayerNormLayer::GetLayerType() const
```

AST · строки 4414–4414

```
4414 Возвращает ELayerType::LayerNorm
```

<a id="sym-277380"></a>

## UE::NNE::RuntimeBasic::Private::FLayerNormLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4415 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FLayerNormLayer::GetInputSize() const
```

AST · строки 4415–4415

```
4415 Возвращает InputOutputSize
```

<a id="sym-277381"></a>

## UE::NNE::RuntimeBasic::Private::FLayerNormLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4416 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FLayerNormLayer::GetOutputSize() const
```

AST · строки 4416–4416

```
4416 Возвращает InputOutputSize
```

<a id="sym-277382"></a>

## UE::NNE::RuntimeBasic::Private::FLayerNormLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4418 · function

```
void UE::NNE::RuntimeBasic::Private::FLayerNormLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 4418–4424

```
4420 Вызывает Serialization::Size(InOutOffset, InputOutputSize)
4421 Вызывает Serialization::Size(InOutOffset, Offset)
4422 Вызывает Serialization::Size(InOutOffset, Scale)
4423 Вызывает Serialization::Size(InOutOffset, Epsilon)
```

<a id="sym-277383"></a>

## UE::NNE::RuntimeBasic::Private::FLayerNormLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4426 · function

```
void UE::NNE::RuntimeBasic::Private::FLayerNormLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 4426–4432

```
4428 Вызывает Serialization::Load(InOutOffset, InputOutputSize, Data)
4429 Вызывает Serialization::Load(InOutOffset, Offset, Data, InputOutputSize)
4430 Вызывает Serialization::Load(InOutOffset, Scale, Data, InputOutputSize)
4431 Вызывает Serialization::Load(InOutOffset, Epsilon, Data)
```

<a id="sym-277384"></a>

## UE::NNE::RuntimeBasic::Private::FLayerNormLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4434 · function

```
void UE::NNE::RuntimeBasic::Private::FLayerNormLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 4434–4440

```
4436 Вызывает Serialization::Save(InOutOffset, InputOutputSize, Data)
4437 Вызывает Serialization::Save(InOutOffset, Offset, Data)
4438 Вызывает Serialization::Save(InOutOffset, Scale, Data)
4439 Вызывает Serialization::Save(InOutOffset, Epsilon, Data)
```

<a id="sym-277385"></a>

## UE::NNE::RuntimeBasic::Private::FLayerNormLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4442 · function

```
void UE::NNE::RuntimeBasic::Private::FLayerNormLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 4442–4470

```
4452 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FLayerNormLayer::Evaluate)
4453 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
4454 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
4455 Вызывает check(Instance == nullptr)
4456 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
4458 Вызывает OperatorLayerNorm( OutputBuffer, InputBuffer, Offset.GetData(), Scale.GetData(), Epsilon, BatchSize, InputOutputSize, OutputBufferStride, InputBufferStride)
4469 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277386"></a>

## UE::NNE::RuntimeBasic::Private::FLipschiztLinearLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4482 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FLipschiztLinearLayer::GetLayerType() const
```

AST · строки 4482–4482

```
4482 Возвращает ELayerType::LipschiztLinear
```

<a id="sym-277387"></a>

## UE::NNE::RuntimeBasic::Private::FLipschiztLinearLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4483 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FLipschiztLinearLayer::GetInputSize() const
```

AST · строки 4483–4483

```
4483 Возвращает InputSize
```

<a id="sym-277388"></a>

## UE::NNE::RuntimeBasic::Private::FLipschiztLinearLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4484 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FLipschiztLinearLayer::GetOutputSize() const
```

AST · строки 4484–4484

```
4484 Возвращает OutputSize
```

<a id="sym-277389"></a>

## UE::NNE::RuntimeBasic::Private::FLipschiztLinearLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4486 · function

```
void UE::NNE::RuntimeBasic::Private::FLipschiztLinearLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 4486–4492

```
4488 Вызывает Serialization::Size(InOutOffset, InputSize)
4489 Вызывает Serialization::Size(InOutOffset, OutputSize)
4490 Вызывает Serialization::Size(InOutOffset, Biases)
4491 Вызывает Serialization::Size(InOutOffset, Weights)
```

<a id="sym-277390"></a>

## UE::NNE::RuntimeBasic::Private::FLipschiztLinearLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4494 · function

```
void UE::NNE::RuntimeBasic::Private::FLipschiztLinearLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 4494–4500

```
4496 Вызывает Serialization::Load(InOutOffset, InputSize, Data)
4497 Вызывает Serialization::Load(InOutOffset, OutputSize, Data)
4498 Вызывает Serialization::Load(InOutOffset, Biases, Data, OutputSize)
4499 Вызывает Serialization::Load(InOutOffset, Weights, Data, InputSize * OutputSize)
```

<a id="sym-277391"></a>

## UE::NNE::RuntimeBasic::Private::FLipschiztLinearLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4502 · function

```
void UE::NNE::RuntimeBasic::Private::FLipschiztLinearLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 4502–4508

```
4504 Вызывает Serialization::Save(InOutOffset, InputSize, Data)
4505 Вызывает Serialization::Save(InOutOffset, OutputSize, Data)
4506 Вызывает Serialization::Save(InOutOffset, Biases, Data)
4507 Вызывает Serialization::Save(InOutOffset, Weights, Data)
```

<a id="sym-277392"></a>

## UE::NNE::RuntimeBasic::Private::FLipschiztLinearLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4510 · function

```
void UE::NNE::RuntimeBasic::Private::FLipschiztLinearLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 4510–4538

```
4520 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FLipschiztLinearLayer::Evaluate)
4521 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
4522 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
4523 Вызывает check(Instance == nullptr)
4524 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
4526 Вызывает OperatorLinear( OutputBuffer, InputBuffer, Weights.GetData(), Biases.GetData(), BatchSize, OutputSize, InputSize, OutputBufferStride, InputBufferStride)
4537 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277393"></a>

## UE::NNE::RuntimeBasic::Private::FTileLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4551 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FTileLayer::GetLayerType() const
```

AST · строки 4551–4551

```
4551 Возвращает ELayerType::Tile
```

<a id="sym-277394"></a>

## UE::NNE::RuntimeBasic::Private::FTileLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4552 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FTileLayer::GetInputSize() const
```

AST · строки 4552–4552

```
4552 Возвращает InputSize
```

<a id="sym-277395"></a>

## UE::NNE::RuntimeBasic::Private::FTileLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4553 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FTileLayer::GetOutputSize() const
```

AST · строки 4553–4553

```
4553 Возвращает Repeats * InputSize
```

<a id="sym-277396"></a>

## UE::NNE::RuntimeBasic::Private::FTileLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4555 · function

```
void UE::NNE::RuntimeBasic::Private::FTileLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 4555–4559

```
4557 Вызывает Serialization::Size(InOutOffset, InputSize)
4558 Вызывает Serialization::Size(InOutOffset, Repeats)
```

<a id="sym-277397"></a>

## UE::NNE::RuntimeBasic::Private::FTileLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4561 · function

```
void UE::NNE::RuntimeBasic::Private::FTileLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 4561–4565

```
4563 Вызывает Serialization::Load(InOutOffset, InputSize, Data)
4564 Вызывает Serialization::Load(InOutOffset, Repeats, Data)
```

<a id="sym-277398"></a>

## UE::NNE::RuntimeBasic::Private::FTileLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4567 · function

```
void UE::NNE::RuntimeBasic::Private::FTileLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 4567–4571

```
4569 Вызывает Serialization::Save(InOutOffset, InputSize, Data)
4570 Вызывает Serialization::Save(InOutOffset, Repeats, Data)
```

<a id="sym-277399"></a>

## UE::NNE::RuntimeBasic::Private::FTileLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4573 · function

```
void UE::NNE::RuntimeBasic::Private::FTileLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 4573–4599

```
4583 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FTileLayer::Evaluate)
4584 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
4585 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
4586 Вызывает check(Instance == nullptr)
4587 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
4589 Вызывает OperatorTile( OutputBuffer, InputBuffer, BatchSize, InputSize, Repeats, OutputBufferStride, InputBufferStride)
4598 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277400"></a>

## UE::NNE::RuntimeBasic::Private::FSpreadLayerInstance::FSpreadLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4611 · prototype

```
UE::NNE::RuntimeBasic::Private::FSpreadLayerInstance::FSpreadLayerInstance(const FSpreadLayer & InSpreadLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277412)

<a id="sym-277401"></a>

## UE::NNE::RuntimeBasic::Private::FSpreadLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4613 · prototype

```
void UE::NNE::RuntimeBasic::Private::FSpreadLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277413)

<a id="sym-277402"></a>

## UE::NNE::RuntimeBasic::Private::FSpreadLayerInstance::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4614 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FSpreadLayerInstance::GetLayerType() const
```

AST · строки 4614–4614

```
4614 Возвращает ELayerType::Spread
```

<a id="sym-277403"></a>

## UE::NNE::RuntimeBasic::Private::FSpreadLayer::MakeInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4622 · function

```
TSharedPtr<ILayerInstance> UE::NNE::RuntimeBasic::Private::FSpreadLayer::MakeInstance() const
```

AST · строки 4622–4622

```
4622 Возвращает MakeShared<FSpreadLayerInstance>(*this)
```

<a id="sym-277404"></a>

## UE::NNE::RuntimeBasic::Private::FSpreadLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4623 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FSpreadLayer::GetLayerType() const
```

AST · строки 4623–4623

```
4623 Возвращает ELayerType::Spread
```

<a id="sym-277405"></a>

## UE::NNE::RuntimeBasic::Private::FSpreadLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4624 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FSpreadLayer::GetInputSize() const
```

AST · строки 4624–4624

```
4624 Возвращает InputSize
```

<a id="sym-277406"></a>

## UE::NNE::RuntimeBasic::Private::FSpreadLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4625 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FSpreadLayer::GetOutputSize() const
```

AST · строки 4625–4625

```
4625 Возвращает TotalOutputSize
```

<a id="sym-277407"></a>

## UE::NNE::RuntimeBasic::Private::FSpreadLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4627 · function

```
void UE::NNE::RuntimeBasic::Private::FSpreadLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 4627–4633

```
4629 Вызывает Serialization::Size(InOutOffset, (uint32)Layers.Num())
4630 Вызывает Serialization::Size(InOutOffset, InputSize)
4631 Вызывает Serialization::Size(InOutOffset, OutputSizes)
4632 Вызывает Serialization::Size(InOutOffset, Layers)
```

<a id="sym-277408"></a>

## UE::NNE::RuntimeBasic::Private::FSpreadLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4635 · function

```
void UE::NNE::RuntimeBasic::Private::FSpreadLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 4635–4644

```
4637 Объявляет — uint32 LayerNum = 0;
4638 Вызывает Serialization::Load(InOutOffset, LayerNum, Data)
4639 Вызывает Serialization::Load(InOutOffset, InputSize, Data)
4640 Вызывает Serialization::Load(InOutOffset, OutputSizes, Data, LayerNum)
4641 Вызывает Layers.Init(nullptr, LayerNum)
4642 Вызывает Serialization::Load(InOutOffset, Layers, Data)
4643 Вызывает PostLoad()
```

<a id="sym-277409"></a>

## UE::NNE::RuntimeBasic::Private::FSpreadLayer::PostLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4646 · function

```
void UE::NNE::RuntimeBasic::Private::FSpreadLayer::PostLoad()
```

AST · строки 4646–4657

```
4648 Объявляет — const uint32 LayerNum = Layers.Num();
4649 Вызывает OutputOffsets.SetNumUninitialized(LayerNum)
4651 Записывает в TotalOutputSize значение 0
4652 Цикл — for (uint32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
4654   Записывает в OutputOffsets[LayerIdx] значение TotalOutputSize
4655   Обновляет TotalOutputSize операцией += с OutputSizes[LayerIdx]
```

<a id="sym-277410"></a>

## UE::NNE::RuntimeBasic::Private::FSpreadLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4659 · function

```
void UE::NNE::RuntimeBasic::Private::FSpreadLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 4659–4665

```
4661 Вызывает Serialization::Save(InOutOffset, (uint32)Layers.Num(), Data)
4662 Вызывает Serialization::Save(InOutOffset, InputSize, Data)
4663 Вызывает Serialization::Save(InOutOffset, OutputSizes, Data)
4664 Вызывает Serialization::Save(InOutOffset, Layers, Data)
```

<a id="sym-277411"></a>

## UE::NNE::RuntimeBasic::Private::FSpreadLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4667 · function

```
void UE::NNE::RuntimeBasic::Private::FSpreadLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 4667–4704

```
4677 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FSpreadLayer::Evaluate)
4678 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
4679 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
4680 Вызывает check(Instance && Instance->GetLayerType() == GetLayerType())
4682 Объявляет — FSpreadLayerInstance* SpreadInstance = StaticCast<FSpreadLayerInstance*>(Instance);
4684 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
4686 Объявляет — const int32 LayerNum = Layers.Num();
4688 Цикл — for (int32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
4690   Вызывает check(OutputOffsets[LayerIdx] + OutputSizes[LayerIdx] <= OutputBufferSize)
4692   Вызывает Layers[LayerIdx]->Evaluate( SpreadInstance->Instances[LayerIdx].Get(), OutputBuffer + OutputOffsets[LayerIdx], InputBuffer, BatchSize, OutputSizes[LayerIdx], InputSize, OutputBufferStride, InputBufferStride)
4703 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277412"></a>

## UE::NNE::RuntimeBasic::Private::FSpreadLayerInstance::FSpreadLayerInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4714 · function

```
UE::NNE::RuntimeBasic::Private::FSpreadLayerInstance::FSpreadLayerInstance(const FSpreadLayer & InSpreadLayer)
```

AST · строки 4714–4724

```
4715 Инициализирует — : SpreadLayer(InSpreadLayer)
4717 Объявляет — const uint32 LayerNum = SpreadLayer.Layers.Num();
4718 Вызывает Instances.Init(nullptr, LayerNum)
4720 Цикл — for (uint32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
4722   Записывает в Instances[LayerIdx] значение SpreadLayer.Layers[LayerIdx]->MakeInstance()
```

<a id="sym-277413"></a>

## UE::NNE::RuntimeBasic::Private::FSpreadLayerInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4726 · function

```
void UE::NNE::RuntimeBasic::Private::FSpreadLayerInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

AST · строки 4726–4739

```
4728 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FSpreadLayerInstance::SetMaxBatchSize)
4732 Перебор — for (const TSharedPtr<ILayerInstance>& Instance : Instances)
4734   Если (Instance)
4736     Вызывает Instance->SetMaxBatchSize(MaxBatchSize)
```

<a id="sym-277414"></a>

## UE::NNE::RuntimeBasic::Private::FSliceLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4746 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FSliceLayer::GetLayerType() const
```

AST · строки 4746–4746

```
4746 Возвращает ELayerType::Slice
```

<a id="sym-277415"></a>

## UE::NNE::RuntimeBasic::Private::FSliceLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4747 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FSliceLayer::GetInputSize() const
```

AST · строки 4747–4747

```
4747 Возвращает InputSize
```

<a id="sym-277416"></a>

## UE::NNE::RuntimeBasic::Private::FSliceLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4748 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FSliceLayer::GetOutputSize() const
```

AST · строки 4748–4748

```
4748 Возвращает SliceSize
```

<a id="sym-277417"></a>

## UE::NNE::RuntimeBasic::Private::FSliceLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4750 · function

```
void UE::NNE::RuntimeBasic::Private::FSliceLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 4750–4755

```
4752 Вызывает Serialization::Size(InOutOffset, InputSize)
4753 Вызывает Serialization::Size(InOutOffset, SliceOffset)
4754 Вызывает Serialization::Size(InOutOffset, SliceSize)
```

<a id="sym-277418"></a>

## UE::NNE::RuntimeBasic::Private::FSliceLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4757 · function

```
void UE::NNE::RuntimeBasic::Private::FSliceLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 4757–4762

```
4759 Вызывает Serialization::Load(InOutOffset, InputSize, Data)
4760 Вызывает Serialization::Load(InOutOffset, SliceOffset, Data)
4761 Вызывает Serialization::Load(InOutOffset, SliceSize, Data)
```

<a id="sym-277419"></a>

## UE::NNE::RuntimeBasic::Private::FSliceLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4764 · function

```
void UE::NNE::RuntimeBasic::Private::FSliceLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 4764–4769

```
4766 Вызывает Serialization::Save(InOutOffset, InputSize, Data)
4767 Вызывает Serialization::Save(InOutOffset, SliceOffset, Data)
4768 Вызывает Serialization::Save(InOutOffset, SliceSize, Data)
```

<a id="sym-277420"></a>

## UE::NNE::RuntimeBasic::Private::FSliceLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4771 · function

```
void UE::NNE::RuntimeBasic::Private::FSliceLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 4771–4797

```
4781 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FSliceLayer::Evaluate)
4782 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
4783 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
4784 Вызывает check(Instance == nullptr)
4785 Вызывает check(SliceOffset + SliceSize <= InputBufferSize)
4786 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
4788 Вызывает OperatorCopy( OutputBuffer, InputBuffer + SliceOffset, BatchSize, SliceSize, OutputBufferStride, InputBufferStride)
4796 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277421"></a>

## UE::NNE::RuntimeBasic::Private::FResidualLayer::MakeInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4809 · function

```
TSharedPtr<ILayerInstance> UE::NNE::RuntimeBasic::Private::FResidualLayer::MakeInstance() const
```

Возвращает результат SubLayer->MakeInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4809–4809

```
4809 Возвращает SubLayer->MakeInstance()
```

<a id="sym-277422"></a>

## UE::NNE::RuntimeBasic::Private::FResidualLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4810 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FResidualLayer::GetLayerType() const
```

AST · строки 4810–4810

```
4810 Возвращает ELayerType::Residual
```

<a id="sym-277423"></a>

## UE::NNE::RuntimeBasic::Private::FResidualLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4811 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FResidualLayer::GetInputSize() const
```

AST · строки 4811–4811

```
4811 Возвращает InputOutputSize
```

<a id="sym-277424"></a>

## UE::NNE::RuntimeBasic::Private::FResidualLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4812 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FResidualLayer::GetOutputSize() const
```

AST · строки 4812–4812

```
4812 Возвращает InputOutputSize
```

<a id="sym-277425"></a>

## UE::NNE::RuntimeBasic::Private::FResidualLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4814 · function

```
void UE::NNE::RuntimeBasic::Private::FResidualLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 4814–4818

```
4816 Вызывает Serialization::Size(InOutOffset, InputOutputSize)
4817 Вызывает Serialization::Size(InOutOffset, SubLayer)
```

<a id="sym-277426"></a>

## UE::NNE::RuntimeBasic::Private::FResidualLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4820 · function

```
void UE::NNE::RuntimeBasic::Private::FResidualLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 4820–4824

```
4822 Вызывает Serialization::Load(InOutOffset, InputOutputSize, Data)
4823 Вызывает Serialization::Load(InOutOffset, SubLayer, Data)
```

<a id="sym-277427"></a>

## UE::NNE::RuntimeBasic::Private::FResidualLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4826 · function

```
void UE::NNE::RuntimeBasic::Private::FResidualLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 4826–4830

```
4828 Вызывает Serialization::Save(InOutOffset, InputOutputSize, Data)
4829 Вызывает Serialization::Save(InOutOffset, SubLayer, Data)
```

<a id="sym-277428"></a>

## UE::NNE::RuntimeBasic::Private::FResidualLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4832 · function

```
void UE::NNE::RuntimeBasic::Private::FResidualLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 4832–4867

```
4842 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FResidualLayer::Evaluate)
4843 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
4844 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
4846 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
4848 Вызывает SubLayer->Evaluate( Instance, OutputBuffer, InputBuffer, BatchSize, OutputBufferSize, InputBufferSize, OutputBufferStride, InputBufferStride)
4858 Вызывает OperatorAddInplace( OutputBuffer, InputBuffer, BatchSize, InputOutputSize, OutputBufferStride, InputBufferStride)
4866 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277429"></a>

## UE::NNE::RuntimeBasic::Private::FFiLMInstance::FFiLMInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4880 · prototype

```
UE::NNE::RuntimeBasic::Private::FFiLMInstance::FFiLMInstance(const FFiLMLayer & InFiLMLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277440)

<a id="sym-277430"></a>

## UE::NNE::RuntimeBasic::Private::FFiLMInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4882 · prototype

```
void UE::NNE::RuntimeBasic::Private::FFiLMInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277441)

<a id="sym-277431"></a>

## UE::NNE::RuntimeBasic::Private::FFiLMInstance::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4883 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FFiLMInstance::GetLayerType() const
```

AST · строки 4883–4883

```
4883 Возвращает ELayerType::FiLM
```

<a id="sym-277432"></a>

## UE::NNE::RuntimeBasic::Private::FFiLMLayer::MakeInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4895 · function

```
TSharedPtr<ILayerInstance> UE::NNE::RuntimeBasic::Private::FFiLMLayer::MakeInstance() const
```

AST · строки 4895–4895

```
4895 Возвращает MakeShared<FFiLMInstance>(*this)
```

<a id="sym-277433"></a>

## UE::NNE::RuntimeBasic::Private::FFiLMLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4896 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FFiLMLayer::GetLayerType() const
```

AST · строки 4896–4896

```
4896 Возвращает ELayerType::FiLM
```

<a id="sym-277434"></a>

## UE::NNE::RuntimeBasic::Private::FFiLMLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4897 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FFiLMLayer::GetInputSize() const
```

AST · строки 4897–4897

```
4897 Возвращает PrefixInputSize + ConditionInputSize
```

<a id="sym-277435"></a>

## UE::NNE::RuntimeBasic::Private::FFiLMLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4898 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FFiLMLayer::GetOutputSize() const
```

AST · строки 4898–4898

```
4898 Возвращает PostfixOutputSize
```

<a id="sym-277436"></a>

## UE::NNE::RuntimeBasic::Private::FFiLMLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4900 · function

```
void UE::NNE::RuntimeBasic::Private::FFiLMLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 4900–4911

```
4902 Вызывает Serialization::Size(InOutOffset, PrefixInputSize)
4903 Вызывает Serialization::Size(InOutOffset, PrefixOutputSize)
4904 Вызывает Serialization::Size(InOutOffset, ConditionInputSize)
4905 Вызывает Serialization::Size(InOutOffset, ConditionOutputSize)
4906 Вызывает Serialization::Size(InOutOffset, PostfixInputSize)
4907 Вызывает Serialization::Size(InOutOffset, PostfixOutputSize)
4908 Вызывает Serialization::Size(InOutOffset, PrefixLayer)
4909 Вызывает Serialization::Size(InOutOffset, ConditionLayer)
4910 Вызывает Serialization::Size(InOutOffset, PostfixLayer)
```

<a id="sym-277437"></a>

## UE::NNE::RuntimeBasic::Private::FFiLMLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4913 · function

```
void UE::NNE::RuntimeBasic::Private::FFiLMLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 4913–4924

```
4915 Вызывает Serialization::Load(InOutOffset, PrefixInputSize, Data)
4916 Вызывает Serialization::Load(InOutOffset, PrefixOutputSize, Data)
4917 Вызывает Serialization::Load(InOutOffset, ConditionInputSize, Data)
4918 Вызывает Serialization::Load(InOutOffset, ConditionOutputSize, Data)
4919 Вызывает Serialization::Load(InOutOffset, PostfixInputSize, Data)
4920 Вызывает Serialization::Load(InOutOffset, PostfixOutputSize, Data)
4921 Вызывает Serialization::Load(InOutOffset, PrefixLayer, Data)
4922 Вызывает Serialization::Load(InOutOffset, ConditionLayer, Data)
4923 Вызывает Serialization::Load(InOutOffset, PostfixLayer, Data)
```

<a id="sym-277438"></a>

## UE::NNE::RuntimeBasic::Private::FFiLMLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4926 · function

```
void UE::NNE::RuntimeBasic::Private::FFiLMLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 4926–4937

```
4928 Вызывает Serialization::Save(InOutOffset, PrefixInputSize, Data)
4929 Вызывает Serialization::Save(InOutOffset, PrefixOutputSize, Data)
4930 Вызывает Serialization::Save(InOutOffset, ConditionInputSize, Data)
4931 Вызывает Serialization::Save(InOutOffset, ConditionOutputSize, Data)
4932 Вызывает Serialization::Save(InOutOffset, PostfixInputSize, Data)
4933 Вызывает Serialization::Save(InOutOffset, PostfixOutputSize, Data)
4934 Вызывает Serialization::Save(InOutOffset, PrefixLayer, Data)
4935 Вызывает Serialization::Save(InOutOffset, ConditionLayer, Data)
4936 Вызывает Serialization::Save(InOutOffset, PostfixLayer, Data)
```

<a id="sym-277439"></a>

## UE::NNE::RuntimeBasic::Private::FFiLMLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 4939 · function

```
void UE::NNE::RuntimeBasic::Private::FFiLMLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 4939–4999

```
4949 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FFiLMLayer::Evaluate)
4950 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
4951 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
4952 Вызывает check(PrefixOutputSize * 2 == ConditionOutputSize)
4953 Вызывает check(PostfixInputSize == PrefixOutputSize)
4954 Вызывает check(Instance && Instance->GetLayerType() == GetLayerType())
4956 Объявляет — FFiLMInstance* FiLMInstance = StaticCast<FFiLMInstance*>(Instance);
4958 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
4960 Вызывает PrefixLayer->Evaluate( FiLMInstance->PrefixInstance.Get(), FiLMInstance->PrefixBuffer.GetData(), InputBuffer, BatchSize, PrefixOutputSize, PrefixInputSize, PrefixOutputSize, InputBufferStride)
4970 Вызывает ConditionLayer->Evaluate( FiLMInstance->ConditionInstance.Get(), FiLMInstance->ConditionBuffer.GetData(), InputBuffer + PrefixInputSize, BatchSize, ConditionOutputSize, ConditionInputSize, ConditionOutputSize, InputBufferStride)
4980 Вызывает OperatorLayerFiLM( FiLMInstance->PrefixBuffer.GetData(), FiLMInstance->ConditionBuffer.GetData(), BatchSize, PrefixOutputSize, PrefixOutputSize, ConditionOutputSize)
4988 Вызывает PostfixLayer->Evaluate( FiLMInstance->PostfixInstance.Get(), OutputBuffer, FiLMInstance->PrefixBuffer.GetData(), BatchSize, OutputBufferSize, PostfixInputSize, OutputBufferStride, PostfixInputSize)
4998 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277440"></a>

## UE::NNE::RuntimeBasic::Private::FFiLMInstance::FFiLMInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5013 · function

```
UE::NNE::RuntimeBasic::Private::FFiLMInstance::FFiLMInstance(const FFiLMLayer & InFiLMLayer)
```

AST · строки 5013–5019

```
5014 Инициализирует — : FiLMLayer(InFiLMLayer)
5016 Записывает в PrefixInstance значение InFiLMLayer.PrefixLayer->MakeInstance()
5017 Записывает в ConditionInstance значение InFiLMLayer.ConditionLayer->MakeInstance()
5018 Записывает в PostfixInstance значение InFiLMLayer.PostfixLayer->MakeInstance()
```

<a id="sym-277441"></a>

## UE::NNE::RuntimeBasic::Private::FFiLMInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5021 · function

```
void UE::NNE::RuntimeBasic::Private::FFiLMInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

AST · строки 5021–5031

```
5023 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FFiLMInstance::SetMaxBatchSize)
5025 Если (PrefixInstance)
5025   Вызывает PrefixInstance->SetMaxBatchSize(MaxBatchSize)
5026 Если (ConditionInstance)
5026   Вызывает ConditionInstance->SetMaxBatchSize(MaxBatchSize)
5027 Если (PostfixInstance)
5027   Вызывает PostfixInstance->SetMaxBatchSize(MaxBatchSize)
5029 Вызывает PrefixBuffer.SetNumUninitialized(MaxBatchSize * FiLMLayer.PrefixOutputSize, EAllowShrinking::No)
5030 Вызывает ConditionBuffer.SetNumUninitialized(MaxBatchSize * FiLMLayer.ConditionOutputSize, EAllowShrinking::No)
```

<a id="sym-277442"></a>

## UE::NNE::RuntimeBasic::Private::FGRUCellInstance::FGRUCellInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5040 · prototype

```
UE::NNE::RuntimeBasic::Private::FGRUCellInstance::FGRUCellInstance(const FGRUCellLayer & InGRUCellLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277453)

<a id="sym-277443"></a>

## UE::NNE::RuntimeBasic::Private::FGRUCellInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5042 · prototype

```
void UE::NNE::RuntimeBasic::Private::FGRUCellInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277454)

<a id="sym-277444"></a>

## UE::NNE::RuntimeBasic::Private::FGRUCellInstance::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5043 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FGRUCellInstance::GetLayerType() const
```

AST · строки 5043–5043

```
5043 Возвращает ELayerType::GRUCell
```

<a id="sym-277445"></a>

## UE::NNE::RuntimeBasic::Private::FGRUCellLayer::MakeInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5057 · function

```
TSharedPtr<ILayerInstance> UE::NNE::RuntimeBasic::Private::FGRUCellLayer::MakeInstance() const
```

AST · строки 5057–5057

```
5057 Возвращает MakeShared<FGRUCellInstance>(*this)
```

<a id="sym-277446"></a>

## UE::NNE::RuntimeBasic::Private::FGRUCellLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5058 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FGRUCellLayer::GetLayerType() const
```

AST · строки 5058–5058

```
5058 Возвращает ELayerType::GRUCell
```

<a id="sym-277447"></a>

## UE::NNE::RuntimeBasic::Private::FGRUCellLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5059 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FGRUCellLayer::GetInputSize() const
```

AST · строки 5059–5059

```
5059 Возвращает InputSize + OutputSize
```

<a id="sym-277448"></a>

## UE::NNE::RuntimeBasic::Private::FGRUCellLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5060 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FGRUCellLayer::GetOutputSize() const
```

AST · строки 5060–5060

```
5060 Возвращает OutputSize + OutputSize
```

<a id="sym-277449"></a>

## UE::NNE::RuntimeBasic::Private::FGRUCellLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5062 · function

```
void UE::NNE::RuntimeBasic::Private::FGRUCellLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 5062–5069

```
5064 Вызывает Serialization::Size(InOutOffset, InputSize)
5065 Вызывает Serialization::Size(InOutOffset, OutputSize)
5066 Вызывает Serialization::Size(InOutOffset, RememberLayer)
5067 Вызывает Serialization::Size(InOutOffset, UpdateLayer)
5068 Вызывает Serialization::Size(InOutOffset, ActivationLayer)
```

<a id="sym-277450"></a>

## UE::NNE::RuntimeBasic::Private::FGRUCellLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5071 · function

```
void UE::NNE::RuntimeBasic::Private::FGRUCellLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 5071–5078

```
5073 Вызывает Serialization::Load(InOutOffset, InputSize, Data)
5074 Вызывает Serialization::Load(InOutOffset, OutputSize, Data)
5075 Вызывает Serialization::Load(InOutOffset, RememberLayer, Data)
5076 Вызывает Serialization::Load(InOutOffset, UpdateLayer, Data)
5077 Вызывает Serialization::Load(InOutOffset, ActivationLayer, Data)
```

<a id="sym-277451"></a>

## UE::NNE::RuntimeBasic::Private::FGRUCellLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5080 · function

```
void UE::NNE::RuntimeBasic::Private::FGRUCellLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 5080–5087

```
5082 Вызывает Serialization::Save(InOutOffset, InputSize, Data)
5083 Вызывает Serialization::Save(InOutOffset, OutputSize, Data)
5084 Вызывает Serialization::Save(InOutOffset, RememberLayer, Data)
5085 Вызывает Serialization::Save(InOutOffset, UpdateLayer, Data)
5086 Вызывает Serialization::Save(InOutOffset, ActivationLayer, Data)
```

<a id="sym-277452"></a>

## UE::NNE::RuntimeBasic::Private::FGRUCellLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5089 · function

```
void UE::NNE::RuntimeBasic::Private::FGRUCellLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 5089–5173

```
5099 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FGRUCellLayer::Evaluate)
5100 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
5101 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
5102 Вызывает check(Instance && Instance->GetLayerType() == GetLayerType())
5104 Объявляет — FGRUCellInstance* GRUCellInstance = StaticCast<FGRUCellInstance*>(Instance);
5106 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
5110 Вызывает RememberLayer->Evaluate( GRUCellInstance->RememberInstance.Get(), GRUCellInstance->RememberGateBuffer.GetData(), InputBuffer, BatchSize, OutputSize, InputBufferSize, OutputSize, InputBufferStride)
5122 Вызывает UpdateLayer->Evaluate( GRUCellInstance->UpdateInstance.Get(), GRUCellInstance->UpdateGateBuffer.GetData(), InputBuffer, BatchSize, OutputSize, InputBufferSize, OutputSize, InputBufferStride)
5134 Вызывает OperatorGRUMaskInput( GRUCellInstance->InputMaskBuffer.GetData(), InputBuffer, GRUCellInstance->RememberGateBuffer.GetData(), BatchSize, OutputSize, InputSize, InputSize + OutputSize, InputBufferStride, OutputSize)
5147 Вызывает ActivationLayer->Evaluate( GRUCellInstance->ActivationInstance.Get(), GRUCellInstance->ActivationGateBuffer.GetData(), GRUCellInstance->InputMaskBuffer.GetData(), BatchSize, OutputSize, InputSize + OutputSize, OutputSize, InputSize + OutputSize)
5159 Вызывает OperatorGRUCellUpdateOutput( OutputBuffer, InputBuffer, GRUCellInstance->UpdateGateBuffer.GetData(), GRUCellInstance->ActivationGateBuffer.GetData(), BatchSize, OutputSize, InputSize, OutputBufferStride, InputBufferStride, OutputSize, OutputSize)
5172 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277453"></a>

## UE::NNE::RuntimeBasic::Private::FGRUCellInstance::FGRUCellInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5182 · function

```
UE::NNE::RuntimeBasic::Private::FGRUCellInstance::FGRUCellInstance(const FGRUCellLayer & InGRUCellLayer)
```

AST · строки 5182–5188

```
5183 Инициализирует — : GRUCellLayer(InGRUCellLayer)
5185 Записывает в RememberInstance значение GRUCellLayer.RememberLayer->MakeInstance()
5186 Записывает в UpdateInstance значение GRUCellLayer.UpdateLayer->MakeInstance()
5187 Записывает в ActivationInstance значение GRUCellLayer.ActivationLayer->MakeInstance()
```

<a id="sym-277454"></a>

## UE::NNE::RuntimeBasic::Private::FGRUCellInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5190 · function

```
void UE::NNE::RuntimeBasic::Private::FGRUCellInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

AST · строки 5190–5202

```
5192 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FGRUCellInstance::SetMaxBatchSize)
5194 Если (RememberInstance)
5194   Вызывает RememberInstance->SetMaxBatchSize(MaxBatchSize)
5195 Если (UpdateInstance)
5195   Вызывает UpdateInstance->SetMaxBatchSize(MaxBatchSize)
5196 Если (ActivationInstance)
5196   Вызывает ActivationInstance->SetMaxBatchSize(MaxBatchSize)
5198 Вызывает RememberGateBuffer.SetNumUninitialized(MaxBatchSize * GRUCellLayer.OutputSize, EAllowShrinking::No)
5199 Вызывает UpdateGateBuffer.SetNumUninitialized(MaxBatchSize * GRUCellLayer.OutputSize, EAllowShrinking::No)
5200 Вызывает ActivationGateBuffer.SetNumUninitialized(MaxBatchSize * GRUCellLayer.OutputSize, EAllowShrinking::No)
5201 Вызывает InputMaskBuffer.SetNumUninitialized(MaxBatchSize * (GRUCellLayer.InputSize + GRUCellLayer.OutputSize), EAllowShrinking::No)
```

<a id="sym-277455"></a>

## UE::NNE::RuntimeBasic::Private::FConv1dInstance::FConv1dInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5211 · prototype

```
UE::NNE::RuntimeBasic::Private::FConv1dInstance::FConv1dInstance(const FConv1dLayer & InConv1dLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277468)

<a id="sym-277456"></a>

## UE::NNE::RuntimeBasic::Private::FConv1dInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5213 · prototype

```
void UE::NNE::RuntimeBasic::Private::FConv1dInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277469)

<a id="sym-277457"></a>

## UE::NNE::RuntimeBasic::Private::FConv1dInstance::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5214 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FConv1dInstance::GetLayerType() const
```

AST · строки 5214–5214

```
5214 Возвращает ELayerType::Conv1d
```

<a id="sym-277458"></a>

## UE::NNE::RuntimeBasic::Private::FConv1dLayer::MakeInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5223 · function

```
TSharedPtr<ILayerInstance> UE::NNE::RuntimeBasic::Private::FConv1dLayer::MakeInstance() const
```

AST · строки 5223–5223

```
5223 Возвращает MakeShared<FConv1dInstance>(*this)
```

<a id="sym-277459"></a>

## UE::NNE::RuntimeBasic::Private::FConv1dLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5224 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FConv1dLayer::GetLayerType() const
```

AST · строки 5224–5224

```
5224 Возвращает ELayerType::Conv1d
```

<a id="sym-277460"></a>

## UE::NNE::RuntimeBasic::Private::FConv1dLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5225 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FConv1dLayer::GetInputSize() const
```

Возвращает результат SubLayer->GetInputSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5225–5225

```
5225 Возвращает SubLayer->GetInputSize()
```

<a id="sym-277461"></a>

## UE::NNE::RuntimeBasic::Private::FConv1dLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5226 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FConv1dLayer::GetOutputSize() const
```

AST · строки 5226–5230

```
5228 Объявляет — uint32 OutputLength = InputLength + 2 * Padding - KernelSize + 1;
5229 Возвращает OutputLength * OutChannels
```

<a id="sym-277462"></a>

## UE::NNE::RuntimeBasic::Private::FConv1dLayer::GetPaddingMode

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5231 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FConv1dLayer::GetPaddingMode() const
```

AST · строки 5231–5231

```
5231 Возвращает static_cast<uint32_t>(PaddingMode)
```

<a id="sym-277463"></a>

## UE::NNE::RuntimeBasic::Private::FConv1dLayer::SerializationLoadPaddingMode

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5233 · function

```
void UE::NNE::RuntimeBasic::Private::FConv1dLayer::SerializationLoadPaddingMode(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 5233–5238

```
5235 Объявляет — uint32 LoadedMode;
5236 Вызывает Serialization::Load(InOutOffset, LoadedMode, Data)
5237 Записывает в PaddingMode значение static_cast<FModelBuilder::EPaddingMode>(LoadedMode)
```

<a id="sym-277464"></a>

## UE::NNE::RuntimeBasic::Private::FConv1dLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5240 · function

```
void UE::NNE::RuntimeBasic::Private::FConv1dLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 5240–5251

```
5242 Вызывает Serialization::Size(InOutOffset, InputLength)
5243 Вызывает Serialization::Size(InOutOffset, InChannels)
5244 Вызывает Serialization::Size(InOutOffset, OutChannels)
5245 Вызывает Serialization::Size(InOutOffset, KernelSize)
5246 Вызывает Serialization::Size(InOutOffset, Padding)
5247 Вызывает Serialization::Size(InOutOffset, GetPaddingMode())
5248 Вызывает Serialization::Size(InOutOffset, Weights)
5249 Вызывает Serialization::Size(InOutOffset, Biases)
5250 Вызывает Serialization::Size(InOutOffset, SubLayer)
```

<a id="sym-277465"></a>

## UE::NNE::RuntimeBasic::Private::FConv1dLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5253 · function

```
void UE::NNE::RuntimeBasic::Private::FConv1dLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 5253–5264

```
5255 Вызывает Serialization::Load(InOutOffset, InputLength, Data)
5256 Вызывает Serialization::Load(InOutOffset, InChannels, Data)
5257 Вызывает Serialization::Load(InOutOffset, OutChannels, Data)
5258 Вызывает Serialization::Load(InOutOffset, KernelSize, Data)
5259 Вызывает Serialization::Load(InOutOffset, Padding, Data)
5260 Вызывает SerializationLoadPaddingMode(InOutOffset, Data)
5261 Вызывает Serialization::Load(InOutOffset, Weights, Data, KernelSize * InChannels * OutChannels)
5262 Вызывает Serialization::Load(InOutOffset, Biases, Data, OutChannels)
5263 Вызывает Serialization::Load(InOutOffset, SubLayer, Data)
```

<a id="sym-277466"></a>

## UE::NNE::RuntimeBasic::Private::FConv1dLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5266 · function

```
void UE::NNE::RuntimeBasic::Private::FConv1dLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 5266–5277

```
5268 Вызывает Serialization::Save(InOutOffset, InputLength, Data)
5269 Вызывает Serialization::Save(InOutOffset, InChannels, Data)
5270 Вызывает Serialization::Save(InOutOffset, OutChannels, Data)
5271 Вызывает Serialization::Save(InOutOffset, KernelSize, Data)
5272 Вызывает Serialization::Save(InOutOffset, Padding, Data)
5273 Вызывает Serialization::Save(InOutOffset, GetPaddingMode(), Data)
5274 Вызывает Serialization::Save(InOutOffset, Weights, Data)
5275 Вызывает Serialization::Save(InOutOffset, Biases, Data)
5276 Вызывает Serialization::Save(InOutOffset, SubLayer, Data)
```

<a id="sym-277467"></a>

## UE::NNE::RuntimeBasic::Private::FConv1dLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5279 · function

```
void UE::NNE::RuntimeBasic::Private::FConv1dLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 5279–5324

```
5289 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FConv1dLayer::Evaluate)
5290 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
5291 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
5292 Вызывает check(Instance && Instance->GetLayerType() == GetLayerType())
5294 Объявляет — FConv1dInstance* Conv1dLayerInstance = StaticCast<FConv1dInstance*>(Instance);
5296 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
5298 Вызывает SubLayer->Evaluate( Conv1dLayerInstance->SubLayerInstance.Get(), Conv1dLayerInstance->SubLayerOutputBuffer.GetData(), InputBuffer, BatchSize, SubLayer->GetOutputSize(), SubLayer->GetInputSize(), SubLayer->GetOutputSize(), SubLayer->GetInputSize())
5308 Вызывает OperatorConv1d( OutputBuffer, Conv1dLayerInstance->SubLayerOutputBuffer.GetData(), Weights.GetData(), Biases.GetData(), BatchSize, InChannels, OutChannels, InputLength, KernelSize, Padding, PaddingMode, OutputBufferStride, InputLength * InChannels)
5323 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277468"></a>

## UE::NNE::RuntimeBasic::Private::FConv1dInstance::FConv1dInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5331 · function

```
UE::NNE::RuntimeBasic::Private::FConv1dInstance::FConv1dInstance(const FConv1dLayer & InConv1dLayer)
```

AST · строки 5331–5334

```
5331 Инициализирует — : Conv1dLayer(InConv1dLayer)
5333 Записывает в SubLayerInstance значение Conv1dLayer.SubLayer->MakeInstance()
```

<a id="sym-277469"></a>

## UE::NNE::RuntimeBasic::Private::FConv1dInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5336 · function

```
void UE::NNE::RuntimeBasic::Private::FConv1dInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

AST · строки 5336–5341

```
5338 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FConv1dLayerInstance::SetMaxBatchSize)
5339 Вызывает SubLayerInstance->SetMaxBatchSize(MaxBatchSize)
5340 Вызывает SubLayerOutputBuffer.SetNumUninitialized(MaxBatchSize * Conv1dLayer.SubLayer->GetOutputSize(), EAllowShrinking::No)
```

<a id="sym-277470"></a>

## UE::NNE::RuntimeBasic::Private::FConv2dInstance::FConv2dInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5348 · prototype

```
UE::NNE::RuntimeBasic::Private::FConv2dInstance::FConv2dInstance(const FConv2dLayer & InConv2dLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277483)

<a id="sym-277471"></a>

## UE::NNE::RuntimeBasic::Private::FConv2dInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5350 · prototype

```
void UE::NNE::RuntimeBasic::Private::FConv2dInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277484)

<a id="sym-277472"></a>

## UE::NNE::RuntimeBasic::Private::FConv2dInstance::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5351 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FConv2dInstance::GetLayerType() const
```

AST · строки 5351–5351

```
5351 Возвращает ELayerType::Conv2d
```

<a id="sym-277473"></a>

## UE::NNE::RuntimeBasic::Private::FConv2dLayer::MakeInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5360 · function

```
TSharedPtr<ILayerInstance> UE::NNE::RuntimeBasic::Private::FConv2dLayer::MakeInstance() const
```

AST · строки 5360–5360

```
5360 Возвращает MakeShared<FConv2dInstance>(*this)
```

<a id="sym-277474"></a>

## UE::NNE::RuntimeBasic::Private::FConv2dLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5361 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FConv2dLayer::GetLayerType() const
```

AST · строки 5361–5361

```
5361 Возвращает ELayerType::Conv2d
```

<a id="sym-277475"></a>

## UE::NNE::RuntimeBasic::Private::FConv2dLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5362 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FConv2dLayer::GetInputSize() const
```

Возвращает результат SubLayer->GetInputSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5362–5362

```
5362 Возвращает SubLayer->GetInputSize()
```

<a id="sym-277476"></a>

## UE::NNE::RuntimeBasic::Private::FConv2dLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5363 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FConv2dLayer::GetOutputSize() const
```

AST · строки 5363–5368

```
5365 Объявляет — uint32 OutputHeight = (InputHeight + 2 * Padding - KernelSize) / Stride + 1;
5366 Объявляет — uint32 OutputWidth = (InputWidth + 2 * Padding - KernelSize) / Stride + 1;
5367 Возвращает OutputHeight * OutputWidth * OutChannels
```

<a id="sym-277477"></a>

## UE::NNE::RuntimeBasic::Private::FConv2dLayer::GetPaddingMode

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5369 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FConv2dLayer::GetPaddingMode() const
```

AST · строки 5369–5369

```
5369 Возвращает static_cast<uint32_t>(PaddingMode)
```

<a id="sym-277478"></a>

## UE::NNE::RuntimeBasic::Private::FConv2dLayer::SerializationLoadPaddingMode

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5371 · function

```
void UE::NNE::RuntimeBasic::Private::FConv2dLayer::SerializationLoadPaddingMode(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 5371–5376

```
5373 Объявляет — uint32 LoadedMode;
5374 Вызывает Serialization::Load(InOutOffset, LoadedMode, Data)
5375 Записывает в PaddingMode значение static_cast<FModelBuilder::EPaddingMode>(LoadedMode)
```

<a id="sym-277479"></a>

## UE::NNE::RuntimeBasic::Private::FConv2dLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5378 · function

```
void UE::NNE::RuntimeBasic::Private::FConv2dLayer::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 5378–5391

```
5380 Вызывает Serialization::Size(InOutOffset, InputHeight)
5381 Вызывает Serialization::Size(InOutOffset, InputWidth)
5382 Вызывает Serialization::Size(InOutOffset, InChannels)
5383 Вызывает Serialization::Size(InOutOffset, OutChannels)
5384 Вызывает Serialization::Size(InOutOffset, KernelSize)
5385 Вызывает Serialization::Size(InOutOffset, Stride)
5386 Вызывает Serialization::Size(InOutOffset, Padding)
5387 Вызывает Serialization::Size(InOutOffset, GetPaddingMode())
5388 Вызывает Serialization::Size(InOutOffset, Weights)
5389 Вызывает Serialization::Size(InOutOffset, Biases)
5390 Вызывает Serialization::Size(InOutOffset, SubLayer)
```

<a id="sym-277480"></a>

## UE::NNE::RuntimeBasic::Private::FConv2dLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5393 · function

```
void UE::NNE::RuntimeBasic::Private::FConv2dLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 5393–5406

```
5395 Вызывает Serialization::Load(InOutOffset, InputHeight, Data)
5396 Вызывает Serialization::Load(InOutOffset, InputWidth, Data)
5397 Вызывает Serialization::Load(InOutOffset, InChannels, Data)
5398 Вызывает Serialization::Load(InOutOffset, OutChannels, Data)
5399 Вызывает Serialization::Load(InOutOffset, KernelSize, Data)
5400 Вызывает Serialization::Load(InOutOffset, Stride, Data)
5401 Вызывает Serialization::Load(InOutOffset, Padding, Data)
5402 Вызывает SerializationLoadPaddingMode(InOutOffset, Data)
5403 Вызывает Serialization::Load(InOutOffset, Weights, Data, KernelSize * KernelSize * InChannels * OutChannels)
5404 Вызывает Serialization::Load(InOutOffset, Biases, Data, OutChannels)
5405 Вызывает Serialization::Load(InOutOffset, SubLayer, Data)
```

<a id="sym-277481"></a>

## UE::NNE::RuntimeBasic::Private::FConv2dLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5408 · function

```
void UE::NNE::RuntimeBasic::Private::FConv2dLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 5408–5421

```
5410 Вызывает Serialization::Save(InOutOffset, InputHeight, Data)
5411 Вызывает Serialization::Save(InOutOffset, InputWidth, Data)
5412 Вызывает Serialization::Save(InOutOffset, InChannels, Data)
5413 Вызывает Serialization::Save(InOutOffset, OutChannels, Data)
5414 Вызывает Serialization::Save(InOutOffset, KernelSize, Data)
5415 Вызывает Serialization::Save(InOutOffset, Stride, Data)
5416 Вызывает Serialization::Save(InOutOffset, Padding, Data)
5417 Вызывает Serialization::Save(InOutOffset, GetPaddingMode(), Data)
5418 Вызывает Serialization::Save(InOutOffset, Weights, Data)
5419 Вызывает Serialization::Save(InOutOffset, Biases, Data)
5420 Вызывает Serialization::Save(InOutOffset, SubLayer, Data)
```

<a id="sym-277482"></a>

## UE::NNE::RuntimeBasic::Private::FConv2dLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5423 · function

```
void UE::NNE::RuntimeBasic::Private::FConv2dLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 5423–5470

```
5433 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FConv2dLayer::Evaluate)
5434 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
5435 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
5436 Вызывает check(Instance && Instance->GetLayerType() == GetLayerType())
5438 Объявляет — FConv2dInstance* Conv2dLayerInstance = StaticCast<FConv2dInstance*>(Instance);
5440 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
5442 Вызывает SubLayer->Evaluate( Conv2dLayerInstance->SubLayerInstance.Get(), Conv2dLayerInstance->SubLayerOutputBuffer.GetData(), InputBuffer, BatchSize, SubLayer->GetOutputSize(), SubLayer->GetInputSize(), SubLayer->GetOutputSize(), SubLayer->GetInputSize())
5452 Вызывает OperatorConv2d( OutputBuffer, Conv2dLayerInstance->SubLayerOutputBuffer.GetData(), Weights.GetData(), Biases.GetData(), BatchSize, InChannels, OutChannels, InputHeight, InputWidth, KernelSize, Stride, Padding, PaddingMode, OutputBufferStride, InputHeight * InputWidth * InChannels)
5469 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277483"></a>

## UE::NNE::RuntimeBasic::Private::FConv2dInstance::FConv2dInstance

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5477 · function

```
UE::NNE::RuntimeBasic::Private::FConv2dInstance::FConv2dInstance(const FConv2dLayer & InConv2dLayer)
```

AST · строки 5477–5480

```
5477 Инициализирует — : Conv2dLayer(InConv2dLayer)
5479 Записывает в SubLayerInstance значение Conv2dLayer.SubLayer->MakeInstance()
```

<a id="sym-277484"></a>

## UE::NNE::RuntimeBasic::Private::FConv2dInstance::SetMaxBatchSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5482 · function

```
void UE::NNE::RuntimeBasic::Private::FConv2dInstance::SetMaxBatchSize(const uint32 MaxBatchSize)
```

AST · строки 5482–5487

```
5484 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FConv2dLayerInstance::SetMaxBatchSize)
5485 Вызывает SubLayerInstance->SetMaxBatchSize(MaxBatchSize)
5486 Вызывает SubLayerOutputBuffer.SetNumUninitialized(MaxBatchSize * Conv2dLayer.SubLayer->GetOutputSize(), EAllowShrinking::No)
```

<a id="sym-277485"></a>

## UE::NNE::RuntimeBasic::Private::FSoftmaxLayer::GetLayerType

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5493 · function

```
ELayerType UE::NNE::RuntimeBasic::Private::FSoftmaxLayer::GetLayerType() const
```

AST · строки 5493–5493

```
5493 Возвращает ELayerType::Softmax
```

<a id="sym-277486"></a>

## UE::NNE::RuntimeBasic::Private::FSoftmaxLayer::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5494 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FSoftmaxLayer::GetInputSize() const
```

AST · строки 5494–5494

```
5494 Возвращает InputOutputSize
```

<a id="sym-277487"></a>

## UE::NNE::RuntimeBasic::Private::FSoftmaxLayer::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5495 · function

```
uint32 UE::NNE::RuntimeBasic::Private::FSoftmaxLayer::GetOutputSize() const
```

AST · строки 5495–5495

```
5495 Возвращает InputOutputSize
```

<a id="sym-277488"></a>

## UE::NNE::RuntimeBasic::Private::FSoftmaxLayer::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5497 · function

```
void UE::NNE::RuntimeBasic::Private::FSoftmaxLayer::SerializationSize(uint64 & InOutOffset) const
```

Передаёт управление Serialization::Size с аргументами InOutOffset, InputOutputSize. Сам вызов записан как отдельная инструкция.

AST · строки 5497–5500

```
5499 Вызывает Serialization::Size(InOutOffset, InputOutputSize)
```

<a id="sym-277489"></a>

## UE::NNE::RuntimeBasic::Private::FSoftmaxLayer::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5502 · function

```
void UE::NNE::RuntimeBasic::Private::FSoftmaxLayer::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

Передаёт управление Serialization::Load с аргументами InOutOffset, InputOutputSize, Data. Сам вызов записан как отдельная инструкция.

AST · строки 5502–5505

```
5504 Вызывает Serialization::Load(InOutOffset, InputOutputSize, Data)
```

<a id="sym-277490"></a>

## UE::NNE::RuntimeBasic::Private::FSoftmaxLayer::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5507 · function

```
void UE::NNE::RuntimeBasic::Private::FSoftmaxLayer::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

Передаёт управление Serialization::Save с аргументами InOutOffset, InputOutputSize, Data. Сам вызов записан как отдельная инструкция.

AST · строки 5507–5510

```
5509 Вызывает Serialization::Save(InOutOffset, InputOutputSize, Data)
```

<a id="sym-277491"></a>

## UE::NNE::RuntimeBasic::Private::FSoftmaxLayer::Evaluate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5512 · function

```
void UE::NNE::RuntimeBasic::Private::FSoftmaxLayer::Evaluate(ILayerInstance * Instance,float * OutputBuffer,const float * InputBuffer,const uint32 BatchSize,const uint32 OutputBufferSize,const uint32 InputBufferSize,const uint32 OutputBufferStride,const uint32 InputBufferStride)
```

AST · строки 5512–5537

```
5522 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::Private::FSoftmaxLayer::Evaluate)
5523 Вызывает check(OutputBufferSize == GetOutputSize() && InputBufferSize == GetInputSize())
5524 Вызывает check(OutputBufferStride >= GetOutputSize() && InputBufferStride >= GetInputSize())
5525 Вызывает check(Instance == nullptr)
5526 Вызывает OperatorNanCheck(InputBuffer, BatchSize, InputBufferSize, InputBufferStride)
5528 Вызывает OperatorSoftmax( OutputBuffer, InputBuffer, BatchSize, InputOutputSize, OutputBufferStride, InputBufferStride)
5536 Вызывает OperatorNanCheck(OutputBuffer, BatchSize, OutputBufferSize, OutputBufferStride)
```

<a id="sym-277492"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Size

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5549 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Size(uint64 & InOutOffset,const TSharedPtr<ILayer> & InLayer)
```

AST · строки 5549–5553

```
5551 Вызывает Serialization::Size(InOutOffset, (uint32)InLayer->GetLayerType())
5552 Вызывает InLayer->SerializationSize(InOutOffset)
```

<a id="sym-277493"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Size

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5555 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Size(uint64 & InOutOffset,const TConstArrayView<TSharedPtr<ILayer>> InLayers)
```

AST · строки 5555–5558

```
5557 Перебор — for (const TSharedPtr<ILayer>& Layer : InLayers)
5557   Вызывает Serialization::Size(InOutOffset, Layer)
```

<a id="sym-277494"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Load

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5560 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Load(uint64 & InOutOffset,TSharedPtr<ILayer> & OutLayer,TConstArrayView<uint8> Data)
```

AST · строки 5560–5607

```
5562 Объявляет — uint32 LayerTypeId = (uint32)ELayerType::Invalid;
5563 Вызывает Serialization::Load(InOutOffset, LayerTypeId, Data)
5565 Вызывает checkf((ELayerType)LayerTypeId != ELayerType::Invalid, TEXT("Invalid Layer"))
5567 Если (OutLayer == nullptr || OutLayer->GetLayerType() != (ELayerType)LayerTypeId)
5569   Выбор ветви — switch ((ELayerType)LayerTypeId)
5571     Ветка ELayerType::Sequence
5571       Записывает в OutLayer значение MakeShared<FSequenceLayer>()
5571       Выходит из ближайшего цикла или switch — break;
5572     Ветка ELayerType::Normalize
5572       Записывает в OutLayer значение MakeShared<FNormalizeLayer>()
5572       Выходит из ближайшего цикла или switch — break;
5573     Ветка ELayerType::Denormalize
5573       Записывает в OutLayer значение MakeShared<FDenormalizeLayer>()
5573       Выходит из ближайшего цикла или switch — break;
5574     Ветка ELayerType::Linear
5574       Записывает в OutLayer значение MakeShared<FLinearLayer>()
5574       Выходит из ближайшего цикла или switch — break;
5575     Ветка ELayerType::CompressedLinear
5575       Записывает в OutLayer значение MakeShared<FCompressedLinearLayer>()
5575       Выходит из ближайшего цикла или switch — break;
5576     Ветка ELayerType::MultiLinear
5576       Записывает в OutLayer значение MakeShared<FMultiLinearLayer>()
5576       Выходит из ближайшего цикла или switch — break;
5577     Ветка ELayerType::ReLU
5577       Записывает в OutLayer значение MakeShared<FReLULayer>()
5577       Выходит из ближайшего цикла или switch — break;
5578     Ветка ELayerType::ELU
5578       Записывает в OutLayer значение MakeShared<FELULayer>()
5578       Выходит из ближайшего цикла или switch — break;
5579     Ветка ELayerType::TanH
5579       Записывает в OutLayer значение MakeShared<FTanHLayer>()
5579       Выходит из ближайшего цикла или switch — break;
5580     Ветка ELayerType::PReLU
5580       Записывает в OutLayer значение MakeShared<FPReLULayer>()
5580       Выходит из ближайшего цикла или switch — break;
5581     Ветка ELayerType::MemoryCell
5581       Записывает в OutLayer значение MakeShared<FMemoryCellLayer>()
5581       Выходит из ближайшего цикла или switch — break;
5582     Ветка ELayerType::Copy
5582       Записывает в OutLayer значение MakeShared<FCopyLayer>()
5582       Выходит из ближайшего цикла или switch — break;
5583     Ветка ELayerType::Concat
5583       Записывает в OutLayer значение MakeShared<FConcatLayer>()
5583       Выходит из ближайшего цикла или switch — break;
5584     Ветка ELayerType::Array
5584       Записывает в OutLayer значение MakeShared<FArrayLayer>()
5584       Выходит из ближайшего цикла или switch — break;
5585     Ветка ELayerType::AggregateSet
5585       Записывает в OutLayer значение MakeShared<FAggregateSetLayer>()
5585       Выходит из ближайшего цикла или switch — break;
5586     Ветка ELayerType::AggregateOrExclusive
5586       Записывает в OutLayer значение MakeShared<FAggregateOrExclusiveLayer>()
5586       Выходит из ближайшего цикла или switch — break;
5587     Ветка ELayerType::AggregateOrInclusive
5587       Записывает в OutLayer значение MakeShared<FAggregateOrInclusiveLayer>()
5587       Выходит из ближайшего цикла или switch — break;
5588     Ветка ELayerType::Clamp
5588       Записывает в OutLayer значение MakeShared<FClampLayer>()
5588       Выходит из ближайшего цикла или switch — break;
5589     Ветка ELayerType::SparseMixtureOfExperts
5589       Записывает в OutLayer значение MakeShared<FSparseMixtureOfExpertsLayer>()
5589       Выходит из ближайшего цикла или switch — break;
5590     Ветка ELayerType::GELU
5590       Записывает в OutLayer значение MakeShared<FGELULayer>()
5590       Выходит из ближайшего цикла или switch — break;
5591     Ветка ELayerType::LayerNorm
5591       Записывает в OutLayer значение MakeShared<FLayerNormLayer>()
5591       Выходит из ближайшего цикла или switch — break;
5592     Ветка ELayerType::LipschiztLinear
5592       Записывает в OutLayer значение MakeShared<FLipschiztLinearLayer>()
5592       Выходит из ближайшего цикла или switch — break;
5593     Ветка ELayerType::Tile
5593       Записывает в OutLayer значение MakeShared<FTileLayer>()
5593       Выходит из ближайшего цикла или switch — break;
5594     Ветка ELayerType::Spread
5594       Записывает в OutLayer значение MakeShared<FSpreadLayer>()
5594       Выходит из ближайшего цикла или switch — break;
5595     Ветка ELayerType::Slice
5595       Записывает в OutLayer значение MakeShared<FSliceLayer>()
5595       Выходит из ближайшего цикла или switch — break;
5596     Ветка ELayerType::Residual
5596       Записывает в OutLayer значение MakeShared<FResidualLayer>()
5596       Выходит из ближайшего цикла или switch — break;
5597     Ветка ELayerType::FiLM
5597       Записывает в OutLayer значение MakeShared<FFiLMLayer>()
5597       Выходит из ближайшего цикла или switch — break;
5598     Ветка ELayerType::GRUCell
5598       Записывает в OutLayer значение MakeShared<FGRUCellLayer>()
5598       Выходит из ближайшего цикла или switch — break;
5599     Ветка ELayerType::Conv1d
5599       Записывает в OutLayer значение MakeShared<FConv1dLayer>()
5599       Выходит из ближайшего цикла или switch — break;
5600     Ветка ELayerType::Conv2d
5600       Записывает в OutLayer значение MakeShared<FConv2dLayer>()
5600       Выходит из ближайшего цикла или switch — break;
5601     Ветка ELayerType::Softmax
5601       Записывает в OutLayer значение MakeShared<FSoftmaxLayer>()
5601       Выходит из ближайшего цикла или switch — break;
5602     Ветка default
5602       Вызывает checkf(false, TEXT("Unknown Layer Id %i"), LayerTypeId)
5606 Вызывает OutLayer->SerializationLoad(InOutOffset, Data)
```

<a id="sym-277495"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Load

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5609 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Load(uint64 & InOutOffset,TArrayView<TSharedPtr<ILayer>> OutLayers,TConstArrayView<uint8> Data)
```

AST · строки 5609–5612

```
5611 Перебор — for (TSharedPtr<ILayer>& Layer : OutLayers)
5611   Вызывает Serialization::Load(InOutOffset, Layer, Data)
```

<a id="sym-277496"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Save

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5614 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Save(uint64 & InOutOffset,const TSharedPtr<ILayer> & InLayer,TArrayView<uint8> Data)
```

AST · строки 5614–5618

```
5616 Вызывает Serialization::Save(InOutOffset, (uint32)InLayer->GetLayerType(), Data)
5617 Вызывает InLayer->SerializationSave(InOutOffset, Data)
```

<a id="sym-277497"></a>

## UE::NNE::RuntimeBasic::Private::Serialization::Save

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5620 · function

```
void UE::NNE::RuntimeBasic::Private::Serialization::Save(uint64 & InOutOffset,const TConstArrayView<TSharedPtr<ILayer>> InLayers,TArrayView<uint8> Data)
```

AST · строки 5620–5623

```
5622 Перебор — for (const TSharedPtr<ILayer>& Layer : InLayers)
5622   Вызывает Serialization::Save(InOutOffset, Layer, Data)
```

<a id="sym-277498"></a>

## UE::NNE::RuntimeBasic::FModelInstanceCPU::FModelInstanceCPU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5631 · function

```
UE::NNE::RuntimeBasic::FModelInstanceCPU::FModelInstanceCPU(const TSharedPtr<FModelCPU> & InModel)
```

AST · строки 5631–5641

```
5632 Инициализирует — : Model(InModel) , InputTensorDesc(FTensorDesc::Make(TEXT("Input"), FSymbolicTensorShape::Make({ -1, (int32)Model->Layer->GetInputSize() }), ENNETensorDataType::Float)) , OutputTensorDesc(FTensorDesc::Make(TEXT("Output"), FSymbolicTensorShape::Make({ -1, (int32)Model->Layer->GetOutputSize() }), ENNETensorDataType::Float)) , InputTensorShape(FTensorShape::Make({ 0, Model->Layer->GetInputSize() })) , OutputTensorShape(FTensorShape::Make({ 0, Model->Layer->GetOutputSize() })) , Instance(Model->Layer->MakeInstance()) , BatchSize(0) , InputSize(Model->Layer->GetInputSize()) , OutputSize(Model->Layer->GetOutputSize())
5641 Пустое тело функции.
```

<a id="sym-277499"></a>

## UE::NNE::RuntimeBasic::FModelInstanceCPU::SetInputTensorShapes

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5643 · function

```
FModelInstanceCPU::ESetInputTensorShapesStatus UE::NNE::RuntimeBasic::FModelInstanceCPU::SetInputTensorShapes(TConstArrayView<FTensorShape> InInputShapes)
```

AST · строки 5643–5681

```
5645 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::FModelInstanceCPU::SetInputTensorShapes)
5647 Если (!ensureMsgf(InInputShapes.Num() == 1, TEXT("Basic CPU Inference only supports single input tensor.")))
5649   Возвращает ESetInputTensorShapesStatus::Fail
5652 Объявляет — const FTensorShape& InputShape = InInputShapes[0];
5654 Если (!ensureMsgf(InputShape.Rank() == 2, TEXT("Basic CPU Inference only supports rank 2 input tensors.")))
5656   Возвращает ESetInputTensorShapesStatus::Fail
5659 Объявляет — const uint32 InputInputSize = InputShape.GetData()[1];
5661 Если (!ensureMsgf(InputInputSize == InputSize, TEXT("Input tensor shape does not match model input size. Got %i, expected %i."), InputInputSize, InputSize))
5663   Возвращает ESetInputTensorShapesStatus::Fail
5666 Объявляет — const uint32 InputBatchSize = InputShape.GetData()[0];
5668 Если (InputBatchSize != BatchSize)
5670   Записывает в BatchSize значение InputBatchSize
5671   Записывает в InputTensorShape значение FTensorShape::Make({ BatchSize, InputSize })
5672   Записывает в OutputTensorShape значение FTensorShape::Make({ BatchSize, OutputSize })
5674   Если (Instance)
5676     Вызывает Instance->SetMaxBatchSize(BatchSize)
5680 Возвращает ESetInputTensorShapesStatus::Ok
```

<a id="sym-277500"></a>

## UE::NNE::RuntimeBasic::FModelInstanceCPU::RunSync

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5683 · function

```
FModelInstanceCPU::ERunSyncStatus UE::NNE::RuntimeBasic::FModelInstanceCPU::RunSync(TConstArrayView<FTensorBindingCPU> InInputBindings,TConstArrayView<FTensorBindingCPU> InOutputBindings)
```

AST · строки 5683–5723

```
5685 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::FModelInstanceCPU::RunSync)
5687 Если (!ensureMsgf(BatchSize > 0, TEXT("SetInputTensorShapes must be run before RunSync")))
5689   Возвращает ERunSyncStatus::Fail
5692 Если (!ensureMsgf(InInputBindings.Num() == 1, TEXT("Basic CPU Inference only supports single input tensor.")))
5694   Возвращает ERunSyncStatus::Fail
5697 Если (!ensureMsgf(InOutputBindings.Num() == 1, TEXT("Basic CPU Inference only supports single output tensor.")))
5699   Возвращает ERunSyncStatus::Fail
5702 Если (!ensureMsgf(InInputBindings[0].SizeInBytes == BatchSize * InputSize * sizeof(float), TEXT("Incorrect Input Tensor Size")))
5704   Возвращает ERunSyncStatus::Fail
5707 Если (!ensureMsgf(InOutputBindings[0].SizeInBytes == BatchSize * OutputSize * sizeof(float), TEXT("Incorrect Output Tensor Size")))
5709   Возвращает ERunSyncStatus::Fail
5712 Вызывает Model->Layer->Evaluate( Instance.Get(), (float*)InOutputBindings[0].Data, (const float*)InInputBindings[0].Data, BatchSize, OutputSize, InputSize, OutputSize, InputSize)
5722 Возвращает ERunSyncStatus::Ok
```

<a id="sym-277501"></a>

## UE::NNE::RuntimeBasic::FModelCPU::CreateModelInstanceCPU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5728 · function

```
TSharedPtr<IModelInstanceCPU> UE::NNE::RuntimeBasic::FModelCPU::CreateModelInstanceCPU()
```

AST · строки 5728–5731

```
5730 Возвращает MakeShared<FModelInstanceCPU>(WeakThis.Pin())
```

<a id="sym-277502"></a>

## UE::NNE::RuntimeBasic::FModelCPU::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5733 · function

```
void UE::NNE::RuntimeBasic::FModelCPU::SerializationSize(uint64 & InOutOffset) const
```

AST · строки 5733–5741

```
5735 Вызывает checkf(InOutOffset % 64 == 0, TEXT("Model must be aligned to 64 bytes because there must be no padding before magic number."))
5738 Вызывает Private::Serialization::Size(InOutOffset, ModelMagicNumber)
5739 Вызывает Private::Serialization::Size(InOutOffset, ModelVersionNumber)
5740 Вызывает Private::Serialization::Size(InOutOffset, Layer)
```

<a id="sym-277503"></a>

## UE::NNE::RuntimeBasic::FModelCPU::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5743 · function

```
bool UE::NNE::RuntimeBasic::FModelCPU::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

AST · строки 5743–5769

```
5745 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::FModelCPU::SerializationLoad)
5747 Вызывает checkf(InOutOffset % 64 == 0, TEXT("Model must be aligned to 64 bytes because there must be no padding before magic number."))
5750 Объявляет — uint32 Magic = INDEX_NONE;
5751 Вызывает Private::Serialization::Load(InOutOffset, Magic, Data)
5752 Если (Magic != ModelMagicNumber)
5754   Вызывает UE_LOGF(LogNNERuntimeBasicCPU, Error, "Invalid Magic Number %i", Magic)
5755   Возвращает false
5758 Объявляет — uint32 Version = INDEX_NONE;
5759 Вызывает Private::Serialization::Load(InOutOffset, Version, Data)
5760 Если (Version != ModelVersionNumber)
5762   Вызывает UE_LOGF(LogNNERuntimeBasicCPU, Error, "Unsupported Version Number %i", Version)
5763   Возвращает false
5766 Вызывает Private::Serialization::Load(InOutOffset, Layer, Data)
5768 Возвращает true
```

<a id="sym-277504"></a>

## UE::NNE::RuntimeBasic::FModelCPU::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5771 · function

```
void UE::NNE::RuntimeBasic::FModelCPU::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

AST · строки 5771–5781

```
5773 Вызывает NNE_RUNTIME_BASIC_TRACE_SCOPE(NNE::RuntimeBasic::FModelCPU::SerializationSave)
5775 Вызывает checkf(InOutOffset % 64 == 0, TEXT("Model must be aligned to 64 bytes because there must be no padding before magic number."))
5778 Вызывает Private::Serialization::Save(InOutOffset, ModelMagicNumber, Data)
5779 Вызывает Private::Serialization::Save(InOutOffset, ModelVersionNumber, Data)
5780 Вызывает Private::Serialization::Save(InOutOffset, Layer, Data)
```

<a id="sym-277505"></a>

## UE::NNE::RuntimeBasic::Private::RngInt

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5789 · function

```
uint32 UE::NNE::RuntimeBasic::Private::RngInt(const uint32 State)
```

AST · строки 5789–5795

```
5791 Объявляет — uint32 X = State ^ 0xb74eaecf;
5792 Записывает в X значение ((X >> 16) ^ X) * 0x45d9f3b
5793 Записывает в X значение ((X >> 16) ^ X) * 0x45d9f3b
5794 Возвращает (X >> 16) ^ X
```

<a id="sym-277506"></a>

## UE::NNE::RuntimeBasic::Private::RngUniform

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5797 · function

```
float UE::NNE::RuntimeBasic::Private::RngUniform(const uint32 State)
```

AST · строки 5797–5803

```
5800 Объявляет — float Output;
5801 Записывает в *((uint32*)(&Output)) значение 0x3F800000U | (RngInt(State ^ 0x1c89a74a) >> 9)
5802 Возвращает Output - 1.0f
```

<a id="sym-277507"></a>

## UE::NNE::RuntimeBasic::Private::RngGaussian

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5805 · function

```
float UE::NNE::RuntimeBasic::Private::RngGaussian(const uint32 State)
```

AST · строки 5805–5808

```
5807 Возвращает FMath::Sqrt(-2.0f * FMath::Loge(FMath::Max(RngUniform(State ^ 0xe427d90b), UE_SMALL_NUMBER))) * FMath::Cos(RngUniform(State ^ 0xd5444566) * UE_TWO_PI)
```

<a id="sym-277508"></a>

## UE::NNE::RuntimeBasic::Private::RngUpdate

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5810 · function

```
void UE::NNE::RuntimeBasic::Private::RngUpdate(uint32 & State)
```

AST · строки 5810–5813

```
5812 Записывает в State значение RngInt(State ^ 0x0c32dd74)
```

<a id="sym-277509"></a>

## UE::NNE::RuntimeBasic::Private::RngClippedGaussian

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5815 · function

```
float UE::NNE::RuntimeBasic::Private::RngClippedGaussian(const uint32 State,const float Clip=10.0f)
```

AST · строки 5815–5818

```
5817 Возвращает FMath::Clamp(RngGaussian(State), -Clip, Clip)
```

<a id="sym-277510"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::FWeightInitializationSettings::FWeightInitializationSettings

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5822 · prototype

```
UE::NNE::RuntimeBasic::FModelBuilder::FWeightInitializationSettings::FWeightInitializationSettings()
```

Явное объявление · строки 5822–5822

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277511"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::FLinearLayerSettings::FLinearLayerSettings

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5823 · prototype

```
UE::NNE::RuntimeBasic::FModelBuilder::FLinearLayerSettings::FLinearLayerSettings()
```

Явное объявление · строки 5823–5823

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277512"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::FModelBuilder

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5825 · function

```
UE::NNE::RuntimeBasic::FModelBuilder::FModelBuilder(int32 Seed)
```

AST · строки 5825–5825

```
5825 Инициализирует — : Rng(Seed)
5825 Пустое тело функции.
```

<a id="sym-277513"></a>

## UE::NNE::RuntimeBasic::FModelBuilderElement::FModelBuilderElement

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5827 · prototype

```
UE::NNE::RuntimeBasic::FModelBuilderElement::FModelBuilderElement()
```

Явное объявление · строки 5827–5827

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277514"></a>

## UE::NNE::RuntimeBasic::FModelBuilderElement::FModelBuilderElement

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5828 · function

```
UE::NNE::RuntimeBasic::FModelBuilderElement::FModelBuilderElement(const TSharedPtr<Private::ILayer> & Ptr)
```

AST · строки 5828–5828

```
5828 Инициализирует — : Layer(Ptr)
5828 Пустое тело функции.
```

<a id="sym-277515"></a>

## UE::NNE::RuntimeBasic::FModelBuilderElement::~FModelBuilderElement

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5829 · prototype

```
UE::NNE::RuntimeBasic::FModelBuilderElement::~FModelBuilderElement()
```

Явное объявление · строки 5829–5829

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277516"></a>

## UE::NNE::RuntimeBasic::FModelBuilderElement::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5831 · function

```
int32 UE::NNE::RuntimeBasic::FModelBuilderElement::GetInputSize() const
```

AST · строки 5831–5835

```
5833 Вызывает check(Layer)
5834 Возвращает Layer->GetInputSize()
```

<a id="sym-277517"></a>

## UE::NNE::RuntimeBasic::FModelBuilderElement::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5837 · function

```
int32 UE::NNE::RuntimeBasic::FModelBuilderElement::GetOutputSize() const
```

AST · строки 5837–5841

```
5839 Вызывает check(Layer)
5840 Возвращает Layer->GetOutputSize()
```

<a id="sym-277518"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeLinear

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5843 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeLinear(const uint32 InputSize,const uint32 OutputSize,const TConstArrayView<float> Weights,const TConstArrayView<float> Biases)
```

AST · строки 5843–5859

```
5849 Вызывает check(Biases.Num() == OutputSize)
5850 Вызывает check(Weights.Num() == InputSize * OutputSize)
5852 Объявляет — const TSharedPtr<Private::FLinearLayer> LinearLayer = MakeShared<Private::FLinearLayer>();
5853 Записывает в LinearLayer->InputSize значение InputSize
5854 Записывает в LinearLayer->OutputSize значение OutputSize
5855 Записывает в LinearLayer->Biases значение Biases
5856 Записывает в LinearLayer->Weights значение Weights
5858 Возвращает StaticCastSharedPtr<Private::ILayer>(LinearLayer)
```

<a id="sym-277519"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeCompressedLinear

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5861 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeCompressedLinear(const uint32 InputSize,const uint32 OutputSize,const TConstArrayView<uint16> Weights,const TConstArrayView<float> WeightOffsets,const TConstArrayView<float> WeightScales,const TConstArrayView<float> Biases)
```

AST · строки 5861–5881

```
5869 Вызывает check(Biases.Num() == OutputSize)
5870 Вызывает check(Weights.Num() == InputSize * OutputSize)
5872 Объявляет — const TSharedPtr<Private::FCompressedLinearLayer> LinearLayer = MakeShared<Private::FCompressedLinearLayer>();
5873 Записывает в LinearLayer->InputSize значение InputSize
5874 Записывает в LinearLayer->OutputSize значение OutputSize
5875 Записывает в LinearLayer->WeightOffsets значение WeightOffsets
5876 Записывает в LinearLayer->WeightScales значение WeightScales
5877 Записывает в LinearLayer->Biases значение Biases
5878 Записывает в LinearLayer->Weights значение Weights
5880 Возвращает StaticCastSharedPtr<Private::ILayer>(LinearLayer)
```

<a id="sym-277520"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeLipschiztLinear

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5883 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeLipschiztLinear(const uint32 InputSize,const uint32 OutputSize,const TConstArrayView<float> Weights,const TConstArrayView<float> Biases)
```

AST · строки 5883–5899

```
5889 Вызывает check(Biases.Num() == OutputSize)
5890 Вызывает check(Weights.Num() == InputSize * OutputSize)
5892 Объявляет — const TSharedPtr<Private::FLipschiztLinearLayer> LipschiztLinearLayer = MakeShared<Private::FLipschiztLinearLayer>();
5893 Записывает в LipschiztLinearLayer->InputSize значение InputSize
5894 Записывает в LipschiztLinearLayer->OutputSize значение OutputSize
5895 Записывает в LipschiztLinearLayer->Biases значение Biases
5896 Записывает в LipschiztLinearLayer->Weights значение Weights
5898 Возвращает StaticCastSharedPtr<Private::ILayer>(LipschiztLinearLayer)
```

<a id="sym-277521"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeLinearLayer

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5901 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeLinearLayer(const uint32 InputSize,const uint32 OutputSize,const FLinearLayerSettings & Settings)
```

AST · строки 5901–5956

```
5906 Выбор ветви — switch (Settings.Type)
5908   Ветка ELinearLayerType::Normal
5910     Возвращает MakeLinear( InputSize, OutputSize, MakeInitialWeights(InputSize, OutputSize, Settings.WeightInitializationSettings), MakeInitialBiases(OutputSize, Settings.WeightInitializationSettings))
5917   Ветка ELinearLayerType::Compressed
5919     Объявляет — TArrayView<uint16> Weights;
5920     Объявляет — TArrayView<float> WeightOffsets;
5921     Объявляет — TArrayView<float> WeightScales;
5923     Вызывает MakeInitialCompressedWeights( Weights, WeightOffsets, WeightScales, InputSize, OutputSize, Settings.WeightInitializationSettings)
5931     Возвращает MakeCompressedLinear( InputSize, OutputSize, Weights, WeightOffsets, WeightScales, MakeInitialBiases(OutputSize, Settings.WeightInitializationSettings))
5940   Ветка ELinearLayerType::Lipschizt
5942     Возвращает MakeLipschiztLinear( InputSize, OutputSize, MakeInitialWeights(InputSize, OutputSize, Settings.WeightInitializationSettings), MakeInitialBiases(OutputSize, Settings.WeightInitializationSettings))
5949   Ветка default
5951     Вызывает checkNoEntry()
5952     Возвращает FModelBuilderElement()
```

<a id="sym-277522"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeMultiLinear

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5958 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeMultiLinear(const uint32 InputSize,const uint32 OutputSize,const uint32 BlockNum,const TConstArrayView<float> Weights,const TConstArrayView<float> Biases)
```

AST · строки 5958–5976

```
5965 Вызывает check(Biases.Num() == OutputSize * BlockNum)
5966 Вызывает check(Weights.Num() == InputSize * OutputSize * BlockNum)
5968 Объявляет — const TSharedPtr<Private::FMultiLinearLayer> MultiLinearLayer = MakeShared<Private::FMultiLinearLayer>();
5969 Записывает в MultiLinearLayer->InputSize значение InputSize
5970 Записывает в MultiLinearLayer->OutputSize значение OutputSize
5971 Записывает в MultiLinearLayer->BlockNum значение BlockNum
5972 Записывает в MultiLinearLayer->Biases значение Biases
5973 Записывает в MultiLinearLayer->Weights значение Weights
5975 Возвращает StaticCastSharedPtr<Private::ILayer>(MultiLinearLayer)
```

<a id="sym-277523"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeNormalize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5978 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeNormalize(const uint32 InputOutputSize,const TConstArrayView<float> Mean,const TConstArrayView<float> Std)
```

AST · строки 5978–5992

```
5983 Вызывает check(Mean.Num() == InputOutputSize)
5984 Вызывает check(Std.Num() == InputOutputSize)
5986 Объявляет — const TSharedPtr<Private::FNormalizeLayer> NormalizeLayer = MakeShared<Private::FNormalizeLayer>();
5987 Записывает в NormalizeLayer->InputOutputSize значение InputOutputSize
5988 Записывает в NormalizeLayer->Mean значение Mean
5989 Записывает в NormalizeLayer->Std значение Std
5991 Возвращает StaticCastSharedPtr<Private::ILayer>(NormalizeLayer)
```

<a id="sym-277524"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeDenormalize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 5994 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeDenormalize(const uint32 InputOutputSize,const TConstArrayView<float> Mean,const TConstArrayView<float> Std)
```

AST · строки 5994–6008

```
5999 Вызывает check(Mean.Num() == InputOutputSize)
6000 Вызывает check(Std.Num() == InputOutputSize)
6002 Объявляет — const TSharedPtr<Private::FDenormalizeLayer> DenormalizeLayer = MakeShared<Private::FDenormalizeLayer>();
6003 Записывает в DenormalizeLayer->InputOutputSize значение InputOutputSize
6004 Записывает в DenormalizeLayer->Mean значение Mean
6005 Записывает в DenormalizeLayer->Std значение Std
6007 Возвращает StaticCastSharedPtr<Private::ILayer>(DenormalizeLayer)
```

<a id="sym-277525"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeReLU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6010 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeReLU(const uint32 InputOutputSize)
```

AST · строки 6010–6015

```
6012 Объявляет — const TSharedPtr<Private::FReLULayer> Layer = MakeShared<Private::FReLULayer>();
6013 Записывает в Layer->InputOutputSize значение InputOutputSize
6014 Возвращает StaticCastSharedPtr<Private::ILayer>(Layer)
```

<a id="sym-277526"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeELU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6017 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeELU(const uint32 InputOutputSize)
```

AST · строки 6017–6022

```
6019 Объявляет — const TSharedPtr<Private::FELULayer> Layer = MakeShared<Private::FELULayer>();
6020 Записывает в Layer->InputOutputSize значение InputOutputSize
6021 Возвращает StaticCastSharedPtr<Private::ILayer>(Layer)
```

<a id="sym-277527"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeGELU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6024 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeGELU(const uint32 InputOutputSize)
```

AST · строки 6024–6029

```
6026 Объявляет — const TSharedPtr<Private::FGELULayer> Layer = MakeShared<Private::FGELULayer>();
6027 Записывает в Layer->InputOutputSize значение InputOutputSize
6028 Возвращает StaticCastSharedPtr<Private::ILayer>(Layer)
```

<a id="sym-277528"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeTanH

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6031 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeTanH(const uint32 InputOutputSize)
```

AST · строки 6031–6036

```
6033 Объявляет — const TSharedPtr<Private::FTanHLayer> Layer = MakeShared<Private::FTanHLayer>();
6034 Записывает в Layer->InputOutputSize значение InputOutputSize
6035 Возвращает StaticCastSharedPtr<Private::ILayer>(Layer)
```

<a id="sym-277529"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSoftmax

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6038 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeSoftmax(const uint32 InputOutputSize)
```

AST · строки 6038–6043

```
6040 Объявляет — const TSharedPtr<Private::FSoftmaxLayer> Layer = MakeShared<Private::FSoftmaxLayer>();
6041 Записывает в Layer->InputOutputSize значение InputOutputSize
6042 Возвращает StaticCastSharedPtr<Private::ILayer>(Layer)
```

<a id="sym-277530"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeCopy

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6045 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeCopy(const uint32 InputOutputSize)
```

AST · строки 6045–6050

```
6047 Объявляет — const TSharedPtr<Private::FCopyLayer> Layer = MakeShared<Private::FCopyLayer>();
6048 Записывает в Layer->InputOutputSize значение InputOutputSize
6049 Возвращает StaticCastSharedPtr<Private::ILayer>(Layer)
```

<a id="sym-277531"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSlice

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6052 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeSlice(const uint32 InputSize,const uint32 SliceOffset,const uint32 SliceSize)
```

AST · строки 6052–6061

```
6054 Вызывает check(SliceOffset + SliceSize <= InputSize)
6056 Объявляет — const TSharedPtr<Private::FSliceLayer> Layer = MakeShared<Private::FSliceLayer>();
6057 Записывает в Layer->InputSize значение InputSize
6058 Записывает в Layer->SliceOffset значение SliceOffset
6059 Записывает в Layer->SliceSize значение SliceSize
6060 Возвращает StaticCastSharedPtr<Private::ILayer>(Layer)
```

<a id="sym-277532"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeClamp

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6063 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeClamp(const uint32 InputOutputSize,const TConstArrayView<float> MinValues,const TConstArrayView<float> MaxValues)
```

AST · строки 6063–6073

```
6065 Вызывает check(MinValues.Num() == InputOutputSize)
6066 Вызывает check(MaxValues.Num() == InputOutputSize)
6068 Объявляет — const TSharedPtr<Private::FClampLayer> Layer = MakeShared<Private::FClampLayer>();
6069 Записывает в Layer->InputOutputSize значение InputOutputSize
6070 Записывает в Layer->MinValues значение MinValues
6071 Записывает в Layer->MaxValues значение MaxValues
6072 Возвращает StaticCastSharedPtr<Private::ILayer>(Layer)
```

<a id="sym-277533"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeActivation

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6075 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeActivation(const uint32 InputOutputSize,const EActivationFunction ActivationFunction)
```

AST · строки 6075–6087

```
6077 Выбор ветви — switch (ActivationFunction)
6079   Ветка EActivationFunction::ReLU
6079     Возвращает MakeReLU(InputOutputSize)
6080   Ветка EActivationFunction::ELU
6080     Возвращает MakeELU(InputOutputSize)
6081   Ветка EActivationFunction::TanH
6081     Возвращает MakeTanH(InputOutputSize)
6082   Ветка EActivationFunction::GELU
6082     Возвращает MakeGELU(InputOutputSize)
6083   Ветка default
6084     Вызывает checkf(false, TEXT("Unknown Activation Function"))
6085     Возвращает MakeReLU(InputOutputSize)
```

<a id="sym-277534"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakePReLU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6089 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakePReLU(const uint32 InputOutputSize,TConstArrayView<float> Alpha)
```

AST · строки 6089–6098

```
6091 Вызывает check(Alpha.Num() == InputOutputSize)
6093 Объявляет — const TSharedPtr<Private::FPReLULayer> ActivationLayer = MakeShared<Private::FPReLULayer>();
6094 Записывает в ActivationLayer->InputOutputSize значение InputOutputSize
6095 Записывает в ActivationLayer->Alpha значение Alpha
6097 Возвращает StaticCastSharedPtr<Private::ILayer>(ActivationLayer)
```

<a id="sym-277535"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSequence

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6100 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeSequence(const TConstArrayView<FModelBuilderElement> Elements)
```

AST · строки 6100–6118

```
6102 Объявляет — const TSharedPtr<Private::FSequenceLayer> SequenceLayer = MakeShared<Private::FSequenceLayer>();
6103 Вызывает SequenceLayer->Layers.Reserve(Elements.Num())
6105 Перебор — for (const FModelBuilderElement& Element : Elements)
6107   Вызывает SequenceLayer->Layers.Emplace(Element.Layer)
6110 Цикл — for (int32 LayerIdx = 1; LayerIdx < Elements.Num(); LayerIdx++)
6112   Объявляет — const int32 PrevLayerOutputSize = SequenceLayer->Layers[LayerIdx - 1]->GetOutputSize();
6113   Объявляет — const int32 NextLayerInputSize = SequenceLayer->Layers[LayerIdx - 0]->GetInputSize();
6114   Вызывает checkf(PrevLayerOutputSize == NextLayerInputSize, TEXT("Sequence Layer Dimensions don't match. Output %i vs Input %i."), PrevLayerOutputSize, NextLayerInputSize)
6117 Возвращает StaticCastSharedPtr<Private::ILayer>(SequenceLayer)
```

<a id="sym-277536"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeMLP

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6120 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeMLP(const uint32 InputSize,const uint32 OutputSize,const uint32 HiddenSize,const uint32 LayerNum,const EActivationFunction ActivationFunction,const bool bActivationOnFinalLayer,const FLinearLayerSettings & LinearLayerSettings)
```

AST · строки 6120–6153

```
6129 Вызывает check(LayerNum >= 1)
6132 Объявляет — const int32 TotalLayerNum = 2 * LayerNum - (bActivationOnFinalLayer ? 0 : 1);
6134 Объявляет — TArray<FModelBuilderElement, TInlineAllocator<32>> Layers;
6135 Вызывает Layers.Reserve(TotalLayerNum)
6137 Цикл — for (uint32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
6139   Объявляет — const uint32 LayerInputSize = LayerIdx == 0 ? InputSize : HiddenSize;
6140   Объявляет — const uint32 LayerOuputSize = LayerIdx == LayerNum - 1 ? OutputSize : HiddenSize;
6142   Вызывает Layers.Emplace(MakeLinearLayer(LayerInputSize, LayerOuputSize, LinearLayerSettings))
6144   Если (bActivationOnFinalLayer || LayerIdx != LayerNum - 1)
6146     Вызывает Layers.Emplace(MakeActivation(LayerOuputSize, ActivationFunction))
6150 Вызывает check(Layers.Num() == TotalLayerNum)
6152 Возвращает MakeSequence(Layers)
```

<a id="sym-277537"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeMLPWithLayerNorm

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6155 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeMLPWithLayerNorm(const uint32 InputSize,const uint32 OutputSize,const uint32 HiddenSize,const uint32 LayerNum,const EActivationFunction ActivationFunction,const bool bActivationOnFinalLayer,const FLinearLayerSettings & LinearLayerSettings)
```

AST · строки 6155–6197

```
6164 Вызывает check(LayerNum >= 1)
6168 Объявляет — const int32 TotalLayerNum = 2 * LayerNum - (bActivationOnFinalLayer ? 0 : 1) + LayerNum - 1;
6170 Объявляет — TArray<FModelBuilderElement, TInlineAllocator<32>> Layers;
6171 Вызывает Layers.Reserve(TotalLayerNum)
6173 Цикл — for (uint32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
6175   Объявляет — const uint32 LayerInputSize = LayerIdx == 0 ? InputSize : HiddenSize;
6176   Объявляет — const uint32 LayerOuputSize = LayerIdx == LayerNum - 1 ? OutputSize : HiddenSize;
6178   Вызывает Layers.Emplace(MakeLinearLayer(LayerInputSize, LayerOuputSize, LinearLayerSettings))
6180   Если (LayerIdx != LayerNum - 1)
6182     Вызывает Layers.Emplace(MakeLayerNorm( LayerOuputSize, MakeValuesZero(LayerOuputSize), MakeValuesOne(LayerOuputSize)))
6188   Если (bActivationOnFinalLayer || LayerIdx != LayerNum - 1)
6190     Вызывает Layers.Emplace(MakeActivation(LayerOuputSize, ActivationFunction))
6194 Вызывает check(Layers.Num() == TotalLayerNum)
6196 Возвращает MakeSequence(Layers)
```

<a id="sym-277538"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSkipMLP

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6199 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeSkipMLP(const uint32 InputSize,const uint32 OutputSize,const uint32 HiddenSize,const uint32 LayerNum,const EActivationFunction ActivationFunction,const bool bActivationOnFinalLayer,const FLinearLayerSettings & LinearLayerSettings)
```

AST · строки 6199–6256

```
6208 Вызывает check(LayerNum >= 2)
6210 Объявляет — const int32 TotalLayerNum = LayerNum;
6212 Объявляет — TArray<FModelBuilderElement, TInlineAllocator<32>> Layers;
6213 Вызывает Layers.Reserve(TotalLayerNum)
6215 Цикл — for (uint32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
6217   Если (LayerIdx == 0)
6219     Вызывает Layers.Emplace(MakeSpread({ MakeCopy(InputSize), MakeSequence({ MakeLinearLayer(InputSize, HiddenSize, LinearLayerSettings), MakeActivation(HiddenSize, ActivationFunction), }) }))
6227   Иначе
6227     Если (LayerIdx != LayerNum - 1)
6229       Вызывает Layers.Emplace(MakeSpread({ MakeSlice(InputSize + HiddenSize, 0, InputSize), MakeSequence({ MakeLinearLayer(InputSize + HiddenSize, HiddenSize, LinearLayerSettings), MakeActivation(HiddenSize, ActivationFunction), }) }))
6237     Иначе
6239       Если (bActivationOnFinalLayer)
6241         Вызывает Layers.Emplace(MakeSequence({ MakeLinearLayer(InputSize + HiddenSize, OutputSize, LinearLayerSettings), MakeActivation(OutputSize, ActivationFunction), }))
6246       Иначе
6248         Вызывает Layers.Emplace(MakeLinearLayer(InputSize + HiddenSize, OutputSize, LinearLayerSettings))
6253 Вызывает check(Layers.Num() == TotalLayerNum)
6255 Возвращает MakeSequence(Layers)
```

<a id="sym-277539"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSkipMLPWithLayerNorm

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6258 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeSkipMLPWithLayerNorm(const uint32 InputSize,const uint32 OutputSize,const uint32 HiddenSize,const uint32 LayerNum,const EActivationFunction ActivationFunction,const bool bActivationOnFinalLayer,const FLinearLayerSettings & LinearLayerSettings)
```

AST · строки 6258–6312

```
6267 Вызывает check(LayerNum >= 2)
6269 Объявляет — const int32 TotalLayerNum = LayerNum;
6271 Объявляет — TArray<FModelBuilderElement, TInlineAllocator<32>> Layers;
6272 Вызывает Layers.Reserve(TotalLayerNum)
6274 Цикл — for (uint32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
6276   Если (LayerIdx == 0)
6278     Вызывает Layers.Emplace(MakeSpread({ MakeCopy(InputSize), MakeLinearLayer(InputSize, HiddenSize, LinearLayerSettings) }))
6283   Иначе
6283     Если (LayerIdx != LayerNum - 1)
6285       Вызывает Layers.Emplace(MakeSpread({ MakeSlice(InputSize + HiddenSize, 0, InputSize), MakeSequence({ MakeLinearLayer(InputSize + HiddenSize, HiddenSize, LinearLayerSettings), MakeLayerNorm(HiddenSize, MakeValuesZero(HiddenSize), MakeValuesOne(HiddenSize)), MakeActivation(HiddenSize, ActivationFunction), }) }))
6294     Иначе
6296       Если (bActivationOnFinalLayer)
6298         Вызывает Layers.Emplace(MakeSequence({ MakeLinearLayer(InputSize + HiddenSize, OutputSize, LinearLayerSettings), MakeActivation(OutputSize, ActivationFunction) }))
6302       Иначе
6304         Вызывает Layers.Emplace(MakeLinearLayer(InputSize + HiddenSize, OutputSize, LinearLayerSettings))
6309 Вызывает check(Layers.Num() == TotalLayerNum)
6311 Возвращает MakeSequence(Layers)
```

<a id="sym-277540"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeResidualMLP

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6314 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeResidualMLP(const uint32 InputSize,const uint32 OutputSize,const uint32 HiddenSize,const uint32 LayerNum,const EActivationFunction ActivationFunction,const bool bActivationOnFinalLayer,const FLinearLayerSettings & LinearLayerSettings)
```

AST · строки 6314–6367

```
6323 Вызывает check(LayerNum >= 2)
6325 Объявляет — const int32 TotalLayerNum = LayerNum;
6327 Объявляет — TArray<FModelBuilderElement, TInlineAllocator<32>> Layers;
6328 Вызывает Layers.Reserve(TotalLayerNum)
6330 Цикл — for (uint32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
6332   Если (LayerIdx == 0)
6334     Вызывает Layers.Emplace( MakeSequence({ MakeLinearLayer(InputSize, HiddenSize, LinearLayerSettings), MakeActivation(HiddenSize, ActivationFunction), }))
6340   Иначе
6340     Если (LayerIdx != LayerNum - 1)
6342       Вызывает Layers.Emplace(MakeResidual( MakeSequence({ MakeLinearLayer(HiddenSize, HiddenSize, LinearLayerSettings), MakeActivation(HiddenSize, ActivationFunction), })))
6348     Иначе
6350       Если (bActivationOnFinalLayer)
6352         Вызывает Layers.Emplace(MakeSequence({ MakeLinearLayer(HiddenSize, OutputSize, LinearLayerSettings), MakeActivation(OutputSize, ActivationFunction), }))
6357       Иначе
6359         Вызывает Layers.Emplace(MakeLinearLayer(HiddenSize, OutputSize, LinearLayerSettings))
6364 Вызывает check(Layers.Num() == TotalLayerNum)
6366 Возвращает MakeSequence(Layers)
```

<a id="sym-277541"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeResidualMLPWithLayerNorm

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6369 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeResidualMLPWithLayerNorm(const uint32 InputSize,const uint32 OutputSize,const uint32 HiddenSize,const uint32 LayerNum,const EActivationFunction ActivationFunction,const bool bActivationOnFinalLayer,const FLinearLayerSettings & LinearLayerSettings)
```

AST · строки 6369–6422

```
6378 Вызывает check(LayerNum >= 2)
6380 Объявляет — const int32 TotalLayerNum = LayerNum;
6382 Объявляет — TArray<FModelBuilderElement, TInlineAllocator<32>> Layers;
6383 Вызывает Layers.Reserve(TotalLayerNum)
6385 Цикл — for (uint32 LayerIdx = 0; LayerIdx < LayerNum; LayerIdx++)
6387   Если (LayerIdx == 0)
6389     Вызывает Layers.Emplace( MakeSequence({ MakeLinearLayer(InputSize, HiddenSize, LinearLayerSettings), MakeActivation(HiddenSize, ActivationFunction), }))
6395   Иначе
6395     Если (LayerIdx != LayerNum - 1)
6397       Вызывает Layers.Emplace(MakeResidual( MakeSequence({ MakeLinearLayer(HiddenSize, HiddenSize, LinearLayerSettings), MakeLayerNorm(HiddenSize, MakeValuesZero(HiddenSize), MakeValuesOne(HiddenSize)), MakeActivation(HiddenSize, ActivationFunction), })))
6404     Иначе
6406       Если (bActivationOnFinalLayer)
6408         Вызывает Layers.Emplace(MakeSequence({ MakeLinearLayer(HiddenSize, OutputSize, LinearLayerSettings), MakeActivation(OutputSize, ActivationFunction) }))
6412       Иначе
6414         Вызывает Layers.Emplace(MakeLinearLayer(HiddenSize, OutputSize, LinearLayerSettings))
6419 Вызывает check(Layers.Num() == TotalLayerNum)
6421 Возвращает MakeSequence(Layers)
```

<a id="sym-277542"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeMemoryCell

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6424 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeMemoryCell(const uint32 InputNum,const uint32 OutputNum,const uint32 MemoryNum,const FModelBuilderElement & RememberLayer,const FModelBuilderElement & PassthroughLayer,const FModelBuilderElement & MemoryUpdateLayer,const FModelBuilderElement & OutputInputUpdateLayer,const FModelBuilderElement & OutputMemoryUpdateLayer)
```

AST · строки 6424–6456

```
6434 Вызывает check(RememberLayer.GetInputSize() == InputNum + MemoryNum)
6435 Вызывает check(RememberLayer.GetOutputSize() == MemoryNum)
6436 Вызывает check(PassthroughLayer.GetInputSize() == InputNum + MemoryNum)
6437 Вызывает check(PassthroughLayer.GetOutputSize() == OutputNum)
6438 Вызывает check(MemoryUpdateLayer.GetInputSize() == InputNum + MemoryNum)
6439 Вызывает check(MemoryUpdateLayer.GetOutputSize() == MemoryNum)
6440 Вызывает check(OutputInputUpdateLayer.GetInputSize() == InputNum + MemoryNum)
6441 Вызывает check(OutputInputUpdateLayer.GetOutputSize() == OutputNum)
6442 Вызывает check(OutputMemoryUpdateLayer.GetInputSize() == MemoryNum)
6443 Вызывает check(OutputMemoryUpdateLayer.GetOutputSize() == OutputNum)
6445 Объявляет — TSharedPtr<Private::FMemoryCellLayer> CellLayer = MakeShared<Private::FMemoryCellLayer>();
6446 Записывает в CellLayer->InputSize значение InputNum
6447 Записывает в CellLayer->OutputSize значение OutputNum
6448 Записывает в CellLayer->MemorySize значение MemoryNum
6449 Записывает в CellLayer->RememberLayer значение RememberLayer.Layer
6450 Записывает в CellLayer->PassthroughLayer значение PassthroughLayer.Layer
6451 Записывает в CellLayer->MemoryUpdateLayer значение MemoryUpdateLayer.Layer
6452 Записывает в CellLayer->OutputInputUpdateLayer значение OutputInputUpdateLayer.Layer
6453 Записывает в CellLayer->OutputMemoryUpdateLayer значение OutputMemoryUpdateLayer.Layer
6455 Возвращает StaticCastSharedPtr<Private::ILayer>(CellLayer)
```

<a id="sym-277543"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeMemoryCellLayer

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6458 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeMemoryCellLayer(const uint32 InputNum,const uint32 OutputNum,const uint32 MemoryNum,const FLinearLayerSettings & LinearLayerSettings)
```

AST · строки 6458–6473

```
6464 Возвращает MakeMemoryCell( InputNum, OutputNum, MemoryNum, MakeLinearLayer(InputNum + MemoryNum, MemoryNum, LinearLayerSettings), MakeLinearLayer(InputNum + MemoryNum, OutputNum, LinearLayerSettings), MakeLinearLayer(InputNum + MemoryNum, MemoryNum, LinearLayerSettings), MakeLinearLayer(InputNum + MemoryNum, OutputNum, LinearLayerSettings), MakeLinearLayer(MemoryNum, OutputNum, LinearLayerSettings))
```

<a id="sym-277544"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeGRUCell

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6476 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeGRUCell(const uint32 InputNum,const uint32 OutputNum,const FModelBuilderElement & RememberLayer,const FModelBuilderElement & UpdateLayer,const FModelBuilderElement & ActivationLayer)
```

AST · строки 6476–6498

```
6483 Вызывает check(RememberLayer.GetInputSize() == InputNum + OutputNum)
6484 Вызывает check(RememberLayer.GetOutputSize() == OutputNum)
6485 Вызывает check(UpdateLayer.GetInputSize() == InputNum + OutputNum)
6486 Вызывает check(UpdateLayer.GetOutputSize() == OutputNum)
6487 Вызывает check(ActivationLayer.GetInputSize() == InputNum + OutputNum)
6488 Вызывает check(ActivationLayer.GetOutputSize() == OutputNum)
6490 Объявляет — TSharedPtr<Private::FGRUCellLayer> CellLayer = MakeShared<Private::FGRUCellLayer>();
6491 Записывает в CellLayer->InputSize значение InputNum
6492 Записывает в CellLayer->OutputSize значение OutputNum
6493 Записывает в CellLayer->RememberLayer значение RememberLayer.Layer
6494 Записывает в CellLayer->UpdateLayer значение UpdateLayer.Layer
6495 Записывает в CellLayer->ActivationLayer значение ActivationLayer.Layer
6497 Возвращает StaticCastSharedPtr<Private::ILayer>(CellLayer)
```

<a id="sym-277545"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeGRUCellLayer

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6500 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeGRUCellLayer(const uint32 InputNum,const uint32 OutputNum,const FLinearLayerSettings & LinearLayerSettings)
```

AST · строки 6500–6511

```
6505 Возвращает MakeGRUCell( InputNum, OutputNum, MakeLinearLayer(InputNum + OutputNum, OutputNum, LinearLayerSettings), MakeLinearLayer(InputNum + OutputNum, OutputNum, LinearLayerSettings), MakeLinearLayer(InputNum + OutputNum, OutputNum, LinearLayerSettings))
```

<a id="sym-277546"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeMemoryBackbone

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6513 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeMemoryBackbone(const uint32 MemoryNum,const FModelBuilderElement & Prefix,const FModelBuilderElement & Cell,const FModelBuilderElement & Postfix)
```

AST · строки 6513–6533

```
6519 Вызывает check(Prefix.GetOutputSize() == Cell.GetInputSize() - MemoryNum)
6520 Вызывает check(Postfix.GetInputSize() == Cell.GetOutputSize() - MemoryNum)
6522 Возвращает MakeSequence({ MakeConcat({ Prefix, MakeCopy(MemoryNum) }), Cell, MakeConcat({ Postfix, MakeCopy(MemoryNum) }) })
```

<a id="sym-277547"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeConcat

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6535 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeConcat(const TConstArrayView<FModelBuilderElement> Elements)
```

AST · строки 6535–6552

```
6537 Объявляет — const int32 LayerNum = Elements.Num();
6539 Объявляет — const TSharedPtr<Private::FConcatLayer> ConcatLayer = MakeShared<Private::FConcatLayer>();
6540 Записывает в ConcatLayer->InputSizes значение MakeSizesLayerInputs(Elements)
6541 Записывает в ConcatLayer->OutputSizes значение MakeSizesLayerOutputs(Elements)
6542 Вызывает ConcatLayer->Layers.Reserve(LayerNum)
6544 Перебор — for (const FModelBuilderElement& Element : Elements)
6546   Вызывает ConcatLayer->Layers.Emplace(Element.Layer)
6549 Вызывает ConcatLayer->PostLoad()
6551 Возвращает StaticCastSharedPtr<Private::ILayer>(ConcatLayer)
```

<a id="sym-277548"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSpread

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6554 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeSpread(const TConstArrayView<FModelBuilderElement> Elements)
```

AST · строки 6554–6572

```
6556 Объявляет — const int32 LayerNum = Elements.Num();
6558 Объявляет — const TSharedPtr<Private::FSpreadLayer> SpreadLayer = MakeShared<Private::FSpreadLayer>();
6559 Записывает в SpreadLayer->InputSize значение LayerNum ? Elements[0].GetInputSize() : 0
6560 Записывает в SpreadLayer->OutputSizes значение MakeSizesLayerOutputs(Elements)
6561 Вызывает SpreadLayer->Layers.Reserve(LayerNum)
6563 Перебор — for (const FModelBuilderElement& Element : Elements)
6565   Вызывает check(SpreadLayer->InputSize == Element.GetInputSize())
6566   Вызывает SpreadLayer->Layers.Emplace(Element.Layer)
6569 Вызывает SpreadLayer->PostLoad()
6571 Возвращает StaticCastSharedPtr<Private::ILayer>(SpreadLayer)
```

<a id="sym-277549"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeArray

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6574 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeArray(const uint32 ElementNum,const FModelBuilderElement & SubLayer)
```

AST · строки 6574–6583

```
6576 Объявляет — const TSharedPtr<Private::FArrayLayer> ArrayLayer = MakeShared<Private::FArrayLayer>();
6577 Записывает в ArrayLayer->ElementNum значение ElementNum
6578 Записывает в ArrayLayer->ElementInputSize значение SubLayer.GetInputSize()
6579 Записывает в ArrayLayer->ElementOutputSize значение SubLayer.GetOutputSize()
6580 Записывает в ArrayLayer->SubLayer значение SubLayer.Layer
6582 Возвращает StaticCastSharedPtr<Private::ILayer>(ArrayLayer)
```

<a id="sym-277550"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeResidual

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6585 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeResidual(const FModelBuilderElement & SubLayer)
```

AST с фрагментами · строки 6585–6594

```
6587 Вызывает check(SubLayer.GetInputSize() == SubLayer.GetOutputSize())
6589 Объявляет — const TSharedPtr<Private::FResidualLayer> ResidualLayer = MakeShared<Private::FResidualLayer>();
6590 Записывает в ResidualLayer->InputOutputSize значение SubLayer.GetInputSize()
6591 Записывает в ResidualLayer->SubLayer значение SubLayer.Layer
6593 Возвращает StaticCastSharedPtr<Private::ILayer>(ResidualLayer)
```

<a id="sym-277551"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeAggregateSet

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6596 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeAggregateSet(const uint32 MaxElementNum,const uint32 OutputEncodingSize,const uint32 AttentionEncodingSize,const uint32 AttentionHeadNum,const FModelBuilderElement & SubLayer,const FModelBuilderElement & QueryLayer,const FModelBuilderElement & KeyLayer,const FModelBuilderElement & ValueLayer)
```

AST · строки 6596–6626

```
6606 Вызывает check(SubLayer.GetOutputSize() == QueryLayer.GetInputSize())
6607 Вызывает check(SubLayer.GetOutputSize() == KeyLayer.GetInputSize())
6608 Вызывает check(SubLayer.GetOutputSize() == ValueLayer.GetInputSize())
6609 Вызывает check(QueryLayer.GetOutputSize() == AttentionHeadNum * AttentionEncodingSize)
6610 Вызывает check(KeyLayer.GetOutputSize() == AttentionHeadNum * AttentionEncodingSize)
6611 Вызывает check(ValueLayer.GetOutputSize() == AttentionHeadNum * OutputEncodingSize)
6613 Объявляет — const TSharedPtr<Private::FAggregateSetLayer> SetLayer = MakeShared<Private::FAggregateSetLayer>();
6614 Записывает в SetLayer->MaxElementNum значение MaxElementNum
6615 Записывает в SetLayer->ElementInputSize значение SubLayer.GetInputSize()
6616 Записывает в SetLayer->ElementOutputSize значение SubLayer.GetOutputSize()
6617 Записывает в SetLayer->OutputEncodingSize значение OutputEncodingSize
6618 Записывает в SetLayer->AttentionEncodingSize значение AttentionEncodingSize
6619 Записывает в SetLayer->AttentionHeadNum значение AttentionHeadNum
6620 Записывает в SetLayer->SubLayer значение SubLayer.Layer
6621 Записывает в SetLayer->QueryLayer значение QueryLayer.Layer
6622 Записывает в SetLayer->KeyLayer значение KeyLayer.Layer
6623 Записывает в SetLayer->ValueLayer значение ValueLayer.Layer
6625 Возвращает StaticCastSharedPtr<Private::ILayer>(SetLayer)
```

<a id="sym-277552"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeAggregateOrExclusive

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6628 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeAggregateOrExclusive(const uint32 OutputEncodingSize,const TConstArrayView<FModelBuilderElement> SubLayers,const TConstArrayView<FModelBuilderElement> Encoders)
```

AST · строки 6628–6658

```
6633 Вызывает check(SubLayers.Num() == Encoders.Num())
6635 Объявляет — const int32 SubLayerNum = SubLayers.Num();
6636 Цикл — for (int32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
6638   Вызывает check(SubLayers[SubLayerIdx].GetOutputSize() == Encoders[SubLayerIdx].GetInputSize())
6639   Вызывает check(Encoders[SubLayerIdx].GetOutputSize() == OutputEncodingSize)
6642 Объявляет — const TSharedPtr<Private::FAggregateOrExclusiveLayer> OrExclusiveLayer = MakeShared<Private::FAggregateOrExclusiveLayer>();
6643 Записывает в OrExclusiveLayer->OutputEncodingSize значение OutputEncodingSize
6644 Записывает в OrExclusiveLayer->SubLayerInputSizes значение MakeSizesLayerInputs(SubLayers)
6645 Записывает в OrExclusiveLayer->SubLayerOutputSizes значение MakeSizesLayerOutputs(SubLayers)
6646 Вызывает OrExclusiveLayer->SubLayers.Reserve(SubLayerNum)
6647 Вызывает OrExclusiveLayer->Encoders.Reserve(SubLayerNum)
6649 Цикл — for (int32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
6651   Вызывает OrExclusiveLayer->SubLayers.Add(SubLayers[SubLayerIdx].Layer)
6652   Вызывает OrExclusiveLayer->Encoders.Add(Encoders[SubLayerIdx].Layer)
6655 Вызывает OrExclusiveLayer->PostLoad()
6657 Возвращает StaticCastSharedPtr<Private::ILayer>(OrExclusiveLayer)
```

<a id="sym-277553"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeAggregateOrInclusive

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6660 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeAggregateOrInclusive(const uint32 OutputEncodingSize,const uint32 AttentionEncodingSize,const uint32 AttentionHeadNum,const TConstArrayView<FModelBuilderElement> SubLayers,const TConstArrayView<FModelBuilderElement> QueryLayers,const TConstArrayView<FModelBuilderElement> KeyLayers,const TConstArrayView<FModelBuilderElement> ValueLayers)
```

AST · строки 6660–6706

```
6669 Вызывает check(SubLayers.Num() == QueryLayers.Num())
6670 Вызывает check(SubLayers.Num() == KeyLayers.Num())
6671 Вызывает check(SubLayers.Num() == ValueLayers.Num())
6673 Объявляет — const int32 SubLayerNum = SubLayers.Num();
6674 Цикл — for (int32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
6676   Вызывает check(SubLayers[SubLayerIdx].GetOutputSize() == QueryLayers[SubLayerIdx].GetInputSize())
6677   Вызывает check(SubLayers[SubLayerIdx].GetOutputSize() == KeyLayers[SubLayerIdx].GetInputSize())
6678   Вызывает check(SubLayers[SubLayerIdx].GetOutputSize() == ValueLayers[SubLayerIdx].GetInputSize())
6679   Вызывает check(QueryLayers[SubLayerIdx].GetOutputSize() == AttentionHeadNum * AttentionEncodingSize)
6680   Вызывает check(KeyLayers[SubLayerIdx].GetOutputSize() == AttentionHeadNum * AttentionEncodingSize)
6681   Вызывает check(ValueLayers[SubLayerIdx].GetOutputSize() == AttentionHeadNum * OutputEncodingSize)
6684 Объявляет — const TSharedPtr<Private::FAggregateOrInclusiveLayer> OrInclusiveLayer = MakeShared<Private::FAggregateOrInclusiveLayer>();
6685 Записывает в OrInclusiveLayer->OutputEncodingSize значение OutputEncodingSize
6686 Записывает в OrInclusiveLayer->AttentionEncodingSize значение AttentionEncodingSize
6687 Записывает в OrInclusiveLayer->AttentionHeadNum значение AttentionHeadNum
6688 Записывает в OrInclusiveLayer->SubLayerInputSizes значение MakeSizesLayerInputs(SubLayers)
6689 Записывает в OrInclusiveLayer->SubLayerOutputSizes значение MakeSizesLayerOutputs(SubLayers)
6690 Вызывает OrInclusiveLayer->SubLayers.Reserve(SubLayerNum)
6691 Вызывает OrInclusiveLayer->QueryLayers.Reserve(SubLayerNum)
6692 Вызывает OrInclusiveLayer->KeyLayers.Reserve(SubLayerNum)
6693 Вызывает OrInclusiveLayer->ValueLayers.Reserve(SubLayerNum)
6695 Цикл — for (int32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
6697   Вызывает OrInclusiveLayer->SubLayers.Add(SubLayers[SubLayerIdx].Layer)
6698   Вызывает OrInclusiveLayer->QueryLayers.Add(QueryLayers[SubLayerIdx].Layer)
6699   Вызывает OrInclusiveLayer->KeyLayers.Add(KeyLayers[SubLayerIdx].Layer)
6700   Вызывает OrInclusiveLayer->ValueLayers.Add(ValueLayers[SubLayerIdx].Layer)
6703 Вызывает OrInclusiveLayer->PostLoad()
6705 Возвращает StaticCastSharedPtr<Private::ILayer>(OrInclusiveLayer)
```

<a id="sym-277554"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSparseMixtureOfExperts

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6708 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeSparseMixtureOfExperts(const uint32 InputNum,const uint32 OutputNum,const FModelBuilderElement & GatingLayer,const TConstArrayView<FModelBuilderElement> SubLayers)
```

AST · строки 6708–6736

```
6714 Вызывает check(GatingLayer.GetInputSize() == InputNum)
6715 Вызывает check(GatingLayer.GetOutputSize() == SubLayers.Num())
6717 Объявляет — const int32 SubLayerNum = SubLayers.Num();
6718 Цикл — for (int32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
6720   Вызывает check(SubLayers[SubLayerIdx].GetInputSize() == InputNum)
6721   Вызывает check(SubLayers[SubLayerIdx].GetOutputSize() == OutputNum)
6724 Объявляет — const TSharedPtr<Private::FSparseMixtureOfExpertsLayer> SparseMixtureOfExpertsLayer = MakeShared<Private::FSparseMixtureOfExpertsLayer>();
6725 Записывает в SparseMixtureOfExpertsLayer->InputSize значение InputNum
6726 Записывает в SparseMixtureOfExpertsLayer->OutputSize значение OutputNum
6727 Записывает в SparseMixtureOfExpertsLayer->GatingLayer значение GatingLayer.Layer
6728 Вызывает SparseMixtureOfExpertsLayer->SubLayers.Reserve(SubLayers.Num())
6730 Цикл — for (int32 SubLayerIdx = 0; SubLayerIdx < SubLayerNum; SubLayerIdx++)
6732   Вызывает SparseMixtureOfExpertsLayer->SubLayers.Add(SubLayers[SubLayerIdx].Layer)
6735 Возвращает StaticCastSharedPtr<Private::ILayer>(SparseMixtureOfExpertsLayer)
```

<a id="sym-277555"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeLayerNorm

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6738 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeLayerNorm(const uint32 InputOutputSize,const TConstArrayView<float> Offsets,const TConstArrayView<float> Scales,const float Epsilon)
```

AST · строки 6738–6754

```
6744 Вызывает check(Offsets.Num() == InputOutputSize)
6745 Вызывает check(Scales.Num() == InputOutputSize)
6747 Объявляет — const TSharedPtr<Private::FLayerNormLayer> LayerNormLayer = MakeShared<Private::FLayerNormLayer>();
6748 Записывает в LayerNormLayer->InputOutputSize значение InputOutputSize
6749 Записывает в LayerNormLayer->Offset значение Offsets
6750 Записывает в LayerNormLayer->Scale значение Scales
6751 Записывает в LayerNormLayer->Epsilon значение Epsilon
6753 Возвращает StaticCastSharedPtr<Private::ILayer>(LayerNormLayer)
```

<a id="sym-277556"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeTile

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6756 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeTile(const uint32 InputSize,const uint32 Repeats)
```

AST · строки 6756–6762

```
6758 Объявляет — const TSharedPtr<Private::FTileLayer> Layer = MakeShared<Private::FTileLayer>();
6759 Записывает в Layer->InputSize значение InputSize
6760 Записывает в Layer->Repeats значение Repeats
6761 Возвращает StaticCastSharedPtr<Private::ILayer>(Layer)
```

<a id="sym-277557"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeFiLMNetwork

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6764 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeFiLMNetwork(const FModelBuilderElement & Prefix,const FModelBuilderElement & Condition,const FModelBuilderElement & Postfix)
```

AST · строки 6764–6783

```
6769 Вызывает check(Prefix.GetOutputSize() * 2 == Condition.GetOutputSize())
6770 Вызывает check(Prefix.GetOutputSize() == Postfix.GetInputSize())
6772 Объявляет — const TSharedPtr<Private::FFiLMLayer> Layer = MakeShared<Private::FFiLMLayer>();
6773 Записывает в Layer->PrefixInputSize значение Prefix.GetInputSize()
6774 Записывает в Layer->PrefixOutputSize значение Prefix.GetOutputSize()
6775 Записывает в Layer->ConditionInputSize значение Condition.GetInputSize()
6776 Записывает в Layer->ConditionOutputSize значение Condition.GetOutputSize()
6777 Записывает в Layer->PostfixInputSize значение Postfix.GetInputSize()
6778 Записывает в Layer->PostfixOutputSize значение Postfix.GetOutputSize()
6779 Записывает в Layer->PrefixLayer значение Prefix.Layer
6780 Записывает в Layer->ConditionLayer значение Condition.Layer
6781 Записывает в Layer->PostfixLayer значение Postfix.Layer
6782 Возвращает StaticCastSharedPtr<Private::ILayer>(Layer)
```

<a id="sym-277558"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeConv1d

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6785 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeConv1d(const uint32 InputLength,const uint32 InChannels,const uint32 OutChannels,const uint32 KernelSize,const uint32 Padding,const EPaddingMode PaddingMode,const TConstArrayView<float> Weights,const TConstArrayView<float> Biases,const FModelBuilderElement & SubLayer)
```

AST · строки 6785–6811

```
6796 Вызывает check(Weights.Num() == InChannels * OutChannels * KernelSize)
6797 Вызывает check(Biases.Num() == OutChannels)
6799 Объявляет — const TSharedPtr<Private::FConv1dLayer> Conv1dLayer = MakeShared<Private::FConv1dLayer>();
6800 Записывает в Conv1dLayer->InputLength значение InputLength
6801 Записывает в Conv1dLayer->InChannels значение InChannels
6802 Записывает в Conv1dLayer->OutChannels значение OutChannels
6803 Записывает в Conv1dLayer->KernelSize значение KernelSize
6804 Записывает в Conv1dLayer->Padding значение Padding
6805 Записывает в Conv1dLayer->PaddingMode значение PaddingMode
6806 Записывает в Conv1dLayer->Weights значение Weights
6807 Записывает в Conv1dLayer->Biases значение Biases
6808 Записывает в Conv1dLayer->SubLayer значение SubLayer.Layer
6810 Возвращает StaticCastSharedPtr<Private::ILayer>(Conv1dLayer)
```

<a id="sym-277559"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeConv2d

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6813 · function

```
FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeConv2d(const uint32 InputHeight,const uint32 InputWidth,const uint32 InChannels,const uint32 OutChannels,const uint32 KernelSize,const uint32 Stride,const uint32 Padding,const EPaddingMode PaddingMode,const TConstArrayView<float> Weights,const TConstArrayView<float> Biases,const FModelBuilderElement & SubLayer)
```

AST · строки 6813–6843

```
6826 Вызывает check(Weights.Num() == InChannels * OutChannels * KernelSize * KernelSize)
6827 Вызывает check(Biases.Num() == OutChannels)
6829 Объявляет — const TSharedPtr<Private::FConv2dLayer> Conv2dLayer = MakeShared<Private::FConv2dLayer>();
6830 Записывает в Conv2dLayer->InputHeight значение InputHeight
6831 Записывает в Conv2dLayer->InputWidth значение InputWidth
6832 Записывает в Conv2dLayer->InChannels значение InChannels
6833 Записывает в Conv2dLayer->OutChannels значение OutChannels
6834 Записывает в Conv2dLayer->KernelSize значение KernelSize
6835 Записывает в Conv2dLayer->Stride значение Stride
6836 Записывает в Conv2dLayer->Padding значение Padding
6837 Записывает в Conv2dLayer->PaddingMode значение PaddingMode
6838 Записывает в Conv2dLayer->Weights значение Weights
6839 Записывает в Conv2dLayer->Biases значение Biases
6840 Записывает в Conv2dLayer->SubLayer значение SubLayer.Layer
6842 Возвращает StaticCastSharedPtr<Private::ILayer>(Conv2dLayer)
```

<a id="sym-277560"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::Reset

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6845 · function

```
void UE::NNE::RuntimeBasic::FModelBuilder::Reset()
```

AST · строки 6845–6851

```
6847 Записывает в Rng значение RngInitialState
6848 Вызывает WeightsPool.Empty()
6849 Вызывает CompressedWeightsPool.Empty()
6850 Вызывает SizesPool.Empty()
```

<a id="sym-277561"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::GetWriteByteNum

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6853 · function

```
uint64 UE::NNE::RuntimeBasic::FModelBuilder::GetWriteByteNum(const FModelBuilderElement & Element) const
```

AST · строки 6853–6861

```
6855 Объявляет — FModelCPU Model;
6856 Записывает в Model.Layer значение Element.Layer
6858 Объявляет — uint64 Offset = 0;
6859 Вызывает Model.SerializationSize(Offset)
6860 Возвращает Offset
```

<a id="sym-277562"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::WriteFileData

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6863 · function

```
void UE::NNE::RuntimeBasic::FModelBuilder::WriteFileData(TArrayView<uint8> OutBytes,uint32 & OutInputSize,uint32 & OutOutputSize,const FModelBuilderElement & Element) const
```

AST · строки 6863–6879

```
6865 Вызывает check((uint64)OutBytes.Num() == GetWriteByteNum(Element))
6867 Записывает в OutInputSize значение Element.GetInputSize()
6868 Записывает в OutOutputSize значение Element.GetOutputSize()
6871 Вызывает FMemory::Memzero(OutBytes.GetData(), OutBytes.Num())
6873 Объявляет — FModelCPU Model;
6874 Записывает в Model.Layer значение Element.Layer
6876 Объявляет — uint64 Offset = 0;
6877 Вызывает Model.SerializationSave(Offset, OutBytes)
6878 Вызывает check(Offset == OutBytes.Num())
```

<a id="sym-277563"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::WriteFileData

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6881 · function

```
void UE::NNE::RuntimeBasic::FModelBuilder::WriteFileData(TArray<uint8> & FileData,uint32 & OutInputSize,uint32 & OutOutputSize,const FModelBuilderElement & Element) const
```

AST · строки 6881–6885

```
6883 Вызывает FileData.SetNumUninitialized(GetWriteByteNum(Element))
6884 Вызывает WriteFileData(MakeArrayView(FileData), OutInputSize, OutOutputSize, Element)
```

<a id="sym-277564"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::WriteFileDataAndReset

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6887 · function

```
void UE::NNE::RuntimeBasic::FModelBuilder::WriteFileDataAndReset(TArrayView<uint8> FileData,uint32 & OutInputSize,uint32 & OutOutputSize,const FModelBuilderElement & Element)
```

AST · строки 6887–6891

```
6889 Вызывает WriteFileData(FileData, OutInputSize, OutOutputSize, Element)
6890 Вызывает Reset()
```

<a id="sym-277565"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::WriteFileDataAndReset

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6893 · function

```
void UE::NNE::RuntimeBasic::FModelBuilder::WriteFileDataAndReset(TArray<uint8> & FileData,uint32 & OutInputSize,uint32 & OutOutputSize,const FModelBuilderElement & Element)
```

AST · строки 6893–6897

```
6895 Вызывает FileData.SetNumUninitialized(GetWriteByteNum(Element))
6896 Вызывает WriteFileDataAndReset(MakeArrayView(FileData), OutInputSize, OutOutputSize, Element)
```

<a id="sym-277566"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesCopy

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6899 · function

```
TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesCopy(const TConstArrayView<float> Values)
```

AST · строки 6899–6904

```
6901 Объявляет — TArray<float>& OutValues = WeightsPool.AddDefaulted_GetRef();
6902 Записывает в OutValues значение Values
6903 Возвращает OutValues
```

<a id="sym-277567"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesZero

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6906 · function

```
TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesZero(const uint32 Size)
```

AST · строки 6906–6911

```
6908 Объявляет — TArray<float>& Values = WeightsPool.AddDefaulted_GetRef();
6909 Вызывает Values.Init(0.0f, Size)
6910 Возвращает Values
```

<a id="sym-277568"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesOne

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6913 · function

```
TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesOne(const uint32 Size)
```

Возвращает результат MakeValuesConstant с аргументами Size, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6913–6916

```
6915 Возвращает MakeValuesConstant(Size, 1.0f)
```

<a id="sym-277569"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesConstant

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6918 · function

```
TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesConstant(const uint32 Size,const float Value)
```

AST · строки 6918–6923

```
6920 Объявляет — TArray<float>& Values = WeightsPool.AddDefaulted_GetRef();
6921 Вызывает Values.Init(Value, Size)
6922 Возвращает Values
```

<a id="sym-277570"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeWeightsRandomKaimingGaussian

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6925 · function

```
TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeWeightsRandomKaimingGaussian(const uint32 InputSize,const uint32 OutputSize,const float Scale)
```

AST · строки 6925–6939

```
6927 Объявляет — TArray<float>& Values = WeightsPool.AddDefaulted_GetRef();
6928 Вызывает Values.SetNumUninitialized(InputSize * OutputSize)
6930 Объявляет — const float Std = Scale * FMath::Sqrt(2.0f / InputSize);
6932 Цикл — for (uint32 Idx = 0; Idx < InputSize * OutputSize; Idx++)
6934   Записывает в Values[Idx] значение Std * Private::RngClippedGaussian(Rng)
6935   Вызывает Private::RngUpdate(Rng)
6938 Возвращает Values
```

<a id="sym-277571"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeWeightsRandomKaimingUniform

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6941 · function

```
TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeWeightsRandomKaimingUniform(const uint32 InputSize,const uint32 OutputSize,const float Scale)
```

AST · строки 6941–6957

```
6943 Объявляет — TArray<float>& Values = WeightsPool.AddDefaulted_GetRef();
6944 Вызывает Values.SetNumUninitialized(InputSize * OutputSize)
6946 Объявляет — const float Gain = FMath::Sqrt(2.0f / (1.0f + 5.0f));
6947 Объявляет — const float Std = Gain / FMath::Sqrt((float)InputSize);
6948 Объявляет — const float Bound = Scale * FMath::Sqrt(3.0f) * Std;
6950 Цикл — for (uint32 Idx = 0; Idx < InputSize * OutputSize; Idx++)
6952   Записывает в Values[Idx] значение Bound * (2.0f * Private::RngUniform(Rng) - 1.0f)
6953   Вызывает Private::RngUpdate(Rng)
6956 Возвращает Values
```

<a id="sym-277572"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeBiasesRandomKaimingGaussian

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6959 · function

```
TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeBiasesRandomKaimingGaussian(const uint32 Size,const float Scale)
```

AST · строки 6959–6973

```
6961 Объявляет — TArray<float>& Values = WeightsPool.AddDefaulted_GetRef();
6962 Вызывает Values.SetNumUninitialized(Size)
6964 Объявляет — const float Std = Scale * FMath::Sqrt(2.0f / Size);
6966 Цикл — for (uint32 Idx = 0; Idx < Size; Idx++)
6968   Записывает в Values[Idx] значение Std * Private::RngClippedGaussian(Rng)
6969   Вызывает Private::RngUpdate(Rng)
6972 Возвращает Values
```

<a id="sym-277573"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeBiasesRandomKaimingUniform

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6975 · function

```
TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeBiasesRandomKaimingUniform(const uint32 Size,const float Scale)
```

AST · строки 6975–6989

```
6977 Объявляет — TArray<float>& Values = WeightsPool.AddDefaulted_GetRef();
6978 Вызывает Values.SetNumUninitialized(Size)
6980 Объявляет — const float Bound = Scale / FMath::Sqrt((float)Size);
6982 Цикл — for (uint32 Idx = 0; Idx < Size; Idx++)
6984   Записывает в Values[Idx] значение Bound * (2.0f * Private::RngUniform(Rng) - 1.0f)
6985   Вызывает Private::RngUpdate(Rng)
6988 Возвращает Values
```

<a id="sym-277574"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeCompressedWeightsRandomKaimingGaussian

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 6991 · function

```
void UE::NNE::RuntimeBasic::FModelBuilder::MakeCompressedWeightsRandomKaimingGaussian(TArrayView<uint16> & OutWeightsView,TArrayView<float> & OutWeightOffsetsView,TArrayView<float> & OutWeightScalesView,const uint32 InputSize,const uint32 OutputSize,const float Scale)
```

AST · строки 6991–7065

```
7001 Объявляет — TArray<float> Values;
7002 Вызывает Values.SetNumUninitialized(InputSize * OutputSize)
7004 Объявляет — const float Std = Scale * FMath::Sqrt(2.0f / InputSize);
7006 Цикл — for (uint32 Idx = 0; Idx < InputSize * OutputSize; Idx++)
7008   Записывает в Values[Idx] значение Std * Private::RngClippedGaussian(Rng)
7009   Вызывает Private::RngUpdate(Rng)
7014 Объявляет — TArray<float> Mins;
7015 Объявляет — TArray<float> Maxs;
7016 Вызывает Mins.SetNumUninitialized(InputSize)
7017 Вызывает Maxs.SetNumUninitialized(InputSize)
7019 Цикл — for (uint32 RowIdx = 0; RowIdx < InputSize; RowIdx++)
7021   Записывает в Mins[RowIdx] значение +FLT_MAX
7022   Записывает в Maxs[RowIdx] значение -FLT_MAX
7025 Цикл — for (uint32 RowIdx = 0; RowIdx < InputSize; RowIdx++)
7027   Цикл — for (uint32 ColIdx = 0; ColIdx < OutputSize; ColIdx++)
7029     Записывает в Mins[RowIdx] значение FMath::Min(Mins[RowIdx], Values[RowIdx * OutputSize + ColIdx])
7030     Записывает в Maxs[RowIdx] значение FMath::Max(Maxs[RowIdx], Values[RowIdx * OutputSize + ColIdx])
7036 Объявляет — TArray<float>& WeightOffsets = WeightsPool.AddDefaulted_GetRef();
7037 Вызывает WeightOffsets.SetNumUninitialized(InputSize)
7039 Объявляет — TArray<float>& WeightScales = WeightsPool.AddDefaulted_GetRef();
7040 Вызывает WeightScales.SetNumUninitialized(InputSize)
7042 Цикл — for (uint32 RowIdx = 0; RowIdx < InputSize; RowIdx++)
7044   Записывает в WeightOffsets[RowIdx] значение Mins[RowIdx]
7045   Записывает в WeightScales[RowIdx] значение FMath::Max(Maxs[RowIdx] - Mins[RowIdx], UE_SMALL_NUMBER) / 65535.0
7050 Объявляет — TArray<uint16>& Weights = CompressedWeightsPool.AddDefaulted_GetRef();
7051 Вызывает Weights.SetNumUninitialized(InputSize * OutputSize)
7053 Цикл — for (uint32 RowIdx = 0; RowIdx < InputSize; RowIdx++)
7055   Цикл — for (uint32 ColIdx = 0; ColIdx < OutputSize; ColIdx++)
7057     Записывает в Weights[RowIdx * OutputSize + ColIdx] значение (uint16)FMath::RoundToFloat(65535.0 * FMath::Clamp((Values[RowIdx * OutputSize + ColIdx] - Mins[RowIdx]) / (Maxs[RowIdx] - Mins[RowIdx]), 0.0f, 1.0f))
7062 Записывает в OutWeightsView значение Weights
7063 Записывает в OutWeightOffsetsView значение WeightOffsets
7064 Записывает в OutWeightScalesView значение WeightScales
```

<a id="sym-277575"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeCompressedWeightsRandomKaimingUniform

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 7067 · function

```
void UE::NNE::RuntimeBasic::FModelBuilder::MakeCompressedWeightsRandomKaimingUniform(TArrayView<uint16> & OutWeightsView,TArrayView<float> & OutWeightOffsetsView,TArrayView<float> & OutWeightScalesView,const uint32 InputSize,const uint32 OutputSize,const float Scale)
```

AST · строки 7067–7143

```
7077 Объявляет — TArray<float> Values;
7078 Вызывает Values.SetNumUninitialized(InputSize * OutputSize)
7080 Объявляет — const float Gain = FMath::Sqrt(2.0f / (1.0f + 5.0f));
7081 Объявляет — const float Std = Gain / FMath::Sqrt((float)InputSize);
7082 Объявляет — const float Bound = Scale * FMath::Sqrt(3.0f) * Std;
7084 Цикл — for (uint32 Idx = 0; Idx < InputSize * OutputSize; Idx++)
7086   Записывает в Values[Idx] значение Bound * (2.0f * Private::RngUniform(Rng) - 1.0f)
7087   Вызывает Private::RngUpdate(Rng)
7092 Объявляет — TArray<float> Mins;
7093 Объявляет — TArray<float> Maxs;
7094 Вызывает Mins.SetNumUninitialized(InputSize)
7095 Вызывает Maxs.SetNumUninitialized(InputSize)
7097 Цикл — for (uint32 RowIdx = 0; RowIdx < InputSize; RowIdx++)
7099   Записывает в Mins[RowIdx] значение +FLT_MAX
7100   Записывает в Maxs[RowIdx] значение -FLT_MAX
7103 Цикл — for (uint32 RowIdx = 0; RowIdx < InputSize; RowIdx++)
7105   Цикл — for (uint32 ColIdx = 0; ColIdx < OutputSize; ColIdx++)
7107     Записывает в Mins[RowIdx] значение FMath::Min(Mins[RowIdx], Values[RowIdx * OutputSize + ColIdx])
7108     Записывает в Maxs[RowIdx] значение FMath::Max(Maxs[RowIdx], Values[RowIdx * OutputSize + ColIdx])
7114 Объявляет — TArray<float>& WeightOffsets = WeightsPool.AddDefaulted_GetRef();
7115 Вызывает WeightOffsets.SetNumUninitialized(InputSize)
7117 Объявляет — TArray<float>& WeightScales = WeightsPool.AddDefaulted_GetRef();
7118 Вызывает WeightScales.SetNumUninitialized(InputSize)
7120 Цикл — for (uint32 RowIdx = 0; RowIdx < InputSize; RowIdx++)
7122   Записывает в WeightOffsets[RowIdx] значение Mins[RowIdx]
7123   Записывает в WeightScales[RowIdx] значение FMath::Max(Maxs[RowIdx] - Mins[RowIdx], UE_SMALL_NUMBER) / 65535.0f
7128 Объявляет — TArray<uint16>& Weights = CompressedWeightsPool.AddDefaulted_GetRef();
7129 Вызывает Weights.SetNumUninitialized(InputSize * OutputSize)
7131 Цикл — for (uint32 RowIdx = 0; RowIdx < InputSize; RowIdx++)
7133   Цикл — for (uint32 ColIdx = 0; ColIdx < OutputSize; ColIdx++)
7135     Записывает в Weights[RowIdx * OutputSize + ColIdx] значение (uint16)FMath::RoundToFloat(65535.0f * FMath::Clamp((Values[RowIdx * OutputSize + ColIdx] - Mins[RowIdx]) / FMath::Max(Maxs[RowIdx] - Mins[RowIdx], UE_SMALL_NUMBER), 0.0f, 1.0f))
7140 Записывает в OutWeightsView значение Weights
7141 Записывает в OutWeightOffsetsView значение WeightOffsets
7142 Записывает в OutWeightScalesView значение WeightScales
```

<a id="sym-277576"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeInitialWeights

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 7145 · function

```
TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeInitialWeights(const uint32 InputSize,const uint32 OutputSize,const FWeightInitializationSettings & WeightInitializationSettings)
```

AST · строки 7145–7164

```
7150 Выбор ветви — switch (WeightInitializationSettings.Type)
7152   Ветка EWeightInitializationType::KaimingGaussian
7154     Возвращает MakeWeightsRandomKaimingGaussian(InputSize, OutputSize, WeightInitializationSettings.Scale)
7156   Ветка EWeightInitializationType::KaimingUniform
7158     Возвращает MakeWeightsRandomKaimingUniform(InputSize, OutputSize, WeightInitializationSettings.Scale)
7160   Ветка default
7161     Вызывает checkNoEntry()
7162     Возвращает TArrayView<float>()
```

<a id="sym-277577"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeInitialBiases

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 7166 · function

```
TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeInitialBiases(const uint32 OutputSize,const FWeightInitializationSettings & WeightInitializationSettings)
```

AST · строки 7166–7189

```
7170 Если (!WeightInitializationSettings.bInitializeBiases)
7172   Возвращает MakeValuesZero(OutputSize)
7175 Выбор ветви — switch (WeightInitializationSettings.Type)
7177   Ветка EWeightInitializationType::KaimingGaussian
7179     Возвращает MakeBiasesRandomKaimingGaussian(OutputSize, WeightInitializationSettings.Scale)
7181   Ветка EWeightInitializationType::KaimingUniform
7183     Возвращает MakeBiasesRandomKaimingUniform(OutputSize, WeightInitializationSettings.Scale)
7185   Ветка default
7186     Вызывает checkNoEntry()
7187     Возвращает TArrayView<float>()
```

<a id="sym-277578"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeInitialCompressedWeights

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 7191 · function

```
void UE::NNE::RuntimeBasic::FModelBuilder::MakeInitialCompressedWeights(TArrayView<uint16> & OutWeightsView,TArrayView<float> & OutWeightOffsetsView,TArrayView<float> & OutWeightScalesView,const uint32 InputSize,const uint32 OutputSize,const FWeightInitializationSettings & WeightInitializationSettings)
```

AST · строки 7191–7229

```
7199 Выбор ветви — switch (WeightInitializationSettings.Type)
7201   Ветка EWeightInitializationType::KaimingGaussian
7203     Вызывает MakeCompressedWeightsRandomKaimingGaussian( OutWeightsView, OutWeightOffsetsView, OutWeightScalesView, InputSize, OutputSize, WeightInitializationSettings.Scale)
7211     Завершает вызов без значения
7213   Ветка EWeightInitializationType::KaimingUniform
7215     Вызывает MakeCompressedWeightsRandomKaimingUniform( OutWeightsView, OutWeightOffsetsView, OutWeightScalesView, InputSize, OutputSize, WeightInitializationSettings.Scale)
7223     Завершает вызов без значения
7225   Ветка default
7226     Вызывает checkNoEntry()
7227     Завершает вызов без значения
```

<a id="sym-277579"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSizesZero

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 7231 · function

```
TArrayView<uint32> UE::NNE::RuntimeBasic::FModelBuilder::MakeSizesZero(const uint32 Size)
```

AST · строки 7231–7236

```
7233 Объявляет — TArray<uint32>& Values = SizesPool.AddDefaulted_GetRef();
7234 Вызывает Values.Init(0, Size)
7235 Возвращает Values
```

<a id="sym-277580"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSizesLayerInputs

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 7238 · function

```
TArrayView<uint32> UE::NNE::RuntimeBasic::FModelBuilder::MakeSizesLayerInputs(const TConstArrayView<FModelBuilderElement> Elements)
```

AST · строки 7238–7248

```
7240 Объявляет — const uint32 SizeNum = Elements.Num();
7241 Объявляет — TArrayView<uint32> Sizes = MakeSizesZero(SizeNum);
7242 Цикл — for (uint32 SizeIdx = 0; SizeIdx < SizeNum; SizeIdx++)
7244   Записывает в Sizes[SizeIdx] значение Elements[SizeIdx].GetInputSize()
7247 Возвращает Sizes
```

<a id="sym-277581"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSizesLayerOutputs

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.cpp, строка 7250 · function

```
TArrayView<uint32> UE::NNE::RuntimeBasic::FModelBuilder::MakeSizesLayerOutputs(const TConstArrayView<FModelBuilderElement> Elements)
```

AST · строки 7250–7260

```
7252 Объявляет — const uint32 SizeNum = Elements.Num();
7253 Объявляет — TArrayView<uint32> Sizes = MakeSizesZero(SizeNum);
7254 Цикл — for (uint32 SizeIdx = 0; SizeIdx < SizeNum; SizeIdx++)
7256   Записывает в Sizes[SizeIdx] значение Elements[SizeIdx].GetOutputSize()
7259 Возвращает Sizes
```

<a id="sym-277582"></a>

## UE::NNE::RuntimeBasic::FModelInstanceCPU::FModelInstanceCPU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.h, строка 33 · prototype

```
UE::NNE::RuntimeBasic::FModelInstanceCPU::FModelInstanceCPU(const TSharedPtr<FModelCPU> & InModel)
```

[Разбор связанной реализации](symbols-0278.md#sym-277498)

<a id="sym-277583"></a>

## UE::NNE::RuntimeBasic::FModelInstanceCPU::GetInputTensorDescs

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.h, строка 36 · function

```
TConstArrayView<FTensorDesc> UE::NNE::RuntimeBasic::FModelInstanceCPU::GetInputTensorDescs() const
```

AST · строки 36–36

```
36 Возвращает TConstArrayView<FTensorDesc>(&InputTensorDesc, 1)
```

<a id="sym-277584"></a>

## UE::NNE::RuntimeBasic::FModelInstanceCPU::GetOutputTensorDescs

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.h, строка 37 · function

```
TConstArrayView<FTensorDesc> UE::NNE::RuntimeBasic::FModelInstanceCPU::GetOutputTensorDescs() const
```

AST · строки 37–37

```
37 Возвращает TConstArrayView<FTensorDesc>(&OutputTensorDesc, 1)
```

<a id="sym-277585"></a>

## UE::NNE::RuntimeBasic::FModelInstanceCPU::GetInputTensorShapes

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.h, строка 38 · function

```
TConstArrayView<FTensorShape> UE::NNE::RuntimeBasic::FModelInstanceCPU::GetInputTensorShapes() const
```

AST · строки 38–38

```
38 Возвращает TConstArrayView<FTensorShape>(&InputTensorShape, 1)
```

<a id="sym-277586"></a>

## UE::NNE::RuntimeBasic::FModelInstanceCPU::GetOutputTensorShapes

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.h, строка 39 · function

```
TConstArrayView<FTensorShape> UE::NNE::RuntimeBasic::FModelInstanceCPU::GetOutputTensorShapes() const
```

AST · строки 39–39

```
39 Возвращает TConstArrayView<FTensorShape>(&OutputTensorShape, 1)
```

<a id="sym-277587"></a>

## UE::NNE::RuntimeBasic::FModelInstanceCPU::SetInputTensorShapes

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.h, строка 40 · prototype

```
ESetInputTensorShapesStatus UE::NNE::RuntimeBasic::FModelInstanceCPU::SetInputTensorShapes(TConstArrayView<FTensorShape> InInputShapes)
```

[Разбор связанной реализации](symbols-0278.md#sym-277499)

<a id="sym-277588"></a>

## UE::NNE::RuntimeBasic::FModelInstanceCPU::RunSync

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.h, строка 41 · prototype

```
ERunSyncStatus UE::NNE::RuntimeBasic::FModelInstanceCPU::RunSync(TConstArrayView<FTensorBindingCPU> InInputBindings,TConstArrayView<FTensorBindingCPU> InOutputBindings)
```

[Разбор связанной реализации](symbols-0278.md#sym-277500)

<a id="sym-277589"></a>

## UE::NNE::RuntimeBasic::FModelCPU::CreateModelInstanceCPU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.h, строка 70 · prototype

```
TSharedPtr<IModelInstanceCPU> UE::NNE::RuntimeBasic::FModelCPU::CreateModelInstanceCPU()
```

[Разбор связанной реализации](symbols-0278.md#sym-277501)

Комментарий исходника

```
~ Begin UE::NNE::IModelCPU Interface
```

<a id="sym-277590"></a>

## UE::NNE::RuntimeBasic::FModelCPU::SerializationSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.h, строка 74 · prototype

```
void UE::NNE::RuntimeBasic::FModelCPU::SerializationSize(uint64 & InOutOffset) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277502)

Комментарий исходника

```
Computes the number of bytes required to save or load this model
```

<a id="sym-277591"></a>

## UE::NNE::RuntimeBasic::FModelCPU::SerializationLoad

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.h, строка 77 · prototype

```
bool UE::NNE::RuntimeBasic::FModelCPU::SerializationLoad(uint64 & InOutOffset,TConstArrayView<uint8> Data)
```

[Разбор связанной реализации](symbols-0278.md#sym-277503)

Комментарий исходника

```
Loads the model from the array of bytes starting at the given offset
```

<a id="sym-277592"></a>

## UE::NNE::RuntimeBasic::FModelCPU::SerializationSave

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModel.h, строка 80 · prototype

```
void UE::NNE::RuntimeBasic::FModelCPU::SerializationSave(uint64 & InOutOffset,TArrayView<uint8> Data) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277504)

Комментарий исходника

```
Saves the model to the array of bytes starting at the given offset
```

<a id="sym-277593"></a>

## FNNERuntimeBasicCpuModule::StartupModule

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModule.cpp, строка 8 · function

```
void FNNERuntimeBasicCpuModule::StartupModule()
```

AST · строки 8–19

```
11 Записывает в NNERuntimeBasicCpu значение NewObject<UNNERuntimeBasicCpuImpl>()
12 Если (NNERuntimeBasicCpu.IsValid())
14   Объявляет — TWeakInterfacePtr<INNERuntime> RuntimeCPUInterface(NNERuntimeBasicCpu.Get());
16   Вызывает NNERuntimeBasicCpu->AddToRoot()
17   Вызывает UE::NNE::RegisterRuntime(RuntimeCPUInterface)
```

<a id="sym-277594"></a>

## FNNERuntimeBasicCpuModule::ShutdownModule

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModule.cpp, строка 21 · function

```
void FNNERuntimeBasicCpuModule::ShutdownModule()
```

AST · строки 21–31

```
24 Если (NNERuntimeBasicCpu.IsValid())
26   Объявляет — TWeakInterfacePtr<INNERuntime> RuntimeCPUInterface(NNERuntimeBasicCpu.Get());
28   Вызывает UE::NNE::UnregisterRuntime(RuntimeCPUInterface)
29   Вызывает NNERuntimeBasicCpu.Reset()
```

<a id="sym-277595"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModule.cpp, строка 33 · prototype

```
IMPLEMENT_MODULE(FNNERuntimeBasicCpuModule,NNERuntimeBasicCpu)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-277596"></a>

## FNNERuntimeBasicCpuModule::StartupModule

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModule.h, строка 18 · prototype

```
void FNNERuntimeBasicCpuModule::StartupModule()
```

[Разбор связанной реализации](symbols-0278.md#sym-277593)

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-277597"></a>

## FNNERuntimeBasicCpuModule::ShutdownModule

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Private/NNERuntimeBasicCpuModule.h, строка 19 · prototype

```
void FNNERuntimeBasicCpuModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0278.md#sym-277594)

<a id="sym-277598"></a>

## UE::NNE::RuntimeBasic::FModelBuilderElement::FModelBuilderElement

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 27 · prototype

```
UE_API UE::NNE::RuntimeBasic::FModelBuilderElement::FModelBuilderElement()
```

[Разбор связанной реализации](symbols-0278.md#sym-277513)

<a id="sym-277599"></a>

## UE::NNE::RuntimeBasic::FModelBuilderElement::FModelBuilderElement

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 28 · prototype

```
UE_API UE::NNE::RuntimeBasic::FModelBuilderElement::FModelBuilderElement(const TSharedPtr<Private::ILayer> & Ptr)
```

[Разбор связанной реализации](symbols-0278.md#sym-277514)

<a id="sym-277600"></a>

## UE::NNE::RuntimeBasic::FModelBuilderElement::~FModelBuilderElement

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 29 · prototype

```
UE_API UE::NNE::RuntimeBasic::FModelBuilderElement::~FModelBuilderElement()
```

[Разбор связанной реализации](symbols-0278.md#sym-277515)

<a id="sym-277601"></a>

## UE::NNE::RuntimeBasic::FModelBuilderElement::GetInputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 31 · prototype

```
UE_API int32 UE::NNE::RuntimeBasic::FModelBuilderElement::GetInputSize() const
```

[Разбор связанной реализации](symbols-0278.md#sym-277516)

<a id="sym-277602"></a>

## UE::NNE::RuntimeBasic::FModelBuilderElement::GetOutputSize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 32 · prototype

```
UE_API int32 UE::NNE::RuntimeBasic::FModelBuilderElement::GetOutputSize() const
```

[Разбор связанной реализации](symbols-0278.md#sym-277517)

<a id="sym-277603"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::FWeightInitializationSettings::FWeightInitializationSettings

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 99 · prototype

```
UE_API UE::NNE::RuntimeBasic::FModelBuilder::FWeightInitializationSettings::FWeightInitializationSettings()
```

[Разбор связанной реализации](symbols-0278.md#sym-277510)

Комментарий исходника

```
Workaround for clang compiler bug...
```

<a id="sym-277604"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::FLinearLayerSettings::FLinearLayerSettings

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 115 · prototype

```
UE_API UE::NNE::RuntimeBasic::FModelBuilder::FLinearLayerSettings::FLinearLayerSettings()
```

[Разбор связанной реализации](symbols-0278.md#sym-277511)

Комментарий исходника

```
Workaround for clang compiler bug...
```

<a id="sym-277605"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::FModelBuilder

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 125 · prototype

```
UE_API UE::NNE::RuntimeBasic::FModelBuilder::FModelBuilder(int32 Seed=0x0a974e75)
```

[Разбор связанной реализации](symbols-0278.md#sym-277512)

Комментарий исходника

```
Construct a new Model Builder with the given random seed.
```

<a id="sym-277606"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeLinear

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 135 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeLinear(const uint32 InputSize,const uint32 OutputSize,const TConstArrayView<float> Weights,const TConstArrayView<float> Biases)
```

[Разбор связанной реализации](symbols-0278.md#sym-277518)

Комментарий исходника

```
Makes a new linear layer.

@param InputSize		Input Vector Size (Number of Rows)
@param OutputSize	Output Vector Size (Number of Columns)
@param Weights		Linear layer weights.
@param Biases		Linear layer biases.
```

<a id="sym-277607"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeCompressedLinear

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 151 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeCompressedLinear(const uint32 InputSize,const uint32 OutputSize,const TConstArrayView<uint16> Weights,const TConstArrayView<float> WeightOffsets,const TConstArrayView<float> WeightScales,const TConstArrayView<float> Biases)
```

[Разбор связанной реализации](symbols-0278.md#sym-277519)

Комментарий исходника

```
Makes a new compressed linear layer.

@param InputSize		Input Vector Size (Number of Rows)
@param OutputSize	Output Vector Size (Number of Columns)
@param Weights		Compressed Linear layer weights.
@param WeightOffsets	Compressed Linear layer weight offsets.
@param WeightScales	Compressed Linear layer weight biases.
@param Biases		Compressed Linear layer biases.
```

<a id="sym-277608"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeLipschiztLinear

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 167 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeLipschiztLinear(const uint32 InputSize,const uint32 OutputSize,const TConstArrayView<float> Weights,const TConstArrayView<float> Biases)
```

[Разбор связанной реализации](symbols-0278.md#sym-277520)

Комментарий исходника

```
Makes a new Lipschizt linear layer.

@param InputSize		Input Vector Size (Number of Rows)
@param OutputSize	Output Vector Size (Number of Columns)
@param Weights		Linear layer weights.
@param Biases		Linear layer biases.
```

<a id="sym-277609"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeLinearLayer

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 180 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeLinearLayer(const uint32 InputSize,const uint32 OutputSize,const FLinearLayerSettings & Settings=FLinearLayerSettings ())
```

[Разбор связанной реализации](symbols-0278.md#sym-277521)

Комментарий исходника

```
Makes a new linear layer with the given settings.

@param InputSize		Input Vector Size (Number of Rows)
@param OutputSize	Output Vector Size (Number of Columns)
@param Settings		Layer Settings.
```

<a id="sym-277610"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeMultiLinear

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 194 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeMultiLinear(const uint32 InputSize,const uint32 OutputSize,const uint32 BlockNum,const TConstArrayView<float> Weights,const TConstArrayView<float> Biases)
```

[Разбор связанной реализации](symbols-0278.md#sym-277522)

Комментарий исходника

```
Makes a new multi linear layer.

@param InputSize		Input Vector Size (Number of Rows)
@param OutputSize	Output Vector Size (Number of Columns)
@param BlockNum		Number of blocks (Number of Matrices)
@param Weights		Multi-Linear layer weights.
@param Biases		Multi-Linear layer biases.
```

<a id="sym-277611"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeNormalize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 207 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeNormalize(const uint32 InputOutputSize,const TConstArrayView<float> Mean,const TConstArrayView<float> Std)
```

[Разбор связанной реализации](symbols-0278.md#sym-277523)

Комментарий исходника

```
Makes a new Normalization layer.

@param Mean		Normalization Mean.
@param Std		Normalization Std.
```

<a id="sym-277612"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeDenormalize

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 218 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeDenormalize(const uint32 InputOutputSize,const TConstArrayView<float> Mean,const TConstArrayView<float> Std)
```

[Разбор связанной реализации](symbols-0278.md#sym-277524)

Комментарий исходника

```
Makes a new Denormalization layer.

@param Mean		Denormalization Mean.
@param Std		Denormalization Std.
```

<a id="sym-277613"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeReLU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 224 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeReLU(const uint32 InputOutputSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277525)

Комментарий исходника

```
Makes a ReLU Activation Layer
```

<a id="sym-277614"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeELU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 227 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeELU(const uint32 InputOutputSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277526)

Комментарий исходника

```
Makes a ELU Activation Layer
```

<a id="sym-277615"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeGELU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 230 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeGELU(const uint32 InputOutputSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277527)

Комментарий исходника

```
Makes a GELU Activation Layer
```

<a id="sym-277616"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeTanH

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 233 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeTanH(const uint32 InputOutputSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277528)

Комментарий исходника

```
Makes a TanH Activation Layer
```

<a id="sym-277617"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSoftmax

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 236 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeSoftmax(const uint32 InputOutputSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277529)

Комментарий исходника

```
Makes a Softmax Layer
```

<a id="sym-277618"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeCopy

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 239 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeCopy(const uint32 InputOutputSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277530)

Комментарий исходника

```
Makes a Copy Layer
```

<a id="sym-277619"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSlice

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 242 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeSlice(const uint32 InputSize,const uint32 SliceOffset,const uint32 SliceSize)
```

[Разбор связанной реализации](symbols-0278.md#sym-277531)

Комментарий исходника

```
Makes a Slice Layer
```

<a id="sym-277620"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeClamp

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 245 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeClamp(const uint32 InputOutputSize,const TConstArrayView<float> MinValues,const TConstArrayView<float> MaxValues)
```

[Разбор связанной реализации](symbols-0278.md#sym-277532)

Комментарий исходника

```
Makes a Clamp Layer
```

<a id="sym-277621"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeActivation

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 248 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeActivation(const uint32 InputOutputSize,const EActivationFunction ActivationFunction)
```

[Разбор связанной реализации](symbols-0278.md#sym-277533)

Комментарий исходника

```
Makes a new activation layer with the given activation function
```

<a id="sym-277622"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakePReLU

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 256 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakePReLU(const uint32 InputOutputSize,const TConstArrayView<float> Alpha)
```

[Разбор связанной реализации](symbols-0278.md#sym-277534)

Комментарий исходника

```
Makes a PReLU Activation Layer

@param LayerSize			Number of neurons in layer.
@param Alpha				PReLU alpha parameter for each neuron.
```

<a id="sym-277623"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSequence

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 261 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeSequence(const TConstArrayView<FModelBuilderElement> Elements)
```

[Разбор связанной реализации](symbols-0278.md#sym-277535)

Комментарий исходника

```
Makes a Sequence layer, which will evaluate the given list of layers in order.
```

<a id="sym-277624"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeMLP

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 274 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeMLP(const uint32 InputSize,const uint32 OutputSize,const uint32 HiddenSize,const uint32 LayerNum,const EActivationFunction ActivationFunction,const bool bActivationOnFinalLayer=false,const FLinearLayerSettings & LinearLayerSettings=FLinearLayerSettings ())
```

[Разбор связанной реализации](symbols-0278.md#sym-277536)

Комментарий исходника

```
Makes a Multi-Layer Perceptron network.

@param InputSize					Input Vector Size
@param OutputSize				Output Vector Size
@param HiddenSize				Number of hidden units to use on internal layers.
@param LayerNum					Number of layers. Includes input and output layers.
@param ActivationFunction		Activation function to use.
@param bActivationOnFinalLayer	If the activation function should be used on the final output layer.
@param LinearLayerSettings		Settings for the linear layers in the MLP.
```

<a id="sym-277625"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeMLPWithLayerNorm

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 294 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeMLPWithLayerNorm(const uint32 InputSize,const uint32 OutputSize,const uint32 HiddenSize,const uint32 LayerNum,const EActivationFunction ActivationFunction,const bool bActivationOnFinalLayer=false,const FLinearLayerSettings & LinearLayerSettings=FLinearLayerSettings ())
```

[Разбор связанной реализации](symbols-0278.md#sym-277537)

Комментарий исходника

```
Makes a Multi-Layer Perceptron network with LayerNorm before all activations.

@param InputSize					Input Vector Size
@param OutputSize				Output Vector Size
@param HiddenSize				Number of hidden units to use on internal layers.
@param LayerNum					Number of layers. Includes input and output layers.
@param ActivationFunction		Activation function to use.
@param bActivationOnFinalLayer	If the activation function should be used on the final output layer.
@param LinearLayerSettings		Settings for the linear layers in the MLP.
```

<a id="sym-277626"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSkipMLP

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 314 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeSkipMLP(const uint32 InputSize,const uint32 OutputSize,const uint32 HiddenSize,const uint32 LayerNum,const EActivationFunction ActivationFunction,const bool bActivationOnFinalLayer=false,const FLinearLayerSettings & LinearLayerSettings=FLinearLayerSettings ())
```

[Разбор связанной реализации](symbols-0278.md#sym-277538)

Комментарий исходника

```
Makes a Multi-Layer Perceptron network using Skip layers that concatenate the input to each intermediate layer.

@param InputSize					Input Vector Size
@param OutputSize				Output Vector Size
@param HiddenSize				Number of hidden units to use on internal layers.
@param LayerNum					Number of layers. Includes input and output layers.
@param ActivationFunction		Activation function to use.
@param bActivationOnFinalLayer	If the activation function should be used on the final output layer.
@param LinearLayerSettings		Settings for the linear layers in the MLP.
```

<a id="sym-277627"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSkipMLPWithLayerNorm

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 334 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeSkipMLPWithLayerNorm(const uint32 InputSize,const uint32 OutputSize,const uint32 HiddenSize,const uint32 LayerNum,const EActivationFunction ActivationFunction,const bool bActivationOnFinalLayer=false,const FLinearLayerSettings & LinearLayerSettings=FLinearLayerSettings ())
```

[Разбор связанной реализации](symbols-0278.md#sym-277539)

Комментарий исходника

```
Makes a Multi-Layer Perceptron network using Skip layers that concatenate the input to each intermediate layer followed by a LayerNorm.

@param InputSize					Input Vector Size
@param OutputSize				Output Vector Size
@param HiddenSize				Number of hidden units to use on internal layers.
@param LayerNum					Number of layers. Includes input and output layers.
@param ActivationFunction		Activation function to use.
@param bActivationOnFinalLayer	If the activation function should be used on the final output layer.
@param LinearLayerSettings		Settings for the linear layers in the MLP.
```

<a id="sym-277628"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeResidualMLP

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 354 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeResidualMLP(const uint32 InputSize,const uint32 OutputSize,const uint32 HiddenSize,const uint32 LayerNum,const EActivationFunction ActivationFunction,const bool bActivationOnFinalLayer=false,const FLinearLayerSettings & LinearLayerSettings=FLinearLayerSettings ())
```

[Разбор связанной реализации](symbols-0278.md#sym-277540)

Комментарий исходника

```
Makes a Multi-Layer Perceptron network using Residual layers.

@param InputSize					Input Vector Size
@param OutputSize				Output Vector Size
@param HiddenSize				Number of hidden units to use on internal layers.
@param LayerNum					Number of layers. Includes input and output layers.
@param ActivationFunction		Activation function to use.
@param bActivationOnFinalLayer	If the activation function should be used on the final output layer.
@param LinearLayerSettings		Settings for the linear layers in the MLP.
```

<a id="sym-277629"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeResidualMLPWithLayerNorm

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 374 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeResidualMLPWithLayerNorm(const uint32 InputSize,const uint32 OutputSize,const uint32 HiddenSize,const uint32 LayerNum,const EActivationFunction ActivationFunction,const bool bActivationOnFinalLayer=false,const FLinearLayerSettings & LinearLayerSettings=FLinearLayerSettings ())
```

[Разбор связанной реализации](symbols-0278.md#sym-277541)

Комментарий исходника

```
Makes a Multi-Layer Perceptron network using Residual layers followed by LayerNorm layers.

@param InputSize					Input Vector Size
@param OutputSize				Output Vector Size
@param HiddenSize				Number of hidden units to use on internal layers.
@param LayerNum					Number of layers. Includes input and output layers.
@param ActivationFunction		Activation function to use.
@param bActivationOnFinalLayer	If the activation function should be used on the final output layer.
@param LinearLayerSettings		Settings for the linear layers in the MLP.
```

<a id="sym-277630"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeMemoryCell

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 395 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeMemoryCell(const uint32 InputNum,const uint32 OutputNum,const uint32 MemoryNum,const FModelBuilderElement & RememberLayer,const FModelBuilderElement & PassthroughLayer,const FModelBuilderElement & MemoryUpdateLayer,const FModelBuilderElement & OutputInputUpdateLayer,const FModelBuilderElement & OutputMemoryUpdateLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277542)

Комментарий исходника

```
Make a new Memory Cell layer.

@param InputNum					Number of normal inputs to the model.
@param OutputNum					Number of normal outputs from the model.
@param MemoryNum					The size of the memory vector used by the model.
@param RememberLayer				Layer used for the Remember Gate.
@param PassthroughLayer			Layer used for the Passthrough Gate.
@param MemoryUpdateLayer			Layer used for updating the memory Gate.
@param OutputInputUpdateLayer	Layer used for updating the output from the input.
@param OutputMemoryUpdateLayer	Layer used for updating the output from the memory.
```

<a id="sym-277631"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeMemoryCellLayer

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 413 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeMemoryCellLayer(const uint32 InputNum,const uint32 OutputNum,const uint32 MemoryNum,const FLinearLayerSettings & LinearLayerSettings=FLinearLayerSettings ())
```

[Разбор связанной реализации](symbols-0278.md#sym-277543)

Комментарий исходника

```
Make a new Memory Cell layer with the given linear layer settings.

@param InputNum				Number of normal inputs to the model
@param OutputNum				Number of normal outputs from the model
@param MemoryNum				The size of the memory vector used by the model
@param LinearLayerSettings	Settings for the linear layers in the Memory Cell.
```

<a id="sym-277632"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeGRUCell

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 428 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeGRUCell(const uint32 InputNum,const uint32 OutputNum,const FModelBuilderElement & RememberLayer,const FModelBuilderElement & UpdateLayer,const FModelBuilderElement & ActivationLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277544)

Комментарий исходника

```
Make a new GRU Cell layer.

@param InputNum					Number of inputs to the model.
@param OutputNum					Number of outputs from the model. Will also be the memory size.
@param RememberLayer				Layer used for the Remember Gate.
@param UpdateLayer				Layer used for the Update Gate.
@param ActivationLayer			Layer used for producing the Activation values.
```

<a id="sym-277633"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeGRUCellLayer

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 442 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeGRUCellLayer(const uint32 InputNum,const uint32 OutputNum,const FLinearLayerSettings & LinearLayerSettings=FLinearLayerSettings ())
```

[Разбор связанной реализации](symbols-0278.md#sym-277545)

Комментарий исходника

```
Make a new GRU Cell layer with the given linear layer settings.

@param InputNum				Number of inputs to the model.
@param OutputNum				Number of outputs from the model. Will also be the memory size.
@param LinearLayerSettings	Settings for the linear layers in the Memory Cell.
```

<a id="sym-277634"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeMemoryBackbone

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 455 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeMemoryBackbone(const uint32 MemoryNum,const FModelBuilderElement & Prefix,const FModelBuilderElement & Cell,const FModelBuilderElement & Postfix)
```

[Разбор связанной реализации](symbols-0278.md#sym-277546)

Комментарий исходника

```
Make a new Memory Backbone layer.

@param MemoryNum				The size of the memory vector used by the model
@param Prefix				Prefix Element
@param Cell					Memory Cell Element
@param Postfix				Postfix Element
```

<a id="sym-277635"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeConcat

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 465 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeConcat(const TConstArrayView<FModelBuilderElement> Elements)
```

[Разбор связанной реализации](symbols-0278.md#sym-277547)

Комментарий исходника

```
Makes a Concat layer, which will evaluate each of the given elements on different slices of 
the input vector, concatenating the result into the output vector.
```

<a id="sym-277636"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSpread

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 471 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeSpread(const TConstArrayView<FModelBuilderElement> Elements)
```

[Разбор связанной реализации](symbols-0278.md#sym-277548)

Комментарий исходника

```
Makes a Spread layer, which will evaluate each of the given elements on the input vector, 
concatenating the result into the output vector.
```

<a id="sym-277637"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeArray

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 479 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeArray(const uint32 ElementNum,const FModelBuilderElement & SubLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277549)

Комментарий исходника

```
Make a layer which runs the given sublayer on an array of elements.

@param ElementNum	Number of elements in the array.
@param SubLayer		Sublayer to evaluate on each item in the array.
```

<a id="sym-277638"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeResidual

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 486 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeResidual(const FModelBuilderElement & SubLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277550)

Комментарий исходника

```
Make a residual layer which adds the result of evaluating the given sublayer on the input, to the input.

@param SubLayer		Sublayer to evaluate on the input.
```

<a id="sym-277639"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeAggregateSet

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 491 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeAggregateSet(const uint32 MaxElementNum,const uint32 OutputEncodingSize,const uint32 AttentionEncodingSize,const uint32 AttentionHeadNum,const FModelBuilderElement & SubLayer,const FModelBuilderElement & QueryLayer,const FModelBuilderElement & KeyLayer,const FModelBuilderElement & ValueLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277551)

Комментарий исходника

```
Make a layer which aggregates a set of other observations using attention. This is used by LearningAgents.
```

<a id="sym-277640"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeAggregateOrExclusive

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 504 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeAggregateOrExclusive(const uint32 OutputEncodingSize,const TConstArrayView<FModelBuilderElement> SubLayers,const TConstArrayView<FModelBuilderElement> Encoders)
```

[Разбор связанной реализации](symbols-0278.md#sym-277552)

Комментарий исходника

```
Make a layer which aggregates an Exclusive Or of other observations. This is used by LearningAgents.
```

<a id="sym-277641"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeAggregateOrInclusive

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 512 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeAggregateOrInclusive(const uint32 OutputEncodingSize,const uint32 AttentionEncodingSize,const uint32 AttentionHeadNum,const TConstArrayView<FModelBuilderElement> SubLayers,const TConstArrayView<FModelBuilderElement> QueryLayers,const TConstArrayView<FModelBuilderElement> KeyLayers,const TConstArrayView<FModelBuilderElement> ValueLayers)
```

[Разбор связанной реализации](symbols-0278.md#sym-277553)

Комментарий исходника

```
Make a layer which aggregates an Inclusive Or of other observations using attention. This is used by LearningAgents.
```

<a id="sym-277642"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSparseMixtureOfExperts

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 529 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeSparseMixtureOfExperts(const uint32 InputNum,const uint32 OutputNum,const FModelBuilderElement & GatingLayer,const TConstArrayView<FModelBuilderElement> SubLayers)
```

[Разбор связанной реализации](symbols-0278.md#sym-277554)

Комментарий исходника

```
Make a new Top-Two Sparse Mixture of Experts Layer.

@param InputNum					Number of normal inputs to the model.
@param OutputNum					Number of normal outputs from the model.
@param GatingLayer				Layer used to choose the experts. Input should be of size InputNum, output should be of size SubLayerNum.
@param SubLayers					Expert layers. All Layers here should have input of size InputNum, output of size OutputNum.
```

<a id="sym-277643"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeLayerNorm

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 543 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeLayerNorm(const uint32 InputOutputSize,const TConstArrayView<float> Offsets,const TConstArrayView<float> Scales,const float Epsilon=1e-5f)
```

[Разбор связанной реализации](symbols-0278.md#sym-277555)

Комментарий исходника

```
Makes a new Layer Norm layer.

@param InputOutputSize	Input and Output Vector Size
@param Offsets			Initial Offsets
@param Scales			Initial Scales
@param Epsilon			Standard Deviation Epsilon
```

<a id="sym-277644"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeTile

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 550 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeTile(const uint32 InputSize,const uint32 Repeats)
```

[Разбор связанной реализации](symbols-0278.md#sym-277556)

Комментарий исходника

```
Makes a Tile Layer
```

<a id="sym-277645"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeFiLMNetwork

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 559 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeFiLMNetwork(const FModelBuilderElement & Prefix,const FModelBuilderElement & Condition,const FModelBuilderElement & Postfix)
```

[Разбор связанной реализации](symbols-0278.md#sym-277557)

Комментарий исходника

```
Make a new FiLM conditioned Network.

@param Prefix				Prefix Element
@param Condition				Condition Element
@param Postfix				Postfix Element
```

<a id="sym-277646"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeConv1d

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 577 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeConv1d(const uint32 InputLength,const uint32 InChannels,const uint32 OutChannels,const uint32 KernelSize,const uint32 Padding,const EPaddingMode PaddingMode,const TConstArrayView<float> Weights,const TConstArrayView<float> Biases,const FModelBuilderElement & SubLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277558)

Комментарий исходника

```
Make a new 1D Convolution Layer.

@param InputLength			Length of 1 dimensional input
@param InChannels			Number of channels in the input
@param OutChannels			Number of channels produced by the convolution
@param KernelSize			Size of the convolving kernel
@param Padding				The amount of padding added to both sides of the input
@param PaddingMode			"Zeros" or "Circular"
@param Weights				Convolutional layer weights
@param Biases				Convolutional layer biases
@param SubLayer				The sublayer to evaluate on the input
```

<a id="sym-277647"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeConv2d

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 603 · prototype

```
UE_API FModelBuilderElement UE::NNE::RuntimeBasic::FModelBuilder::MakeConv2d(const uint32 InputHeight,const uint32 InputWidth,const uint32 InChannels,const uint32 OutChannels,const uint32 KernelSize,const uint32 Stride,const uint32 Padding,const EPaddingMode PaddingMode,const TConstArrayView<float> Weights,const TConstArrayView<float> Biases,const FModelBuilderElement & SubLayer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277559)

Комментарий исходника

```
Make a new 2D Convolution Layer.

@param InputHeight			Height of the 2d flat buffer input
@param InputWidth				Width of the 2d flat buffer input
@param InChannels				Number of channels in the input
@param OutChannels			Number of channels produced by the convolution
@param KernelSize				Size of the convolving kernel
@param Stride					The stride of the cross correlation 
@param Padding				The amount of padding added to both sides of the input
@param PaddingMode			"Zeros" or "Circular"
@param Weights				Convolutional layer weights
@param Biases					Convolutional layer biases
@param SubLayer				The sublayer to evaluate on the input
```

<a id="sym-277648"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesCopy

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 619 · prototype

```
UE_API TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesCopy(const TConstArrayView<float> Values)
```

[Разбор связанной реализации](symbols-0278.md#sym-277566)

Комментарий исходника

```
Creates a array of values from a copy of the given array view
```

<a id="sym-277649"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesZero

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 622 · prototype

```
UE_API TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesZero(const uint32 Size)
```

[Разбор связанной реализации](symbols-0278.md#sym-277567)

Комментарий исходника

```
Creates a array of values set to zero of the given size
```

<a id="sym-277650"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesOne

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 625 · prototype

```
UE_API TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesOne(const uint32 Size)
```

[Разбор связанной реализации](symbols-0278.md#sym-277568)

Комментарий исходника

```
Creates a array of values set to one of the given size
```

<a id="sym-277651"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesConstant

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 628 · prototype

```
UE_API TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeValuesConstant(const uint32 Size,const float Value)
```

[Разбор связанной реализации](symbols-0278.md#sym-277569)

Комментарий исходника

```
Creates a array of values set to the provided constant value of the given size
```

<a id="sym-277652"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeWeightsRandomKaimingGaussian

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 631 · prototype

```
UE_API TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeWeightsRandomKaimingGaussian(const uint32 InputSize,const uint32 OutputSize,const float Scale=1.0f)
```

[Разбор связанной реализации](symbols-0278.md#sym-277570)

Комментарий исходника

```
Creates a array of weights randomly initialized using the Gaussian Kaiming method
```

<a id="sym-277653"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeWeightsRandomKaimingUniform

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 634 · prototype

```
UE_API TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeWeightsRandomKaimingUniform(const uint32 InputSize,const uint32 OutputSize,const float Scale=1.0f)
```

[Разбор связанной реализации](symbols-0278.md#sym-277571)

Комментарий исходника

```
Creates a array of weights randomly initialized using the Uniform Kaiming method
```

<a id="sym-277654"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeBiasesRandomKaimingGaussian

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 637 · prototype

```
UE_API TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeBiasesRandomKaimingGaussian(const uint32 Size,const float Scale=1.0f)
```

[Разбор связанной реализации](symbols-0278.md#sym-277572)

Комментарий исходника

```
Creates a array of biases randomly initialized using the Gaussian Kaiming method
```

<a id="sym-277655"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeBiasesRandomKaimingUniform

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 640 · prototype

```
UE_API TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeBiasesRandomKaimingUniform(const uint32 Size,const float Scale=1.0f)
```

[Разбор связанной реализации](symbols-0278.md#sym-277573)

Комментарий исходника

```
Creates a array of biases randomly initialized using the Uniform Kaiming method#
```

<a id="sym-277656"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeCompressedWeightsRandomKaimingGaussian

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 643 · prototype

```
UE_API void UE::NNE::RuntimeBasic::FModelBuilder::MakeCompressedWeightsRandomKaimingGaussian(TArrayView<uint16> & OutWeightsView,TArrayView<float> & OutWeightOffsetsView,TArrayView<float> & OutWeightScalesView,const uint32 InputSize,const uint32 OutputSize,const float Scale=1.0f)
```

[Разбор связанной реализации](symbols-0278.md#sym-277574)

Комментарий исходника

```
Creates a array of weights randomly initialized using the Gaussian Kaiming method and compresses them
```

<a id="sym-277657"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeCompressedWeightsRandomKaimingUniform

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 652 · prototype

```
UE_API void UE::NNE::RuntimeBasic::FModelBuilder::MakeCompressedWeightsRandomKaimingUniform(TArrayView<uint16> & OutWeightsView,TArrayView<float> & OutWeightOffsetsView,TArrayView<float> & OutWeightScalesView,const uint32 InputSize,const uint32 OutputSize,const float Scale=1.0f)
```

[Разбор связанной реализации](symbols-0278.md#sym-277575)

Комментарий исходника

```
Creates a array of weights randomly initialized using the Uniform Kaiming method and compresses them
```

<a id="sym-277658"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeInitialWeights

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 661 · prototype

```
UE_API TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeInitialWeights(const uint32 InputSize,const uint32 OutputSize,const FWeightInitializationSettings & WeightInitializationSettings=FWeightInitializationSettings ())
```

[Разбор связанной реализации](symbols-0278.md#sym-277576)

Комментарий исходника

```
Creates a array of weights initialized using the given settings
```

<a id="sym-277659"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeInitialBiases

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 667 · prototype

```
UE_API TArrayView<float> UE::NNE::RuntimeBasic::FModelBuilder::MakeInitialBiases(const uint32 OutputSize,const FWeightInitializationSettings & WeightInitializationSettings=FWeightInitializationSettings ())
```

[Разбор связанной реализации](symbols-0278.md#sym-277577)

Комментарий исходника

```
Creates a array of biases initialized using the given settings
```

<a id="sym-277660"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeInitialCompressedWeights

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 672 · prototype

```
UE_API void UE::NNE::RuntimeBasic::FModelBuilder::MakeInitialCompressedWeights(TArrayView<uint16> & OutWeightsView,TArrayView<float> & OutWeightOffsetsView,TArrayView<float> & OutWeightScalesView,const uint32 InputSize,const uint32 OutputSize,const FWeightInitializationSettings & WeightInitializationSettings=FWeightInitializationSettings ())
```

[Разбор связанной реализации](symbols-0278.md#sym-277578)

Комментарий исходника

```
Creates a array of weights randomly initialized using the given settings and compresses them
```

<a id="sym-277661"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSizesZero

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 681 · prototype

```
UE_API TArrayView<uint32> UE::NNE::RuntimeBasic::FModelBuilder::MakeSizesZero(const uint32 Size)
```

[Разбор связанной реализации](symbols-0278.md#sym-277579)

Комментарий исходника

```
Creates an array of sizes, initialized to zero.
```

<a id="sym-277662"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSizesLayerInputs

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 684 · prototype

```
UE_API TArrayView<uint32> UE::NNE::RuntimeBasic::FModelBuilder::MakeSizesLayerInputs(const TConstArrayView<FModelBuilderElement> Elements)
```

[Разбор связанной реализации](symbols-0278.md#sym-277580)

Комментарий исходника

```
Creates an array of sizes from an array of builder elements' input sizes.
```

<a id="sym-277663"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::MakeSizesLayerOutputs

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 687 · prototype

```
UE_API TArrayView<uint32> UE::NNE::RuntimeBasic::FModelBuilder::MakeSizesLayerOutputs(const TConstArrayView<FModelBuilderElement> Elements)
```

[Разбор связанной реализации](symbols-0278.md#sym-277581)

Комментарий исходника

```
Creates an array of sizes from an array of builder elements' output sizes.
```

<a id="sym-277664"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::Reset

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 692 · prototype

```
UE_API void UE::NNE::RuntimeBasic::FModelBuilder::Reset()
```

[Разбор связанной реализации](symbols-0278.md#sym-277560)

Комментарий исходника

```
Reset the builder clearing all memory.
```

<a id="sym-277665"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::GetWriteByteNum

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 697 · prototype

```
UE_API uint64 UE::NNE::RuntimeBasic::FModelBuilder::GetWriteByteNum(const FModelBuilderElement & Element) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277561)

Комментарий исходника

```
Get the number of bytes this builder currently wants to write for the given element.
```

<a id="sym-277666"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::WriteFileData

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 708 · prototype

```
UE_API void UE::NNE::RuntimeBasic::FModelBuilder::WriteFileData(TArrayView<uint8> OutFileData,uint32 & OutInputSize,uint32 & OutOutputSize,const FModelBuilderElement & Element) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277562)

Комментарий исходника

```
Write the Model to FileData. Use `GetWriteByteNum` to get the number of bytes this will write so that 
`FileData` can be allocated to the right size.

@param OutFileData			Output File data to write to
@param OutInputSize			Output for the number of float inputs to the model
@param OutOutputSize			Output for the number of float outputs from the model
@param Element				Builder element to write the model FileData for.
```

<a id="sym-277667"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::WriteFileData

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 719 · prototype

```
UE_API void UE::NNE::RuntimeBasic::FModelBuilder::WriteFileData(TArray<uint8> & OutFileData,uint32 & OutInputSize,uint32 & OutOutputSize,const FModelBuilderElement & Element) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277563)

Комментарий исходника

```
Write the model to the FileData. Use `GetWriteByteNum` to get the number of bytes this will write so that 
`FileData` can be allocated to the right size.

@param OutFileData			Output File data to write to
@param OutInputSize			Output for the number of float inputs to the model
@param OutOutputSize			Output for the number of float outputs from the model
@param Element				Builder element to write the model FileData for.
```

<a id="sym-277668"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::WriteFileDataAndReset

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 729 · prototype

```
UE_API void UE::NNE::RuntimeBasic::FModelBuilder::WriteFileDataAndReset(TArrayView<uint8> OutFileData,uint32 & OutInputSize,uint32 & OutOutputSize,const FModelBuilderElement & Element)
```

[Разбор связанной реализации](symbols-0278.md#sym-277564)

Комментарий исходника

```
Write the model to the FileData and Reset the builder clearing all memory used.

@param OutFileData			Output File data to write to
@param OutInputSize			Output for the number of float inputs to the model
@param OutOutputSize			Output for the number of float outputs from the model
@param Element				Builder element to write the model FileData for.
```

<a id="sym-277669"></a>

## UE::NNE::RuntimeBasic::FModelBuilder::WriteFileDataAndReset

Plugins/Experimental/NNERuntimeBasicCpu/Source/NNERuntimeBasicCpu/Public/NNERuntimeBasicCpuBuilder.h, строка 739 · prototype

```
UE_API void UE::NNE::RuntimeBasic::FModelBuilder::WriteFileDataAndReset(TArray<uint8> & OutFileData,uint32 & OutInputSize,uint32 & OutOutputSize,const FModelBuilderElement & Element)
```

[Разбор связанной реализации](symbols-0278.md#sym-277565)

Комментарий исходника

```
Write the model to the FileData and Reset the builder clearing all memory used.

@param OutFileData			Output File data to write to
@param OutInputSize			Output for the number of float inputs to the model
@param OutOutputSize			Output for the number of float outputs from the model
@param Element				Builder element to write the model FileData for.
```

<a id="sym-277670"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Internal/NNERuntimeCoreMLLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNNERuntimeCoreML,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-277671"></a>

## UE::NNERuntimeCoreML::Private::Details::CanCreateModel

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.cpp, строка 20 · function

```
CanCreateModelStatus UE::NNERuntimeCoreML::Private::Details::CanCreateModel(const TObjectPtr<UNNEModelData> ModelData,const FString & RuntimeName)
```

AST · строки 20–37

```
22 Вызывает check(ModelData != nullptr)
24 Объявляет — const TSharedPtr<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(RuntimeName);
25 Если (!SharedData.IsValid())
27   Возвращает CanCreateModelStatus::Fail
30 Объявляет — FModelData CoreMLModelData;
31 Если (!CoreMLModelData.Load(SharedData->GetView()) || !CoreMLModelData.CheckGUIDAndVersion(UNNERuntimeCoreML::GUID, UNNERuntimeCoreML::Version))
33   Возвращает CanCreateModelStatus::Fail
36 Возвращает CanCreateModelStatus::Ok
```

<a id="sym-277672"></a>

## UNNERuntimeCoreML::CanCreateModelData

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.cpp, строка 40 · function

```
UNNERuntimeCoreML::ECanCreateModelDataStatus UNNERuntimeCoreML::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 40–55

```
42 Если (FileData.IsEmpty())
44   Возвращает ECanCreateModelDataStatus::Fail
47 Объявляет — const bool bIsMLModel = FileType.Compare("mlmodel", ESearchCase::IgnoreCase) == 0;
48 Объявляет — const bool bIsMLPackage = FileType.Compare("mlpackage", ESearchCase::IgnoreCase) == 0;
49 Если (!bIsMLModel && !bIsMLPackage)
51   Возвращает ECanCreateModelDataStatus::FailFileIdNotSupported
54 Возвращает ECanCreateModelDataStatus::Ok
```

<a id="sym-277673"></a>

## UNNERuntimeCoreML::CreateModelData

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.cpp, строка 57 · function

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeCoreML::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

AST · строки 57–86

```
59 Объявляет — using namespace UE::NNERuntimeCoreML;
61 Если (CanCreateModelData(FileType, FileData, AdditionalFileData, FileId, TargetPlatform) != ECanCreateModelDataStatus::Ok)
63   Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Cannot create the model data with id %ls (Filetype: %ls)", *FileId.ToString(EGuidFormats::Digits).ToLower(), *FileType)
64   Возвращает {}
68 Объявляет — const bool bIsMLModel = FileType.Compare("mlmodel", ESearchCase::IgnoreCase) == 0;
70 Объявляет — FModelData ModelData { .GUID = UNNERuntimeCoreML::GUID, .Version = UNNERuntimeCoreML::Version, .ModelType = bIsMLModel ? EModelType::MLModel : EModelType::MLPackage, .FileDataView = FileData };
78 Объявляет — TArray64<uint8> Result;
79 Если (!ModelData.Store(Result))
81   Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Model data serialization failed")
82   Возвращает {}
85 Возвращает MakeShared<UE::NNE::FSharedModelData>(MakeSharedBufferFromArray(MoveTemp(Result)), 0)
```

<a id="sym-277674"></a>

## UNNERuntimeCoreML::GetModelDataIdentifier

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.cpp, строка 88 · function

```
FString UNNERuntimeCoreML::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 88–91

```
90 Возвращает FileId.ToString(EGuidFormats::Digits) + "-" + UNNERuntimeCoreML::GUID.ToString(EGuidFormats::Digits) + "-" + FString::FromInt(UNNERuntimeCoreML::Version)
```

<a id="sym-277675"></a>

## UNNERuntimeCoreML::GetRuntimeName

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.cpp, строка 93 · function

```
FString UNNERuntimeCoreML::GetRuntimeName() const
```

Возвращает результат TEXT с аргументами "NNERuntimeCoreML". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает TEXT("NNERuntimeCoreML")
```

<a id="sym-277676"></a>

## UNNERuntimeCoreMLCpuGpu::CanCreateModelCPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.cpp, строка 98 · function

```
UNNERuntimeCoreMLCpuGpu::ECanCreateModelCPUStatus UNNERuntimeCoreMLCpuGpu::CanCreateModelCPU(const TObjectPtr<UNNEModelData> ModelData) const
```

AST · строки 98–101

```
100 Возвращает UE::NNERuntimeCoreML::Private::Details::CanCreateModel<UNNERuntimeCoreMLCpuGpu::ECanCreateModelCPUStatus>(ModelData, GetRuntimeName())
```

<a id="sym-277677"></a>

## UNNERuntimeCoreMLCpuGpu::CanCreateModelGPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.cpp, строка 103 · function

```
UNNERuntimeCoreMLCpuGpu::ECanCreateModelGPUStatus UNNERuntimeCoreMLCpuGpu::CanCreateModelGPU(const TObjectPtr<UNNEModelData> ModelData) const
```

AST · строки 103–106

```
105 Возвращает UE::NNERuntimeCoreML::Private::Details::CanCreateModel<UNNERuntimeCoreMLCpuGpu::ECanCreateModelGPUStatus>(ModelData, GetRuntimeName())
```

<a id="sym-277678"></a>

## UNNERuntimeCoreMLCpuGpuNpu::CanCreateModelNPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.cpp, строка 108 · function

```
UNNERuntimeCoreMLCpuGpuNpu::ECanCreateModelNPUStatus UNNERuntimeCoreMLCpuGpuNpu::CanCreateModelNPU(const TObjectPtr<UNNEModelData> ModelData) const
```

AST · строки 108–114

```
110 Если (!UE::NNERuntimeCoreML::Private::IsNPUAvailable())
111   Возвращает UNNERuntimeCoreMLCpuGpuNpu::ECanCreateModelNPUStatus::Fail
113 Возвращает UE::NNERuntimeCoreML::Private::Details::CanCreateModel<UNNERuntimeCoreMLCpuGpuNpu::ECanCreateModelNPUStatus>(ModelData, GetRuntimeName())
```

<a id="sym-277679"></a>

## UNNERuntimeCoreMLCpuGpu::CreateModelCPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.cpp, строка 116 · function

```
TSharedPtr<UE::NNE::IModelCPU> UNNERuntimeCoreMLCpuGpu::CreateModelCPU(const TObjectPtr<UNNEModelData> ModelData)
```

AST · строки 116–128

```
118 Вызывает check(ModelData != nullptr)
119 Если (CanCreateModelCPU(ModelData) != ECanCreateModelCPUStatus::Ok)
121   Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Cannot create a CPU model from the model data with id %ls", *ModelData->GetFileId().ToString(EGuidFormats::Digits))
122   Возвращает TSharedPtr<UE::NNE::IModelCPU>()
125 Объявляет — const TSharedRef<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(GetRuntimeName()).ToSharedRef();
127 Возвращает MakeShared<UE::NNERuntimeCoreML::Private::FModelCoreMLCpu>(SharedData)
```

<a id="sym-277680"></a>

## UNNERuntimeCoreMLCpuGpu::CreateModelGPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.cpp, строка 130 · function

```
TSharedPtr<UE::NNE::IModelGPU> UNNERuntimeCoreMLCpuGpu::CreateModelGPU(const TObjectPtr<UNNEModelData> ModelData)
```

AST · строки 130–142

```
132 Вызывает check(ModelData != nullptr)
133 Если (CanCreateModelGPU(ModelData) != ECanCreateModelGPUStatus::Ok)
135   Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Cannot create a GPU model from the model data with id %ls", *ModelData->GetFileId().ToString(EGuidFormats::Digits))
136   Возвращает TSharedPtr<UE::NNE::IModelGPU>()
139 Объявляет — const TSharedRef<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(GetRuntimeName()).ToSharedRef();
141 Возвращает MakeShared<UE::NNERuntimeCoreML::Private::FModelCoreMLGpu>(SharedData)
```

<a id="sym-277681"></a>

## UNNERuntimeCoreMLCpuGpuNpu::CreateModelNPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.cpp, строка 144 · function

```
TSharedPtr<UE::NNE::IModelNPU> UNNERuntimeCoreMLCpuGpuNpu::CreateModelNPU(const TObjectPtr<UNNEModelData> ModelData)
```

AST · строки 144–156

```
146 Вызывает check(ModelData != nullptr)
147 Если (CanCreateModelNPU(ModelData) != ECanCreateModelNPUStatus::Ok)
149   Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Cannot create a NPU model from the model data with id %ls", *ModelData->GetFileId().ToString(EGuidFormats::Digits))
150   Возвращает TSharedPtr<UE::NNE::IModelNPU>()
153 Объявляет — const TSharedRef<UE::NNE::FSharedModelData> SharedData = ModelData->GetModelData(GetRuntimeName()).ToSharedRef();
155 Возвращает MakeShared<UE::NNERuntimeCoreML::Private::FModelCoreMLNpu>(SharedData)
```

<a id="sym-277682"></a>

## UNNERuntimeCoreML::~UNNERuntimeCoreML

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 21 · prototype

```
UNNERuntimeCoreML::~UNNERuntimeCoreML()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277683"></a>

## UNNERuntimeCoreML::GetRuntimeName

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 28 · prototype

```
FString UNNERuntimeCoreML::GetRuntimeName() const
```

[Разбор связанной реализации](symbols-0278.md#sym-277675)

Комментарий исходника

```
~ Begin INNERuntime Interface
```

<a id="sym-277684"></a>

## UNNERuntimeCoreML::CanCreateModelData

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 29 · prototype

```
ECanCreateModelDataStatus UNNERuntimeCoreML::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277688)

<a id="sym-277685"></a>

## UNNERuntimeCoreML::CreateModelData

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 30 · prototype

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeCoreML::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0278.md#sym-277673)

<a id="sym-277686"></a>

## UNNERuntimeCoreML::GetModelDataIdentifier

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 31 · prototype

```
FString UNNERuntimeCoreML::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277674)

<a id="sym-277687"></a>

## UNNERuntimeCoreML::GetRuntimeName

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 35 · function

```
FString UNNERuntimeCoreML::GetRuntimeName() const
```

AST · строки 35–35

```
35 Возвращает ""
```

<a id="sym-277688"></a>

## UNNERuntimeCoreML::CanCreateModelData

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 36 · function

```
ECanCreateModelDataStatus UNNERuntimeCoreML::CanCreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 36–36

```
36 Возвращает ECanCreateModelDataStatus::Fail
```

<a id="sym-277689"></a>

## UNNERuntimeCoreML::CreateModelData

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 37 · function

```
TSharedPtr<UE::NNE::FSharedModelData> UNNERuntimeCoreML::CreateModelData(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform)
```

AST · строки 37–37

```
37 Возвращает TSharedPtr<UE::NNE::FSharedModelData>()
```

<a id="sym-277690"></a>

## UNNERuntimeCoreML::GetModelDataIdentifier

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 38 · function

```
FString UNNERuntimeCoreML::GetModelDataIdentifier(const FString & FileType,TConstArrayView64<uint8> FileData,const TMap<FString,TConstArrayView64<uint8>> & AdditionalFileData,const FGuid & FileId,const ITargetPlatform * TargetPlatform) const
```

AST · строки 38–38

```
38 Возвращает ""
```

<a id="sym-277691"></a>

## UNNERuntimeCoreMLCpuGpu::~UNNERuntimeCoreMLCpuGpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 49 · prototype

```
UNNERuntimeCoreMLCpuGpu::~UNNERuntimeCoreMLCpuGpu()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277692"></a>

## UNNERuntimeCoreMLCpuGpu::CanCreateModelCPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 53 · prototype

```
ECanCreateModelCPUStatus UNNERuntimeCoreMLCpuGpu::CanCreateModelCPU(const TObjectPtr<UNNEModelData> ModelData) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277696)

Комментарий исходника

```
~ Begin INNERuntimeCPU Interface
```

<a id="sym-277693"></a>

## UNNERuntimeCoreMLCpuGpu::CreateModelCPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 54 · prototype

```
TSharedPtr<UE::NNE::IModelCPU> UNNERuntimeCoreMLCpuGpu::CreateModelCPU(const TObjectPtr<UNNEModelData> ModelData)
```

[Разбор связанной реализации](symbols-0278.md#sym-277679)

<a id="sym-277694"></a>

## UNNERuntimeCoreMLCpuGpu::CanCreateModelGPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 58 · prototype

```
ECanCreateModelGPUStatus UNNERuntimeCoreMLCpuGpu::CanCreateModelGPU(const TObjectPtr<UNNEModelData> ModelData) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277698)

Комментарий исходника

```
~ Begin INNERuntimeGPU Interface
```

<a id="sym-277695"></a>

## UNNERuntimeCoreMLCpuGpu::CreateModelGPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 59 · prototype

```
TSharedPtr<UE::NNE::IModelGPU> UNNERuntimeCoreMLCpuGpu::CreateModelGPU(const TObjectPtr<UNNEModelData> ModelData)
```

[Разбор связанной реализации](symbols-0278.md#sym-277680)

<a id="sym-277696"></a>

## UNNERuntimeCoreMLCpuGpu::CanCreateModelCPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 63 · function

```
ECanCreateModelCPUStatus UNNERuntimeCoreMLCpuGpu::CanCreateModelCPU(const TObjectPtr<UNNEModelData> ModelData) const
```

AST · строки 63–63

```
63 Возвращает ECanCreateModelCPUStatus::Fail
```

<a id="sym-277697"></a>

## UNNERuntimeCoreMLCpuGpu::CreateModelCPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 64 · function

```
TSharedPtr<UE::NNE::IModelCPU> UNNERuntimeCoreMLCpuGpu::CreateModelCPU(const TObjectPtr<UNNEModelData> ModelData)
```

AST · строки 64–64

```
64 Возвращает TSharedPtr<UE::NNE::IModelCPU>()
```

<a id="sym-277698"></a>

## UNNERuntimeCoreMLCpuGpu::CanCreateModelGPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 68 · function

```
ECanCreateModelGPUStatus UNNERuntimeCoreMLCpuGpu::CanCreateModelGPU(const TObjectPtr<UNNEModelData> ModelData) const
```

AST · строки 68–68

```
68 Возвращает ECanCreateModelGPUStatus::Fail
```

<a id="sym-277699"></a>

## UNNERuntimeCoreMLCpuGpu::CreateModelGPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 69 · function

```
TSharedPtr<UE::NNE::IModelGPU> UNNERuntimeCoreMLCpuGpu::CreateModelGPU(const TObjectPtr<UNNEModelData> ModelData)
```

AST · строки 69–69

```
69 Возвращает TSharedPtr<UE::NNE::IModelGPU>()
```

<a id="sym-277700"></a>

## UNNERuntimeCoreMLCpuGpuNpu::~UNNERuntimeCoreMLCpuGpuNpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 80 · prototype

```
UNNERuntimeCoreMLCpuGpuNpu::~UNNERuntimeCoreMLCpuGpuNpu()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277701"></a>

## UNNERuntimeCoreMLCpuGpuNpu::CanCreateModelNPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 84 · prototype

```
ECanCreateModelNPUStatus UNNERuntimeCoreMLCpuGpuNpu::CanCreateModelNPU(const TObjectPtr<UNNEModelData> ModelData) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277703)

Комментарий исходника

```
~ Begin INNERuntimeNPU Interface
```

<a id="sym-277702"></a>

## UNNERuntimeCoreMLCpuGpuNpu::CreateModelNPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 85 · prototype

```
TSharedPtr<UE::NNE::IModelNPU> UNNERuntimeCoreMLCpuGpuNpu::CreateModelNPU(const TObjectPtr<UNNEModelData> ModelData)
```

[Разбор связанной реализации](symbols-0278.md#sym-277681)

<a id="sym-277703"></a>

## UNNERuntimeCoreMLCpuGpuNpu::CanCreateModelNPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 89 · function

```
ECanCreateModelNPUStatus UNNERuntimeCoreMLCpuGpuNpu::CanCreateModelNPU(const TObjectPtr<UNNEModelData> ModelData) const
```

AST · строки 89–89

```
89 Возвращает ECanCreateModelNPUStatus::Fail
```

<a id="sym-277704"></a>

## UNNERuntimeCoreMLCpuGpuNpu::CreateModelNPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreML.h, строка 90 · function

```
TSharedPtr<UE::NNE::IModelNPU> UNNERuntimeCoreMLCpuGpuNpu::CreateModelNPU(const TObjectPtr<UNNEModelData> ModelData)
```

AST · строки 90–90

```
90 Возвращает TSharedPtr<UE::NNE::IModelNPU>()
```

<a id="sym-277705"></a>

## UE::NNERuntimeCoreML::Private::Detail::InstanceTypeTrait::GetComputeUnits

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 59 · function

```
MLComputeUnits UE::NNERuntimeCoreML::Private::Detail::InstanceTypeTrait::GetComputeUnits()
```

AST · строки 59–59

```
59 Возвращает MLComputeUnitsCPUOnly
```

<a id="sym-277706"></a>

## UE::NNERuntimeCoreML::Private::Detail::InstanceTypeTrait::GetComputeUnits

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 64 · function

```
MLComputeUnits UE::NNERuntimeCoreML::Private::Detail::InstanceTypeTrait::GetComputeUnits()
```

AST · строки 64–64

```
64 Возвращает MLComputeUnitsCPUAndGPU
```

<a id="sym-277707"></a>

## UE::NNERuntimeCoreML::Private::Detail::InstanceTypeTrait::GetComputeUnits

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 69 · function

```
MLComputeUnits UE::NNERuntimeCoreML::Private::Detail::InstanceTypeTrait::GetComputeUnits()
```

AST · строки 69–69

```
69 Возвращает MLComputeUnitsCPUAndNeuralEngine
```

<a id="sym-277708"></a>

## UE::NNERuntimeCoreML::Private::Detail::GenerateUniqueTempDirPath

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 72 · function

```
FString UE::NNERuntimeCoreML::Private::Detail::GenerateUniqueTempDirPath(const FString & BasePath)
```

AST · строки 72–81

```
74 Объявляет — FString UniqueDirPath;
75 Тело цикла — do
77   Записывает в UniqueDirPath значение FPaths::Combine(BasePath, *FString::Printf(TEXT("CoreMLModel_%s"), *FGuid::NewGuid().ToString()))
75 Условие продолжения — (IFileManager::Get().DirectoryExists(*UniqueDirPath))
80 Возвращает UniqueDirPath
```

<a id="sym-277709"></a>

## UE::NNERuntimeCoreML::Private::Detail::FillNSArrayShapeAndStrideFromNNEShape

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 83 · function

```
void UE::NNERuntimeCoreML::Private::Detail::FillNSArrayShapeAndStrideFromNNEShape(const NNE::FTensorShape & TensorShape,NSMutableArray<NSNumber * > * Shape,NSMutableArray<NSNumber * > * Strides)
```

AST с фрагментами · строки 83–110

```
85 Объявляет — TArray<int32, TInlineAllocator<NNE::FTensorShape::MaxRank>> StridesData;
86 Объявляет — int32 OngoingStride = 1;
87 Объявляет — const int32 Rank = TensorShape.Rank();
89 Вызывает check(Rank > 0)
90 Вызывает StridesData.SetNum(Rank)
91 Цикл — for (int32 i = Rank-1; i >= 0 ; --i)
93   Объявляет — int32 DimSize = static_cast<int32>(TensorShape.GetData()[i]);
95   Записывает в StridesData[i] значение OngoingStride
96   Обновляет OngoingStride операцией *= с DimSize
98 Вызывает check(OngoingStride == TensorShape.Volume())
100 Фрагмент с неоднозначным синтаксисом — [Shape removeAllObjects]; [Strides removeAllObjects]
101 Операция — ;
102 Цикл — for (int32 i = 0; i < Rank ; ++i)
104   Объявляет — int32 DimSize = static_cast<int32>(TensorShape.GetData()[i]);
105   Объявляет — int32 DimStride = StridesData[i];
107   Фрагмент с неоднозначным синтаксисом — [Shape addObject:[NSNumber numberWithInt:DimSize]]; [Strides addObject:[NSNumber numberWithInt:DimStride]]
108   Операция — ;
```

<a id="sym-277710"></a>

## UE::NNERuntimeCoreML::Private::Detail::GetTypeFromMultiArrayDataType

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 112 · function

```
ENNETensorDataType UE::NNERuntimeCoreML::Private::Detail::GetTypeFromMultiArrayDataType(MLMultiArrayDataType Type)
```

AST · строки 112–123

```
114 Выбор ветви — switch(Type)
116   Ветка MLMultiArrayDataTypeInt32
116     Возвращает ENNETensorDataType::Int32
117   Ветка MLMultiArrayDataTypeFloat16
117     Возвращает ENNETensorDataType::Half
118   Ветка MLMultiArrayDataTypeFloat32
118     Возвращает ENNETensorDataType::Float
119   Ветка MLMultiArrayDataTypeFloat64
119     Возвращает ENNETensorDataType::Double
120   Ветка default
121     Возвращает ENNETensorDataType::None
```

<a id="sym-277711"></a>

## UE::NNERuntimeCoreML::Private::Detail::GetMultiArrayDataTypeFromType

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 125 · function

```
MLMultiArrayDataType UE::NNERuntimeCoreML::Private::Detail::GetMultiArrayDataTypeFromType(ENNETensorDataType Type)
```

AST · строки 125–137

```
127 Выбор ветви — switch(Type)
129   Ветка ENNETensorDataType::Int32
129     Возвращает MLMultiArrayDataTypeInt32
130   Ветка ENNETensorDataType::Half
130     Возвращает MLMultiArrayDataTypeFloat16
131   Ветка ENNETensorDataType::Float
131     Возвращает MLMultiArrayDataTypeFloat32
132   Ветка ENNETensorDataType::Double
132     Возвращает MLMultiArrayDataTypeFloat64
133   Ветка default
134     Вызывает unimplemented()
135     Возвращает MLMultiArrayDataTypeFloat32
```

<a id="sym-277712"></a>

## UE::NNERuntimeCoreML::Private::Detail::GetShapeDataFromNSArray

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 139 · function

```
TArray<T,TInlineAllocator<NNE::FTensorShape::MaxRank>> UE::NNERuntimeCoreML::Private::Detail::GetShapeDataFromNSArray(const NSArray<NSNumber * > * Shape)
```

AST с фрагментами · строки 139–147

```
141 Объявляет — TArray<T, TInlineAllocator<NNE::FTensorShape::MaxRank>> Data;
142 Фрагмент с неоднозначным синтаксисом — for(NSNumber* Dim in Shape) { Data.Emplace(static_cast<T>(Dim.intValue)); } return Data;
```

<a id="sym-277713"></a>

## UE::NNERuntimeCoreML::Private::Detail::GetTensorDescAndFeatureNamesFromMLDescription

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 149 · function

```
bool UE::NNERuntimeCoreML::Private::Detail::GetTensorDescAndFeatureNamesFromMLDescription(TArray<NNE::FTensorDesc> & TensorDescs,TArray<FString> & FeatureNames,const NSDictionary<NSString *,MLFeatureDescription * > * FeatureDictionary,const bool AreUndefinedShapesAnError,const FString & Context)
```

AST с фрагментами · строки 149–220

```
155 Вызывает TensorDescs.Reset()
156 Вызывает FeatureNames.Reset()
157 Объявляет — bool AllTensorDescsValid = true;
159 Если (FeatureDictionary == nullptr)
161   Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Invalid feature dictionary for model %ls. Was nullptr expecting a valid dictionary.", *Context)
162   Возвращает false
165 Фрагмент с неоднозначным синтаксисом — for(NSString* Key in FeatureDictionary) { MLFeatureDescription* FeatureDescription = FeatureDictionary[Key]; const FString FeatureName = FeatureDescription.name; if (FeatureDescription.optional) { UE_LOGF(LogNNERuntimeCoreML, Error, "Optional feature are not supported but %ls feature %ls is optional.", *Context, *FeatureName); TensorDescs.Reset(); FeatureNames.Reset(); return false; } if (FeatureDescription.type != MLFeatureTypeMultiArray) { UE_LOGF(LogNNERuntimeCoreML, Error, "Plugin is experimental: Only MultiArray are supported at the moment but %ls feature %ls is not", *Context, *FeatureName); TensorDescs.Reset(); FeatureNames.Reset(); return false; } if (FeatureDescription.multiArrayConstraint.shape.count != 0) { const TArray<int32, TInlineAllocator<NNE::FTensorShape::MaxRank>> SymbolicShapeData = GetShapeDataFromNSArray<int32>(FeatureDescription.multiArrayConstraint.shape); const ENNETensorDataType DataType = GetTypeFromMultiArrayDataType(FeatureDescription.multiArrayConstraint.dataType); const NNE::FSymbolicTensorShape SymbolicShape = NNE::FSymbolicTensorShape::Make(SymbolicShapeData); const NNE::FTensorDesc SymbolicTensor = NNE::FTensorDesc::Make(FeatureName, SymbolicShape, DataType); TensorDescs.Emplace(SymbolicTensor); } else // undefined MultiArray shape { if (AreUndefinedShapesAnError) { UE_LOGF(LogNNERuntimeCoreML, Error, "MultiArray features need to define a shape but %ls feature %ls does not", *Context, *FeatureName); TensorDescs.Reset(); FeatureNames.Reset(); return false; } else { AllTensorDescsValid = false; } } FeatureNames.Emplace(FeatureName); } if (!AllTensorDescsValid) { //if some CoreML features could not be expressed as TensorDescs we dont expose any of the metadata (or indices won't match). //however we still have registered there names so we will be able to run inference. TensorDescs.Reset(); } return true;
```

<a id="sym-277714"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::~FModelInstanceCoreMLBase

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 225 · function

```
UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::~FModelInstanceCoreMLBase()
```

AST с фрагментами · строки 225–230

```
227 Ветка препроцессора — #if defined(__APPLE__)
228   Фрагмент с неоднозначным синтаксисом — [CoreMLModelInstance release]
228   Операция — ;
```

<a id="sym-277715"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetInputTensorDescs

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 233 · function

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetInputTensorDescs() const
```

AST · строки 233–236

```
235 Возвращает InputSymbolicTensors
```

<a id="sym-277716"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetOutputTensorDescs

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 239 · function

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetOutputTensorDescs() const
```

AST · строки 239–242

```
241 Возвращает OutputSymbolicTensors
```

<a id="sym-277717"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetInputTensorShapes

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 245 · function

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetInputTensorShapes() const
```

AST · строки 245–248

```
247 Возвращает InputTensorShapes
```

<a id="sym-277718"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetOutputTensorShapes

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 251 · function

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetOutputTensorShapes() const
```

AST · строки 251–254

```
253 Возвращает OutputTensorShapes
```

<a id="sym-277719"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::SetInputTensorShapes

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 257 · function

```
FModelInstanceCoreMLCpu::ESetInputTensorShapesStatus UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::SetInputTensorShapes(TConstArrayView<NNE::FTensorShape> InInputShapes)
```

AST · строки 257–295

```
259 Вызывает InputTensorShapes.Reset(InInputShapes.Num())
260 Вызывает OutputTensorShapes.Reset()
262 Если (InInputShapes.Num() != InputSymbolicTensors.Num())
264   Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Number of input shapes does not match number of input tensors")
265   Возвращает FModelInstanceCoreMLCpu::ESetInputTensorShapesStatus::Fail
268 Цикл — for (int32 i = 0; i < InInputShapes.Num(); ++i)
270   Объявляет — const NNE::FTensorDesc SymbolicDesc = InputSymbolicTensors[i];
271   Если (!InInputShapes[i].IsCompatibleWith(SymbolicDesc.GetShape()))
273     Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Input shape does not match input tensor %ls of index %d", *SymbolicDesc.GetName(), i)
274     Возвращает FModelInstanceCoreMLCpu::ESetInputTensorShapesStatus::Fail
278 Записывает в InputTensorShapes значение InInputShapes
281 Перебор — for (NNE::FTensorDesc SymbolicTensorDesc : OutputSymbolicTensors)
283   Если (SymbolicTensorDesc.GetShape().IsConcrete())
285     Объявляет — NNE::FTensorShape TensorShape = NNE::FTensorShape::MakeFromSymbolic(SymbolicTensorDesc.GetShape());
286     Вызывает OutputTensorShapes.Emplace(TensorShape)
289 Если (OutputTensorShapes.Num() != OutputSymbolicTensors.Num())
291   Вызывает OutputTensorShapes.Reset()
294 Возвращает FModelInstanceCoreMLCpu::ESetInputTensorShapesStatus::Ok
```

<a id="sym-277720"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::RunSync

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 298 · function

```
FModelInstanceCoreMLCpu::ERunSyncStatus UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::RunSync(TConstArrayView<NNE::FTensorBindingCPU> InInputBindings,TConstArrayView<NNE::FTensorBindingCPU> InOutputBindings)
```

AST с фрагментами · строки 298–407

```
300 Ветка препроцессора — #if defined(__APPLE__)
301   Операция — SCOPED_AUTORELEASE_POOL
303   Если (InputTensorShapes.IsEmpty())
305     Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Input shapes are not set, please call SetInputTensorShapes.")
306     Возвращает FModelInstanceCoreMLCpu::ERunSyncStatus::Fail
309   Вызывает check(InputSymbolicTensors.Num() == InputTensorShapes.Num())
311   Если (InInputBindings.Num() != InputTensorShapes.Num())
313     Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Input bindings need to match input tensor descriptor count (got %d, expected %d).", InInputBindings.Num(), InputTensorShapes.Num())
314     Возвращает FModelInstanceCoreMLCpu::ERunSyncStatus::Fail
317   Если (!InOutputBindings.IsEmpty() && InOutputBindings.Num() != OutputFeatureNames.Num())
319     Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Output binding can be empty or needs to match output feature count (got %d, expected %d).", InOutputBindings.Num(), OutputFeatureNames.Num())
320     Возвращает FModelInstanceCoreMLCpu::ERunSyncStatus::Fail
323   Операция — NSMutableDictionary<NSString*, MLFeatureValue*>* InputFeatureValueByNames = [NSMutableDictionary dictionaryWithCapacity:InInputBindings.Num()
325   Цикл — for(int i = 0; i < InputFeatureNames.Num(); ++i)
327     Объявляет — NSError* ErrorCreatingInput = nullptr;
328     Объявляет — NNE::FTensorShape& InputTensorShape = InputTensorShapes[i];
329     Объявляет — NSMutableArray* Shape = [NSMutableArray arrayWithCapacity:InputTensorShape.Rank()]; NSMutableArray* Strides = [NSMutableArray arrayWithCapacity:InputTensorShape.Rank()]; MLMultiArrayDataType CoreMLMultiArrayDataType = Detail::GetMultiArrayDataTypeFromType(InputSymbolicTensors[i].GetDataType());
333     Вызывает Detail::FillNSArrayShapeAndStrideFromNNEShape(InputTensorShape, Shape, Strides)
335     Объявляет — MLMultiArray* InputMultiArray = [[[MLMultiArray alloc] initWithDataPointer:(void *) InInputBindings[i].Data
336     Операция — shape:Shape dataType:CoreMLMultiArrayDataType strides:Strides deallocator:^(void * _Nonnull bytes) {}
340     Операция — error: &ErrorCreatingInput] autorelease];
343     Если (ErrorCreatingInput != nullptr)
345       Объявляет — FString Error = [ErrorCreatingInput localizedDescription]; UE_LOGF(LogNNERuntimeCoreML, Error, "Failed to create the input (%ls)", *Error);
347       Возвращает FModelInstanceCoreMLCpu::ERunSyncStatus::Fail
350     Фрагмент с неоднозначным синтаксисом — [InputFeatureValueByNames setObject:[MLFeatureValue featureValueWithMultiArray:InputMultiArray]
350     Операция — forKey:[NSString stringWithFString:InputFeatureNames[i]]];
353   Объявляет — CoreMLInputWrapper* InputFeatureProvider = [[[CoreMLInputWrapper alloc] init] autorelease]; InputFeatureProvider.featureByNames = InputFeatureValueByNames;
357   Объявляет — NSError* ErrorRunningInference = nullptr;
358   Объявляет — MLPredictionOptions* PredictionOptions = [[[MLPredictionOptions alloc] init] autorelease]; id<MLFeatureProvider> OutFeatureProvider = [CoreMLModelInstance predictionFromFeatures:InputFeatureProvider options:PredictionOptions error:&ErrorRunningInference];
362   Если (ErrorRunningInference != nullptr)
364     Объявляет — FString Error = [ErrorRunningInference localizedDescription]; UE_LOGF(LogNNERuntimeCoreML, Error, "Failed to run inference (%ls)", *Error);
366     Возвращает FModelInstanceCoreMLCpu::ERunSyncStatus::Fail
368   Если (!OutFeatureProvider)
370     Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "No output feature provider was returned")
371     Возвращает FModelInstanceCoreMLCpu::ERunSyncStatus::Fail
374   Вызывает OutputTensorShapes.Reset()
375   Цикл — for(int i = 0; i < OutputFeatureNames.Num(); ++i)
377     Объявляет — NSString* FeatureName = [NSString stringWithFString:OutputFeatureNames[i]]; MLMultiArray* OutputMultiArray = [OutFeatureProvider featureValueForName:FeatureName].multiArrayValue;
381     Объявляет — const TArray<uint32, TInlineAllocator<NNE::FTensorShape::MaxRank>> ShapeData = Detail::GetShapeDataFromNSArray<uint32>(OutputMultiArray.shape);
382     Объявляет — const NNE::FTensorShape Shape = NNE::FTensorShape::Make(ShapeData);
384     Вызывает OutputTensorShapes.Emplace(Shape)
387     Если (!InOutputBindings.IsEmpty() && InOutputBindings[i].Data)
389       Объявляет — const int32 ElementSize = NNE::GetTensorDataTypeSizeInBytes(Detail::GetTypeFromMultiArrayDataType(OutputMultiArray.dataType));
392       Объявляет — const uint64 LogicalSizeInBytes = static_cast<uint64>(OutputMultiArray.count) * ElementSize;
394       Если (InOutputBindings[i].SizeInBytes >= LogicalSizeInBytes)
396         Фрагмент с неоднозначным синтаксисом — [OutputMultiArray getBytesWithHandler:^(
396         Объявляет — const void* bytes, NSInteger size) { FMemory::Memcpy(InOutputBindings[i].Data, bytes, LogicalSizeInBytes);
398       Фрагмент с неоднозначным синтаксисом — ]
398       Операция — ;
401   Фрагмент с неоднозначным синтаксисом — }
403   Возвращает FModelInstanceCoreMLCpu::ERunSyncStatus::Ok
404   Ветка препроцессора — #else // !defined(__APPLE__)
405     Возвращает FModelInstanceCoreMLCpu::ERunSyncStatus::Fail
```

<a id="sym-277721"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::Init

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 410 · function

```
bool UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::Init(TConstArrayView64<uint8> ModelData)
```

AST с фрагментами · строки 410–523

```
412 Вызывает SCOPED_NAMED_EVENT_TEXT("FModelInstanceCoreMLBase::Init", FColor::Magenta)
414 Ветка препроцессора — #if defined(__APPLE__)
416   Операция — SCOPED_AUTORELEASE_POOL
418   Объявляет — using namespace UE::NNERuntimeCoreML;
420   Объявляет — FModelData CoreMLModelData;
421   Если (!CoreMLModelData.Load(ModelData))
423     Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Failed to read model data.")
424     Возвращает false
428   Объявляет — FString ProjIntermediateDir = FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir());
429   Объявляет — FString TempDirForModel = Detail::GenerateUniqueTempDirPath(ProjIntermediateDir);
430   Объявляет — FString Filepath;
431   Если (CoreMLModelData.ModelType == EModelType::MLModel)
433     Записывает в Filepath значение FPaths::Combine(TempDirForModel, TEXT("CoreMLModel.mlmodel"))
434     Если (!FFileHelper::SaveArrayToFile(CoreMLModelData.FileDataView, *Filepath))
436       Вызывает IFileManager::Get().DeleteDirectory(*TempDirForModel, false, true)
437       Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Could not write model to disk at path %ls.", *Filepath)
438       Возвращает false
441   Иначе
441     Если (CoreMLModelData.ModelType == EModelType::MLPackage)
443       Записывает в Filepath значение FPaths::Combine(TempDirForModel, TEXT("CoreMLModel.mlpackage"))
444       Если (FPaths::DirectoryExists(Filepath))
446         Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
447         Если (!PlatformFile.DeleteDirectoryRecursively(*Filepath))
449           Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Failed to delete directory %ls", *Filepath)
450           Возвращает false
454       Если (!SaveArrayToDirectory(CoreMLModelData.FileDataView, *Filepath))
456         Вызывает IFileManager::Get().DeleteDirectory(*TempDirForModel, false, true)
457         Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Could not write model to disk at path %ls.", *Filepath)
458         Возвращает false
461     Иначе
463       Вызывает checkf(false, TEXT("Unexpected ModelType %i."), static_cast<int32>(CoreMLModelData.ModelType))
464       Возвращает false
468   Объявляет — NSURL* ModelURL = [NSURL fileURLWithPath:[NSString stringWithFString:Filepath]]; NSError* ErrorCompilationObj = nullptr;
470   Объявляет — NSURL* CompiledModelURL = [MLModel compileModelAtURL:ModelURL error:&ErrorCompilationObj];
471   Если (ErrorCompilationObj != nullptr)
473     Вызывает IFileManager::Get().DeleteDirectory(*TempDirForModel, false, true)
474     Объявляет — FString Error = [ErrorCompilationObj localizedDescription]; UE_LOGF(LogNNERuntimeCoreML, Error, "Failed to compile model (%ls)", *Error);
476     Возвращает false
478   Если (!IFileManager::Get().DeleteDirectory(*TempDirForModel, false, true))
480     Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Could not cleanup model temp directory %ls.", *TempDirForModel)
484   Объявляет — NSError* ErrorCreationObj = nullptr;
485   Объявляет — MLModelConfiguration* ModelConfiguration = [[[MLModelConfiguration alloc] init] autorelease]; ModelConfiguration.computeUnits = Detail::InstanceTypeTrait<InstanceType>::GetComputeUnits();
489   Объявляет — MLModel* ModelInstance = [MLModel modelWithContentsOfURL:CompiledModelURL configuration:ModelConfiguration error:&ErrorCreationObj];
491   Если (ErrorCreationObj != nullptr)
493     Объявляет — FString Error = [ErrorCreationObj localizedDescription]; UE_LOGF(LogNNERuntimeCoreML, Error, "Failed to make an instance from compiled model (%ls)", *Error);
495     Возвращает false
499   Если (!Detail::GetTensorDescAndFeatureNamesFromMLDescription( InputSymbolicTensors, InputFeatureNames, ModelInstance.modelDescription.inputDescriptionsByName, true, TEXT("inputs")))
504     Возвращает false
506   Если (!Detail::GetTensorDescAndFeatureNamesFromMLDescription( OutputSymbolicTensors, OutputFeatureNames, ModelInstance.modelDescription.outputDescriptionsByName, false, TEXT("outputs")))
511     Возвращает false
515   Записывает в CoreMLModelInstance значение ModelInstance
517   Фрагмент с неоднозначным синтаксисом — [CoreMLModelInstance retain]
517   Операция — ;
519   Возвращает true
520   Ветка препроцессора — #else // !defined(__APPLE__)
521     Возвращает false
```

<a id="sym-277722"></a>

## UE::NNERuntimeCoreML::Private::FModelCoreMLCpu::CreateModelInstanceCPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 525 · function

```
TSharedPtr<NNE::IModelInstanceCPU> UE::NNERuntimeCoreML::Private::FModelCoreMLCpu::CreateModelInstanceCPU()
```

AST · строки 525–537

```
527 Объявляет — TSharedPtr<FModelInstanceCoreMLCpu> ModelInstance = MakeShared<FModelInstanceCoreMLCpu>();
528 Объявляет — bool IsModelInitialized = ModelInstance->Init(ModelData->GetView());
530 Если (!IsModelInitialized)
532   Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Cannot initialize model instance")
533   Возвращает TSharedPtr<NNE::IModelInstanceCPU>()
536 Возвращает ModelInstance
```

<a id="sym-277723"></a>

## UE::NNERuntimeCoreML::Private::FModelCoreMLGpu::CreateModelInstanceGPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 539 · function

```
TSharedPtr<NNE::IModelInstanceGPU> UE::NNERuntimeCoreML::Private::FModelCoreMLGpu::CreateModelInstanceGPU()
```

AST · строки 539–551

```
541 Объявляет — TSharedPtr<FModelInstanceCoreMLGpu> ModelInstance = MakeShared<FModelInstanceCoreMLGpu>();
542 Объявляет — bool IsModelInitialized = ModelInstance->Init(ModelData->GetView());
544 Если (!IsModelInitialized)
546   Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Cannot initialize model instance")
547   Возвращает TSharedPtr<NNE::IModelInstanceGPU>()
550 Возвращает ModelInstance
```

<a id="sym-277724"></a>

## UE::NNERuntimeCoreML::Private::FModelCoreMLNpu::CreateModelInstanceNPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 553 · function

```
TSharedPtr<NNE::IModelInstanceNPU> UE::NNERuntimeCoreML::Private::FModelCoreMLNpu::CreateModelInstanceNPU()
```

AST · строки 553–565

```
555 Объявляет — TSharedPtr<FModelInstanceCoreMLNpu> ModelInstance = MakeShared<FModelInstanceCoreMLNpu>();
556 Объявляет — bool IsModelInitialized = ModelInstance->Init(ModelData->GetView());
558 Если (!IsModelInitialized)
560   Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Cannot initialize model instance")
561   Возвращает TSharedPtr<NNE::IModelInstanceNPU>()
564 Возвращает ModelInstance
```

<a id="sym-277725"></a>

## UE::NNERuntimeCoreML::Private::FModelCoreMLCpu::FModelCoreMLCpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 567 · function

```
UE::NNERuntimeCoreML::Private::FModelCoreMLCpu::FModelCoreMLCpu(TSharedRef<UE::NNE::FSharedModelData> InModelData)
```

AST · строки 567–570

```
567 Инициализирует — : ModelData(InModelData)
569 Пустое тело функции.
```

<a id="sym-277726"></a>

## UE::NNERuntimeCoreML::Private::FModelCoreMLGpu::FModelCoreMLGpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 572 · function

```
UE::NNERuntimeCoreML::Private::FModelCoreMLGpu::FModelCoreMLGpu(TSharedRef<UE::NNE::FSharedModelData> InModelData)
```

AST · строки 572–575

```
572 Инициализирует — : ModelData(InModelData)
574 Пустое тело функции.
```

<a id="sym-277727"></a>

## UE::NNERuntimeCoreML::Private::FModelCoreMLNpu::FModelCoreMLNpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.cpp, строка 577 · function

```
UE::NNERuntimeCoreML::Private::FModelCoreMLNpu::FModelCoreMLNpu(TSharedRef<UE::NNE::FSharedModelData> InModelData)
```

AST · строки 577–580

```
577 Инициализирует — : ModelData(InModelData)
579 Пустое тело функции.
```

<a id="sym-277728"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::FModelInstanceCoreMLBase

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 29 · prototype

```
UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::FModelInstanceCoreMLBase()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277729"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::~FModelInstanceCoreMLBase

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 30 · prototype

```
UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::~FModelInstanceCoreMLBase()
```

[Разбор связанной реализации](symbols-0278.md#sym-277714)

<a id="sym-277730"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::Init

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 35 · prototype

```
bool UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::Init(TConstArrayView64<uint8> ModelData)
```

[Разбор связанной реализации](symbols-0278.md#sym-277721)

<a id="sym-277731"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetInputTensorDescs

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 37 · prototype

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetInputTensorDescs() const
```

[Разбор связанной реализации](symbols-0278.md#sym-277715)

<a id="sym-277732"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetOutputTensorDescs

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 38 · prototype

```
TConstArrayView<NNE::FTensorDesc> UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetOutputTensorDescs() const
```

[Разбор связанной реализации](symbols-0278.md#sym-277716)

<a id="sym-277733"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetInputTensorShapes

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 39 · prototype

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetInputTensorShapes() const
```

[Разбор связанной реализации](symbols-0278.md#sym-277717)

<a id="sym-277734"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetOutputTensorShapes

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 40 · prototype

```
TConstArrayView<NNE::FTensorShape> UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::GetOutputTensorShapes() const
```

[Разбор связанной реализации](symbols-0278.md#sym-277718)

<a id="sym-277735"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::SetInputTensorShapes

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 41 · prototype

```
ESetInputTensorShapesStatus UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::SetInputTensorShapes(TConstArrayView<NNE::FTensorShape> InInputShapes)
```

[Разбор связанной реализации](symbols-0278.md#sym-277719)

<a id="sym-277736"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::RunSync

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 42 · prototype

```
ERunSyncStatus UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLBase::RunSync(TConstArrayView<NNE::FTensorBindingCPU> InInputTensors,TConstArrayView<NNE::FTensorBindingCPU> InOutputTensors)
```

[Разбор связанной реализации](symbols-0278.md#sym-277720)

<a id="sym-277737"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLCpu::FModelInstanceCoreMLCpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 59 · prototype

```
UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLCpu::FModelInstanceCoreMLCpu()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277738"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLCpu::~FModelInstanceCoreMLCpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 60 · prototype

```
UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLCpu::~FModelInstanceCoreMLCpu()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277739"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLGpu::FModelInstanceCoreMLGpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 66 · prototype

```
UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLGpu::FModelInstanceCoreMLGpu()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277740"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLGpu::~FModelInstanceCoreMLGpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 67 · prototype

```
UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLGpu::~FModelInstanceCoreMLGpu()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277741"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLNpu::FModelInstanceCoreMLNpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 73 · prototype

```
UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLNpu::FModelInstanceCoreMLNpu()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277742"></a>

## UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLNpu::~FModelInstanceCoreMLNpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 74 · prototype

```
UE::NNERuntimeCoreML::Private::FModelInstanceCoreMLNpu::~FModelInstanceCoreMLNpu()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277743"></a>

## UE::NNERuntimeCoreML::Private::FModelCoreMLCpu::FModelCoreMLCpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 80 · prototype

```
UE::NNERuntimeCoreML::Private::FModelCoreMLCpu::FModelCoreMLCpu(TSharedRef<NNE::FSharedModelData> InModelData)
```

Реализация для этой записи пока не установлена.

<a id="sym-277744"></a>

## UE::NNERuntimeCoreML::Private::FModelCoreMLCpu::~FModelCoreMLCpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 81 · prototype

```
UE::NNERuntimeCoreML::Private::FModelCoreMLCpu::~FModelCoreMLCpu()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277745"></a>

## UE::NNERuntimeCoreML::Private::FModelCoreMLCpu::CreateModelInstanceCPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 83 · prototype

```
TSharedPtr<NNE::IModelInstanceCPU> UE::NNERuntimeCoreML::Private::FModelCoreMLCpu::CreateModelInstanceCPU()
```

[Разбор связанной реализации](symbols-0278.md#sym-277722)

<a id="sym-277746"></a>

## UE::NNERuntimeCoreML::Private::FModelCoreMLGpu::FModelCoreMLGpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 92 · prototype

```
UE::NNERuntimeCoreML::Private::FModelCoreMLGpu::FModelCoreMLGpu(TSharedRef<NNE::FSharedModelData> InModelData)
```

Реализация для этой записи пока не установлена.

<a id="sym-277747"></a>

## UE::NNERuntimeCoreML::Private::FModelCoreMLGpu::~FModelCoreMLGpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 93 · prototype

```
UE::NNERuntimeCoreML::Private::FModelCoreMLGpu::~FModelCoreMLGpu()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277748"></a>

## UE::NNERuntimeCoreML::Private::FModelCoreMLGpu::CreateModelInstanceGPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 95 · prototype

```
TSharedPtr<NNE::IModelInstanceGPU> UE::NNERuntimeCoreML::Private::FModelCoreMLGpu::CreateModelInstanceGPU()
```

[Разбор связанной реализации](symbols-0278.md#sym-277723)

<a id="sym-277749"></a>

## UE::NNERuntimeCoreML::Private::FModelCoreMLNpu::FModelCoreMLNpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 104 · prototype

```
UE::NNERuntimeCoreML::Private::FModelCoreMLNpu::FModelCoreMLNpu(TSharedRef<NNE::FSharedModelData> InModelData)
```

Реализация для этой записи пока не установлена.

<a id="sym-277750"></a>

## UE::NNERuntimeCoreML::Private::FModelCoreMLNpu::~FModelCoreMLNpu

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 105 · prototype

```
UE::NNERuntimeCoreML::Private::FModelCoreMLNpu::~FModelCoreMLNpu()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277751"></a>

## UE::NNERuntimeCoreML::Private::FModelCoreMLNpu::CreateModelInstanceNPU

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModel.h, строка 107 · prototype

```
TSharedPtr<NNE::IModelInstanceNPU> UE::NNERuntimeCoreML::Private::FModelCoreMLNpu::CreateModelInstanceNPU()
```

[Разбор связанной реализации](symbols-0278.md#sym-277724)

<a id="sym-277752"></a>

## UE::NNERuntimeCoreML::FModelData::Load

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModelData.cpp, строка 10 · function

```
bool UE::NNERuntimeCoreML::FModelData::Load(TConstArrayView64<uint8> InData)
```

AST · строки 10–26

```
12 Объявляет — FMemoryReaderView Reader(InData, /*bIsPersistent*/true);
13 Операция — Reader << GUID
14 Операция — Reader << Version
15 Операция — Reader << ModelType
17 Объявляет — const int64 Offset = Reader.Tell();
18 Если (Reader.IsError() || Offset > InData.Num())
20   Возвращает false
23 Записывает в FileDataView значение InData.Slice(Offset, InData.Num() - Offset)
25 Возвращает true
```

<a id="sym-277753"></a>

## UE::NNERuntimeCoreML::FModelData::Store

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModelData.cpp, строка 28 · function

```
bool UE::NNERuntimeCoreML::FModelData::Store(TArray64<uint8> & OutData)
```

AST · строки 28–37

```
30 Объявляет — FMemoryWriter64 Writer(OutData, /*bIsPersistent*/true);
31 Операция — Writer << GUID
32 Операция — Writer << Version
33 Операция — Writer << ModelType
34 Вызывает Writer.Serialize((void*)FileDataView.GetData(), FileDataView.Num())
36 Возвращает !Writer.IsError()
```

<a id="sym-277754"></a>

## UE::NNERuntimeCoreML::FModelData::CheckGUIDAndVersion

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModelData.cpp, строка 39 · function

```
bool UE::NNERuntimeCoreML::FModelData::CheckGUIDAndVersion(const FGuid & ReferenceGUID,int32 ReferenceVersion) const
```

AST · строки 39–42

```
41 Возвращает ReferenceGUID == GUID && ReferenceVersion == Version
```

<a id="sym-277755"></a>

## UE::NNERuntimeCoreML::FModelData::Load

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModelData.h, строка 28 · prototype

```
bool UE::NNERuntimeCoreML::FModelData::Load(TConstArrayView64<uint8> InData)
```

[Разбор связанной реализации](symbols-0278.md#sym-277752)

<a id="sym-277756"></a>

## UE::NNERuntimeCoreML::FModelData::Store

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModelData.h, строка 30 · prototype

```
bool UE::NNERuntimeCoreML::FModelData::Store(TArray64<uint8> & OutData)
```

[Разбор связанной реализации](symbols-0278.md#sym-277753)

<a id="sym-277757"></a>

## UE::NNERuntimeCoreML::FModelData::CheckGUIDAndVersion

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModelData.h, строка 32 · prototype

```
bool UE::NNERuntimeCoreML::FModelData::CheckGUIDAndVersion(const FGuid & ReferenceGUID,int32 ReferenceVersion) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277754)

<a id="sym-277758"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModule.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogNNERuntimeCoreML)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-277759"></a>

## UE::NNERuntimeCoreML::Private::Details::IsInferenceSupported

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModule.cpp, строка 26 · function

```
bool UE::NNERuntimeCoreML::Private::Details::IsInferenceSupported()
```

AST · строки 26–33

```
28 Ветка препроцессора — #if defined(__APPLE__)
29   Возвращает true
30   Ветка препроцессора — #else // !defined(__APPLE__)
31     Возвращает false
```

<a id="sym-277760"></a>

## UE::NNERuntimeCoreML::Private::Details::IsNPUAvailable

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModule.cpp, строка 35 · function

```
bool UE::NNERuntimeCoreML::Private::Details::IsNPUAvailable()
```

AST с фрагментами · строки 35–52

```
37 Ветка препроцессора — #if defined(__APPLE__)
38   Операция — SCOPED_AUTORELEASE_POOL
40   Объявляет — NSArray<id<MLComputeDeviceProtocol>>* Devices = MLAllComputeDevices();
42   Фрагмент с неоднозначным синтаксисом — for(id<MLComputeDeviceProtocol> Device in Devices) { if ([Device isKindOfClass:[MLNeuralEngineComputeDevice class]]) { return true; } } return false; #else // !defined(__APPLE__) return false;
```

<a id="sym-277761"></a>

## FNNERuntimeCoreMLModule::StartupModule

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModule.cpp, строка 56 · function

```
void FNNERuntimeCoreMLModule::StartupModule()
```

AST · строки 56–83

```
58 Ветка препроцессора — #ifdef WITH_NNE_RUNTIME_COREML
59   Если (UE::NNERuntimeCoreML::Private::Details::IsInferenceSupported())
61     Если (UE::NNERuntimeCoreML::Private::Details::IsNPUAvailable())
63       Записывает в NNERuntimeCoreML значение NewObject<UNNERuntimeCoreMLCpuGpuNpu>()
65     Иначе
67       Записывает в NNERuntimeCoreML значение NewObject<UNNERuntimeCoreMLCpuGpu>()
70   Иначе
72     Записывает в NNERuntimeCoreML значение NewObject<UNNERuntimeCoreML>()
75   Если (NNERuntimeCoreML.IsValid())
77     Объявляет — TWeakInterfacePtr<INNERuntime> RuntimeInterface(NNERuntimeCoreML.Get());
79     Вызывает NNERuntimeCoreML->AddToRoot()
80     Вызывает UE::NNE::RegisterRuntime(RuntimeInterface)
```

<a id="sym-277762"></a>

## FNNERuntimeCoreMLModule::ShutdownModule

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModule.cpp, строка 85 · function

```
void FNNERuntimeCoreMLModule::ShutdownModule()
```

AST · строки 85–97

```
87 Ветка препроцессора — #ifdef WITH_NNE_RUNTIME_COREML
88   Если (NNERuntimeCoreML.IsValid())
90     Объявляет — TWeakInterfacePtr<INNERuntime> RuntimeInterface(NNERuntimeCoreML.Get());
92     Вызывает UE::NNE::UnregisterRuntime(RuntimeInterface)
93     Вызывает NNERuntimeCoreML->RemoveFromRoot()
94     Вызывает NNERuntimeCoreML.Reset()
```

<a id="sym-277763"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModule.cpp, строка 99 · prototype

```
IMPLEMENT_MODULE(FNNERuntimeCoreMLModule,NNERuntimeCoreML)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-277764"></a>

## FNNERuntimeCoreMLModule::StartupModule

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModule.h, строка 21 · prototype

```
void FNNERuntimeCoreMLModule::StartupModule()
```

[Разбор связанной реализации](symbols-0278.md#sym-277761)

<a id="sym-277765"></a>

## FNNERuntimeCoreMLModule::ShutdownModule

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLModule.h, строка 22 · prototype

```
void FNNERuntimeCoreMLModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0278.md#sym-277762)

<a id="sym-277766"></a>

## UE::NNERuntimeCoreML::Private::IsNPUAvailable

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLNPUHelper.cpp, строка 21 · function

```
bool UE::NNERuntimeCoreML::Private::IsNPUAvailable()
```

AST с фрагментами · строки 21–38

```
23 Ветка препроцессора — #if defined(__APPLE__)
24   Операция — SCOPED_AUTORELEASE_POOL
26   Объявляет — NSArray<id<MLComputeDeviceProtocol>>* Devices = MLAllComputeDevices();
28   Фрагмент с неоднозначным синтаксисом — for(id<MLComputeDeviceProtocol> Device in Devices) { if ([Device isKindOfClass:[MLNeuralEngineComputeDevice class]]) { return true; } } return false; #else // !defined(__APPLE__) return false;
```

<a id="sym-277767"></a>

## UE::NNERuntimeCoreML::Private::IsNPUAvailable

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreML/Private/NNERuntimeCoreMLNPUHelper.h, строка 8 · prototype

```
bool UE::NNERuntimeCoreML::Private::IsNPUAvailable()
```

[Разбор связанной реализации](symbols-0278.md#sym-277766)

<a id="sym-277768"></a>

## FNNERuntimeCoreMLEditorModule::StartupModule

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLEditor/Private/NNERuntimeCoreMLEditorModule.cpp, строка 8 · function

```
void FNNERuntimeCoreMLEditorModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-277769"></a>

## FNNERuntimeCoreMLEditorModule::ShutdownModule

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLEditor/Private/NNERuntimeCoreMLEditorModule.cpp, строка 12 · function

```
void FNNERuntimeCoreMLEditorModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-277770"></a>

## FNNERuntimeCoreMLEditorModule::StartupModule

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLEditor/Private/NNERuntimeCoreMLEditorModule.h, строка 11 · prototype

```
void FNNERuntimeCoreMLEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0278.md#sym-277768)

<a id="sym-277771"></a>

## FNNERuntimeCoreMLEditorModule::ShutdownModule

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLEditor/Private/NNERuntimeCoreMLEditorModule.h, строка 12 · prototype

```
void FNNERuntimeCoreMLEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0278.md#sym-277769)

<a id="sym-277772"></a>

## UNNERuntimeCoreMLModelDataFactory::UNNERuntimeCoreMLModelDataFactory

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLEditor/Private/NNERuntimeCoreMLModelDataFactory.cpp, строка 14 · function

```
UNNERuntimeCoreMLModelDataFactory::UNNERuntimeCoreMLModelDataFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–22

```
14 Инициализирует — : UFactory(ObjectInitializer)
16 Записывает в bCreateNew значение false
17 Записывает в bEditorImport значение true
18 Записывает в SupportedClass значение UNNEModelData::StaticClass()
19 Записывает в ImportPriority значение DefaultImportPriority + 100
20 Вызывает Formats.Add(TEXT("mlmodel;Core ML model format"))
21 Вызывает Formats.Add(TEXT("json;Core ML ML Program format"))
```

<a id="sym-277773"></a>

## UNNERuntimeCoreMLModelDataFactory::FactoryCreateFile

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLEditor/Private/NNERuntimeCoreMLModelDataFactory.cpp, строка 24 · function

```
UObject * UNNERuntimeCoreMLModelDataFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST с фрагментами · строки 24–111

```
26 Вызывает SCOPED_NAMED_EVENT_TEXT("UNNERuntimeCoreMLModelDataFactory::FactoryCreateFile", FColor::Magenta)
28 Объявляет — using namespace UE::NNERuntimeCoreML;
30 Объявляет — const FString Extension = FPaths::GetExtension(Filename);
31 Вызывает check(Extension == TEXT("mlmodel") || Extension == TEXT("json"))
33 Объявляет — const bool bIsMLModel = Extension == TEXT("mlmodel");
34 Объявляет — const FString Type = bIsMLModel ? TEXT("mlmodel") : TEXT("mlpackage");
37 Объявляет — FString AssetName = InName.ToString();
38 Объявляет — UObject* Parent = InParent;
40 Объявляет — const FString ParentPath = FPaths::GetPath(Filename);
42 Если (!bIsMLModel)
45   Записывает в AssetName значение FPaths::GetBaseFilename(ParentPath)
48   Объявляет — const FString PackageName = FPackageName::GetLongPackagePath(InParent->GetName());
49   Объявляет — const FString NewPackageName = PackageName / AssetName;
51   Объявляет — UPackage* Pkg = CreatePackage(*NewPackageName);
52   Если (!ensure(Pkg))
54     Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Failed to create package '%ls' for asset '%ls'", *NewPackageName, *AssetName)
55     Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
56     Возвращает nullptr
59   Вызывает Pkg->FullyLoad()
60   Записывает в Parent значение Pkg
62   Объявляет — UObject* ExistingObject = StaticFindObject(UObject::StaticClass(), Pkg, *AssetName);
63   Если (ExistingObject)
66     Если (DoesSupportClass(ExistingObject->GetClass()))
68       Вызывает UE_LOGF(LogNNERuntimeCoreML, Log, "Replaced existing Core ML asset '%ls' in package '%ls'.", *AssetName, *NewPackageName)
70     Иначе
72       Вызывает UE_LOGF(LogNNERuntimeCoreML, Warning, "An asset named '%ls' already exists in package '%ls', will not import.", *AssetName, *NewPackageName)
74       Записывает в bOutOperationCanceled значение true
76       Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
77       Возвращает nullptr
82 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, Parent, FName(*AssetName), *Type)
84 Объявляет — TArray64<uint8> Data;
85 Если (bIsMLModel)
87   Если (!FFileHelper::LoadFileToArray(Data, *Filename))
89     Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Failed to load file '%ls' to array", *Filename)
90     Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
91     Возвращает nullptr
94 Иначе
96   Если (!LoadDirectoryToArray(Data, *ParentPath))
98     Вызывает UE_LOGF(LogNNERuntimeCoreML, Error, "Failed to load folder '%ls' to array", *ParentPath)
99     Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
100     Возвращает nullptr
104 Объявляет — UNNEModelData* ModelData = NewObject<UNNEModelData>(Parent, InClass, FName(*AssetName), Flags);
105 Вызывает check(ModelData) ModelData->Init(Type, Data)
109 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, ModelData)
110 Возвращает ModelData
```

<a id="sym-277774"></a>

## UNNERuntimeCoreMLModelDataFactory::FactoryCanImport

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLEditor/Private/NNERuntimeCoreMLModelDataFactory.cpp, строка 113 · function

```
bool UNNERuntimeCoreMLModelDataFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 113–128

```
115 Если (Filename.EndsWith(TEXT(".mlmodel")))
117   Возвращает true
120 Объявляет — const FString CleanFilename = FPaths::GetCleanFilename(Filename);
121 Объявляет — const FString ParentPath = FPaths::GetPath(Filename);
122 Если (CleanFilename == TEXT("Manifest.json") && ParentPath.EndsWith(TEXT(".mlpackage")))
124   Возвращает true
127 Возвращает false
```

<a id="sym-277775"></a>

## UNNERuntimeCoreMLModelDataFactory::UNNERuntimeCoreMLModelDataFactory

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLEditor/Public/NNERuntimeCoreMLModelDataFactory.h, строка 16 · prototype

```
UNNERuntimeCoreMLModelDataFactory::UNNERuntimeCoreMLModelDataFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277772)

<a id="sym-277776"></a>

## UNNERuntimeCoreMLModelDataFactory::FactoryCreateFile

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLEditor/Public/NNERuntimeCoreMLModelDataFactory.h, строка 20 · prototype

```
UObject * UNNERuntimeCoreMLModelDataFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0278.md#sym-277773)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-277777"></a>

## UNNERuntimeCoreMLModelDataFactory::FactoryCanImport

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLEditor/Public/NNERuntimeCoreMLModelDataFactory.h, строка 21 · prototype

```
bool UNNERuntimeCoreMLModelDataFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0278.md#sym-277774)

<a id="sym-277778"></a>

## UE::NNERuntimeCoreML::LoadDirectoryToArray

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLUtils/Internal/NNERuntimeCoreMLUtils.h, строка 9 · prototype

```
bool UE::NNERuntimeCoreML::LoadDirectoryToArray(TArray64<uint8> & Result,const FString & Path)
```

[Разбор связанной реализации](symbols-0278.md#sym-277783)

<a id="sym-277779"></a>

## UE::NNERuntimeCoreML::SaveArrayToDirectory

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLUtils/Internal/NNERuntimeCoreMLUtils.h, строка 11 · prototype

```
bool UE::NNERuntimeCoreML::SaveArrayToDirectory(TConstArrayView64<uint8> Data,const TCHAR * Path)
```

[Разбор связанной реализации](symbols-0278.md#sym-277785)

<a id="sym-277780"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLUtils/Internal/NNERuntimeCoreMLUtilsLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNNERuntimeCoreMLUtils,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-277781"></a>

## UE::NNERuntimeCoreML::Private::operator <<

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLUtils/Private/NNERuntimeCoreMLUtils.cpp, строка 32 · function

```
FArchive & UE::NNERuntimeCoreML::Private::operator <<(FArchive & Ar,FSerializedFileEntry & Entry)
```

Границы Ctags · строки 32–37

```
34 Операция — Ar << Entry.RelativePath
35 Операция — Ar << Entry.FileSize
36 Возвращает Ar
```

<a id="sym-277782"></a>

## UE::NNERuntimeCoreML::Private::operator <<

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLUtils/Private/NNERuntimeCoreMLUtils.cpp, строка 45 · function

```
FArchive & UE::NNERuntimeCoreML::Private::operator <<(FArchive & Ar,FSerializedDirectoryHeader & Header)
```

Границы Ctags · строки 45–50

```
47 Операция — Ar << Header.Version
48 Операция — Ar << Header.Files
49 Возвращает Ar
```

<a id="sym-277783"></a>

## UE::NNERuntimeCoreML::LoadDirectoryToArray

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLUtils/Private/NNERuntimeCoreMLUtils.cpp, строка 61 · function

```
bool UE::NNERuntimeCoreML::LoadDirectoryToArray(TArray64<uint8> & Result,const FString & Path)
```

AST · строки 61–146

```
63 Вызывает SCOPED_NAMED_EVENT_TEXT("CoreML::LoadDirectoryToArray", FColor::Magenta)
65 Объявляет — using namespace Private;
67 Объявляет — TArray<FFileInfo> Files;
68 Объявляет — int64 TotalContentSize = 0;
70 Объявляет — FString DirectoryPath = Path;
71 Вызывает FPaths::NormalizeDirectoryName(DirectoryPath)
72 Если (!DirectoryPath.EndsWith(TEXT("/")))
74   Вызывает DirectoryPath.Append(TEXT("/"))
77 Объявляет — const bool bSuccess = IFileManager::Get().IterateDirectoryStatRecursively(*DirectoryPath, [&DirectoryPath, &Files, &TotalContentSize](const TCHAR* FilenameOrDirectory, const FFileStatData& StatData) { if (!StatData.bIsDirectory) { if (StatData.FileSize < 0) { UE_LOGF(LogNNERuntimeCoreMLUtils, Warning, "File %ls has unknown size (FileSize is %lld)", FilenameOrDirectory, StatData.FileSize); return false; } FString RelativePath(FilenameOrDirectory); if (!FPaths::MakePathRelativeTo(RelativePath, *DirectoryPath)) { UE_LOGF(LogNNERuntimeCoreMLUtils, Warning, "Failed to convert %ls to a relative path of %ls", FilenameOrDirectory, *DirectoryPath); return false; } TotalContentSize += StatData.FileSize; Files.Add( { .FullPath = FString(FilenameOrDirectory), .FileEntry = { .RelativePath = MoveTemp(RelativePath), .FileSize = StatData.FileSize } }); } return true; });
106 Если (!bSuccess)
108   Возвращает false
111 Объявляет — FSerializedDirectoryHeader Header;
112 Записывает в Header.Version значение FolderSerializationVersion
113 Вызывает Header.Files.Reserve(Files.Num())
114 Перебор — for (const FFileInfo& Info : Files)
116   Вызывает Header.Files.Add(Info.FileEntry)
119 Объявляет — TArray<uint8> HeaderBuffer;
120 Объявляет — FMemoryWriter HeaderWriter(HeaderBuffer, /*bIsPersistent*/true);
121 Операция — HeaderWriter << Header
123 Объявляет — const int64 TotalSize = HeaderBuffer.Num() + TotalContentSize;
124 Вызывает Result.SetNumUninitialized(TotalSize)
127 Вызывает FMemory::Memcpy(Result.GetData(), HeaderBuffer.GetData(), HeaderBuffer.Num())
129 Объявляет — int64 WriteOffset = HeaderBuffer.Num();
131 Перебор — for (const FFileInfo& Info : Files)
133   Вызывает SCOPED_NAMED_EVENT_TEXT("CoreML::LoadDirectoryToArray::Loop_file_read", FColor::Magenta)
134   Объявляет — TUniquePtr<IFileHandle> FileHandle(FPlatformFileManager::Get().GetPlatformFile().OpenRead(*Info.FullPath));
135   Если (!FileHandle || !FileHandle->Read(Result.GetData() + WriteOffset, Info.FileEntry.FileSize))
137     Вызывает UE_LOGF(LogNNERuntimeCoreMLUtils, Warning, "Failed to read from %ls", *Info.FullPath)
138     Возвращает false
140   Обновляет WriteOffset операцией += с Info.FileEntry.FileSize
143 Вызывает ensureMsgf(Result.Num() == TotalSize, TEXT("Serialization used different amount than estimated: %lld (estimated %lld)."), Result.Num(), TotalSize)
145 Возвращает !HeaderWriter.IsError()
```

<a id="sym-277784"></a>

## UE::NNERuntimeCoreML::LoadDirectoryToArray::__anon574e91a30102

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLUtils/Private/NNERuntimeCoreMLUtils.cpp, строка 79 · function

```
UE::NNERuntimeCoreML::LoadDirectoryToArray::__anon574e91a30102(const TCHAR* FilenameOrDirectory, const FFileStatData& StatData)
```

Лямбда AST · строки 79–104

```
78 Захват лямбды — [&DirectoryPath, &Files, &TotalContentSize]
80 Если (!StatData.bIsDirectory)
82   Если (StatData.FileSize < 0)
84     Вызывает UE_LOGF(LogNNERuntimeCoreMLUtils, Warning, "File %ls has unknown size (FileSize is %lld)", FilenameOrDirectory, StatData.FileSize)
85     Возвращает false
88   Объявляет — FString RelativePath(FilenameOrDirectory);
89   Если (!FPaths::MakePathRelativeTo(RelativePath, *DirectoryPath))
91     Вызывает UE_LOGF(LogNNERuntimeCoreMLUtils, Warning, "Failed to convert %ls to a relative path of %ls", FilenameOrDirectory, *DirectoryPath)
92     Возвращает false
95   Обновляет TotalContentSize операцией += с StatData.FileSize
97   Вызывает Files.Add( { .FullPath = FString(FilenameOrDirectory), .FileEntry = { .RelativePath = MoveTemp(RelativePath), .FileSize = StatData.FileSize } })
103 Возвращает true
```

<a id="sym-277785"></a>

## UE::NNERuntimeCoreML::SaveArrayToDirectory

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLUtils/Private/NNERuntimeCoreMLUtils.cpp, строка 148 · function

```
bool UE::NNERuntimeCoreML::SaveArrayToDirectory(TConstArrayView64<uint8> Data,const TCHAR * Path)
```

AST · строки 148–210

```
150 Вызывает SCOPED_NAMED_EVENT_TEXT("CoreML::SaveArrayToDirectory", FColor::Magenta)
152 Объявляет — using namespace Private;
154 Объявляет — FString BasePath = Path;
155 Вызывает FPaths::NormalizeDirectoryName(BasePath)
157 Если (!IFileManager::Get().MakeDirectory(*BasePath, /*Tree=*/true))
159   Вызывает UE_LOGF(LogNNERuntimeCoreMLUtils, Warning, "Failed to create directory %ls", *BasePath)
160   Возвращает false
163 Объявляет — FMemoryReaderView Reader(Data);
164 Объявляет — FSerializedDirectoryHeader Header;
165 Операция — Reader << Header
167 Если (Header.Version != FolderSerializationVersion)
169   Вызывает UE_LOGF(LogNNERuntimeCoreMLUtils, Warning, "Unexpected version %i encountered", Header.Version)
170   Возвращает false
173 Объявляет — FString BasePathForCheck = BasePath;
174 Если (!BasePathForCheck.EndsWith(TEXT("/")))
176   Вызывает BasePathForCheck.Append(TEXT("/"))
179 Перебор — for (const FSerializedFileEntry& Entry : Header.Files)
181   Объявляет — const FString AbsolutePath = FPaths::Combine(Path, Entry.RelativePath);
182   Объявляет — FString NormalizedPath = AbsolutePath;
183   Вызывает FPaths::CollapseRelativeDirectories(NormalizedPath)
185   Если (!NormalizedPath.StartsWith(BasePathForCheck))
187     Вызывает UE_LOGF(LogNNERuntimeCoreMLUtils, Warning, "Path traversal detected: %ls resolved outside base directory", *Entry.RelativePath)
188     Возвращает false
191   Объявляет — int64 Start = Reader.Tell();
192   Объявляет — int64 End = Start + Entry.FileSize;
193   Если (Entry.FileSize < 0 || End > Data.Num())
195     Вызывает UE_LOGF(LogNNERuntimeCoreMLUtils, Warning, "Corrupted File Size. Read %lld at location %lld but data only has total size %lld.", Entry.FileSize, Start, Data.Num())
196     Возвращает false
199   Объявляет — TConstArrayView64<uint8> Buffer(Data.GetData() + Start, Entry.FileSize);
200   Если (!FFileHelper::SaveArrayToFile(Buffer, *NormalizedPath))
202     Вызывает UE_LOGF(LogNNERuntimeCoreMLUtils, Warning, "Save to file %ls failed", *NormalizedPath)
203     Возвращает false
206   Вызывает Reader.Seek(End)
209 Возвращает !Reader.IsError()
```

<a id="sym-277786"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLUtils/Private/NNERuntimeCoreMLUtilsModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogNNERuntimeCoreMLUtils)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-277787"></a>

## FNNERuntimeCoreMLUtilsModule::StartupModule

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLUtils/Private/NNERuntimeCoreMLUtilsModule.cpp, строка 12 · function

```
void FNNERuntimeCoreMLUtilsModule::StartupModule()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-277788"></a>

## FNNERuntimeCoreMLUtilsModule::ShutdownModule

Plugins/Experimental/NNERuntimeCoreML/Source/NNERuntimeCoreMLUtils/Private/NNERuntimeCoreMLUtilsModule.cpp, строка 13 · function

```
void FNNERuntimeCoreMLUtilsModule::ShutdownModule()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-277789"></a>

## alloca

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Include/Clang/alloca.h, строка 9 · prototype

```
void * alloca(size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-277790"></a>

## mlir::iree_compiler::__anonbc14845b0111::GetCommonBaseType

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/SPIRVToHLSL.cpp, строка 22 · function

```
bool mlir::iree_compiler::__anonbc14845b0111::GetCommonBaseType(SPIRV_CROSS_NAMESPACE::Compiler & compiler,const SPIRV_CROSS_NAMESPACE::SPIRType & type,SPIRV_CROSS_NAMESPACE::SPIRType::BaseType & baseType)
```

AST · строки 22–51

```
24 Если (type.basetype == SPIRV_CROSS_NAMESPACE::SPIRType::Struct)
26   Записывает в baseType значение SPIRV_CROSS_NAMESPACE::SPIRType::Unknown
27   Перебор — for (auto &member_type : type.member_types)
29     Объявляет — SPIRV_CROSS_NAMESPACE::SPIRType::BaseType member_base;
30     Если (!GetCommonBaseType(compiler, compiler.get_type(member_type), member_base))
32       Возвращает false
35     Если (baseType == SPIRV_CROSS_NAMESPACE::SPIRType::Unknown)
37       Записывает в baseType значение member_base
39     Иначе
39       Если (baseType != member_base)
41         Возвращает false
44   Возвращает true
46 Иначе
48   Записывает в baseType значение type.basetype
49   Возвращает true
```

<a id="sym-277791"></a>

## mlir::iree_compiler::crossCompileSPIRVToHLSL

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/SPIRVToHLSL.cpp, строка 55 · function

```
std::optional<std::pair<HLSLShader,std::string>> mlir::iree_compiler::crossCompileSPIRVToHLSL(llvm::ArrayRef<uint32_t> spvBinary,StringRef entryPoint,bool useStructuredBuffers)
```

AST · строки 55–180

```
56 Объявляет — SPIRV_CROSS_NAMESPACE::CompilerHLSL compiler(spvBinary.data(), spvBinary.size());
60 Объявляет — SPIRV_CROSS_NAMESPACE::CompilerGLSL::Options Options = compiler.get_common_options();
63 Вызывает compiler.set_common_options(Options)
68 Объявляет — SPIRV_CROSS_NAMESPACE::CompilerHLSL::Options hlslOptions = compiler.get_hlsl_options();
69 Записывает в hlslOptions.shader_model значение 62
70 Записывает в hlslOptions.enable_16bit_types значение true
71 Записывает в hlslOptions.preserve_structured_buffers значение useStructuredBuffers
73 Вызывает compiler.set_hlsl_options(hlslOptions)
77 Вызывает compiler.set_resource_binding_flags(SPIRV_CROSS_NAMESPACE::HLSL_BINDING_AUTO_ALL)
80 Вызывает compiler.remap_num_workgroups_builtin()
82 Объявляет — SPIRV_CROSS_NAMESPACE::ShaderResources res = compiler.get_shader_resources();
83 Если (res.uniform_buffers.size() > 0)
85   Операция — llvm::errs() << "CrossCompileSPIRVToHLSL: Uniform buffers not supported!\n"
86   Возвращает std::nullopt
89 Объявляет — std::string shaderParameterMetadata = "Type;Name;ShaderType;Binding;DescriptorSet;ElementType;NumElements\n";
91 Объявляет — std::unordered_map<std::string, uint32_t> aliasCounts;
94 Перебор — for (auto& ssbo : res.storage_buffers)
96   Объявляет — const uint32_t binding = compiler.get_decoration(ssbo.id, spv::DecorationBinding);
97   Объявляет — const uint32_t set = compiler.get_decoration(ssbo.id, spv::DecorationDescriptorSet);
99   Объявляет — std::string name = "Buffer_" + std::to_string(set) + "_" + std::to_string(binding);
102   Если (compiler.get_decoration(ssbo.id, spv::DecorationAliased))
104     Обновляет name операцией += с "_" + std::to_string(aliasCounts[name]++)
107   Вызывает compiler.set_name(ssbo.id, name)
109   Если (useStructuredBuffers)
111     Вызывает compiler.set_decoration_string(ssbo.id, spv::DecorationUserTypeGOOGLE, "rwstructuredbuffer")
113     Обновляет shaderParameterMetadata операцией += с "BUFFER_UAV;" + name + ";RWStructuredBuffer;" + std::to_string(binding) + ";" + std::to_string(set) + ";;\n"
115   Иначе
117     Обновляет shaderParameterMetadata операцией += с "BUFFER_UAV;" + name + ";RWByteAddressBuffer;" + std::to_string(binding) + ";" + std::to_string(set) + ";;\n"
121 Если (res.push_constant_buffers.size() == 1)
124   Вызывает compiler.flatten_buffer_block(res.push_constant_buffers[0].id)
126   Объявляет — const std::string name = "Constant";
129   Вызывает compiler.set_name(res.push_constant_buffers[0].base_type_id, name)
136   Объявляет — const SPIRV_CROSS_NAMESPACE::SPIRType& type = compiler.get_type(res.push_constant_buffers[0].base_type_id);
137   Объявляет — const size_t vecSize = 4;
138   Объявляет — const size_t numVecElements = (compiler.get_declared_struct_size(type) + 15) / 16;
140   Объявляет — SPIRV_CROSS_NAMESPACE::SPIRType::BaseType baseType;
141   Если (!GetCommonBaseType(compiler, type, baseType))
143     Операция — llvm::errs() << "CrossCompileSPIRVToHLSL: Push constant block contains multiple type, flatten will fail!\n"
144     Возвращает std::nullopt
147   Объявляет — std::string baseTypeStr;
148   Если (baseType == SPIRV_CROSS_NAMESPACE::SPIRType::Float)
150     Записывает в baseTypeStr значение "FLOAT32"
152   Иначе
152     Если (baseType == SPIRV_CROSS_NAMESPACE::SPIRType::Int)
154       Записывает в baseTypeStr значение "INT32"
156     Иначе
156       Если (baseType == SPIRV_CROSS_NAMESPACE::SPIRType::UInt)
158         Записывает в baseTypeStr значение "UINT32"
160       Иначе
162         Операция — llvm::errs() << "CrossCompileSPIRVToHLSL: Basic type " << baseType << " not supported!\n"
163         Возвращает std::nullopt
166   Обновляет shaderParameterMetadata операцией += с "PARAM_ARRAY;" + name + ";;;;" + baseTypeStr + ";" + std::to_string(numVecElements * vecSize) + "\n"
168 Иначе
168   Если (res.push_constant_buffers.size() > 1)
171     Операция — llvm::errs() << "CrossCompileSPIRVToHLSL: Multiple Push Constants not supported!\n"
172     Возвращает std::nullopt
175 Объявляет — std::string hlslSource = compiler.compile();
177 Объявляет — const auto &spirvEntryPoint = compiler.get_entry_point(entryPoint.str(), spv::ExecutionModel::ExecutionModelGLCompute);
179 Возвращает std::make_pair(HLSLShader{std::move(hlslSource), std::move(shaderParameterMetadata)}, spirvEntryPoint.name)
```

<a id="sym-277792"></a>

## mlir::iree_compiler::crossCompileSPIRVToHLSL

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/SPIRVToHLSL.h, строка 23 · prototype

```
std::optional<std::pair<HLSLShader,std::string>> mlir::iree_compiler::crossCompileSPIRVToHLSL(llvm::ArrayRef<uint32_t> spvBinary,StringRef entryPoint,bool useStructuredBuffers=false)
```

[Разбор связанной реализации](symbols-0278.md#sym-277791)

Комментарий исходника

```
Cross compiles SPIR-V into HLSL source code for the
compute shader with |entryPoint| and returns the HLSL source and the new
entry point name. Returns std::nullopt on failure.
```

<a id="sym-277793"></a>

## mlir::iree_compiler::IREE::HAL::__anon1fbf8a160111::UnrealShaderTargetOptions::bindOptions

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 42 · function

```
void mlir::iree_compiler::IREE::HAL::__anon1fbf8a160111::UnrealShaderTargetOptions::bindOptions(OptionsBinder & binder)
```

AST · строки 42–66

```
43 Объявляет — static llvm::cl::OptionCategory category("UnrealShader HAL Target");
44 Вызывает binder.opt<std::string>( "iree-unreal-target", target, llvm::cl::desc( "Unreal Shader target controlling the SPIR-V environment, which will be " "cross-compiled to HLSL and fed to Unreal Engines Shader compiler." "Currently the same schemes are supported as for the Vulkan target: 1) LLVM " "CodeGen backend style: e.g., 'gfx*' for AMD GPUs and 'sm_*' for " "NVIDIA GPUs; 2) architecture code name style: e.g., " "'rdna3'/'valhall4'/'ampere'/'adreno' for AMD/ARM/NVIDIA/Qualcomm " "GPUs; 3) product name style: 'rx7900xtx'/'rtx4090' for AMD/NVIDIA " "GPUs. See " "https://iree.dev/guides/deployment-configurations/gpu-vulkan/ for " "more details.^" "Note: this will likely change in the future!"))
58 Вызывает binder.opt<bool>( "iree-unreal-use-structured-buffers", useStructuredBuffers, llvm::cl::desc( "Force to use the (RW)StructuredBuffer type to be used for all SSBO's."))
62 Вызывает binder.opt<bool>( "iree-unreal-experimental-indirect-bindings", indirectBindings, llvm::cl::desc( "Force indirect bindings for all generated dispatches."))
```

<a id="sym-277794"></a>

## mlir::iree_compiler::IREE::HAL::UnrealTargetDevice::UnrealTargetDevice

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 72 · function

```
mlir::iree_compiler::IREE::HAL::UnrealTargetDevice::UnrealTargetDevice(const UnrealShaderTargetOptions &)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-277795"></a>

## mlir::iree_compiler::IREE::HAL::UnrealTargetDevice::getDefaultDeviceTarget

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 74 · function

```
IREE::HAL::DeviceTargetAttr mlir::iree_compiler::IREE::HAL::UnrealTargetDevice::getDefaultDeviceTarget(MLIRContext * context,const TargetRegistry & targetRegistry) const
```

AST · строки 74–88

```
76 Объявляет — Builder b(context);
78 Объявляет — SmallVector<NamedAttribute> deviceConfigAttrs;
79 Объявляет — auto deviceConfigAttr = b.getDictionaryAttr(deviceConfigAttrs);
81 Объявляет — SmallVector<NamedAttribute> executableConfigAttrs;
82 Объявляет — auto executableConfigAttr = b.getDictionaryAttr(executableConfigAttrs);
84 Объявляет — SmallVector<IREE::HAL::ExecutableTargetAttr> executableTargetAttrs;
85 Вызывает targetRegistry.getTargetBackend("unreal-shader")->getDefaultExecutableTargets(context, "unreal", executableConfigAttr, executableTargetAttrs)
87 Возвращает IREE::HAL::DeviceTargetAttr::get(context, b.getStringAttr("unreal"), deviceConfigAttr, executableTargetAttrs)
```

<a id="sym-277796"></a>

## mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::UnrealShaderTargetBackend

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 93 · function

```
mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::UnrealShaderTargetBackend(const UnrealShaderTargetOptions & options)
```

AST · строки 93–93

```
93 Инициализирует — : options_(options)
93 Пустое тело функции.
```

<a id="sym-277797"></a>

## mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::getLegacyDefaultDeviceID

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 95 · function

```
std::string mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::getLegacyDefaultDeviceID() const
```

AST · строки 95–95

```
95 Возвращает "unreal"
```

<a id="sym-277798"></a>

## mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::getDefaultExecutableTargets

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 97 · function

```
void mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::getDefaultExecutableTargets(MLIRContext * context,StringRef deviceID,DictionaryAttr deviceConfigAttr,SmallVectorImpl<IREE::HAL::ExecutableTargetAttr> & executableTargetAttrs) const
```

AST · строки 97–99

```
98 Вызывает executableTargetAttrs.push_back(getExecutableTarget(context, options_.indirectBindings))
```

<a id="sym-277799"></a>

## mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::getExecutableTarget

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 101 · function

```
IREE::HAL::ExecutableTargetAttr mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::getExecutableTarget(MLIRContext * context,bool indirectBindings) const
```

AST · строки 101–118

```
102 Объявляет — Builder b(context);
103 Объявляет — SmallVector<NamedAttribute> configItems;
105 Если (auto target = GPU::UnrealShaderTargetUtils::getTargetDetails(options_.target, context))
106   Вызывает addConfigGPUTarget(context, target, configItems)
107 Иначе
108   Операция — emitError(b.getUnknownLoc(), "Unknown Unreal target '") << options_.target << "'"
110   Возвращает nullptr
113 Возвращает IREE::HAL::ExecutableTargetAttr::get( context, b.getStringAttr("unreal-shader"), indirectBindings ? b.getStringAttr("vulkan-spirv-fb-ptr") : b.getStringAttr("vulkan-spirv-fb"), b.getDictionaryAttr(configItems))
```

<a id="sym-277800"></a>

## mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::getDependentDialects

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 120 · function

```
void mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::getDependentDialects(DialectRegistry & registry) const
```

AST · строки 120–122

```
121 Вызывает registry.insert<IREE::Codegen::IREECodegenDialect, IREE::Encoding::IREEEncodingDialect, spirv::SPIRVDialect, gpu::GPUDialect, IREE::GPU::IREEGPUDialect>()
```

<a id="sym-277801"></a>

## mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::buildConfigurationPassPipeline

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 124 · function

```
void mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::buildConfigurationPassPipeline(IREE::HAL::ExecutableTargetAttr targetAttr,OpPassManager & passManager)
```

Передаёт управление buildSPIRVCodegenConfigurationPassPipeline с аргументами passManager. Сам вызов записан как отдельная инструкция.

AST · строки 124–126

```
125 Вызывает buildSPIRVCodegenConfigurationPassPipeline(passManager)
```

<a id="sym-277802"></a>

## mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::buildTranslationPassPipeline

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 128 · function

```
void mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::buildTranslationPassPipeline(IREE::HAL::ExecutableTargetAttr targetAttr,OpPassManager & passManager)
```

Передаёт управление buildSPIRVCodegenPassPipeline с аргументами passManager. Сам вызов записан как отдельная инструкция.

AST · строки 128–130

```
129 Вызывает buildSPIRVCodegenPassPipeline(passManager)
```

<a id="sym-277803"></a>

## mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::buildLinkingPassPipeline

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 132 · function

```
void mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::buildLinkingPassPipeline(OpPassManager & passManager)
```

Передаёт управление buildSPIRVLinkingPassPipeline с аргументами passManager. Сам вызов записан как отдельная инструкция.

AST · строки 132–134

```
133 Вызывает buildSPIRVLinkingPassPipeline(passManager)
```

<a id="sym-277804"></a>

## mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::serializeExecutable

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 136 · function

```
LogicalResult mlir::iree_compiler::IREE::HAL::UnrealShaderTargetBackend::serializeExecutable(const SerializationOptions & options,IREE::HAL::ExecutableVariantOp variantOp,OpBuilder & executableBuilder)
```

AST · строки 136–266

```
140 Если (variantOp.isExternal())
141   Возвращает variantOp.emitError() << "unimplemented serializeExecutable for external .spv files"
144 Объявляет — ModuleOp innerModuleOp = variantOp.getInnerModule();
145 Объявляет — auto spirvModuleOps = innerModuleOp.getOps<spirv::ModuleOp>();
146 Если (spirvModuleOps.empty())
147   Возвращает variantOp.emitError() << "should contain some spirv.module ops"
152 Объявляет — auto unsortedExportOps = llvm::to_vector(variantOp.getOps<IREE::HAL::ExecutableExportOp>());
153 Объявляет — DenseMap<StringRef, std::tuple<IREE::HAL::ExecutableExportOp, uint64_t>> exportOrdinalMap;
154 Перебор — for (auto exportOp : variantOp.getOps<IREE::HAL::ExecutableExportOp>())
155   Объявляет — uint64_t ordinal = 0;
156   Если (std::optional<APInt> optionalOrdinal = exportOp.getOrdinal())
157     Записывает в ordinal значение optionalOrdinal->getZExtValue()
158   Иначе
161     Если (!llvm::hasSingleElement(unsortedExportOps))
162       Возвращает exportOp.emitError() << "should have ordinal attribute"
165   Записывает в exportOrdinalMap[exportOp.getSymName()] значение std::make_tuple(exportOp, ordinal)
167 Объявляет — SmallVector<IREE::HAL::ExecutableExportOp> sortedExportOps;
168 Вызывает sortedExportOps.resize(unsortedExportOps.size())
169 Объявляет — SmallVector<std::tuple<IREE::HAL::ExecutableExportOp, spirv::ModuleOp, spirv::EntryPointOp>> exportOps;
170 Вызывает exportOps.resize(unsortedExportOps.size())
171 Перебор — for (spirv::ModuleOp spirvModuleOp : spirvModuleOps)
173   Объявляет — auto spirvEntryPoints = spirvModuleOp.getOps<spirv::EntryPointOp>();
174   Если (!llvm::hasSingleElement(spirvEntryPoints))
177     Возвращает spirvModuleOp.emitError() << "expected to contain exactly one entry point"
179   Объявляет — spirv::EntryPointOp spirvEntryPointOp = *spirvEntryPoints.begin();
180   Объявляет — auto [exportOp, ordinal] = exportOrdinalMap.at(spirvEntryPointOp.getFn());
181   Записывает в sortedExportOps[ordinal] значение exportOp
182   Записывает в exportOps[ordinal] значение std::make_tuple(exportOp, spirvModuleOp, spirvEntryPointOp)
185 Объявляет — FlatbufferBuilder builder;
186 Вызывает iree_hal_unreal_ExecutableDef_start_as_root(builder)
190 Объявляет — auto exportDebugInfos = createExportDefs(options.debugLevel, sortedExportOps, builder);
194 Перебор — for (auto [exportOp, spirvModuleOp, spirvEntryPointOp] : exportOps)
195   Если (!options.dumpIntermediatesPath.empty())
196     Объявляет — std::string assembly;
197     Объявляет — llvm::raw_string_ostream os(assembly);
198     Вызывает spirvModuleOp.print(os, OpPrintingFlags().useLocalScope())
199     Вызывает dumpDataToPath(options.dumpIntermediatesPath, options.dumpBaseName, spirvEntryPointOp.getFn(), ".spirv.mlir", assembly)
203   Объявляет — SmallVector<uint32_t, 0> spirvBinary;
204   Если (failed(spirv::serialize(spirvModuleOp, spirvBinary)) || spirvBinary.empty())
205     Возвращает spirvModuleOp.emitError() << "failed to serialize"
208   Если (!options.dumpBinariesPath.empty())
209     Вызывает dumpDataToPath<uint32_t>(options.dumpBinariesPath, options.dumpBaseName, spirvEntryPointOp.getFn(), ".spv", spirvBinary)
214   Объявляет — ArrayRef spvData(spirvBinary.data(), spirvBinary.size());
215   Объявляет — std::optional<std::pair<HLSLShader, std::string>> HLSLResult = crossCompileSPIRVToHLSL(spvData, spirvEntryPointOp.getFn(), options_.useStructuredBuffers);
216   Если (!HLSLResult)
217     Возвращает spirvModuleOp.emitError() << "failed to cross compile SPIR-V to HLSL (" << llvm::join_items("_", options.dumpBaseName, spirvEntryPointOp.getFn()) << ")"
220   Если (!options.dumpBinariesPath.empty())
221     Вызывает dumpDataToPath(options.dumpBinariesPath, options.dumpBaseName, spirvEntryPointOp.getFn(), ".hlsl", HLSLResult->first.source)
222     Вызывает dumpDataToPath(options.dumpBinariesPath, options.dumpBaseName, spirvEntryPointOp.getFn(), ".spmetadata", HLSLResult->first.metadata)
226 Объявляет — SmallVector<iree_hal_unreal_UnrealShaderDef_ref_t> unrealShaderRefs;
227 Перебор — for (auto [exportOp, spirvModuleOp, spirvEntryPointOp] : exportOps)
228   Объявляет — auto ordinalAttr = exportOp.getOrdinalAttr();
229   Вызывает assert(ordinalAttr && "ordinals must be assigned")
230   Объявляет — int64_t ordinal = ordinalAttr.getInt();
232   Объявляет — const std::string moduleName = options.dumpBaseName;
233   Объявляет — const std::string entryPoint(spirvEntryPointOp.getFn());
236   Объявляет — const std::string sourceFileName = llvm::join_items("_", moduleName, entryPoint);
238   Объявляет — auto sourceFileNameRef = builder.createString(sourceFileName);
239   Объявляет — auto moduleNameRef = builder.createString(moduleName);
240   Объявляет — auto entryPointRef = builder.createString(entryPoint);
242   Вызывает iree_hal_unreal_UnrealShaderDef_start(builder)
243   Вызывает iree_hal_unreal_UnrealShaderDef_source_file_name_add(builder, sourceFileNameRef)
244   Вызывает iree_hal_unreal_UnrealShaderDef_module_name_add(builder, moduleNameRef)
245   Вызывает iree_hal_unreal_UnrealShaderDef_entry_point_add(builder, entryPointRef)
246   Вызывает iree_hal_unreal_UnrealShaderDef_debug_info_add(builder, exportDebugInfos[ordinal])
247   Вызывает unrealShaderRefs.push_back(iree_hal_unreal_UnrealShaderDef_end(builder))
249 Объявляет — auto unrealShadersRef = builder.createOffsetVecDestructive(unrealShaderRefs);
252 Вызывает iree_hal_unreal_ExecutableDef_unreal_shaders_add(builder, unrealShadersRef)
253 Вызывает iree_hal_unreal_ExecutableDef_end_as_root(builder)
256 Объявляет — auto binaryOp = IREE::HAL::ExecutableBinaryOp::create( executableBuilder, variantOp.getLoc(), variantOp.getSymName(), variantOp.getTarget().getFormat(), builder.getHeaderPrefixedBufferAttr( executableBuilder.getContext(), /*magic=*/iree_hal_unreal_ExecutableDef_file_identifier, /*version=*/0));
263 Вызывает binaryOp.setMimeTypeAttr(executableBuilder.getStringAttr("application/x-flatbuffers"))
265 Возвращает success()
```

<a id="sym-277805"></a>

## mlir::iree_compiler::IREE::HAL::__anon1fbf8a160211::UnrealShaderSession::populateHALTargetDevices

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 275 · function

```
void mlir::iree_compiler::IREE::HAL::__anon1fbf8a160211::UnrealShaderSession::populateHALTargetDevices(IREE::HAL::TargetDeviceList & targets)
```

AST · строки 275–280

```
277 Вызывает targets.add("unreal", [&]() { return std::make_shared<UnrealTargetDevice>(options); })
```

<a id="sym-277806"></a>

## mlir::iree_compiler::IREE::HAL::__anon1fbf8a160211::UnrealShaderSession::populateHALTargetDevices::__anon1fbf8a160302

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 277 · function

```
mlir::iree_compiler::IREE::HAL::__anon1fbf8a160211::UnrealShaderSession::populateHALTargetDevices::__anon1fbf8a160302()
```

Лямбда AST · строки 277–279

```
277 Захват лямбды — [&]
278 Возвращает std::make_shared<UnrealTargetDevice>(options)
```

<a id="sym-277807"></a>

## mlir::iree_compiler::IREE::HAL::__anon1fbf8a160211::UnrealShaderSession::populateHALTargetBackends

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 282 · function

```
void mlir::iree_compiler::IREE::HAL::__anon1fbf8a160211::UnrealShaderSession::populateHALTargetBackends(IREE::HAL::TargetBackendList & targets)
```

AST · строки 282–287

```
284 Вызывает targets.add("unreal-shader", [&]() { return std::make_shared<UnrealShaderTargetBackend>(options); })
```

<a id="sym-277808"></a>

## mlir::iree_compiler::IREE::HAL::__anon1fbf8a160211::UnrealShaderSession::populateHALTargetBackends::__anon1fbf8a160402

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 284 · function

```
mlir::iree_compiler::IREE::HAL::__anon1fbf8a160211::UnrealShaderSession::populateHALTargetBackends::__anon1fbf8a160402()
```

Лямбда AST · строки 284–286

```
284 Захват лямбды — [&]
285 Возвращает std::make_shared<UnrealShaderTargetBackend>(options)
```

<a id="sym-277809"></a>

## iree_register_compiler_plugin_hal_target_unreal_shader

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 294 · function

```
bool iree_register_compiler_plugin_hal_target_unreal_shader(mlir::iree_compiler::PluginRegistrar * registrar)
```

AST · строки 294–297

```
295 Вызывает registrar->registerPlugin<mlir::iree_compiler::IREE::HAL::UnrealShaderSession>("hal_target_unreal_shader")
296 Возвращает true
```

<a id="sym-277810"></a>

## IREE_DEFINE_COMPILER_OPTION_FLAGS

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTarget.cpp, строка 299 · prototype

```
IREE_DEFINE_COMPILER_OPTION_FLAGS(mlir::iree_compiler::IREE::HAL::UnrealShaderTargetOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-277811"></a>

## mlir::iree_compiler::IREE::GPU::UnrealShaderTargetUtils::applyUnrealConstraints

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTargetUtils.cpp, строка 10 · function

```
TargetAttr mlir::iree_compiler::IREE::GPU::UnrealShaderTargetUtils::applyUnrealConstraints(TargetAttr targetAttr,MLIRContext * context)
```

AST · строки 10–39

```
12 Объявляет — const ComputeBitwidths computeBits = targetAttr.getWgp().getCompute().getValue() & ~ComputeBitwidths::Int8;
13 Объявляет — const StorageBitwidths storageBits = targetAttr.getWgp().getStorage().getValue() & ~StorageBitwidths::B8;
16 Объявляет — const int32_t maxWorkgroupMemoryBytes = 8192 * 4;
18 Объявляет — TargetWgpAttr wgp = TargetWgpAttr::get(context, ComputeBitwidthsAttr::get(context, computeBits), StorageBitwidthsAttr::get(context, storageBits), targetAttr.getWgp().getSubgroup(), targetAttr.getWgp().getDot(), targetAttr.getWgp().getMma(), targetAttr.getWgp().getScaledMma(), targetAttr.getWgp().getSubgroupSizeChoices(), targetAttr.getWgp().getMaxWorkgroupSizes(), targetAttr.getWgp().getMaxThreadCountPerWorkgroup(), maxWorkgroupMemoryBytes, targetAttr.getWgp().getMaxWorkgroupCounts(), targetAttr.getWgp().getMaxLoadInstructionBits(), targetAttr.getWgp().getSimdsPerWgp(), targetAttr.getWgp().getVgprSpaceBits(), targetAttr.getWgp().getDmaSizes(), targetAttr.getWgp().getWorkgroupMemoryBankCount(), targetAttr.getWgp().getExtra() );
38 Возвращает TargetAttr::get(context, targetAttr.getArch(), targetAttr.getFeatures(), wgp, targetAttr.getChip())
```

<a id="sym-277812"></a>

## mlir::iree_compiler::IREE::GPU::UnrealShaderTargetUtils::getTargetDetails

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTargetUtils.cpp, строка 41 · function

```
TargetAttr mlir::iree_compiler::IREE::GPU::UnrealShaderTargetUtils::getTargetDetails(llvm::StringRef target,MLIRContext * context)
```

AST · строки 41–56

```
46 Если (target == "apple")
47   Объявляет — TargetAttr targetAttr = mlir::iree_compiler::IREE::GPU::getMetalTargetDetails(context);
48   Возвращает applyUnrealConstraints(targetAttr, context)
52 Объявляет — TargetAttr targetAttr = mlir::iree_compiler::IREE::GPU::getVulkanTargetDetails(target, context);
53 Если (!targetAttr)
54   Возвращает nullptr
55 Возвращает applyUnrealConstraints(targetAttr, context)
```

<a id="sym-277813"></a>

## mlir::iree_compiler::IREE::GPU::UnrealShaderTargetUtils::getTargetDetails

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/Iree/Compiler/Plugins/Target/UnrealShader/UnrealShaderTargetUtils.h, строка 14 · prototype

```
TargetAttr mlir::iree_compiler::IREE::GPU::UnrealShaderTargetUtils::getTargetDetails(llvm::StringRef target,MLIRContext * context)
```

[Разбор связанной реализации](symbols-0278.md#sym-277812)

Комментарий исходника

```
Returns a TargetAttr to describe the details of the given |target|, which can
be a product name like "rtx3090"/"mali-g710"/"adreno", a microarchitecture
name like "ampere"/"valhall", or "apple" for Apple/Metal GPUs. Returns a null
TargetAttr if the given |target| is not recognized.
```

<a id="sym-277814"></a>

## NNEMlirApi::NNEMlirStatusCode

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools.h, строка 59 · prototype

```
NNEMlirApi::NNEMlirStatusCode(NNEMLIR_CALL * GetStatusCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-277815"></a>

## NNEMlirApi::NNEMlirContext

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools.h, строка 62 · prototype

```
NNEMlirApi::NNEMlirContext(NNEMLIR_CALL * CreateContext)
```

Комментарий исходника

```
Context & parsing
```

<a id="sym-277816"></a>

## NNEMlirApi::NNEMlirStatus

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools.h, строка 63 · prototype

```
NNEMlirApi::NNEMlirStatus(NNEMLIR_CALL * ParseModuleFromBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-277817"></a>

## NNEMlirApi::NNEMlirStatus

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools.h, строка 64 · prototype

```
NNEMlirApi::NNEMlirStatus(NNEMLIR_CALL * ParseModuleFromFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-277818"></a>

## NNEMlirApi::size_t

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools.h, строка 67 · prototype

```
NNEMlirApi::size_t(NNEMLIR_CALL * GetPublicFunctionCount)
```

Комментарий исходника

```
Module-level introspection
```

<a id="sym-277819"></a>

## NNEMlirApi::NNEMlirFunction

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools.h, строка 68 · prototype

```
NNEMlirApi::NNEMlirFunction(NNEMLIR_CALL * GetPublicFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-277820"></a>

## NNEMlirApi::size_t

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools.h, строка 72 · prototype

```
NNEMlirApi::size_t(NNEMLIR_CALL * GetInputCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-277821"></a>

## NNEMlirApi::size_t

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools.h, строка 73 · prototype

```
NNEMlirApi::size_t(NNEMLIR_CALL * GetResultCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-277822"></a>

## NNEMlirApi::NNEMlirValue

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools.h, строка 74 · prototype

```
NNEMlirApi::NNEMlirValue(NNEMLIR_CALL * GetInputValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-277823"></a>

## NNEMlirApi::NNEMlirValue

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools.h, строка 75 · prototype

```
NNEMlirApi::NNEMlirValue(NNEMLIR_CALL * GetResultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-277824"></a>

## NNEMlirApi::size_t

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools.h, строка 81 · prototype

```
NNEMlirApi::size_t(NNEMLIR_CALL * GetShape)
```

Реализация для этой записи пока не установлена.

<a id="sym-277825"></a>

## NNEMlirGetInterface

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools.h, строка 93 · prototype

```
NNEMLIR_API const NNEMlirApi * NNEMLIR_CALL NNEMlirGetInterface(uint32_t MinVersion)
```

Комментарий исходника

```
Returns a pointer to the global NNEMlirApi or nullptr if the requested
minimum ABI version is newer than the implementation.
```

<a id="sym-277826"></a>

## NNEMlirTools::ThrowError

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 35 · function

```
void NNEMlirTools::ThrowError(const std::string & Message)
```

Передаёт управление NNEMLIR_CXX_API_THROW с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 35–37

```
36 Вызывает NNEMLIR_CXX_API_THROW(Message)
```

<a id="sym-277827"></a>

## NNEMlirTools::Api::Instance

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 43 · function

```
const Api & NNEMlirTools::Api::Instance()
```

Границы Ctags · строки 43–52

```
45 Если (!ApiPtr)
47   Вызывает ThrowError("Api::Initialize() has not been called")
50 Объявляет — static Api _Api;
51 Возвращает _Api
```

<a id="sym-277828"></a>

## NNEMlirTools::Api::Initialize

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 54 · function

```
void NNEMlirTools::Api::Initialize(const NNEMlirApi * Ptr)
```

AST · строки 54–62

```
56 Если (ApiPtr && ApiPtr != Ptr)
58   Вызывает ThrowError("Api already initialised with a different table")
61 Записывает в ApiPtr значение Ptr
```

<a id="sym-277829"></a>

## NNEMlirTools::Api::operator ->

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 64 · function

```
const NNEMlirApi * NNEMlirTools::Api::operator ->() const
```

AST · строки 64–64

```
64 Возвращает ApiPtr
```

<a id="sym-277830"></a>

## NNEMlirTools::Api::Api

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 69 · function

```
NNEMlirTools::Api::Api()
```

AST · строки 69–71

```
69 Пустое тело функции.
```

<a id="sym-277831"></a>

## NNEMlirTools::Api::Api

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 74 · prototype

```
NNEMlirTools::Api::Api(const Api &)
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-277832"></a>

## NNEMlirTools::Api::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 75 · prototype

```
Api & NNEMlirTools::Api::operator =(const Api &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-277833"></a>

## NNEMlirTools::Release

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 81 · function

```
void NNEMlirTools::Release(NNEMlirStatus Sts)
```

AST · строки 81–81

```
81 Вызывает Api::Instance()->ReleaseStatus(Sts)
```

<a id="sym-277834"></a>

## NNEMlirTools::Release

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 82 · function

```
void NNEMlirTools::Release(NNEMlirContext Ctx)
```

AST · строки 82–82

```
82 Вызывает Api::Instance()->ReleaseContext(Ctx)
```

<a id="sym-277835"></a>

## NNEMlirTools::Release

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 83 · function

```
void NNEMlirTools::Release(NNEMlirModule Mod)
```

AST · строки 83–83

```
83 Вызывает Api::Instance()->ReleaseModule(Mod)
```

<a id="sym-277836"></a>

## NNEMlirTools::Release

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 84 · function

```
void NNEMlirTools::Release(NNEMlirFunction Func)
```

AST · строки 84–84

```
84 Вызывает Api::Instance()->ReleaseFunction(Func)
```

<a id="sym-277837"></a>

## NNEMlirTools::Release

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 85 · function

```
void NNEMlirTools::Release(NNEMlirValue Val)
```

AST · строки 85–85

```
85 Вызывает Api::Instance()->ReleaseValue(Val)
```

<a id="sym-277838"></a>

## NNEMlirTools::UniqueHandle::UniqueHandle

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 92 · prototype

```
NNEMlirTools::UniqueHandle::UniqueHandle()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-277839"></a>

## NNEMlirTools::UniqueHandle::UniqueHandle

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 93 · function

```
NNEMlirTools::UniqueHandle::UniqueHandle(T Hdl)
```

AST · строки 93–93

```
93 Инициализирует — : Handle(Hdl)
93 Пустое тело функции.
```

<a id="sym-277840"></a>

## NNEMlirTools::UniqueHandle::~UniqueHandle

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 95 · function

```
NNEMlirTools::UniqueHandle::~UniqueHandle()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Reset()
```

<a id="sym-277841"></a>

## NNEMlirTools::UniqueHandle::UniqueHandle

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 100 · function

```
NNEMlirTools::UniqueHandle::UniqueHandle(UniqueHandle && Other)
```

AST · строки 100–100

```
100 Инициализирует — : Handle(std::exchange(Other.Handle, T{}))
100 Пустое тело функции.
```

<a id="sym-277842"></a>

## NNEMlirTools::UniqueHandle::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 102 · function

```
UniqueHandle & NNEMlirTools::UniqueHandle::operator =(UniqueHandle && Other)
```

Границы Ctags · строки 102–109

```
104 Если (this != &Other)
106   Вызывает Reset(Other.Release())
108 Возвращает *this
```

<a id="sym-277843"></a>

## NNEMlirTools::UniqueHandle::Reset

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 111 · function

```
void NNEMlirTools::UniqueHandle::Reset(T NewHandle=T{})
```

AST · строки 111–119

```
113 Если (Handle)
115   Вызывает NNEMlirTools::Release(Handle)
118 Записывает в Handle значение NewHandle
```

<a id="sym-277844"></a>

## NNEMlirTools::UniqueHandle::Release

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 121 · function

```
T NNEMlirTools::UniqueHandle::Release()
```

Возвращает результат std::exchange с аргументами Handle, T{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает std::exchange(Handle, T{})
```

<a id="sym-277845"></a>

## NNEMlirTools::UniqueHandle::UniqueHandle

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 127 · prototype

```
NNEMlirTools::UniqueHandle::UniqueHandle(const UniqueHandle &)
```

Явное объявление · строки 127–127

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-277846"></a>

## NNEMlirTools::UniqueHandle::operator =

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 128 · prototype

```
UniqueHandle & NNEMlirTools::UniqueHandle::operator =(const UniqueHandle &)
```

Явное объявление · строки 128–128

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-277847"></a>

## NNEMlirTools::UniqueHandle::Get

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 130 · function

```
T NNEMlirTools::UniqueHandle::Get() const
```

AST · строки 130–130

```
130 Возвращает Handle
```

<a id="sym-277848"></a>

## NNEMlirTools::UniqueHandle::operator bool

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 131 · function

```
NNEMlirTools::UniqueHandle::operator bool() const
```

Границы Ctags · строки 131–131

```
131 Возвращает Handle != T{}
```

<a id="sym-277849"></a>

## NNEMlirTools::Status::Status

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 144 · function

```
NNEMlirTools::Status::Status(NNEMlirStatus Sts)
```

AST · строки 144–147

```
144 Инициализирует — : UniqueHandle<NNEMlirStatus>(Sts)
146 Вызывает assert(Sts && "NNEMlirStatus handle must not be null")
```

<a id="sym-277850"></a>

## NNEMlirTools::Status::operator bool

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 150 · function

```
NNEMlirTools::Status::operator bool() const
```

Границы Ctags · строки 150–153

```
152 Возвращает Api::Instance()->GetStatusCode(Get()) == NNEMLIR_SUCCESS
```

<a id="sym-277851"></a>

## NNEMlirTools::Status::GetMessage

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 156 · function

```
std::string NNEMlirTools::Status::GetMessage() const
```

AST · строки 156–159

```
158 Возвращает Api::Instance()->StatusToString(Get())
```

<a id="sym-277852"></a>

## NNEMlirTools::Context::Context

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 166 · function

```
NNEMlirTools::Context::Context()
```

AST · строки 166–172

```
166 Инициализирует — : UniqueHandle<NNEMlirContext>(Api::Instance()->CreateContext())
168 Если (!Get())
170   Вызывает ThrowError("Failed to create context.")
```

<a id="sym-277853"></a>

## NNEMlirTools::Module::ParseFromFile

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 179 · function

```
Module NNEMlirTools::Module::ParseFromFile(const Context & Ctx,const char * Path)
```

AST · строки 179–188

```
181 Объявляет — NNEMlirModule Mod{};
182 Объявляет — const Status Sts = Api::Instance()->ParseModuleFromFile(Ctx.Get(), Path, &Mod);
183 Если (!Sts)
185   Вызывает ThrowError(Sts.GetMessage())
187 Возвращает Module(Mod)
```

<a id="sym-277854"></a>

## NNEMlirTools::Module::ParseFromBuffer

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 191 · function

```
Module NNEMlirTools::Module::ParseFromBuffer(const Context & Ctx,const char * Data,size_t Length)
```

AST · строки 191–200

```
193 Объявляет — NNEMlirModule Mod{};
194 Объявляет — const Status Sts = Api::Instance()->ParseModuleFromBuffer(Ctx.Get(), Data, Length, &Mod);
195 Если (!Sts)
197   Вызывает ThrowError(Sts.GetMessage())
199 Возвращает Module(Mod)
```

<a id="sym-277855"></a>

## NNEMlirTools::Module::GetFunctionCount

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 203 · function

```
size_t NNEMlirTools::Module::GetFunctionCount() const
```

AST · строки 203–206

```
205 Возвращает Api::Instance()->GetPublicFunctionCount(Get())
```

<a id="sym-277856"></a>

## NNEMlirTools::Module::GetFunction

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 209 · prototype

```
Function NNEMlirTools::Module::GetFunction(size_t Index) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277874)

Комментарий исходника

```
Retrieve a public function by index
```

<a id="sym-277857"></a>

## NNEMlirTools::Module::GetFunctions

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 212 · prototype

```
std::vector<Function> NNEMlirTools::Module::GetFunctions() const
```

[Разбор связанной реализации](symbols-0278.md#sym-277875)

Комментарий исходника

```
Get a vector containing all public functions
```

<a id="sym-277858"></a>

## NNEMlirTools::Module::Module

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 215 · function

```
NNEMlirTools::Module::Module(NNEMlirModule Mod)
```

AST · строки 215–218

```
215 Инициализирует — : UniqueHandle<NNEMlirModule>(Mod)
217 Вызывает assert(Mod && "NNEMlirModule handle must not be null")
```

<a id="sym-277859"></a>

## NNEMlirTools::Function::GetName

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 226 · function

```
std::string NNEMlirTools::Function::GetName() const
```

AST · строки 226–230

```
228 Объявляет — const char* Name = Api::Instance()->GetFunctionName(Get());
229 Возвращает Name ? Name : ""
```

<a id="sym-277860"></a>

## NNEMlirTools::Function::GetInputCount

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 233 · function

```
size_t NNEMlirTools::Function::GetInputCount() const
```

AST · строки 233–236

```
235 Возвращает Api::Instance()->GetInputCount(Get())
```

<a id="sym-277861"></a>

## NNEMlirTools::Function::GetInput

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 239 · prototype

```
Value NNEMlirTools::Function::GetInput(size_t Index) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277876)

Комментарий исходника

```
Get an input argument by index
```

<a id="sym-277862"></a>

## NNEMlirTools::Function::GetInputs

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 242 · prototype

```
std::vector<Value> NNEMlirTools::Function::GetInputs() const
```

[Разбор связанной реализации](symbols-0278.md#sym-277877)

Комментарий исходника

```
Get a vector with the input arguments
```

<a id="sym-277863"></a>

## NNEMlirTools::Function::GetResultCount

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 245 · function

```
size_t NNEMlirTools::Function::GetResultCount() const
```

AST · строки 245–248

```
247 Возвращает Api::Instance()->GetResultCount(Get())
```

<a id="sym-277864"></a>

## NNEMlirTools::Function::GetResult

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 251 · prototype

```
Value NNEMlirTools::Function::GetResult(size_t Index) const
```

[Разбор связанной реализации](symbols-0278.md#sym-277878)

Комментарий исходника

```
Get a result by index
```

<a id="sym-277865"></a>

## NNEMlirTools::Function::GetResults

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 254 · prototype

```
std::vector<Value> NNEMlirTools::Function::GetResults() const
```

[Разбор связанной реализации](symbols-0278.md#sym-277879)

Комментарий исходника

```
Get a vector with the results
```

<a id="sym-277866"></a>

## NNEMlirTools::Function::Function

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 258 · function

```
NNEMlirTools::Function::Function(NNEMlirFunction Fn)
```

AST · строки 258–261

```
258 Инициализирует — : UniqueHandle<NNEMlirFunction>(Fn)
260 Вызывает assert(Fn && "NNEMlirFunction handle must not be null")
```

<a id="sym-277867"></a>

## NNEMlirTools::Value::GetElementType

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 269 · function

```
std::string NNEMlirTools::Value::GetElementType() const
```

AST · строки 269–272

```
270 Объявляет — const char* Type = Api::Instance()->GetElementTypeText(Get());
271 Возвращает Type ? Type : ""
```

<a id="sym-277868"></a>

## NNEMlirTools::Value::GetShapeTypeText

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 275 · function

```
std::string NNEMlirTools::Value::GetShapeTypeText() const
```

AST · строки 275–289

```
276 Объявляет — const std::vector<int64_t> Shape = GetShape();
277 Объявляет — const std::string ElementType = GetElementType();
279 Объявляет — std::string Result;
280 Цикл — for (size_t i = 0; i < Shape.size(); i++)
282   Если (i)
282     Вызывает Result.push_back('x')
283   Обновляет Result операцией += с (Shape[i] < 0 ? "?" : std::to_string(Shape[i]))
285 Если (!Result.empty())
285   Вызывает Result.push_back('x')
286 Обновляет Result операцией += с ElementType
288 Возвращает Result
```

<a id="sym-277869"></a>

## NNEMlirTools::Value::GetName

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 292 · function

```
std::string NNEMlirTools::Value::GetName() const
```

AST · строки 292–295

```
293 Объявляет — const char* Name = Api::Instance()->GetValueName(Get());
294 Возвращает Name ? Name : ""
```

<a id="sym-277870"></a>

## NNEMlirTools::Value::GetRank

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 298 · function

```
size_t NNEMlirTools::Value::GetRank() const
```

AST · строки 298–301

```
300 Возвращает Api::Instance()->GetShape(Get(), nullptr, 0)
```

<a id="sym-277871"></a>

## NNEMlirTools::Value::GetShape

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 304 · function

```
std::vector<int64_t> NNEMlirTools::Value::GetShape() const
```

AST · строки 304–313

```
305 Объявляет — const size_t Rank = GetRank();
307 Объявляет — std::vector<int64_t> Result(Rank);
308 Если (Rank)
310   Вызывает Api::Instance()->GetShape(Get(), Result.data(), Rank)
312 Возвращает Result
```

<a id="sym-277872"></a>

## NNEMlirTools::Value::GetShape

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 316 · function

```
size_t NNEMlirTools::Value::GetShape(int64_t * ShapeArray,size_t Capacity) const
```

AST · строки 316–318

```
317 Возвращает Api::Instance()->GetShape(Get(), ShapeArray, Capacity)
```

<a id="sym-277873"></a>

## NNEMlirTools::Value::Value

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 322 · function

```
NNEMlirTools::Value::Value(NNEMlirValue Val)
```

AST · строки 322–325

```
322 Инициализирует — : UniqueHandle<NNEMlirValue>(Val)
324 Вызывает assert(Val && "NNEMlirValue handle must not be null")
```

<a id="sym-277874"></a>

## NNEMlirTools::Module::GetFunction

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 328 · function

```
Function NNEMlirTools::Module::GetFunction(size_t Index) const
```

AST · строки 328–335

```
330 Если (Index >= GetFunctionCount())
332   Вызывает ThrowError("GetFunction index out of range")
334 Возвращает Function(Api::Instance()->GetPublicFunction(Get(), Index))
```

<a id="sym-277875"></a>

## NNEMlirTools::Module::GetFunctions

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 337 · function

```
std::vector<Function> NNEMlirTools::Module::GetFunctions() const
```

AST · строки 337–349

```
339 Объявляет — const size_t NumFuns = GetFunctionCount();
341 Объявляет — std::vector<Function> Result;
342 Вызывает Result.reserve(NumFuns)
343 Цикл — for (size_t i = 0; i < NumFuns; i++)
345   Вызывает Result.push_back(GetFunction(i))
348 Возвращает Result
```

<a id="sym-277876"></a>

## NNEMlirTools::Function::GetInput

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 351 · function

```
Value NNEMlirTools::Function::GetInput(size_t Index) const
```

AST · строки 351–359

```
353 Если (Index >= GetInputCount())
355   Вызывает ThrowError("input index out of range")
358 Возвращает Value(Api::Instance()->GetInputValue(Get(), Index))
```

<a id="sym-277877"></a>

## NNEMlirTools::Function::GetInputs

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 361 · function

```
std::vector<Value> NNEMlirTools::Function::GetInputs() const
```

AST · строки 361–373

```
363 Объявляет — const size_t NumInputs = GetInputCount();
365 Объявляет — std::vector<Value> Result;
366 Вызывает Result.reserve(NumInputs)
367 Цикл — for (size_t i = 0; i < NumInputs; i++)
369   Вызывает Result.push_back(GetInput(i))
372 Возвращает Result
```

<a id="sym-277878"></a>

## NNEMlirTools::Function::GetResult

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 375 · function

```
Value NNEMlirTools::Function::GetResult(size_t Index) const
```

AST · строки 375–383

```
377 Если (Index >= GetResultCount())
379   Вызывает ThrowError("result index out of range")
382 Возвращает Value(Api::Instance()->GetResultValue(Get(), Index))
```

<a id="sym-277879"></a>

## NNEMlirTools::Function::GetResults

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Include/NNEMlirTools_cxx_api.h, строка 385 · function

```
std::vector<Value> NNEMlirTools::Function::GetResults() const
```

AST · строки 385–397

```
387 Объявляет — const size_t NumResults = GetResultCount();
389 Объявляет — std::vector<Value> Result;
390 Вызывает Result.reserve(NumResults)
391 Цикл — for (size_t i = 0; i < NumResults; i++)
393   Вызывает Result.push_back(GetResult(i))
396 Возвращает Result
```

<a id="sym-277880"></a>

## NNEMlirStatus_s::NNEMlirStatus_s

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 56 · function

```
NNEMlirStatus_s::NNEMlirStatus_s(NNEMlirStatusCode C)
```

AST · строки 56–56

```
56 Инициализирует — : Code(C)
56 Пустое тело функции.
```

<a id="sym-277881"></a>

## NNEMlirStatus_s::NNEMlirStatus_s

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 58 · function

```
NNEMlirStatus_s::NNEMlirStatus_s(NNEMlirStatusCode C,const std::string & Msg)
```

AST · строки 58–58

```
58 Инициализирует — : Code(C), Message(Msg)
58 Пустое тело функции.
```

<a id="sym-277882"></a>

## NNEMlirContext_s::NNEMlirContext_s

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 75 · function

```
NNEMlirContext_s::NNEMlirContext_s(std::shared_ptr<mlir::MLIRContext> Ctx)
```

AST · строки 75–75

```
75 Инициализирует — : Context(std::move(Ctx))
75 Пустое тело функции.
```

<a id="sym-277883"></a>

## NNEMlirModule_s::NNEMlirModule_s

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 86 · function

```
NNEMlirModule_s::NNEMlirModule_s(std::shared_ptr<mlir::MLIRContext> Ctx,std::shared_ptr<mlir::OwningOpRef<mlir::ModuleOp>> Mod)
```

AST · строки 86–99

```
87 Инициализирует — : Context(std::move(Ctx)), Module(std::move(Mod))
89 Объявляет — mlir::ModuleOp ModOp = Module->get();
90 Вызывает PublicFuncs.clear()
92 Перебор — for (mlir::FunctionOpInterface Func : ModOp.getOps<mlir::FunctionOpInterface>())
94   Если (auto Sym = llvm::dyn_cast<mlir::SymbolOpInterface>(Func.getOperation()); Sym && Sym.isPublic())
96     Вызывает PublicFuncs.push_back(Func)
```

<a id="sym-277884"></a>

## NNEMlirFunction_s::NNEMlirFunction_s

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 112 · function

```
NNEMlirFunction_s::NNEMlirFunction_s(std::shared_ptr<mlir::MLIRContext> Ctx,std::shared_ptr<mlir::OwningOpRef<mlir::ModuleOp>> Mod,mlir::FunctionOpInterface Fn)
```

AST · строки 112–113

```
113 Инициализирует — : Context(Ctx), Module(std::move(Mod)), Func(Fn)
113 Пустое тело функции.
```

<a id="sym-277885"></a>

## NNEMlirValue_s::NNEMlirValue_s

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 130 · function

```
NNEMlirValue_s::NNEMlirValue_s(std::shared_ptr<mlir::MLIRContext> Ctx,std::shared_ptr<mlir::OwningOpRef<mlir::ModuleOp>> Mod,mlir::Value Arg)
```

AST · строки 130–131

```
131 Инициализирует — : Context(Ctx), Module(std::move(Mod)), Argument(Arg), bIsResult(false)
131 Пустое тело функции.
```

<a id="sym-277886"></a>

## NNEMlirValue_s::NNEMlirValue_s

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 133 · function

```
NNEMlirValue_s::NNEMlirValue_s(std::shared_ptr<mlir::MLIRContext> Ctx,std::shared_ptr<mlir::OwningOpRef<mlir::ModuleOp>> Mod,mlir::Type ResTy)
```

AST · строки 133–134

```
134 Инициализирует — : Context(Ctx), Module(std::move(Mod)), ResultType(ResTy), bIsResult(true)
134 Пустое тело функции.
```

<a id="sym-277887"></a>

## NNEMlirStatusToString

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 137 · function

```
const char * NNEMlirStatusToString(NNEMlirStatus Status)
```

AST · строки 137–152

```
139 Если (!Status->Message.empty())
141   Возвращает Status->Message.c_str()
144 Выбор ветви — switch(Status->Code)
146   Ветка NNEMLIR_SUCCESS
146     Возвращает "success"
147   Ветка NNEMLIR_ERR_PARSE_FAILED
147     Возвращает "failed to parse"
148   Ветка NNEMLIR_ERR_BAD_ARGUMENT
148     Возвращает "bad argument"
149   Ветка NNEMLIR_ERR_INTERNAL
149     Возвращает "internal error"
150   Ветка default
150     Возвращает "unknown status"
```

<a id="sym-277888"></a>

## NNEMlirGetStatusCode

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 154 · function

```
NNEMlirStatusCode NNEMlirGetStatusCode(NNEMlirStatus Status)
```

AST · строки 154–157

```
156 Возвращает Status->Code
```

<a id="sym-277889"></a>

## NNEMlirCreateContext

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 159 · function

```
NNEMlirContext NNEMlirCreateContext()
```

AST · строки 159–198

```
161 Объявляет — std::shared_ptr<mlir::MLIRContext> Context = std::make_shared<mlir::MLIRContext>();
165 Вызывает Context->getOrLoadDialect<mlir::arith::ArithDialect>()
166 Вызывает Context->getOrLoadDialect<mlir::func::FuncDialect>()
167 Вызывает Context->getOrLoadDialect<mlir::linalg::LinalgDialect>()
168 Вызывает Context->getOrLoadDialect<mlir::math::MathDialect>()
169 Вызывает Context->getOrLoadDialect<mlir::scf::SCFDialect>()
170 Вызывает Context->getOrLoadDialect<mlir::tensor::TensorDialect>()
176 Вызывает Context->getOrLoadDialect<mlir::chlo::ChloDialect>()
177 Вызывает Context->getOrLoadDialect<mlir::shape::ShapeDialect>()
178 Вызывает Context->getOrLoadDialect<mlir::stablehlo::StablehloDialect>()
179 Вызывает Context->getOrLoadDialect<mlir::vhlo::VhloDialect>()
181 Вызывает Context->getOrLoadDialect<mlir::iree_compiler::IREE::LinalgExt::IREELinalgExtDialect>()
182 Вызывает Context->getOrLoadDialect<mlir::ml_program::MLProgramDialect>()
183 Вызывает Context->getOrLoadDialect<mlir::torch::TMTensor::TMTensorDialect>()
184 Вызывает Context->getOrLoadDialect<mlir::torch::Torch::TorchDialect>()
185 Вызывает Context->getOrLoadDialect<mlir::torch::TorchConversion::TorchConversionDialect>()
187 Вызывает Context->getOrLoadDialect<mlir::tosa::TosaDialect>()
192 Вызывает Context->getOrLoadDialect<mlir::iree_compiler::IREE::Flow::FlowDialect>()
193 Вызывает Context->getOrLoadDialect<mlir::iree_compiler::IREE::HAL::HALDialect>()
194 Вызывает Context->getOrLoadDialect<mlir::iree_compiler::IREE::Stream::StreamDialect>()
195 Вызывает Context->getOrLoadDialect<mlir::iree_compiler::IREE::Util::UtilDialect>()
197 Возвращает new NNEMlirContext_s(std::move(Context))
```

<a id="sym-277890"></a>

## NNEMlirReleaseStatus

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 200 · function

```
void NNEMlirReleaseStatus(NNEMlirStatus Status)
```

AST · строки 200–204

```
202 Если (!Status)
202   Завершает вызов без значения
203 Операция — delete Status
```

<a id="sym-277891"></a>

## NNEMlirReleaseContext

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 206 · function

```
void NNEMlirReleaseContext(NNEMlirContext Context)
```

AST · строки 206–210

```
208 Если (!Context)
208   Завершает вызов без значения
209 Операция — delete Context
```

<a id="sym-277892"></a>

## NNEMlirReleaseModule

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 212 · function

```
void NNEMlirReleaseModule(NNEMlirModule Module)
```

AST · строки 212–216

```
214 Если (!Module)
214   Завершает вызов без значения
215 Операция — delete Module
```

<a id="sym-277893"></a>

## NNEMlirReleaseFunction

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 218 · function

```
void NNEMlirReleaseFunction(NNEMlirFunction Func)
```

AST · строки 218–222

```
220 Если (!Func)
220   Завершает вызов без значения
221 Операция — delete Func
```

<a id="sym-277894"></a>

## NNEMlirReleaseValue

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 224 · function

```
void NNEMlirReleaseValue(NNEMlirValue Value)
```

AST · строки 224–228

```
226 Если (!Value)
226   Завершает вызов без значения
227 Операция — delete Value
```

<a id="sym-277895"></a>

## ParseSourceFile

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 230 · function

```
NNEMlirStatus ParseSourceFile(NNEMlirContext Context,std::unique_ptr<llvm::MemoryBuffer> MemoryBuffer,NNEMlirModule * OutModule)
```

AST · строки 230–251

```
232 Объявляет — llvm::SourceMgr SourceMgr;
233 Вызывает SourceMgr.AddNewSourceBuffer(std::move(MemoryBuffer), llvm::SMLoc())
235 Объявляет — std::string DiagnosticsStr;
236 Объявляет — llvm::raw_string_ostream DiagOS(DiagnosticsStr);
237 Объявляет — mlir::SourceMgrDiagnosticHandler SourceMgrHandler(SourceMgr, Context->Context.get(), DiagOS);
239 Объявляет — const mlir::ParserConfig Config(Context->Context.get(), false);
240 Объявляет — mlir::OwningOpRef<mlir::ModuleOp> ModuleRef = mlir::parseSourceFile<mlir::ModuleOp>(SourceMgr, Config);
241 Если (!ModuleRef)
243   Вызывает DiagOS.flush()
245   Возвращает MAKE_ERROR_STATUS(NNEMLIR_ERR_PARSE_FAILED, DiagnosticsStr.empty() ? "Failed to parse from buffer" : DiagnosticsStr)
248 Записывает в *OutModule значение new NNEMlirModule_s(Context->Context, std::make_shared<mlir::OwningOpRef<mlir::ModuleOp>>(std::move(ModuleRef)))
250 Возвращает MAKE_STATUS_SUCCESS()
```

<a id="sym-277896"></a>

## NNEMlirParseModuleFromBuffer

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 253 · function

```
NNEMlirStatus NNEMlirParseModuleFromBuffer(NNEMlirContext Context,const char * Data,size_t Length,NNEMlirModule * OutModule)
```

AST · строки 253–270

```
255 Если (!Context || !Data || Length == 0 || !OutModule)
257   Возвращает MAKE_STATUS_FROM_CODE(NNEMLIR_ERR_BAD_ARGUMENT)
260 Объявляет — llvm::StringRef Source(Data, Length);
263 Объявляет — llvm::ErrorOr<std::unique_ptr<llvm::MemoryBuffer>> FileOrErr = llvm::MemoryBuffer::getMemBufferCopy(Source, "<Buffer>");
264 Если (std::error_code ErrorCode = FileOrErr.getError())
266   Возвращает MAKE_ERROR_STATUS(NNEMLIR_ERR_INTERNAL, "Could not get memory buffer copy: " + ErrorCode.message())
269 Возвращает ParseSourceFile(Context, std::move(*FileOrErr), OutModule)
```

<a id="sym-277897"></a>

## NNEMlirParseModuleFromFile

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 272 · function

```
NNEMlirStatus NNEMlirParseModuleFromFile(NNEMlirContext Context,const char * Path,NNEMlirModule * OutModule)
```

AST · строки 272–286

```
274 Если (!Context || !Path || !OutModule)
276   Возвращает MAKE_STATUS_FROM_CODE(NNEMLIR_ERR_BAD_ARGUMENT)
279 Объявляет — llvm::ErrorOr<std::unique_ptr<llvm::MemoryBuffer>> FileOrErr = llvm::MemoryBuffer::getFileOrSTDIN(Path);
280 Если (std::error_code ErrorCode = FileOrErr.getError())
282   Возвращает MAKE_ERROR_STATUS(NNEMLIR_ERR_INTERNAL, "Could not open input file: " + ErrorCode.message())
285 Возвращает ParseSourceFile(Context, std::move(*FileOrErr), OutModule)
```

<a id="sym-277898"></a>

## NNEMlirGetPublicFunctionCount

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 288 · function

```
size_t NNEMlirGetPublicFunctionCount(NNEMlirModule Module)
```

AST · строки 288–293

```
290 Если (!Module)
290   Возвращает 0
292 Возвращает Module->PublicFuncs.size()
```

<a id="sym-277899"></a>

## NNEMlirGetPublicFunction

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 295 · function

```
NNEMlirFunction NNEMlirGetPublicFunction(NNEMlirModule Module,size_t Index)
```

AST · строки 295–303

```
297 Если (!Module)
297   Возвращает nullptr
298 Если (Index >= Module->PublicFuncs.size())
298   Возвращает nullptr
300 Объявляет — const mlir::FunctionOpInterface Func = Module->PublicFuncs[Index];
302 Возвращает new NNEMlirFunction_s(Module->Context, Module->Module, Func)
```

<a id="sym-277900"></a>

## NNEMlirGetFunctionName

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 305 · function

```
const char * NNEMlirGetFunctionName(NNEMlirFunction Func)
```

AST · строки 305–315

```
307 Если (!Func)
307   Возвращает nullptr
309 Если (Func->CachedName.empty())
311   Записывает в Func->CachedName значение Func->Func.getName().str()
314 Возвращает Func->CachedName.c_str()
```

<a id="sym-277901"></a>

## NNEMlirGetInputCount

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 317 · function

```
size_t NNEMlirGetInputCount(NNEMlirFunction Func)
```

AST · строки 317–322

```
319 Если (!Func)
319   Возвращает 0
321 Возвращает Func->Func.getNumArguments()
```

<a id="sym-277902"></a>

## NNEMlirGetResultCount

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 324 · function

```
size_t NNEMlirGetResultCount(NNEMlirFunction Func)
```

AST · строки 324–329

```
326 Если (!Func)
326   Возвращает 0
328 Возвращает Func->Func.getNumResults()
```

<a id="sym-277903"></a>

## NNEMlirGetInputValue

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 331 · function

```
NNEMlirValue NNEMlirGetInputValue(NNEMlirFunction Func,size_t Index)
```

AST · строки 331–339

```
333 Если (!Func)
333   Возвращает nullptr
334 Если (Index >= Func->Func.getNumArguments())
334   Возвращает nullptr
336 Объявляет — const mlir::Value Argument = Func->Func.getArgument(Index);
338 Возвращает new NNEMlirValue_s(Func->Context, Func->Module, Argument)
```

<a id="sym-277904"></a>

## NNEMlirGetResultValue

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 341 · function

```
NNEMlirValue NNEMlirGetResultValue(NNEMlirFunction Func,size_t Index)
```

AST · строки 341–349

```
343 Если (!Func)
343   Возвращает nullptr
344 Если (Index >= Func->Func.getNumResults())
344   Возвращает nullptr
346 Объявляет — const mlir::Type ResultType = Func->Func.getResultTypes()[Index];
348 Возвращает new NNEMlirValue_s(Func->Context, Func->Module, ResultType)
```

<a id="sym-277905"></a>

## NNEMlirGetValueName

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 351 · function

```
const char * NNEMlirGetValueName(NNEMlirValue Value)
```

AST · строки 351–369

```
353 Если (!Value)
353   Возвращает nullptr
354 Если (Value->bIsResult)
354   Возвращает nullptr
356 Если (Value->CachedName.empty())
358   Объявляет — const mlir::BlockArgument BlockArg = mlir::cast<mlir::BlockArgument>(Value->Argument);
359   Объявляет — mlir::FunctionOpInterface Func = mlir::cast<mlir::FunctionOpInterface>(BlockArg.getOwner()->getParentOp());
361   Объявляет — const unsigned int Index = BlockArg.getArgNumber();
362   Если (auto Attr = Func.getArgAttrOfType<mlir::StringAttr>(Index, "llvm.name"))
364     Записывает в Value->CachedName значение Attr.getValue().str()
368 Возвращает Value->CachedName.empty() ? nullptr : Value->CachedName.c_str()
```

<a id="sym-277906"></a>

## NNEMlirGetValueTypeText

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 371 · function

```
const char * NNEMlirGetValueTypeText(NNEMlirValue Value)
```

AST · строки 371–387

```
373 Если (!Value)
373   Возвращает nullptr
375 Если (Value->CachedType.empty())
377   Объявляет — mlir::Type Type = Value->bIsResult ? Value->ResultType : Value->Argument.getType();
379   Объявляет — std::string TypeStr;
380   Объявляет — llvm::raw_string_ostream Os(TypeStr);
381   Вызывает Type.print(Os)
383   Записывает в Value->CachedType значение TypeStr
386 Возвращает Value->CachedType.c_str()
```

<a id="sym-277907"></a>

## NNEMlirGetElementTypeText

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 389 · function

```
const char * NNEMlirGetElementTypeText(NNEMlirValue Value)
```

AST · строки 389–419

```
391 Если (!Value)
391   Возвращает nullptr
393 Если (Value->CachedElementType.empty())
395   Объявляет — mlir::Type Type = Value->bIsResult ? Value->ResultType : Value->Argument.getType();
398   Если (auto Shaped = mlir::dyn_cast<mlir::ShapedType>(Type))
400     Записывает в Type значение Shaped.getElementType()
402   Иначе
402     Если (auto TorchTensor = mlir::dyn_cast<mlir::torch::Torch::BaseTensorType>(Type))
404       Если (auto DType = TorchTensor.getOptionalDtype())
406         Записывает в Type значение DType
411   Объявляет — std::string TypeStr;
412   Объявляет — llvm::raw_string_ostream Os(TypeStr);
413   Вызывает Type.print(Os)
415   Записывает в Value->CachedElementType значение TypeStr
418 Возвращает Value->CachedElementType.c_str()
```

<a id="sym-277908"></a>

## NNEMlirGetShape

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 421 · function

```
size_t NNEMlirGetShape(NNEMlirValue Value,int64_t * Dims,size_t Capacity)
```

AST · строки 421–492

```
423 Если (!Value)
425   Возвращает 0
428 Объявляет — mlir::Type Type = Value->bIsResult ? Value->ResultType : Value->Argument.getType();
431 Если (auto Shaped = mlir::dyn_cast<mlir::ShapedType>(Type))
433   Если (!Shaped.hasRank())
435     Возвращает 0
438   Объявляет — const size_t Rank = Shaped.getRank();
439   Если (!Dims || Capacity == 0)
441     Возвращает Rank
444   Объявляет — const size_t Num = std::min(Rank, Capacity);
445   Объявляет — const llvm::ArrayRef<int64_t> Shape = Shaped.getShape();
446   Цикл — for (size_t i = 0; i < Num; ++i)
448     Объявляет — int64_t Dim = Shape[i];
449     Если (mlir::ShapedType::isDynamic(Dim))
451       Записывает в Dim значение -1
453     Записывает в Dims[i] значение Dim
456   Возвращает Num
460 Если (auto TorchTensor = mlir::dyn_cast<mlir::torch::Torch::BaseTensorType>(Type))
462   Если (auto OptSizes = TorchTensor.getOptionalSizes())
464     Объявляет — const llvm::ArrayRef<int64_t> Shape = *OptSizes;
465     Объявляет — const size_t Rank = Shape.size();
467     Если (!Dims || Capacity == 0)
469       Возвращает Rank
472     Объявляет — const size_t Num = std::min(Rank, Capacity);
473     Цикл — for (size_t i = 0; i < Num; ++i)
475       Объявляет — int64_t Dim = Shape[i];
476       Если (Dim == mlir::torch::Torch::kUnknownSize)
478         Записывает в Dim значение -1
480       Записывает в Dims[i] значение Dim
483     Возвращает Num
487   Возвращает 0
491 Возвращает 0
```

<a id="sym-277909"></a>

## NNEMlirGetInterface

Plugins/Experimental/NNERuntimeIREE/Source/ExternalBuild/Source/NNEMlirTools/NNERuntimeIREE/Source/NNEMlirTools.cpp, строка 523 · function

```
const NNEMlirApi * NNEMlirGetInterface(uint32_t MinVersion)
```

AST · строки 523–526

```
525 Возвращает (MinVersion <= G_Api.AbiVersion) ? &G_Api : nullptr
```

<a id="sym-277910"></a>

## FIREECompilerRDGBuildTargetResult::Serialize

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Internal/IREECompilerRDG.h, строка 38 · function

```
bool FIREECompilerRDGBuildTargetResult::Serialize(FArchive & Ar)
```

AST · строки 38–58

```
41 Объявляет — UScriptStruct* Struct = FIREECompilerRDGBuildTargetResult::StaticStruct();
42 Вызывает Struct->SerializeTaggedProperties(Ar, reinterpret_cast<uint8*>(this), Struct, nullptr)
44 Если (Ar.IsLoading())
46   Операция — Ar << DataSize
47   Вызывает VmfbData.SetNumUninitialized(DataSize)
48   Вызывает Ar.Serialize((void*)VmfbData.GetData(), DataSize)
50 Иначе
50   Если (Ar.IsSaving())
52     Записывает в DataSize значение VmfbData.Num()
53     Операция — Ar << DataSize
54     Вызывает Ar.Serialize((void*)VmfbData.GetData(), DataSize)
57 Возвращает true
```

<a id="sym-277911"></a>

## UE::IREE::Compiler::RDG::FCompiler::FCompiler

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Internal/IREECompilerRDG.h, строка 114 · prototype

```
UE::IREE::Compiler::RDG::FCompiler::FCompiler(const ITargetPlatform * TargetPlatform,const FString & InImporterCommand,const FString & InImporterArguments,const FString & InCompilerCommand,const FString & InSharedLibExt,TConstArrayView<FBuildTarget> InBuildTargets,const FMD5Hash & InHash)
```

[Разбор связанной реализации](symbols-0278.md#sym-277926)

<a id="sym-277912"></a>

## UE::IREE::Compiler::RDG::FCompiler::~FCompiler

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Internal/IREECompilerRDG.h, строка 117 · function

```
UE::IREE::Compiler::RDG::FCompiler::~FCompiler()
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-277913"></a>

## UE::IREE::Compiler::RDG::FCompiler::Make

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Internal/IREECompilerRDG.h, строка 118 · prototype

```
TUniquePtr<FCompiler> UE::IREE::Compiler::RDG::FCompiler::Make(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0278.md#sym-277927)

<a id="sym-277914"></a>

## UE::IREE::Compiler::RDG::FCompiler::GetHash

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Internal/IREECompilerRDG.h, строка 121 · function

```
const FMD5Hash & UE::IREE::Compiler::RDG::FCompiler::GetHash() const
```

Границы Ctags · строки 121–121

```
121 Возвращает Hash
```

<a id="sym-277915"></a>

## UE::IREE::Compiler::RDG::FCompiler::ImportOnnx

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Internal/IREECompilerRDG.h, строка 122 · prototype

```
bool UE::IREE::Compiler::RDG::FCompiler::ImportOnnx(TConstArrayView<uint8> InFileData,const FString & InModelName,const FString & InOutputDir,TArray64<uint8> & OutMlirData)
```

[Разбор связанной реализации](symbols-0278.md#sym-277928)

<a id="sym-277916"></a>

## UE::IREE::Compiler::RDG::FCompiler::CompileMlir

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Internal/IREECompilerRDG.h, строка 123 · prototype

```
bool UE::IREE::Compiler::RDG::FCompiler::CompileMlir(TConstArrayView<uint8> InFileData,const FString & InModelName,const FString & InOutputDir,TConstArrayView<EShaderPlatform> ShaderPlatforms,FIREECompilerRDGResult & OutCompilerResult)
```

[Разбор связанной реализации](symbols-0278.md#sym-277929)

<a id="sym-277917"></a>

## UE::IREE::HAL::RDG::DeviceCreate

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Internal/IREEDriverRDG.h, строка 27 · prototype

```
iree_status_t UE::IREE::HAL::RDG::DeviceCreate(iree_string_view_t Identifier,iree_allocator_t HostAllocator,const TMap<FString,TConstArrayView<uint8>> & Executables,iree_hal_device_t ** OutDevice)
```

[Разбор связанной реализации](symbols-0278.md#sym-278000)

<a id="sym-277918"></a>

## UE::IREE::HAL::RDG::BufferWrapRDG

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Internal/IREEDriverRDG.h, строка 29 · prototype

```
iree_status_t UE::IREE::HAL::RDG::BufferWrapRDG(iree_allocator_t HostAllocator,iree_hal_allocator_t * DeviceAllocator,iree_hal_memory_type_t MemoryType,iree_hal_memory_access_t AllowedAccess,iree_hal_buffer_usage_t AllowedUsage,iree_device_size_t AllocationSize,iree_device_size_t ByteOffset,iree_device_size_t ByteLength,FRDGBuilder * GraphBuilder,FRDGBufferRef RDGBuffer,iree_hal_buffer_release_callback_t UserReleaseCallback,iree_hal_buffer_t ** OutBuffer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277945)

<a id="sym-277919"></a>

## UE::IREE::HAL::RDG::BufferRDGBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Internal/IREEDriverRDG.h, строка 30 · prototype

```
FRDGBufferRef UE::IREE::HAL::RDG::BufferRDGBuffer(iree_hal_buffer_t * Buffer,FRDGBuilder * GraphBuilder)
```

[Разбор связанной реализации](symbols-0278.md#sym-277948)

<a id="sym-277920"></a>

## UE::IREE::HAL::RDG::DeviceAllocatorSetGraphBuilder

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Internal/IREEDriverRDG.h, строка 32 · prototype

```
void UE::IREE::HAL::RDG::DeviceAllocatorSetGraphBuilder(iree_hal_allocator_t * DeviceAllocator,FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0279.md#sym-278019)

<a id="sym-277921"></a>

## UE::IREE::HAL::RDG::DeviceAllocatorGetGraphBuilder

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Internal/IREEDriverRDG.h, строка 33 · prototype

```
FRDGBuilder & UE::IREE::HAL::RDG::DeviceAllocatorGetGraphBuilder(iree_hal_allocator_t * DeviceAllocator)
```

[Разбор связанной реализации](symbols-0279.md#sym-278020)

<a id="sym-277922"></a>

## UE::IREE::HAL::RDG::DeviceAllocatorResetGraphBuilder

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Internal/IREEDriverRDG.h, строка 34 · prototype

```
void UE::IREE::HAL::RDG::DeviceAllocatorResetGraphBuilder(iree_hal_allocator_t * DeviceAllocator)
```

[Разбор связанной реализации](symbols-0279.md#sym-278021)

<a id="sym-277923"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Internal/IREEDriverRDGLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIREEDriverRDG,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-277924"></a>

## UE::IREE::Compiler::RDG::Private::CompileAndSerializeShaderFromHLSLSource

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREECompilerRDG.cpp, строка 38 · function

```
bool UE::IREE::Compiler::RDG::Private::CompileAndSerializeShaderFromHLSLSource(const FString & HlslFilepath,EShaderPlatform ShaderPlatform,const ITargetPlatform * TargetPlatform,const FString & Outdir,bool bDumpHLSL,FIREECompilerRDGExecutableData & ExecutableData)
```

AST с фрагментами · строки 38–122

```
40 Вызывает UE_LOGF(LogIREEDriverRDG, Log, "Process %ls", *HlslFilepath)
42 Объявляет — FString HlslSource;
43 Если (!FFileHelper::LoadFileToString(HlslSource, *HlslFilepath))
45   Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "Could not load file to string: %ls", *HlslFilepath)
46   Возвращает false
49 Если (FDataDrivenShaderPlatformInfo::GetSupportsRealTypes(ShaderPlatform) == ERHIFeatureSupport::RuntimeGuaranteed)
51   Вызывает HlslSource.ReplaceInline(TEXT("min16float2"), TEXT("float16_t2"))
54 Если (FDataDrivenShaderPlatformInfo::GetIsLanguageSony(ShaderPlatform))
57   Вызывает HlslSource.ReplaceInline(TEXT("ull"), TEXT("ul"))
60 Объявляет — const FString MetadataFilepath = FPaths::GetBaseFilename(HlslFilepath, false) + ".spmetadata";
62 Объявляет — FIREEDriverRDGShaderParametersMetadata IREEShaderParametersMetadata;
63 Если (!HAL::RDG::BuildIREEShaderParametersMetadata(MetadataFilepath, IREEShaderParametersMetadata))
65   Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "Could not build shader parameter metadata!")
66   Возвращает false
69 Объявляет — TUniquePtr<FNNERuntimeIREEShaderParametersMetadataAllocations> ShaderParameterMetadataAllocations = MakeUnique<FNNERuntimeIREEShaderParametersMetadataAllocations>();
70 Объявляет — FShaderParametersMetadata* ShaderParametersMetadata = HAL::RDG::BuildShaderParametersMetadata(IREEShaderParametersMetadata, *ShaderParameterMetadataAllocations);
72 Объявляет — const FStaticFeatureLevel FeatureLevel = GetMaxSupportedFeatureLevel(ShaderPlatform);
73 Объявляет — const FString HlslEntryPointName = TEXT("main");
75 Объявляет — TUniquePtr<FNNERuntimeIREEResource> KernelResource = MakeUnique<FNNERuntimeIREEResource>();
76 Вызывает KernelResource->SetupResource( FeatureLevel.operator ERHIFeatureLevel::Type(), HlslEntryPointName, HlslEntryPointName, FString(), HlslSource, MoveTemp(ShaderParameterMetadataAllocations), ShaderParametersMetadata, FName(), {} )
88 Если (!KernelResource->CacheShaders(ShaderPlatform, TargetPlatform, true, true))
90   Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "Failed to compile FNNERuntimeIREEResource [%ls] for platform [%ls].", *KernelResource->GetFriendlyName(), *LegacyShaderPlatformToShaderFormat(ShaderPlatform).ToString())
91   Возвращает false
94 Ветка препроцессора — #ifdef IREE_DEBUG_OUTPUT_SHADERMAP
95   Объявляет — const FString ShaderMapOutputFilepath = FPaths::Combine(Outdir, FPaths::GetBaseFilename(HlslFilepath, true) + ".ireeshadermap");
98 Объявляет — TOptional<FArchiveSavePackageDataBuffer> ArchiveSavePackageData;
100 Объявляет — TArray/*64*/<uint8> ResultData;
101 Объявляет — FMemoryWriter/*64*/ Writer(ResultData, /*bIsPersitent =*/ true);
103 Если (TargetPlatform != nullptr)
105   Вызывает ArchiveSavePackageData.Emplace(TargetPlatform)
106   Вызывает Writer.SetSavePackageData(&ArchiveSavePackageData.GetValue())
109 Вызывает FIREEDriverRDGShaderParametersMetadata::StaticStruct()->SerializeBin(Writer, &IREEShaderParametersMetadata)
112 Вызывает KernelResource->SerializeShaderMap(Writer)
114 Ветка препроцессора — #ifdef IREE_DEBUG_OUTPUT_SHADERMAP
115   Вызывает FFileHelper::SaveArrayToFile(ResultData, *ShaderMapOutputFilepath)
118 Записывает в ExecutableData.Name значение FPaths::GetBaseFilename(HlslFilepath, true)
119 Записывает в ExecutableData.Data значение MoveTemp(ResultData)
121 Возвращает true
```

<a id="sym-277925"></a>

## UE::IREE::Compiler::RDG::Private::ReadVmfb

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREECompilerRDG.cpp, строка 124 · function

```
TArray64<uint8> UE::IREE::Compiler::RDG::Private::ReadVmfb(const FString & InVmfbPath)
```

AST · строки 124–147

```
126 Вызывает check(!InVmfbPath.IsEmpty())
128 Объявляет — TUniquePtr<FArchive> Reader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*InVmfbPath, 0));
129 Если (!Reader)
131   Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "IREECompilerRDG failed to open the vmfb data file '%ls'", *InVmfbPath)
132   Возвращает {}
134 Объявляет — int64 DataSize = Reader->TotalSize();
135 Если (DataSize < 1)
137   Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "IREECompilerRDG vmfb data file '%ls' is empty", *InVmfbPath)
138   Возвращает {}
141 Объявляет — TArray64<uint8> Result;
142 Вызывает Result.SetNumUninitialized(DataSize)
144 Вызывает Reader->Serialize(Result.GetData(), DataSize)
146 Возвращает Result
```

<a id="sym-277926"></a>

## UE::IREE::Compiler::RDG::FCompiler::FCompiler

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREECompilerRDG.cpp, строка 150 · function

```
UE::IREE::Compiler::RDG::FCompiler::FCompiler(const ITargetPlatform * InTargetPlatform,const FString & InImporterCommand,const FString & InImporterArguments,const FString & InCompilerCommand,const FString & InSharedLibExt,TConstArrayView<FBuildTarget> InBuildTargets,const FMD5Hash & InHash)
```

AST · строки 150–153

```
150 Инициализирует — : TargetPlatform(InTargetPlatform), ImporterCommand(InImporterCommand), ImporterArguments(InImporterArguments), CompilerCommand(InCompilerCommand), BuildTargets(InBuildTargets), Hash(InHash)
151 Пустое тело функции.
```

<a id="sym-277927"></a>

## UE::IREE::Compiler::RDG::FCompiler::Make

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREECompilerRDG.cpp, строка 155 · function

```
TUniquePtr<FCompiler> UE::IREE::Compiler::RDG::FCompiler::Make(const ITargetPlatform * TargetPlatform)
```

AST · строки 155–279

```
157 Вызывает SCOPED_NAMED_EVENT_TEXT("FCompiler::Make", FColor::Magenta)
159 Объявляет — using namespace Private;
161 Объявляет — const FString TargetPlatformName = TargetPlatform ? TargetPlatform->IniPlatformName() : UGameplayStatics::GetPlatformName();
163 Объявляет — FString PluginDir = FPaths::ConvertRelativePathToFull(*IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetBaseDir());
164 Объявляет — FString BuildConfigFileName = FString("IREERDG_") + UGameplayStatics::GetPlatformName() + "_To_" + TargetPlatformName + ".json";
165 Объявляет — TArray<FString> BuildConfigFilePaths = { FPaths::Combine(FPaths::ConvertRelativePathToFull(*FPaths::ProjectConfigDir()), BuildConfigFileName), FPaths::Combine(PluginDir, "Config", BuildConfigFileName), FPaths::Combine(FPaths::ConvertRelativePathToFull(*FPaths::EngineDir()), "Platforms", TargetPlatformName, "Plugins", UE_PLUGIN_NAME, "Config", BuildConfigFileName), FPaths::Combine(FPaths::ConvertRelativePathToFull(*FPaths::EngineDir()), "Platforms", TargetPlatformName, "Plugins", "Experimental", UE_PLUGIN_NAME, "Config", BuildConfigFileName) };
173 Объявляет — FString ImporterCommand;
174 Объявляет — FString ImporterArguments;
175 Объявляет — FString CompilerCommand;
176 Объявляет — FString SharedLibExt;
177 Объявляет — TArray<FBuildTarget> BuildTargets;
178 Объявляет — FMD5Hash Hash;
179 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
180 Перебор — for (FString BuildConfigFilePath : BuildConfigFilePaths)
182   Если (PlatformFile.FileExists(*BuildConfigFilePath))
184     Объявляет — FString BuildConfigFileString;
185     Если (FFileHelper::LoadFileToString(BuildConfigFileString, *BuildConfigFilePath))
187       Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(BuildConfigFileString);
188       Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject);
189       Объявляет — FBuildConfig BuildConfig;
190       Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid() && BuildConfig.FromJson(JsonObject))
192         Если (BuildConfig.BuildTargets.IsEmpty())
194           Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "IREECompilerRDG could not find targets in %ls", *BuildConfigFilePath)
195           Переходит к следующей итерации — continue;
198         Объявляет — FString TmpImporterCommand;
199         Цикл — for (int32 i = 0; i < BuildConfig.ImporterCommand.Num(); i++)
201           Если (IREEUtils::ResolveEnvironmentVariables(BuildConfig.ImporterCommand[i]))
203             Вызывает BuildConfig.ImporterCommand[i].ReplaceInline(*FString("${PLUGIN_DIR}"), *PluginDir)
204             Вызывает BuildConfig.ImporterCommand[i].ReplaceInline(*FString("${PROJECT_DIR}"), *FPaths::ProjectDir())
205             Если (PlatformFile.FileExists(*BuildConfig.ImporterCommand[i]))
207               Записывает в TmpImporterCommand значение BuildConfig.ImporterCommand[i]
208               Выходит из ближайшего цикла или switch — break;
211           Иначе
213             Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "IREECompilerRDG could not replace environment variables in %ls", *BuildConfig.ImporterCommand[i])
216         Если (TmpImporterCommand.IsEmpty())
218           Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "IREECompilerRDG could not find the importer executable in %ls", *BuildConfigFilePath)
219           Переходит к следующей итерации — continue;
222         Объявляет — FString TmpCompilerCommand;
223         Цикл — for (int32 i = 0; i < BuildConfig.CompilerCommand.Num(); i++)
225           Если (IREEUtils::ResolveEnvironmentVariables(BuildConfig.CompilerCommand[i]))
227             Вызывает BuildConfig.CompilerCommand[i].ReplaceInline(*FString("${PLUGIN_DIR}"), *PluginDir)
228             Вызывает BuildConfig.CompilerCommand[i].ReplaceInline(*FString("${PROJECT_DIR}"), *FPaths::ProjectDir())
229             Если (PlatformFile.FileExists(*BuildConfig.CompilerCommand[i]))
231               Записывает в TmpCompilerCommand значение BuildConfig.CompilerCommand[i]
232               Выходит из ближайшего цикла или switch — break;
235           Иначе
237             Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "IREECompilerRDG could not replace environment variables in %ls", *BuildConfig.CompilerCommand[i])
240         Если (TmpCompilerCommand.IsEmpty())
242           Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "IREECompilerRDG could not find the compiler executable in %ls", *BuildConfigFilePath)
243           Переходит к следующей итерации — continue;
246         Записывает в ImporterCommand значение TmpImporterCommand
247         Записывает в ImporterArguments значение BuildConfig.ImporterArguments
248         Записывает в CompilerCommand значение TmpCompilerCommand
249         Записывает в BuildTargets значение BuildConfig.BuildTargets
251         Объявляет — FMD5 HashBuilder{};
252         Объявляет — bool bHashSuccess = true;
253         Вызывает UE::IREEUtils::HashAppendString(HashBuilder, BuildConfigFileString)
254         Обновляет bHashSuccess операцией &= с UE::IREEUtils::HashAppendFileStat(HashBuilder, ImporterCommand)
255         Обновляет bHashSuccess операцией &= с UE::IREEUtils::HashAppendFileStat(HashBuilder, CompilerCommand)
256         Вызывает Hash.Set(HashBuilder)
257         Если (!bHashSuccess)
259           Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "UNNERuntimeIREERDG failed to create a valid compiler hash, while loading %ls", *BuildConfigFilePath)
261         Выходит из ближайшего цикла или switch — break;
263       Иначе
265         Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "IREECompilerRDG could not parse build config file %ls", *BuildConfigFilePath)
268     Иначе
270       Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "IREECompilerRDG could not read build config file %ls", *BuildConfigFilePath)
274 Если (CompilerCommand.IsEmpty() || BuildTargets.IsEmpty())
276   Возвращает TUniquePtr<FCompiler>()
278 Возвращает TUniquePtr<FCompiler>(new FCompiler(TargetPlatform, ImporterCommand, ImporterArguments, CompilerCommand, SharedLibExt, BuildTargets, Hash))
```

<a id="sym-277928"></a>

## UE::IREE::Compiler::RDG::FCompiler::ImportOnnx

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREECompilerRDG.cpp, строка 281 · function

```
bool UE::IREE::Compiler::RDG::FCompiler::ImportOnnx(TConstArrayView<uint8> InFileData,const FString & InModelName,const FString & InOutputDir,TArray64<uint8> & OutMlirData)
```

Возвращает результат IREEUtils::ImportOnnx с аргументами ImporterCommand, ImporterArguments, InFileData, InModelName, InOutputDir, OutMlirData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает IREEUtils::ImportOnnx(ImporterCommand, ImporterArguments, InFileData, InModelName, InOutputDir, OutMlirData)
```

<a id="sym-277929"></a>

## UE::IREE::Compiler::RDG::FCompiler::CompileMlir

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREECompilerRDG.cpp, строка 286 · function

```
bool UE::IREE::Compiler::RDG::FCompiler::CompileMlir(TConstArrayView<uint8> InFileData,const FString & InModelName,const FString & InOutputDir,TConstArrayView<EShaderPlatform> ShaderPlatforms,FIREECompilerRDGResult & OutCompilerResult)
```

AST с фрагментами · строки 286–404

```
288 Вызывает SCOPED_NAMED_EVENT_TEXT("FCompiler::CompileMlir", FColor::Magenta)
290 Объявляет — using namespace Private;
292 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
294 Объявляет — FString InputFilePath = FPaths::Combine(InOutputDir, InModelName) + ".mlir";
295 Если (!PlatformFile.FileExists(*InputFilePath))
297   Вызывает SCOPED_NAMED_EVENT_TEXT("InputFile", FColor::Magenta)
299   Вызывает FFileHelper::SaveArrayToFile(InFileData, *InputFilePath)
302 Объявляет — const FString PluginDir = FPaths::ConvertRelativePathToFull(*IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetBaseDir());
304 Объявляет — bool bResult = true;
305 Перебор — for (EShaderPlatform ShaderPlatform : ShaderPlatforms)
307   Объявляет — const FString ShaderPlatformName = LexToString(ShaderPlatform);
309   Объявляет — const FBuildTarget *Target = BuildTargets.FindByPredicate([ShaderPlatformName] (const FBuildTarget &Element) { return Element.ShaderPlatform == ShaderPlatformName; });
310   Если (!Target)
312     Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "IREECompilerRDG could not find build target for shader platform %ls", *ShaderPlatformName)
315     Переходит к следующей итерации — continue;
318   Объявляет — FString IntermediateDirPath = FPaths::Combine(InOutputDir, Target->ShaderPlatform);
319   Вызывает PlatformFile.CreateDirectoryTree(*IntermediateDirPath)
320   Объявляет — FString IntermediateFilePathNoExt = FPaths::Combine(IntermediateDirPath, InModelName);
321   Объявляет — FString VmfbFilePath = IntermediateFilePathNoExt + ".vmfb";
323   Объявляет — FString CompilerArguments = Target->CompilerArguments;
324   Если (!IREEUtils::ResolveEnvironmentVariables(CompilerArguments))
326     Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "IREECompilerRDG could not replace environment variables in %ls", *Target->CompilerArguments)
327     Записывает в bResult значение false
328     Переходит к следующей итерации — continue;
330   Вызывает CompilerArguments.ReplaceInline(*FString("${BINARIES_PATH}"), *(FString("\"") + IntermediateDirPath + "\""))
331   Вызывает CompilerArguments.ReplaceInline(*FString("${VMFB_PATH}"), *(FString("\"") + VmfbFilePath + "\""))
332   Вызывает CompilerArguments.ReplaceInline(*FString("${INPUT_PATH}"), *(FString("\"") + InputFilePath + "\""))
334   Вызывает IREEUtils::RunCommand(CompilerCommand, CompilerArguments, PluginDir, IntermediateFilePathNoExt + "_compile-log.txt")
336   Если (!PlatformFile.FileExists(*VmfbFilePath))
338     Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "IREECompilerRDG failed to compile the model \"%ls\" using the command:", *InputFilePath)
339     Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "\"%ls\" %ls", *CompilerCommand, *CompilerArguments)
340     Записывает в bResult значение false
341     Переходит к следующей итерации — continue;
344   Объявляет — TArray64<uint8> VmfbData = ReadVmfb(VmfbFilePath);
345   Если (VmfbData.IsEmpty())
348     Записывает в bResult значение false
349     Переходит к следующей итерации — continue;
352   Объявляет — TArray<FString> HlslFilenames;
353   Вызывает PlatformFile.FindFiles(HlslFilenames, *IntermediateDirPath, TEXT(".hlsl"))
354   Если (HlslFilenames.IsEmpty())
356     Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "No HLSL shader files generated!")
359   Объявляет — const FStaticFeatureLevel FeatureLevel = GetMaxSupportedFeatureLevel(ShaderPlatform);
360   Объявляет — ERHIFeatureLevel::Type FeatureLevelType = FeatureLevel.operator ERHIFeatureLevel::Type();
362   Если (FeatureLevelType != ERHIFeatureLevel::Type::SM6)
364     Объявляет — const FString FeatureLevelName = LexToString(FeatureLevelType);
365     Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "Shader platform %ls: Minimum RHI Feature level is SM6 (desired feature level %ls)!", *ShaderPlatformName, *FeatureLevelName)
367     Переходит к следующей итерации — continue;
370   Если (FDataDrivenShaderPlatformInfo::GetSupportsRealTypes(ShaderPlatform) == ERHIFeatureSupport::Unsupported)
372     Вызывает UE_LOGF(LogIREEDriverRDG, Warning, "Shader platform %ls does not support 16-bit types!", *ShaderPlatformName)
374     Переходит к следующей итерации — continue;
377   Объявляет — TArray<FIREECompilerRDGExecutableData> Executables;
378   Перебор — for (const FString& HlslFilename : HlslFilenames)
380     Объявляет — FIREECompilerRDGExecutableData& ExecutableData = Executables.Emplace_GetRef();
381     Если (!CompileAndSerializeShaderFromHLSLSource(HlslFilename, ShaderPlatform, TargetPlatform, IntermediateDirPath, true, ExecutableData))
383       Записывает в bResult значение false
387   Объявляет — FIREECompilerRDGBuildTargetResult Result;
388   Записывает в Result.ShaderPlatform значение Target->ShaderPlatform
389   Записывает в Result.Executables значение MoveTemp(Executables)
390   Записывает в Result.DataSize значение VmfbData.Num()
391   Записывает в Result.VmfbData значение MoveTemp(VmfbData)
393   Вызывает OutCompilerResult.BuildTargetResults.Add(MoveTemp(Result))
396 Обновляет bResult операцией &= с !OutCompilerResult.BuildTargetResults.IsEmpty()
398 Если (!bResult)
400   Вызывает OutCompilerResult.BuildTargetResults.Empty()
403 Возвращает bResult
```

<a id="sym-277930"></a>

## UE::IREE::Compiler::RDG::FCompiler::CompileMlir::__anon706c2f610102

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREECompilerRDG.cpp, строка 309 · function

```
UE::IREE::Compiler::RDG::FCompiler::CompileMlir::__anon706c2f610102(const FBuildTarget &Element)
```

Лямбда AST · строки 309–309

```
309 Захват лямбды — [ShaderPlatformName]
309 Возвращает Element.ShaderPlatform == ShaderPlatformName
```

<a id="sym-277931"></a>

## UE::IREE::HAL::RDG::Private::FBuffer::BufferWrap

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 19 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FBuffer::BufferWrap(iree_allocator_t HostAllocator,iree_hal_allocator_t * DeviceAllocator,iree_hal_memory_type_t MemoryType,iree_hal_memory_access_t AllowedAccess,iree_hal_buffer_usage_t AllowedUsage,iree_device_size_t AllocationSize,iree_device_size_t ByteOffset,iree_device_size_t ByteLength,const TRefCountPtr<FRDGPooledBuffer> & PooledBuffer,iree_hal_buffer_release_callback_t UserReleaseCallback,iree_hal_buffer_t ** OutBuffer)
```

AST · строки 19–44

```
21 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
22   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls PooledBuffer Size %d", StringCast<TCHAR>(__FUNCTION__).Get(), PooledBuffer->Desc.GetSize())
24 Вызывает check(DeviceAllocator)
25 Вызывает check(PooledBuffer.IsValid())
26 Вызывает check(OutBuffer)
28 Объявляет — FBuffer* Buffer = nullptr;
29 Вызывает IREE_RETURN_IF_ERROR(iree_allocator_malloc(HostAllocator, sizeof(*Buffer), (void**)&Buffer))
30 Вызывает iree_hal_buffer_initialize(iree_hal_buffer_placement_undefined(), &Buffer->Base, AllocationSize, ByteOffset, ByteLength, MemoryType, AllowedAccess, AllowedUsage, &FBuffer::VTable, &Buffer->Base)
31 Записывает в Buffer->HostAllocator значение HostAllocator
32 Записывает в Buffer->PooledBuffer значение PooledBuffer
33 Записывает в Buffer->UserReleaseCallback значение UserReleaseCallback
35 Вызывает check(Buffer->Invariant())
37 Записывает в *OutBuffer значение (iree_hal_buffer_t*)Buffer
39 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
40   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "--> Created iree_hal_buffer_t 0x%x", (uint64)*OutBuffer)
43 Возвращает iree_ok_status()
```

<a id="sym-277932"></a>

## UE::IREE::HAL::RDG::Private::FBuffer::BufferWrap

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 46 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FBuffer::BufferWrap(iree_allocator_t HostAllocator,iree_hal_allocator_t * DeviceAllocator,iree_hal_memory_type_t MemoryType,iree_hal_memory_access_t AllowedAccess,iree_hal_buffer_usage_t AllowedUsage,iree_device_size_t AllocationSize,iree_device_size_t ByteOffset,iree_device_size_t ByteLength,FRDGBuilder * GraphBuilder,FRDGBufferRef RDGBuffer,iree_hal_buffer_release_callback_t UserReleaseCallback,iree_hal_buffer_t ** OutBuffer)
```

AST · строки 46–73

```
48 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
49   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls RDGBuffer Size %d", StringCast<TCHAR>(__FUNCTION__).Get(), RDGBuffer->Desc.GetSize())
51 Вызывает check(DeviceAllocator)
52 Вызывает check(GraphBuilder)
53 Вызывает check(RDGBuffer != FRDGBufferRef{})
54 Вызывает check(OutBuffer)
56 Объявляет — FBuffer* Buffer = nullptr;
57 Вызывает IREE_RETURN_IF_ERROR(iree_allocator_malloc(HostAllocator, sizeof(*Buffer), (void**)&Buffer))
58 Вызывает iree_hal_buffer_initialize(iree_hal_buffer_placement_undefined(), &Buffer->Base, AllocationSize, ByteOffset, ByteLength, MemoryType, AllowedAccess, AllowedUsage, &FBuffer::VTable, &Buffer->Base)
59 Записывает в Buffer->HostAllocator значение HostAllocator
60 Записывает в Buffer->GraphBuilder значение GraphBuilder
61 Записывает в Buffer->RDGBuffer значение RDGBuffer
62 Записывает в Buffer->UserReleaseCallback значение UserReleaseCallback
64 Вызывает check(Buffer->Invariant())
66 Записывает в *OutBuffer значение (iree_hal_buffer_t*)Buffer
68 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
69   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "--> Created iree_hal_buffer_t 0x%x", (uint64)*OutBuffer)
72 Возвращает iree_ok_status()
```

<a id="sym-277933"></a>

## UE::IREE::HAL::RDG::Private::FBuffer::IsTransient

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 75 · function

```
bool UE::IREE::HAL::RDG::Private::FBuffer::IsTransient(iree_hal_buffer_t * BaseBuffer)
```

AST · строки 75–78

```
77 Возвращает Cast(BaseBuffer)->RDGBuffer != FRDGBufferRef{}
```

<a id="sym-277934"></a>

## UE::IREE::HAL::RDG::Private::FBuffer::GetPooledBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 80 · function

```
FRDGPooledBuffer * UE::IREE::HAL::RDG::Private::FBuffer::GetPooledBuffer(iree_hal_buffer_t * BaseBuffer)
```

AST · строки 80–90

```
82 Если (!BaseBuffer)
84   Возвращает nullptr
87 Объявляет — iree_hal_buffer_t* AllocatedBuffer = iree_hal_buffer_allocated_buffer(BaseBuffer);
89 Возвращает Cast(AllocatedBuffer)->PooledBuffer.GetReference()
```

<a id="sym-277935"></a>

## UE::IREE::HAL::RDG::Private::FBuffer::GetRDGBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 92 · function

```
FRDGBufferRef UE::IREE::HAL::RDG::Private::FBuffer::GetRDGBuffer(iree_hal_buffer_t * BaseBuffer,FRDGBuilder * GraphBuilder)
```

AST · строки 92–111

```
94 Вызывает check(GraphBuilder)
96 Если (!BaseBuffer)
98   Возвращает FRDGBufferRef{}
101 Объявляет — iree_hal_buffer_t* AllocatedBuffer = iree_hal_buffer_allocated_buffer(BaseBuffer);
103 Объявляет — FBuffer* Buffer = Cast(AllocatedBuffer);
104 Если (Buffer->RDGBuffer)
106   Вызывает check(Buffer->GraphBuilder == GraphBuilder)
107   Возвращает Buffer->RDGBuffer
110 Возвращает GraphBuilder->RegisterExternalBuffer(Buffer->PooledBuffer)
```

<a id="sym-277936"></a>

## UE::IREE::HAL::RDG::Private::FBuffer::Cast

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 114 · function

```
FBuffer * UE::IREE::HAL::RDG::Private::FBuffer::Cast(const iree_hal_buffer_t * BaseBuffer)
```

AST · строки 114–122

```
116 Вызывает checkf(iree_hal_resource_is(BaseBuffer, &FBuffer::VTable), TEXT("FBuffer: type does not match"))
118 Объявляет — FBuffer* Buffer = (FBuffer*)BaseBuffer;
119 Вызывает check(Buffer->Invariant())
121 Возвращает Buffer
```

<a id="sym-277937"></a>

## UE::IREE::HAL::RDG::Private::FBuffer::Recycle

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 124 · function

```
void UE::IREE::HAL::RDG::Private::FBuffer::Recycle(iree_hal_buffer_t * BaseBuffer)
```

AST · строки 124–130

```
126 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
127   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls Buffer 0x%x %ls Size %d", StringCast<TCHAR>(__FUNCTION__).Get(), BaseBuffer, (IsTransient(BaseBuffer) ? TEXT("RDGBuffer") : TEXT("PooledBuffer")), BaseBuffer->allocation_size)
129 Вызывает iree_hal_buffer_recycle(BaseBuffer)
```

<a id="sym-277938"></a>

## UE::IREE::HAL::RDG::Private::FBuffer::Destroy

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 132 · function

```
void UE::IREE::HAL::RDG::Private::FBuffer::Destroy(iree_hal_buffer_t * BaseBuffer)
```

AST · строки 132–155

```
134 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
135   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls Buffer 0x%x %ls Size %d", StringCast<TCHAR>(__FUNCTION__).Get(), BaseBuffer, (IsTransient(BaseBuffer) ? TEXT("RDGBuffer") : TEXT("PooledBuffer")), BaseBuffer->allocation_size)
137 Объявляет — FBuffer* Buffer = Cast(BaseBuffer);
139 Если (Buffer->UserReleaseCallback.fn)
141   Вызывает Buffer->UserReleaseCallback.fn(Buffer->UserReleaseCallback.user_data, &Buffer->Base)
144 Если (IsTransient(BaseBuffer))
146   Записывает в Buffer->RDGBuffer значение FRDGBufferRef{}
147   Записывает в Buffer->GraphBuilder значение nullptr
149 Иначе
151   Вызывает Buffer->PooledBuffer->Release()
154 Вызывает iree_allocator_free(Buffer->HostAllocator, Buffer)
```

<a id="sym-277939"></a>

## UE::IREE::HAL::RDG::Private::FBuffer::MapRange

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 157 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FBuffer::MapRange(iree_hal_buffer_t * BaseBuffer,iree_hal_mapping_mode_t MappingMode,iree_hal_memory_access_t MemoryAccess,iree_device_size_t LocalByteOffset,iree_device_size_t LocalByteLength,iree_hal_buffer_mapping_t * Mapping)
```

AST · строки 157–163

```
159 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
160   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls Buffer 0x%x mm %d ma %d offset %d length %d", StringCast<TCHAR>(__FUNCTION__).Get(), BaseBuffer, (int32)MappingMode, (int32)MemoryAccess, (int32)LocalByteOffset, (int32)LocalByteLength)
162 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, "Memory mapping functionality not available since required GPU-CPU synchronisation not supported by NNERuntimeIREERdg")
```

<a id="sym-277940"></a>

## UE::IREE::HAL::RDG::Private::FBuffer::UnmapRange

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 165 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FBuffer::UnmapRange(iree_hal_buffer_t * BaseBuffer,iree_device_size_t LocalByteOffset,iree_device_size_t LocalByteLength,iree_hal_buffer_mapping_t * Mapping)
```

AST · строки 165–171

```
167 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
168   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls Buffer 0x%x", StringCast<TCHAR>(__FUNCTION__).Get(), BaseBuffer)
170 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, "Memory mapping functionality not available since required GPU-CPU synchronisation not supported by NNERuntimeIREERdg")
```

<a id="sym-277941"></a>

## UE::IREE::HAL::RDG::Private::FBuffer::InvalidateRange

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 173 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FBuffer::InvalidateRange(iree_hal_buffer_t * BaseBuffer,iree_device_size_t LocalByteOffset,iree_device_size_t LocalByteLength)
```

AST · строки 173–179

```
175 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
176   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
178 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, "Memory mapping functionality not available since required GPU-CPU synchronisation not supported by NNERuntimeIREERdg")
```

<a id="sym-277942"></a>

## UE::IREE::HAL::RDG::Private::FBuffer::FlushRange

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 181 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FBuffer::FlushRange(iree_hal_buffer_t * BaseBuffer,iree_device_size_t LocalByteOffset,iree_device_size_t LocalByteLength)
```

AST · строки 181–187

```
183 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
184   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
186 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, "Memory mapping functionality not available since required GPU-CPU synchronisation not supported by NNERuntimeIREERdg")
```

<a id="sym-277943"></a>

## UE::IREE::HAL::RDG::Private::FBuffer::Invariant

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 189 · function

```
bool UE::IREE::HAL::RDG::Private::FBuffer::Invariant()
```

AST · строки 189–194

```
191 Объявляет — bool bExclusive = PooledBuffer.IsValid() == (GraphBuilder == nullptr);
192 Объявляет — bool bConsistent = (GraphBuilder == nullptr) == (RDGBuffer == nullptr);
193 Возвращает bExclusive && bConsistent
```

<a id="sym-277944"></a>

## UE::IREE::HAL::RDG::BufferWrap

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 221 · function

```
iree_status_t UE::IREE::HAL::RDG::BufferWrap(iree_allocator_t HostAllocator,iree_hal_allocator_t * DeviceAllocator,iree_hal_memory_type_t MemoryType,iree_hal_memory_access_t AllowedAccess,iree_hal_buffer_usage_t AllowedUsage,iree_device_size_t AllocationSize,iree_device_size_t ByteOffset,iree_device_size_t ByteLength,const TRefCountPtr<FRDGPooledBuffer> & PooledBuffer,iree_hal_buffer_release_callback_t UserReleaseCallback,iree_hal_buffer_t ** OutBuffer)
```

Возвращает результат Private::FBuffer::BufferWrap с аргументами HostAllocator, DeviceAllocator, MemoryType, AllowedAccess, AllowedUsage, AllocationSize, ByteOffset, ByteLength, PooledBuffer, UserReleaseCallback, OutBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает Private::FBuffer::BufferWrap(HostAllocator, DeviceAllocator, MemoryType, AllowedAccess, AllowedUsage, AllocationSize, ByteOffset, ByteLength, PooledBuffer, UserReleaseCallback, OutBuffer)
```

<a id="sym-277945"></a>

## UE::IREE::HAL::RDG::BufferWrapRDG

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 226 · function

```
iree_status_t UE::IREE::HAL::RDG::BufferWrapRDG(iree_allocator_t HostAllocator,iree_hal_allocator_t * DeviceAllocator,iree_hal_memory_type_t MemoryType,iree_hal_memory_access_t AllowedAccess,iree_hal_buffer_usage_t AllowedUsage,iree_device_size_t AllocationSize,iree_device_size_t ByteOffset,iree_device_size_t ByteLength,FRDGBuilder * GraphBuilder,FRDGBufferRef RDGBuffer,iree_hal_buffer_release_callback_t UserReleaseCallback,iree_hal_buffer_t ** OutBuffer)
```

Возвращает результат Private::FBuffer::BufferWrap с аргументами HostAllocator, DeviceAllocator, MemoryType, AllowedAccess, AllowedUsage, AllocationSize, ByteOffset, ByteLength, GraphBuilder, RDGBuffer, UserReleaseCallback, OutBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает Private::FBuffer::BufferWrap(HostAllocator, DeviceAllocator, MemoryType, AllowedAccess, AllowedUsage, AllocationSize, ByteOffset, ByteLength, GraphBuilder, RDGBuffer, UserReleaseCallback, OutBuffer)
```

<a id="sym-277946"></a>

## UE::IREE::HAL::RDG::BufferIsTransient

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 231 · function

```
bool UE::IREE::HAL::RDG::BufferIsTransient(iree_hal_buffer_t * Buffer)
```

Возвращает результат Private::FBuffer::IsTransient с аргументами Buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает Private::FBuffer::IsTransient(Buffer)
```

<a id="sym-277947"></a>

## UE::IREE::HAL::RDG::BufferPooledBufferHandle

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 236 · function

```
FRDGPooledBuffer * UE::IREE::HAL::RDG::BufferPooledBufferHandle(iree_hal_buffer_t * Buffer)
```

Возвращает результат Private::FBuffer::GetPooledBuffer с аргументами Buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает Private::FBuffer::GetPooledBuffer(Buffer)
```

<a id="sym-277948"></a>

## UE::IREE::HAL::RDG::BufferRDGBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.cpp, строка 241 · function

```
FRDGBufferRef UE::IREE::HAL::RDG::BufferRDGBuffer(iree_hal_buffer_t * Buffer,FRDGBuilder * GraphBuilder)
```

Возвращает результат Private::FBuffer::GetRDGBuffer с аргументами Buffer, GraphBuilder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает Private::FBuffer::GetRDGBuffer(Buffer, GraphBuilder)
```

<a id="sym-277949"></a>

## UE::IREE::HAL::RDG::BufferWrap

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.h, строка 15 · prototype

```
iree_status_t UE::IREE::HAL::RDG::BufferWrap(iree_allocator_t HostAllocator,iree_hal_allocator_t * DeviceAllocator,iree_hal_memory_type_t MemoryType,iree_hal_memory_access_t AllowedAccess,iree_hal_buffer_usage_t AllowedUsage,iree_device_size_t AllocationSize,iree_device_size_t ByteOffset,iree_device_size_t ByteLength,const TRefCountPtr<FRDGPooledBuffer> & PooledBuffer,iree_hal_buffer_release_callback_t UserReleaseCallback,iree_hal_buffer_t ** OutBuffer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277944)

<a id="sym-277950"></a>

## UE::IREE::HAL::RDG::BufferIsTransient

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.h, строка 16 · prototype

```
bool UE::IREE::HAL::RDG::BufferIsTransient(iree_hal_buffer_t * Buffer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277946)

<a id="sym-277951"></a>

## UE::IREE::HAL::RDG::BufferPooledBufferHandle

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuffer.h, строка 17 · prototype

```
FRDGPooledBuffer * UE::IREE::HAL::RDG::BufferPooledBufferHandle(iree_hal_buffer_t * Buffer)
```

[Разбор связанной реализации](symbols-0278.md#sym-277947)

<a id="sym-277952"></a>

## UE::IREE::HAL::RDG::BuiltinExecutables::Private::ExpandToWord

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutables.cpp, строка 23 · prototype

```
uint32 UE::IREE::HAL::RDG::BuiltinExecutables::Private::ExpandToWord(T Pattern)
```

Реализация для этой записи пока не установлена.

<a id="sym-277953"></a>

## UE::IREE::HAL::RDG::BuiltinExecutables::Private::ExpandToWord

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutables.cpp, строка 26 · function

```
uint32 UE::IREE::HAL::RDG::BuiltinExecutables::Private::ExpandToWord(uint8 Pattern)
```

AST · строки 26–29

```
28 Возвращает Pattern * 0x01010101
```

<a id="sym-277954"></a>

## UE::IREE::HAL::RDG::BuiltinExecutables::Private::ExpandToWord

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutables.cpp, строка 32 · function

```
uint32 UE::IREE::HAL::RDG::BuiltinExecutables::Private::ExpandToWord(uint16 Pattern)
```

AST · строки 32–35

```
34 Возвращает Pattern * 0x00010001
```

<a id="sym-277955"></a>

## UE::IREE::HAL::RDG::BuiltinExecutables::Private::ExpandPatternToWord

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutables.cpp, строка 37 · function

```
uint32 UE::IREE::HAL::RDG::BuiltinExecutables::Private::ExpandPatternToWord(uint32 Pattern,uint32 PatternLength)
```

AST · строки 37–41

```
39 Возвращает PatternLength == 1 ? ExpandToWord<uint8>(static_cast<uint8>(Pattern)): PatternLength == 2 ? ExpandToWord<uint16>(static_cast<uint16>(Pattern)) : Pattern
```

<a id="sym-277956"></a>

## UE::IREE::HAL::RDG::BuiltinExecutables::FillBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutables.cpp, строка 45 · function

```
iree_status_t UE::IREE::HAL::RDG::BuiltinExecutables::FillBuffer(uint8 * Buffer,uint32 BufferLength,uint32 Pattern,uint32 PatternLength,uint32 FillOffset,uint32 FillLength)
```

AST · строки 45–63

```
47 Вызывает check(Buffer)
48 Вызывает check(BufferLength >= FillOffset + FillLength)
49 Вызывает check(FillOffset % 4 == 0)
50 Вызывает check(FillLength % 4 == 0)
52 Объявляет — const uint32 ExpandedPattern = Private::ExpandPatternToWord(Pattern, PatternLength);
53 Объявляет — const uint32 ExpandedLength = 4;
55 Объявляет — const uint32 NumRepetitions = FillLength / ExpandedLength;
57 Цикл — for (uint32 i = 0; i < NumRepetitions; i++)
59   Вызывает FPlatformMemory::Memcpy(Buffer + FillOffset + i * ExpandedLength, &ExpandedPattern, ExpandedLength)
62 Возвращает iree_ok_status()
```

<a id="sym-277957"></a>

## UE::IREE::HAL::RDG::BuiltinExecutables::AddFillBufferPass

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutables.cpp, строка 65 · function

```
iree_status_t UE::IREE::HAL::RDG::BuiltinExecutables::AddFillBufferPass(FRDGBuilder & GraphBuilder,FRDGBufferRef RDGBuffer,uint32 Pattern,uint32 PatternLength,uint32 FillOffset,uint32 FillLength)
```

AST · строки 65–118

```
67 Вызывает SCOPED_NAMED_EVENT_TEXT("BuiltinExecutables::AddFillBufferPass", FColor::Magenta)
69 Объявляет — using namespace UE::NNERuntimeIREEShader::Internal;
71 Если (FillLength == 0)
73   Возвращает iree_ok_status()
76 Вызывает check(RDGBuffer != FRDGBufferRef{})
77 Вызывает check(RDGBuffer->Desc.GetSize() >= FillOffset + FillLength)
78 Вызывает check(FillOffset % 4 == 0)
79 Вызывает check(FillLength % 4 == 0)
81 Объявляет — const uint32 ExpandedPattern = Private::ExpandPatternToWord(Pattern, PatternLength);
82 Объявляет — const uint32 ExpandedLength = 4;
84 Объявляет — const uint32 NumThreads = FillLength / 4;
85 Объявляет — const uint64 NumThreadsPerDispatch = GRHIMaxDispatchThreadGroupsPerDimension.X * FFillBufferConstants::THREAD_GROUP_SIZE;
86 Объявляет — const uint32 NumDispatches = (uint32)FMath::DivideAndRoundUp((uint64)NumThreads, NumThreadsPerDispatch);
88 Цикл — for (uint32 i = 0; i < NumDispatches; i++)
90   Объявляет — const uint32 DispatchNumThreads = (uint32)FMath::Min((uint64)NumThreads - i * NumThreadsPerDispatch, NumThreadsPerDispatch);
91   Вызывает check(DispatchNumThreads > 0)
93   Объявляет — FFillBufferCS::FParameters* ShaderParameters = GraphBuilder.AllocParameters<FFillBufferCS::FParameters>();
94   Записывает в ShaderParameters->TargetBuffer значение GraphBuilder.CreateUAV(RDGBuffer)
95   Записывает в ShaderParameters->Fill.X значение ExpandedPattern
96   Записывает в ShaderParameters->Fill.Y значение ExpandedLength
97   Записывает в ShaderParameters->Fill.Z значение FillOffset + i * 4 * NumThreadsPerDispatch
98   Записывает в ShaderParameters->Fill.W значение 4 * DispatchNumThreads
100   Объявляет — const int32 ThreadGroupCountX = FMath::DivideAndRoundUp(DispatchNumThreads, FFillBufferConstants::THREAD_GROUP_SIZE);
101   Объявляет — const FIntVector GroupCount = FIntVector(ThreadGroupCountX, 1, 1);
103   Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
104   Объявляет — TShaderMapRef<FFillBufferCS> Shader(GlobalShaderMap);
106   Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FDirectCommandBufferFillBuffer, "DirectCommandBuffer.AddFillBufferPass %d with %d Threads", i, ThreadGroupCountX * FFillBufferConstants::THREAD_GROUP_SIZE)
108   Вызывает FComputeShaderUtils::AddPass( GraphBuilder, RDG_EVENT_NAME("DirectCommandBuffer.AddFillBufferPass"), ERDGPassFlags::Compute | ERDGPassFlags::NeverCull, Shader, ShaderParameters, GroupCount)
117 Возвращает iree_ok_status()
```

<a id="sym-277958"></a>

## UE::IREE::HAL::RDG::BuiltinExecutables::FillBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutables.h, строка 17 · prototype

```
iree_status_t UE::IREE::HAL::RDG::BuiltinExecutables::FillBuffer(uint8 * Buffer,uint32 BufferLength,uint32 Pattern,uint32 PatternLength,uint32 FillOffset,uint32 FillLength)
```

[Разбор связанной реализации](symbols-0278.md#sym-277956)

<a id="sym-277959"></a>

## UE::IREE::HAL::RDG::BuiltinExecutables::AddFillBufferPass

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutables.h, строка 19 · prototype

```
iree_status_t UE::IREE::HAL::RDG::BuiltinExecutables::AddFillBufferPass(FRDGBuilder & GraphBuilder,FRDGBufferRef RDGBuffer,uint32 Pattern,uint32 PatternLength,uint32 FillOffset,uint32 FillLength)
```

[Разбор связанной реализации](symbols-0278.md#sym-277957)

<a id="sym-277960"></a>

## UE::IREE::HAL::RDG::RDG_BUFFER_ACCESS

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutablesTest.cpp, строка 20 · function

```
FFillBufferTestUploadParameters, UE::IREE::HAL::RDG::RDG_BUFFER_ACCESS(TargetBuffer,ERHIAccess::CopySrc)
```

Границы Ctags · строки 20–38

```
30 Вызывает SCOPED_NAMED_EVENT_TEXT("IREEDriverRDG.FillBufferTest.CopyBufferFromCPUToGPU", FColor::Magenta)
32 Объявляет — ElementType* Dst = static_cast<ElementType*>(RHICmdList.LockBuffer(DstBuffer, 0, Count * sizeof(ElementType), RLM_WriteOnly));
33 Объявляет — const ElementType* Src = SrcArray.GetData();
35 Вызывает FPlatformMemory::Memcpy(Dst, Src, Count * sizeof(ElementType))
37 Вызывает RHICmdList.UnlockBuffer(DstBuffer)
```

<a id="sym-277961"></a>

## UE::IREE::HAL::RDG::CopyBufferFromGPUToCPU

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutablesTest.cpp, строка 41 · function

```
void UE::IREE::HAL::RDG::CopyBufferFromGPUToCPU(FRHICommandListImmediate & RHICmdList,FRHIBuffer * SrcBuffer,int32 Count,TArray<ElementType> & DstArray)
```

AST · строки 41–56

```
43 Объявляет — const int32 NumBytes = Count * sizeof(ElementType);
45 Объявляет — FRHIGPUBufferReadback Readback(TEXT("IREEDriverRDG.FillBufferTest.CopyBufferFromGPUToCPU"));
46 Вызывает Readback.EnqueueCopy(RHICmdList, SrcBuffer, NumBytes)
48 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
50 Объявляет — const ElementType* Src = static_cast<ElementType*>(Readback.Lock(NumBytes));
51 Объявляет — ElementType* Dst = DstArray.GetData();
53 Вызывает FPlatformMemory::Memcpy(Dst, Src, NumBytes)
55 Вызывает Readback.Unlock()
```

<a id="sym-277962"></a>

## UE::IREE::HAL::RDG::FFillBufferMainTest::RunTest

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutablesTest.cpp, строка 59 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFillBufferMainTest,"IREEDriverRDG.FillBuffer.MainTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags_FeatureMask|EAutomationTestFlags::EngineFilter)bool UE::IREE::HAL::RDG::FFillBufferMainTest::RunTest(const FString & Parameter)
```

AST · строки 59–143

```
61 Объявляет — auto Run = [this] (uint32 BufferSize, uint8 InitialValue, uint32 Pattern, uint32 PatternLength, uint32 FillOffset, uint32 FillLength) { check(BufferSize % 4 == 0); TArray<uint8> ResultCPU; ResultCPU.Init(InitialValue, BufferSize); BuiltinExecutables::FillBuffer(ResultCPU.GetData(), BufferSize, Pattern, PatternLength, FillOffset, FillLength); TArray<uint8> ResultRDG; ResultRDG.Init(InitialValue, BufferSize); FEvent* Signal = FGenericPlatformProcess::GetSynchEventFromPool(true); ENQUEUE_RENDER_COMMAND(NNETransferFunctionTest) ([Signal, &ResultRDG, BufferSize, Pattern, PatternLength, FillOffset, FillLength](FRHICommandListImmediate& RHICmdList) mutable { ERHIPipeline Pipeline = RHICmdList.GetPipeline(); if (Pipeline == ERHIPipeline::None) { RHICmdList.SwitchPipeline(ERHIPipeline::Graphics); } FRDGBuilder GraphBuilder(RHICmdList); FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateByteAddressDesc(BufferSize); FRDGBufferRef RDGBuffer = GraphBuilder.CreateBuffer(BufferDesc, TEXT("IREE::UnitTest::RDGBuffer")); { FFillBufferTestUploadParameters* Parameters = GraphBuilder.AllocParameters<FFillBufferTestUploadParameters>(); Parameters->TargetBuffer = RDGBuffer; GraphBuilder.AddPass(RDG_EVENT_NAME("NNEDenoiser.TransferFunctionTest.UploadInput"), Parameters, ERDGPassFlags::Readback, [&ResultRDG, BufferSize, Parameters](FRHICommandListImmediate& RHICmdList) { SCOPED_NAMED_EVENT_TEXT("FTransferFunctionTest::UploadInput", FColor::Magenta); CopyBufferFromCPUToGPU(RHICmdList, ResultRDG, BufferSize, Parameters->TargetBuffer->GetRHI()); }); } BuiltinExecutables::AddFillBufferPass(GraphBuilder, RDGBuffer, Pattern, PatternLength, FillOffset, FillLength); { FFillBufferTestDownloadParameters* Parameters = GraphBuilder.AllocParameters<FFillBufferTestDownloadParameters>(); Parameters->TargetBuffer = RDGBuffer; GraphBuilder.AddPass(RDG_EVENT_NAME("IREE::UnitTest.FillBuffer.Download"), Parameters, ERDGPassFlags::Readback, [&ResultRDG, BufferSize, Parameters](FRHICommandListImmediate& RHICmdList) { CopyBufferFromGPUToCPU(RHICmdList, Parameters->TargetBuffer->GetRHI(), BufferSize, ResultRDG); }); } GraphBuilder.Execute(); RHICmdList.SubmitAndBlockUntilGPUIdle(); Signal->Trigger(); }); Signal->Wait(); for (uint32 i = 0; i < BufferSize; i++) { UTEST_EQUAL(TEXT("Result"), ResultCPU[i], ResultRDG[i]); } return true; };
131 Объявляет — bool bResult = Run(64, 1, 0, 4, 0, 4);
132 Обновляет bResult операцией &= с Run(64, 1, 0, 4, 4, 8)
133 Обновляет bResult операцией &= с Run(64, 1, 0, 4, 60, 4)
135 Обновляет bResult операцией &= с Run(64, 0, 0x12345678, 4, 0, 4)
136 Обновляет bResult операцией &= с Run(64, 0, 0x12345678, 4, 4, 4)
137 Обновляет bResult операцией &= с Run(64, 0, 0x12345678, 4, 60, 4)
139 Обновляет bResult операцией &= с Run(64, 1, 0, 1, 60, 4)
140 Обновляет bResult операцией &= с Run(64, 1, 0, 2, 60, 4)
142 Возвращает bResult
```

<a id="sym-277963"></a>

## UE::IREE::HAL::RDG::FFillBufferMainTest::RunTest::__anon5f63a99e0102

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutablesTest.cpp, строка 62 · function

```
UE::IREE::HAL::RDG::FFillBufferMainTest::RunTest::__anon5f63a99e0102(uint32 BufferSize, uint8 InitialValue, uint32 Pattern, uint32 PatternLength, uint32 FillOffset, uint32 FillLength)
```

Лямбда AST · строки 62–129

```
61 Захват лямбды — [this]
63 Вызывает check(BufferSize % 4 == 0)
65 Объявляет — TArray<uint8> ResultCPU;
66 Вызывает ResultCPU.Init(InitialValue, BufferSize)
68 Вызывает BuiltinExecutables::FillBuffer(ResultCPU.GetData(), BufferSize, Pattern, PatternLength, FillOffset, FillLength)
70 Объявляет — TArray<uint8> ResultRDG;
71 Вызывает ResultRDG.Init(InitialValue, BufferSize)
73 Объявляет — FEvent* Signal = FGenericPlatformProcess::GetSynchEventFromPool(true);
75 Вызывает ENQUEUE_RENDER_COMMAND(NNETransferFunctionTest) ([Signal, &ResultRDG, BufferSize, Pattern, PatternLength, FillOffset, FillLength](FRHICommandListImmediate& RHICmdList) mutable { ERHIPipeline Pipeline = RHICmdList.GetPipeline(); if (Pipeline == ERHIPipeline::None) { RHICmdList.SwitchPipeline(ERHIPipeline::Graphics); } FRDGBuilder GraphBuilder(RHICmdList); FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateByteAddressDesc(BufferSize); FRDGBufferRef RDGBuffer = GraphBuilder.CreateBuffer(BufferDesc, TEXT("IREE::UnitTest::RDGBuffer")); { FFillBufferTestUploadParameters* Parameters = GraphBuilder.AllocParameters<FFillBufferTestUploadParameters>(); Parameters->TargetBuffer = RDGBuffer; GraphBuilder.AddPass(RDG_EVENT_NAME("NNEDenoiser.TransferFunctionTest.UploadInput"), Parameters, ERDGPassFlags::Readback, [&ResultRDG, BufferSize, Parameters](FRHICommandListImmediate& RHICmdList) { SCOPED_NAMED_EVENT_TEXT("FTransferFunctionTest::UploadInput", FColor::Magenta); CopyBufferFromCPUToGPU(RHICmdList, ResultRDG, BufferSize, Parameters->TargetBuffer->GetRHI()); }); } BuiltinExecutables::AddFillBufferPass(GraphBuilder, RDGBuffer, Pattern, PatternLength, FillOffset, FillLength); { FFillBufferTestDownloadParameters* Parameters = GraphBuilder.AllocParameters<FFillBufferTestDownloadParameters>(); Parameters->TargetBuffer = RDGBuffer; GraphBuilder.AddPass(RDG_EVENT_NAME("IREE::UnitTest.FillBuffer.Download"), Parameters, ERDGPassFlags::Readback, [&ResultRDG, BufferSize, Parameters](FRHICommandListImmediate& RHICmdList) { CopyBufferFromGPUToCPU(RHICmdList, Parameters->TargetBuffer->GetRHI(), BufferSize, ResultRDG); }); } GraphBuilder.Execute(); RHICmdList.SubmitAndBlockUntilGPUIdle(); Signal->Trigger(); })
121 Вызывает Signal->Wait()
123 Цикл — for (uint32 i = 0; i < BufferSize; i++)
125   Вызывает UTEST_EQUAL(TEXT("Result"), ResultCPU[i], ResultRDG[i])
128 Возвращает true
```

<a id="sym-277964"></a>

## UE::IREE::HAL::RDG::FFillBufferMainTest::RunTest::__anon5f63a99e0102::__anon5f63a99e0202

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutablesTest.cpp, строка 76 · function

```
UE::IREE::HAL::RDG::FFillBufferMainTest::RunTest::__anon5f63a99e0102::__anon5f63a99e0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 76–119

```
75 Захват лямбды — [Signal, &ResultRDG, BufferSize, Pattern, PatternLength, FillOffset, FillLength]
77 Объявляет — ERHIPipeline Pipeline = RHICmdList.GetPipeline();
78 Если (Pipeline == ERHIPipeline::None)
80   Вызывает RHICmdList.SwitchPipeline(ERHIPipeline::Graphics)
83 Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
85 Объявляет — FRDGBufferDesc BufferDesc = FRDGBufferDesc::CreateByteAddressDesc(BufferSize);
86 Объявляет — FRDGBufferRef RDGBuffer = GraphBuilder.CreateBuffer(BufferDesc, TEXT("IREE::UnitTest::RDGBuffer"));
89 Объявляет — FFillBufferTestUploadParameters* Parameters = GraphBuilder.AllocParameters<FFillBufferTestUploadParameters>();
90 Записывает в Parameters->TargetBuffer значение RDGBuffer
92 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("NNEDenoiser.TransferFunctionTest.UploadInput"), Parameters, ERDGPassFlags::Readback, [&ResultRDG, BufferSize, Parameters](FRHICommandListImmediate& RHICmdList) { SCOPED_NAMED_EVENT_TEXT("FTransferFunctionTest::UploadInput", FColor::Magenta); CopyBufferFromCPUToGPU(RHICmdList, ResultRDG, BufferSize, Parameters->TargetBuffer->GetRHI()); })
101 Вызывает BuiltinExecutables::AddFillBufferPass(GraphBuilder, RDGBuffer, Pattern, PatternLength, FillOffset, FillLength)
104 Объявляет — FFillBufferTestDownloadParameters* Parameters = GraphBuilder.AllocParameters<FFillBufferTestDownloadParameters>();
105 Записывает в Parameters->TargetBuffer значение RDGBuffer
107 Вызывает GraphBuilder.AddPass(RDG_EVENT_NAME("IREE::UnitTest.FillBuffer.Download"), Parameters, ERDGPassFlags::Readback, [&ResultRDG, BufferSize, Parameters](FRHICommandListImmediate& RHICmdList) { CopyBufferFromGPUToCPU(RHICmdList, Parameters->TargetBuffer->GetRHI(), BufferSize, ResultRDG); })
114 Вызывает GraphBuilder.Execute()
116 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
118 Вызывает Signal->Trigger()
```

<a id="sym-277965"></a>

## UE::IREE::HAL::RDG::FFillBufferMainTest::RunTest::__anon5f63a99e0102::__anon5f63a99e0202::__anon5f63a99e0302

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutablesTest.cpp, строка 94 · function

```
UE::IREE::HAL::RDG::FFillBufferMainTest::RunTest::__anon5f63a99e0102::__anon5f63a99e0202::__anon5f63a99e0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 94–98

```
93 Захват лямбды — [&ResultRDG, BufferSize, Parameters]
95 Вызывает SCOPED_NAMED_EVENT_TEXT("FTransferFunctionTest::UploadInput", FColor::Magenta)
97 Вызывает CopyBufferFromCPUToGPU(RHICmdList, ResultRDG, BufferSize, Parameters->TargetBuffer->GetRHI())
```

<a id="sym-277966"></a>

## UE::IREE::HAL::RDG::FFillBufferMainTest::RunTest::__anon5f63a99e0102::__anon5f63a99e0202::__anon5f63a99e0402

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutablesTest.cpp, строка 109 · function

```
UE::IREE::HAL::RDG::FFillBufferMainTest::RunTest::__anon5f63a99e0102::__anon5f63a99e0202::__anon5f63a99e0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [&ResultRDG, BufferSize, Parameters]
110 Вызывает CopyBufferFromGPUToCPU(RHICmdList, Parameters->TargetBuffer->GetRHI(), BufferSize, ResultRDG)
```

<a id="sym-277967"></a>

## UE::IREE::HAL::RDG::FFillBufferExpandPatternTest::RunTest

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGBuiltinExecutablesTest.cpp, строка 146 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFillBufferExpandPatternTest,"IREEDriverRDG.FillBuffer.ExpandPatternTest",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags_FeatureMask|EAutomationTestFlags::EngineFilter)bool UE::IREE::HAL::RDG::FFillBufferExpandPatternTest::RunTest(const FString & Parameter)
```

AST · строки 146–194

```
148 Объявляет — constexpr uint32 InitialValue = 1;
149 Объявляет — constexpr uint32 BufferSize = 64;
150 Объявляет — constexpr uint32 FillOffset = 4;
151 Объявляет — constexpr uint32 FillLength = 8;
154 Объявляет — TArray<uint8> Result1, Result2;
155 Вызывает Result1.Init(InitialValue, BufferSize)
156 Вызывает Result2.Init(InitialValue, BufferSize)
158 Вызывает BuiltinExecutables::FillBuffer(Result1.GetData(), BufferSize, static_cast<uint32>(0xAB), 1, FillOffset, FillLength)
159 Вызывает BuiltinExecutables::FillBuffer(Result2.GetData(), BufferSize, static_cast<uint32>(0xABAB), 2, FillOffset, FillLength)
161 Цикл — for (uint32 i = 0; i < BufferSize; i++)
163   Вызывает UTEST_EQUAL(TEXT("Result"), Result1[i], Result2[i])
167 Объявляет — TArray<uint8> Result1, Result2;
168 Вызывает Result1.Init(InitialValue, BufferSize)
169 Вызывает Result2.Init(InitialValue, BufferSize)
171 Вызывает BuiltinExecutables::FillBuffer(Result1.GetData(), BufferSize, static_cast<uint32>(0xAB), 1, FillOffset, FillLength)
172 Вызывает BuiltinExecutables::FillBuffer(Result2.GetData(), BufferSize, static_cast<uint32>(0xABABABAB), 4, FillOffset, FillLength)
174 Цикл — for (uint32 i = 0; i < BufferSize; i++)
176   Вызывает UTEST_EQUAL(TEXT("Result"), Result1[i], Result2[i])
180 Объявляет — TArray<uint8> Result1, Result2;
181 Вызывает Result1.Init(InitialValue, BufferSize)
182 Вызывает Result2.Init(InitialValue, BufferSize)
184 Вызывает BuiltinExecutables::FillBuffer(Result1.GetData(), BufferSize, static_cast<uint32>(0xABAB), 2, FillOffset, FillLength)
185 Вызывает BuiltinExecutables::FillBuffer(Result2.GetData(), BufferSize, static_cast<uint32>(0xABABABAB), 4, FillOffset, FillLength)
187 Цикл — for (uint32 i = 0; i < BufferSize; i++)
189   Вызывает UTEST_EQUAL(TEXT("Result"), Result1[i], Result2[i])
193 Возвращает true
```

<a id="sym-277968"></a>

## UE::IREE::HAL::RDG::Private::FDevice::Create

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 49 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::Create(iree_string_view_t Identifier,iree_allocator_t HostAllocator,const TMap<FString,TConstArrayView<uint8>> & Executables,iree_hal_device_t ** OutDevice)
```

AST · строки 49–80

```
51 Вызывает check(OutDevice)
53 Объявляет — FDevice* Device = nullptr;
54 Объявляет — iree_host_size_t TotalSize = sizeof(*Device) + Identifier.size;
56 Вызывает IREE_RETURN_IF_ERROR(iree_allocator_malloc(HostAllocator, TotalSize, (void**)& Device))
57 Вызывает memset((void*)Device, 0, TotalSize)
58 Вызывает iree_hal_resource_initialize((const void*)&FDevice::VTable, &Device->Resource)
60 Объявляет — uint8_t* BufferPtr = (uint8_t*)Device + sizeof(*Device);
61 Обновляет BufferPtr операцией += с iree_string_view_append_to_buffer(Identifier, &Device->Identifier, (char*)BufferPtr)
63 Записывает в Device->HostAllocator значение HostAllocator
64 Объявляет — iree_status_t Status = DeviceAllocatorCreate(HostAllocator, &Device->DeviceAllocator);
65 Если (!iree_status_is_ok(Status))
67   Вызывает iree_allocator_free(HostAllocator, Device)
68   Возвращает Status
71 Перебор — for (const auto& Pair : Executables)
73   Вызывает Device->Executables.Emplace(Pair.Key, Pair.Value)
76 Вызывает iree_arena_block_pool_initialize(32 * 1024, HostAllocator, &Device->BlockPool)
78 Записывает в *OutDevice значение (iree_hal_device_t*)Device
79 Возвращает Status
```

<a id="sym-277969"></a>

## UE::IREE::HAL::RDG::Private::FDevice::Cast

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 83 · function

```
FDevice * UE::IREE::HAL::RDG::Private::FDevice::Cast(iree_hal_device_t * Device)
```

AST · строки 83–87

```
85 Вызывает checkf(iree_hal_resource_is(Device, &FDevice::VTable), TEXT("FDevice: type does not match"))
86 Возвращает (FDevice*)Device
```

<a id="sym-277970"></a>

## UE::IREE::HAL::RDG::Private::FDevice::Destroy

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 89 · function

```
void UE::IREE::HAL::RDG::Private::FDevice::Destroy(iree_hal_device_t * BaseDevice)
```

AST · строки 89–106

```
91 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
92   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
94 Объявляет — FDevice* Device = Cast(BaseDevice);
96 Вызывает Device->Executables.Empty()
98 Вызывает iree_hal_allocator_release(Device->DeviceAllocator)
100 Вызывает iree_hal_channel_provider_release(Device->ChannelProvider)
103 Вызывает iree_arena_block_pool_deinitialize(&Device->BlockPool)
105 Вызывает iree_allocator_free(Device->HostAllocator, Device)
```

<a id="sym-277971"></a>

## UE::IREE::HAL::RDG::Private::FDevice::ID

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 108 · function

```
iree_string_view_t UE::IREE::HAL::RDG::Private::FDevice::ID(iree_hal_device_t * BaseDevice)
```

AST · строки 108–114

```
110 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
111   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
113 Возвращает Cast(BaseDevice)->Identifier
```

<a id="sym-277972"></a>

## UE::IREE::HAL::RDG::Private::FDevice::GetHostAllocator

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 116 · function

```
iree_allocator_t UE::IREE::HAL::RDG::Private::FDevice::GetHostAllocator(iree_hal_device_t * BaseDevice)
```

AST · строки 116–122

```
118 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
119   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
121 Возвращает Cast(BaseDevice)->HostAllocator
```

<a id="sym-277973"></a>

## UE::IREE::HAL::RDG::Private::FDevice::GetDeviceAllocator

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 124 · function

```
iree_hal_allocator_t * UE::IREE::HAL::RDG::Private::FDevice::GetDeviceAllocator(iree_hal_device_t * BaseDevice)
```

AST · строки 124–130

```
126 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
127   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
129 Возвращает Cast(BaseDevice)->DeviceAllocator
```

<a id="sym-277974"></a>

## UE::IREE::HAL::RDG::Private::FDevice::SetDeviceAllocator

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 132 · function

```
void UE::IREE::HAL::RDG::Private::FDevice::SetDeviceAllocator(iree_hal_device_t * BaseDevice,iree_hal_allocator_t * DeviceAllocator)
```

AST · строки 132–141

```
134 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
135   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
137 Объявляет — FDevice* Device = Cast(BaseDevice);
138 Вызывает iree_hal_allocator_retain(DeviceAllocator)
139 Вызывает iree_hal_allocator_release(Device->DeviceAllocator)
140 Записывает в Device->DeviceAllocator значение DeviceAllocator
```

<a id="sym-277975"></a>

## UE::IREE::HAL::RDG::Private::FDevice::SetChannelProvider

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 143 · function

```
void UE::IREE::HAL::RDG::Private::FDevice::SetChannelProvider(iree_hal_device_t * BaseDevice,iree_hal_channel_provider_t * ChannelProvider)
```

AST · строки 143–152

```
145 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
146   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
148 Объявляет — FDevice* Device = Cast(BaseDevice);
149 Вызывает iree_hal_channel_provider_retain(ChannelProvider)
150 Вызывает iree_hal_channel_provider_release(Device->ChannelProvider)
151 Записывает в Device->ChannelProvider значение ChannelProvider
```

<a id="sym-277976"></a>

## UE::IREE::HAL::RDG::Private::FDevice::Trim

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 154 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::Trim(iree_hal_device_t * BaseDevice)
```

AST · строки 154–162

```
156 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
157   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
159 Объявляет — FDevice* Device = Cast(BaseDevice);
160 Вызывает iree_arena_block_pool_trim(&Device->BlockPool)
161 Возвращает iree_hal_allocator_trim(Device->DeviceAllocator)
```

<a id="sym-277977"></a>

## UE::IREE::HAL::RDG::Private::FDevice::QueryInt64

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 164 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::QueryInt64(iree_hal_device_t * BaseDevice,iree_string_view_t Category,iree_string_view_t Key,int64_t * OutValue)
```

AST · строки 164–205

```
166 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
167   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls: category='%.*s' key='%.*s'", StringCast<TCHAR>(__FUNCTION__).Get(), (int)Category.size, Category.data, (int)Key.size, Key.data)
169 Вызывает check(OutValue)
171 Объявляет — FDevice* Device = Cast(BaseDevice);
172 Записывает в *OutValue значение 0
174 Если (iree_string_view_equal(Category, IREE_SV("hal.device.id")))
176   Записывает в *OutValue значение iree_string_view_match_pattern(Device->Identifier, Key) ? 1 : 0
177   Возвращает iree_ok_status()
180 Если (iree_string_view_equal(Category, IREE_SV("hal.executable.format")))
182   Если (iree_string_view_equal(Key, IREE_SV("vulkan-spirv-fb")))
185     Записывает в *OutValue значение 1
186     Возвращает iree_ok_status()
188   Если (iree_string_view_equal(Key, IREE_SV("vulkan-spirv-fb-ptr")))
199     Записывает в *OutValue значение 0
200     Возвращает iree_ok_status()
204 Возвращает iree_make_status(IREE_STATUS_NOT_FOUND, "Unknown device configuration category %.*s :: %.*s", (int)Category.size, Category.data, (int)Key.size, Key.data)
```

<a id="sym-277978"></a>

## UE::IREE::HAL::RDG::Private::FDevice::QueryCapabilities

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 207 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::QueryCapabilities(iree_hal_device_t * BaseDevice,iree_hal_device_capabilities_t * OutCapabilities)
```

AST · строки 207–211

```
209 Вызывает memset(OutCapabilities, 0, sizeof(*OutCapabilities))
210 Возвращает iree_ok_status()
```

<a id="sym-277979"></a>

## UE::IREE::HAL::RDG::Private::FDevice::TopologyInfo

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 213 · function

```
const iree_hal_device_topology_info_t * UE::IREE::HAL::RDG::Private::FDevice::TopologyInfo(iree_hal_device_t * BaseDevice)
```

AST · строки 213–216

```
215 Возвращает &Cast(BaseDevice)->TopologyInfoData
```

<a id="sym-277980"></a>

## UE::IREE::HAL::RDG::Private::FDevice::RefineTopologyEdge

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 218 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::RefineTopologyEdge(iree_hal_device_t * SrcDevice,iree_hal_device_t * DstDevice,iree_hal_topology_edge_t * Edge)
```

Возвращает результат iree_ok_status без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает iree_ok_status()
```

<a id="sym-277981"></a>

## UE::IREE::HAL::RDG::Private::FDevice::AssignTopologyInfo

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 223 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::AssignTopologyInfo(iree_hal_device_t * BaseDevice,const iree_hal_device_topology_info_t * TopologyInfo)
```

AST · строки 223–227

```
225 Записывает в Cast(BaseDevice)->TopologyInfoData значение *TopologyInfo
226 Возвращает iree_ok_status()
```

<a id="sym-277982"></a>

## UE::IREE::HAL::RDG::Private::FDevice::CreateChannel

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 229 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::CreateChannel(iree_hal_device_t * BaseDevice,iree_hal_queue_affinity_t QueueAffinity,iree_hal_channel_params_t Params,iree_hal_channel_t ** OutChannel)
```

AST · строки 229–235

```
231 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
232   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
234 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, "Collectives not implemented")
```

<a id="sym-277983"></a>

## UE::IREE::HAL::RDG::Private::FDevice::CreateCommandBuffer

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 237 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::CreateCommandBuffer(iree_hal_device_t * BaseDevice,iree_hal_command_buffer_mode_t Mode,iree_hal_command_category_t CommandCategories,iree_hal_queue_affinity_t QueueAffinity,iree_host_size_t BindingCapacity,iree_hal_command_buffer_t ** OutCommandBuffer)
```

AST · строки 237–251

```
239 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
240   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
243 Объявляет — FDevice* Device = Cast(BaseDevice);
245 Если (BindingCapacity > 0)
247   Возвращает iree_hal_deferred_command_buffer_create(iree_hal_device_allocator(BaseDevice), Mode, CommandCategories, QueueAffinity, BindingCapacity, &Device->BlockPool, iree_hal_device_host_allocator(BaseDevice), OutCommandBuffer)
250 Возвращает DirectCommandBufferCreate(Device->HostAllocator, Device->DeviceAllocator, Mode, CommandCategories, QueueAffinity, BindingCapacity, OutCommandBuffer)
```

<a id="sym-277984"></a>

## UE::IREE::HAL::RDG::Private::FDevice::CreateEvent

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 253 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::CreateEvent(iree_hal_device_t * BaseDevice,iree_hal_queue_affinity_t QueueAffinity,iree_hal_event_flags_t Flags,iree_hal_event_t ** OutEvent)
```

AST · строки 253–259

```
255 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
256   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
258 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
```

<a id="sym-277985"></a>

## UE::IREE::HAL::RDG::Private::FDevice::CreateExecutableCache

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 261 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::CreateExecutableCache(iree_hal_device_t * BaseDevice,iree_string_view_t Identifier,iree_loop_t Loop,iree_hal_executable_cache_t ** OutExecutableCache)
```

AST · строки 261–269

```
263 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
264   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
267 Объявляет — FDevice* Device = Cast(BaseDevice);
268 Возвращает NoOpExecutableCacheCreate(Device->HostAllocator, &Device->Executables, OutExecutableCache)
```

<a id="sym-277986"></a>

## UE::IREE::HAL::RDG::Private::FDevice::ImportFile

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 271 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::ImportFile(iree_hal_device_t * BaseDevice,iree_hal_queue_affinity_t QueueAffinity,iree_hal_memory_access_t Access,iree_io_file_handle_t * Handle,iree_hal_external_file_flags_t Flags,iree_hal_file_t ** OutFile)
```

AST · строки 271–277

```
273 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
274   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
276 Возвращает iree_hal_file_from_handle(iree_hal_device_allocator(BaseDevice), QueueAffinity, Access, Handle, iree_hal_device_host_allocator(BaseDevice), OutFile)
```

<a id="sym-277987"></a>

## UE::IREE::HAL::RDG::Private::FDevice::CreateSemaphore

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 279 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::CreateSemaphore(iree_hal_device_t * BaseDevice,iree_hal_queue_affinity_t,uint64_t InitialValue,iree_hal_semaphore_flags_t Flags,iree_hal_semaphore_t ** OutSemaphore)
```

AST · строки 279–283

```
281 Объявляет — FDevice* Device = Cast(BaseDevice);
282 Возвращает SemaphoreCreate(Device->HostAllocator, InitialValue, OutSemaphore)
```

<a id="sym-277988"></a>

## UE::IREE::HAL::RDG::Private::FDevice::QuerySemaphoreCompatibility

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 285 · function

```
iree_hal_semaphore_compatibility_t UE::IREE::HAL::RDG::Private::FDevice::QuerySemaphoreCompatibility(iree_hal_device_t * BaseDevice,iree_hal_semaphore_t * Semaphore)
```

AST · строки 285–291

```
287 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
288   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
290 Возвращает IREE_HAL_SEMAPHORE_COMPATIBILITY_NONE
```

<a id="sym-277989"></a>

## UE::IREE::HAL::RDG::Private::FDevice::QueueAlloca

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 293 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::QueueAlloca(iree_hal_device_t * BaseDevice,iree_hal_queue_affinity_t QueueAffinity,const iree_hal_semaphore_list_t WaitSemaphoreList,const iree_hal_semaphore_list_t SignalSemaphoreList,iree_hal_allocator_pool_t Pool,iree_hal_buffer_params_t Params,iree_device_size_t AllocationSize,iree_hal_alloca_flags_t Flags,iree_hal_buffer_t ** OutBuffer)
```

AST · строки 293–299

```
295 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
296   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls AllocationSize %d", StringCast<TCHAR>(__FUNCTION__).Get(), AllocationSize)
298 Возвращает iree_hal_allocator_allocate_buffer(iree_hal_device_allocator(BaseDevice), Params, AllocationSize, OutBuffer)
```

<a id="sym-277990"></a>

## UE::IREE::HAL::RDG::Private::FDevice::QueueDealloca

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 301 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::QueueDealloca(iree_hal_device_t * BaseDevice,iree_hal_queue_affinity_t QueueAffinity,const iree_hal_semaphore_list_t WaitSemaphoreList,const iree_hal_semaphore_list_t SignalSemaphoreList,iree_hal_buffer_t * Buffer,iree_hal_dealloca_flags_t Flags)
```

AST · строки 301–308

```
303 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
304   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls Buffer 0x%x, AllocationSize %d", StringCast<TCHAR>(__FUNCTION__).Get(), Buffer, Buffer->allocation_size)
306 Вызывает IREE_RETURN_IF_ERROR(iree_hal_device_queue_barrier(BaseDevice, QueueAffinity, WaitSemaphoreList, SignalSemaphoreList, IREE_HAL_EXECUTE_FLAG_NONE))
307 Возвращает iree_ok_status()
```

<a id="sym-277991"></a>

## UE::IREE::HAL::RDG::Private::FDevice::QueueRead

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 334 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::QueueRead(iree_hal_device_t * BaseDevice,iree_hal_queue_affinity_t QueueAffinity,const iree_hal_semaphore_list_t WaitSemaphoreList,const iree_hal_semaphore_list_t SignalSemaphoreList,iree_hal_file_t * SourceFile,uint64_t SourceOffset,iree_hal_buffer_t * TargetBuffer,iree_device_size_t TargetOffset,iree_device_size_t Length,iree_hal_read_flags_t Flags)
```

AST · строки 334–350

```
336 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
337   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
340 Объявляет — iree_status_t LoopStatus = iree_ok_status();
341 Объявляет — iree_hal_file_transfer_options_t Options = { /*.loop=*/iree_loop_inline(&LoopStatus), /*.chunk_count=*/IREE_HAL_FILE_TRANSFER_CHUNK_COUNT_DEFAULT, /*.chunk_size=*/IREE_HAL_FILE_TRANSFER_CHUNK_SIZE_DEFAULT, };
347 Вызывает IREE_RETURN_IF_ERROR(iree_hal_device_queue_read_streaming(BaseDevice, QueueAffinity, WaitSemaphoreList, SignalSemaphoreList, SourceFile, SourceOffset, TargetBuffer, TargetOffset, Length, Flags, Options))
349 Возвращает LoopStatus
```

<a id="sym-277992"></a>

## UE::IREE::HAL::RDG::Private::FDevice::QueueWrite

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 352 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::QueueWrite(iree_hal_device_t * BaseDevice,iree_hal_queue_affinity_t QueueAffinity,const iree_hal_semaphore_list_t WaitSemaphoreList,const iree_hal_semaphore_list_t SignalSemaphoreList,iree_hal_buffer_t * SourceBuffer,iree_device_size_t SourceOffset,iree_hal_file_t * TargetFile,uint64_t TargetOffset,iree_device_size_t Length,iree_hal_write_flags_t Flags)
```

AST · строки 352–358

```
354 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
355   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
357 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
```

<a id="sym-277993"></a>

## UE::IREE::HAL::RDG::Private::FDevice::QueueExecute

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 359 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::QueueExecute(iree_hal_device_t * BaseDevice,iree_hal_queue_affinity_t QueueAffinity,const iree_hal_semaphore_list_t WaitSemaphoreList,const iree_hal_semaphore_list_t SignalSemaphoreList,iree_hal_command_buffer_t * CommandBuffer,iree_hal_buffer_binding_table_t BindingTable,iree_hal_execute_flags_t flags)
```

AST · строки 359–396

```
361 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
362   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
364 Объявляет — iree_hal_command_buffer_t* TranslatedCommandBuffer = nullptr;
365 Объявляет — iree_status_t Status = iree_ok_status();
367 Если (CommandBuffer)
368   Если (iree_hal_deferred_command_buffer_isa(CommandBuffer))
370     Записывает в Status значение CreateCommandBuffer( BaseDevice, iree_hal_command_buffer_mode(CommandBuffer) | IREE_HAL_COMMAND_BUFFER_MODE_ONE_SHOT | // NOTE: we need to validate if a binding table is provided as the // bindings were not known when it was originally recorded. (iree_hal_buffer_binding_table_is_empty(BindingTable) ? IREE_HAL_COMMAND_BUFFER_MODE_UNVALIDATED : 0), iree_hal_command_buffer_allowed_categories(CommandBuffer), QueueAffinity, /*binding_capacity=*/0, &TranslatedCommandBuffer)
381     Если (iree_status_is_ok(Status))
383       Записывает в Status значение iree_hal_deferred_command_buffer_apply(CommandBuffer, TranslatedCommandBuffer, BindingTable)
386   Иначе
388     Записывает в TranslatedCommandBuffer значение CommandBuffer
389     Вызывает iree_hal_command_buffer_retain(CommandBuffer)
393 Вызывает iree_hal_command_buffer_release(TranslatedCommandBuffer)
395 Возвращает Status
```

<a id="sym-277994"></a>

## UE::IREE::HAL::RDG::Private::FDevice::QueueHostCall

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 398 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::QueueHostCall(iree_hal_device_t *,iree_hal_queue_affinity_t,const iree_hal_semaphore_list_t,const iree_hal_semaphore_list_t,iree_hal_host_call_t,const uint64_t[4],iree_hal_host_call_flags_t)
```

Возвращает результат iree_make_status с аргументами IREE_STATUS_UNIMPLEMENTED, "host calls not supported". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, "host calls not supported")
```

<a id="sym-277995"></a>

## UE::IREE::HAL::RDG::Private::FDevice::QueueFlush

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 403 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::QueueFlush(iree_hal_device_t * BaseDevice,iree_hal_queue_affinity_t QueueAffinity)
```

AST · строки 403–409

```
405 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
406   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
408 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
```

<a id="sym-277996"></a>

## UE::IREE::HAL::RDG::Private::FDevice::WaitSemaphore

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 411 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::WaitSemaphore(iree_hal_device_t * BaseDevice,iree_hal_wait_mode_t WaitMode,const iree_hal_semaphore_list_t SemaphoreList,iree_timeout_t Timeout,iree_hal_wait_flags_t)
```

AST · строки 411–417

```
413 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
414   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
416 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
```

<a id="sym-277997"></a>

## UE::IREE::HAL::RDG::Private::FDevice::ProfilingBegin

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 419 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::ProfilingBegin(iree_hal_device_t * BaseDevice,const iree_hal_device_profiling_options_t * Options)
```

AST · строки 419–425

```
421 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
422   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
424 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
```

<a id="sym-277998"></a>

## UE::IREE::HAL::RDG::Private::FDevice::ProfilingFlush

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 427 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::ProfilingFlush(iree_hal_device_t * BaseDevice)
```

AST · строки 427–433

```
429 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
430   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
432 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
```

<a id="sym-277999"></a>

## UE::IREE::HAL::RDG::Private::FDevice::ProfilingEnd

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 435 · function

```
iree_status_t UE::IREE::HAL::RDG::Private::FDevice::ProfilingEnd(iree_hal_device_t * BaseDevice)
```

AST · строки 435–441

```
437 Ветка препроцессора — #if IREE_DRIVER_RDG_VERBOSITY == 1
438   Вызывает UE_LOGF(LogIREEDriverRDG, Display, "%ls", StringCast<TCHAR>(__FUNCTION__).Get())
440 Возвращает iree_make_status(IREE_STATUS_UNIMPLEMENTED, __FUNCTION__)
```

<a id="sym-278000"></a>

## UE::IREE::HAL::RDG::DeviceCreate

Plugins/Experimental/NNERuntimeIREE/Source/IREEDriverRDG/Private/IREEDriverRDGDevice.cpp, строка 497 · function

```
iree_status_t UE::IREE::HAL::RDG::DeviceCreate(iree_string_view_t Identifier,iree_allocator_t HostAllocator,const TMap<FString,TConstArrayView<uint8>> & Executables,iree_hal_device_t ** OutDevice)
```

Возвращает результат Private::FDevice::Create с аргументами Identifier, HostAllocator, Executables, OutDevice. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает Private::FDevice::Create(Identifier, HostAllocator, Executables, OutDevice)
```

