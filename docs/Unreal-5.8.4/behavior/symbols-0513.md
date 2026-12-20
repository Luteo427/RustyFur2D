# Записи 512001–513000

[По модулям](README.md) · [Предыдущий том](symbols-0512.md) · [Следующий том](symbols-0514.md)

<a id="sym-512001"></a>

## UMoviePipelineOutputBase::OnShotFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 50 · function

```
void UMoviePipelineOutputBase::OnShotFinished(const UMoviePipelineExecutorShot * InShot,const bool bFlushToDisk)
```

Передаёт управление OnShotFinishedImpl с аргументами InShot, bFlushToDisk. Сам вызов записан как отдельная инструкция.

AST · строки 50–50

```
50 Вызывает OnShotFinishedImpl(InShot, bFlushToDisk)
```

<a id="sym-512002"></a>

## UMoviePipelineOutputBase::OnPipelineFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 55 · function

```
void UMoviePipelineOutputBase::OnPipelineFinished()
```

Передаёт управление OnPipelineFinishedImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает OnPipelineFinishedImpl()
```

<a id="sym-512003"></a>

## UMoviePipelineOutputBase::OnPostTick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 60 · function

```
void UMoviePipelineOutputBase::OnPostTick()
```

Передаёт управление OnPostTickImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает OnPostTickImpl()
```

<a id="sym-512004"></a>

## UMoviePipelineOutputBase::OnReceiveImageDataImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 64 · function

```
void UMoviePipelineOutputBase::OnReceiveImageDataImpl(FMoviePipelineMergerOutputFrame * InMergedOutputFrame)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-512005"></a>

## UMoviePipelineOutputBase::BeginFinalizeImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 65 · function

```
void UMoviePipelineOutputBase::BeginFinalizeImpl()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-512006"></a>

## UMoviePipelineOutputBase::HasFinishedProcessingImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 66 · function

```
bool UMoviePipelineOutputBase::HasFinishedProcessingImpl()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-512007"></a>

## UMoviePipelineOutputBase::FinalizeImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 67 · function

```
void UMoviePipelineOutputBase::FinalizeImpl()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-512008"></a>

## UMoviePipelineOutputBase::OnShotFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 68 · function

```
void UMoviePipelineOutputBase::OnShotFinishedImpl(const UMoviePipelineExecutorShot * InShot,const bool bFlushToDisk=false)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-512009"></a>

## UMoviePipelineOutputBase::OnPipelineFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 69 · function

```
void UMoviePipelineOutputBase::OnPipelineFinishedImpl()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-512010"></a>

## UMoviePipelineOutputBase::OnPostTickImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 70 · function

```
void UMoviePipelineOutputBase::OnPostTickImpl()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-512011"></a>

## UMoviePipelineOutputBase::ShouldCropOverscanImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 73 · function

```
bool UMoviePipelineOutputBase::ShouldCropOverscanImpl() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–73

```
73 Возвращает true
```

<a id="sym-512012"></a>

## UMoviePipelineOutputBase::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 77 · function

```
bool UMoviePipelineOutputBase::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 77–77

```
77 Возвращает false
```

<a id="sym-512013"></a>

## UMoviePipelineOutputBase::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 78 · function

```
bool UMoviePipelineOutputBase::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-512014"></a>

## UMoviePipelineOutputBase::GetCategoryText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBase.h, строка 80 · function

```
FText UMoviePipelineOutputBase::GetCategoryText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "ExportsCategoryName_Text", "Exports". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает NSLOCTEXT("MovieRenderPipeline", "ExportsCategoryName_Text", "Exports")
```

<a id="sym-512015"></a>

## FMoviePipelineOutputMerger::FMoviePipelineOutputMerger

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBuilder.h, строка 19 · function

```
FMoviePipelineOutputMerger::FMoviePipelineOutputMerger(UMoviePipeline * InOwningMoviePipeline)
```

AST · строки 19–22

```
20 Инициализирует — : WeakMoviePipeline(MakeWeakObjectPtr(InOwningMoviePipeline))
21 Пустое тело функции.
```

<a id="sym-512016"></a>

## FMoviePipelineOutputMerger::QueueOutputFrame_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBuilder.h, строка 25 · prototype

```
UE_API FMoviePipelineMergerOutputFrame & FMoviePipelineOutputMerger::QueueOutputFrame_GameThread(const FMoviePipelineFrameOutputState & CachedOutputState)
```

[Разбор связанной реализации](symbols-0510.md#sym-509806)

<a id="sym-512017"></a>

## FMoviePipelineOutputMerger::OnCompleteRenderPassDataAvailable_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBuilder.h, строка 26 · prototype

```
UE_API void FMoviePipelineOutputMerger::OnCompleteRenderPassDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

[Разбор связанной реализации](symbols-0510.md#sym-509809)

<a id="sym-512018"></a>

## FMoviePipelineOutputMerger::OnSingleSampleDataAvailable_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBuilder.h, строка 27 · prototype

```
UE_API void FMoviePipelineOutputMerger::OnSingleSampleDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

[Разбор связанной реализации](symbols-0510.md#sym-509807)

<a id="sym-512019"></a>

## FMoviePipelineOutputMerger::AbandonOutstandingWork

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBuilder.h, строка 28 · prototype

```
UE_API void FMoviePipelineOutputMerger::AbandonOutstandingWork()
```

[Разбор связанной реализации](symbols-0510.md#sym-509811)

<a id="sym-512020"></a>

## FMoviePipelineOutputMerger::GetNumOutstandingFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputBuilder.h, строка 29 · function

```
int32 FMoviePipelineOutputMerger::GetNumOutstandingFrames() const
```

Возвращает результат PendingData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает PendingData.Num()
```

<a id="sym-512021"></a>

## UMoviePipelineOutputSetting::UMoviePipelineOutputSetting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputSetting.h, строка 18 · prototype

```
UE_API UMoviePipelineOutputSetting::UMoviePipelineOutputSetting()
```

[Разбор связанной реализации](symbols-0510.md#sym-509812)

<a id="sym-512022"></a>

## UMoviePipelineOutputSetting::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputSetting.h, строка 21 · function

```
FText UMoviePipelineOutputSetting::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "OutputSettingDisplayName", "Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("MovieRenderPipeline", "OutputSettingDisplayName", "Output")
```

<a id="sym-512023"></a>

## UMoviePipelineOutputSetting::GetFooterText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputSetting.h, строка 22 · prototype

```
UE_API FText UMoviePipelineOutputSetting::GetFooterText(UMoviePipelineExecutorJob * InJob) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509814)

<a id="sym-512024"></a>

## UMoviePipelineOutputSetting::CanBeDisabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputSetting.h, строка 23 · function

```
bool UMoviePipelineOutputSetting::CanBeDisabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-512025"></a>

## UMoviePipelineOutputSetting::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputSetting.h, строка 25 · function

```
bool UMoviePipelineOutputSetting::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-512026"></a>

## UMoviePipelineOutputSetting::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputSetting.h, строка 26 · function

```
bool UMoviePipelineOutputSetting::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-512027"></a>

## UMoviePipelineOutputSetting::GetFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputSetting.h, строка 27 · prototype

```
UE_API void UMoviePipelineOutputSetting::GetFormatArguments(FMoviePipelineFormatArgs & InOutFormatArgs) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509815)

<a id="sym-512028"></a>

## UMoviePipelineOutputSetting::SetupForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputSetting.h, строка 28 · prototype

```
UE_API void UMoviePipelineOutputSetting::SetupForPipelineImpl(UMoviePipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509816)

<a id="sym-512029"></a>

## UMoviePipelineOutputSetting::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputSetting.h, строка 31 · prototype

```
UE_API void UMoviePipelineOutputSetting::PostLoad()
```

[Разбор связанной реализации](symbols-0510.md#sym-509813)

Комментарий исходника

```
UObject Interface
```

<a id="sym-512030"></a>

## UMoviePipelineOutputSetting::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineOutputSetting.h, строка 34 · prototype

```
UE_API void UMoviePipelineOutputSetting::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509817)

<a id="sym-512031"></a>

## UE::MoviePipeline::GetColorBilinearFiltered

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.cpp, строка 21 · function

```
FLinearColor UE::MoviePipeline::GetColorBilinearFiltered(const FImagePixelData * InSampleData,const FVector2D & InSamplePixelCoords,bool & OutClipped,bool bInForceAlphaToOpaque=false)
```

AST · строки 21–100

```
24 Объявляет — const FVector2D PixelCoordinateIndex = InSamplePixelCoords - 0.5f;
27 Объявляет — FIntPoint LowerLeftPixelIndex = FIntPoint(FMath::FloorToInt(PixelCoordinateIndex.X), FMath::FloorToInt(PixelCoordinateIndex.Y));
28 Объявляет — FIntPoint LowerRightPixelIndex = FIntPoint(LowerLeftPixelIndex + FIntPoint(1, 0));
29 Объявляет — FIntPoint UpperLeftPixelIndex = FIntPoint(LowerLeftPixelIndex + FIntPoint(0, 1));
30 Объявляет — FIntPoint UpperRightPixelIndex = FIntPoint(LowerLeftPixelIndex + FIntPoint(1, 1));
34 Объявляет — auto ClampPixelCoords = [&](FIntPoint& InOutPixelCoords, const FIntPoint& InArraySize) { if (InOutPixelCoords.X > InArraySize.X - 1 || InOutPixelCoords.Y > InArraySize.Y - 1 || InOutPixelCoords.X < 0 || InOutPixelCoords.Y < 0) { OutClipped = true; } InOutPixelCoords = FIntPoint(FMath::Clamp(InOutPixelCoords.X, 0, InArraySize.X - 1), FMath::Clamp(InOutPixelCoords.Y, 0, InArraySize.Y - 1)); };
45 Вызывает ClampPixelCoords(LowerLeftPixelIndex, InSampleData->GetSize())
46 Вызывает ClampPixelCoords(LowerRightPixelIndex, InSampleData->GetSize())
47 Вызывает ClampPixelCoords(UpperLeftPixelIndex, InSampleData->GetSize())
48 Вызывает ClampPixelCoords(UpperRightPixelIndex, InSampleData->GetSize())
52 Объявляет — FLinearColor LowerLeftPixelColor;
53 Объявляет — FLinearColor LowerRightPixelColor;
54 Объявляет — FLinearColor UpperLeftPixelColor;
55 Объявляет — FLinearColor UpperRightPixelColor;
57 Объявляет — int64 SizeInBytes = 0;
58 Объявляет — const void* SrcRawDataPtr = nullptr;
59 Вызывает InSampleData->GetRawData(SrcRawDataPtr, SizeInBytes)
61 Выбор ветви — switch (InSampleData->GetType())
63   Ветка EImagePixelType::Float16
65     Объявляет — const FFloat16Color* ColorDataF16 = static_cast<const FFloat16Color*>(SrcRawDataPtr);
66     Записывает в LowerLeftPixelColor значение FLinearColor(ColorDataF16[LowerLeftPixelIndex.X + (LowerLeftPixelIndex.Y * InSampleData->GetSize().X)])
67     Записывает в LowerRightPixelColor значение FLinearColor(ColorDataF16[LowerRightPixelIndex.X + (LowerRightPixelIndex.Y * InSampleData->GetSize().X)])
68     Записывает в UpperLeftPixelColor значение FLinearColor(ColorDataF16[UpperLeftPixelIndex.X + (UpperLeftPixelIndex.Y * InSampleData->GetSize().X)])
69     Записывает в UpperRightPixelColor значение FLinearColor(ColorDataF16[UpperRightPixelIndex.X + (UpperRightPixelIndex.Y * InSampleData->GetSize().X)])
71     Выходит из ближайшего цикла или switch — break;
72   Ветка EImagePixelType::Float32
74     Объявляет — const FLinearColor* ColorDataF32 = static_cast<const FLinearColor*>(SrcRawDataPtr);
75     Записывает в LowerLeftPixelColor значение ColorDataF32[LowerLeftPixelIndex.X + (LowerLeftPixelIndex.Y * InSampleData->GetSize().X)]
76     Записывает в LowerRightPixelColor значение ColorDataF32[LowerRightPixelIndex.X + (LowerRightPixelIndex.Y * InSampleData->GetSize().X)]
77     Записывает в UpperLeftPixelColor значение ColorDataF32[UpperLeftPixelIndex.X + (UpperLeftPixelIndex.Y * InSampleData->GetSize().X)]
78     Записывает в UpperRightPixelColor значение ColorDataF32[UpperRightPixelIndex.X + (UpperRightPixelIndex.Y * InSampleData->GetSize().X)]
80     Выходит из ближайшего цикла или switch — break;
81   Ветка default
83     Вызывает check(0)
86 Объявляет — const float FracX = (InSamplePixelCoords.X - LowerLeftPixelIndex.X - 0.5f);
87 Объявляет — const float FracY = (InSamplePixelCoords.Y - LowerLeftPixelIndex.Y - 0.5f);
89 Объявляет — FLinearColor InterpolatedPixelColor = (LowerLeftPixelColor * (1.0f - FracX) + LowerRightPixelColor * FracX) * (1.0f - FracY) + (UpperLeftPixelColor * (1.0f - FracX) + UpperRightPixelColor * FracX) * FracY;
94 Если (bInForceAlphaToOpaque)
96   Записывает в InterpolatedPixelColor.A значение 1.0f
99 Возвращает InterpolatedPixelColor
```

<a id="sym-512032"></a>

## UE::MoviePipeline::GetColorBilinearFiltered::__anonc78fd4ec0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.cpp, строка 35 · function

```
UE::MoviePipeline::GetColorBilinearFiltered::__anonc78fd4ec0102(FIntPoint& InOutPixelCoords, const FIntPoint& InArraySize)
```

Лямбда AST · строки 35–44

```
34 Захват лямбды — [&]
36 Если (InOutPixelCoords.X > InArraySize.X - 1 || InOutPixelCoords.Y > InArraySize.Y - 1 || InOutPixelCoords.X < 0 || InOutPixelCoords.Y < 0)
41   Записывает в OutClipped значение true
43 Записывает в InOutPixelCoords значение FIntPoint(FMath::Clamp(InOutPixelCoords.X, 0, InArraySize.X - 1), FMath::Clamp(InOutPixelCoords.Y, 0, InArraySize.Y - 1))
```

<a id="sym-512033"></a>

## UE::MoviePipeline::GetColorCubicFiltered

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.cpp, строка 103 · function

```
FLinearColor UE::MoviePipeline::GetColorCubicFiltered(const FImagePixelData * InSampleData,const FVector2D & InSamplePixelCoords,float CubicBParam,float CubicCParam,bool & OutClipped,bool bInForceAlphaToOpaque=false)
```

AST · строки 103–190

```
106 Объявляет — const FVector2D PixelCoordinateIndex = InSamplePixelCoords - 0.5f;
109 Объявляет — FIntPoint PixelCenter = FIntPoint(FMath::FloorToInt(PixelCoordinateIndex.X), FMath::FloorToInt(PixelCoordinateIndex.Y));
111 Объявляет — auto ParameterizedCubic = [](float X, float B, float C) { float AbsX = FMath::Abs(X); float X2 = AbsX * AbsX; float X3 = AbsX * AbsX * AbsX; if (AbsX <= 1.f) { return((12 - 9 * B - 6 * C) * X3 + (-18 + 12 * B + 6 * C) * X2 + (6 - 2 * B)) / 6.0f; } else if (AbsX < 2.0f) { return ((-B - 6 * C) * X3 + (6 * B + 30 * C) * X2 + (-12 * B - 48 * C) * AbsX + (8 * B + 24 * C)) / 6.0f; } else { return 0.f; } };
136 Объявляет — float FracX = InSamplePixelCoords.X - PixelCenter.X - 0.5f;
137 Объявляет — float FracY = InSamplePixelCoords.Y - PixelCenter.Y - 0.5f;
139 Объявляет — float WeightX[4];
140 Объявляет — float WeightY[4];
141 Цикл — for (int32 i = 0; i < 4; i++)
143   Записывает в WeightX[i] значение ParameterizedCubic((i - 1) - FracX, CubicBParam, CubicCParam)
144   Записывает в WeightY[i] значение ParameterizedCubic((i - 1) - FracY, CubicBParam, CubicCParam)
147 Объявляет — int64 SizeInBytes = 0;
148 Объявляет — const void* SrcRawDataPtr = nullptr;
149 Вызывает InSampleData->GetRawData(SrcRawDataPtr, SizeInBytes)
151 Записывает в OutClipped значение false
153 Объявляет — FLinearColor ResultingColor = FLinearColor(0, 0, 0, 0);
154 Цикл — for (int32 i = 0; i < 4; i++)
156   Объявляет — int32 yIndex = FMath::Clamp(PixelCenter.Y + i - 1, 0, InSampleData->GetSize().Y - 1);
157   Цикл — for (int32 j = 0; j < 4; j++)
159     Объявляет — int32 xIndex = FMath::Clamp(PixelCenter.X + j - 1, 0, InSampleData->GetSize().X - 1);
160     Объявляет — int32 PixelIndex = (yIndex * InSampleData->GetSize().X) + xIndex;
162     Объявляет — FLinearColor Sample = FLinearColor(0, 0, 0, 0);
163     Выбор ветви — switch (InSampleData->GetType())
165       Ветка EImagePixelType::Float16
167         Объявляет — const FFloat16Color* ColorDataF16 = static_cast<const FFloat16Color*>(SrcRawDataPtr);
168         Записывает в Sample значение FLinearColor(ColorDataF16[PixelIndex])
169         Выходит из ближайшего цикла или switch — break;
171       Ветка EImagePixelType::Float32
173         Объявляет — const FLinearColor* ColorDataF32 = static_cast<const FLinearColor*>(SrcRawDataPtr);
174         Записывает в Sample значение ColorDataF32[PixelIndex]
175         Выходит из ближайшего цикла или switch — break;
179     Обновляет ResultingColor операцией += с WeightX[j] * WeightY[i] * Sample
184 Если (bInForceAlphaToOpaque)
186   Записывает в ResultingColor.A значение 1.0f
189 Возвращает ResultingColor
```

<a id="sym-512034"></a>

## UE::MoviePipeline::GetColorCubicFiltered::__anonc78fd4ec0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.cpp, строка 112 · function

```
UE::MoviePipeline::GetColorCubicFiltered::__anonc78fd4ec0202(float X, float B, float C)
```

Лямбда AST · строки 112–134

```
111 Захват лямбды — []
113 Объявляет — float AbsX = FMath::Abs(X);
114 Объявляет — float X2 = AbsX * AbsX;
115 Объявляет — float X3 = AbsX * AbsX * AbsX;
117 Если (AbsX <= 1.f)
119   Возвращает ((12 - 9 * B - 6 * C) * X3 + (-18 + 12 * B + 6 * C) * X2 + (6 - 2 * B)) / 6.0f
123 Иначе
123   Если (AbsX < 2.0f)
125     Возвращает ((-B - 6 * C) * X3 + (6 * B + 30 * C) * X2 + (-12 * B - 48 * C) * AbsX + (8 * B + 24 * C)) / 6.0f
130   Иначе
132     Возвращает 0.f
```

<a id="sym-512035"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.cpp, строка 192 · function

```
void UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::Initialize(const FIntPoint InOutputResolution)
```

AST · строки 192–205

```
194 Записывает в OutputEquirectangularMapSize значение InOutputResolution
197 Вызывает OutputEquirectangularMap.SetNumUninitialized(OutputEquirectangularMapSize.X * OutputEquirectangularMapSize.Y)
200 Вызывает FMemory::Memzero(OutputEquirectangularMap.GetData(), OutputEquirectangularMap.Num() * OutputEquirectangularMap.GetTypeSize())
204 Записывает в TaskConcurrencyLimiter значение MakeUnique<UE::Tasks::FTaskConcurrencyLimiter>(FMath::Max(CVarMoviePipelinePanoramicMaxPoolsPerFrame.GetValueOnAnyThread(), 1))
```

<a id="sym-512036"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::BlendSample_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.cpp, строка 211 · function

```
void UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::BlendSample_AnyThread(TUniquePtr<FImagePixelData> && InData,const UE::MoviePipeline::FPanoramicPane & Pane,TUniqueFunction<void (FLinearColor *,FIntPoint)> OnDebugSampleAvailable)
```

AST · строки 211–484

```
214 Вызывает TaskConcurrencyLimiter->Push(UE_SOURCE_LOCATION, [ this, Pane, InData = MoveTemp(InData), OnDebugSampleAvailable = MoveTemp(OnDebugSampleAvailable)](uint32 Slot) { SCOPE_CYCLE_COUNTER(STAT_MoviePipeline_PanoBlend); const float BlendStartTime = FPlatformTime::Seconds(); // The way blending works is that each sample that comes in gets its own memory to do the blending into. // We calculate a bounding box for where the data would end up in the resulting final texture map, and then // blend into it. Then after all samples have come in, we can simply add the results from each blended image // together to get our final value, without having a lot of per-pixel contention during blending // // This math below works out the output dimensions for this sample, which will let us calculate the size. FIntPoint SampleSize = Pane.Resolution; FRotator SampleRotation = FRotator(Pane.bUseLocalRotation ? Pane.CameraLocalRotation : Pane.CameraRotation); const float SampleHalfHorizontalFoVDegrees = 0.5f * Pane.HorizontalFieldOfView; const float SampleHalfVerticalFoVDegrees = 0.5f * Pane.VerticalFieldOfView; // FMath::RadiansToDegrees((FMath::Atan((0.5f * SampleSize.X / FMath::Tan(DataPayload->Pane.Data.HorizontalFieldOfView / 2.f))))); // CTransformTools::getVFovFromHFovAndARInDegrees(iSampleFovInDegrees, static_cast<float>(iSampleSize.X) / static_cast<float>(iSampleSize.Y)); const float SampleHalfHorizontalFoVCosine = FMath::Cos(FMath::DegreesToRadians(SampleHalfHorizontalFoVDegrees)); const float SampleHalfVerticalFoVCosine = FMath::Cos(FMath::DegreesToRadians(SampleHalfVerticalFoVDegrees)); // Now calculate which direction the Panoramic Pane (that this sample represents) was facing originally. const float SampleYawRad = FMath::DegreesToRadians(SampleRotation.Yaw); const float SamplePitchRad = FMath::DegreesToRadians(SampleRotation.Pitch); const FVector SampleDirectionOnTheta = FVector(FMath::Cos(SampleYawRad), FMath::Sin(SampleYawRad), 0); const FVector SampleDirectionOnPhi = FVector(FMath::Cos(SamplePitchRad), 0.f, FMath::Sin(SamplePitchRad)); // Now construct a projection matrix representing the sample matching the original perspective it was taken from. const FMatrix SampleProjectionMatrix = FReversedZPerspectiveMatrix(FMath::DegreesToRadians(SampleHalfHorizontalFoVDegrees), SampleSize.X, SampleSize.Y, Pane.NearClippingPlane); // For our given output size, figure out how many degrees each pixel represents. const double EquiRectMapThetaStep = 360.0 / (double)OutputEquirectangularMapSize.X; const double EquiRectMapPhiStep = 180.0 / (double)OutputEquirectangularMapSize.Y; // Compute the index bounds in the equirectangular map corresponding to the sample bounds, so we don't loop over unnecessary pixels.
			// This is approximated according to the weighting function for blending too.
			// This assumes that the origin of the equirectangular map (0,0) has a yaw/pitch equal to -180/-90.
			// Phi evolves in the opposite direction of Y (Y's origin is up-left) // Pitch is clamped, because there is no vertical wrapping in the map // Yaw is not clamped, because horizontal wrapping is possible. // The MinBound for X can actually be greater than the MaxBound due to wrapping, modulo is applied at eval time to ensure it wraps right. // Note that the bounds are computed with doubles. Very high precision is needed here due to the floor operation. With floats, there can // be slight errors at high resolutions that cause floor to evaluate to an incorrect bound (eg, could be 12287.999 which evaluates to // 12287 instead of the 12288). These slight errors in the bounds can lead to seams in the blended result. const double SampleYawMin = SampleRotation.Yaw - SampleHalfHorizontalFoVDegrees; const double SampleYawMax = SampleRotation.Yaw + SampleHalfHorizontalFoVDegrees; const int32 PixelIndexHorzMinBound = FMath::FloorToInt(((SampleYawMin)+180.0) / EquiRectMapThetaStep); const int32 PixelIndexHorzMaxBound = FMath::FloorToInt(((SampleYawMax)+180.0) / EquiRectMapThetaStep); const float SamplePitchMin = FMath::Max(SampleRotation.Pitch - SampleHalfVerticalFoVDegrees, -90.f); // Clamped to [-90, 90] const float SamplePitchMax = FMath::Min(SampleRotation.Pitch + SampleHalfVerticalFoVDegrees, 90.f); // Clamped to [-90, 90] const int32 PixelIndexVertMinBound = FMath::Max((OutputEquirectangularMapSize.Y) - FMath::FloorToInt((SamplePitchMax + 90.f) / EquiRectMapPhiStep), 0); const int32 PixelIndexVertMaxBound = FMath::Min((OutputEquirectangularMapSize.Y) - FMath::FloorToInt((SamplePitchMin + 90.f) / EquiRectMapPhiStep), OutputEquirectangularMapSize.Y); // Build a rect that describes which part of the output map we'll be rendering into
			const FIntPoint OutputBoundsMin = FIntPoint(PixelIndexHorzMinBound, PixelIndexVertMinBound);
			const FIntPoint OutputBoundsMax = FIntPoint(PixelIndexHorzMaxBound, PixelIndexVertMaxBound);

			const int32 PixelWidth = OutputBoundsMax.X - OutputBoundsMin.X;
			const int32 PixelHeight = OutputBoundsMax.Y - OutputBoundsMin.Y;
			FIntPoint Resolution = FIntPoint(PixelWidth, PixelHeight);

			// We need to find a free entry in the pool that matches our desired size. We pool these because
			// the memory allocation is expensive, and many of them will have similar sizes.
			FPoolEntry* FoundPool = nullptr;

			{
				FScopeLock ScopeLock(&PoolAccessMutex);

				// The concurrent task limiter should prevent us from allocating too many pools, so this will slowly
				// grow to match the max concurrency limiter.
				for (TUniquePtr<FPoolEntry>& Item : TempBufferPool)
				{
					if (!Item->bActive)
					{
						FoundPool = Item.Get();
						//UE_LOGF(LogTemp, Log, "Reused pool entry, size: %d,%d newSize: %d oldSize:%d", 
						//	Resolution.X, Resolution.Y, Resolution.X*Resolution.Y, Item->Data.Max());
						break;
					}
				}

				if (!FoundPool)
				{
					TUniquePtr<FPoolEntry> NewPoolEntry = MakeUnique<FPoolEntry>();
					FoundPool = NewPoolEntry.Get();
					TempBufferPool.Add(MoveTemp(NewPoolEntry));
					// UE_LOGF(LogTemp, Log, "Allocated new pool entry, size: %d,%d NewPoolCount: %d", Resolution.X, Resolution.Y, TempBufferPool.Num());
				}

				// Now that we've either found a pool for reuse we'll initialize enough of it that other threads
				// don't come in and try and use it, then we'll free the scope lock and finish initializing it.
				FoundPool->bActive = true;
				FoundPool->Resolution = Resolution;
				FoundPool->OutputBoundsMin = OutputBoundsMin;
				FoundPool->OutputBoundsMax = OutputBoundsMax;
			}


			check(FoundPool);
			// We ensure we always have room for the resolution as that is what will be blended into it.
			int32 MaxSizeX = FMath::Max(SampleSize.X, FoundPool->Resolution.X);
			int32 MaxSizeY = FMath::Max(SampleSize.Y, FoundPool->Resolution.Y);
			// This should generally avoid reallocations, smaller blended tiles will just use a sub-region of
			// the memory.
			FoundPool->Data.SetNumUninitialized(MaxSizeX * MaxSizeY, EAllowShrinking::No);

			// We need to zero-initialize the data in this patch, especially if it was re-used, because we additively
			// add images together later.
			FMemory::Memzero(FoundPool->Data.GetData(), FoundPool->Data.Num() * FoundPool->Data.GetTypeSize());

			// Finally we can perform our actual blending. We blend into our intermediate buffer
			// instead of the final output array to avoid multiple threads contending for pixels.
			// This uses the resolution of the output (in blended space) as the size, and we pulls
			// from the appropriate place in the incoming data.
			ParallelFor(Resolution.Y,
				[
					this,
					PixelIndexVertMinBound, 
					PixelIndexHorzMinBound,
					EquiRectMapThetaStep,
					EquiRectMapPhiStep,
					SampleDirectionOnPhi,
					SampleDirectionOnTheta,
					SampleHalfHorizontalFoVCosine,
					SampleHalfVerticalFoVCosine,
					&SampleRotation,
					&SampleProjectionMatrix,
					&SampleSize,
					&Pane,
					InDataPtr = InData.Get(),
					FoundPoolPtr = FoundPool
				](int32 RowY)
				{
					SCOPE_CYCLE_COUNTER(STAT_MoviePipeline_PanoBlendActual);
					for (int32 RowX = 0; RowX < FoundPoolPtr->Resolution.X; RowX++)
					{
						int32 Y = PixelIndexVertMinBound + RowY;
						int32 X = PixelIndexHorzMinBound + RowX;

						// These X, Y coordinates are in output resolution space which is where we want to blend to.
						// Our X bounds may go OOB, but we wrap horizontally so we need to figure out the proper X index.
						const int32 OutputPixelX = ((X % OutputEquirectangularMapSize.X) + OutputEquirectangularMapSize.X) % OutputEquirectangularMapSize.X;
						const int32 OutputPixelY = Y;

						// Get the spherical coordinates (Theta and Phi) corresponding to the X and Y of the equirectangular map coordinates, converted to
						// [-180, 180] and [-90, 90] coordinate space respectively. The half pixel offset is used to make the center of a pixel be considered
						// that coordinate, and Phi increments in the opposite direction of Y.
						const float Theta = EquiRectMapThetaStep * (((float)OutputPixelX) + 0.5f) - 180.f;
						const float Phi = EquiRectMapPhiStep * (((float)OutputEquirectangularMapSize.Y - OutputPixelY) + 0.5f) - 90.f;
						// Now convert the spherical coordinates into an actual direction (on the output map)
						const float ThetaDeg = FMath::DegreesToRadians(Theta);
						const float PhiDeg = FMath::DegreesToRadians(Phi);
						const FVector OutputDirection(FMath::Cos(PhiDeg) * FMath::Cos(ThetaDeg), FMath::Cos(PhiDeg) * FMath::Sin(ThetaDeg), FMath::Sin(PhiDeg));
						const FVector OutputDirectionTheta = FVector(FMath::Cos(ThetaDeg), FMath::Sin(ThetaDeg), 0);
						const FVector OutputDirectionPhi = FVector(FMath::Cos(PhiDeg), 0.f, FMath::Sin(PhiDeg));

						// Now we can compute how much the sample should influence this pixel. It is weighted by angular distance to the direction
						// so that the edges have less influence (where they'd be more distorted anyways). const float DirectionPhiDot = FVector::DotProduct(OutputDirectionPhi, SampleDirectionOnPhi); const float DirectionThetaDot = FVector::DotProduct(OutputDirectionTheta, SampleDirectionOnTheta); // The divide is important, as otherwise at large resolutions the individual weights become really small for the whole image. const float WeightTheta = FMath::Max(DirectionThetaDot - SampleHalfHorizontalFoVCosine, 0.0f) / (1.0f - SampleHalfHorizontalFoVCosine); const float WeightPhi = FMath::Max(DirectionPhiDot - SampleHalfVerticalFoVCosine, 0.0f) / (1.0f - SampleHalfVerticalFoVCosine); const float SampleWeight = WeightTheta * WeightPhi; const float SampleWeightSquared = SampleWeight * SampleWeight; // Exponential falloff produces a nicer blending result. // The sample weight may be very small and not worth influencing this pixel. if (SampleWeightSquared > KINDA_SMALL_NUMBER) { // Transform the direction vector from the equirectangular map world space to sample world space FVector4 DirectionInSampleWorldSpace = FVector4(SampleRotation.UnrotateVector(OutputDirection), 1.0f); static const FMatrix UnrealCoordinateConversion = FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1)); DirectionInSampleWorldSpace = UnrealCoordinateConversion.TransformFVector4(DirectionInSampleWorldSpace); // Then project that direction into sample clip space FVector4 DirectionInSampleClipSpace = SampleProjectionMatrix.TransformFVector4(DirectionInSampleWorldSpace); // Converted into normalized device space (Divide by w for perspective) FVector DirectionInSampleNDSpace = FVector(DirectionInSampleClipSpace) / DirectionInSampleClipSpace.W; // Get the final pixel coordinates (direction in screen space) FVector2D DirectionInSampleScreenSpace = ((FVector2D(DirectionInSampleNDSpace) + 1.0f) / 2.0f) * FVector2D(SampleSize.X, SampleSize.Y); DirectionInSampleScreenSpace.Y = ((float)SampleSize.Y - DirectionInSampleScreenSpace.Y) - 1.0f; // Do a bilinear color sample at the pixel coordinates (from the sample), weight it, and add it to the output map. bool bClipped = false; FLinearColor SampleColor; if (Pane.FilterType == EMoviePipelinePanoramicFilterType::Bilinear) { SampleColor = GetColorBilinearFiltered(InDataPtr, DirectionInSampleScreenSpace, bClipped, true); } else { UE::MoviePipeline::FPanoramicPane::FCubicInterpolationParams CubicParams = UE::MoviePipeline::FPanoramicPane::FCubicInterpolationParams::GetParamsForType(Pane.FilterType); SampleColor = GetColorCubicFiltered(InDataPtr, DirectionInSampleScreenSpace, CubicParams.ParamB, CubicParams.ParamC, bClipped, true); } if (!bClipped) { // When we calculate the actual output location we need to shift the X/Y. This is because up until now the math has been done in // output resolution space, but each sample only allocates a color map big enough for itself. It'll get shifted back out to the
								// right location later.
								int32 SampleOutputX = OutputPixelX - FoundPoolPtr->OutputBoundsMin.X;
								// Mod this again by our output map so we don't OOB on it. It'll wrap weirdly in the output map but should restore fine.
								SampleOutputX = ((SampleOutputX % (FoundPoolPtr->Resolution.X)) + (FoundPoolPtr->Resolution.X)) % (FoundPoolPtr->Resolution.X); // Positive Mod
								int32 SampleOutputY = Y;
								SampleOutputY -= FoundPoolPtr->OutputBoundsMin.Y;

								const int32 FinalIndex = SampleOutputX + (SampleOutputY * (FoundPoolPtr->Resolution.X));

								FoundPoolPtr->Data[FinalIndex] += SampleColor * SampleWeightSquared;
							}
						}
					}
				});

			// We don't have a great way to make this abstract between the two systems (as they have different payloads they want in the output merger) // and we need the work to be done mid-cycle before this function returns, so we call an event and let them COPY the data if they want, and // then we assume the data still exist and blend it into our output image before we release the pooled data. // Once we have finished doing the blending, we optionally pass it along to the output merger as a debug sample. if (OnDebugSampleAvailable.IsSet()) { OnDebugSampleAvailable(FoundPool->Data.GetData(), FoundPool->Resolution); } // Now that blending is complete on this sample, we can place it in the output map. We want this to be fast, because other threads are probably waiting // to do the same thing, but we want to do this as soon as possible to return the blended-space array to the pool so that subsequent samples could // potentially reuse it within the same frame. { FScopeLock ScopeLock(&OutputMapAccessMutex); ParallelFor(FoundPool->Resolution.Y, [this, FoundPoolPtr = FoundPool] (int32 SampleY) { SCOPE_CYCLE_COUNTER(STAT_MoviePipeline_PanoBlendJoin); for (int32 SampleX = 0; SampleX < FoundPoolPtr->Resolution.X; SampleX++) { int32 OriginalX = SampleX + FoundPoolPtr->OutputBoundsMin.X; int32 OriginalY = SampleY + FoundPoolPtr->OutputBoundsMin.Y; const int32 OutputPixelX = ((OriginalX % OutputEquirectangularMapSize.X) + OutputEquirectangularMapSize.X) % OutputEquirectangularMapSize.X; const int32 OutputPixelY = OriginalY; int32 SourceIndex = SampleX + (SampleY * (FoundPoolPtr->Resolution.X)); int32 DestIndex = OutputPixelX + (OutputPixelY * OutputEquirectangularMapSize.X); OutputEquirectangularMap[DestIndex] += FoundPoolPtr->Data[SourceIndex]; } }); } // Finally we release the pool entry back to the pool. { // We don't take the scope lock because there can be threads above in a busy loop waiting on the lock,
				// and we need to release this entry back to the pool so they can consume it. bActive is guarded an
				// atomic so it's okay to write to it even as other threads are trying to read to see if it's no longer active.
				FoundPool->bActive = false;

				// We no longer have control over this pool entry as we've released it to the pool, null it out // so it doesn't accidentally get used. FoundPool = nullptr; } })
```

<a id="sym-512037"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::BlendSample_AnyThread::__anonc78fd4ec0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.cpp, строка 219 · function

```
UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::BlendSample_AnyThread::__anonc78fd4ec0302(uint32 Slot)
```

Лямбда AST · строки 219–483

```
214 Захват лямбды — [ this, Pane, InData = MoveTemp(InData), OnDebugSampleAvailable = MoveTemp(OnDebugSampleAvailable)]
220 Вызывает SCOPE_CYCLE_COUNTER(STAT_MoviePipeline_PanoBlend)
221 Объявляет — const float BlendStartTime = FPlatformTime::Seconds();
229 Объявляет — FIntPoint SampleSize = Pane.Resolution;
230 Объявляет — FRotator SampleRotation = FRotator(Pane.bUseLocalRotation ? Pane.CameraLocalRotation : Pane.CameraRotation);
232 Объявляет — const float SampleHalfHorizontalFoVDegrees = 0.5f * Pane.HorizontalFieldOfView;
233 Объявляет — const float SampleHalfVerticalFoVDegrees = 0.5f * Pane.VerticalFieldOfView;
234 Объявляет — const float SampleHalfHorizontalFoVCosine = FMath::Cos(FMath::DegreesToRadians(SampleHalfHorizontalFoVDegrees));
235 Объявляет — const float SampleHalfVerticalFoVCosine = FMath::Cos(FMath::DegreesToRadians(SampleHalfVerticalFoVDegrees));
238 Объявляет — const float SampleYawRad = FMath::DegreesToRadians(SampleRotation.Yaw);
239 Объявляет — const float SamplePitchRad = FMath::DegreesToRadians(SampleRotation.Pitch);
240 Объявляет — const FVector SampleDirectionOnTheta = FVector(FMath::Cos(SampleYawRad), FMath::Sin(SampleYawRad), 0);
241 Объявляет — const FVector SampleDirectionOnPhi = FVector(FMath::Cos(SamplePitchRad), 0.f, FMath::Sin(SamplePitchRad));
244 Объявляет — const FMatrix SampleProjectionMatrix = FReversedZPerspectiveMatrix(FMath::DegreesToRadians(SampleHalfHorizontalFoVDegrees), SampleSize.X, SampleSize.Y, Pane.NearClippingPlane);
246 Объявляет — const double EquiRectMapThetaStep = 360.0 / (double)OutputEquirectangularMapSize.X;
247 Объявляет — const double EquiRectMapPhiStep = 180.0 / (double)OutputEquirectangularMapSize.Y;
259 Объявляет — const double SampleYawMin = SampleRotation.Yaw - SampleHalfHorizontalFoVDegrees;
260 Объявляет — const double SampleYawMax = SampleRotation.Yaw + SampleHalfHorizontalFoVDegrees;
261 Объявляет — const int32 PixelIndexHorzMinBound = FMath::FloorToInt(((SampleYawMin)+180.0) / EquiRectMapThetaStep);
262 Объявляет — const int32 PixelIndexHorzMaxBound = FMath::FloorToInt(((SampleYawMax)+180.0) / EquiRectMapThetaStep);
264 Объявляет — const float SamplePitchMin = FMath::Max(SampleRotation.Pitch - SampleHalfVerticalFoVDegrees, -90.f);
265 Объявляет — const float SamplePitchMax = FMath::Min(SampleRotation.Pitch + SampleHalfVerticalFoVDegrees, 90.f);
266 Объявляет — const int32 PixelIndexVertMinBound = FMath::Max((OutputEquirectangularMapSize.Y) - FMath::FloorToInt((SamplePitchMax + 90.f) / EquiRectMapPhiStep), 0);
267 Объявляет — const int32 PixelIndexVertMaxBound = FMath::Min((OutputEquirectangularMapSize.Y) - FMath::FloorToInt((SamplePitchMin + 90.f) / EquiRectMapPhiStep), OutputEquirectangularMapSize.Y);
270 Объявляет — const FIntPoint OutputBoundsMin = FIntPoint(PixelIndexHorzMinBound, PixelIndexVertMinBound);
271 Объявляет — const FIntPoint OutputBoundsMax = FIntPoint(PixelIndexHorzMaxBound, PixelIndexVertMaxBound);
273 Объявляет — const int32 PixelWidth = OutputBoundsMax.X - OutputBoundsMin.X;
274 Объявляет — const int32 PixelHeight = OutputBoundsMax.Y - OutputBoundsMin.Y;
275 Объявляет — FIntPoint Resolution = FIntPoint(PixelWidth, PixelHeight);
279 Объявляет — FPoolEntry* FoundPool = nullptr;
282 Объявляет — FScopeLock ScopeLock(&PoolAccessMutex);
286 Перебор — for (TUniquePtr<FPoolEntry>& Item : TempBufferPool)
288   Если (!Item->bActive)
290     Записывает в FoundPool значение Item.Get()
293     Выходит из ближайшего цикла или switch — break;
297 Если (!FoundPool)
299   Объявляет — TUniquePtr<FPoolEntry> NewPoolEntry = MakeUnique<FPoolEntry>();
300   Записывает в FoundPool значение NewPoolEntry.Get()
301   Вызывает TempBufferPool.Add(MoveTemp(NewPoolEntry))
307 Записывает в FoundPool->bActive значение true
308 Записывает в FoundPool->Resolution значение Resolution
309 Записывает в FoundPool->OutputBoundsMin значение OutputBoundsMin
310 Записывает в FoundPool->OutputBoundsMax значение OutputBoundsMax
314 Вызывает check(FoundPool)
316 Объявляет — int32 MaxSizeX = FMath::Max(SampleSize.X, FoundPool->Resolution.X);
317 Объявляет — int32 MaxSizeY = FMath::Max(SampleSize.Y, FoundPool->Resolution.Y);
320 Вызывает FoundPool->Data.SetNumUninitialized(MaxSizeX * MaxSizeY, EAllowShrinking::No)
324 Вызывает FMemory::Memzero(FoundPool->Data.GetData(), FoundPool->Data.Num() * FoundPool->Data.GetTypeSize())
330 Вызывает ParallelFor(Resolution.Y, [ this, PixelIndexVertMinBound, PixelIndexHorzMinBound, EquiRectMapThetaStep, EquiRectMapPhiStep, SampleDirectionOnPhi, SampleDirectionOnTheta, SampleHalfHorizontalFoVCosine, SampleHalfVerticalFoVCosine, &SampleRotation, &SampleProjectionMatrix, &SampleSize, &Pane, InDataPtr = InData.Get(), FoundPoolPtr = FoundPool ](int32 RowY) { SCOPE_CYCLE_COUNTER(STAT_MoviePipeline_PanoBlendActual); for (int32 RowX = 0; RowX < FoundPoolPtr->Resolution.X; RowX++) { int32 Y = PixelIndexVertMinBound + RowY; int32 X = PixelIndexHorzMinBound + RowX; // These X, Y coordinates are in output resolution space which is where we want to blend to. // Our X bounds may go OOB, but we wrap horizontally so we need to figure out the proper X index. const int32 OutputPixelX = ((X % OutputEquirectangularMapSize.X) + OutputEquirectangularMapSize.X) % OutputEquirectangularMapSize.X; const int32 OutputPixelY = Y; // Get the spherical coordinates (Theta and Phi) corresponding to the X and Y of the equirectangular map coordinates, converted to // [-180, 180] and [-90, 90] coordinate space respectively. The half pixel offset is used to make the center of a pixel be considered // that coordinate, and Phi increments in the opposite direction of Y. const float Theta = EquiRectMapThetaStep * (((float)OutputPixelX) + 0.5f) - 180.f; const float Phi = EquiRectMapPhiStep * (((float)OutputEquirectangularMapSize.Y - OutputPixelY) + 0.5f) - 90.f; // Now convert the spherical coordinates into an actual direction (on the output map) const float ThetaDeg = FMath::DegreesToRadians(Theta); const float PhiDeg = FMath::DegreesToRadians(Phi); const FVector OutputDirection(FMath::Cos(PhiDeg) * FMath::Cos(ThetaDeg), FMath::Cos(PhiDeg) * FMath::Sin(ThetaDeg), FMath::Sin(PhiDeg)); const FVector OutputDirectionTheta = FVector(FMath::Cos(ThetaDeg), FMath::Sin(ThetaDeg), 0); const FVector OutputDirectionPhi = FVector(FMath::Cos(PhiDeg), 0.f, FMath::Sin(PhiDeg)); // Now we can compute how much the sample should influence this pixel. It is weighted by angular distance to the direction // so that the edges have less influence (where they'd be more distorted anyways).
						const float DirectionPhiDot = FVector::DotProduct(OutputDirectionPhi, SampleDirectionOnPhi);
						const float DirectionThetaDot = FVector::DotProduct(OutputDirectionTheta, SampleDirectionOnTheta);

						// The divide is important, as otherwise at large resolutions the individual weights become really small for the whole image.
						const float WeightTheta = FMath::Max(DirectionThetaDot - SampleHalfHorizontalFoVCosine, 0.0f) / (1.0f - SampleHalfHorizontalFoVCosine);
						const float WeightPhi = FMath::Max(DirectionPhiDot - SampleHalfVerticalFoVCosine, 0.0f) / (1.0f - SampleHalfVerticalFoVCosine);

						const float SampleWeight = WeightTheta * WeightPhi;
						const float SampleWeightSquared = SampleWeight * SampleWeight; // Exponential falloff produces a nicer blending result.

						// The sample weight may be very small and not worth influencing this pixel.
						if (SampleWeightSquared > KINDA_SMALL_NUMBER)
						{
							// Transform the direction vector from the equirectangular map world space to sample world space
							FVector4 DirectionInSampleWorldSpace = FVector4(SampleRotation.UnrotateVector(OutputDirection), 1.0f);

							static const FMatrix UnrealCoordinateConversion = FMatrix(
								FPlane(0, 0, 1, 0),
								FPlane(1, 0, 0, 0),
								FPlane(0, 1, 0, 0),
								FPlane(0, 0, 0, 1));
							DirectionInSampleWorldSpace = UnrealCoordinateConversion.TransformFVector4(DirectionInSampleWorldSpace);

							// Then project that direction into sample clip space
							FVector4 DirectionInSampleClipSpace = SampleProjectionMatrix.TransformFVector4(DirectionInSampleWorldSpace);

							// Converted into normalized device space (Divide by w for perspective)
							FVector DirectionInSampleNDSpace = FVector(DirectionInSampleClipSpace) / DirectionInSampleClipSpace.W;

							// Get the final pixel coordinates (direction in screen space)
							FVector2D DirectionInSampleScreenSpace = ((FVector2D(DirectionInSampleNDSpace) + 1.0f) / 2.0f) * FVector2D(SampleSize.X, SampleSize.Y);

							DirectionInSampleScreenSpace.Y = ((float)SampleSize.Y - DirectionInSampleScreenSpace.Y) - 1.0f;

							// Do a bilinear color sample at the pixel coordinates (from the sample), weight it, and add it to the output map.
							bool bClipped = false;
							FLinearColor SampleColor;
							if (Pane.FilterType == EMoviePipelinePanoramicFilterType::Bilinear)
							{
								SampleColor = GetColorBilinearFiltered(InDataPtr, DirectionInSampleScreenSpace, bClipped, true);
							}
							else
							{
								UE::MoviePipeline::FPanoramicPane::FCubicInterpolationParams CubicParams = UE::MoviePipeline::FPanoramicPane::FCubicInterpolationParams::GetParamsForType(Pane.FilterType);
								SampleColor = GetColorCubicFiltered(InDataPtr, DirectionInSampleScreenSpace, CubicParams.ParamB, CubicParams.ParamC, bClipped, true);
							}

							if (!bClipped)
							{
								// When we calculate the actual output location we need to shift the X/Y. This is because up until now the math has been done in
								// output resolution space, but each sample only allocates a color map big enough for itself. It'll get shifted back out to the // right location later. int32 SampleOutputX = OutputPixelX - FoundPoolPtr->OutputBoundsMin.X; // Mod this again by our output map so we don't OOB on it. It'll wrap weirdly in the output map but should restore fine. SampleOutputX = ((SampleOutputX % (FoundPoolPtr->Resolution.X)) + (FoundPoolPtr->Resolution.X)) % (FoundPoolPtr->Resolution.X); // Positive Mod int32 SampleOutputY = Y; SampleOutputY -= FoundPoolPtr->OutputBoundsMin.Y; const int32 FinalIndex = SampleOutputX + (SampleOutputY * (FoundPoolPtr->Resolution.X)); FoundPoolPtr->Data[FinalIndex] += SampleColor * SampleWeightSquared; } } } })
444 Если (OnDebugSampleAvailable.IsSet())
446   Вызывает OnDebugSampleAvailable(FoundPool->Data.GetData(), FoundPool->Resolution)
453 Объявляет — FScopeLock ScopeLock(&OutputMapAccessMutex);
454 Вызывает ParallelFor(FoundPool->Resolution.Y, [this, FoundPoolPtr = FoundPool] (int32 SampleY) { SCOPE_CYCLE_COUNTER(STAT_MoviePipeline_PanoBlendJoin); for (int32 SampleX = 0; SampleX < FoundPoolPtr->Resolution.X; SampleX++) { int32 OriginalX = SampleX + FoundPoolPtr->OutputBoundsMin.X; int32 OriginalY = SampleY + FoundPoolPtr->OutputBoundsMin.Y; const int32 OutputPixelX = ((OriginalX % OutputEquirectangularMapSize.X) + OutputEquirectangularMapSize.X) % OutputEquirectangularMapSize.X; const int32 OutputPixelY = OriginalY; int32 SourceIndex = SampleX + (SampleY * (FoundPoolPtr->Resolution.X)); int32 DestIndex = OutputPixelX + (OutputPixelY * OutputEquirectangularMapSize.X); OutputEquirectangularMap[DestIndex] += FoundPoolPtr->Data[SourceIndex]; } })
477 Записывает в FoundPool->bActive значение false
481 Записывает в FoundPool значение nullptr
```

<a id="sym-512038"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::BlendSample_AnyThread::__anonc78fd4ec0302::__anonc78fd4ec0402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.cpp, строка 348 · function

```
UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::BlendSample_AnyThread::__anonc78fd4ec0302::__anonc78fd4ec0402(int32 RowY)
```

Лямбда AST · строки 348–438

```
331 Захват лямбды — [ this, PixelIndexVertMinBound, PixelIndexHorzMinBound, EquiRectMapThetaStep, EquiRectMapPhiStep, SampleDirectionOnPhi, SampleDirectionOnTheta, SampleHalfHorizontalFoVCosine, SampleHalfVerticalFoVCosine, &SampleRotation, &SampleProjectionMatrix, &SampleSize, &Pane, InDataPtr = InData.Get(), FoundPoolPtr = FoundPool ]
349 Вызывает SCOPE_CYCLE_COUNTER(STAT_MoviePipeline_PanoBlendActual)
350 Цикл — for (int32 RowX = 0; RowX < FoundPoolPtr->Resolution.X; RowX++)
352   Объявляет — int32 Y = PixelIndexVertMinBound + RowY;
353   Объявляет — int32 X = PixelIndexHorzMinBound + RowX;
357   Объявляет — const int32 OutputPixelX = ((X % OutputEquirectangularMapSize.X) + OutputEquirectangularMapSize.X) % OutputEquirectangularMapSize.X;
358   Объявляет — const int32 OutputPixelY = Y;
363   Объявляет — const float Theta = EquiRectMapThetaStep * (((float)OutputPixelX) + 0.5f) - 180.f;
364   Объявляет — const float Phi = EquiRectMapPhiStep * (((float)OutputEquirectangularMapSize.Y - OutputPixelY) + 0.5f) - 90.f;
366   Объявляет — const float ThetaDeg = FMath::DegreesToRadians(Theta);
367   Объявляет — const float PhiDeg = FMath::DegreesToRadians(Phi);
368   Объявляет — const FVector OutputDirection(FMath::Cos(PhiDeg) * FMath::Cos(ThetaDeg), FMath::Cos(PhiDeg) * FMath::Sin(ThetaDeg), FMath::Sin(PhiDeg));
369   Объявляет — const FVector OutputDirectionTheta = FVector(FMath::Cos(ThetaDeg), FMath::Sin(ThetaDeg), 0);
370   Объявляет — const FVector OutputDirectionPhi = FVector(FMath::Cos(PhiDeg), 0.f, FMath::Sin(PhiDeg));
374   Объявляет — const float DirectionPhiDot = FVector::DotProduct(OutputDirectionPhi, SampleDirectionOnPhi);
375   Объявляет — const float DirectionThetaDot = FVector::DotProduct(OutputDirectionTheta, SampleDirectionOnTheta);
378   Объявляет — const float WeightTheta = FMath::Max(DirectionThetaDot - SampleHalfHorizontalFoVCosine, 0.0f) / (1.0f - SampleHalfHorizontalFoVCosine);
379   Объявляет — const float WeightPhi = FMath::Max(DirectionPhiDot - SampleHalfVerticalFoVCosine, 0.0f) / (1.0f - SampleHalfVerticalFoVCosine);
381   Объявляет — const float SampleWeight = WeightTheta * WeightPhi;
382   Объявляет — const float SampleWeightSquared = SampleWeight * SampleWeight;
385   Если (SampleWeightSquared > KINDA_SMALL_NUMBER)
388     Объявляет — FVector4 DirectionInSampleWorldSpace = FVector4(SampleRotation.UnrotateVector(OutputDirection), 1.0f);
390     Объявляет — static const FMatrix UnrealCoordinateConversion = FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1));
395     Записывает в DirectionInSampleWorldSpace значение UnrealCoordinateConversion.TransformFVector4(DirectionInSampleWorldSpace)
398     Объявляет — FVector4 DirectionInSampleClipSpace = SampleProjectionMatrix.TransformFVector4(DirectionInSampleWorldSpace);
401     Объявляет — FVector DirectionInSampleNDSpace = FVector(DirectionInSampleClipSpace) / DirectionInSampleClipSpace.W;
404     Объявляет — FVector2D DirectionInSampleScreenSpace = ((FVector2D(DirectionInSampleNDSpace) + 1.0f) / 2.0f) * FVector2D(SampleSize.X, SampleSize.Y);
406     Записывает в DirectionInSampleScreenSpace.Y значение ((float)SampleSize.Y - DirectionInSampleScreenSpace.Y) - 1.0f
409     Объявляет — bool bClipped = false;
410     Объявляет — FLinearColor SampleColor;
411     Если (Pane.FilterType == EMoviePipelinePanoramicFilterType::Bilinear)
413       Записывает в SampleColor значение GetColorBilinearFiltered(InDataPtr, DirectionInSampleScreenSpace, bClipped, true)
415     Иначе
417       Объявляет — UE::MoviePipeline::FPanoramicPane::FCubicInterpolationParams CubicParams = UE::MoviePipeline::FPanoramicPane::FCubicInterpolationParams::GetParamsForType(Pane.FilterType);
418       Записывает в SampleColor значение GetColorCubicFiltered(InDataPtr, DirectionInSampleScreenSpace, CubicParams.ParamB, CubicParams.ParamC, bClipped, true)
421     Если (!bClipped)
426       Объявляет — int32 SampleOutputX = OutputPixelX - FoundPoolPtr->OutputBoundsMin.X;
428       Записывает в SampleOutputX значение ((SampleOutputX % (FoundPoolPtr->Resolution.X)) + (FoundPoolPtr->Resolution.X)) % (FoundPoolPtr->Resolution.X)
429       Объявляет — int32 SampleOutputY = Y;
430       Обновляет SampleOutputY операцией -= с FoundPoolPtr->OutputBoundsMin.Y
432       Объявляет — const int32 FinalIndex = SampleOutputX + (SampleOutputY * (FoundPoolPtr->Resolution.X));
434       Обновляет FoundPoolPtr->Data[FinalIndex] операцией += с SampleColor * SampleWeightSquared
```

<a id="sym-512039"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::BlendSample_AnyThread::__anonc78fd4ec0302::__anonc78fd4ec0502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.cpp, строка 455 · function

```
UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::BlendSample_AnyThread::__anonc78fd4ec0302::__anonc78fd4ec0502(int32 SampleY)
```

Лямбда AST · строки 455–469

```
455 Захват лямбды — [this, FoundPoolPtr = FoundPool]
456 Вызывает SCOPE_CYCLE_COUNTER(STAT_MoviePipeline_PanoBlendJoin)
458 Цикл — for (int32 SampleX = 0; SampleX < FoundPoolPtr->Resolution.X; SampleX++)
460   Объявляет — int32 OriginalX = SampleX + FoundPoolPtr->OutputBoundsMin.X;
461   Объявляет — int32 OriginalY = SampleY + FoundPoolPtr->OutputBoundsMin.Y;
462   Объявляет — const int32 OutputPixelX = ((OriginalX % OutputEquirectangularMapSize.X) + OutputEquirectangularMapSize.X) % OutputEquirectangularMapSize.X;
463   Объявляет — const int32 OutputPixelY = OriginalY;
465   Объявляет — int32 SourceIndex = SampleX + (SampleY * (FoundPoolPtr->Resolution.X));
466   Объявляет — int32 DestIndex = OutputPixelX + (OutputPixelY * OutputEquirectangularMapSize.X);
467   Обновляет OutputEquirectangularMap[DestIndex] операцией += с FoundPoolPtr->Data[SourceIndex]
```

<a id="sym-512040"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::FetchFinalPixelDataHalfFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.cpp, строка 486 · function

```
void UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::FetchFinalPixelDataHalfFloat(TArray64<FFloat16Color> & OutPixelData) const
```

AST · строки 486–507

```
488 Вызывает OutPixelData.SetNumUninitialized(OutputEquirectangularMap.Num())
490 Вызывает ParallelFor(OutputEquirectangularMapSize.Y, [&](int32 InIndexY) { for (int32 FullX = 0L; FullX < OutputEquirectangularMapSize.X; FullX++) { // Be careful with this index, make sure to use 64bit math, not 32bit int64 Index = (int64(InIndexY) * int64(OutputEquirectangularMapSize.X)) + int64(FullX); FLinearColor Color = OutputEquirectangularMap[Index]; // Normalize by the weight in the alpha channel Color.R /= Color.A; Color.G /= Color.A; Color.B /= Color.A; Color.A = 1.f; OutPixelData[Index] = FFloat16Color(Color); } })
```

<a id="sym-512041"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::FetchFinalPixelDataHalfFloat::__anonc78fd4ec0602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.cpp, строка 491 · function

```
UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::FetchFinalPixelDataHalfFloat::__anonc78fd4ec0602(int32 InIndexY)
```

Лямбда AST · строки 491–506

```
490 Захват лямбды — [&]
492 Цикл — for (int32 FullX = 0L; FullX < OutputEquirectangularMapSize.X; FullX++)
495   Объявляет — int64 Index = (int64(InIndexY) * int64(OutputEquirectangularMapSize.X)) + int64(FullX);
496   Объявляет — FLinearColor Color = OutputEquirectangularMap[Index];
499   Обновляет Color.R операцией /= с Color.A
500   Обновляет Color.G операцией /= с Color.A
501   Обновляет Color.B операцией /= с Color.A
502   Записывает в Color.A значение 1.f
504   Записывает в OutPixelData[Index] значение FFloat16Color(Color)
```

<a id="sym-512042"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::FetchFinalPixelDataLinearColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.cpp, строка 509 · function

```
void UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::FetchFinalPixelDataLinearColor(TArray64<FLinearColor> & OutPixelData) const
```

AST · строки 509–530

```
511 Вызывает OutPixelData.SetNumUninitialized(OutputEquirectangularMap.Num())
513 Вызывает ParallelFor(OutputEquirectangularMapSize.Y, [&](int32 InIndexY) { for (int32 FullX = 0L; FullX < OutputEquirectangularMapSize.X; FullX++) { // Be careful with this index, make sure to use 64bit math, not 32bit int64 Index = (int64(InIndexY) * int64(OutputEquirectangularMapSize.X)) + int64(FullX); FLinearColor Color = OutputEquirectangularMap[Index]; // Normalize by the weight in the alpha channel Color.R /= Color.A; Color.G /= Color.A; Color.B /= Color.A; Color.A = 1.f; OutPixelData[Index] = Color; } })
```

<a id="sym-512043"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::FetchFinalPixelDataLinearColor::__anonc78fd4ec0702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.cpp, строка 514 · function

```
UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::FetchFinalPixelDataLinearColor::__anonc78fd4ec0702(int32 InIndexY)
```

Лямбда AST · строки 514–529

```
513 Захват лямбды — [&]
515 Цикл — for (int32 FullX = 0L; FullX < OutputEquirectangularMapSize.X; FullX++)
518   Объявляет — int64 Index = (int64(InIndexY) * int64(OutputEquirectangularMapSize.X)) + int64(FullX);
519   Объявляет — FLinearColor Color = OutputEquirectangularMap[Index];
522   Обновляет Color.R операцией /= с Color.A
523   Обновляет Color.G операцией /= с Color.A
524   Обновляет Color.B операцией /= с Color.A
525   Записывает в Color.A значение 1.f
527   Записывает в OutPixelData[Index] значение Color
```

<a id="sym-512044"></a>

## UE::MoviePipeline::FPanoramicPane::FCubicInterpolationParams::GetParamsForType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.h, строка 73 · function

```
FCubicInterpolationParams UE::MoviePipeline::FPanoramicPane::FCubicInterpolationParams::GetParamsForType(const EMoviePipelinePanoramicFilterType InType)
```

AST · строки 73–93

```
75 Объявляет — FCubicInterpolationParams Params;
76 Выбор ветви — switch (InType)
78   Ветка EMoviePipelinePanoramicFilterType::Catmull
79     Записывает в Params.ParamB значение 0.0f
80     Записывает в Params.ParamC значение 0.5f
81     Выходит из ближайшего цикла или switch — break;
82   Ветка EMoviePipelinePanoramicFilterType::Mitchell
83     Записывает в Params.ParamB значение 0.33f
84     Записывает в Params.ParamC значение 0.33f
85     Выходит из ближайшего цикла или switch — break;
86   Ветка default
87     Вызывает ensureMsgf(false, TEXT("GetParamsForType shouldn't be called for non-cubic interpolations."))
88     Записывает в Params.ParamB значение 0.0f
89     Записывает в Params.ParamC значение 0.0f
90     Выходит из ближайшего цикла или switch — break;
92 Возвращает Params
```

<a id="sym-512045"></a>

## UE::MoviePipeline::FPanoramicPane::GetAbsoluteIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.h, строка 100 · function

```
int32 UE::MoviePipeline::FPanoramicPane::GetAbsoluteIndex() const
```

AST · строки 100–105

```
102 Объявляет — const int32 EyeOffset = EyeIndex == -1 ? 0 : EyeIndex;
103 Объявляет — const int32 NumEyeRenders = EyeIndex == -1 ? 1 : 2;
104 Возвращает (VerticalStepIndex * NumHorizontalSteps * NumEyeRenders) + HorizontalStepIndex + EyeOffset
```

<a id="sym-512046"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.h, строка 132 · prototype

```
UE_API void UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::Initialize(const FIntPoint InOutputResolution)
```

[Разбор связанной реализации](symbols-0513.md#sym-512035)

<a id="sym-512047"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::BlendSample_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.h, строка 134 · prototype

```
UE_API void UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::BlendSample_AnyThread(TUniquePtr<FImagePixelData> && InData,const UE::MoviePipeline::FPanoramicPane & Pane,TUniqueFunction<void (FLinearColor *,FIntPoint)> OnDebugSampleAvailable)
```

[Разбор связанной реализации](symbols-0513.md#sym-512036)

<a id="sym-512048"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::FetchFinalPixelDataHalfFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.h, строка 135 · prototype

```
UE_API void UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::FetchFinalPixelDataHalfFloat(TArray64<FFloat16Color> & OutPixelData) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512040)

<a id="sym-512049"></a>

## UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::FetchFinalPixelDataLinearColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePanoramicBlenderBase.h, строка 136 · prototype

```
UE_API void UE::MoviePipeline::FMoviePipelinePanoramicBlenderBase::FetchFinalPixelDataLinearColor(TArray64<FLinearColor> & OutPixelData) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512042)

<a id="sym-512050"></a>

## FMovieGraphPostRenderVideoPlayOptions::FMovieGraphPostRenderVideoPlayOptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePostRenderSettings.h, строка 122 · prototype

```
UE_API FMovieGraphPostRenderVideoPlayOptions::FMovieGraphPostRenderVideoPlayOptions()
```

[Разбор связанной реализации](symbols-0510.md#sym-509818)

<a id="sym-512051"></a>

## FMovieGraphPostRenderImageSequencePlayOptions::FMovieGraphPostRenderImageSequencePlayOptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePostRenderSettings.h, строка 151 · prototype

```
UE_API FMovieGraphPostRenderImageSequencePlayOptions::FMovieGraphPostRenderImageSequencePlayOptions()
```

[Разбор связанной реализации](symbols-0510.md#sym-509819)

<a id="sym-512052"></a>

## FMovieGraphPostRenderSettings::FMovieGraphPostRenderSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePostRenderSettings.h, строка 168 · prototype

```
UE_API FMovieGraphPostRenderSettings::FMovieGraphPostRenderSettings()
```

[Разбор связанной реализации](symbols-0510.md#sym-509820)

<a id="sym-512053"></a>

## UMoviePipelinePrimaryConfig::UMoviePipelinePrimaryConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePrimaryConfig.h, строка 36 · prototype

```
UE_API UMoviePipelinePrimaryConfig::UMoviePipelinePrimaryConfig()
```

[Разбор связанной реализации](symbols-0510.md#sym-509829)

<a id="sym-512054"></a>

## UMoviePipelinePrimaryConfig::GetOutputContainers

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePrimaryConfig.h, строка 39 · prototype

```
UE_API TArray<UMoviePipelineOutputBase * > UMoviePipelinePrimaryConfig::GetOutputContainers() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509833)

<a id="sym-512055"></a>

## UMoviePipelinePrimaryConfig::GetUserSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePrimaryConfig.h, строка 42 · prototype

```
UE_API TArray<UMoviePipelineSetting * > UMoviePipelinePrimaryConfig::GetUserSettings() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509830)

Комментарий исходника

```
UMoviePipelineConfigBase interface
```

<a id="sym-512056"></a>

## UMoviePipelinePrimaryConfig::CopyFrom

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePrimaryConfig.h, строка 43 · prototype

```
UE_API void UMoviePipelinePrimaryConfig::CopyFrom(UMoviePipelineConfigBase * InConfig)
```

[Разбор связанной реализации](symbols-0510.md#sym-509832)

<a id="sym-512057"></a>

## UMoviePipelinePrimaryConfig::InitializeTransientSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePrimaryConfig.h, строка 49 · prototype

```
UE_API void UMoviePipelinePrimaryConfig::InitializeTransientSettings()
```

[Разбор связанной реализации](symbols-0510.md#sym-509822)

Комментарий исходника

```
Initializes a single instance of every setting so that even non-user-configured settings have a chance to apply their default values. Does nothing if they're already instanced for this configuration.
```

<a id="sym-512058"></a>

## UMoviePipelinePrimaryConfig::GetTransientSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePrimaryConfig.h, строка 52 · function

```
TArray<UMoviePipelineSetting * > UMoviePipelinePrimaryConfig::GetTransientSettings() const
```

AST · строки 52–52

```
52 Возвращает TransientSettings
```

<a id="sym-512059"></a>

## UMoviePipelinePrimaryConfig::GetAllSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePrimaryConfig.h, строка 55 · prototype

```
UE_API TArray<UMoviePipelineSetting * > UMoviePipelinePrimaryConfig::GetAllSettings(const bool bIncludeDisabledSettings=false,const bool bIncludeTransientSettings=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509831)

<a id="sym-512060"></a>

## UMoviePipelinePrimaryConfig::GetConfigForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePrimaryConfig.h, строка 59 · prototype

```
UE_API UMoviePipelineShotConfig * UMoviePipelinePrimaryConfig::GetConfigForShot(const FString & ShotName) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509825)

Комментарий исходника

```
Returns a pointer to the config specified for the shot, otherwise the default for this pipeline.
```

<a id="sym-512061"></a>

## UMoviePipelinePrimaryConfig::GetFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePrimaryConfig.h, строка 61 · prototype

```
UE_API void UMoviePipelinePrimaryConfig::GetFormatArguments(FMoviePipelineFormatArgs & InOutFormatArgs,const bool bIncludeAllSettings=false) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509826)

<a id="sym-512062"></a>

## UMoviePipelinePrimaryConfig::GetEffectiveFrameRate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePrimaryConfig.h, строка 69 · prototype

```
UE_API FFrameRate UMoviePipelinePrimaryConfig::GetEffectiveFrameRate(const ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509827)

Комментарий исходника

```
Returns the frame rate override from the Primary Configuration (if any) or the Sequence frame rate if no override is specified.
This should be treated as the actual output framerate of the overall Pipeline.
```

<a id="sym-512063"></a>

## UMoviePipelinePrimaryConfig::GetEffectivePlaybackRange

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePrimaryConfig.h, строка 71 · prototype

```
UE_API TRange<FFrameNumber> UMoviePipelinePrimaryConfig::GetEffectivePlaybackRange(const ULevelSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509828)

<a id="sym-512064"></a>

## UMoviePipelinePrimaryConfig::CanSettingBeAdded

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePrimaryConfig.h, строка 74 · function

```
bool UMoviePipelinePrimaryConfig::CanSettingBeAdded(const UMoviePipelineSetting * InSetting) const
```

AST · строки 74–78

```
76 Вызывает check(InSetting)
77 Возвращает InSetting->IsValidOnPrimary()
```

<a id="sym-512065"></a>

## UMoviePipelinePrimaryConfig::OnSettingAdded

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePrimaryConfig.h, строка 80 · prototype

```
UE_API void UMoviePipelinePrimaryConfig::OnSettingAdded(UMoviePipelineSetting * InSetting)
```

[Разбор связанной реализации](symbols-0510.md#sym-509823)

<a id="sym-512066"></a>

## UMoviePipelinePrimaryConfig::OnSettingRemoved

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePrimaryConfig.h, строка 81 · prototype

```
UE_API void UMoviePipelinePrimaryConfig::OnSettingRemoved(UMoviePipelineSetting * InSetting)
```

[Разбор связанной реализации](symbols-0510.md#sym-509824)

<a id="sym-512067"></a>

## UMoviePipelinePrimaryConfig::AddTransientSettingByClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePrimaryConfig.h, строка 83 · prototype

```
UE_API void UMoviePipelinePrimaryConfig::AddTransientSettingByClass(const UClass * InSettingClass)
```

[Разбор связанной реализации](symbols-0510.md#sym-509821)

<a id="sym-512068"></a>

## UMoviePipelinePythonHostExecutor::UMoviePipelinePythonHostExecutor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePythonHostExecutor.h, строка 24 · function

```
UMoviePipelinePythonHostExecutor::UMoviePipelinePythonHostExecutor()
```

AST · строки 24–27

```
25 Инициализирует — : UMoviePipelineExecutorBase()
26 Пустое тело функции.
```

<a id="sym-512069"></a>

## UMoviePipelinePythonHostExecutor::Execute_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePythonHostExecutor.h, строка 30 · prototype

```
UE_API void UMoviePipelinePythonHostExecutor::Execute_Implementation(UMoviePipelineQueue * InPipelineQueue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509834)

Комментарий исходника

```
UMoviePipelineExecutorBase Interface
```

<a id="sym-512070"></a>

## UMoviePipelinePythonHostExecutor::IsRendering_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePythonHostExecutor.h, строка 31 · function

```
bool UMoviePipelinePythonHostExecutor::IsRendering_Implementation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-512071"></a>

## UMoviePipelinePythonHostExecutor::CancelAllJobs_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePythonHostExecutor.h, строка 34 · prototype

```
UE_API void UMoviePipelinePythonHostExecutor::CancelAllJobs_Implementation()
```

[Разбор связанной реализации](symbols-0510.md#sym-509835)

Комментарий исходника

```
You should override this method to implement canceling jobs.
```

<a id="sym-512072"></a>

## UMoviePipelinePythonHostExecutor::CancelCurrentJob_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePythonHostExecutor.h, строка 36 · function

```
void UMoviePipelinePythonHostExecutor::CancelCurrentJob_Implementation()
```

Передаёт управление CancelAllJobs_Implementation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает CancelAllJobs_Implementation()
```

<a id="sym-512073"></a>

## UMoviePipelinePythonHostExecutor::ExecuteDelayed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePythonHostExecutor.h, строка 42 · prototype

```
UE_API void UMoviePipelinePythonHostExecutor::ExecuteDelayed(UMoviePipelineQueue * InPipelineQueue)
```

Явное объявление · строки 42–42

```
42 Событие UMoviePipelinePythonHostExecutor::ExecuteDelayed допускает переопределение в Blueprint. Нативная точка реализации — ExecuteDelayed_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0513.md#sym-512074)

<a id="sym-512074"></a>

## UMoviePipelinePythonHostExecutor::ExecuteDelayed_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePythonHostExecutor.h, строка 43 · function

```
void UMoviePipelinePythonHostExecutor::ExecuteDelayed_Implementation(UMoviePipelineQueue * InPipelineQueue)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-512075"></a>

## UMoviePipelinePythonHostExecutor::OnMapLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePythonHostExecutor.h, строка 46 · prototype

```
UE_API void UMoviePipelinePythonHostExecutor::OnMapLoad(UWorld * InWorld)
```

Явное объявление · строки 46–46

```
46 Событие UMoviePipelinePythonHostExecutor::OnMapLoad допускает переопределение в Blueprint. Нативная точка реализации — OnMapLoad_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0513.md#sym-512076)

<a id="sym-512076"></a>

## UMoviePipelinePythonHostExecutor::OnMapLoad_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePythonHostExecutor.h, строка 47 · function

```
void UMoviePipelinePythonHostExecutor::OnMapLoad_Implementation(UWorld * InWorld)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-512077"></a>

## UMoviePipelinePythonHostExecutor::GetLastLoadedWorld

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePythonHostExecutor.h, строка 51 · function

```
UWorld * UMoviePipelinePythonHostExecutor::GetLastLoadedWorld() const
```

AST · строки 51–51

```
51 Возвращает LastLoadedWorld
```

<a id="sym-512078"></a>

## UMoviePipelinePythonHostExecutor::OnMapLoadFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelinePythonHostExecutor.h, строка 53 · prototype

```
UE_API void UMoviePipelinePythonHostExecutor::OnMapLoadFinished(UWorld * NewWorld)
```

[Разбор связанной реализации](symbols-0510.md#sym-509836)

<a id="sym-512079"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 43 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMoviePipelineShotGraphPresetChanged,UMoviePipelineExecutorShot *,UMovieGraphConfig *)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMoviePipelineShotGraphPresetChanged,UMoviePipelineExecutorShot *,UMovieGraphConfig *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-512080"></a>

## UMoviePipelineQueueProjectSettings::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 53 · prototype

```
void UMoviePipelineQueueProjectSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509866)

<a id="sym-512081"></a>

## UMoviePipelineExecutorShot::UMoviePipelineExecutorShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 87 · function

```
UMoviePipelineExecutorShot::UMoviePipelineExecutorShot()
```

AST · строки 87–91

```
88 Инициализирует — : bEnabled(true)
90 Записывает в Progress значение 0.f
```

<a id="sym-512082"></a>

## UMoviePipelineExecutorShot::SetStatusMessage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 107 · prototype

```
UE_API void UMoviePipelineExecutorShot::SetStatusMessage(const FString & InStatus)
```

Явное объявление · строки 107–107

```
107 Событие UMoviePipelineExecutorShot::SetStatusMessage допускает переопределение в Blueprint. Нативная точка реализации — SetStatusMessage_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0513.md#sym-512107)

<a id="sym-512083"></a>

## UMoviePipelineExecutorShot::GetStatusMessage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 119 · prototype

```
UE_API FString UMoviePipelineExecutorShot::GetStatusMessage() const
```

Явное объявление · строки 119–119

```
119 Событие UMoviePipelineExecutorShot::GetStatusMessage допускает переопределение в Blueprint. Нативная точка реализации — GetStatusMessage_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0513.md#sym-512109)

<a id="sym-512084"></a>

## UMoviePipelineExecutorShot::SetStatusProgress

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 136 · prototype

```
UE_API void UMoviePipelineExecutorShot::SetStatusProgress(const float InProgress)
```

Явное объявление · строки 136–136

```
136 Событие UMoviePipelineExecutorShot::SetStatusProgress допускает переопределение в Blueprint. Нативная точка реализации — SetStatusProgress_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0513.md#sym-512108)

<a id="sym-512085"></a>

## UMoviePipelineExecutorShot::GetStatusProgress

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 148 · prototype

```
UE_API float UMoviePipelineExecutorShot::GetStatusProgress() const
```

Явное объявление · строки 148–148

```
148 Событие UMoviePipelineExecutorShot::GetStatusProgress допускает переопределение в Blueprint. Нативная точка реализации — GetStatusProgress_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0513.md#sym-512110)

<a id="sym-512086"></a>

## UMoviePipelineExecutorShot::AllocateNewShotOverrideConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 151 · prototype

```
UE_API UMoviePipelineShotConfig * UMoviePipelineExecutorShot::AllocateNewShotOverrideConfig(TSubclassOf<UMoviePipelineShotConfig> InConfigType)
```

[Разбор связанной реализации](symbols-0510.md#sym-509867)

<a id="sym-512087"></a>

## UMoviePipelineExecutorShot::SetShotOverrideConfiguration

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 154 · prototype

```
UE_API void UMoviePipelineExecutorShot::SetShotOverrideConfiguration(UMoviePipelineShotConfig * InPreset)
```

[Разбор связанной реализации](symbols-0510.md#sym-509868)

<a id="sym-512088"></a>

## UMoviePipelineExecutorShot::SetShotOverridePresetOrigin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 157 · prototype

```
UE_API void UMoviePipelineExecutorShot::SetShotOverridePresetOrigin(UMoviePipelineShotConfig * InPreset)
```

[Разбор связанной реализации](symbols-0510.md#sym-509869)

<a id="sym-512089"></a>

## UMoviePipelineExecutorShot::GetShotOverrideConfiguration

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 160 · function

```
UMoviePipelineShotConfig * UMoviePipelineExecutorShot::GetShotOverrideConfiguration() const
```

AST · строки 160–163

```
162 Возвращает ShotOverrideConfig
```

<a id="sym-512090"></a>

## UMoviePipelineExecutorShot::GetShotOverridePresetOrigin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 166 · function

```
UMoviePipelineShotConfig * UMoviePipelineExecutorShot::GetShotOverridePresetOrigin() const
```

Возвращает результат ShotOverridePresetOrigin.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает ShotOverridePresetOrigin.Get()
```

<a id="sym-512091"></a>

## UMoviePipelineExecutorShot::IsUsingGraphConfiguration

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 175 · prototype

```
UE_API bool UMoviePipelineExecutorShot::IsUsingGraphConfiguration() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509870)

Комментарий исходника

```
Returns true if this job is using graph-style configuration, else false.
```

<a id="sym-512092"></a>

## UMoviePipelineExecutorShot::GetGraphPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 183 · function

```
UMovieGraphConfig * UMoviePipelineExecutorShot::GetGraphPreset() const
```

Возвращает результат GraphPreset.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает GraphPreset.LoadSynchronous()
```

<a id="sym-512093"></a>

## UMoviePipelineExecutorShot::SetGraphPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 196 · prototype

```
UE_API void UMoviePipelineExecutorShot::SetGraphPreset(const UMovieGraphConfig * InGraphPreset,const bool bUpdateVariableAssignments=true)
```

[Разбор связанной реализации](symbols-0510.md#sym-509864)

Комментарий исходника

```
Sets the graph-style preset that this job will use. Note that this will cause the graph to switch over to using
graph-style configuration if it is not already using it.

@param InGraphPreset - The graph preset to assign to the shot.
@param bUpdateVariableAssignments - Set to false if variable assignments should NOT be automatically updated to reflect the graph preset being used. This is normally not what you want and should be used with caution.
```

<a id="sym-512094"></a>

## UMoviePipelineExecutorShot::GetOrCreateJobVariableAssignmentsForGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 220 · prototype

```
UE_API UMovieJobVariableAssignmentContainer * UMoviePipelineExecutorShot::GetOrCreateJobVariableAssignmentsForGraph(const UMovieGraphConfig * InGraph,const bool bIsForPrimaryOverrides=false)
```

[Разбор связанной реализации](symbols-0510.md#sym-509865)

Комментарий исходника

```
This method will return you the object which contains variable overrides for either the Job's Primary or the Shot's GraphPreset. UMoviePipelineExecutorShot
has two separate sets of overrides. You can use the shot to override a variable on the Primary Graph (ie: the one assigned to the whole job),
but a graph can also have an entirely separate UMovieGraph config asset to run (though at runtime some variables will only be read from the
Primary Graph, ie: Custom Frame Range due to it applying to the entire sequence). 

If you specify true for bIsForPrimaryOverrides it returns an object that allows this shot to override a variable that comes from the primary 
graph. If you return false, then it returns an object that allows overriding a variable for this shot's override config (see: GetGraphPreset).
See UMoviePipelineExecutorJob's version of this function for more details.

@param InGraph - The graph asset to return the config for. If this shot has its own Graph Preset override, you should return GetGraphPreset()
or one of it's sub-graph pointers. If this shot is just trying to override the Primary Graph from the parent UMoviePipelineExecutorJob then
you should return a pointer to the Job's GetGraphPreset() (or one of it's sub-graphs). Each graph/sub-graph gets its own set of overrides
since sub-graphs can have different variables than the parents, so you have to provide the pointer to the one you want to override variables for.

@param bIsForPrimaryOverride - Default false. If true, tries to override variables on the parent UMoviePipelineExecutorJob's graphs. If false,
tries to override variables on the Graph Preset assigned to this shot.

@return A container object which holds a copy of the variables for the specified Graph Asset that can be used to override their values
on jobs without actually editing the default asset.
```

<a id="sym-512095"></a>

## UMoviePipelineExecutorShot::IsUsingBasicConfiguration

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 224 · prototype

```
UE_API bool UMoviePipelineExecutorShot::IsUsingBasicConfiguration() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509871)

Комментарий исходника

```
Returns true if the parent job is using basic configuration mode.
```

<a id="sym-512096"></a>

## UMoviePipelineExecutorShot::GetBasicShotConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 232 · function

```
UMoviePipelineBasicConfig * UMoviePipelineExecutorShot::GetBasicShotConfig() const
```

AST · строки 232–232

```
232 Возвращает BasicShotConfig
```

<a id="sym-512097"></a>

## UMoviePipelineExecutorShot::SetupBasicShotOverrides

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 236 · prototype

```
UE_API UMoviePipelineBasicConfig * UMoviePipelineExecutorShot::SetupBasicShotOverrides()
```

[Разбор связанной реализации](symbols-0510.md#sym-509872)

Комментарий исходника

```
Creates and returns basic shot overrides for this shot.
```

<a id="sym-512098"></a>

## UMoviePipelineExecutorShot::CanUseConsoleVariableOverrides

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 240 · prototype

```
UE_API bool UMoviePipelineExecutorShot::CanUseConsoleVariableOverrides() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509873)

Комментарий исходника

```
Returns true if console variable overrides can be used in the active configuration.
```

<a id="sym-512099"></a>

## UMoviePipelineExecutorShot::ShouldRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 244 · function

```
bool UMoviePipelineExecutorShot::ShouldRender() const
```

AST · строки 244–247

```
246 Возвращает bEnabled
```

<a id="sym-512100"></a>

## UMoviePipelineExecutorShot::GetCameraName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 250 · function

```
FString UMoviePipelineExecutorShot::GetCameraName(int32 InCameraIndex) const
```

AST · строки 250–257

```
252 Если (InCameraIndex >= 0 && InCameraIndex < SidecarCameras.Num())
254   Возвращает SidecarCameras[InCameraIndex].Name
256 Возвращает InnerName
```

<a id="sym-512101"></a>

## UMoviePipelineExecutorShot::PreSave

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 260 · prototype

```
UE_API void UMoviePipelineExecutorShot::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0510.md#sym-509874)

Комментарий исходника

```
UObject Interface
```

<a id="sym-512102"></a>

## UMoviePipelineExecutorShot::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 261 · prototype

```
UE_API void UMoviePipelineExecutorShot::PostLoad()
```

[Разбор связанной реализации](symbols-0510.md#sym-509875)

<a id="sym-512103"></a>

## UMoviePipelineExecutorShot::BeginDestroy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 262 · prototype

```
UE_API void UMoviePipelineExecutorShot::BeginDestroy()
```

[Разбор связанной реализации](symbols-0510.md#sym-509876)

<a id="sym-512104"></a>

## UMoviePipelineExecutorShot::GetGraphVariableAssignments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 272 · prototype

```
UE_API TArray<TObjectPtr<UMovieJobVariableAssignmentContainer>> & UMoviePipelineExecutorShot::GetGraphVariableAssignments(const bool bUpdateAssignments=true)
```

[Разбор связанной реализации](symbols-0510.md#sym-509877)

Комментарий исходника

```
Gets overrides on the variables in graph presets associated with this job. A job can have multiple graphs associated with it if the job's
assigned graph contains subgraphs. The job's graph and each subgraph will have an entry in the returned array.

The assignments are updated before they are returned. To opt-out of this, set bUpdateAssignments to false (generally not recommended unless
there is very specific behavior that is needed).
```

<a id="sym-512105"></a>

## UMoviePipelineExecutorShot::GetPrimaryGraphVariableAssignments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 280 · prototype

```
UE_API TArray<TObjectPtr<UMovieJobVariableAssignmentContainer>> & UMoviePipelineExecutorShot::GetPrimaryGraphVariableAssignments(const bool bUpdateAssignments=true)
```

[Разбор связанной реализации](symbols-0510.md#sym-509878)

Комментарий исходника

```
Gets overrides on the variables in the primary graph (and its subgraphs) associated with this job.

The assignments are updated before they are returned. To opt-out of this, set bUpdateAssignments to false (generally not recommended unless
there is very specific behavior that is needed).
```

<a id="sym-512106"></a>

## UMoviePipelineExecutorShot::RefreshAllVariableAssignments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 283 · prototype

```
UE_API void UMoviePipelineExecutorShot::RefreshAllVariableAssignments()
```

[Разбор связанной реализации](symbols-0510.md#sym-509879)

Комментарий исходника

```
Refreshes the variable assignments associated with this shot, both for the shot's own graph preset and the associated primary graph.
```

<a id="sym-512107"></a>

## UMoviePipelineExecutorShot::SetStatusMessage_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 287 · function

```
void UMoviePipelineExecutorShot::SetStatusMessage_Implementation(const FString & InMessage)
```

Выполняет присваивание StatusMessage из InMessage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–287

```
287 Записывает в StatusMessage значение InMessage
```

<a id="sym-512108"></a>

## UMoviePipelineExecutorShot::SetStatusProgress_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 288 · function

```
void UMoviePipelineExecutorShot::SetStatusProgress_Implementation(const float InProgress)
```

Выполняет присваивание Progress из InProgress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 288–288

```
288 Записывает в Progress значение InProgress
```

<a id="sym-512109"></a>

## UMoviePipelineExecutorShot::GetStatusMessage_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 289 · function

```
FString UMoviePipelineExecutorShot::GetStatusMessage_Implementation() const
```

AST · строки 289–289

```
289 Возвращает StatusMessage
```

<a id="sym-512110"></a>

## UMoviePipelineExecutorShot::GetStatusProgress_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 290 · function

```
float UMoviePipelineExecutorShot::GetStatusProgress_Implementation() const
```

AST · строки 290–290

```
290 Возвращает Progress
```

<a id="sym-512111"></a>

## UMoviePipelineExecutorShot::OnGraphPreSave

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 293 · prototype

```
UE_API void UMoviePipelineExecutorShot::OnGraphPreSave(UObject * InObject,FObjectPreSaveContext InObjectPreSaveContext)
```

[Разбор связанной реализации](symbols-0510.md#sym-509880)

<a id="sym-512112"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 356 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMoviePipelineJobGraphPresetChanged,UMoviePipelineExecutorJob *,UMovieGraphConfig *)
```

Явное объявление · строки 356–356

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMoviePipelineJobGraphPresetChanged,UMoviePipelineExecutorJob *,UMovieGraphConfig *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-512113"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 357 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMoviePipelineJobConfigModeChanged,UMoviePipelineExecutorJob *,EMoviePipelineConfigMode)
```

Явное объявление · строки 357–357

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMoviePipelineJobConfigModeChanged,UMoviePipelineExecutorJob *,EMoviePipelineConfigMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-512114"></a>

## UMoviePipelineExecutorJob::UMoviePipelineExecutorJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 367 · function

```
UMoviePipelineExecutorJob::UMoviePipelineExecutorJob()
```

AST · строки 367–373

```
369 Записывает в bEnabled значение true
370 Записывает в StatusProgress значение 0.f
371 Записывает в bIsConsumed значение false
372 Записывает в Configuration значение CreateDefaultSubobject<UMoviePipelinePrimaryConfig>("DefaultConfig")
```

<a id="sym-512115"></a>

## UMoviePipelineExecutorJob::SetStatusMessage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 391 · prototype

```
UE_API void UMoviePipelineExecutorJob::SetStatusMessage(const FString & InStatus)
```

Явное объявление · строки 391–391

```
391 Событие UMoviePipelineExecutorJob::SetStatusMessage допускает переопределение в Blueprint. Нативная точка реализации — SetStatusMessage_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0513.md#sym-512150)

<a id="sym-512116"></a>

## UMoviePipelineExecutorJob::GetStatusMessage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 403 · prototype

```
UE_API FString UMoviePipelineExecutorJob::GetStatusMessage() const
```

Явное объявление · строки 403–403

```
403 Событие UMoviePipelineExecutorJob::GetStatusMessage допускает переопределение в Blueprint. Нативная точка реализации — GetStatusMessage_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0513.md#sym-512153)

<a id="sym-512117"></a>

## UMoviePipelineExecutorJob::SetStatusProgress

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 420 · prototype

```
UE_API void UMoviePipelineExecutorJob::SetStatusProgress(const float InProgress)
```

Явное объявление · строки 420–420

```
420 Событие UMoviePipelineExecutorJob::SetStatusProgress допускает переопределение в Blueprint. Нативная точка реализации — SetStatusProgress_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0513.md#sym-512151)

<a id="sym-512118"></a>

## UMoviePipelineExecutorJob::GetStatusProgress

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 432 · prototype

```
UE_API float UMoviePipelineExecutorJob::GetStatusProgress() const
```

Явное объявление · строки 432–432

```
432 Событие UMoviePipelineExecutorJob::GetStatusProgress допускает переопределение в Blueprint. Нативная точка реализации — GetStatusProgress_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0513.md#sym-512154)

<a id="sym-512119"></a>

## UMoviePipelineExecutorJob::SetConsumed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 450 · prototype

```
UE_API void UMoviePipelineExecutorJob::SetConsumed(const bool bInConsumed)
```

Явное объявление · строки 450–450

```
450 Событие UMoviePipelineExecutorJob::SetConsumed допускает переопределение в Blueprint. Нативная точка реализации — SetConsumed_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0513.md#sym-512152)

<a id="sym-512120"></a>

## UMoviePipelineExecutorJob::IsConsumed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 464 · prototype

```
UE_API bool UMoviePipelineExecutorJob::IsConsumed() const
```

Явное объявление · строки 464–464

```
464 Событие UMoviePipelineExecutorJob::IsConsumed допускает переопределение в Blueprint. Нативная точка реализации — IsConsumed_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0513.md#sym-512155)

<a id="sym-512121"></a>

## UMoviePipelineExecutorJob::SetIsEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 478 · prototype

```
UE_API void UMoviePipelineExecutorJob::SetIsEnabled(const bool bInEnabled)
```

Явное объявление · строки 478–478

```
478 Событие UMoviePipelineExecutorJob::SetIsEnabled допускает переопределение в Blueprint. Нативная точка реализации — SetIsEnabled_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0513.md#sym-512157)

<a id="sym-512122"></a>

## UMoviePipelineExecutorJob::IsEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 490 · prototype

```
UE_API bool UMoviePipelineExecutorJob::IsEnabled() const
```

Явное объявление · строки 490–490

```
490 Событие UMoviePipelineExecutorJob::IsEnabled допускает переопределение в Blueprint. Нативная точка реализации — IsEnabled_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0513.md#sym-512158)

<a id="sym-512123"></a>

## UMoviePipelineExecutorJob::OnDuplicated

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 502 · prototype

```
UE_API void UMoviePipelineExecutorJob::OnDuplicated()
```

Явное объявление · строки 502–502

```
502 Событие UMoviePipelineExecutorJob::OnDuplicated допускает переопределение в Blueprint. Нативная точка реализации — OnDuplicated_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0510.md#sym-509859)

<a id="sym-512124"></a>

## UMoviePipelineExecutorJob::SetPresetOrigin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 505 · prototype

```
UE_API void UMoviePipelineExecutorJob::SetPresetOrigin(UMoviePipelinePrimaryConfig * InPreset)
```

[Разбор связанной реализации](symbols-0510.md#sym-509858)

<a id="sym-512125"></a>

## UMoviePipelineExecutorJob::GetPresetOrigin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 513 · function

```
UMoviePipelinePrimaryConfig * UMoviePipelineExecutorJob::GetPresetOrigin() const
```

Возвращает результат PresetOrigin.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает PresetOrigin.LoadSynchronous()
```

<a id="sym-512126"></a>

## UMoviePipelineExecutorJob::GetConfiguration

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 529 · function

```
UMoviePipelinePrimaryConfig * UMoviePipelineExecutorJob::GetConfiguration() const
```

AST · строки 529–532

```
531 Возвращает Configuration
```

<a id="sym-512127"></a>

## UMoviePipelineExecutorJob::SetConfiguration

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 535 · prototype

```
UE_API void UMoviePipelineExecutorJob::SetConfiguration(UMoviePipelinePrimaryConfig * InPreset)
```

[Разбор связанной реализации](symbols-0510.md#sym-509857)

<a id="sym-512128"></a>

## UMoviePipelineExecutorJob::GetConfigMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 539 · function

```
EMoviePipelineConfigMode UMoviePipelineExecutorJob::GetConfigMode() const
```

AST · строки 539–539

```
539 Возвращает ConfigMode
```

<a id="sym-512129"></a>

## UMoviePipelineExecutorJob::SetConfigMode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 548 · prototype

```
UE_API bool UMoviePipelineExecutorJob::SetConfigMode(EMoviePipelineConfigMode InConfigMode)
```

[Разбор связанной реализации](symbols-0510.md#sym-509862)

Комментарий исходника

```
Switches the active configuration mode on the job.
For Basic mode, lazily initializes the BasicConfig if it doesn't exist yet.
For Graph mode, requires a graph preset to already be assigned (returns false otherwise). See SetGraphPreset().
@return true if the mode was switched (or was already the requested mode), false if the switch was not possible.
```

<a id="sym-512130"></a>

## UMoviePipelineExecutorJob::IsUsingGraphConfiguration

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 554 · function

```
bool UMoviePipelineExecutorJob::IsUsingGraphConfiguration() const
```

Результат определяет оператор == для левого операнда ConfigMode и правого операнда EMoviePipelineConfigMode::Graph.

AST · строки 554–554

```
554 Возвращает ConfigMode == EMoviePipelineConfigMode::Graph
```

<a id="sym-512131"></a>

## UMoviePipelineExecutorJob::IsUsingBasicConfiguration

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 558 · function

```
bool UMoviePipelineExecutorJob::IsUsingBasicConfiguration() const
```

Результат определяет оператор == для левого операнда ConfigMode и правого операнда EMoviePipelineConfigMode::Basic.

AST · строки 558–558

```
558 Возвращает ConfigMode == EMoviePipelineConfigMode::Basic
```

<a id="sym-512132"></a>

## UMoviePipelineExecutorJob::GetBasicConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 566 · function

```
UMoviePipelineBasicConfig * UMoviePipelineExecutorJob::GetBasicConfig() const
```

AST · строки 566–566

```
566 Возвращает BasicConfig
```

<a id="sym-512133"></a>

## UMoviePipelineExecutorJob::SetupBasicConfiguration

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 573 · prototype

```
UE_API UMoviePipelineBasicConfig * UMoviePipelineExecutorJob::SetupBasicConfiguration()
```

[Разбор связанной реализации](symbols-0510.md#sym-509861)

Комментарий исходника

```
Sets up basic configuration mode for this job. Note that this will cause the job to switch over to
using the Basic configuration. Returns the created basic config object.
```

<a id="sym-512134"></a>

## UMoviePipelineExecutorJob::CanUseConsoleVariableOverrides

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 577 · prototype

```
UE_API bool UMoviePipelineExecutorJob::CanUseConsoleVariableOverrides() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509863)

Комментарий исходника

```
Returns true if console variable overrides can be used in the active configuration.
```

<a id="sym-512135"></a>

## UMoviePipelineExecutorJob::HasInitializedLegacyDefaults

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 584 · function

```
bool UMoviePipelineExecutorJob::HasInitializedLegacyDefaults() const
```

AST · строки 584–584

```
584 Возвращает bHasInitializedLegacyPresetDefaults
```

<a id="sym-512136"></a>

## UMoviePipelineExecutorJob::MarkLegacyPresetDefaultsAsInitialized

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 593 · function

```
void UMoviePipelineExecutorJob::MarkLegacyPresetDefaultsAsInitialized()
```

Выполняет присваивание bHasInitializedLegacyPresetDefaults из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 593–593

```
593 Записывает в bHasInitializedLegacyPresetDefaults значение true
```

<a id="sym-512137"></a>

## UMoviePipelineExecutorJob::GetGraphPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 601 · function

```
UMovieGraphConfig * UMoviePipelineExecutorJob::GetGraphPreset() const
```

Возвращает результат GraphPreset.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–604

```
603 Возвращает GraphPreset.LoadSynchronous()
```

<a id="sym-512138"></a>

## UMoviePipelineExecutorJob::SetGraphPreset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 614 · prototype

```
UE_API void UMoviePipelineExecutorJob::SetGraphPreset(const UMovieGraphConfig * InGraphPreset,const bool bUpdateVariableAssignments=true)
```

[Разбор связанной реализации](symbols-0510.md#sym-509853)

Комментарий исходника

```
Sets the graph-style preset that this job will use. Note that this will cause the graph to switch over to using
graph-style configuration if it is not already using it.

@param InGraphPreset - The graph preset to assign to the job.
@param bUpdateVariableAssignments - Set to false if variable assignments should NOT be automatically updated to reflect the graph preset being used. This is normally not what you want and should be used with caution.
```

<a id="sym-512139"></a>

## UMoviePipelineExecutorJob::SetSequence

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 617 · prototype

```
UE_API void UMoviePipelineExecutorJob::SetSequence(FSoftObjectPath InSequence)
```

[Разбор связанной реализации](symbols-0510.md#sym-509854)

<a id="sym-512140"></a>

## UMoviePipelineExecutorJob::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 619 · prototype

```
UMoviePipelineExecutorJob::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSequenceSet,UMoviePipelineExecutorJob * Job,ULevelSequence * Sequence)
```

Явное объявление · строки 619–619

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSequenceSet,UMoviePipelineExecutorJob * Job,ULevelSequence * Sequence). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-512141"></a>

## UMoviePipelineExecutorJob::OnSequenceSetEvent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 622 · prototype

```
UE_API FOnSequenceSet & UMoviePipelineExecutorJob::OnSequenceSetEvent()
```

[Разбор связанной реализации](symbols-0510.md#sym-509855)

Комментарий исходника

```
Retrieve multicast delegate for when a sequence is set.
```

<a id="sym-512142"></a>

## UMoviePipelineExecutorJob::GetOrCreateJobVariableAssignmentsForGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 639 · prototype

```
UE_API UMovieJobVariableAssignmentContainer * UMoviePipelineExecutorJob::GetOrCreateJobVariableAssignmentsForGraph(const UMovieGraphConfig * InGraph)
```

[Разбор связанной реализации](symbols-0510.md#sym-509856)

Комментарий исходника

```
This method will return you the object which contains variable overrides for the Primary Graph assigned to this job. You need to provide
a pointer to the exact graph you want (as the Primary Graph may contain sub-graphs, and those sub-graphs can have their own variables),
though this will be the same as GetGraphPreset() if you're not using any sub-graphs, or your variables only exist on the Primary graph.

If you want to override a variable on the primary graph but only for a specific shot, you should get the UMoviePipelineExecutorShot and
call that classes version of this function, except passing True for the extra boolean.  See comment on that function for more details.

@param InGraph - The graph asset to get the Job Override values for. Should be the graph the variables you want to edit are defined on,
which can either be the primary graph (GetGraphPreset()) or one of the sub-graphs it points to (as sub-graphs can contain their own
variables which are all shown at the top level job in the Editor UI).
@return A container object which holds a copy of the variables for the specified Graph Asset that can be used to override their values
on jobs without actually editing the default asset.
```

<a id="sym-512143"></a>

## UMoviePipelineExecutorJob::Serialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 643 · prototype

```
UE_API void UMoviePipelineExecutorJob::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0510.md#sym-509847)

Комментарий исходника

```
UObject Interface
```

<a id="sym-512144"></a>

## UMoviePipelineExecutorJob::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 645 · prototype

```
UE_API void UMoviePipelineExecutorJob::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509846)

<a id="sym-512145"></a>

## UMoviePipelineExecutorJob::PreSave

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 647 · prototype

```
UE_API void UMoviePipelineExecutorJob::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0510.md#sym-509848)

<a id="sym-512146"></a>

## UMoviePipelineExecutorJob::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 648 · prototype

```
UE_API void UMoviePipelineExecutorJob::PostLoad()
```

[Разбор связанной реализации](symbols-0510.md#sym-509849)

<a id="sym-512147"></a>

## UMoviePipelineExecutorJob::BeginDestroy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 649 · prototype

```
UE_API void UMoviePipelineExecutorJob::BeginDestroy()
```

[Разбор связанной реализации](symbols-0510.md#sym-509850)

<a id="sym-512148"></a>

## UMoviePipelineExecutorJob::GetGraphVariableAssignments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 659 · prototype

```
UE_API TArray<TObjectPtr<UMovieJobVariableAssignmentContainer>> & UMoviePipelineExecutorJob::GetGraphVariableAssignments(const bool bUpdateAssignments=true)
```

[Разбор связанной реализации](symbols-0510.md#sym-509851)

Комментарий исходника

```
Gets overrides on the variables in graph presets associated with this job. A job can have multiple graphs associated with it if the job's
assigned graph contains subgraphs. The job's graph and each subgraph will have an entry in the returned array.

The assignments are updated before they are returned. To opt-out of this, set bUpdateAssignments to false (generally not recommended unless
there is very specific behavior that is needed).
```

<a id="sym-512149"></a>

## UMoviePipelineExecutorJob::RefreshAllVariableAssignments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 662 · prototype

```
UE_API void UMoviePipelineExecutorJob::RefreshAllVariableAssignments()
```

[Разбор связанной реализации](symbols-0510.md#sym-509852)

Комментарий исходника

```
Refreshes the variable assignments associated with this job, both for the jobs's own graph preset and the associated shot graphs.
```

<a id="sym-512150"></a>

## UMoviePipelineExecutorJob::SetStatusMessage_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 666 · function

```
void UMoviePipelineExecutorJob::SetStatusMessage_Implementation(const FString & InMessage)
```

Выполняет присваивание StatusMessage из InMessage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 666–666

```
666 Записывает в StatusMessage значение InMessage
```

<a id="sym-512151"></a>

## UMoviePipelineExecutorJob::SetStatusProgress_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 667 · function

```
void UMoviePipelineExecutorJob::SetStatusProgress_Implementation(const float InProgress)
```

Выполняет присваивание StatusProgress из InProgress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 667–667

```
667 Записывает в StatusProgress значение InProgress
```

<a id="sym-512152"></a>

## UMoviePipelineExecutorJob::SetConsumed_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 668 · function

```
void UMoviePipelineExecutorJob::SetConsumed_Implementation(const bool bInConsumed)
```

Выполняет присваивание bIsConsumed из bInConsumed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 668–668

```
668 Записывает в bIsConsumed значение bInConsumed
```

<a id="sym-512153"></a>

## UMoviePipelineExecutorJob::GetStatusMessage_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 669 · function

```
FString UMoviePipelineExecutorJob::GetStatusMessage_Implementation() const
```

AST · строки 669–669

```
669 Возвращает StatusMessage
```

<a id="sym-512154"></a>

## UMoviePipelineExecutorJob::GetStatusProgress_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 670 · function

```
float UMoviePipelineExecutorJob::GetStatusProgress_Implementation() const
```

AST · строки 670–670

```
670 Возвращает StatusProgress
```

<a id="sym-512155"></a>

## UMoviePipelineExecutorJob::IsConsumed_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 671 · function

```
bool UMoviePipelineExecutorJob::IsConsumed_Implementation() const
```

AST · строки 671–671

```
671 Возвращает bIsConsumed
```

<a id="sym-512156"></a>

## UMoviePipelineExecutorJob::OnDuplicated_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 672 · prototype

```
UE_API void UMoviePipelineExecutorJob::OnDuplicated_Implementation()
```

[Разбор связанной реализации](symbols-0510.md#sym-509859)

<a id="sym-512157"></a>

## UMoviePipelineExecutorJob::SetIsEnabled_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 673 · function

```
void UMoviePipelineExecutorJob::SetIsEnabled_Implementation(const bool bInEnabled)
```

AST · строки 673–679

```
676 Вызывает Modify()
678 Записывает в bEnabled значение bInEnabled
```

<a id="sym-512158"></a>

## UMoviePipelineExecutorJob::IsEnabled_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 680 · function

```
bool UMoviePipelineExecutorJob::IsEnabled_Implementation() const
```

AST · строки 680–680

```
680 Возвращает bEnabled
```

<a id="sym-512159"></a>

## UMoviePipelineExecutorJob::OnGraphPreSave

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 683 · prototype

```
UE_API void UMoviePipelineExecutorJob::OnGraphPreSave(UObject * InObject,FObjectPreSaveContext InObjectPreSaveContext)
```

[Разбор связанной реализации](symbols-0510.md#sym-509860)

<a id="sym-512160"></a>

## UMoviePipelineQueue::UMoviePipelineQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 794 · prototype

```
UE_API UMoviePipelineQueue::UMoviePipelineQueue()
```

[Разбор связанной реализации](symbols-0510.md#sym-509837)

<a id="sym-512161"></a>

## UMoviePipelineQueue::AllocateNewJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 804 · prototype

```
UE_API UMoviePipelineExecutorJob * UMoviePipelineQueue::AllocateNewJob(TSubclassOf<UMoviePipelineExecutorJob> InJobType)
```

[Разбор связанной реализации](symbols-0510.md#sym-509838)

Комментарий исходника

```
Allocates a new Job in this Queue. The Queue owns the jobs for memory management purposes,
and this will handle that for you. 

@param InJobType	Specify the specific Job type that should be created. Custom Executors can use custom Job types to allow the user to provide more information.
@return	The created Executor job instance.
```

<a id="sym-512162"></a>

## UMoviePipelineQueue::DeleteJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 812 · prototype

```
UE_API void UMoviePipelineQueue::DeleteJob(UMoviePipelineExecutorJob * InJob)
```

[Разбор связанной реализации](symbols-0510.md#sym-509839)

Комментарий исходника

```
Deletes the specified job from the Queue. 

@param InJob	The job to look for and delete.
```

<a id="sym-512163"></a>

## UMoviePipelineQueue::DeleteAllJobs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 818 · prototype

```
UE_API void UMoviePipelineQueue::DeleteAllJobs()
```

[Разбор связанной реализации](symbols-0510.md#sym-509840)

Комментарий исходника

```
Delete all jobs from the Queue.
```

<a id="sym-512164"></a>

## UMoviePipelineQueue::DuplicateJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 827 · prototype

```
UE_API UMoviePipelineExecutorJob * UMoviePipelineQueue::DuplicateJob(UMoviePipelineExecutorJob * InJob)
```

[Разбор связанной реализации](symbols-0510.md#sym-509841)

Комментарий исходника

```
Duplicate the specific job and return the duplicate. Configurations are duplicated and not shared.

@param InJob	The job to look for to duplicate.
@return The duplicated instance or nullptr if a duplicate could not be made.
```

<a id="sym-512165"></a>

## UMoviePipelineQueue::GetJobs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 834 · function

```
TArray<UMoviePipelineExecutorJob * > UMoviePipelineQueue::GetJobs() const
```

AST · строки 834–837

```
836 Возвращает Jobs
```

<a id="sym-512166"></a>

## UMoviePipelineQueue::GetQueueOrigin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 844 · function

```
UMoviePipelineQueue * UMoviePipelineQueue::GetQueueOrigin() const
```

Возвращает результат QueueOrigin.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–844

```
844 Возвращает QueueOrigin.LoadSynchronous()
```

<a id="sym-512167"></a>

## UMoviePipelineQueue::SetQueueOrigin

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 850 · function

```
void UMoviePipelineQueue::SetQueueOrigin(UMoviePipelineQueue * InConfig)
```

Выполняет присваивание QueueOrigin из InConfig. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 850–850

```
850 Записывает в QueueOrigin значение InConfig
```

<a id="sym-512168"></a>

## UMoviePipelineQueue::CopyFrom

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 857 · prototype

```
UE_API UMoviePipelineQueue * UMoviePipelineQueue::CopyFrom(UMoviePipelineQueue * InQueue)
```

[Разбор связанной реализации](symbols-0510.md#sym-509842)

Комментарий исходника

```
Replace the contents of this queue with a copy of the contents from another queue. 
Returns a pointer to this queue if the copy was successful, else nullptr.
```

<a id="sym-512169"></a>

## UMoviePipelineQueue::SetJobIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 861 · prototype

```
UE_API void UMoviePipelineQueue::SetJobIndex(UMoviePipelineExecutorJob * InJob,int32 Index)
```

[Разбор связанной реализации](symbols-0510.md#sym-509843)

Комментарий исходника

```
Set the index of the given job
```

<a id="sym-512170"></a>

## UMoviePipelineQueue::IsDirty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 868 · function

```
bool UMoviePipelineQueue::IsDirty() const
```

AST · строки 868–868

```
868 Возвращает bIsDirty
```

<a id="sym-512171"></a>

## UMoviePipelineQueue::SetIsDirty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 876 · function

```
void UMoviePipelineQueue::SetIsDirty(const bool bNewDirtyState)
```

Выполняет присваивание bIsDirty из bNewDirtyState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 876–876

```
876 Записывает в bIsDirty значение bNewDirtyState
```

<a id="sym-512172"></a>

## UMoviePipelineQueue::GetQueueSerialNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 883 · function

```
uint32 UMoviePipelineQueue::GetQueueSerialNumber() const
```

AST · строки 883–886

```
885 Возвращает QueueSerialNumber
```

<a id="sym-512173"></a>

## UMoviePipelineQueue::InvalidateSerialNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 888 · function

```
void UMoviePipelineQueue::InvalidateSerialNumber()
```

AST · строки 888–891

```
890 Операция — QueueSerialNumber++
```

<a id="sym-512174"></a>

## UMoviePipelineQueue::PreSave

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 894 · prototype

```
UE_API void UMoviePipelineQueue::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0510.md#sym-509844)

Комментарий исходника

```
UObject Interface
```

<a id="sym-512175"></a>

## UMoviePipelineQueue::OnAnyObjectModified

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueue.h, строка 899 · prototype

```
UE_API void UMoviePipelineQueue::OnAnyObjectModified(UObject * InModifiedObject)
```

[Разбор связанной реализации](symbols-0510.md#sym-509845)

<a id="sym-512176"></a>

## UMoviePipelineQueueEngineSubsystem::UMoviePipelineQueueEngineSubsystem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueueEngineSubsystem.h, строка 30 · function

```
UMoviePipelineQueueEngineSubsystem::UMoviePipelineQueueEngineSubsystem()
```

AST · строки 30–35

```
32 Записывает в CurrentQueue значение CreateDefaultSubobject<UMoviePipelineQueue>("EngineMoviePipelineQueue")
33 Объявляет — const bool bRenderViewport = false;
34 Вызывает SetConfiguration(nullptr, bRenderViewport)
```

<a id="sym-512177"></a>

## UMoviePipelineQueueEngineSubsystem::GetQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueueEngineSubsystem.h, строка 39 · function

```
UMoviePipelineQueue * UMoviePipelineQueueEngineSubsystem::GetQueue() const
```

AST · строки 39–42

```
41 Возвращает CurrentQueue
```

<a id="sym-512178"></a>

## UMoviePipelineQueueEngineSubsystem::GetActiveExecutor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueueEngineSubsystem.h, строка 46 · function

```
UMoviePipelineExecutorBase * UMoviePipelineQueueEngineSubsystem::GetActiveExecutor() const
```

AST · строки 46–49

```
48 Возвращает ActiveExecutor
```

<a id="sym-512179"></a>

## UMoviePipelineQueueEngineSubsystem::RenderQueueWithExecutor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueueEngineSubsystem.h, строка 61 · prototype

```
UE_API UMoviePipelineExecutorBase * UMoviePipelineQueueEngineSubsystem::RenderQueueWithExecutor(TSubclassOf<UMoviePipelineExecutorBase> InExecutorType)
```

[Разбор связанной реализации](symbols-0510.md#sym-509881)

Комментарий исходника

```
Starts processing the current queue with the supplied executor class. This starts an async process which
may or may not run in a separate process (or on separate machines), determined by the executor implementation.
The executor should report progress for jobs depending on the implementation.

@param InExecutorType	A subclass of UMoviePipelineExecutorBase. An instance of this class is created and started.
@return A pointer to the instance of the class created. This instance will be kept alive by the Queue Subsystem
until it has finished (or been canceled). Register for progress reports and various callbacks on this instance.
```

<a id="sym-512180"></a>

## UMoviePipelineQueueEngineSubsystem::RenderQueueWithExecutorInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueueEngineSubsystem.h, строка 71 · prototype

```
UE_API void UMoviePipelineQueueEngineSubsystem::RenderQueueWithExecutorInstance(UMoviePipelineExecutorBase * InExecutor)
```

[Разбор связанной реализации](symbols-0510.md#sym-509882)

Комментарий исходника

```
Starts processing the current queue with the supplied executor. This starts an async process which
may or may not run in a separate process (or on separate machines), determined by the executor implementation.
The executor should report progress for jobs depending on the implementation.

@param InExecutor	Instance of a subclass of UMoviePipelineExecutorBase.
```

<a id="sym-512181"></a>

## UMoviePipelineQueueEngineSubsystem::IsRendering

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueueEngineSubsystem.h, строка 79 · function

```
bool UMoviePipelineQueueEngineSubsystem::IsRendering() const
```

AST · строки 79–82

```
81 Возвращает ActiveExecutor ? ActiveExecutor->IsRendering() : false
```

<a id="sym-512182"></a>

## UMoviePipelineQueueEngineSubsystem::SetConfiguration

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueueEngineSubsystem.h, строка 99 · prototype

```
UE_API void UMoviePipelineQueueEngineSubsystem::SetConfiguration(TSubclassOf<UMovieRenderDebugWidget> InProgressWidgetClass={},const bool bRenderPlayerViewport=false)
```

[Разбор связанной реализации](symbols-0510.md#sym-509887)

Комментарий исходника

```
Sets some advanced configuration options that are used only occasionally to have better control over integrating it into
your game/application. This applies to both RenderQueueWithExecutor(Instance) and the simplified RenderJob API. This persists
until you call it again with different settings, and needs to be called before the Render* functions.

@param ProgressWidget 		- Create a User Widget that inherits from UMovieRenderDebugWidget and it will be created. 
					  		  Passing nullptr will use the default widget, if you wish to hide the widget then create a
					  		  new widget which inherits from UMovieRenderDebugWidget and put nothing in it.
@param bRenderPlayerViewport  - If true, we will render the regular player viewport in addition to the off-screen MRQ render.
							  This is significantly performance heavy (doubles render times) but can be useful in the event
							  that you want to keep rendering the player viewport to better integrate the render into your
							  own application.
```

<a id="sym-512183"></a>

## UMoviePipelineQueueEngineSubsystem::AllocateJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueueEngineSubsystem.h, строка 115 · prototype

```
UE_API UMoviePipelineExecutorJob * UMoviePipelineQueueEngineSubsystem::AllocateJob(ULevelSequence * InSequence)
```

[Разбор связанной реализации](symbols-0510.md#sym-509884)

Комментарий исходника

```
Convenience function for creating a UMoviePipelineExecutorJob out of the given Level Sequence asset. The 
newly created job will be initialized to render on the current level, and will not have any default settings
added to it - instead you will need to call FindOrAddSettingByClass on the job's configuration to add
settings such as render passes (UMoviePipelineDeferredPassBase), output types (UMoviePipelineImageSequenceOutput_PNG),
and configure the output directory (UMoviePipelineOutputSetting). Once configuration is complete, register
a delegate to OnRenderFinished and then call RenderJob.

Calling this function will clear the internal queue, see RenderJob for more details.

Using this function while IsRendering() returns true will result in an exception being thrown and no attempt
being made to create the job.
```

<a id="sym-512184"></a>

## UMoviePipelineQueueEngineSubsystem::RenderJob

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueueEngineSubsystem.h, строка 129 · prototype

```
UE_API void UMoviePipelineQueueEngineSubsystem::RenderJob(UMoviePipelineExecutorJob * InJob)
```

[Разбор связанной реализации](symbols-0510.md#sym-509885)

Комментарий исходника

```
Convenience function for rendering the specified job. Calling this will render the specified job (if it was
allocated using AllocateJob) and then it will reset the queue once finished. If you need to render multiple 
jobs (in a queue) then you need to either implement the queue behavior yourself, or use 
GetQueue()->AllocateJob(...) instead and use the non-convenience functions.

Calling this function will clear the queue (after completion).

Using this function while IsRendering() returns true will result in an exception being thrown and no attempt
being made to render the job.
```

<a id="sym-512185"></a>

## UMoviePipelineQueueEngineSubsystem::OnExecutorFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueueEngineSubsystem.h, строка 146 · prototype

```
UE_API void UMoviePipelineQueueEngineSubsystem::OnExecutorFinished(UMoviePipelineExecutorBase * InPipelineExecutor,bool bSuccess)
```

[Разбор связанной реализации](symbols-0510.md#sym-509883)

Комментарий исходника

```
Called when the executor is finished so that we can release it and stop reporting IsRendering() == true.
```

<a id="sym-512186"></a>

## UMoviePipelineQueueEngineSubsystem::OnIndividualJobFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineQueueEngineSubsystem.h, строка 147 · prototype

```
UE_API void UMoviePipelineQueueEngineSubsystem::OnIndividualJobFinished(FMoviePipelineOutputData Results)
```

[Разбор связанной реализации](symbols-0510.md#sym-509886)

<a id="sym-512187"></a>

## UMoviePipelineRenderPass::Setup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 16 · function

```
void UMoviePipelineRenderPass::Setup(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

Передаёт управление SetupImpl с аргументами InPassInitSettings. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает SetupImpl(InPassInitSettings)
```

<a id="sym-512188"></a>

## UMoviePipelineRenderPass::Teardown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 21 · function

```
void UMoviePipelineRenderPass::Teardown()
```

AST · строки 21–25

```
23 Вызывает WaitUntilTasksComplete()
24 Вызывает TeardownImpl()
```

<a id="sym-512189"></a>

## UMoviePipelineRenderPass::OnFrameStart

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 28 · function

```
void UMoviePipelineRenderPass::OnFrameStart()
```

Передаёт управление OnFrameStartImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает OnFrameStartImpl()
```

<a id="sym-512190"></a>

## UMoviePipelineRenderPass::OnTileStart

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 34 · function

```
void UMoviePipelineRenderPass::OnTileStart(FIntPoint TileIndexes)
```

Передаёт управление OnTileStartImpl с аргументами TileIndexes. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает OnTileStartImpl(TileIndexes)
```

<a id="sym-512191"></a>

## UMoviePipelineRenderPass::OnTileEnd

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 38 · function

```
void UMoviePipelineRenderPass::OnTileEnd(FIntPoint TileIndexes)
```

Передаёт управление OnTileEndImpl с аргументами TileIndexes. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает OnTileEndImpl(TileIndexes)
```

<a id="sym-512192"></a>

## UMoviePipelineRenderPass::GatherOutputPasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 44 · function

```
void UMoviePipelineRenderPass::GatherOutputPasses(TArray<FMoviePipelinePassIdentifier> & ExpectedRenderPasses)
```

Передаёт управление GatherOutputPassesImpl с аргументами ExpectedRenderPasses. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает GatherOutputPassesImpl(ExpectedRenderPasses)
```

<a id="sym-512193"></a>

## UMoviePipelineRenderPass::RenderSample_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 50 · function

```
void UMoviePipelineRenderPass::RenderSample_GameThread(const FMoviePipelineRenderPassMetrics & InSampleState)
```

Передаёт управление RenderSample_GameThreadImpl с аргументами InSampleState. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает RenderSample_GameThreadImpl(InSampleState)
```

<a id="sym-512194"></a>

## UMoviePipelineRenderPass::IsAlphaInTonemapperRequired

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 56 · function

```
bool UMoviePipelineRenderPass::IsAlphaInTonemapperRequired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–59

```
58 Возвращает false
```

<a id="sym-512195"></a>

## UMoviePipelineRenderPass::NeedsFrameThrottle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 61 · function

```
bool UMoviePipelineRenderPass::NeedsFrameThrottle() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-512196"></a>

## UMoviePipelineRenderPass::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 65 · function

```
bool UMoviePipelineRenderPass::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-512197"></a>

## UMoviePipelineRenderPass::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 66 · function

```
bool UMoviePipelineRenderPass::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-512198"></a>

## UMoviePipelineRenderPass::GetCategoryText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 68 · function

```
FText UMoviePipelineRenderPass::GetCategoryText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "RenderingCategoryName_Text", "Rendering". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает NSLOCTEXT("MovieRenderPipeline", "RenderingCategoryName_Text", "Rendering")
```

<a id="sym-512199"></a>

## UMoviePipelineRenderPass::SetupImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 71 · function

```
void UMoviePipelineRenderPass::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-512200"></a>

## UMoviePipelineRenderPass::WaitUntilTasksComplete

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 72 · function

```
void UMoviePipelineRenderPass::WaitUntilTasksComplete()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-512201"></a>

## UMoviePipelineRenderPass::TeardownImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 73 · function

```
void UMoviePipelineRenderPass::TeardownImpl()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-512202"></a>

## UMoviePipelineRenderPass::OnFrameStartImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 74 · function

```
void UMoviePipelineRenderPass::OnFrameStartImpl()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-512203"></a>

## UMoviePipelineRenderPass::OnTileStartImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 75 · function

```
void UMoviePipelineRenderPass::OnTileStartImpl(FIntPoint TileIndexes)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-512204"></a>

## UMoviePipelineRenderPass::OnTileEndImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 76 · function

```
void UMoviePipelineRenderPass::OnTileEndImpl(FIntPoint TileIndexes)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-512205"></a>

## UMoviePipelineRenderPass::GatherOutputPassesImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 77 · function

```
void UMoviePipelineRenderPass::GatherOutputPassesImpl(TArray<FMoviePipelinePassIdentifier> & ExpectedRenderPasses)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-512206"></a>

## UMoviePipelineRenderPass::RenderSample_GameThreadImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineRenderPass.h, строка 78 · function

```
void UMoviePipelineRenderPass::RenderSample_GameThreadImpl(const FMoviePipelineRenderPassMetrics & InSampleState)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-512207"></a>

## UMoviePipelineSetting::UMoviePipelineSetting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 33 · prototype

```
UE_API UMoviePipelineSetting::UMoviePipelineSetting()
```

[Разбор связанной реализации](symbols-0510.md#sym-509898)

<a id="sym-512208"></a>

## UMoviePipelineSetting::OnMoviePipelineInitialized

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 39 · prototype

```
UE_API void UMoviePipelineSetting::OnMoviePipelineInitialized(UMoviePipeline * InPipeline)
```

[Разбор связанной реализации](symbols-0510.md#sym-509899)

Комментарий исходника

```
This is called once on a setting when the movie pipeline is first set up. If the setting
only exists as part of a shot override, it will be called once when the shot is initialized.
```

<a id="sym-512209"></a>

## UMoviePipelineSetting::OnMoviePipelineShutdown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 46 · function

```
void UMoviePipelineSetting::OnMoviePipelineShutdown(UMoviePipeline * InPipeline)
```

Передаёт управление TeardownForPipelineImpl с аргументами InPipeline. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает TeardownForPipelineImpl(InPipeline)
```

<a id="sym-512210"></a>

## UMoviePipelineSetting::OnSetupForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 53 · function

```
void UMoviePipelineSetting::OnSetupForShot(UMoviePipelineExecutorShot * InShot)
```

Передаёт управление OnSetupForShotImpl с аргументами InShot. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает OnSetupForShotImpl(InShot)
```

<a id="sym-512211"></a>

## UMoviePipelineSetting::OnTeardownForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 58 · function

```
void UMoviePipelineSetting::OnTeardownForShot(UMoviePipelineExecutorShot * InShot)
```

Передаёт управление OnTeardownForShotImpl с аргументами InShot. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает OnTeardownForShotImpl(InShot)
```

<a id="sym-512212"></a>

## UMoviePipelineSetting::BuildNewProcessCommandLineArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 67 · function

```
void UMoviePipelineSetting::BuildNewProcessCommandLineArgs(TArray<FString> & InOutUnrealURLParams,TArray<FString> & InOutCommandLineArgs,TArray<FString> & InOutDeviceProfileCvars,TArray<FString> & InOutExecCmds) const
```

Передаёт управление BuildNewProcessCommandLineArgsImpl с аргументами InOutUnrealURLParams, InOutCommandLineArgs, InOutDeviceProfileCvars, InOutExecCmds. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 67–67

```
67 Вызывает BuildNewProcessCommandLineArgsImpl(InOutUnrealURLParams, InOutCommandLineArgs, InOutDeviceProfileCvars, InOutExecCmds)
```

<a id="sym-512213"></a>

## UMoviePipelineSetting::ValidateState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 72 · function

```
void UMoviePipelineSetting::ValidateState()
```

Передаёт управление ValidateStateImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–72

```
72 Вызывает ValidateStateImpl()
```

<a id="sym-512214"></a>

## UMoviePipelineSetting::GetWorld

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 75 · prototype

```
UE_API UWorld * UMoviePipelineSetting::GetWorld() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509901)

Комментарий исходника

```
UObject Interface
```

<a id="sym-512215"></a>

## UMoviePipelineSetting::HasFinishedExporting

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 79 · function

```
bool UMoviePipelineSetting::HasFinishedExporting()
```

Возвращает результат HasFinishedExportingImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает HasFinishedExportingImpl()
```

<a id="sym-512216"></a>

## UMoviePipelineSetting::BeginExport

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 80 · function

```
void UMoviePipelineSetting::BeginExport()
```

Передаёт управление BeginExportImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает BeginExportImpl()
```

<a id="sym-512217"></a>

## UMoviePipelineSetting::UpdateTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 84 · function

```
void UMoviePipelineSetting::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-512218"></a>

## UMoviePipelineSetting::GetPipeline

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 87 · prototype

```
UE_API UMoviePipeline * UMoviePipelineSetting::GetPipeline() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509900)

<a id="sym-512219"></a>

## UMoviePipelineSetting::SetupForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 89 · function

```
void UMoviePipelineSetting::SetupForPipelineImpl(UMoviePipeline * InPipeline)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-512220"></a>

## UMoviePipelineSetting::TeardownForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 90 · function

```
void UMoviePipelineSetting::TeardownForPipelineImpl(UMoviePipeline * InPipeline)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-512221"></a>

## UMoviePipelineSetting::OnSetupForShotImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 91 · function

```
void UMoviePipelineSetting::OnSetupForShotImpl(UMoviePipelineExecutorShot * InShot)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-512222"></a>

## UMoviePipelineSetting::OnTeardownForShotImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 92 · function

```
void UMoviePipelineSetting::OnTeardownForShotImpl(UMoviePipelineExecutorShot * InShot)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-512223"></a>

## UMoviePipelineSetting::PostEditChangeProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 96 · prototype

```
UE_API void UMoviePipelineSetting::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0510.md#sym-509902)

<a id="sym-512224"></a>

## UMoviePipelineSetting::GetDisplayText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 99 · function

```
FText UMoviePipelineSetting::GetDisplayText() const
```

AST · строки 99–99

```
99 Возвращает this->GetClass()->GetDisplayNameText()
```

<a id="sym-512225"></a>

## UMoviePipelineSetting::GetCategoryText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 101 · function

```
FText UMoviePipelineSetting::GetCategoryText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "DefaultCategoryName_Text", "Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает NSLOCTEXT("MovieRenderPipeline", "DefaultCategoryName_Text", "Settings")
```

<a id="sym-512226"></a>

## UMoviePipelineSetting::GetFooterText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 104 · function

```
FText UMoviePipelineSetting::GetFooterText(UMoviePipelineExecutorJob * InJob) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает FText()
```

<a id="sym-512227"></a>

## UMoviePipelineSetting::CanBeDisabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 107 · function

```
bool UMoviePipelineSetting::CanBeDisabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–107

```
107 Возвращает true
```

<a id="sym-512228"></a>

## UMoviePipelineSetting::GetDisplayIcon

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 110 · function

```
const FSlateBrush * UMoviePipelineSetting::GetDisplayIcon()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 110–110

```
110 Возвращает nullptr
```

<a id="sym-512229"></a>

## UMoviePipelineSetting::GetDescriptionText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 113 · function

```
FText UMoviePipelineSetting::GetDescriptionText()
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает FText()
```

<a id="sym-512230"></a>

## UMoviePipelineSetting::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 116 · prototype

```
bool UMoviePipelineSetting::IsValidOnShots() const
```

Явное объявление · строки 116–116

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-512231"></a>

## UMoviePipelineSetting::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 118 · prototype

```
bool UMoviePipelineSetting::IsValidOnPrimary() const
```

Явное объявление · строки 118–118

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-512232"></a>

## UMoviePipelineSetting::IgnoreTransientFilters

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 124 · function

```
bool UMoviePipelineSetting::IgnoreTransientFilters() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–124

```
124 Возвращает false
```

<a id="sym-512233"></a>

## UMoviePipelineSetting::GetPriority

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 129 · function

```
int32 UMoviePipelineSetting::GetPriority() const
```

AST · строки 129–129

```
129 Возвращает 0
```

<a id="sym-512234"></a>

## UMoviePipelineSetting::GetValidationState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 133 · function

```
EMoviePipelineValidationState UMoviePipelineSetting::GetValidationState() const
```

AST · строки 133–133

```
133 Возвращает ValidationState
```

<a id="sym-512235"></a>

## UMoviePipelineSetting::ValidateStateImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 136 · function

```
void UMoviePipelineSetting::ValidateStateImpl()
```

AST · строки 136–136

```
136 Вызывает ValidationResults.Reset()
136 Записывает в ValidationState значение EMoviePipelineValidationState::Valid
```

<a id="sym-512236"></a>

## UMoviePipelineSetting::GetValidationResults

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 139 · prototype

```
UE_API TArray<FText> UMoviePipelineSetting::GetValidationResults() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509903)

Комментарий исходника

```
Get a human-readable text describing what validation errors (if any) the call to ValidateState() produced.
```

<a id="sym-512237"></a>

## UMoviePipelineSetting::GetFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 142 · function

```
void UMoviePipelineSetting::GetFormatArguments(FMoviePipelineFormatArgs & InOutFormatArgs) const
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-512238"></a>

## UMoviePipelineSetting::BuildNewProcessCommandLineArgsImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 145 · function

```
void UMoviePipelineSetting::BuildNewProcessCommandLineArgsImpl(TArray<FString> & InOutUnrealURLParams,TArray<FString> & InOutCommandLineArgs,TArray<FString> & InOutDeviceProfileCvars,TArray<FString> & InOutExecCmds) const
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-512239"></a>

## UMoviePipelineSetting::IsSolo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 148 · function

```
bool UMoviePipelineSetting::IsSolo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 148–148

```
148 Возвращает true
```

<a id="sym-512240"></a>

## UMoviePipelineSetting::IsEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 152 · function

```
bool UMoviePipelineSetting::IsEnabled() const
```

AST · строки 152–152

```
152 Возвращает bEnabled
```

<a id="sym-512241"></a>

## UMoviePipelineSetting::SetIsEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 154 · function

```
void UMoviePipelineSetting::SetIsEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–154

```
154 Записывает в bEnabled значение bInEnabled
```

<a id="sym-512242"></a>

## UMoviePipelineSetting::HasFinishedExportingImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 157 · function

```
bool UMoviePipelineSetting::HasFinishedExportingImpl()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 157–157

```
157 Возвращает true
```

<a id="sym-512243"></a>

## UMoviePipelineSetting::BeginExportImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSetting.h, строка 159 · function

```
void UMoviePipelineSetting::BeginExportImpl()
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-512244"></a>

## UMoviePipelineSetting_BlueprintBase::UMoviePipelineSetting_BlueprintBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 23 · function

```
UMoviePipelineSetting_BlueprintBase::UMoviePipelineSetting_BlueprintBase()
```

AST · строки 23–29

```
25 Записывает в CategoryText значение NSLOCTEXT("MovieRenderPipelineBP", "DefaultCategoryName_Text", "Custom Settings")
26 Записывает в bIsValidOnPrimary значение true
27 Записывает в bIsValidOnShots значение true
28 Записывает в bCanBeDisabled значение true
```

<a id="sym-512245"></a>

## UMoviePipelineSetting_BlueprintBase::SetupForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 32 · function

```
void UMoviePipelineSetting_BlueprintBase::SetupForPipelineImpl(UMoviePipeline * InPipeline)
```

AST · строки 32–36

```
34 Вызывает ReceiveSetupForPipelineImpl(InPipeline)
35 Вызывает FCoreDelegates::OnBeginFrame.AddUObject(this, &UMoviePipelineSetting_BlueprintBase::OnEngineTickBeginFrame)
```

<a id="sym-512246"></a>

## UMoviePipelineSetting_BlueprintBase::ReceiveSetupForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 39 · prototype

```
UE_API void UMoviePipelineSetting_BlueprintBase::ReceiveSetupForPipelineImpl(UMoviePipeline * InPipeline)
```

Явное объявление · строки 39–39

```
39 Объявляет событие UMoviePipelineSetting_BlueprintBase::ReceiveSetupForPipelineImpl для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-512247"></a>

## UMoviePipelineSetting_BlueprintBase::TeardownForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 42 · function

```
void UMoviePipelineSetting_BlueprintBase::TeardownForPipelineImpl(UMoviePipeline * InPipeline)
```

AST · строки 42–46

```
44 Вызывает FCoreDelegates::OnBeginFrame.RemoveAll(this)
45 Вызывает ReceiveTeardownForPipelineImpl(InPipeline)
```

<a id="sym-512248"></a>

## UMoviePipelineSetting_BlueprintBase::ReceiveTeardownForPipelineImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 49 · prototype

```
UE_API void UMoviePipelineSetting_BlueprintBase::ReceiveTeardownForPipelineImpl(UMoviePipeline * InPipeline)
```

Явное объявление · строки 49–49

```
49 Объявляет событие UMoviePipelineSetting_BlueprintBase::ReceiveTeardownForPipelineImpl для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-512249"></a>

## UMoviePipelineSetting_BlueprintBase::GetFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 52 · function

```
void UMoviePipelineSetting_BlueprintBase::GetFormatArguments(FMoviePipelineFormatArgs & InOutFormatArgs) const
```

AST · строки 52–52

```
52 Записывает в InOutFormatArgs значение ReceiveGetFormatArguments(InOutFormatArgs)
```

<a id="sym-512250"></a>

## UMoviePipelineSetting_BlueprintBase::ReceiveGetFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 54 · prototype

```
UE_API FMoviePipelineFormatArgs UMoviePipelineSetting_BlueprintBase::ReceiveGetFormatArguments(FMoviePipelineFormatArgs & InOutFormatArgs) const
```

Явное объявление · строки 54–54

```
54 Событие UMoviePipelineSetting_BlueprintBase::ReceiveGetFormatArguments допускает переопределение в Blueprint. Нативная точка реализации — ReceiveGetFormatArguments_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0513.md#sym-512251)

<a id="sym-512251"></a>

## UMoviePipelineSetting_BlueprintBase::ReceiveGetFormatArguments_Implementation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 56 · function

```
FMoviePipelineFormatArgs UMoviePipelineSetting_BlueprintBase::ReceiveGetFormatArguments_Implementation(FMoviePipelineFormatArgs & InOutFormatArgs) const
```

AST · строки 56–56

```
56 Возвращает InOutFormatArgs
```

<a id="sym-512252"></a>

## UMoviePipelineSetting_BlueprintBase::OnEngineTickBeginFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 60 · prototype

```
UE_API void UMoviePipelineSetting_BlueprintBase::OnEngineTickBeginFrame()
```

Явное объявление · строки 60–60

```
60 Объявляет событие UMoviePipelineSetting_BlueprintBase::OnEngineTickBeginFrame для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-512253"></a>

## UMoviePipelineSetting_BlueprintBase::GetCategoryText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 65 · function

```
FText UMoviePipelineSetting_BlueprintBase::GetCategoryText() const
```

AST · строки 65–65

```
65 Возвращает CategoryText
```

<a id="sym-512254"></a>

## UMoviePipelineSetting_BlueprintBase::GetFooterText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 68 · function

```
FText UMoviePipelineSetting_BlueprintBase::GetFooterText(UMoviePipelineExecutorJob * InJob) const
```

Возвращает результат ReceiveGetFooterText с аргументами InJob. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает ReceiveGetFooterText(InJob)
```

<a id="sym-512255"></a>

## UMoviePipelineSetting_BlueprintBase::ReceiveGetFooterText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 70 · prototype

```
UE_API FText UMoviePipelineSetting_BlueprintBase::ReceiveGetFooterText(UMoviePipelineExecutorJob * InJob) const
```

Явное объявление · строки 70–70

```
70 Объявляет событие UMoviePipelineSetting_BlueprintBase::ReceiveGetFooterText для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-512256"></a>

## UMoviePipelineSetting_BlueprintBase::CanBeDisabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 72 · function

```
bool UMoviePipelineSetting_BlueprintBase::CanBeDisabled() const
```

AST · строки 72–72

```
72 Возвращает bCanBeDisabled
```

<a id="sym-512257"></a>

## UMoviePipelineSetting_BlueprintBase::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 74 · function

```
bool UMoviePipelineSetting_BlueprintBase::IsValidOnPrimary() const
```

AST · строки 74–74

```
74 Возвращает bIsValidOnPrimary
```

<a id="sym-512258"></a>

## UMoviePipelineSetting_BlueprintBase::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 75 · function

```
bool UMoviePipelineSetting_BlueprintBase::IsValidOnShots() const
```

AST · строки 75–75

```
75 Возвращает bIsValidOnShots
```

<a id="sym-512259"></a>

## UMoviePipelineSetting_BlueprintBase::PostLoad

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSettingBlueprintBase.h, строка 77 · prototype

```
UE_API void UMoviePipelineSetting_BlueprintBase::PostLoad()
```

[Разбор связанной реализации](symbols-0510.md#sym-509904)

<a id="sym-512260"></a>

## UMoviePipelineShotConfig::UMoviePipelineShotConfig

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineShotConfig.h, строка 18 · function

```
UMoviePipelineShotConfig::UMoviePipelineShotConfig()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-512261"></a>

## UMoviePipelineShotConfig::CanSettingBeAdded

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineShotConfig.h, строка 24 · function

```
bool UMoviePipelineShotConfig::CanSettingBeAdded(const UMoviePipelineSetting * InSetting) const
```

AST · строки 24–28

```
26 Вызывает check(InSetting)
27 Возвращает InSetting->IsValidOnShots()
```

<a id="sym-512262"></a>

## FMoviePipelineSurfaceReader::FMoviePipelineSurfaceReader

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 25 · prototype

```
UE_API FMoviePipelineSurfaceReader::FMoviePipelineSurfaceReader(EPixelFormat InPixelFormat,bool bInInvertAlpha)
```

[Разбор связанной реализации](symbols-0510.md#sym-509905)

Комментарий исходника

```
Construct a surface reader with the given pixel format and size. This will be the output specification.
```

<a id="sym-512263"></a>

## FMoviePipelineSurfaceReader::~FMoviePipelineSurfaceReader

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 27 · prototype

```
UE_API FMoviePipelineSurfaceReader::~FMoviePipelineSurfaceReader()
```

[Разбор связанной реализации](symbols-0510.md#sym-509906)

<a id="sym-512264"></a>

## FMoviePipelineSurfaceReader::Initialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 30 · prototype

```
UE_API void FMoviePipelineSurfaceReader::Initialize()
```

[Разбор связанной реализации](symbols-0510.md#sym-509907)

Комментарий исходника

```
Initialize this reader so that it can be waited on.
```

<a id="sym-512265"></a>

## FMoviePipelineSurfaceReader::BlockUntilAvailable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 33 · prototype

```
UE_API void FMoviePipelineSurfaceReader::BlockUntilAvailable()
```

[Разбор связанной реализации](symbols-0510.md#sym-509910)

Комментарий исходника

```
Wait until this surface is available for reuse. Used to stall if we've run out of available surfaces.
```

<a id="sym-512266"></a>

## FMoviePipelineSurfaceReader::Reset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 39 · prototype

```
UE_API void FMoviePipelineSurfaceReader::Reset()
```

[Разбор связанной реализации](symbols-0510.md#sym-509911)

Комментарий исходника

```
Safely resets the state of the wait event. When doing latent surface reading sometimes we may want to just
bail on reading a given frame. Should only be performed after flushing rendering commands.
```

<a id="sym-512267"></a>

## FMoviePipelineSurfaceReader::WasEverQueued

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 41 · function

```
bool FMoviePipelineSurfaceReader::WasEverQueued() const
```

AST · строки 41–41

```
41 Возвращает bQueuedForCapture
```

<a id="sym-512268"></a>

## FMoviePipelineSurfaceReader::IsAvailable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 42 · function

```
bool FMoviePipelineSurfaceReader::IsAvailable() const
```

Результат определяет оператор == для левого операнда AvailableEvent и правого операнда nullptr.

AST · строки 42–42

```
42 Возвращает AvailableEvent == nullptr
```

<a id="sym-512269"></a>

## FMoviePipelineSurfaceReader::ResolveSampleToReadbackTexture_RenderThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 47 · prototype

```
UE_API void FMoviePipelineSurfaceReader::ResolveSampleToReadbackTexture_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureRHIRef & SourceSurfaceSample)
```

[Разбор связанной реализации](symbols-0510.md#sym-509912)

Комментарий исходника

```
Issues a command to the GPU to copy the given SourceSurfaceSample to our local ReadbackTexture for this surface.
```

<a id="sym-512270"></a>

## FMoviePipelineSurfaceReader::ResolveSampleToReadbackTexture_RenderThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 50 · function

```
void FMoviePipelineSurfaceReader::ResolveSampleToReadbackTexture_RenderThread(const FTextureRHIRef & SourceSurfaceSample)
```

AST · строки 50–53

```
52 Вызывает ResolveSampleToReadbackTexture_RenderThread(FRHICommandListImmediate::Get(), SourceSurfaceSample)
```

<a id="sym-512271"></a>

## FMoviePipelineSurfaceReader::CopyReadbackTexture_RenderThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 58 · prototype

```
UE_API void FMoviePipelineSurfaceReader::CopyReadbackTexture_RenderThread(FRHICommandListImmediate & RHICmdList,TUniqueFunction<void (TUniquePtr<FImagePixelData> &&)> && InFunctionCallback,TSharedPtr<FImagePixelDataPayload,ESPMode::ThreadSafe> InFramePayload)
```

[Разбор связанной реализации](symbols-0510.md#sym-509913)

Комментарий исходника

```
Maps the ReadbackTexture to the CPU (which should have been resolved to before this point) and copies the data over.
```

<a id="sym-512272"></a>

## FMoviePipelineSurfaceReader::CopyReadbackTexture_RenderThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 61 · function

```
void FMoviePipelineSurfaceReader::CopyReadbackTexture_RenderThread(TUniqueFunction<void (TUniquePtr<FImagePixelData> &&)> && InFunctionCallback,TSharedPtr<FImagePixelDataPayload,ESPMode::ThreadSafe> InFramePayload)
```

AST · строки 61–64

```
63 Вызывает CopyReadbackTexture_RenderThread(FRHICommandListImmediate::Get(), MoveTemp(InFunctionCallback), InFramePayload)
```

<a id="sym-512273"></a>

## FMoviePipelineSurfaceReader::ResizeImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 69 · prototype

```
UE_API void FMoviePipelineSurfaceReader::ResizeImpl(uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-0510.md#sym-509908)

Комментарий исходника

```
Set up this surface to the specified width/height
```

<a id="sym-512274"></a>

## FMoviePipelineSurfaceQueue::FMoviePipelineSurfaceQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 91 · prototype

```
UE_API FMoviePipelineSurfaceQueue::FMoviePipelineSurfaceQueue(FIntPoint InSurfaceSize,EPixelFormat InPixelFormat,uint32 InNumSurfaces,bool bInInvertAlpha)
```

[Разбор связанной реализации](symbols-0510.md#sym-509914)

<a id="sym-512275"></a>

## FMoviePipelineSurfaceQueue::~FMoviePipelineSurfaceQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 92 · prototype

```
UE_API FMoviePipelineSurfaceQueue::~FMoviePipelineSurfaceQueue()
```

[Разбор связанной реализации](symbols-0510.md#sym-509915)

<a id="sym-512276"></a>

## FMoviePipelineSurfaceQueue::FMoviePipelineSurfaceQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 95 · prototype

```
FMoviePipelineSurfaceQueue::FMoviePipelineSurfaceQueue(FMoviePipelineSurfaceQueue &&)
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-512277"></a>

## FMoviePipelineSurfaceQueue::operator =

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 96 · prototype

```
FMoviePipelineSurfaceQueue & FMoviePipelineSurfaceQueue::operator =(FMoviePipelineSurfaceQueue &&)
```

Явное объявление · строки 96–96

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-512278"></a>

## FMoviePipelineSurfaceQueue::FMoviePipelineSurfaceQueue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 99 · prototype

```
FMoviePipelineSurfaceQueue::FMoviePipelineSurfaceQueue(const FMoviePipelineSurfaceQueue &)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-512279"></a>

## FMoviePipelineSurfaceQueue::operator =

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 100 · prototype

```
FMoviePipelineSurfaceQueue & FMoviePipelineSurfaceQueue::operator =(const FMoviePipelineSurfaceQueue &)
```

Явное объявление · строки 100–100

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-512280"></a>

## FMoviePipelineSurfaceQueue::OnRenderTargetReady_RenderThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 103 · prototype

```
UE_API void FMoviePipelineSurfaceQueue::OnRenderTargetReady_RenderThread(const FTextureRHIRef InRenderTarget,TSharedRef<FImagePixelDataPayload,ESPMode::ThreadSafe> InPayload,TUniqueFunction<void (TUniquePtr<FImagePixelData> &&)> && InFunctionCallback)
```

[Разбор связанной реализации](symbols-0510.md#sym-509921)

<a id="sym-512281"></a>

## FMoviePipelineSurfaceQueue::BlockUntilAnyAvailable

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 105 · prototype

```
UE_API void FMoviePipelineSurfaceQueue::BlockUntilAnyAvailable()
```

[Разбор связанной реализации](symbols-0510.md#sym-509916)

<a id="sym-512282"></a>

## FMoviePipelineSurfaceQueue::Shutdown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 106 · prototype

```
UE_API void FMoviePipelineSurfaceQueue::Shutdown()
```

[Разбор связанной реализации](symbols-0510.md#sym-509917)

<a id="sym-512283"></a>

## FMoviePipelineSurfaceQueue::UpdateLastUsedFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 109 · prototype

```
UE_API void FMoviePipelineSurfaceQueue::UpdateLastUsedFrame()
```

[Разбор связанной реализации](symbols-0510.md#sym-509919)

Комментарий исходника

```
Updates the stored last used frame to be the current frame
```

<a id="sym-512284"></a>

## FMoviePipelineSurfaceQueue::IsStale

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 112 · prototype

```
UE_API bool FMoviePipelineSurfaceQueue::IsStale() const
```

[Разбор связанной реализации](symbols-0510.md#sym-509920)

Комментарий исходника

```
Returns true if the amount of frames between the current frame and the last used frame is greater than a specific threshold
```

<a id="sym-512285"></a>

## FMoviePipelineSurfaceQueue::FResolveSurface::UE_NONCOPYABLE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 117 · prototype

```
FMoviePipelineSurfaceQueue::FResolveSurface::UE_NONCOPYABLE(FResolveSurface)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-512286"></a>

## FMoviePipelineSurfaceQueue::FResolveSurface::FResolveSurface

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineSurfaceReader.h, строка 119 · function

```
FMoviePipelineSurfaceQueue::FResolveSurface::FResolveSurface(const EPixelFormat InPixelFormat,const FIntPoint InSurfaceSize,const bool bInInvertAlpha)
```

AST · строки 119–123

```
120 Инициализирует — : Surface(new FMoviePipelineSurfaceReader(InPixelFormat, bInInvertAlpha))
122 Вызывает Surface->ResizeImpl(InSurfaceSize.X, InSurfaceSize.Y)
```

<a id="sym-512287"></a>

## FMoviePipelineEndShotRenderTelemetryContext::MergeRenderPassTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineTelemetry.h, строка 28 · prototype

```
UE_API void FMoviePipelineEndShotRenderTelemetryContext::MergeRenderPassTelemetry(const FMoviePipelineEndShotRenderTelemetryContext & InTelemetry)
```

[Разбор связанной реализации](symbols-0510.md#sym-509922)

Комментарий исходника

```
Merges in relevant properties within InTelemetry into this context instance.
```

<a id="sym-512288"></a>

## FMoviePipelineTelemetry::SendRendersRequestedTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineTelemetry.h, строка 100 · prototype

```
UE_API void FMoviePipelineTelemetry::SendRendersRequestedTelemetry(const bool bIsLocal,TArray<UMoviePipelineExecutorJob * > && InJobs)
```

[Разбор связанной реализации](symbols-0510.md#sym-509923)

Комментарий исходника

```
Sends out telemetry that captures queue-level information. Called by either MRQ or MRG, not Quick Render.
```

<a id="sym-512289"></a>

## FMoviePipelineTelemetry::SendQuickRenderRequestedTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineTelemetry.h, строка 103 · prototype

```
UE_API void FMoviePipelineTelemetry::SendQuickRenderRequestedTelemetry(const EMovieGraphQuickRenderMode QuickRenderMode)
```

[Разбор связанной реализации](symbols-0510.md#sym-509924)

Комментарий исходника

```
Sends out telemetry that captures Quick Render information for the provided mode.
```

<a id="sym-512290"></a>

## FMoviePipelineTelemetry::SendBeginShotRenderTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineTelemetry.h, строка 106 · prototype

```
UE_API void FMoviePipelineTelemetry::SendBeginShotRenderTelemetry(const FMoviePipelineBeginShotRenderTelemetryContext & InContext)
```

[Разбор связанной реализации](symbols-0510.md#sym-509925)

Комментарий исходника

```
Sends out telemetry that includes information about the shot being rendered (the type of rendering being done, which types of settings/nodes are being used, etc).
```

<a id="sym-512291"></a>

## FMoviePipelineTelemetry::SendEndShotRenderTelemetry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineTelemetry.h, строка 109 · prototype

```
UE_API void FMoviePipelineTelemetry::SendEndShotRenderTelemetry(const FMoviePipelineEndShotRenderTelemetryContext & InContext)
```

[Разбор связанной реализации](symbols-0510.md#sym-509926)

Комментарий исходника

```
Sends out telemetry that indicates whether the shot was rendered successfully.
```

<a id="sym-512292"></a>

## FMoviePipelineTelemetry::GetSessionType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineTelemetry.h, строка 116 · prototype

```
UE_API FString FMoviePipelineTelemetry::GetSessionType()
```

[Разбор связанной реализации](symbols-0510.md#sym-509927)

Комментарий исходника

```
Gets the current session type (Editor, DashGame, Shipping).
```

<a id="sym-512293"></a>

## FMoviePipelineTelemetry::GatherShotRenderTelemetryForGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineTelemetry.h, строка 119 · prototype

```
UE_API FMoviePipelineShotRenderTelemetry FMoviePipelineTelemetry::GatherShotRenderTelemetryForGraph(const UMoviePipelineExecutorShot * InShot,UMovieGraphEvaluatedConfig * InEvaluatedConfig,const bool bIsBasicConfig)
```

[Разбор связанной реализации](symbols-0510.md#sym-509928)

Комментарий исходника

```
Returns a populated telemetry object for the shot and graph that's specified.
```

<a id="sym-512294"></a>

## FMoviePipelineTelemetry::GatherShotRenderTelemetryForLegacy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineTelemetry.h, строка 122 · prototype

```
UE_API FMoviePipelineShotRenderTelemetry FMoviePipelineTelemetry::GatherShotRenderTelemetryForLegacy(UMoviePipelineExecutorShot * InShot)
```

[Разбор связанной реализации](symbols-0510.md#sym-509930)

Комментарий исходника

```
Returns a populated telemetry object for the shot that's specified. For use with the legacy system, not the graph.
```

<a id="sym-512295"></a>

## MoviePipeline::FindCurrentWorld

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 26 · function

```
UWorld * MoviePipeline::FindCurrentWorld()
```

AST с фрагментами · строки 26–48

```
28 Объявляет — UWorld* World = nullptr;
29 Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
31   Если (WorldContext.WorldType == EWorldType::Game)
33     Записывает в World значение WorldContext.World()
35   Ветка препроцессора — #if WITH_EDITOR
36     Объявляет — else if (GIsEditor && WorldContext.WorldType == EWorldType::PIE)
38     Записывает в World значение WorldContext.World()
39     Если (World)
41       Возвращает World
47 Возвращает World
```

<a id="sym-512296"></a>

## MoviePipeline::GetPassCompositeData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 50 · prototype

```
void MoviePipeline::GetPassCompositeData(FMoviePipelineMergerOutputFrame * InMergedOutputFrame,TArray<MoviePipeline::FCompositePassInfo> & OutCompositedPasses)
```

[Разбор связанной реализации](symbols-0510.md#sym-509939)

<a id="sym-512297"></a>

## UE::MovieRenderPipeline::FindMoviePipelineSettingClasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 194 · prototype

```
TArray<UClass * > UE::MovieRenderPipeline::FindMoviePipelineSettingClasses(UClass * InBaseClass,const bool bIncludeBlueprints=true)
```

[Разбор связанной реализации](symbols-0510.md#sym-509934)

Комментарий исходника

```
Finds UMoviePipelineSetting classes declared in the project using the asset registry, potentially including blueprint implemented classes.
```

<a id="sym-512298"></a>

## UE::MovieRenderPipeline::GetEffectiveAntiAliasingMethod

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 196 · prototype

```
EAntiAliasingMethod UE::MovieRenderPipeline::GetEffectiveAntiAliasingMethod(bool bOverride,EAntiAliasingMethod OverrideMethod)
```

[Разбор связанной реализации](symbols-0510.md#sym-509935)

Комментарий исходника

```
Anti-aliasing is defined as a Project Setting, and then MRG can optionally override it. Utility function for getting the project setting and optionally applying the MRQ override to the return value.
```

<a id="sym-512299"></a>

## UE::MovieRenderPipeline::GetEffectiveAntiAliasingMethod

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 198 · prototype

```
EAntiAliasingMethod UE::MovieRenderPipeline::GetEffectiveAntiAliasingMethod(const UMoviePipelineAntiAliasingSetting * InSetting)
```

[Разбор связанной реализации](symbols-0510.md#sym-509936)

Комментарий исходника

```
Anti-aliasing is defined as a Project Setting, and then MRQ can optionally override it. Utility function for getting the project setting and optionally applying the MRQ override to the return value.
```

<a id="sym-512300"></a>

## UE::MovieRenderPipeline::GetRendererFrameCount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 201 · prototype

```
uint64 UE::MovieRenderPipeline::GetRendererFrameCount()
```

[Разбор связанной реализации](symbols-0510.md#sym-509937)

<a id="sym-512301"></a>

## UE::MovieRenderPipeline::UpdateSceneViewForShowFlags

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 208 · prototype

```
void UE::MovieRenderPipeline::UpdateSceneViewForShowFlags(FSceneView * View)
```

[Разбор связанной реализации](symbols-0510.md#sym-509938)

Комментарий исходника

```
Updates the provided scene view in accordance with the show flags that are currently set (eg, changes the specular override color if
the OverrideDiffuseAndSpecular show flag is set). The show flags that are looked at here are usually the ones that are set when the
view mode index is changed.
```

<a id="sym-512302"></a>

## UE::MoviePipeline::GetAlphaOutputOverride

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 214 · prototype

```
bool UE::MoviePipeline::GetAlphaOutputOverride()
```

[Разбор связанной реализации](symbols-0510.md#sym-509955)

Комментарий исходника

```
Get the value of the MovieRenderPipeline.AlphaOutputOverride console variable.
```

<a id="sym-512303"></a>

## UE::MoviePipeline::ConformOutputFormatStringToken

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 215 · prototype

```
void UE::MoviePipeline::ConformOutputFormatStringToken(FString & InOutFilenameFormatString,const FStringView InToken,const FName & InNodeName,const FName & InBranchName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509956)

<a id="sym-512304"></a>

## UE::MoviePipeline::ValidateOutputFormatString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 216 · prototype

```
void UE::MoviePipeline::ValidateOutputFormatString(FString & InOutFilenameFormatString,const bool bTestRenderPass,const bool bTestFrameNumber,const bool bIncludeCameraName=false)
```

[Разбор связанной реализации](symbols-0510.md#sym-509957)

<a id="sym-512305"></a>

## UE::MoviePipeline::RemoveFrameNumberFormatStrings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 217 · prototype

```
void UE::MoviePipeline::RemoveFrameNumberFormatStrings(FString & InOutFilenameFormatString,const bool bIncludeShots)
```

[Разбор связанной реализации](symbols-0510.md#sym-509959)

<a id="sym-512306"></a>

## UE::MoviePipeline::DeduplicateNameArray

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 219 · prototype

```
void UE::MoviePipeline::DeduplicateNameArray(TArray<FString> & InOutNames)
```

[Разбор связанной реализации](symbols-0510.md#sym-509958)

Комментарий исходника

```
De-duplicates the provided array of strings by appending (1), (2), etc to the end of duplicates.
```

<a id="sym-512307"></a>

## UE::MoviePipeline::GetJobAuthor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 221 · prototype

```
FString UE::MoviePipeline::GetJobAuthor(const UMoviePipelineExecutorJob * InJob)
```

[Разбор связанной реализации](symbols-0510.md#sym-509960)

<a id="sym-512308"></a>

## UE::MoviePipeline::GetSharedFormatArguments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 222 · prototype

```
void UE::MoviePipeline::GetSharedFormatArguments(TMap<FString,FString> & InFilenameArguments,TMap<FString,FString> & InFileMetadata,const FDateTime & InDateTime,const int32 InVersionNumber,const UMoviePipelineExecutorJob * InJob,const FTimespan & InInitializationTimeOffset=FTimespan ())
```

[Разбор связанной реализации](symbols-0510.md#sym-509961)

<a id="sym-512309"></a>

## UE::MoviePipeline::GetHardwareUsageMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 223 · prototype

```
void UE::MoviePipeline::GetHardwareUsageMetadata(TMap<FString,FString> & InFileMetadata,const FString & InOutputDir)
```

[Разбор связанной реализации](symbols-0510.md#sym-509964)

<a id="sym-512310"></a>

## UE::MoviePipeline::GetDiagnosticMetadata

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 224 · prototype

```
void UE::MoviePipeline::GetDiagnosticMetadata(TMap<FString,FString> & InFileMetadata,const bool bIsGraph)
```

[Разбор связанной реализации](symbols-0510.md#sym-509962)

<a id="sym-512311"></a>

## UE::MoviePipeline::GetMetadataFromCineCamera

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 225 · prototype

```
void UE::MoviePipeline::GetMetadataFromCineCamera(UCineCameraComponent * InComponent,const FString & InPrefix,TMap<FString,FString> & InOutMetadata)
```

[Разбор связанной реализации](symbols-0510.md#sym-509966)

<a id="sym-512312"></a>

## UE::MoviePipeline::GetMetadataFromCineCamera

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 226 · prototype

```
void UE::MoviePipeline::GetMetadataFromCineCamera(UCineCameraComponent * InComponent,const FString & InCameraName,const FString & InRenderPassName,TMap<FString,FString> & InOutMetadata)
```

[Разбор связанной реализации](symbols-0510.md#sym-509965)

<a id="sym-512313"></a>

## UE::MoviePipeline::GetMetadataFromCameraLocRot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 227 · prototype

```
void UE::MoviePipeline::GetMetadataFromCameraLocRot(const FString & InCameraName,const FString & InRenderPassName,const FVector & InCurLoc,const FRotator & InCurRot,const FVector & InPrevLoc,const FRotator & InPrevRot,TMap<FString,FString> & InOutMetadata)
```

[Разбор связанной реализации](symbols-0510.md#sym-509967)

<a id="sym-512314"></a>

## UE::MoviePipeline::GetMetadataFromCameraLocRot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 228 · prototype

```
void UE::MoviePipeline::GetMetadataFromCameraLocRot(const FVector & InCurLoc,const FRotator & InCurRot,const FVector & InPrevLoc,const FRotator & InPrevRot,const FString & InPrefix,TMap<FString,FString> & InOutMetadata)
```

[Разбор связанной реализации](symbols-0510.md#sym-509968)

<a id="sym-512315"></a>

## UE::MoviePipeline::GetRenderPassMetrics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 230 · prototype

```
FMoviePipelineRenderPassMetrics UE::MoviePipeline::GetRenderPassMetrics(UMoviePipelinePrimaryConfig * InPrimaryConfig,UMoviePipelineExecutorShot * InPipelineExecutorShot,const FMoviePipelineRenderPassMetrics & InRenderPassMetrics,const FIntPoint & InEffectiveOutputResolution)
```

[Разбор связанной реализации](symbols-0510.md#sym-509974)

<a id="sym-512316"></a>

## UE::MoviePipeline::CanWriteToFile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 231 · prototype

```
bool UE::MoviePipeline::CanWriteToFile(const TCHAR * InFilename,bool bOverwriteExisting)
```

[Разбор связанной реализации](symbols-0510.md#sym-509969)

<a id="sym-512317"></a>

## UE::MoviePipeline::GetPaddingFormatString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 232 · prototype

```
FString UE::MoviePipeline::GetPaddingFormatString(int32 InZeroPadCount,const int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0510.md#sym-509970)

<a id="sym-512318"></a>

## UE::MoviePipeline::DoPostProcessBlend

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 233 · prototype

```
void UE::MoviePipeline::DoPostProcessBlend(const FVector & InViewLocation,const class UWorld * InWorld,const struct FMinimalViewInfo & InViewInfo,class FSceneView * InOutView)
```

[Разбор связанной реализации](symbols-0510.md#sym-509971)

<a id="sym-512319"></a>

## UE::MoviePipeline::SetSkeletalMeshClothSubSteps

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 235 · prototype

```
void UE::MoviePipeline::SetSkeletalMeshClothSubSteps(const int32 InSubdivisionCount,UWorld * InWorld,TMap<TWeakObjectPtr<UObject>,TArray<::MoviePipeline::FClothSimSettingsCache>> & InClothSimCache)
```

[Разбор связанной реализации](symbols-0510.md#sym-509972)

<a id="sym-512320"></a>

## UE::MoviePipeline::RestoreSkeletalMeshClothSubSteps

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 236 · prototype

```
void UE::MoviePipeline::RestoreSkeletalMeshClothSubSteps(const TMap<TWeakObjectPtr<UObject>,TArray<::MoviePipeline::FClothSimSettingsCache>> & InClothSimCache)
```

[Разбор связанной реализации](symbols-0510.md#sym-509973)

<a id="sym-512321"></a>

## UE::MoviePipeline::GetSubPixelJitter

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 240 · prototype

```
FVector2f UE::MoviePipeline::GetSubPixelJitter(int32 InFrameIndex,int32 InSamplesPerFrame)
```

[Разбор связанной реализации](symbols-0510.md#sym-509975)

Комментарий исходника

```
When using spatial/temporal samples without anti-aliasing, get the sub-pixel jitter for the given frame index. FrameIndex is modded by InSamplesPerFrame so that the aa jitter pattern repeats every output frame.
```

<a id="sym-512322"></a>

## UE::MoviePipeline::ScaleResolutionByOverscan

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 245 · prototype

```
FIntPoint UE::MoviePipeline::ScaleResolutionByOverscan(const float OverscanPercentage,const FIntPoint & InOutputResolution)
```

[Разбор связанной реализации](symbols-0510.md#sym-509976)

Комментарий исходника

```
Scales the specified resolution by the specified overscan amount, performing appropriate clamping and rounding.
```

<a id="sym-512323"></a>

## UE::MoviePipeline::Panoramic::DistributeValuesInInterval

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 249 · prototype

```
TArray<float> UE::MoviePipeline::Panoramic::DistributeValuesInInterval(float InMin,float InMax,int32 InNumDivisions,bool bInInclusiveMax)
```

[Разбор связанной реализации](symbols-0510.md#sym-509977)

Комментарий исходника

```
Returns an array of values distributed throughout the given range, used to calculate which angles the Panoramic renderers should orient the camera to.
```

<a id="sym-512324"></a>

## UE::MoviePipeline::Panoramic::GetCameraOrientationForStereo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 251 · prototype

```
void UE::MoviePipeline::Panoramic::GetCameraOrientationForStereo(FVector & OutLocation,FRotator & OutRotation,FRotator & OutLocalRotation,const UE::MoviePipeline::FPanoramicPane & InPane,const int32 InStereoIndex,const bool bInPrevPosition)
```

[Разбор связанной реализации](symbols-0510.md#sym-509978)

Комментарий исходника

```
Given the primary camera rotation and a pane describing the current pane, calculate a new rotation / location for the camera. If stereo was supported, the location would change with the rotation.
```

<a id="sym-512325"></a>

## UE::MoviePipeline::Panoramic::ComputeAutoExposureCubeCaptureSize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 253 · prototype

```
int32 UE::MoviePipeline::Panoramic::ComputeAutoExposureCubeCaptureSize(FIntPoint Resolution)
```

[Разбор связанной реализации](symbols-0510.md#sym-509979)

Комментарий исходника

```
Auto-exposure cubemap passes are laid out in a 3x2 arrangement, and rounded down to a multiple of 8 pixels.
```

<a id="sym-512326"></a>

## UE::MoviePipeline::GetMetadataPrefixPath

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 258 · prototype

```
FString UE::MoviePipeline::GetMetadataPrefixPath(const FMovieGraphRenderDataIdentifier & Identifier)
```

[Разбор связанной реализации](symbols-0510.md#sym-509980)

Комментарий исходника

```
When using EXR metadata what is the prefix that metadata tokens should go under? This returns "unreal/<layerName>/<rendererName>/<cameraName>" but be aware that the metadata keys will be potentially
renamed when actually writing the EXR to disk so that the per-layer data goes into a key that matches the EXR layer names (which makes the lookup in external software much easier).
```

<a id="sym-512327"></a>

## MoviePipeline::GetOutputStateFormatArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 264 · prototype

```
void MoviePipeline::GetOutputStateFormatArgs(TMap<FString,FString> & InFilenameArguments,TMap<FString,FString> & InFileMetadata,const FString FrameNumber,const FString FrameNumberShot,const FString FrameNumberRel,const FString FrameNumberShotRel,const FString CameraName,const FString ShotName)
```

[Разбор связанной реализации](symbols-0510.md#sym-509940)

<a id="sym-512328"></a>

## MoviePipeline::GetFrameTemplatedFilePath

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 270 · prototype

```
FString MoviePipeline::GetFrameTemplatedFilePath(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0510.md#sym-509941)

Комментарий исходника

```
Given a non-templated file name/path, returns the "frame-templated" file path. A frame-templated file path is one that has had its
{frame_*} token, if any, replaced with the {frame_placeholder} token. Returns the original file path if no modifications were done.
```

<a id="sym-512329"></a>

## MoviePipeline::GetOrCreateJobVariableAssignmentsForGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 276 · prototype

```
TObjectPtr<UMovieJobVariableAssignmentContainer> MoviePipeline::GetOrCreateJobVariableAssignmentsForGraph(const UMovieGraphConfig * InGraph,TArray<TObjectPtr<UMovieJobVariableAssignmentContainer>> & InVariableAssignments,UObject * InAssignmentsOwner)
```

[Разбор связанной реализации](symbols-0510.md#sym-509942)

Комментарий исходника

```
Gets the job variable assignments for a specific graph. Creates a new variable assignments container if one was not found for the given graph.
The owner of the variable assignments must be provided in case a new assignment needs to be created.
```

<a id="sym-512330"></a>

## MoviePipeline::RefreshVariableAssignments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 279 · prototype

```
void MoviePipeline::RefreshVariableAssignments(UMovieGraphConfig * InRootGraph,TArray<TObjectPtr<UMovieJobVariableAssignmentContainer>> & InVariableAssignments,UObject * InAssignmentsOwner)
```

[Разбор связанной реализации](symbols-0510.md#sym-509943)

Комментарий исходника

```
Refreshes the variable assignments for the given graph and its associated subgraphs.
```

<a id="sym-512331"></a>

## MoviePipeline::DuplicateConfigRecursive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 285 · prototype

```
UMovieGraphConfig * MoviePipeline::DuplicateConfigRecursive(UMovieGraphConfig * InGraphToDuplicate,TMap<TObjectPtr<UMovieGraphConfig>,TObjectPtr<UMovieGraphConfig>> & OutDuplicatedGraphs)
```

[Разбор связанной реализации](symbols-0510.md#sym-509945)

Комментарий исходника

```
Helps duplicate graph configs. Prevents re-duplications, duplicates sub-graphs (updates subgraph nodes accordingly), and potentially more.
Returns the duplicated graph.
```

<a id="sym-512332"></a>

## MoviePipeline::CacheCompleteSequenceHierarchy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 288 · prototype

```
void MoviePipeline::CacheCompleteSequenceHierarchy(UMovieSceneSequence * InSequence,TSharedPtr<FCameraCutSubSectionHierarchyNode> InRootNode)
```

[Разбор связанной реализации](symbols-0510.md#sym-509951)

Комментарий исходника

```
Iterate root-to-tails and generate a HierarchyNode for each level. Caches the sub-section range, playback range, camera cut range, etc.
```

<a id="sym-512333"></a>

## MoviePipeline::RestoreCompleteSequenceHierarchy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 290 · prototype

```
void MoviePipeline::RestoreCompleteSequenceHierarchy(UMovieSceneSequence * InSequence,TSharedPtr<FCameraCutSubSectionHierarchyNode> InRootNode)
```

[Разбор связанной реализации](symbols-0510.md#sym-509952)

Комментарий исходника

```
Matching function to Cache. Restores the sequence properties when given the root node.
```

<a id="sym-512334"></a>

## MoviePipeline::BuildSectionHierarchyRecursive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 292 · prototype

```
void MoviePipeline::BuildSectionHierarchyRecursive(const FMovieSceneSequenceHierarchy & InHierarchy,UMovieSceneSequence * InRootSequence,const FMovieSceneSequenceID InSequenceId,const FMovieSceneSequenceID InChildId,TSharedPtr<FCameraCutSubSectionHierarchyNode> OutSubsectionHierarchy)
```

[Разбор связанной реализации](symbols-0510.md#sym-509954)

Комментарий исходника

```
Iterates tail to root building Hierarchy Nodes while correctly keeping track of which sub-section by GUID for correct enabling/disabling later.
```

<a id="sym-512335"></a>

## MoviePipeline::GetNameForShot

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 294 · prototype

```
TTuple<FString,FString> MoviePipeline::GetNameForShot(const FMovieSceneSequenceHierarchy & InHierarchy,UMovieSceneSequence * InRootSequence,TSharedPtr<FCameraCutSubSectionHierarchyNode> InSubSectionHierarch)
```

[Разбор связанной реализации](symbols-0510.md#sym-509953)

Комментарий исходника

```
Gets the inner and outer names for the shot by resolving camera bindings/shot names, etc. Not neccessairly the final names.
```

<a id="sym-512336"></a>

## MoviePipeline::SaveOrRestoreSubSectionHierarchy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 296 · prototype

```
void MoviePipeline::SaveOrRestoreSubSectionHierarchy(TSharedPtr<FCameraCutSubSectionHierarchyNode> InLeaf,const bool bInSave)
```

[Разбор связанной реализации](symbols-0510.md#sym-509948)

Комментарий исходника

```
Given a leaf node, either caches the value of the hierarchy or restores it. Used to save the state before soloing a shot.
```

<a id="sym-512337"></a>

## MoviePipeline::SetSubSectionHierarchyActive

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 298 · prototype

```
void MoviePipeline::SetSubSectionHierarchyActive(TSharedPtr<FCameraCutSubSectionHierarchyNode> InRoot,bool bInActive)
```

[Разбор связанной реализации](symbols-0510.md#sym-509949)

Комментарий исходника

```
Given a leaf node, appropriately sets the IsActive flags for the whole hierarchy chain up to root for soloing a shot.
```

<a id="sym-512338"></a>

## MoviePipeline::CheckPartialSectionEvaluationAndWarn

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineUtils.h, строка 300 · prototype

```
void MoviePipeline::CheckPartialSectionEvaluationAndWarn(const FFrameNumber & LeftDeltaTicks,TSharedPtr<FCameraCutSubSectionHierarchyNode> Node,UMoviePipelineExecutorShot * InShot,const FFrameRate & InRootDisplayRate)
```

[Разбор связанной реализации](symbols-0510.md#sym-509950)

Комментарий исходника

```
Given a leaf node, searches for sections that will be partially evaluated when using temporal sub-sampling and prints a warning.
```

<a id="sym-512339"></a>

## MovieRenderPipeline::IVideoCodecWriter::IVideoCodecWriter

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 19 · function

```
MovieRenderPipeline::IVideoCodecWriter::IVideoCodecWriter()
```

AST · строки 19–21

```
20 Инициализирует — : bConvertToSrgb(true)
21 Пустое тело функции.
```

<a id="sym-512340"></a>

## FMoviePipelineBackgroundMediaTasks::Execute

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 50 · function

```
FGraphEventRef FMoviePipelineBackgroundMediaTasks::Execute(TUniqueFunction<void ()> InFunctor)
```

AST · строки 50–61

```
52 Если (LastCompletionEvent)
54   Записывает в LastCompletionEvent значение FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(InFunctor), GetStatId(), LastCompletionEvent)
56 Иначе
58   Записывает в LastCompletionEvent значение FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(InFunctor), GetStatId())
60 Возвращает LastCompletionEvent
```

<a id="sym-512341"></a>

## FMoviePipelineBackgroundMediaTasks::GetStatId

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 63 · function

```
TStatId FMoviePipelineBackgroundMediaTasks::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMoviePipelineBackgroundMediaTasks, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMoviePipelineBackgroundMediaTasks, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-512342"></a>

## UMoviePipelineVideoOutputBase::UMoviePipelineVideoOutputBase

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 82 · prototype

```
UE_API UMoviePipelineVideoOutputBase::UMoviePipelineVideoOutputBase()
```

[Разбор связанной реализации](symbols-0510.md#sym-509981)

<a id="sym-512343"></a>

## UMoviePipelineVideoOutputBase::OnReceiveImageDataImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 86 · prototype

```
UE_API void UMoviePipelineVideoOutputBase::OnReceiveImageDataImpl(FMoviePipelineMergerOutputFrame * InMergedOutputFrame)
```

[Разбор связанной реализации](symbols-0510.md#sym-509983)

Комментарий исходника

```
UMoviePipelineOutputBase Interface
```

<a id="sym-512344"></a>

## UMoviePipelineVideoOutputBase::HasFinishedProcessingImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 87 · prototype

```
UE_API bool UMoviePipelineVideoOutputBase::HasFinishedProcessingImpl()
```

[Разбор связанной реализации](symbols-0510.md#sym-509984)

<a id="sym-512345"></a>

## UMoviePipelineVideoOutputBase::BeginFinalizeImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 88 · prototype

```
UE_API void UMoviePipelineVideoOutputBase::BeginFinalizeImpl()
```

[Разбор связанной реализации](symbols-0510.md#sym-509985)

<a id="sym-512346"></a>

## UMoviePipelineVideoOutputBase::FinalizeImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 89 · prototype

```
UE_API void UMoviePipelineVideoOutputBase::FinalizeImpl()
```

[Разбор связанной реализации](symbols-0510.md#sym-509986)

<a id="sym-512347"></a>

## UMoviePipelineVideoOutputBase::OnShotFinishedImpl

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 90 · prototype

```
UE_API void UMoviePipelineVideoOutputBase::OnShotFinishedImpl(const UMoviePipelineExecutorShot * InShot,const bool bFlushToDisk)
```

[Разбор связанной реализации](symbols-0510.md#sym-509982)

<a id="sym-512348"></a>

## UMoviePipelineVideoOutputBase::GetFooterText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 92 · prototype

```
UE_API FText UMoviePipelineVideoOutputBase::GetFooterText(UMoviePipelineExecutorJob * InJob) const
```

[Разбор связанной реализации](symbols-0510.md#sym-509987)

<a id="sym-512349"></a>

## UMoviePipelineVideoOutputBase::Initialize_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 97 · prototype

```
TUniquePtr<MovieRenderPipeline::IVideoCodecWriter> UMoviePipelineVideoOutputBase::Initialize_GameThread(const FString & InFileName,FIntPoint InResolution,EImagePixelType InPixelType,ERGBFormat InPixelFormat,uint8 InBitDepth,uint8 InNumChannels)
```

Явное объявление · строки 97–97

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-512350"></a>

## UMoviePipelineVideoOutputBase::Initialize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 98 · prototype

```
bool UMoviePipelineVideoOutputBase::Initialize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

Явное объявление · строки 98–98

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-512351"></a>

## UMoviePipelineVideoOutputBase::WriteFrame_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 99 · prototype

```
void UMoviePipelineVideoOutputBase::WriteFrame_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter,FImagePixelData * InPixelData,TArray<MoviePipeline::FCompositePassInfo> && InCompositePasses)
```

Явное объявление · строки 99–99

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-512352"></a>

## UMoviePipelineVideoOutputBase::BeginFinalize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 100 · prototype

```
void UMoviePipelineVideoOutputBase::BeginFinalize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

Явное объявление · строки 100–100

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-512353"></a>

## UMoviePipelineVideoOutputBase::Finalize_EncodeThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 101 · prototype

```
void UMoviePipelineVideoOutputBase::Finalize_EncodeThread(MovieRenderPipeline::IVideoCodecWriter * InWriter)
```

Явное объявление · строки 101–101

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-512354"></a>

## UMoviePipelineVideoOutputBase::GetFilenameExtension

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 102 · prototype

```
const TCHAR * UMoviePipelineVideoOutputBase::GetFilenameExtension() const
```

Явное объявление · строки 102–102

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-512355"></a>

## UMoviePipelineVideoOutputBase::IsAudioSupported

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineVideoOutputBase.h, строка 103 · prototype

```
bool UMoviePipelineVideoOutputBase::IsAudioSupported() const
```

Явное объявление · строки 103–103

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-512356"></a>

## UMoviePipelineViewFamilySetting::IsValidOnShots

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineViewFamilySetting.h, строка 15 · function

```
bool UMoviePipelineViewFamilySetting::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-512357"></a>

## UMoviePipelineViewFamilySetting::IsValidOnPrimary

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineViewFamilySetting.h, строка 16 · function

```
bool UMoviePipelineViewFamilySetting::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-512358"></a>

## UMoviePipelineViewFamilySetting::SetupViewFamily

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MoviePipelineViewFamilySetting.h, строка 19 · prototype

```
void UMoviePipelineViewFamilySetting::SetupViewFamily(FSceneViewFamily & ViewFamily)
```

Явное объявление · строки 19–19

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-512359"></a>

## UMovieRenderDebugWidget::OnInitializedForPipeline

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderDebugWidget.h, строка 22 · prototype

```
UE_API void UMovieRenderDebugWidget::OnInitializedForPipeline(UMoviePipeline * ForPipeline)
```

Явное объявление · строки 22–22

```
22 Объявляет событие UMovieRenderDebugWidget::OnInitializedForPipeline для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-512360"></a>

## UMovieGraphRenderPreviewWidget::OnInitializedForPipeline

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderDebugWidget.h, строка 36 · prototype

```
UE_API void UMovieGraphRenderPreviewWidget::OnInitializedForPipeline(UMovieGraphPipeline * InPipeline)
```

Явное объявление · строки 36–36

```
36 Объявляет событие UMovieGraphRenderPreviewWidget::OnInitializedForPipeline для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-512361"></a>

## FImageOverlappedPlane::FImageOverlappedPlane

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderOverlappedImage.h, строка 25 · function

```
FImageOverlappedPlane::FImageOverlappedPlane()
```

AST · строки 25–28

```
26 Инициализирует — : Size(0,0)
27 Пустое тело функции.
```

<a id="sym-512362"></a>

## FImageOverlappedPlane::Init

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderOverlappedImage.h, строка 35 · prototype

```
UE_API void FImageOverlappedPlane::Init(FIntPoint InSize)
```

[Разбор связанной реализации](symbols-0510.md#sym-509988)

Комментарий исходника

```
Initialize the memory. Before using the memory, we also will need a call to ZeroPlane.

@param InSize - Size of the tile in pixels.
```

<a id="sym-512363"></a>

## FImageOverlappedPlane::ZeroPlane

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderOverlappedImage.h, строка 40 · prototype

```
UE_API void FImageOverlappedPlane::ZeroPlane()
```

[Разбор связанной реализации](symbols-0510.md#sym-509989)

Комментарий исходника

```
Zeroes the accumulation. Assumes the data is already allocated.
```

<a id="sym-512364"></a>

## FImageOverlappedPlane::Reset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderOverlappedImage.h, строка 45 · prototype

```
UE_API void FImageOverlappedPlane::Reset()
```

[Разбор связанной реализации](symbols-0510.md#sym-509990)

Комментарий исходника

```
Frees the memory and resets the sizes
```

<a id="sym-512365"></a>

## FImageOverlappedPlane::AccumulateSinglePlane

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderOverlappedImage.h, строка 61 · prototype

```
UE_API void FImageOverlappedPlane::AccumulateSinglePlane(const TArray64<float> & InRawData,FIntPoint InSize,FIntPoint InOffset,float SubpixelOffsetX,float SubpixelOffsetY,FIntPoint SubRectOffset,FIntPoint SubRectSize,const TArray<float> & WeightDataX,const TArray<float> & WeightDataY)
```

[Разбор связанной реализации](symbols-0510.md#sym-509991)

Комментарий исходника

```
Accumulate a single tile to this plane. The raw data will in general be smaller than the full plane.
Addtionally, we are only going to be using part of the input plane because the input plane will
have unused border areas. The SubRect parameters describe the area inside the source plane.

@param InRawData - Raw data to accumulate
@param InWeightData - Mask to apply to the raw data for blending the overlapped areas.
@param InSize - Size of the tile. Must exactly match. InSize.X
@param InOffset - The (x,y) offset to the overlapped image.
@param SubpixelOffsetX - Subpixeoffset of the tile (in X), goes from [0,1] with 0.5 meaning it is right in the center.
@param SubpixelOffsetY - Subixel offset of the tile (in Y), goes from [0,1] with 0.5 meaning it is right in the center
@param SubRectOffset - The offset of the SubRect inside the raw data (InRawData) that actually has a weight > 0.0.
@param SubRectSize - The size of the SubRect inside the raw data (InRawData) that actually has a weight > 0.0.
```

<a id="sym-512366"></a>

## FImageOverlappedAccumulator::FImageOverlappedAccumulator

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderOverlappedImage.h, строка 84 · function

```
FImageOverlappedAccumulator::FImageOverlappedAccumulator()
```

AST · строки 84–89

```
85 Инициализирует — : PlaneSize(0,0) , NumChannels(0) , AccumulationGamma(1.0f)
88 Пустое тело функции.
```

<a id="sym-512367"></a>

## FImageOverlappedAccumulator::GetName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderOverlappedImage.h, строка 91 · function

```
FName FImageOverlappedAccumulator::GetName()
```

AST · строки 91–95

```
93 Объявляет — static FName Name = FName("ImageOverlappedAccumulator");
94 Возвращает Name
```

<a id="sym-512368"></a>

## FImageOverlappedAccumulator::InitMemory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderOverlappedImage.h, строка 106 · prototype

```
UE_API void FImageOverlappedAccumulator::InitMemory(FIntPoint InPlaneSize,int32 InNumChannels)
```

[Разбор связанной реализации](symbols-0510.md#sym-509993)

Комментарий исходника

```
Allocates memory.

@param InTileSizeX - Horizontal tile size.
@param InTileSizeY - Vertical tile size.
@param InNumTilesX - Num horizontal tiles.
@param InNumTilesY - Num vertical tiles.
@param InNumChannels - Num Channels.
```

<a id="sym-512369"></a>

## FImageOverlappedAccumulator::ZeroPlanes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderOverlappedImage.h, строка 113 · prototype

```
UE_API void FImageOverlappedAccumulator::ZeroPlanes()
```

[Разбор связанной реализации](symbols-0510.md#sym-509995)

Комментарий исходника

```
Initializes memory.

Resets the memory to 0s so that we can start a new frame.
```

<a id="sym-512370"></a>

## FImageOverlappedAccumulator::Reset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderOverlappedImage.h, строка 120 · prototype

```
UE_API void FImageOverlappedAccumulator::Reset()
```

[Разбор связанной реализации](symbols-0510.md#sym-509997)

Комментарий исходника

```
Resets the PlaneSize and NumChannels but does NOT free the memory
because most of the time we're going to just need the same resolution
next frame anyways when InitMemory is called again.
```

<a id="sym-512371"></a>

## FImageOverlappedAccumulator::AccumulatePixelData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderOverlappedImage.h, строка 161 · prototype

```
UE_API void FImageOverlappedAccumulator::AccumulatePixelData(const FImagePixelData & InPixelData,FIntPoint InTileOffset,FVector2D InSubpixelOffset,const MoviePipeline::FTileWeight1D & WeightX,const MoviePipeline::FTileWeight1D & WeightY)
```

[Разбор связанной реализации](symbols-0510.md#sym-509998)

Комментарий исходника

```
Given a rendered tile, accumulate the data to the full size image.

@param InPixelData - Raw pixel data.
@param InTileOffset - Tile offset in pixels.
@param InSubPixelOffset - SubPixel offset, should be in the range [0,1)
@param WeightX - 1D Weights in X
@param WeightY - 1D Weights in Y
```

<a id="sym-512372"></a>

## FImageOverlappedAccumulator::FetchFinalPixelDataByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderOverlappedImage.h, строка 171 · prototype

```
UE_API void FImageOverlappedAccumulator::FetchFinalPixelDataByte(TArray64<FColor> & OutPixelData) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510004)

Комментарий исходника

```
After accumulation is finished, fetch the final image as bytes. In theory we don't need this, because we could
just fetch as LinearColor and convert to bytes. But the largest size asked for is 45k x 22.5k, which is 1B pixels.
So fetching as LinearColor would create a 16GB intermediary image, so it's worth having an option to fetch
straight to FColors.

@param OutPixelData - Finished pixel data.
```

<a id="sym-512373"></a>

## FImageOverlappedAccumulator::FetchFinalPixelDataHalfFloat

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderOverlappedImage.h, строка 178 · prototype

```
UE_API void FImageOverlappedAccumulator::FetchFinalPixelDataHalfFloat(TArray64<FFloat16Color> & OutPixelData) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510005)

Комментарий исходника

```
After accumulation is finished, fetch the final image as linear colors

@param OutPixelData - Finished pixel data.
```

<a id="sym-512374"></a>

## FImageOverlappedAccumulator::FetchFinalPixelDataLinearColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderOverlappedImage.h, строка 185 · prototype

```
UE_API void FImageOverlappedAccumulator::FetchFinalPixelDataLinearColor(TArray64<FLinearColor> & OutPixelData) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510007)

Комментарий исходника

```
After accumulation is finished, fetch the final image as linear colors

@param OutPixelData - Finished pixel data.
```

<a id="sym-512375"></a>

## FImageOverlappedAccumulator::FetchFullImageValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderOverlappedImage.h, строка 195 · prototype

```
UE_API void FImageOverlappedAccumulator::FetchFullImageValue(float Rgba[4],int32 FullX,int32 FullY) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510003)

Комментарий исходника

```
Grab a single pixel from the full res tile and scale it by the appropriate Scale value.

@param Rgba - Found pixel value.
@param PlaneScale - The scales of each channel plane.
@param FullX - X position of the full res image.
@param FullY - Y position of the full res image.
```

<a id="sym-512376"></a>

## UMovieRenderPipelineNamingTokens::UMovieRenderPipelineNamingTokens

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 38 · function

```
UMovieRenderPipelineNamingTokens::UMovieRenderPipelineNamingTokens()
```

AST · строки 38–43

```
40 Записывает в Namespace значение TokenNamespace
41 Записывает в NamespaceDisplayName значение FText::FromString(TEXT("Movie Render Graph"))
42 Записывает в bIsPrivateNamespace значение true
```

<a id="sym-512377"></a>

## UMovieRenderPipelineNamingTokens::~UMovieRenderPipelineNamingTokens

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 45 · function

```
UMovieRenderPipelineNamingTokens::~UMovieRenderPipelineNamingTokens()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-512378"></a>

## FMoviePipelineLightweightTickInfo::FMoviePipelineLightweightTickInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 56 · function

```
FMoviePipelineLightweightTickInfo::FMoviePipelineLightweightTickInfo()
```

AST · строки 56–62

```
57 Инициализирует — : bIsActive(false) , TemporalSampleCount(1) , TemporalSampleIndex(0) , SequenceFPS(0.0)
61 Пустое тело функции.
```

<a id="sym-512379"></a>

## FMovieRenderPipelineCoreModule::StartupModule

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 85 · prototype

```
UE_API void FMovieRenderPipelineCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0511.md#sym-510015)

<a id="sym-512380"></a>

## FMovieRenderPipelineCoreModule::ShutdownModule

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 86 · prototype

```
UE_API void FMovieRenderPipelineCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0511.md#sym-510019)

<a id="sym-512381"></a>

## FMovieRenderPipelineCoreModule::SetTickInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 88 · prototype

```
UE_API void FMovieRenderPipelineCoreModule::SetTickInfo(const FMoviePipelineLightweightTickInfo & InTickInfo)
```

[Разбор связанной реализации](symbols-0511.md#sym-510020)

<a id="sym-512382"></a>

## FMovieRenderPipelineCoreModule::GetTickInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 89 · function

```
const FMoviePipelineLightweightTickInfo & FMovieRenderPipelineCoreModule::GetTickInfo() const
```

Границы Ctags · строки 89–89

```
89 Возвращает TickInfo
```

<a id="sym-512383"></a>

## FMovieRenderPipelineCoreModule::IsTryingToRenderMovieFromCommandLine

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 92 · prototype

```
UE_API bool FMovieRenderPipelineCoreModule::IsTryingToRenderMovieFromCommandLine(FString & OutSequenceAssetPath,FString & OutConfigAssetPath,FString & OutExecutorType,FString & OutPipelineType) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510013)

<a id="sym-512384"></a>

## FMovieRenderPipelineCoreModule::OnMapLoadFinished

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 93 · prototype

```
UE_API void FMovieRenderPipelineCoreModule::OnMapLoadFinished(class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0511.md#sym-510017)

<a id="sym-512385"></a>

## FMovieRenderPipelineCoreModule::QueueInitialize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 94 · prototype

```
UE_API void FMovieRenderPipelineCoreModule::QueueInitialize(class UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0511.md#sym-510018)

<a id="sym-512386"></a>

## FMovieRenderPipelineCoreModule::InitializeCommandLineMovieRender

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 95 · prototype

```
UE_API void FMovieRenderPipelineCoreModule::InitializeCommandLineMovieRender()
```

[Разбор связанной реализации](symbols-0511.md#sym-510008)

<a id="sym-512387"></a>

## FMovieRenderPipelineCoreModule::OnCommandLineMovieRenderCompleted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 97 · prototype

```
UE_API void FMovieRenderPipelineCoreModule::OnCommandLineMovieRenderCompleted(UMoviePipelineExecutorBase * InExecutor,bool bSuccess)
```

[Разбор связанной реализации](symbols-0511.md#sym-510009)

<a id="sym-512388"></a>

## FMovieRenderPipelineCoreModule::OnCommandLineMovieRenderErrored

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 98 · prototype

```
UE_API void FMovieRenderPipelineCoreModule::OnCommandLineMovieRenderErrored(UMoviePipelineExecutorBase * InExecutor,UMoviePipeline * InPipelineWithError,bool bIsFatal,FText ErrorText)
```

[Разбор связанной реализации](symbols-0511.md#sym-510010)

<a id="sym-512389"></a>

## FMovieRenderPipelineCoreModule::ParseMovieRenderData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 100 · prototype

```
UE_API uint8 FMovieRenderPipelineCoreModule::ParseMovieRenderData(const FString & InSequenceAssetPath,const FString & InConfigAssetPath,const FString & InExecutorType,const FString & InPipelineType,UMoviePipelineQueue * & OutQueue,UMoviePipelineExecutorBase * & OutExecutor) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510014)

<a id="sym-512390"></a>

## FMovieRenderPipelineCoreModule::BindToNamingTokenEvents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 104 · prototype

```
void FMovieRenderPipelineCoreModule::BindToNamingTokenEvents()
```

[Разбор связанной реализации](symbols-0511.md#sym-510021)

Комментарий исходника

```
Setup bindings to MRQ Naming Tokens.
```

<a id="sym-512391"></a>

## FMovieRenderPipelineCoreModule::OnMovieRenderPipelineNamingTokensPreEvaluate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 107 · prototype

```
void FMovieRenderPipelineCoreModule::OnMovieRenderPipelineNamingTokensPreEvaluate(const FNamingTokensEvaluationData & InEvaluationData)
```

[Разбор связанной реализации](symbols-0511.md#sym-510022)

Комментарий исходника

```
Executes every time Naming Tokens are fetched.
```

<a id="sym-512392"></a>

## IMoviePipelineBurnInExtension::~IMoviePipelineBurnInExtension

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 126 · prototype

```
IMoviePipelineBurnInExtension::~IMoviePipelineBurnInExtension()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-512393"></a>

## IMoviePipelineBurnInExtension::GetEngineChangelistLabel

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 129 · function

```
FText IMoviePipelineBurnInExtension::GetEngineChangelistLabel() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает FText()
```

<a id="sym-512394"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 132 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMovieRenderPipeline,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-512395"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreModule.h, строка 133 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMovieRenderPipelineIO,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-512396"></a>

## FMovieRenderPipelineCoreObjectVersion::FMovieRenderPipelineCoreObjectVersion

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineCoreObjectVersion.h, строка 33 · prototype

```
FMovieRenderPipelineCoreObjectVersion::FMovieRenderPipelineCoreObjectVersion()
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-512397"></a>

## FMoviePipelineCameraCutInfo::GetOutputFrameCountEstimate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.cpp, строка 12 · function

```
FFrameNumber FMoviePipelineCameraCutInfo::GetOutputFrameCountEstimate() const
```

AST · строки 12–25

```
14 Объявляет — const FFrameRate SourceRate = CachedFrameRate;
15 Объявляет — const FFrameRate DestinationRate = CachedTickResolution;
18 Объявляет — FFrameNumber OneFrameInTicks = FFrameRate::TransformTime(FFrameTime(FFrameNumber(1)), SourceRate, DestinationRate).FloorToFrame();
21 Объявляет — FFrameNumber TotalOutputRangeTicks = TotalOutputRangeRoot.Size<FFrameNumber>();
22 Объявляет — int32 NumFrames = FMath::CeilToInt(TotalOutputRangeTicks.Value / (double)OneFrameInTicks.Value);
24 Возвращает FFrameNumber(NumFrames)
```

<a id="sym-512398"></a>

## FMoviePipelineCameraCutInfo::CalculateWorkMetrics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.cpp, строка 27 · function

```
void FMoviePipelineCameraCutInfo::CalculateWorkMetrics()
```

AST · строки 27–34

```
30 Объявляет — FFrameNumber OutputFrameCount = GetOutputFrameCountEstimate();
31 Записывает в WorkMetrics.TotalOutputFrameCount значение OutputFrameCount.Value
32 Записывает в WorkMetrics.TotalSubSampleCount значение NumSpatialSamples * NumTemporalSamples * NumTiles.X * NumTiles.Y
33 Записывает в WorkMetrics.TotalEngineWarmUpFrameCount значение NumEngineWarmUpFramesRemaining
```

<a id="sym-512399"></a>

## FMoviePipelineConsoleVariableEntry::FMoviePipelineConsoleVariableEntry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.cpp, строка 36 · function

```
FMoviePipelineConsoleVariableEntry::FMoviePipelineConsoleVariableEntry(const FString & InName,const float InValue,const bool bInIsEnabled)
```

AST · строки 36–42

```
37 Инициализирует — : Name(InName) , Value(InValue) , bIsEnabled(bInIsEnabled)
40 Пустое тело функции.
```

<a id="sym-512400"></a>

## FMoviePipelineConsoleVariableEntry::FMoviePipelineConsoleVariableEntry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.cpp, строка 44 · function

```
FMoviePipelineConsoleVariableEntry::FMoviePipelineConsoleVariableEntry()
```

AST · строки 44–47

```
45 Инициализирует — : Value(0), bIsEnabled(true)
46 Пустое тело функции.
```

<a id="sym-512401"></a>

## FMoviePipelineCameraCutInfo::SetNextStateAfter

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.cpp, строка 49 · function

```
void FMoviePipelineCameraCutInfo::SetNextStateAfter(const EMovieRenderShotState InCurrentState)
```

AST · строки 49–92

```
51 Выбор ветви — switch (InCurrentState)
54   Ветка EMovieRenderShotState::WarmingUp
56     Если (NumEngineWarmUpFramesRemaining == 0)
58       Если (bEmulateFirstFrameMotionBlur)
60         Вызывает UE_LOGF(LogMovieRenderPipeline, Verbose, "[%lld] Shot WarmUp finished. Setting state to MotionBlur.", GFrameCounter)
61         Записывает в State значение EMovieRenderShotState::MotionBlur
63       Иначе
65         Вызывает UE_LOGF(LogMovieRenderPipeline, Verbose, "[%lld] Shot WarmUp finished. Setting state to Rendering due to no MotionBlur pre-frames.", GFrameCounter)
66         Записывает в State значение EMovieRenderShotState::Rendering
69     Выходит из ближайшего цикла или switch — break;
71   Ветка EMovieRenderShotState::Uninitialized
73     Если (NumEngineWarmUpFramesRemaining > 0)
75       Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "[%lld] Initialization set state to WarmingUp due to having %d warm up frames.", GFrameCounter, NumEngineWarmUpFramesRemaining)
76       Записывает в State значение EMovieRenderShotState::WarmingUp
79     Иначе
79       Если (bEmulateFirstFrameMotionBlur)
81         Вызывает UE_LOGF(LogMovieRenderPipeline, Log, "[%lld] Initialization set state to MotionBlur due to having no warm up frames.", GFrameCounter)
82         Записывает в State значение EMovieRenderShotState::MotionBlur
84       Иначе
86         Вызывает UE_LOGF(LogMovieRenderPipeline, Verbose, "[%lld] Initialization set state to Rendering due to no MotionBlur pre-frames.", GFrameCounter)
87         Записывает в State значение EMovieRenderShotState::Rendering
89     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-512402"></a>

## MoviePipeline::FMoviePipelineRenderPassInitSettings::FMoviePipelineRenderPassInitSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.cpp, строка 94 · function

```
MoviePipeline::FMoviePipelineRenderPassInitSettings::FMoviePipelineRenderPassInitSettings()
```

Выполняет присваивание FeatureLevel из GMaxRHIFeatureLevel. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 94–97

```
96 Записывает в FeatureLevel значение GMaxRHIFeatureLevel
```

<a id="sym-512403"></a>

## MoviePipeline::FTileWeight1D::operator ==

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.cpp, строка 99 · function

```
bool MoviePipeline::FTileWeight1D::operator ==(const FTileWeight1D & Rhs) const
```

Границы Ctags · строки 99–108

```
101 Объявляет — const bool bIsSame = (X0 == Rhs.X0) && (X1 == Rhs.X1) && (X2 == Rhs.X2) && (X3 == Rhs.X3);
107 Возвращает bIsSame
```

<a id="sym-512404"></a>

## MoviePipeline::FTileWeight1D::InitHelper

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.cpp, строка 110 · function

```
void MoviePipeline::FTileWeight1D::InitHelper(int32 PadLeft,int32 SizeCenter,int32 PadRight)
```

Границы Ctags · строки 110–126

```
112 Вызывает check(PadLeft >= 0)
113 Вызывает check(SizeCenter > 0)
114 Вызывает check(PadRight >= 0)
116 Объявляет — int32 Size = PadLeft + SizeCenter + PadRight;
117 Объявляет — int32 Midpoint = PadLeft + SizeCenter / 2;
119 Записывает в X0 значение PadLeft / 2
120 Записывает в X1 значение (3 * PadLeft) / 2
121 Записывает в X2 значение Size - ((3 * PadLeft) / 2)
122 Записывает в X3 значение Size - (PadRight / 2)
124 Записывает в X1 значение FMath::Min<int32>(X1, Midpoint)
125 Записывает в X2 значение FMath::Max<int32>(X2, Midpoint)
```

<a id="sym-512405"></a>

## MoviePipeline::FTileWeight1D::CalculateWeight

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.cpp, строка 128 · function

```
float MoviePipeline::FTileWeight1D::CalculateWeight(int32 Pixel) const
```

Границы Ctags · строки 128–153

```
133 Если (Pixel < X0)
135   Возвращает 0.0f
137 Иначе
137   Если (Pixel < X1)
140     Возвращает float(Pixel - X0) / float(X1 - X0)
142   Иначе
142     Если (Pixel < X2)
144       Возвращает 1.0f
146     Иначе
146       Если (Pixel < X3)
149         Возвращает float(X3 - Pixel) / float(X3 - X2)
152 Возвращает 0.0f
```

<a id="sym-512406"></a>

## MoviePipeline::FTileWeight1D::CalculateArrayWeight

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.cpp, строка 155 · function

```
void MoviePipeline::FTileWeight1D::CalculateArrayWeight(TArray<float> & WeightData,int Size) const
```

Границы Ctags · строки 155–187

```
157 Вызывает WeightData.SetNum(Size)
158 Цикл — for (int32 Index = 0; Index < X0; Index++)
160   Записывает в WeightData[Index] значение 0.0f
163 Объявляет — float ScaleLhs = (X0 != X1) ? 1.0f / float(X1 - X0) : 0.0f;
164 Объявляет — float ScaleRhs = (X2 != X3) ? 1.0f / float(X3 - X2) : 0.0f;
166 Цикл — for (int32 Index = X0; Index < X1; Index++)
168   Объявляет — float W = FMath::Clamp<float>(((float(Index) + .5f) - float(X0)) * ScaleLhs, 0.0f, 1.0f);
169   Записывает в WeightData[Index] значение W
172 Цикл — for (int32 Index = X1; Index < X2; Index++)
174   Записывает в WeightData[Index] значение 1.0f
177 Цикл — for (int32 Index = X2; Index < X3; Index++)
179   Объявляет — float W = FMath::Clamp<float>(1.0f - ((float(Index) + .5f) - float(X2)) * ScaleRhs, 0.0f, 1.0f);
180   Записывает в WeightData[Index] значение W
183 Цикл — for (int32 Index = X3; Index < Size; Index++)
185   Записывает в WeightData[Index] значение 0.0f
```

<a id="sym-512407"></a>

## FMoviePipelinePassIdentifier::FMoviePipelinePassIdentifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 107 · function

```
FMoviePipelinePassIdentifier::FMoviePipelinePassIdentifier()
```

AST · строки 107–108

```
108 Пустое тело функции.
```

<a id="sym-512408"></a>

## FMoviePipelinePassIdentifier::FMoviePipelinePassIdentifier

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 111 · function

```
FMoviePipelinePassIdentifier::FMoviePipelinePassIdentifier(const FString & InPassName,const FString & InCameraName=TEXT ("camera"))
```

AST · строки 111–115

```
112 Инициализирует — : Name(InPassName) , CameraName(InCameraName)
114 Пустое тело функции.
```

<a id="sym-512409"></a>

## FMoviePipelinePassIdentifier::operator ==

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 117 · function

```
bool FMoviePipelinePassIdentifier::operator ==(const FMoviePipelinePassIdentifier & InRHS) const
```

AST · строки 117–120

```
119 Возвращает Name == InRHS.Name && CameraName == InRHS.CameraName
```

<a id="sym-512410"></a>

## FMoviePipelinePassIdentifier::operator !=

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 122 · function

```
bool FMoviePipelinePassIdentifier::operator !=(const FMoviePipelinePassIdentifier & InRHS) const
```

AST · строки 122–125

```
124 Возвращает !(*this == InRHS)
```

<a id="sym-512411"></a>

## GetTypeHash

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 127 · function

```
uint32 GetTypeHash(FMoviePipelinePassIdentifier OutputState)
```

AST · строки 127–130

```
129 Возвращает HashCombine(GetTypeHash(OutputState.Name), GetTypeHash(OutputState.CameraName))
```

<a id="sym-512412"></a>

## LexToString

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 132 · function

```
FString LexToString(const FMoviePipelinePassIdentifier InIdentifier)
```

AST · строки 132–135

```
134 Возвращает FString::Printf(TEXT("Name: %s, Camera: %s"), *InIdentifier.Name, *InIdentifier.CameraName)
```

<a id="sym-512413"></a>

## FMoviePipelineConsoleVariableEntry::FMoviePipelineConsoleVariableEntry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 156 · prototype

```
UE_API FMoviePipelineConsoleVariableEntry::FMoviePipelineConsoleVariableEntry(const FString & InName,const float InValue,const bool bInIsEnabled=true)
```

[Разбор связанной реализации](symbols-0513.md#sym-512399)

<a id="sym-512414"></a>

## FMoviePipelineConsoleVariableEntry::FMoviePipelineConsoleVariableEntry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 157 · prototype

```
UE_API FMoviePipelineConsoleVariableEntry::FMoviePipelineConsoleVariableEntry()
```

[Разбор связанной реализации](symbols-0513.md#sym-512400)

<a id="sym-512415"></a>

## MoviePipeline::FMoviePipelineFrameInfo::FMoviePipelineFrameInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 180 · function

```
MoviePipeline::FMoviePipelineFrameInfo::FMoviePipelineFrameInfo()
```

AST · строки 180–180

```
180 Пустое тело функции.
```

<a id="sym-512416"></a>

## MoviePipeline::FMoviePipelineFrameInfo::~FMoviePipelineFrameInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 181 · prototype

```
MoviePipeline::FMoviePipelineFrameInfo::~FMoviePipelineFrameInfo()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-512417"></a>

## MoviePipeline::FFrameTimeStepCache::FFrameTimeStepCache

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 212 · function

```
MoviePipeline::FFrameTimeStepCache::FFrameTimeStepCache()
```

AST · строки 212–214

```
213 Инициализирует — : UndilatedDeltaTime(0.0)
214 Пустое тело функции.
```

<a id="sym-512418"></a>

## MoviePipeline::FFrameTimeStepCache::FFrameTimeStepCache

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 216 · function

```
MoviePipeline::FFrameTimeStepCache::FFrameTimeStepCache(double InDeltaTime)
```

AST · строки 216–218

```
217 Инициализирует — : UndilatedDeltaTime(InDeltaTime)
218 Пустое тело функции.
```

<a id="sym-512419"></a>

## MoviePipeline::FTileWeight1D::FTileWeight1D

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 255 · function

```
MoviePipeline::FTileWeight1D::FTileWeight1D()
```

AST · строки 255–261

```
257 Записывает в X0 значение 0
258 Записывает в X1 значение 0
259 Записывает в X2 значение 0
260 Записывает в X3 значение 0
```

<a id="sym-512420"></a>

## MoviePipeline::FTileWeight1D::CheckValid

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 264 · function

```
void MoviePipeline::FTileWeight1D::CheckValid() const
```

AST · строки 264–270

```
266 Вызывает check(0 <= X0)
267 Вызывает check(X0 <= X1)
268 Вызывает check(X1 <= X2)
269 Вызывает check(X2 <= X3)
```

<a id="sym-512421"></a>

## MoviePipeline::FTileWeight1D::operator ==

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 273 · prototype

```
UE_API bool MoviePipeline::FTileWeight1D::operator ==(const FTileWeight1D & Rhs) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512403)

Комментарий исходника

```
Is equal operator.*
```

<a id="sym-512422"></a>

## MoviePipeline::FTileWeight1D::InitHelper

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 287 · prototype

```
UE_API void MoviePipeline::FTileWeight1D::InitHelper(int32 PadLeft,int32 SizeCenter,int32 PadRight)
```

[Разбор связанной реализации](symbols-0513.md#sym-512404)

Комментарий исходника

```
The full tile is of size PadLeft + SizeCenter + PadRight

 |------PadLeft-------|------------SizeCenter-----------|------PadRight-----|
 
This function puts X0 in the middle of PadLeft, X3 in the middle of PadRight.
And X1 is "reflected" around PadLeft, and X2 is "reflected" around PadRight.

 |------PadLeft-------|------------SizeCenter-----------|------PadRight-----|
          X0                  X1                  X2              X3
Also note that PadLeft and PadRight are allowed to be zero, but SizeCenter must be > 0;
```

<a id="sym-512423"></a>

## MoviePipeline::FTileWeight1D::CalculateWeight

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 289 · prototype

```
UE_API float MoviePipeline::FTileWeight1D::CalculateWeight(int32 Pixel) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512405)

<a id="sym-512424"></a>

## MoviePipeline::FTileWeight1D::CalculateArrayWeight

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 291 · prototype

```
UE_API void MoviePipeline::FTileWeight1D::CalculateArrayWeight(TArray<float> & WeightData,int Size) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512406)

<a id="sym-512425"></a>

## MoviePipeline::FFrameConstantMetrics::GetFinalEvalTime

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 334 · function

```
FFrameTime MoviePipeline::FFrameConstantMetrics::GetFinalEvalTime(const FFrameNumber InTime) const
```

AST · строки 334–339

```
338 Возвращает FFrameTime(InTime) + MotionBlurCenteringOffsetTicks + ShutterOffsetTicks
```

<a id="sym-512426"></a>

## MoviePipeline::FCameraCutSubSectionHierarchyNode::FCameraCutSubSectionHierarchyNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 344 · function

```
MoviePipeline::FCameraCutSubSectionHierarchyNode::FCameraCutSubSectionHierarchyNode()
```

AST · строки 344–355

```
345 Инициализирует — : bOriginalMovieSceneReadOnly(false) , bOriginalMovieScenePlaybackRangeLocked(false) , bOriginalMovieScenePackageDirty(false) , bOriginalShotSectionIsLocked(false) , bOriginalCameraCutIsActive(false) , bOriginalShotSectionIsActive(false) , OriginalSequenceFlags(EMovieSceneSequenceFlags::None) , EvaluationType(EMovieSceneEvaluationType::WithSubFrames) , NodeID(MovieSceneSequenceID::Invalid)
354 Пустое тело функции.
```

<a id="sym-512427"></a>

## MoviePipeline::FCameraCutSubSectionHierarchyNode::AddChild

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 384 · function

```
void MoviePipeline::FCameraCutSubSectionHierarchyNode::AddChild(TSharedPtr<FCameraCutSubSectionHierarchyNode> InChild)
```

AST · строки 384–393

```
386 Если (!InChild)
388   Завершает вызов без значения
391 Записывает в InChild->Parent значение AsShared()
392 Вызывает Children.AddUnique(InChild)
```

<a id="sym-512428"></a>

## MoviePipeline::FCameraCutSubSectionHierarchyNode::GetChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 395 · function

```
TArray<TSharedPtr<FCameraCutSubSectionHierarchyNode>> MoviePipeline::FCameraCutSubSectionHierarchyNode::GetChildren() const
```

AST · строки 395–398

```
397 Возвращает Children
```

<a id="sym-512429"></a>

## MoviePipeline::FCameraCutSubSectionHierarchyNode::SetParent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 400 · function

```
void MoviePipeline::FCameraCutSubSectionHierarchyNode::SetParent(TSharedPtr<FCameraCutSubSectionHierarchyNode> InParent)
```

AST · строки 400–416

```
402 Если (!InParent)
404   Завершает вызов без значения
407 Если (InParent == Parent)
409   Завершает вызов без значения
412 Вызывает ensureAlwaysMsgf(!Parent, TEXT("Cannot switch parents of FCameraCutSubSectionHierarchy nodes."))
415 Вызывает InParent->AddChild(AsShared())
```

<a id="sym-512430"></a>

## MoviePipeline::FCameraCutSubSectionHierarchyNode::IsEmpty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 418 · function

```
bool MoviePipeline::FCameraCutSubSectionHierarchyNode::IsEmpty() const
```

AST · строки 418–421

```
420 Возвращает *this == FCameraCutSubSectionHierarchyNode()
```

<a id="sym-512431"></a>

## MoviePipeline::FCameraCutSubSectionHierarchyNode::GetParent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 423 · function

```
TSharedPtr<FCameraCutSubSectionHierarchyNode> MoviePipeline::FCameraCutSubSectionHierarchyNode::GetParent() const
```

AST · строки 423–423

```
423 Возвращает Parent
```

<a id="sym-512432"></a>

## MoviePipeline::FCameraCutSubSectionHierarchyNode::operator ==

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 431 · function

```
bool MoviePipeline::FCameraCutSubSectionHierarchyNode::operator ==(const FCameraCutSubSectionHierarchyNode & InRHS) const
```

AST · строки 431–449

```
433 Возвращает MovieScene == InRHS.MovieScene && Section == InRHS.Section && CameraCutSection == InRHS.CameraCutSection && OriginalMovieScenePlaybackRange == InRHS.OriginalMovieScenePlaybackRange && bOriginalMovieSceneReadOnly == InRHS.bOriginalMovieSceneReadOnly && bOriginalMovieScenePlaybackRangeLocked == InRHS.bOriginalMovieScenePlaybackRangeLocked && bOriginalMovieScenePackageDirty == InRHS.bOriginalMovieScenePackageDirty && bOriginalShotSectionIsLocked == InRHS.bOriginalShotSectionIsLocked && OriginalShotSectionRange == InRHS.OriginalShotSectionRange && OriginalCameraCutSectionRange == InRHS.OriginalCameraCutSectionRange && bOriginalCameraCutIsActive == InRHS.bOriginalCameraCutIsActive && bOriginalShotSectionIsActive == InRHS.bOriginalShotSectionIsActive && EvaluationType == InRHS.EvaluationType && NodeID == InRHS.NodeID && Children == InRHS.Children && Parent == InRHS.Parent
```

<a id="sym-512433"></a>

## MoviePipeline::FCameraCutSubSectionHierarchyNode::operator !=

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 451 · function

```
bool MoviePipeline::FCameraCutSubSectionHierarchyNode::operator !=(const FCameraCutSubSectionHierarchyNode & InRHS) const
```

AST · строки 451–454

```
453 Возвращает !(*this == InRHS)
```

<a id="sym-512434"></a>

## FMoviePipelineSegmentWorkMetrics::FMoviePipelineSegmentWorkMetrics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 470 · function

```
FMoviePipelineSegmentWorkMetrics::FMoviePipelineSegmentWorkMetrics()
```

AST · строки 470–478

```
471 Инициализирует — : SegmentName() , OutputFrameIndex(-1) , TotalOutputFrameCount(-1) , OutputSubSampleIndex(-1) , TotalSubSampleCount(-1) , EngineWarmUpFrameIndex(-1) , TotalEngineWarmUpFrameCount(-1)
478 Пустое тело функции.
```

<a id="sym-512435"></a>

## FMoviePipelineCameraCutInfo::FMoviePipelineCameraCutInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 526 · function

```
FMoviePipelineCameraCutInfo::FMoviePipelineCameraCutInfo()
```

AST · строки 526–538

```
527 Инициализирует — : bEmulateFirstFrameMotionBlur(true) , NumTemporalSamples(0) , NumSpatialSamples(0) , NumTiles(0, 0) , State(EMovieRenderShotState::Uninitialized) , bHasEvaluatedMotionBlurFrame(false) , NumEngineWarmUpFramesRemaining(0) , NumEngineCoolDownFramesRemaining(0) , bNeedsAudioResetOnRenderStart(false) , VersionNumber(0)
537 Пустое тело функции.
```

<a id="sym-512436"></a>

## FMoviePipelineCameraCutInfo::IsInitialized

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 540 · function

```
bool FMoviePipelineCameraCutInfo::IsInitialized() const
```

Результат определяет оператор != для левого операнда State и правого операнда EMovieRenderShotState::Uninitialized.

AST · строки 540–540

```
540 Возвращает State != EMovieRenderShotState::Uninitialized
```

<a id="sym-512437"></a>

## FMoviePipelineCameraCutInfo::SetNextStateAfter

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 541 · prototype

```
void FMoviePipelineCameraCutInfo::SetNextStateAfter(const EMovieRenderShotState InCurrentState)
```

[Разбор связанной реализации](symbols-0513.md#sym-512401)

<a id="sym-512438"></a>

## FMoviePipelineCameraCutInfo::CalculateWorkMetrics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 542 · prototype

```
void FMoviePipelineCameraCutInfo::CalculateWorkMetrics()
```

[Разбор связанной реализации](symbols-0513.md#sym-512398)

<a id="sym-512439"></a>

## FMoviePipelineCameraCutInfo::GetOutputFrameCountEstimate

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 545 · prototype

```
FFrameNumber FMoviePipelineCameraCutInfo::GetOutputFrameCountEstimate() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512397)

<a id="sym-512440"></a>

## FMoviePipelineFrameOutputState::FTimeData::FTimeData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 631 · function

```
FMoviePipelineFrameOutputState::FTimeData::FTimeData()
```

AST · строки 631–637

```
632 Инициализирует — : MotionBlurFraction(0.f) , FrameDeltaTime(0.0) , WorldSeconds(0.0) , TimeDilation(1.f)
636 Пустое тело функции.
```

<a id="sym-512441"></a>

## FMoviePipelineFrameOutputState::FTimeData::ResetPerFrameData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 654 · function

```
void FMoviePipelineFrameOutputState::FTimeData::ResetPerFrameData()
```

AST · строки 654–659

```
656 Записывает в MotionBlurFraction значение 0.f
657 Записывает в FrameDeltaTime значение 0.0
658 Записывает в TimeDilation значение 1.f
```

<a id="sym-512442"></a>

## FMoviePipelineFrameOutputState::FTimeData::IsTimeDilated

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 661 · function

```
bool FMoviePipelineFrameOutputState::FTimeData::IsTimeDilated() const
```

AST · строки 661–661

```
661 Возвращает !FMath::IsNearlyEqual(TimeDilation, 1.f)
```

<a id="sym-512443"></a>

## FMoviePipelineFrameOutputState::FMoviePipelineFrameOutputState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 664 · function

```
FMoviePipelineFrameOutputState::FMoviePipelineFrameOutputState()
```

AST · строки 664–678

```
665 Инициализирует — : OutputFrameNumber(-1) , ShotCount(0) , TemporalSampleIndex(-1) , TemporalSampleCount(0)
671 Вызывает check(OutputFrameNumber == -1)
674 Вызывает check(TemporalSampleIndex == -1)
676 Вызывает ResetPerFrameData()
677 Вызывает ResetPerShotData()
```

<a id="sym-512444"></a>

## FMoviePipelineFrameOutputState::IsFirstTemporalSample

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 681 · function

```
bool FMoviePipelineFrameOutputState::IsFirstTemporalSample() const
```

Результат определяет оператор == для левого операнда TemporalSampleIndex и правого операнда 0.

AST · строки 681–681

```
681 Возвращает TemporalSampleIndex == 0
```

<a id="sym-512445"></a>

## FMoviePipelineFrameOutputState::IsLastTemporalSample

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 682 · function

```
bool FMoviePipelineFrameOutputState::IsLastTemporalSample() const
```

AST · строки 682–682

```
682 Возвращает TemporalSampleIndex == (TemporalSampleCount - 1)
```

<a id="sym-512446"></a>

## FMoviePipelineFrameOutputState::ResetPerFrameData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 727 · function

```
void FMoviePipelineFrameOutputState::ResetPerFrameData()
```

AST · строки 727–740

```
729 Вызывает TimeData.ResetPerFrameData()
730 Записывает в bSkipRendering значение false
731 Записывает в bCaptureRendering значение false
732 Записывает в bDiscardRenderResult значение false
733 Записывает в SourceFrameNumber значение 0
734 Записывает в SourceTimeCode значение FTimecode()
735 Записывает в EffectiveFrameNumber значение 0
736 Записывает в EffectiveTimeCode значение FTimecode()
737 Записывает в CurrentShotSourceFrameNumber значение 0
738 Записывает в CurrentShotSourceTimeCode значение FTimecode()
739 Вызывает FileMetadata.Reset()
```

<a id="sym-512447"></a>

## FMoviePipelineFrameOutputState::ResetPerShotData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 742 · function

```
void FMoviePipelineFrameOutputState::ResetPerShotData()
```

AST · строки 742–750

```
744 Записывает в ShotOutputFrameNumber значение -1
745 Записывает в ShotSamplesRendered значение 0
746 Записывает в ShotIndex значение 0
747 Записывает в TemporalSampleCount значение 0
748 Вызывает CameraName.Reset()
749 Вызывает ShotName.Reset()
```

<a id="sym-512448"></a>

## FMoviePipelineFrameOutputState::operator ==

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 797 · function

```
bool FMoviePipelineFrameOutputState::operator ==(const FMoviePipelineFrameOutputState & InRHS) const
```

AST · строки 797–812

```
802 Возвращает OutputFrameNumber == InRHS.OutputFrameNumber && // TemporalSampleIndex == InRHS.TemporalSampleIndex && // FMath::IsNearlyEqual(MotionBlurFraction,InRHS.MotionBlurFraction) && // FMath::IsNearlyEqual(FrameDeltaTime, InRHS.FrameDeltaTime) && // FMath::IsNearlyEqual(WorldSeconds, InRHS.WorldSeconds) && SourceFrameNumber == InRHS.SourceFrameNumber && SourceTimeCode == InRHS.SourceTimeCode && EffectiveFrameNumber == InRHS.EffectiveFrameNumber && EffectiveTimeCode == InRHS.EffectiveTimeCode
```

<a id="sym-512449"></a>

## FMoviePipelineFrameOutputState::operator !=

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 814 · function

```
bool FMoviePipelineFrameOutputState::operator !=(const FMoviePipelineFrameOutputState & InRHS) const
```

AST · строки 814–817

```
816 Возвращает !(*this == InRHS)
```

<a id="sym-512450"></a>

## FMoviePipelineFrameOutputState::operator <

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 819 · function

```
bool FMoviePipelineFrameOutputState::operator <(const FMoviePipelineFrameOutputState & InRHS) const
```

Результат определяет оператор < для левого операнда this->OutputFrameNumber и правого операнда InRHS.OutputFrameNumber.

AST · строки 819–822

```
821 Возвращает this->OutputFrameNumber < InRHS.OutputFrameNumber
```

<a id="sym-512451"></a>

## GetTypeHash

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 824 · function

```
uint32 GetTypeHash(FMoviePipelineFrameOutputState OutputState)
```

Возвращает результат GetTypeHash с аргументами OutputState.OutputFrameNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–827

```
826 Возвращает GetTypeHash(OutputState.OutputFrameNumber)
```

<a id="sym-512452"></a>

## FMoviePipelineFormatArgs::FMoviePipelineFormatArgs

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 835 · function

```
FMoviePipelineFormatArgs::FMoviePipelineFormatArgs()
```

AST · строки 835–838

```
836 Инициализирует — : InJob(nullptr)
837 Пустое тело функции.
```

<a id="sym-512453"></a>

## FMoviePipelineFilenameResolveParams::FMoviePipelineFilenameResolveParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 858 · function

```
FMoviePipelineFilenameResolveParams::FMoviePipelineFilenameResolveParams()
```

AST · строки 858–872

```
859 Инициализирует — : FrameNumber(0) , FrameNumberShot(0) , FrameNumberRel(0) , FrameNumberShotRel(0) , ZeroPadFrameNumberCount(0) , bForceRelativeFrameNumbers(false) , InitializationTime(0) , InitializationVersion(0) , Job(nullptr) , CameraIndex(-1) , ShotOverride(nullptr) , AdditionalFrameNumberOffset(0)
871 Пустое тело функции.
```

<a id="sym-512454"></a>

## FMoviePipelineRenderPassMetrics::FMoviePipelineRenderPassMetrics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 957 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMoviePipelineRenderPassMetrics::FMoviePipelineRenderPassMetrics()
```

Явное объявление · строки 957–957

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-512455"></a>

## FMoviePipelineRenderPassMetrics::~FMoviePipelineRenderPassMetrics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 958 · prototype

```
FMoviePipelineRenderPassMetrics::~FMoviePipelineRenderPassMetrics()
```

Явное объявление · строки 958–958

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-512456"></a>

## FMoviePipelineRenderPassMetrics::FMoviePipelineRenderPassMetrics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 959 · prototype

```
FMoviePipelineRenderPassMetrics::FMoviePipelineRenderPassMetrics(const FMoviePipelineRenderPassMetrics &)
```

Явное объявление · строки 959–959

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-512457"></a>

## FMoviePipelineRenderPassMetrics::FMoviePipelineRenderPassMetrics

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 960 · prototype

```
FMoviePipelineRenderPassMetrics::FMoviePipelineRenderPassMetrics(FMoviePipelineRenderPassMetrics &&)
```

Явное объявление · строки 960–960

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-512458"></a>

## FMoviePipelineRenderPassMetrics::operator =

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 961 · prototype

```
FMoviePipelineRenderPassMetrics & FMoviePipelineRenderPassMetrics::operator =(const FMoviePipelineRenderPassMetrics &)
```

Явное объявление · строки 961–961

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-512459"></a>

## FMoviePipelineRenderPassMetrics::operator =

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 962 · prototype

```
FMoviePipelineRenderPassMetrics & FMoviePipelineRenderPassMetrics::operator =(FMoviePipelineRenderPassMetrics &&)
```

Явное объявление · строки 962–962

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-512460"></a>

## FMoviePipelineRenderPassMetrics::GetTileIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 997 · function

```
int32 FMoviePipelineRenderPassMetrics::GetTileIndex() const
```

AST · строки 997–1000

```
999 Возвращает (TileIndexes.Y * TileCounts.Y) + TileIndexes.X
```

<a id="sym-512461"></a>

## FMoviePipelineRenderPassMetrics::GetTileCount

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1002 · function

```
int32 FMoviePipelineRenderPassMetrics::GetTileCount() const
```

AST · строки 1002–1005

```
1004 Возвращает (TileCounts.X * TileCounts.Y)
```

<a id="sym-512462"></a>

## MoviePipeline::FMoviePipelineRenderPassInitSettings::FMoviePipelineRenderPassInitSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1107 · prototype

```
MoviePipeline::FMoviePipelineRenderPassInitSettings::FMoviePipelineRenderPassInitSettings()
```

[Разбор связанной реализации](symbols-0513.md#sym-512402)

<a id="sym-512463"></a>

## MoviePipeline::FMoviePipelineRenderPassInitSettings::FMoviePipelineRenderPassInitSettings

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1109 · function

```
MoviePipeline::FMoviePipelineRenderPassInitSettings::FMoviePipelineRenderPassInitSettings(ERHIFeatureLevel::Type InFeatureLevel,const FIntPoint & InBackbufferResolution,const FIntPoint & InTileCount)
```

AST · строки 1109–1114

```
1110 Инициализирует — : BackbufferResolution(InBackbufferResolution) , TileCount(InTileCount) , FeatureLevel(InFeatureLevel)
1113 Пустое тело функции.
```

<a id="sym-512464"></a>

## MoviePipeline::FCompositePassInfo::FCompositePassInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1128 · function

```
MoviePipeline::FCompositePassInfo::FCompositePassInfo()
```

AST · строки 1128–1128

```
1128 Пустое тело функции.
```

<a id="sym-512465"></a>

## FImagePixelDataPayload::FImagePixelDataPayload

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1152 · function

```
FImagePixelDataPayload::FImagePixelDataPayload()
```

AST · строки 1152–1156

```
1153 Инициализирует — : bRequireTransparentOutput(false) , SortingOrder(TNumericLimits<int32>::Max()) , bCompositeToFinalImage(false)
1156 Пустое тело функции.
```

<a id="sym-512466"></a>

## FImagePixelDataPayload::Copy

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1158 · function

```
TSharedRef<FImagePixelDataPayload> FImagePixelDataPayload::Copy() const
```

AST · строки 1158–1161

```
1160 Возвращает MakeShared<FImagePixelDataPayload>(*this)
```

<a id="sym-512467"></a>

## FImagePixelDataPayload::GetAccumulatorSize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1163 · function

```
FIntPoint FImagePixelDataPayload::GetAccumulatorSize() const
```

Возвращает результат FIntPoint с аргументами SampleState.TileSize.X * SampleState.TileCounts.X, SampleState.TileSize.Y * SampleState.TileCounts.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1163–1166

```
1165 Возвращает FIntPoint(SampleState.TileSize.X * SampleState.TileCounts.X, SampleState.TileSize.Y * SampleState.TileCounts.Y)
```

<a id="sym-512468"></a>

## FImagePixelDataPayload::GetOverlappedOffset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1168 · function

```
FIntPoint FImagePixelDataPayload::GetOverlappedOffset() const
```

AST · строки 1168–1171

```
1170 Возвращает SampleState.OverlappedOffset
```

<a id="sym-512469"></a>

## FImagePixelDataPayload::GetOverlappedSubpixelShift

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1173 · function

```
FVector2D FImagePixelDataPayload::GetOverlappedSubpixelShift() const
```

AST · строки 1173–1176

```
1175 Возвращает SampleState.OverlappedSubpixelShift
```

<a id="sym-512470"></a>

## FImagePixelDataPayload::GetWeightFunctionParams

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1178 · function

```
void FImagePixelDataPayload::GetWeightFunctionParams(MoviePipeline::FTileWeight1D & WeightFunctionX,MoviePipeline::FTileWeight1D & WeightFunctionY) const
```

AST · строки 1178–1182

```
1180 Вызывает WeightFunctionX.InitHelper(SampleState.OverlappedPad.X, SampleState.TileSize.X, SampleState.OverlappedPad.X)
1181 Вызывает WeightFunctionY.InitHelper(SampleState.OverlappedPad.Y, SampleState.TileSize.Y, SampleState.OverlappedPad.Y)
```

<a id="sym-512471"></a>

## FImagePixelDataPayload::GetOverlapPaddedSize

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1184 · function

```
FIntPoint FImagePixelDataPayload::GetOverlapPaddedSize() const
```

AST · строки 1184–1189

```
1186 Возвращает FIntPoint( (SampleState.TileSize.X + 2 * SampleState.OverlappedPad.X), (SampleState.TileSize.Y + 2 * SampleState.OverlappedPad.Y))
```

<a id="sym-512472"></a>

## FImagePixelDataPayload::GetOverlapPaddedSizeIsValid

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1191 · function

```
bool FImagePixelDataPayload::GetOverlapPaddedSizeIsValid(const FIntPoint InRawSize) const
```

AST · строки 1191–1195

```
1193 Возвращает (SampleState.TileSize.X + 2 * SampleState.OverlappedPad.X == InRawSize.X) && (SampleState.TileSize.Y + 2 * SampleState.OverlappedPad.Y == InRawSize.Y)
```

<a id="sym-512473"></a>

## FImagePixelDataPayload::IsFirstTile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1198 · function

```
bool FImagePixelDataPayload::IsFirstTile() const
```

AST · строки 1198–1201

```
1200 Возвращает SampleState.TileIndexes.X == 0 && SampleState.TileIndexes.Y == 0 && SampleState.SpatialSampleIndex == 0
```

<a id="sym-512474"></a>

## FImagePixelDataPayload::IsLastTile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1204 · function

```
bool FImagePixelDataPayload::IsLastTile() const
```

AST · строки 1204–1209

```
1206 Возвращает SampleState.TileIndexes.X == SampleState.TileCounts.X - 1 && SampleState.TileIndexes.Y == SampleState.TileCounts.Y - 1 && SampleState.SpatialSampleIndex == SampleState.SpatialSampleCount - 1
```

<a id="sym-512475"></a>

## FImagePixelDataPayload::IsFirstTemporalSample

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1211 · function

```
bool FImagePixelDataPayload::IsFirstTemporalSample() const
```

Результат определяет оператор == для левого операнда SampleState.TemporalSampleIndex и правого операнда 0.

AST · строки 1211–1214

```
1213 Возвращает SampleState.TemporalSampleIndex == 0
```

<a id="sym-512476"></a>

## FImagePixelDataPayload::IsLastTemporalSample

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1216 · function

```
bool FImagePixelDataPayload::IsLastTemporalSample() const
```

AST · строки 1216–1219

```
1218 Возвращает SampleState.TemporalSampleIndex == SampleState.TemporalSampleCount - 1
```

<a id="sym-512477"></a>

## FMoviePipelineMergerOutputFrame::FMoviePipelineMergerOutputFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1225 · function

```
FMoviePipelineMergerOutputFrame::FMoviePipelineMergerOutputFrame()
```

AST · строки 1225–1225

```
1225 Пустое тело функции.
```

<a id="sym-512478"></a>

## FMoviePipelineMergerOutputFrame::~FMoviePipelineMergerOutputFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1226 · prototype

```
FMoviePipelineMergerOutputFrame::~FMoviePipelineMergerOutputFrame()
```

Явное объявление · строки 1226–1226

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-512479"></a>

## FMoviePipelineMergerOutputFrame::operator =

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1228 · function

```
FMoviePipelineMergerOutputFrame & FMoviePipelineMergerOutputFrame::operator =(FMoviePipelineMergerOutputFrame && InOther)
```

Границы Ctags · строки 1228–1235

```
1230 Записывает в FrameOutputState значение InOther.FrameOutputState
1231 Записывает в ExpectedRenderPasses значение InOther.ExpectedRenderPasses
1232 Записывает в ImageOutputData значение MoveTemp(InOther.ImageOutputData)
1234 Возвращает *this
```

<a id="sym-512480"></a>

## FMoviePipelineMergerOutputFrame::FMoviePipelineMergerOutputFrame

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1236 · function

```
FMoviePipelineMergerOutputFrame::FMoviePipelineMergerOutputFrame(FMoviePipelineMergerOutputFrame && InOther)
```

AST · строки 1236–1241

```
1237 Инициализирует — : FrameOutputState(InOther.FrameOutputState) , ExpectedRenderPasses(InOther.ExpectedRenderPasses) , ImageOutputData(MoveTemp(InOther.ImageOutputData))
1240 Пустое тело функции.
```

<a id="sym-512481"></a>

## FMoviePipelineMergerOutputFrame::HasDataFromMultipleCameras

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1243 · function

```
bool FMoviePipelineMergerOutputFrame::HasDataFromMultipleCameras() const
```

AST · строки 1243–1254

```
1245 Объявляет — TMap<FString, int32> CameraNameUseCounts;
1246 Перебор — for(const FMoviePipelinePassIdentifier& PassIdentifier : ExpectedRenderPasses)
1248   Обновляет CameraNameUseCounts.FindOrAdd(PassIdentifier.CameraName) операцией += с 1
1253 Возвращает CameraNameUseCounts.Num() > 1
```

<a id="sym-512482"></a>

## FMoviePipelineMergerOutputFrame::HasDataFromMultipleRenderPasses

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1256 · function

```
bool FMoviePipelineMergerOutputFrame::HasDataFromMultipleRenderPasses(const TArray<MoviePipeline::FCompositePassInfo> & InCompositedPasses) const
```

AST · строки 1256–1271

```
1258 Объявляет — TMap<FString, int32> RenderPassUseCounts;
1259 Перебор — for (const FMoviePipelinePassIdentifier& PassIdentifier : ExpectedRenderPasses)
1261   Обновляет RenderPassUseCounts.FindOrAdd(PassIdentifier.Name) операцией += с 1
1265 Перебор — for (const MoviePipeline::FCompositePassInfo& CompositePass : InCompositedPasses)
1267   Вызывает RenderPassUseCounts.Remove(CompositePass.PassIdentifier.Name)
1270 Возвращает RenderPassUseCounts.Num() > 1
```

<a id="sym-512483"></a>

## MoviePipeline::IMoviePipelineOutputMerger::QueueOutputFrame_GameThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1305 · prototype

```
FMoviePipelineMergerOutputFrame & MoviePipeline::IMoviePipelineOutputMerger::QueueOutputFrame_GameThread(const FMoviePipelineFrameOutputState & CachedOutputState)
```

Явное объявление · строки 1305–1305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-512484"></a>

## MoviePipeline::IMoviePipelineOutputMerger::OnCompleteRenderPassDataAvailable_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1306 · prototype

```
void MoviePipeline::IMoviePipelineOutputMerger::OnCompleteRenderPassDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

Явное объявление · строки 1306–1306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-512485"></a>

## MoviePipeline::IMoviePipelineOutputMerger::OnSingleSampleDataAvailable_AnyThread

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1307 · prototype

```
void MoviePipeline::IMoviePipelineOutputMerger::OnSingleSampleDataAvailable_AnyThread(TUniquePtr<FImagePixelData> && InData)
```

Явное объявление · строки 1307–1307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-512486"></a>

## MoviePipeline::IMoviePipelineOutputMerger::AbandonOutstandingWork

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1308 · prototype

```
void MoviePipeline::IMoviePipelineOutputMerger::AbandonOutstandingWork()
```

Явное объявление · строки 1308–1308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-512487"></a>

## MoviePipeline::IMoviePipelineOutputMerger::GetNumOutstandingFrames

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1309 · prototype

```
int32 MoviePipeline::IMoviePipelineOutputMerger::GetNumOutstandingFrames() const
```

Явное объявление · строки 1309–1309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-512488"></a>

## MoviePipeline::IMoviePipelineOutputMerger::~IMoviePipelineOutputMerger

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1311 · prototype

```
MoviePipeline::IMoviePipelineOutputMerger::~IMoviePipelineOutputMerger()
```

Явное объявление · строки 1311–1311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-512489"></a>

## MoviePipeline::FAudioState::FAudioSegment::FAudioSegment

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1318 · function

```
MoviePipeline::FAudioState::FAudioSegment::FAudioSegment()
```

AST · строки 1318–1321

```
1320 Записывает в Id значение FGuid::NewGuid()
```

<a id="sym-512490"></a>

## MoviePipeline::FAudioState::FAudioState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1334 · function

```
MoviePipeline::FAudioState::FAudioState()
```

AST · строки 1334–1341

```
1335 Инициализирует — : bIsRecordingAudio(false) , PrevUnfocusedAudioMultiplier(1.f) , PrevRenderEveryTickValue(1) , PrevNeverMuteNRTAudioValue(0) , PrevAudioLatencyCompensationFrames(0) , bPrevAllowBackgroundAudio(false)
1341 Пустое тело функции.
```

<a id="sym-512491"></a>

## MoviePipeline::FMoviePipelineOutputFutureData::FMoviePipelineOutputFutureData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1413 · function

```
MoviePipeline::FMoviePipelineOutputFutureData::FMoviePipelineOutputFutureData()
```

AST · строки 1413–1416

```
1414 Инициализирует — : Shot(nullptr) , OriginSettingClass(nullptr)
1416 Пустое тело функции.
```

<a id="sym-512492"></a>

## FMoviePipelineOutputData::FMoviePipelineOutputData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1452 · function

```
FMoviePipelineOutputData::FMoviePipelineOutputData()
```

AST · строки 1452–1456

```
1453 Инициализирует — : Pipeline(nullptr) , Job(nullptr) , bSuccess(false)
1456 Пустое тело функции.
```

<a id="sym-512493"></a>

## TAsyncCompositeImage::TAsyncCompositeImage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1526 · function

```
TAsyncCompositeImage::TAsyncCompositeImage(TUniquePtr<FImagePixelData> && InPixelData,FIntPoint InOffset=FIntPoint ())
```

AST · строки 1526–1529

```
1527 Инициализирует — : ImageToComposite(MoveTemp(InPixelData)) , Offset(InOffset)
1529 Пустое тело функции.
```

<a id="sym-512494"></a>

## TAsyncCompositeImage::operator ()

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1531 · function

```
void TAsyncCompositeImage::operator ()(FImagePixelData * PixelData)
```

AST · строки 1531–1633

```
1533 Вызывает check(PixelData->GetType() == EImagePixelType::Color)
1534 Вызывает check(ImageToComposite && ImageToComposite->GetType() == EImagePixelType::Color)
1537 Объявляет — const FIntPoint SrcOffset = FIntPoint(FMath::Max(-Offset.X, 0), FMath::Max(-Offset.Y, 0));
1538 Объявляет — const FIntPoint DestOffset = FIntPoint(FMath::Max(Offset.X, 0), FMath::Max(Offset.Y, 0));
1540 Объявляет — const FIntPoint SrcSize = ImageToComposite->GetSize();
1541 Объявляет — const FIntPoint DestSize = PixelData->GetSize();
1544 Объявляет — const FIntPoint CompositeSize = FIntPoint( FMath::Min(SrcSize.X - SrcOffset.X, DestSize.X - DestOffset.X), FMath::Min(SrcSize.Y - SrcOffset.Y, DestSize.Y - DestOffset.Y));
1550 Если (!ensureMsgf(CompositeSize.X > 0 && CompositeSize.Y > 0, TEXT("Source of size (%d,%d) does not overlap destination of size (%d,%d) when offset to (%d,%d)!"), SrcSize.X, SrcSize.Y, DestSize.X, DestSize.Y, Offset.X, Offset.Y))
1553   Завершает вызов без значения
1556 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MoviePipeline::TAsyncCompositeImageFColor)
1558 Объявляет — TImagePixelData<FColor>* DestColorData = static_cast<TImagePixelData<FColor>*>(PixelData);
1559 Объявляет — TImagePixelData<FColor>* SrcColorData = static_cast<TImagePixelData<FColor>*>(ImageToComposite.Get());
1561 Вызывает ParallelFor(CompositeSize.Y, [&](int32 ScanlineIndex = 0) { for (int64 ColumnIndex = 0; ColumnIndex < CompositeSize.X; ColumnIndex++) { int64 SrcIndex = (int64(ScanlineIndex) + int64(SrcOffset.Y)) * int64(SrcColorData->GetSize().X) + int64(ColumnIndex) + int64(SrcOffset.X); int64 DstIndex = (int64(ScanlineIndex) + int64(DestOffset.Y)) * int64(DestColorData->GetSize().X) + int64(ColumnIndex) + int64(DestOffset.X); FColor& Dst = DestColorData->Pixels[DstIndex]; FColor& Src = SrcColorData->Pixels[SrcIndex]; if (Src.A == 255) { // If the source is fully opaque then we can just stomp the destination without any calculation Dst = Src; } else if (Src.A == 0) { // If the source is fully transparent, there's no composite needed (which is true for most of our burn-in)
					}
					else
					{
						// If a pixel is partially transparent then we need to change how we comp.
						auto Lin2sRGB = [](float InSRGB) -> float
						{
							return InSRGB < 0.0031308 ? InSRGB * 12.92 : (1.055f * FMath::Pow(InSRGB, 1 / 2.4f) - 0.055f);
						};

						// To match the composite done by UMG/Viewport we need to convert from sRGB to linear and
						// undo the premultiply, then convert back to sRGB and re-premultiply,  before comping.
						// The operation done by the viewport is done in the incorrect order, so we must match
						// the incorrect behavior here.
	
						// Convert sRGB -> Linear
						FLinearColor SrcAsLinear = FLinearColor(Src);

						// Unpre-mult. The divide should be safe here as we should have a non-zero alpha to be in this branch.
						FLinearColor SrcLinearUnPremult;
						SrcLinearUnPremult.R = SrcAsLinear.R / SrcAsLinear.A;
						SrcLinearUnPremult.G = SrcAsLinear.G / SrcAsLinear.A;
						SrcLinearUnPremult.B = SrcAsLinear.B / SrcAsLinear.A;
						SrcLinearUnPremult.A = SrcAsLinear.A;

						// Convert Linear -> sRGB
						FLinearColor SrcAsSRGBUnPremult;
						SrcAsSRGBUnPremult.R = Lin2sRGB(SrcLinearUnPremult.R);
						SrcAsSRGBUnPremult.G = Lin2sRGB(SrcLinearUnPremult.G);
						SrcAsSRGBUnPremult.B = Lin2sRGB(SrcLinearUnPremult.B);
						SrcAsSRGBUnPremult.A = SrcLinearUnPremult.A;

						// Re premult now that it is in sRGB
						FLinearColor SrcAsSRGBPremult;
						SrcAsSRGBPremult.R = SrcAsSRGBUnPremult.R * SrcAsSRGBUnPremult.A;
						SrcAsSRGBPremult.G = SrcAsSRGBUnPremult.G * SrcAsSRGBUnPremult.A;
						SrcAsSRGBPremult.B = SrcAsSRGBUnPremult.B * SrcAsSRGBUnPremult.A;
						SrcAsSRGBPremult.A = SrcAsSRGBUnPremult.A;

						// Comp in sRGB (even though they're in floats) FLinearColor SrcL = SrcAsSRGBPremult; FLinearColor DstL = Dst.ReinterpretAsLinear(); FLinearColor OutL; OutL.R = SrcL.R + (DstL.R * (1.f - SrcL.A)); OutL.G = SrcL.G + (DstL.G * (1.f - SrcL.A)); OutL.B = SrcL.B + (DstL.B * (1.f - SrcL.A)); OutL.A = SrcL.A + (DstL.A * (1.f - SrcL.A)); // Quantize back to 0-255, without applying sRGB. This also clamps to 0-255. Dst = OutL.QuantizeRound(); } } })
```

<a id="sym-512495"></a>

## TAsyncCompositeImage::operator ()::__anona2e2450f0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1563 · function

```
TAsyncCompositeImage::operator ()::__anona2e2450f0102(int32 ScanlineIndex = 0)
```

Лямбда AST · строки 1563–1632

```
1562 Захват лямбды — [&]
1564 Цикл — for (int64 ColumnIndex = 0; ColumnIndex < CompositeSize.X; ColumnIndex++)
1566   Объявляет — int64 SrcIndex = (int64(ScanlineIndex) + int64(SrcOffset.Y)) * int64(SrcColorData->GetSize().X) + int64(ColumnIndex) + int64(SrcOffset.X);
1567   Объявляет — int64 DstIndex = (int64(ScanlineIndex) + int64(DestOffset.Y)) * int64(DestColorData->GetSize().X) + int64(ColumnIndex) + int64(DestOffset.X);
1569   Объявляет — FColor& Dst = DestColorData->Pixels[DstIndex];
1570   Объявляет — FColor& Src = SrcColorData->Pixels[SrcIndex];
1572   Если (Src.A == 255)
1575     Записывает в Dst значение Src
1577   Иначе
1577     Если (Src.A == 0)
1581     Иначе
1584       Объявляет — auto Lin2sRGB = [](float InSRGB) -> float { return InSRGB < 0.0031308 ? InSRGB * 12.92 : (1.055f * FMath::Pow(InSRGB, 1 / 2.4f) - 0.055f); };
1595       Объявляет — FLinearColor SrcAsLinear = FLinearColor(Src);
1598       Объявляет — FLinearColor SrcLinearUnPremult;
1599       Записывает в SrcLinearUnPremult.R значение SrcAsLinear.R / SrcAsLinear.A
1600       Записывает в SrcLinearUnPremult.G значение SrcAsLinear.G / SrcAsLinear.A
1601       Записывает в SrcLinearUnPremult.B значение SrcAsLinear.B / SrcAsLinear.A
1602       Записывает в SrcLinearUnPremult.A значение SrcAsLinear.A
1605       Объявляет — FLinearColor SrcAsSRGBUnPremult;
1606       Записывает в SrcAsSRGBUnPremult.R значение Lin2sRGB(SrcLinearUnPremult.R)
1607       Записывает в SrcAsSRGBUnPremult.G значение Lin2sRGB(SrcLinearUnPremult.G)
1608       Записывает в SrcAsSRGBUnPremult.B значение Lin2sRGB(SrcLinearUnPremult.B)
1609       Записывает в SrcAsSRGBUnPremult.A значение SrcLinearUnPremult.A
1612       Объявляет — FLinearColor SrcAsSRGBPremult;
1613       Записывает в SrcAsSRGBPremult.R значение SrcAsSRGBUnPremult.R * SrcAsSRGBUnPremult.A
1614       Записывает в SrcAsSRGBPremult.G значение SrcAsSRGBUnPremult.G * SrcAsSRGBUnPremult.A
1615       Записывает в SrcAsSRGBPremult.B значение SrcAsSRGBUnPremult.B * SrcAsSRGBUnPremult.A
1616       Записывает в SrcAsSRGBPremult.A значение SrcAsSRGBUnPremult.A
1619       Объявляет — FLinearColor SrcL = SrcAsSRGBPremult;
1620       Объявляет — FLinearColor DstL = Dst.ReinterpretAsLinear();
1622       Объявляет — FLinearColor OutL;
1623       Записывает в OutL.R значение SrcL.R + (DstL.R * (1.f - SrcL.A))
1624       Записывает в OutL.G значение SrcL.G + (DstL.G * (1.f - SrcL.A))
1625       Записывает в OutL.B значение SrcL.B + (DstL.B * (1.f - SrcL.A))
1626       Записывает в OutL.A значение SrcL.A + (DstL.A * (1.f - SrcL.A))
1629       Записывает в Dst значение OutL.QuantizeRound()
```

<a id="sym-512496"></a>

## TAsyncCompositeImage::operator ()::__anona2e2450f0102::__anona2e2450f0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1585 · function

```
float TAsyncCompositeImage::operator ()::__anona2e2450f0102::__anona2e2450f0202(float InSRGB)
```

Лямбда AST · строки 1585–1587

```
1584 Захват лямбды — []
1586 Возвращает InSRGB < 0.0031308 ? InSRGB * 12.92 : (1.055f * FMath::Pow(InSRGB, 1 / 2.4f) - 0.055f)
```

<a id="sym-512497"></a>

## TAsyncCompositeImage::TAsyncCompositeImage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1647 · function

```
TAsyncCompositeImage::TAsyncCompositeImage(TUniquePtr<FImagePixelData> && InPixelData,FIntPoint InOffset=FIntPoint ())
```

AST · строки 1647–1650

```
1648 Инициализирует — : ImageToComposite(MoveTemp(InPixelData)) , Offset(InOffset)
1650 Пустое тело функции.
```

<a id="sym-512498"></a>

## TAsyncCompositeImage::operator ()

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1652 · function

```
void TAsyncCompositeImage::operator ()(FImagePixelData * PixelData)
```

AST · строки 1652–1701

```
1654 Вызывает check(PixelData->GetType() == EImagePixelType::Float16)
1655 Вызывает check(ImageToComposite && ImageToComposite->GetType() == EImagePixelType::Color)
1658 Объявляет — const FIntPoint SrcOffset = FIntPoint(FMath::Max(-Offset.X, 0), FMath::Max(-Offset.Y, 0));
1659 Объявляет — const FIntPoint DestOffset = FIntPoint(FMath::Max(Offset.X, 0), FMath::Max(Offset.Y, 0));
1661 Объявляет — const FIntPoint SrcSize = ImageToComposite->GetSize();
1662 Объявляет — const FIntPoint DestSize = PixelData->GetSize();
1665 Объявляет — const FIntPoint CompositeSize = FIntPoint( FMath::Min(SrcSize.X - SrcOffset.X, DestSize.X - DestOffset.X), FMath::Min(SrcSize.Y - SrcOffset.Y, DestSize.Y - DestOffset.Y));
1671 Если (!ensureMsgf(CompositeSize.X > 0 && CompositeSize.Y > 0, TEXT("Source of size (%d,%d) does not overlap destination of size (%d,%d) when offset to (%d,%d)!"), SrcSize.X, SrcSize.Y, DestSize.X, DestSize.Y, Offset.X, Offset.Y))
1674   Завершает вызов без значения
1677 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MoviePipeline::TAsyncCompositeImageFFloat16Color)
1679 Объявляет — TImagePixelData<FFloat16Color>* DestColorData = static_cast<TImagePixelData<FFloat16Color>*>(PixelData);
1680 Объявляет — TImagePixelData<FColor>* SrcColorData = static_cast<TImagePixelData<FColor>*>(ImageToComposite.Get());
1681 Вызывает ParallelFor(CompositeSize.Y, [&](int32 ScanlineIndex = 0) { for (int64 ColumnIndex = 0; ColumnIndex < CompositeSize.X; ColumnIndex++) { int64 SrcIndex = (int64(ScanlineIndex) + int64(SrcOffset.Y)) * int64(SrcColorData->GetSize().X) + int64(ColumnIndex) + int64(SrcOffset.X); int64 DstIndex = (int64(ScanlineIndex) + int64(DestOffset.Y)) * int64(DestColorData->GetSize().X) + int64(ColumnIndex) + int64(DestOffset.X); FFloat16Color& Dst = DestColorData->Pixels[DstIndex]; FColor& Src = SrcColorData->Pixels[SrcIndex]; float SourceAlpha = Src.A / 255.f; FFloat16Color Out; Out.A = (Src.A / 255.f) + (Dst.A * (1.f - SourceAlpha)); Out.R = (Src.R / 255.f) + (Dst.R * (1.f - SourceAlpha)); Out.G = (Src.G / 255.f) + (Dst.G * (1.f - SourceAlpha)); Out.B = (Src.B / 255.f) + (Dst.B * (1.f - SourceAlpha)); Dst = Out; } })
```

<a id="sym-512499"></a>

## TAsyncCompositeImage::operator ()::__anona2e2450f0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1683 · function

```
TAsyncCompositeImage::operator ()::__anona2e2450f0302(int32 ScanlineIndex = 0)
```

Лямбда AST · строки 1683–1700

```
1682 Захват лямбды — [&]
1684 Цикл — for (int64 ColumnIndex = 0; ColumnIndex < CompositeSize.X; ColumnIndex++)
1686   Объявляет — int64 SrcIndex = (int64(ScanlineIndex) + int64(SrcOffset.Y)) * int64(SrcColorData->GetSize().X) + int64(ColumnIndex) + int64(SrcOffset.X);
1687   Объявляет — int64 DstIndex = (int64(ScanlineIndex) + int64(DestOffset.Y)) * int64(DestColorData->GetSize().X) + int64(ColumnIndex) + int64(DestOffset.X);
1689   Объявляет — FFloat16Color& Dst = DestColorData->Pixels[DstIndex];
1690   Объявляет — FColor& Src = SrcColorData->Pixels[SrcIndex];
1692   Объявляет — float SourceAlpha = Src.A / 255.f;
1693   Объявляет — FFloat16Color Out;
1694   Записывает в Out.A значение (Src.A / 255.f) + (Dst.A * (1.f - SourceAlpha))
1695   Записывает в Out.R значение (Src.R / 255.f) + (Dst.R * (1.f - SourceAlpha))
1696   Записывает в Out.G значение (Src.G / 255.f) + (Dst.G * (1.f - SourceAlpha))
1697   Записывает в Out.B значение (Src.B / 255.f) + (Dst.B * (1.f - SourceAlpha))
1698   Записывает в Dst значение Out
```

<a id="sym-512500"></a>

## TAsyncCompositeImage::TAsyncCompositeImage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1715 · function

```
TAsyncCompositeImage::TAsyncCompositeImage(TUniquePtr<FImagePixelData> && InPixelData,FIntPoint InOffset=FIntPoint ())
```

AST · строки 1715–1718

```
1716 Инициализирует — : ImageToComposite(MoveTemp(InPixelData)) , Offset(InOffset)
1718 Пустое тело функции.
```

<a id="sym-512501"></a>

## TAsyncCompositeImage::operator ()

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1720 · function

```
void TAsyncCompositeImage::operator ()(FImagePixelData * PixelData)
```

AST · строки 1720–1770

```
1722 Вызывает check(PixelData->GetType() == EImagePixelType::Float32)
1723 Вызывает check(ImageToComposite && ImageToComposite->GetType() == EImagePixelType::Color)
1726 Объявляет — const FIntPoint SrcOffset = FIntPoint(FMath::Max(-Offset.X, 0), FMath::Max(-Offset.Y, 0));
1727 Объявляет — const FIntPoint DestOffset = FIntPoint(FMath::Max(Offset.X, 0), FMath::Max(Offset.Y, 0));
1729 Объявляет — const FIntPoint SrcSize = ImageToComposite->GetSize();
1730 Объявляет — const FIntPoint DestSize = PixelData->GetSize();
1733 Объявляет — const FIntPoint CompositeSize = FIntPoint( FMath::Min(SrcSize.X - SrcOffset.X, DestSize.X - DestOffset.X), FMath::Min(SrcSize.Y - SrcOffset.Y, DestSize.Y - DestOffset.Y));
1739 Если (!ensureMsgf(CompositeSize.X > 0 && CompositeSize.Y > 0, TEXT("Source of size (%d,%d) does not overlap destination of size (%d,%d) when offset to (%d,%d)!"), SrcSize.X, SrcSize.Y, DestSize.X, DestSize.Y, Offset.X, Offset.Y))
1742   Завершает вызов без значения
1745 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MoviePipeline::TAsyncCompositeImageFLinearColor)
1747 Объявляет — TImagePixelData<FLinearColor>* DestColorData = static_cast<TImagePixelData<FLinearColor>*>(PixelData);
1748 Объявляет — TImagePixelData<FColor>* SrcColorData = static_cast<TImagePixelData<FColor>*>(ImageToComposite.Get());
1750 Вызывает ParallelFor(CompositeSize.Y, [&](int32 ScanlineIndex = 0) { for (int64 ColumnIndex = 0; ColumnIndex < CompositeSize.X; ColumnIndex++) { int64 SrcIndex = (int64(ScanlineIndex) + int64(SrcOffset.Y)) * int64(SrcColorData->GetSize().X) + int64(ColumnIndex) + int64(SrcOffset.X); int64 DstIndex = (int64(ScanlineIndex) + int64(DestOffset.Y)) * int64(DestColorData->GetSize().X) + int64(ColumnIndex) + int64(DestOffset.X); FLinearColor& Dst = DestColorData->Pixels[DstIndex]; FColor& Src = SrcColorData->Pixels[SrcIndex]; float SourceAlpha = Src.A / 255.f; FLinearColor Out; Out.A = (Src.A / 255.f) + (Dst.A * (1.f - SourceAlpha)); Out.R = (Src.R / 255.f) + (Dst.R * (1.f - SourceAlpha)); Out.G = (Src.G / 255.f) + (Dst.G * (1.f - SourceAlpha)); Out.B = (Src.B / 255.f) + (Dst.B * (1.f - SourceAlpha)); Dst = Out; } })
```

<a id="sym-512502"></a>

## TAsyncCompositeImage::operator ()::__anona2e2450f0402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1752 · function

```
TAsyncCompositeImage::operator ()::__anona2e2450f0402(int32 ScanlineIndex = 0)
```

Лямбда AST · строки 1752–1769

```
1751 Захват лямбды — [&]
1753 Цикл — for (int64 ColumnIndex = 0; ColumnIndex < CompositeSize.X; ColumnIndex++)
1755   Объявляет — int64 SrcIndex = (int64(ScanlineIndex) + int64(SrcOffset.Y)) * int64(SrcColorData->GetSize().X) + int64(ColumnIndex) + int64(SrcOffset.X);
1756   Объявляет — int64 DstIndex = (int64(ScanlineIndex) + int64(DestOffset.Y)) * int64(DestColorData->GetSize().X) + int64(ColumnIndex) + int64(DestOffset.X);
1758   Объявляет — FLinearColor& Dst = DestColorData->Pixels[DstIndex];
1759   Объявляет — FColor& Src = SrcColorData->Pixels[SrcIndex];
1761   Объявляет — float SourceAlpha = Src.A / 255.f;
1762   Объявляет — FLinearColor Out;
1763   Записывает в Out.A значение (Src.A / 255.f) + (Dst.A * (1.f - SourceAlpha))
1764   Записывает в Out.R значение (Src.R / 255.f) + (Dst.R * (1.f - SourceAlpha))
1765   Записывает в Out.G значение (Src.G / 255.f) + (Dst.G * (1.f - SourceAlpha))
1766   Записывает в Out.B значение (Src.B / 255.f) + (Dst.B * (1.f - SourceAlpha))
1767   Записывает в Dst значение Out
```

<a id="sym-512503"></a>

## TAsyncCropImage::TAsyncCropImage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1784 · function

```
TAsyncCropImage::TAsyncCropImage(FImageWriteTask * InParentWriteTask,const FIntRect & InCropRect)
```

AST · строки 1784–1787

```
1785 Инициализирует — : ParentWriteTask(InParentWriteTask) , CropRect(InCropRect)
1787 Пустое тело функции.
```

<a id="sym-512504"></a>

## TAsyncCropImage::TAsyncCropImage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1789 · function

```
TAsyncCropImage::TAsyncCropImage(const FIntRect & InCropRect)
```

AST · строки 1789–1792

```
1790 Инициализирует — : ParentWriteTask(nullptr) , CropRect(InCropRect)
1792 Пустое тело функции.
```

<a id="sym-512505"></a>

## TAsyncCropImage::operator ()

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1794 · function

```
void TAsyncCropImage::operator ()(FImagePixelData * PixelData)
```

AST с фрагментами · строки 1794–1851

```
1799 Объявляет — const bool bIsValidCropRegion = CropRect.Max.X > 0 && CropRect.Max.Y > 0 && CropRect.Min.X < PixelData->GetSize().X && CropRect.Min.Y < PixelData->GetSize().Y;
1800 Если (!ensureMsgf(bIsValidCropRegion, TEXT("Crop rectangle (%d, %d) to (%d, %d) does not overlap any part of the source image of size (%d, %d)"), CropRect.Min.X, CropRect.Min.Y, CropRect.Max.X, CropRect.Max.Y, PixelData->GetSize().X, PixelData->GetSize().Y))
1803   Завершает вызов без значения
1806 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(MoviePipeline::TAsyncCropImage) // In the case where the crop region extends beyond the top-left corner of the source image, keep track of that offset so that // we can read and write valid pixel locations from the source and destination images (e.g. normal crop only reads from the crop rect, but // inflationary crop can only read from the top left of the source image even if the crop rect extends beyond it). SrcOffset is the top left // of the rectangle we read from in the source image, and DestOffset is the top left of the rectangle we write to in the destination image const FIntPoint SrcOffset =
1812 Вызывает FIntPoint(FMath::Max(CropRect.Min.X, 0), FMath::Max(CropRect.Min.Y, 0))
1813 Объявляет — const FIntPoint DestOffset = FIntPoint(FMath::Max(-CropRect.Min.X, 0), FMath::Max(-CropRect.Min.Y, 0));
1816 Объявляет — TArray64<PixelType> DefaultPixels;
1817 Вызывает DefaultPixels.AddZeroed(CropRect.Size().X * CropRect.Size().Y)
1819 Объявляет — TSharedRef<FImagePixelDataPayload> NewPayload = PixelData->GetPayload<FImagePixelDataPayload>()->Copy();
1821 Объявляет — TUniquePtr<FImagePixelData> CroppedImage = MakeUnique<TImagePixelData<PixelType>>(CropRect.Size(), MoveTemp(DefaultPixels), NewPayload);
1822 Объявляет — TImagePixelData<PixelType>* DestColorData = static_cast<TImagePixelData<PixelType>*>(CroppedImage.Get());
1823 Объявляет — TImagePixelData<PixelType>* SrcColorData = static_cast<TImagePixelData<PixelType>*>(PixelData);
1828 Объявляет — const FIntPoint Size = FIntPoint( FMath::Min(CropRect.Max.X - SrcOffset.X, SrcColorData->GetSize().X), FMath::Min(CropRect.Max.Y - SrcOffset.Y, SrcColorData->GetSize().Y));
1832 Вызывает ParallelFor(Size.Y, [&](int32 ScanlineIndex = 0) { int64 DstIndex = (int64(ScanlineIndex) + int64(DestOffset.Y)) * int64(DestColorData->GetSize().X) + int64(DestOffset.X); int64 SrcIndex = (int64(ScanlineIndex) + int64(SrcOffset.Y)) * int64(SrcColorData->GetSize().X) + int64(SrcOffset.X); FMemory::Memcpy(&DestColorData->Pixels[DstIndex], &SrcColorData->Pixels[SrcIndex], Size.X * sizeof(PixelType)); })
1843 Если (ParentWriteTask)
1845   Записывает в ParentWriteTask->PixelData значение MoveTemp(CroppedImage)
1847 Иначе
1849   Записывает в OutCroppedImage значение MoveTemp(CroppedImage)
```

<a id="sym-512506"></a>

## TAsyncCropImage::operator ()::__anona2e2450f0502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderPipelineDataTypes.h, строка 1834 · function

```
TAsyncCropImage::operator ()::__anona2e2450f0502(int32 ScanlineIndex = 0)
```

Лямбда AST · строки 1834–1839

```
1833 Захват лямбды — [&]
1835 Объявляет — int64 DstIndex = (int64(ScanlineIndex) + int64(DestOffset.Y)) * int64(DestColorData->GetSize().X) + int64(DestOffset.X);
1836 Объявляет — int64 SrcIndex = (int64(ScanlineIndex) + int64(SrcOffset.Y)) * int64(SrcColorData->GetSize().X) + int64(SrcOffset.X);
1838 Вызывает FMemory::Memcpy(&DestColorData->Pixels[DstIndex], &SrcColorData->Pixels[SrcIndex], Size.X * sizeof(PixelType))
```

<a id="sym-512507"></a>

## FImageTilePlane::FImageTilePlane

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 24 · function

```
FImageTilePlane::FImageTilePlane()
```

AST · строки 24–29

```
25 Инициализирует — : SizeX(0) , SizeY(0) , AccumulationWeight(0.0f)
28 Пустое тело функции.
```

<a id="sym-512508"></a>

## FImageTilePlane::Init

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 37 · prototype

```
UE_API void FImageTilePlane::Init(int32 InSizeX,int32 InSizeY)
```

[Разбор связанной реализации](symbols-0511.md#sym-510027)

Комментарий исходника

```
Initialize the memory. Before using the memory, we also will need a call to ZeroPlane.

@param InSizeX - Horizontal size of the tile.
@param InSizeY - Vertical size of the tile.
```

<a id="sym-512509"></a>

## FImageTilePlane::ZeroPlane

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 42 · prototype

```
UE_API void FImageTilePlane::ZeroPlane()
```

[Разбор связанной реализации](symbols-0511.md#sym-510028)

Комментарий исходника

```
Zeroes the accumulation. Assumes the data is already allocated.
```

<a id="sym-512510"></a>

## FImageTilePlane::Reset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 47 · prototype

```
UE_API void FImageTilePlane::Reset()
```

[Разбор связанной реализации](symbols-0511.md#sym-510029)

Комментарий исходника

```
Frees the memory and resets the sizes
```

<a id="sym-512511"></a>

## FImageTilePlane::AccumulateSinglePlane

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 60 · prototype

```
UE_API void FImageTilePlane::AccumulateSinglePlane(const TArray64<float> & InRawData,int32 InSizeX,int32 InSizeY,float InSampleWeight,int InSampleOffsetX,int InSampleOffsetY)
```

[Разбор связанной реализации](symbols-0511.md#sym-510030)

Комментарий исходника

```
Accumulate a single tile to this plane. The raw data must be the exact size of the tile. In general, SampleOffsetX/SampleOffsetY will be 0 or 1.
In most cases it is zero, but but if a sample has a subpixel offset after the last sample, it will affect the first sample of the next pixel.
All accumulating assumes edge clamping.

@param InRawData - Raw data to accumulate
@param InRawSizeX - Width of the tile. Must exactly match.
@param InRawSizeY - Height of the tile. Must exactly match.
@param InSampleOffsetX - Pixel offset of the tile (in X)
@param InSampleOffsetY - Pixel offset of the tile (in Y)
```

<a id="sym-512512"></a>

## FImageTileAccumulator::FImageTileAccumulator

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 84 · function

```
FImageTileAccumulator::FImageTileAccumulator()
```

AST · строки 84–93

```
85 Инициализирует — : TileSizeX(0) , TileSizeY(0) , NumTilesX(0) , NumTilesY(0) , NumChannels(0) , KernelRadius(1.0f) , AccumulationGamma(1.0f)
92 Пустое тело функции.
```

<a id="sym-512513"></a>

## FImageTileAccumulator::InitMemory

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 104 · prototype

```
UE_API void FImageTileAccumulator::InitMemory(int InTileSizeX,int InTileSizeY,int InNumTilesX,int InNumTilesY,int InNumChannels)
```

[Разбор связанной реализации](symbols-0511.md#sym-510031)

Комментарий исходника

```
Allocates memory.

@param InTileSizeX - Horizontal tile size.
@param InTileSizeY - Vertical tile size.
@param InNumTilesX - Num horizontal tiles.
@param InNumTilesY - Num vertical tiles.
@param InNumChannels - Num Channels.
```

<a id="sym-512514"></a>

## FImageTileAccumulator::ZeroPlanes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 111 · prototype

```
UE_API void FImageTileAccumulator::ZeroPlanes()
```

[Разбор связанной реализации](symbols-0511.md#sym-510032)

Комментарий исходника

```
Initializes memory.

Resets the memory to 0s so that we can start a new frame.
```

<a id="sym-512515"></a>

## FImageTileAccumulator::Reset

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 116 · prototype

```
UE_API void FImageTileAccumulator::Reset()
```

[Разбор связанной реализации](symbols-0511.md#sym-510033)

Комментарий исходника

```
Resets the memory.
```

<a id="sym-512516"></a>

## FImageTileAccumulator::GetPlaneIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 125 · prototype

```
UE_API int32 FImageTileAccumulator::GetPlaneIndex(int32 InTileX,int32 InTileY,int32 InChannel) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510034)

Комментарий исходника

```
Get the tile index in the ImagePlanes list.

@param InTileX - Horizontal tile.
@param InTileY - Vertical tile.
@param InChannel - Channel index.
```

<a id="sym-512517"></a>

## FImageTileAccumulator::AtPlaneData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 134 · prototype

```
UE_API FImageTilePlane & FImageTileAccumulator::AtPlaneData(int32 InTileX,int32 InTileY,int32 InChannel)
```

[Разбор связанной реализации](symbols-0511.md#sym-510035)

Комментарий исходника

```
Get the data for the appropriate tile.

@param InTileX - Horizontal tile.
@param InTileY - Vertical tile.
@param InChannel - Channel index.
```

<a id="sym-512518"></a>

## FImageTileAccumulator::AtPlaneData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 143 · prototype

```
UE_API const FImageTilePlane & FImageTileAccumulator::AtPlaneData(int32 InTileX,int32 InTileY,int32 InChannel) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510036)

Комментарий исходника

```
Get the data for the appropriate tile.

@param InTileX - Horizontal tile.
@param InTileY - Vertical tile.
@param InChannel - Channel index.
```

<a id="sym-512519"></a>

## FImageTileAccumulator::AccumulateTile

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 157 · prototype

```
UE_API void FImageTileAccumulator::AccumulateTile(const TArray64<float> & InRawData,int32 InRawSizeX,int32 InRawSizeY,int InRawChannel,FVector2D InSubpixelOffset)
```

[Разбор связанной реализации](symbols-0511.md#sym-510037)

Комментарий исходника

```
Given a tile and its subpixel offset, accumulate this tile to all of the image planes.

The raw sizes should exactly match the tile size. The SubpixelOffset should be in the range of [0,1).
AccumulateTile() then figures out which tiles it touches, and accumulates them.

@param InRawData - Tile to add.
@param InRawSizeX - Width of the tile. Should exactly match the size of the internal channel planes.
@param InRawSizeY - Height of the tile. Should exactly match the size of the internal channel planes.
@param InRawChannel - Which channel to accumulate to.
@param InSubpixelOffset - The offset, which affects which tiles get accumulated to.
```

<a id="sym-512520"></a>

## FImageTileAccumulator::CalcSampleWeight

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 164 · prototype

```
UE_API float FImageTileAccumulator::CalcSampleWeight(float InDistance) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510038)

Комментарий исходника

```
Given the dstance from a sample, calculate the weight.

@param InDistance - The distance from the sample to the pixel center.
```

<a id="sym-512521"></a>

## FImageTileAccumulator::AccumulatePixelData

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 174 · prototype

```
UE_API void FImageTileAccumulator::AccumulatePixelData(const FImagePixelData & InPixelData,int32 InTileX,int32 InTileY,FVector2D InSubpixelOffset)
```

[Разбор связанной реализации](symbols-0511.md#sym-510039)

Комментарий исходника

```
Given a rendered tile, accumulate the data to the full size image.

@param InPixelData - Raw pixel data.
@param InTileX - Tile index in X.
@param InTileY - Tile index in Y.
@param InSubPixelOffset - SubPixel offset, should be in the range [0,1)
```

<a id="sym-512522"></a>

## FImageTileAccumulator::FetchFinalPixelDataByte

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 184 · prototype

```
UE_API void FImageTileAccumulator::FetchFinalPixelDataByte(TArray64<FColor> & OutPixelData) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510042)

Комментарий исходника

```
After accumulation is finished, fetch the final image as bytes. In theory we don't need this, because we could
just fetch as LinearColor and convert to bytes. But the largest size asked for is 45k x 22.5k, which is 1B pixels.
So fetching as LinearColor would create a 16GB intermediary image, so it's worth having an option to fetch
straight to FColors.

@param FImagePixelData - Finished pixel data.
```

<a id="sym-512523"></a>

## FImageTileAccumulator::FetchFinalPixelDataLinearColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 191 · prototype

```
UE_API void FImageTileAccumulator::FetchFinalPixelDataLinearColor(TArray64<FLinearColor> & OutPixelData) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510043)

Комментарий исходника

```
After accumulation is finished, fetch the final image as linear colors

@param FImagePixelData - Finished pixel data.
```

<a id="sym-512524"></a>

## FImageTileAccumulator::FetchFinalPlaneScale

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 198 · prototype

```
UE_API void FImageTileAccumulator::FetchFinalPlaneScale(TArray<float> & PlaneScale) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510041)

Комментарий исходника

```
After accumulation is finished, fetch the final scale of each plane.

@param PlaneScale - Final scale for each plane.
```

<a id="sym-512525"></a>

## FImageTileAccumulator::FetchFullImageValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineCore/Public/MovieRenderTileImage.h, строка 208 · prototype

```
UE_API void FImageTileAccumulator::FetchFullImageValue(float Rgba[4],const TArray<float> & PlaneScale,int32 FullX,int32 FullY) const
```

[Разбор связанной реализации](symbols-0511.md#sym-510040)

Комментарий исходника

```
Grab a single pixel from the full res tile and scale it by the appropriate Scale value.

@param Rgba - Found pixel value.
@param PlaneScale - The scales of each channel plane.
@param FullX - X position of the full res image.
@param FullY - Y position of the full res image.
```

<a id="sym-512526"></a>

## UAssetDefinition_PipelinePrimaryConfig::OpenAssets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelinePrimaryConfig.cpp, строка 15 · function

```
EAssetCommandResult UAssetDefinition_PipelinePrimaryConfig::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 15–32

```
17 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
18 Если (AssetEditorSubsystem)
20   Объявляет — UMoviePipelineAssetEditor* AssetEditor = NewObject<UMoviePipelineAssetEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
21   Если (AssetEditor)
23     Перебор — for (UMoviePipelinePrimaryConfig* PrimaryConfig : OpenArgs.LoadObjects<UMoviePipelinePrimaryConfig>())
25       Вызывает AssetEditor->SetObjectToEdit(PrimaryConfig)
26       Вызывает AssetEditor->Initialize()
31 Возвращает EAssetCommandResult::Handled
```

<a id="sym-512527"></a>

## UAssetDefinition_PipelinePrimaryConfig::GetAssetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelinePrimaryConfig.h, строка 17 · function

```
FText UAssetDefinition_PipelinePrimaryConfig::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_PipelinePrimaryConfig", "Movie Pipeline Primary Config". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_PipelinePrimaryConfig", "Movie Pipeline Primary Config")
```

<a id="sym-512528"></a>

## UAssetDefinition_PipelinePrimaryConfig::GetAssetColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelinePrimaryConfig.h, строка 18 · function

```
FLinearColor UAssetDefinition_PipelinePrimaryConfig::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(78, 40, 165))
```

<a id="sym-512529"></a>

## UAssetDefinition_PipelinePrimaryConfig::GetAssetClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelinePrimaryConfig.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PipelinePrimaryConfig::GetAssetClass() const
```

Возвращает результат UMoviePipelinePrimaryConfig::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UMoviePipelinePrimaryConfig::StaticClass()
```

<a id="sym-512530"></a>

## UAssetDefinition_PipelinePrimaryConfig::GetAssetCategories

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelinePrimaryConfig.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PipelinePrimaryConfig::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Cinematics };
23 Возвращает Categories
```

<a id="sym-512531"></a>

## UAssetDefinition_PipelinePrimaryConfig::OpenAssets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelinePrimaryConfig.h, строка 25 · prototype

```
EAssetCommandResult UAssetDefinition_PipelinePrimaryConfig::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512526)

<a id="sym-512532"></a>

## UAssetDefinition_PipelineQueue::OpenAssets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelineQueue.cpp, строка 12 · function

```
EAssetCommandResult UAssetDefinition_PipelineQueue::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 12–30

```
14 Если (UMoviePipelineQueue* ValidQueue = OpenArgs.LoadFirstValid<UMoviePipelineQueue>())
16   Объявляет — UMoviePipelineQueueSubsystem* Subsystem = GEditor->GetEditorSubsystem<UMoviePipelineQueueSubsystem>();
17   Вызывает check(Subsystem)
19   Если (Subsystem->LoadQueue(ValidQueue))
21     Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
22     Если (const TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager())
24       Вызывает LevelEditorTabManager->TryInvokeTab(FMovieRenderPipelineEditorModule::MoviePipelineQueueTabName)
29 Возвращает EAssetCommandResult::Handled
```

<a id="sym-512533"></a>

## UAssetDefinition_PipelineQueue::GetAssetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelineQueue.h, строка 17 · function

```
FText UAssetDefinition_PipelineQueue::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_PipelineQueue", "Movie Pipeline Queue". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_PipelineQueue", "Movie Pipeline Queue")
```

<a id="sym-512534"></a>

## UAssetDefinition_PipelineQueue::GetAssetColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelineQueue.h, строка 18 · function

```
FLinearColor UAssetDefinition_PipelineQueue::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(78, 40, 165))
```

<a id="sym-512535"></a>

## UAssetDefinition_PipelineQueue::GetAssetClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelineQueue.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PipelineQueue::GetAssetClass() const
```

Возвращает результат UMoviePipelineQueue::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UMoviePipelineQueue::StaticClass()
```

<a id="sym-512536"></a>

## UAssetDefinition_PipelineQueue::GetAssetCategories

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelineQueue.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PipelineQueue::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Cinematics };
23 Возвращает Categories
```

<a id="sym-512537"></a>

## UAssetDefinition_PipelineQueue::OpenAssets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelineQueue.h, строка 25 · prototype

```
EAssetCommandResult UAssetDefinition_PipelineQueue::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512532)

<a id="sym-512538"></a>

## UAssetDefinition_PipelineShotConfig::OpenAssets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelineShotConfig.cpp, строка 12 · function

```
EAssetCommandResult UAssetDefinition_PipelineShotConfig::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 12–29

```
14 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
15 Если (AssetEditorSubsystem)
17   Объявляет — UMoviePipelineAssetEditor* AssetEditor = NewObject<UMoviePipelineAssetEditor>(AssetEditorSubsystem, NAME_None, RF_Transient);
18   Если (AssetEditor)
20     Перебор — for (UMoviePipelineShotConfig* ShotConfig : OpenArgs.LoadObjects<UMoviePipelineShotConfig>())
22       Вызывает AssetEditor->SetObjectToEdit(ShotConfig)
23       Вызывает AssetEditor->Initialize()
28 Возвращает EAssetCommandResult::Handled
```

<a id="sym-512539"></a>

## UAssetDefinition_PipelineShotConfig::GetAssetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelineShotConfig.h, строка 17 · function

```
FText UAssetDefinition_PipelineShotConfig::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_PipelineShotConfig", "Movie Pipeline Shot Config". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_PipelineShotConfig", "Movie Pipeline Shot Config")
```

<a id="sym-512540"></a>

## UAssetDefinition_PipelineShotConfig::GetAssetColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelineShotConfig.h, строка 18 · function

```
FLinearColor UAssetDefinition_PipelineShotConfig::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(255, 255, 255))
```

<a id="sym-512541"></a>

## UAssetDefinition_PipelineShotConfig::GetAssetClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelineShotConfig.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_PipelineShotConfig::GetAssetClass() const
```

Возвращает результат UMoviePipelineShotConfig::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UMoviePipelineShotConfig::StaticClass()
```

<a id="sym-512542"></a>

## UAssetDefinition_PipelineShotConfig::GetAssetCategories

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelineShotConfig.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_PipelineShotConfig::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Cinematics };
23 Возвращает Categories
```

<a id="sym-512543"></a>

## UAssetDefinition_PipelineShotConfig::OpenAssets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/AssetDefinition_PipelineShotConfig.h, строка 25 · prototype

```
EAssetCommandResult UAssetDefinition_PipelineShotConfig::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512538)

<a id="sym-512544"></a>

## FConsoleVariablesDetailsCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> FConsoleVariablesDetailsCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FConsoleVariablesDetailsCustomization>()
```

<a id="sym-512545"></a>

## FConsoleVariablesDetailsCustomization::CustomizeHeader

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 25 · function

```
void FConsoleVariablesDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 25–91

```
27 Объявляет — const TSharedRef<IPropertyHandle> NameProp = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMoviePipelineConsoleVariableEntry, Name)).ToSharedRef();
28 Объявляет — const TSharedRef<IPropertyHandle> ValueProp = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMoviePipelineConsoleVariableEntry, Value)).ToSharedRef();
29 Объявляет — const TSharedRef<IPropertyHandle> IsEnabledProp = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMoviePipelineConsoleVariableEntry, bIsEnabled)).ToSharedRef();
32 Объявляет — const FExecuteAction DeleteAction = FExecuteAction::CreateLambda([InStructPropertyHandle] { const TSharedPtr<IPropertyHandleArray> ParentPropertyHandleArray = InStructPropertyHandle->GetParentHandle()->AsArray(); const int32 ArrayIndex = InStructPropertyHandle->IsValidHandle() ? InStructPropertyHandle->GetIndexInArray() : INDEX_NONE; if (ParentPropertyHandleArray.IsValid() && ArrayIndex >= 0) { ParentPropertyHandleArray->DeleteItem(ArrayIndex); } });
42 Операция — HeaderRow .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 2) .AutoWidth() .HAlign(HAlign_Left) [ SNew(SCheckBox) .IsChecked(this, &FConsoleVariablesDetailsCustomization::GetIsEnabledCheckBoxState, IsEnabledProp) .OnCheckStateChanged(this, &FConsoleVariablesDetailsCustomization::OnIsEnabledCheckBoxStateChanged, IsEnabledProp) ] + SHorizontalBox::Slot() .Padding(5, 2) .FillWidth(0.75f) [ SNew(SConsoleVariablesEditorCustomConsoleInputBox) .IsEnabled(this, &FConsoleVariablesDetailsCustomization::IsEnabled, IsEnabledProp) .Font(CustomizationUtils.GetRegularFont()) .Text(this, &FConsoleVariablesDetailsCustomization::GetConsoleVariableText, NameProp) .HideOnFocusLost(false) .ClearOnCommit(false) .HintText(LOCTEXT("ConsoleVariableInputHintText", "Enter Console Variable")) .OnTextChanged(this, &FConsoleVariablesDetailsCustomization::OnConsoleVariableNameTextChanged, NameProp) ] + SHorizontalBox::Slot() .Padding(0, 2) .FillWidth(0.25f) [ SNew(SSpinBox<float>) .IsEnabled(this, &FConsoleVariablesDetailsCustomization::IsEnabled, IsEnabledProp) .MaxFractionalDigits(3) .Font(CustomizationUtils.GetRegularFont()) .Value(this, &FConsoleVariablesDetailsCustomization::GetConsoleVariableValue, ValueProp) .OnValueChanged(this, &FConsoleVariablesDetailsCustomization::OnConsoleVariableValueChanged, ValueProp) .OnValueCommitted(this, &FConsoleVariablesDetailsCustomization::OnConsoleVariableValueCommitted, ValueProp) .ToolTipText(this, &FConsoleVariablesDetailsCustomization::GetConsoleVariableTooltip, InStructPropertyHandle) ] + SHorizontalBox::Slot() .Padding(5, 2) .AutoWidth() [ PropertyCustomizationHelpers::MakeInsertDeleteDuplicateButton({}, DeleteAction, {}) ] ]
```

<a id="sym-512546"></a>

## FConsoleVariablesDetailsCustomization::CustomizeHeader::__anon37877d710102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 33 · function

```
FConsoleVariablesDetailsCustomization::CustomizeHeader::__anon37877d710102
```

Лямбда AST · строки 33–40

```
32 Захват лямбды — [InStructPropertyHandle]
34 Объявляет — const TSharedPtr<IPropertyHandleArray> ParentPropertyHandleArray = InStructPropertyHandle->GetParentHandle()->AsArray();
35 Объявляет — const int32 ArrayIndex = InStructPropertyHandle->IsValidHandle() ? InStructPropertyHandle->GetIndexInArray() : INDEX_NONE;
36 Если (ParentPropertyHandleArray.IsValid() && ArrayIndex >= 0)
38   Вызывает ParentPropertyHandleArray->DeleteItem(ArrayIndex)
```

<a id="sym-512547"></a>

## FConsoleVariablesDetailsCustomization::CustomizeChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 93 · function

```
void FConsoleVariablesDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 93–95

```
94 Пустое тело функции.
```

<a id="sym-512548"></a>

## FConsoleVariablesDetailsCustomization::GetCVarSettingFromHandle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 99 · function

```
UMoviePipelineConsoleVariableSetting * FConsoleVariablesDetailsCustomization::GetCVarSettingFromHandle(const TSharedPtr<IPropertyHandle> & PropertyHandle) const
```

AST · строки 99–116

```
101 Если (!PropertyHandle.IsValid() || !PropertyHandle->IsValidHandle())
103   Возвращает nullptr
106 Объявляет — TArray<UObject *> OuterObjects;
107 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
109 Если (OuterObjects.Num() != 1)
111   Возвращает nullptr
115 Возвращает Cast<UMoviePipelineConsoleVariableSetting>(OuterObjects[0])
```

<a id="sym-512549"></a>

## FConsoleVariablesDetailsCustomization::GetEntryForHandle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 119 · function

```
FMoviePipelineConsoleVariableEntry * FConsoleVariablesDetailsCustomization::GetEntryForHandle(const TSharedPtr<IPropertyHandle> & PropertyHandle) const
```

AST · строки 119–138

```
121 Если (!PropertyHandle.IsValid() || !PropertyHandle->IsValidHandle())
123   Возвращает nullptr
126 Объявляет — TArray<UObject *> OuterObjects;
127 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
129 Если (OuterObjects.Num() != 1)
131   Возвращает nullptr
135 Возвращает reinterpret_cast<FMoviePipelineConsoleVariableEntry*>( PropertyHandle->GetValueBaseAddress(reinterpret_cast<uint8*>(OuterObjects[0])) )
```

<a id="sym-512550"></a>

## FConsoleVariablesDetailsCustomization::GetCommandInfoForConsoleVariableEntry

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 140 · function

```
TWeakPtr<FConsoleVariablesEditorCommandInfo> FConsoleVariablesDetailsCustomization::GetCommandInfoForConsoleVariableEntry(const FMoviePipelineConsoleVariableEntry * InEntry) const
```

AST · строки 140–144

```
142 Объявляет — FConsoleVariablesEditorModule& ConsoleVariablesEditorModule = FConsoleVariablesEditorModule::Get();
143 Возвращает ConsoleVariablesEditorModule.FindCommandInfoByName(InEntry->Name)
```

<a id="sym-512551"></a>

## FConsoleVariablesDetailsCustomization::GetIsEnabledCheckBoxState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 146 · function

```
ECheckBoxState FConsoleVariablesDetailsCustomization::GetIsEnabledCheckBoxState(TSharedRef<IPropertyHandle> PropertyHandle) const
```

AST · строки 146–155

```
148 Объявляет — bool bValue = false;
149 Если (PropertyHandle->IsValidHandle() && (PropertyHandle->GetValue(bValue) != FPropertyAccess::Fail))
151   Возвращает bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
154 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-512552"></a>

## FConsoleVariablesDetailsCustomization::OnIsEnabledCheckBoxStateChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 157 · function

```
void FConsoleVariablesDetailsCustomization::OnIsEnabledCheckBoxStateChanged(ECheckBoxState NewState,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 157–164

```
159 Если (PropertyHandle->IsValidHandle())
161   Объявляет — const bool bValue = (NewState == ECheckBoxState::Checked) ? true : false;
162   Вызывает PropertyHandle->SetValue(bValue)
```

<a id="sym-512553"></a>

## FConsoleVariablesDetailsCustomization::IsEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 166 · function

```
bool FConsoleVariablesDetailsCustomization::IsEnabled(TSharedRef<IPropertyHandle> InIsEnabledPropertyHandle) const
```

AST · строки 166–175

```
168 Объявляет — bool bValue = false;
169 Если (InIsEnabledPropertyHandle->IsValidHandle() && (InIsEnabledPropertyHandle->GetValue(bValue) != FPropertyAccess::Fail))
171   Возвращает bValue
174 Возвращает false
```

<a id="sym-512554"></a>

## FConsoleVariablesDetailsCustomization::GetConsoleVariableText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 177 · function

```
FText FConsoleVariablesDetailsCustomization::GetConsoleVariableText(TSharedRef<IPropertyHandle> PropertyHandle) const
```

AST · строки 177–186

```
179 Объявляет — FString Value;
180 Если (PropertyHandle->IsValidHandle() && (PropertyHandle->GetValue(Value) != FPropertyAccess::Fail))
182   Возвращает FText::FromString(Value)
185 Возвращает FText()
```

<a id="sym-512555"></a>

## FConsoleVariablesDetailsCustomization::OnConsoleVariableNameTextChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 188 · function

```
void FConsoleVariablesDetailsCustomization::OnConsoleVariableNameTextChanged(const FText & NewText,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 188–194

```
190 Если (PropertyHandle->IsValidHandle())
192   Вызывает PropertyHandle->SetValue(NewText.ToString())
```

<a id="sym-512556"></a>

## FConsoleVariablesDetailsCustomization::GetConsoleVariableValue

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 196 · function

```
float FConsoleVariablesDetailsCustomization::GetConsoleVariableValue(TSharedRef<IPropertyHandle> PropertyHandle) const
```

AST · строки 196–238

```
199 Объявляет — const TSharedPtr<IPropertyHandle> ParentPropertyHandle = PropertyHandle->GetParentHandle();
201 Объявляет — const FMoviePipelineConsoleVariableEntry* CVarEntry = GetEntryForHandle(ParentPropertyHandle);
202 Если (!CVarEntry)
204   Возвращает 0.f
208 Если (!CVarEntry->bIsEnabled)
211   Объявляет — const UMoviePipelineConsoleVariableSetting* CVarSetting = GetCVarSettingFromHandle(ParentPropertyHandle);
212   Объявляет — float CVarFloatValue = 0.f;
215   Если (CVarSetting)
217     Вызывает FDefaultValueHelper::ParseFloat(CVarSetting->ResolveDisabledValue(*CVarEntry), CVarFloatValue)
220   Иначе
222     Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = GetCommandInfoForConsoleVariableEntry(CVarEntry).Pin();
223     Если (CommandInfo.IsValid())
225       Вызывает FDefaultValueHelper::ParseFloat(CommandInfo->StartupValueAsString, CVarFloatValue)
228   Возвращает CVarFloatValue
231 Объявляет — float Value;
232 Если (PropertyHandle->IsValidHandle() && (PropertyHandle->GetValue(Value) != FPropertyAccess::Fail))
234   Возвращает Value
237 Возвращает 0.f
```

<a id="sym-512557"></a>

## FConsoleVariablesDetailsCustomization::OnConsoleVariableValueChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 240 · function

```
void FConsoleVariablesDetailsCustomization::OnConsoleVariableValueChanged(float Value,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 240–246

```
242 Если (PropertyHandle->IsValidHandle())
244   Вызывает PropertyHandle->SetValue(Value)
```

<a id="sym-512558"></a>

## FConsoleVariablesDetailsCustomization::OnConsoleVariableValueCommitted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 248 · function

```
void FConsoleVariablesDetailsCustomization::OnConsoleVariableValueCommitted(float Value,ETextCommit::Type CommitType,TSharedRef<IPropertyHandle> PropertyHandle)
```

Передаёт управление OnConsoleVariableValueChanged с аргументами Value, PropertyHandle. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает OnConsoleVariableValueChanged(Value, PropertyHandle)
```

<a id="sym-512559"></a>

## FConsoleVariablesDetailsCustomization::GetConsoleVariableTooltip

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableCustomization.h, строка 253 · function

```
FText FConsoleVariablesDetailsCustomization::GetConsoleVariableTooltip(TSharedRef<IPropertyHandle> StructPropertyHandle) const
```

AST · строки 253–280

```
255 Объявляет — static const FText ToolTipFormatText = LOCTEXT("CVarToolTipFormatText", "Custom Value: {0}\nPreset Value: {1}\nStartup Value: {2} (Set By {3})");
256 Объявляет — static const FText NoPresetValueText = LOCTEXT("NoPresetValue", "None");
258 Объявляет — const UMoviePipelineConsoleVariableSetting* Setting = GetCVarSettingFromHandle(StructPropertyHandle);
259 Объявляет — const FMoviePipelineConsoleVariableEntry* CVarEntry = GetEntryForHandle(StructPropertyHandle);
260 Если (!CVarEntry)
262   Возвращает FText()
265 Объявляет — const TSharedPtr<FConsoleVariablesEditorCommandInfo> CommandInfo = GetCommandInfoForConsoleVariableEntry(CVarEntry).Pin();
266 Если (!CommandInfo.IsValid())
268   Возвращает FText()
271 Объявляет — const FString CustomValue = FString::SanitizeFloat(CVarEntry->Value);
272 Объявляет — const FString PresetValue = Setting ? Setting->ResolvePresetValue(CVarEntry->Name) : FString();
273 Объявляет — const FString StartupValue = CommandInfo->StartupValueAsString;
275 Возвращает FText::Format(ToolTipFormatText, FText::FromString(CustomValue), PresetValue.IsEmpty() ? NoPresetValueText : FText::FromString(PresetValue), FText::FromString(StartupValue), FConsoleVariablesEditorCommandInfo::ConvertConsoleVariableSetByFlagToText(CommandInfo->StartupSource))
```

<a id="sym-512560"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableSettingCustomization.h, строка 21 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FGetCVarMenu,const FString &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FGetCVarMenu,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-512561"></a>

## FConsoleVariablesSettingDetailsCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableSettingCustomization.h, строка 27 · function

```
TSharedRef<IDetailCustomization> FConsoleVariablesSettingDetailsCustomization::MakeInstance()
```

AST · строки 27–30

```
29 Возвращает MakeShared<FConsoleVariablesSettingDetailsCustomization>()
```

<a id="sym-512562"></a>

## FConsoleVariablesSettingDetailsCustomization::AddConsoleVariablePresetRowsToGroup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableSettingCustomization.h, строка 32 · function

```
void FConsoleVariablesSettingDetailsCustomization::AddConsoleVariablePresetRowsToGroup(const TScriptInterface<IMovieSceneConsoleVariableTrackInterface> & InCVarPreset,IDetailGroup & InGroup,IDetailLayoutBuilder * InDetailBuilder,const TAttribute<bool> & InRowEnabledAttr,const FGetCVarMenu & InGetCVarMenuDelegate)
```

AST · строки 32–87

```
34 Объявляет — static const FText ConsoleVariableDisabledText = LOCTEXT("DisabledConsoleVariable", "This console variable is disabled.");
36 Объявляет — constexpr bool bOnlyIncludeChecked = false;
37 Объявляет — TArray<TTuple<FString, FString>> CVars;
38 Вызывает InCVarPreset->GetConsoleVariablesForTrack(bOnlyIncludeChecked, CVars)
41 Перебор — for (const TTuple<FString, FString>& CVar : CVars)
43   Операция — InGroup.AddWidgetRow() .IsEnabled(InRowEnabledAttr) .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(5, 0) .FillWidth(0.75f) .VAlign(VAlign_Center) [ SNew(STextBlock) .IsEnabled(InCVarPreset->IsConsoleVariableEnabled(CVar.Key)) .Font(InDetailBuilder->GetDetailFont()) .Text(FText::FromString(CVar.Key)) .ToolTipText(!InCVarPreset->IsConsoleVariableEnabled(CVar.Key) ? ConsoleVariableDisabledText : FText::GetEmpty()) ] + SHorizontalBox::Slot() .Padding(0, 0) .FillWidth(0.25f) .VAlign(VAlign_Center) [ SNew(SEditableTextBox) .IsEnabled(false) .Font(InDetailBuilder->GetDetailFont()) .Text(FText::FromString(CVar.Value)) ] + SHorizontalBox::Slot() .Padding(5, 0) .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ForegroundColor(FSlateColor::UseForeground()) .HasDownArrow(true) .MenuContent() [ InGetCVarMenuDelegate.Execute(CVar.Key) ] ] ]
```

<a id="sym-512563"></a>

## FConsoleVariablesSettingDetailsCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableSettingCustomization.h, строка 91 · function

```
void FConsoleVariablesSettingDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 91–107

```
93 Объявляет — IDetailCategoryBuilder& SettingsCategory = DetailBuilder.EditCategory(TEXT("Settings"));
94 Объявляет — const TSharedRef<IPropertyHandle> ConsoleVariablePresetsHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMoviePipelineConsoleVariableSetting, ConsoleVariablePresets));
98 Объявляет — const TSharedRef<FDetailArrayBuilder> PropertyBuilder = MakeShareable(new FDetailArrayBuilder(ConsoleVariablePresetsHandle));
99 Вызывает PropertyBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateSP(this, &FConsoleVariablesSettingDetailsCustomization::GeneratePresetGroup, &DetailBuilder))
100 Вызывает SettingsCategory.AddCustomBuilder(PropertyBuilder, false)
103 Вызывает ConsoleVariablePresetsHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateLambda([&DetailBuilder]() { DetailBuilder.ForceRefreshDetails(); }))
```

<a id="sym-512564"></a>

## FConsoleVariablesSettingDetailsCustomization::CustomizeDetails::__anonddc7592f0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableSettingCustomization.h, строка 104 · function

```
FConsoleVariablesSettingDetailsCustomization::CustomizeDetails::__anonddc7592f0102()
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [&DetailBuilder]
105 Вызывает DetailBuilder.ForceRefreshDetails()
```

<a id="sym-512565"></a>

## FConsoleVariablesSettingDetailsCustomization::GetCVarSettingFromHandle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableSettingCustomization.h, строка 110 · function

```
UMoviePipelineConsoleVariableSetting * FConsoleVariablesSettingDetailsCustomization::GetCVarSettingFromHandle(const TSharedPtr<IPropertyHandle> & PropertyHandle) const
```

AST · строки 110–127

```
112 Если (!PropertyHandle.IsValid() || !PropertyHandle->IsValidHandle())
114   Возвращает nullptr
117 Объявляет — TArray<UObject*> OuterObjects;
118 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
120 Если (OuterObjects.Num() != 1)
122   Возвращает nullptr
126 Возвращает Cast<UMoviePipelineConsoleVariableSetting>(OuterObjects[0])
```

<a id="sym-512566"></a>

## FConsoleVariablesSettingDetailsCustomization::GeneratePresetGroup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableSettingCustomization.h, строка 129 · function

```
void FConsoleVariablesSettingDetailsCustomization::GeneratePresetGroup(TSharedRef<IPropertyHandle> ElementProperty,int32 ElementIndex,IDetailChildrenBuilder & ChildrenBuilder,IDetailLayoutBuilder * DetailLayout)
```

AST · строки 129–175

```
131 Объявляет — static const FText ConsoleVariableOverrideText = LOCTEXT("CreateConsoleVariableOverride", "Override Console Variable");
132 Объявляет — static const FText ConsoleVariableDisabledText = LOCTEXT("DisabledConsoleVariable", "This console variable is disabled.");
135 Объявляет — FStringView PropName = ElementProperty->GetPropertyPath();
136 Объявляет — IDetailGroup& Group = ChildrenBuilder.AddGroup(FName(PropName), FText::FromStringView(PropName));
137 Операция — Group.HeaderRow() [ ElementProperty->CreatePropertyValueWidget() ]
142 Объявляет — UMoviePipelineConsoleVariableSetting* CVarSetting = GetCVarSettingFromHandle(ElementProperty);
143 Если (!CVarSetting)
145   Завершает вызов без значения
148 Объявляет — const TArray<TScriptInterface<IMovieSceneConsoleVariableTrackInterface>>& CVarPresets = CVarSetting->ConsoleVariablePresets;
149 Если (!CVarPresets.IsValidIndex(ElementIndex))
151   Завершает вызов без значения
154 Объявляет — const TScriptInterface<IMovieSceneConsoleVariableTrackInterface>& CVarPreset = CVarPresets[ElementIndex];
155 Если (!CVarPreset)
157   Завершает вызов без значения
160 Объявляет — constexpr bool bRowEnabledAttr = true;
161 Вызывает AddConsoleVariablePresetRowsToGroup(CVarPreset, Group, DetailLayout, bRowEnabledAttr, FGetCVarMenu::CreateLambda([CVarSetting](const FString& InCVarName) { // Each console variable gets a menu that allows the user to create an override outside of the preset FMenuBuilder CreateOverrideMenu(true, nullptr, nullptr, true); const FUIAction AddOverrideAction( FExecuteAction::CreateLambda([InCVarName, CVarSetting]() { CVarSetting->AddConsoleVariable(InCVarName, 0.f); }) ); CreateOverrideMenu.AddMenuEntry(ConsoleVariableOverrideText, FText::GetEmpty(), FSlateIcon(), AddOverrideAction); return CreateOverrideMenu.MakeWidget(); }))
```

<a id="sym-512567"></a>

## FConsoleVariablesSettingDetailsCustomization::GeneratePresetGroup::__anonddc7592f0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableSettingCustomization.h, строка 162 · function

```
FConsoleVariablesSettingDetailsCustomization::GeneratePresetGroup::__anonddc7592f0202(const FString& InCVarName)
```

Лямбда AST · строки 162–174

```
161 Захват лямбды — [CVarSetting]
164 Объявляет — FMenuBuilder CreateOverrideMenu(true, nullptr, nullptr, true);
165 Объявляет — const FUIAction AddOverrideAction( FExecuteAction::CreateLambda([InCVarName, CVarSetting]() { CVarSetting->AddConsoleVariable(InCVarName, 0.f); }) );
171 Вызывает CreateOverrideMenu.AddMenuEntry(ConsoleVariableOverrideText, FText::GetEmpty(), FSlateIcon(), AddOverrideAction)
173 Возвращает CreateOverrideMenu.MakeWidget()
```

<a id="sym-512568"></a>

## FConsoleVariablesSettingDetailsCustomization::GeneratePresetGroup::__anonddc7592f0202::__anonddc7592f0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/ConsoleVariableSettingCustomization.h, строка 167 · function

```
FConsoleVariablesSettingDetailsCustomization::GeneratePresetGroup::__anonddc7592f0202::__anonddc7592f0302()
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [InCVarName, CVarSetting]
168 Вызывает CVarSetting->AddConsoleVariable(InCVarName, 0.f)
```

<a id="sym-512569"></a>

## FMovieGraphApplyCVarPresetNodeCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphApplyCVarPresetNodeCustomization.h, строка 26 · function

```
TSharedRef<IDetailCustomization> FMovieGraphApplyCVarPresetNodeCustomization::MakeInstance()
```

AST · строки 26–29

```
28 Возвращает MakeShared<FMovieGraphApplyCVarPresetNodeCustomization>()
```

<a id="sym-512570"></a>

## FMovieGraphApplyCVarPresetNodeCustomization::CreateOverrideViaSetCVarValueNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphApplyCVarPresetNodeCustomization.h, строка 33 · function

```
void FMovieGraphApplyCVarPresetNodeCustomization::CreateOverrideViaSetCVarValueNode(const TWeakObjectPtr<UMovieGraphApplyCVarPresetNode> InPresetNode,const FString & InCVarName)
```

AST · строки 33–82

```
39 Если (!InPresetNode.IsValid())
41   Завершает вызов без значения
45 Объявляет — constexpr int32 Grouping = 0;
46 Объявляет — const FText Keywords = InPresetNode->GetKeywords();
47 Объявляет — const TSharedPtr<FMovieGraphSchemaAction_NewNode> NewNodeAction = MakeShared<FMovieGraphSchemaAction_NewNode>(FText::GetEmpty(), FText::GetEmpty(), FText::GetEmpty(), Grouping, Keywords);
49 Записывает в NewNodeAction->NodeClass значение UMovieGraphSetCVarValueNode::StaticClass()
52 Объявляет — const TObjectPtr<UEdGraphNode> GraphNode = InPresetNode->GraphNode;
53 Объявляет — const FVector2f NewLocation(GraphNode->NodePosX + 300.0f, GraphNode->NodePosY);
56 Объявляет — UEdGraphPin* FromPin = GraphNode->FindPin(NAME_None, EGPD_Output);
57 Объявляет — UEdGraphNode* NewNode = NewNodeAction->PerformAction(GraphNode->GetGraph(), FromPin, NewLocation);
60 Объявляет — UMovieGraphNode* RuntimeNode = Cast<UMoviePipelineEdGraphNode>(NewNode)->GetRuntimeNode();
61 Объявляет — UMovieGraphSetCVarValueNode* SetCVarNode = Cast<UMovieGraphSetCVarValueNode>(RuntimeNode);
62 Записывает в SetCVarNode->Name значение InCVarName
65 Если (const TScriptInterface<IMovieSceneConsoleVariableTrackInterface>& PresetAsset = InPresetNode->ConsoleVariablePreset)
67   Объявляет — constexpr bool bOnlyIncludeChecked = false;
68   Объявляет — TArray<TTuple<FString, FString>> ConsoleVariables;
69   Вызывает PresetAsset->GetConsoleVariablesForTrack(bOnlyIncludeChecked, ConsoleVariables)
71   Объявляет — const TTuple<FString, FString>* CVarPair = ConsoleVariables.FindByPredicate([&InCVarName](const TTuple<FString, FString>& InPair) { return InPair.Key == InCVarName; });
73   Если (CVarPair)
75     Вызывает LexFromString(SetCVarNode->Value, *CVarPair->Value)
80 Записывает в SetCVarNode->bOverride_Name значение true
81 Записывает в SetCVarNode->bOverride_Value значение true
```

<a id="sym-512571"></a>

## FMovieGraphApplyCVarPresetNodeCustomization::CreateOverrideViaSetCVarValueNode::__anonf7a242960102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphApplyCVarPresetNodeCustomization.h, строка 72 · function

```
FMovieGraphApplyCVarPresetNodeCustomization::CreateOverrideViaSetCVarValueNode::__anonf7a242960102(const TTuple<FString, FString>& InPair)
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — [&InCVarName]
72 Возвращает InPair.Key == InCVarName
```

<a id="sym-512572"></a>

## FMovieGraphApplyCVarPresetNodeCustomization::CreateCVarOverrideMenu

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphApplyCVarPresetNodeCustomization.h, строка 85 · function

```
TSharedRef<SWidget> FMovieGraphApplyCVarPresetNodeCustomization::CreateCVarOverrideMenu(const FString & InCVarName,TWeakObjectPtr<UMovieGraphApplyCVarPresetNode> InPresetNode)
```

AST · строки 85–102

```
87 Объявляет — static const FText OverrideWithNewNodeText = LOCTEXT("OverrideWithSetConsoleVariableNode", "Override with Set Console Variable Node");
89 Объявляет — FMenuBuilder CVarMenu(true, nullptr, nullptr, true);
90 Объявляет — const FUIAction AddOverrideAction( FExecuteAction::CreateLambda([InPresetNode, InCVarName]() { if (InPresetNode.IsValid()) { CreateOverrideViaSetCVarValueNode(InPresetNode, InCVarName); } }) );
99 Вызывает CVarMenu.AddMenuEntry(OverrideWithNewNodeText, FText::GetEmpty(), FSlateIcon(), AddOverrideAction)
101 Возвращает CVarMenu.MakeWidget()
```

<a id="sym-512573"></a>

## FMovieGraphApplyCVarPresetNodeCustomization::CreateCVarOverrideMenu::__anonf7a242960202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphApplyCVarPresetNodeCustomization.h, строка 92 · function

```
FMovieGraphApplyCVarPresetNodeCustomization::CreateCVarOverrideMenu::__anonf7a242960202()
```

Лямбда AST · строки 92–97

```
91 Захват лямбды — [InPresetNode, InCVarName]
93 Если (InPresetNode.IsValid())
95   Вызывает CreateOverrideViaSetCVarValueNode(InPresetNode, InCVarName)
```

<a id="sym-512574"></a>

## FMovieGraphApplyCVarPresetNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphApplyCVarPresetNodeCustomization.h, строка 105 · function

```
void FMovieGraphApplyCVarPresetNodeCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

Передаёт управление CustomizeDetails с аргументами *DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-512575"></a>

## FMovieGraphApplyCVarPresetNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphApplyCVarPresetNodeCustomization.h, строка 110 · function

```
void FMovieGraphApplyCVarPresetNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 110–179

```
112 Перебор — for (const TWeakObjectPtr<UMovieGraphApplyCVarPresetNode>& ApplyPresetNode : DetailBuilder.GetObjectsOfTypeBeingCustomized<UMovieGraphApplyCVarPresetNode>())
114   Объявляет — IDetailCategoryBuilder& SettingsCategory = DetailBuilder.EditCategory(TEXT("Settings"));
115   Объявляет — const TSharedRef<IPropertyHandle> ConsoleVariablePresetHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphApplyCVarPresetNode, ConsoleVariablePreset));
118   Вызывает ConsoleVariablePresetHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([&DetailBuilder]() { DetailBuilder.ForceRefreshDetails(); }))
125   Вызывает DetailBuilder.HideCategory("Properties")
129   Вызывает ConsoleVariablePresetHandle->MarkHiddenByCustomization()
131   Объявляет — const FStringView PresetPropName = ConsoleVariablePresetHandle->GetPropertyPath();
132   Объявляет — IDetailGroup& PresetGroup = SettingsCategory.AddGroup(FName(PresetPropName), FText::FromStringView(PresetPropName));
136   Объявляет — TAttribute<bool> PresetEnabledAttr = TAttribute<bool>::Create([ApplyPresetNode]() { return ApplyPresetNode.IsValid() ? ApplyPresetNode->bOverride_ConsoleVariablePreset > 0 : false; });
142   Операция — PresetGroup.HeaderRow() .FilterString(ConsoleVariablePresetHandle->GetPropertyDisplayName()) .PropertyHandleList({ConsoleVariablePresetHandle}) .ShouldAutoExpand(true) .EditCondition( PresetEnabledAttr, FOnBooleanValueChanged::CreateLambda([ApplyPresetNode, &DetailBuilder](const bool bNewValue) { if (ApplyPresetNode.IsValid()) { FScopedTransaction Transaction(LOCTEXT("PresetEditConditionChanged", "Edit Condition Changed")); ApplyPresetNode->Modify(); ApplyPresetNode->bOverride_ConsoleVariablePreset = bNewValue; // This is kinda hack-ish. The details panel doesn't fully refresh in some circumstances when the edit condition is toggled.
						// However, when set the normal way, a refresh seems to be triggered anyway, so maybe there's no better way to accomplish this. // Using the IPropertyHandle or FBoolProperty to change the value does not result in different behavior. DetailBuilder.ForceRefreshDetails(); } }) ) .NameContent() [ ConsoleVariablePresetHandle->CreatePropertyNameWidget() ] .ValueContent() [ ConsoleVariablePresetHandle->CreatePropertyValueWidget() ]
173   Если (TScriptInterface<IMovieSceneConsoleVariableTrackInterface> CVarPreset = ApplyPresetNode->ConsoleVariablePreset)
175     Вызывает FConsoleVariablesSettingDetailsCustomization::AddConsoleVariablePresetRowsToGroup(CVarPreset, PresetGroup, &DetailBuilder, PresetEnabledAttr, FGetCVarMenu::CreateStatic(&CreateCVarOverrideMenu, ApplyPresetNode))
```

<a id="sym-512576"></a>

## FMovieGraphApplyCVarPresetNodeCustomization::CustomizeDetails::__anonf7a242960302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphApplyCVarPresetNodeCustomization.h, строка 119 · function

```
FMovieGraphApplyCVarPresetNodeCustomization::CustomizeDetails::__anonf7a242960302()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [&DetailBuilder]
120 Вызывает DetailBuilder.ForceRefreshDetails()
```

<a id="sym-512577"></a>

## FMovieGraphApplyCVarPresetNodeCustomization::CustomizeDetails::__anonf7a242960402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphApplyCVarPresetNodeCustomization.h, строка 137 · function

```
FMovieGraphApplyCVarPresetNodeCustomization::CustomizeDetails::__anonf7a242960402()
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [ApplyPresetNode]
138 Возвращает ApplyPresetNode.IsValid() ? ApplyPresetNode->bOverride_ConsoleVariablePreset > 0 : false
```

<a id="sym-512578"></a>

## FMovieGraphApplyCVarPresetNodeCustomization::CustomizeDetails::__anonf7a242960502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphApplyCVarPresetNodeCustomization.h, строка 149 · function

```
FMovieGraphApplyCVarPresetNodeCustomization::CustomizeDetails::__anonf7a242960502(const bool bNewValue)
```

Лямбда AST · строки 149–161

```
148 Захват лямбды — [ApplyPresetNode, &DetailBuilder]
150 Если (ApplyPresetNode.IsValid())
152   Объявляет — FScopedTransaction Transaction(LOCTEXT("PresetEditConditionChanged", "Edit Condition Changed"));
153   Вызывает ApplyPresetNode->Modify()
154   Записывает в ApplyPresetNode->bOverride_ConsoleVariablePreset значение bNewValue
159   Вызывает DetailBuilder.ForceRefreshDetails()
```

<a id="sym-512579"></a>

## FMovieGraphCollectionDragDropOp::FMovieGraphCollectionDragDropOp

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 28 · function

```
FMovieGraphCollectionDragDropOp::FMovieGraphCollectionDragDropOp(const bool bIsConditionGroup,const int32 InitialIndex,TWeakObjectPtr<UMovieGraphConditionGroup> InWeakOwningConditionGroup)
```

AST · строки 28–34

```
29 Инициализирует — : bIsConditionGroup(bIsConditionGroup) , InitialIndex(InitialIndex) , OwningConditionGroup(InWeakOwningConditionGroup)
33 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
```

<a id="sym-512580"></a>

## FMovieGraphCollectionDragDropOp::Init

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 36 · function

```
void FMovieGraphCollectionDragDropOp::Init()
```

AST · строки 36–41

```
38 Вызывает SetValidTarget(false)
39 Вызывает SetupDefaults()
40 Вызывает Construct()
```

<a id="sym-512581"></a>

## FMovieGraphCollectionDragDropOp::SetValidTarget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 43 · function

```
void FMovieGraphCollectionDragDropOp::SetValidTarget(const bool bIsValidTarget)
```

AST · строки 43–71

```
45 Если (bIsValidTarget)
47   Если (bIsConditionGroup)
49     Записывает в CurrentHoverText значение LOCTEXT("DragConditionGroup", "Move 1 condition group here")
51   Иначе
53     Записывает в CurrentHoverText значение LOCTEXT("DragConditionGroupQuery", "Move 1 condition group query here")
56   Записывает в CurrentIconBrush значение FAppStyle::GetBrush("Graph.ConnectorFeedback.OK")
58 Иначе
60   Если (bIsConditionGroup)
62     Записывает в CurrentHoverText значение LOCTEXT("DragConditionGroup_Invalid", "Cannot move condition group here")
64   Иначе
66     Записывает в CurrentHoverText значение LOCTEXT("DragConditionGroupQuery_Invalid", "Cannot move condition group query here")
69   Записывает в CurrentIconBrush значение FAppStyle::GetBrush("Graph.ConnectorFeedback.Error")
```

<a id="sym-512582"></a>

## FMovieGraphCollectionDragDropOp::GetIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 73 · function

```
int32 FMovieGraphCollectionDragDropOp::GetIndex() const
```

AST · строки 73–76

```
75 Возвращает InitialIndex
```

<a id="sym-512583"></a>

## FMovieGraphCollectionDragDropOp::IsConditionGroup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 78 · function

```
bool FMovieGraphCollectionDragDropOp::IsConditionGroup() const
```

AST · строки 78–81

```
80 Возвращает bIsConditionGroup
```

<a id="sym-512584"></a>

## FMovieGraphCollectionDragDropOp::GetOwningConditionGroup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 83 · function

```
TWeakObjectPtr<UMovieGraphConditionGroup> FMovieGraphCollectionDragDropOp::GetOwningConditionGroup() const
```

AST · строки 83–86

```
85 Возвращает OwningConditionGroup
```

<a id="sym-512585"></a>

## FMovieGraphCollectionDragDropHandler::FMovieGraphCollectionDragDropHandler

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 89 · function

```
FMovieGraphCollectionDragDropHandler::FMovieGraphCollectionDragDropHandler(const bool bIsConditionGroup,IDetailLayoutBuilder * InDetailBuilder,UMovieGraphCollection * InCollection,const int32 ConditionGroupIndex,TWeakObjectPtr<UMovieGraphConditionGroup> InWeakConditionGroup,const int32 ConditionGroupQueryIndex)
```

AST · строки 89–97

```
90 Инициализирует — : bIsConditionGroup(bIsConditionGroup) , DetailLayoutBuilder(InDetailBuilder) , WeakCollection(InCollection) , ConditionGroupIndex(ConditionGroupIndex) , WeakConditionGroup(InWeakConditionGroup) , ConditionGroupQueryIndex(ConditionGroupQueryIndex)
96 Пустое тело функции.
```

<a id="sym-512586"></a>

## FMovieGraphCollectionDragDropHandler::CreateDragDropOperation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 99 · function

```
TSharedPtr<FDragDropOperation> FMovieGraphCollectionDragDropHandler::CreateDragDropOperation() const
```

AST · строки 99–104

```
101 Объявляет — TSharedPtr<FMovieGraphCollectionDragDropOp> DragOp = MakeShared<FMovieGraphCollectionDragDropOp>(bIsConditionGroup, bIsConditionGroup ? ConditionGroupIndex : ConditionGroupQueryIndex, WeakConditionGroup);
102 Вызывает DragOp->Init()
103 Возвращает DragOp
```

<a id="sym-512587"></a>

## FMovieGraphCollectionDragDropHandler::AcceptDrop

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 106 · function

```
bool FMovieGraphCollectionDragDropHandler::AcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

AST · строки 106–148

```
108 Объявляет — const TSharedPtr<FMovieGraphCollectionDragDropOp> DragOp = DragDropEvent.GetOperationAs<FMovieGraphCollectionDragDropOp>();
109 Если (!DragOp.IsValid() || DropZone == EItemDropZone::OntoItem)
111   Возвращает false
115 Объявляет — const int32 SourceIndex = DragOp->GetIndex();
117 Если (bIsConditionGroup && WeakCollection.IsValid())
119   Объявляет — const TArray<UMovieGraphConditionGroup*>& ConditionGroups = WeakCollection->GetConditionGroups();
120   Если (!ConditionGroups.IsValidIndex(SourceIndex))
122     Возвращает false
125   Объявляет — UMovieGraphConditionGroup* TargetConditionGroup = ConditionGroups[SourceIndex];
127   Объявляет — FScopedTransaction Transaction(LOCTEXT("ReorderConditionGroup", "Reorder Condition Group"));
128   Объявляет — const int32 NewIndex = DropZone == EItemDropZone::AboveItem ? ConditionGroupIndex : ConditionGroupIndex + 1;
129   Вызывает WeakCollection->MoveConditionGroupToIndex(TargetConditionGroup, NewIndex)
131 Иначе
131   Если (!bIsConditionGroup && WeakConditionGroup.IsValid())
133     Объявляет — const TArray<UMovieGraphConditionGroupQueryBase*>& ConditionGroupQueries = WeakConditionGroup->GetQueries();
134     Если (!ConditionGroupQueries.IsValidIndex(SourceIndex))
136       Возвращает false
139     Объявляет — UMovieGraphConditionGroupQueryBase* TargetQuery = ConditionGroupQueries[SourceIndex];
141     Объявляет — FScopedTransaction Transaction(LOCTEXT("ReorderConditionGroupQuery", "Reorder Condition Group Query"));
142     Объявляет — const int32 NewIndex = DropZone == EItemDropZone::AboveItem ? ConditionGroupQueryIndex : ConditionGroupQueryIndex + 1;
143     Вызывает WeakConditionGroup->MoveQueryToIndex(TargetQuery, NewIndex)
146 Вызывает DetailLayoutBuilder->ForceRefreshDetails()
147 Возвращает true
```

<a id="sym-512588"></a>

## FMovieGraphCollectionDragDropHandler::CanAcceptDrop

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 150 · function

```
TOptional<EItemDropZone> FMovieGraphCollectionDragDropHandler::CanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

AST · строки 150–185

```
152 Объявляет — TOptional<EItemDropZone> ReturnedDropZone;
153 Объявляет — const TSharedPtr<FMovieGraphCollectionDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FMovieGraphCollectionDragDropOp>();
156 Если (!DragDropOp.IsValid() || (DropZone == EItemDropZone::OntoItem))
158   Возвращает ReturnedDropZone
161 Если (bIsConditionGroup)
164   Объявляет — const bool bIsTargetValid = DragDropOp->IsConditionGroup();
166   Если (bIsTargetValid && WeakCollection.IsValid() && WeakCollection->GetConditionGroups().IsValidIndex(ConditionGroupIndex))
168     Записывает в ReturnedDropZone значение DropZone
169     Вызывает DragDropOp->SetValidTarget(true)
172 Иначе
175   Объявляет — const bool bIsTargetValid = !DragDropOp->IsConditionGroup() && (WeakConditionGroup == DragDropOp->GetOwningConditionGroup());
177   Если (bIsTargetValid && WeakConditionGroup.IsValid() && WeakConditionGroup->GetQueries().IsValidIndex(ConditionGroupQueryIndex))
179     Записывает в ReturnedDropZone значение DropZone
180     Вызывает DragDropOp->SetValidTarget(true)
184 Возвращает ReturnedDropZone
```

<a id="sym-512589"></a>

## FMovieGraphConditionGroupQueryBuilder::FMovieGraphConditionGroupQueryBuilder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 187 · function

```
FMovieGraphConditionGroupQueryBuilder::FMovieGraphConditionGroupQueryBuilder(IDetailLayoutBuilder * InDetailBuilder,TSharedRef<IPropertyHandle> InConditionGroupQueryProperty,int32 ConditionGroupQueryIndex,const TWeakObjectPtr<UMovieGraphConditionGroup> & InWeakConditionGroup)
```

AST · строки 187–193

```
188 Инициализирует — : DetailLayoutBuilder(InDetailBuilder) , ConditionGroupQueryProperty(InConditionGroupQueryProperty) , ConditionGroupQueryIndex(ConditionGroupQueryIndex) , WeakConditionGroup(InWeakConditionGroup)
192 Пустое тело функции.
```

<a id="sym-512590"></a>

## FMovieGraphConditionGroupQueryBuilder::GetName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 195 · function

```
FName FMovieGraphConditionGroupQueryBuilder::GetName() const
```

AST · строки 195–199

```
198 Возвращает NAME_None
```

<a id="sym-512591"></a>

## FMovieGraphConditionGroupQueryBuilder::GenerateHeaderRowContent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 201 · function

```
void FMovieGraphConditionGroupQueryBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 201–204

```
202 Пустое тело функции.
```

<a id="sym-512592"></a>

## FMovieGraphConditionGroupQueryBuilder::GenerateChildContent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 206 · function

```
void FMovieGraphConditionGroupQueryBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 206–367

```
208 Если (!WeakConditionGroup.IsValid())
210   Завершает вызов без значения
213 Объявляет — const TArray<UMovieGraphConditionGroupQueryBase*>& Queries = WeakConditionGroup->GetQueries();
215 Объявляет — const TSharedPtr<IPropertyHandleArray> QueriesArrayProperty = ConditionGroupQueryProperty->AsArray();
216 Вызывает check(QueriesArrayProperty)
218 Объявляет — uint32 NumQueries = 0;
219 Вызывает QueriesArrayProperty->GetNumElements(NumQueries)
221 Цикл — for (uint32 QueryIndex = 0; QueryIndex < NumQueries; ++QueryIndex)
223   Объявляет — const TSharedRef<IPropertyHandle> ElementHandle = QueriesArrayProperty->GetElement(QueryIndex);
224   Вызывает check(ElementHandle->IsValidHandle())
225   Вызывает check(Queries.IsValidIndex(QueryIndex))
227   Объявляет — UMovieGraphConditionGroupQueryBase* Query = Queries[QueryIndex];
228   Объявляет — TWeakObjectPtr<UMovieGraphConditionGroupQueryBase> WeakQuery = MakeWeakObjectPtr(Query);
231   Объявляет — TWeakObjectPtr<UMovieGraphConditionGroup> InvalidConditionGroup;
232   Объявляет — constexpr int32 InvalidConditionGroupIndex = 0;
233   Объявляет — constexpr UMovieGraphCollection* InvalidCollection = nullptr;
234   Объявляет — constexpr bool bIsConditionGroup = false;
236   Операция — ChildrenBuilder.AddProperty(ElementHandle) .DragDropHandler(MakeShared<FMovieGraphCollectionDragDropHandler>(bIsConditionGroup, DetailLayoutBuilder, InvalidCollection, InvalidConditionGroupIndex, WeakConditionGroup, QueryIndex)) .ShowPropertyButtons(false) .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .CustomWidget() .AddCustomContextMenuAction(FUIAction( FExecuteAction::CreateLambda([this, QueryIndex]() { if (WeakConditionGroup.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("DuplicateConditionGroupQuery_Transaction", "Duplicate Condition Group Query")); WeakConditionGroup->DuplicateQuery(QueryIndex); } })), LOCTEXT("DuplicateConditionGroupQuery", "Duplicate"), LOCTEXT("DuplicateConditionGroupQueryTooltip", "Duplicate this condition."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate")) .FilterString(Query->GetClass()->GetDisplayNameText()) .NameContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 4.f, 0) [ SNew(SCheckBox) .IsChecked_Lambda([WeakQuery]() { return WeakQuery.IsValid() && WeakQuery->IsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([WeakQuery](ECheckBoxState NewCheckState) { if (WeakQuery.IsValid()) { WeakQuery->SetEnabled(NewCheckState == ECheckBoxState::Checked); } }) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(0, 0, 7.f, 0) [ SNew(SMovieGraphCollectionTreeQueryTypeSelectorWidget) .WeakConditionGroup(WeakConditionGroup) .WeakQuery(WeakQuery) .OnQueryTypeChanged_Lambda([this](TWeakObjectPtr<UMovieGraphConditionGroupQueryBase> NewQuery) { // The other widgets will be referring to an outdated query object (since changing the type generates a completely new // query), so the UI needs to be refreshed DetailLayoutBuilder->ForceRefreshDetails(); }) ] ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(4.f, 0, 0, 0) .AutoWidth() [ SNew(SMovieGraphCollectionTreeAddQueryContentWidget) .WeakQuery(WeakQuery) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SComboButton) .IsEnabled_Lambda([WeakQuery]() { return WeakQuery.IsValid() && WeakQuery->IsEnabled(); }) .ComboButtonStyle(FMovieRenderPipelineStyle::Get(), "MovieRenderGraph.CollectionsTree.SmallComboButton") .ContentPadding(0) .ForegroundColor(FSlateColor::UseForeground()) .HasDownArrow(true) .OnGetMenuContent_Lambda([this, WeakQuery]() { FMenuBuilder ViewOptions(true, nullptr); ViewOptions.AddMenuEntry( LOCTEXT("DeleteConditionGroupQuery", "Delete"), LOCTEXT("DeleteConditionGroupQueryTooltip", "Delete this condition group query."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, WeakQuery]() { if (WeakConditionGroup.IsValid() && WeakQuery.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("RemoveConditionGroupQuery", "Remove Condition Group Query")); WeakConditionGroup->RemoveQuery(WeakQuery.Get()); } }), FCanExecuteAction())); return ViewOptions.MakeWidget(); }) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(2.f) .FillWidth(1.f) [ SNew(SMovieGraphCollectionTreeOpTypeWidget) .IsConditionGroup(false) .WeakConditionGroupQuery(WeakQuery) ] ]
358   Вызывает AddQueryTypeWidgets(WeakQuery, ChildrenBuilder)
362 Объявляет — IDetailCategoryBuilder& ParentCategory = ChildrenBuilder.GetParentCategory();
363 Вызывает QueriesArrayProperty->SetOnNumElementsChanged(FSimpleDelegate::CreateSPLambda(this, [&ParentCategory]() { ParentCategory.GetParentLayout().ForceRefreshDetails(); }))
```

<a id="sym-512593"></a>

## FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 243 · function

```
FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650102()
```

Лямбда AST · строки 243–249

```
242 Захват лямбды — [this, QueryIndex]
244 Если (WeakConditionGroup.IsValid())
246   Объявляет — const FScopedTransaction Transaction(LOCTEXT("DuplicateConditionGroupQuery_Transaction", "Duplicate Condition Group Query"));
247   Вызывает WeakConditionGroup->DuplicateQuery(QueryIndex)
```

<a id="sym-512594"></a>

## FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 265 · function

```
FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650202()
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [WeakQuery]
266 Возвращает WeakQuery.IsValid() && WeakQuery->IsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-512595"></a>

## FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 269 · function

```
FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650302(ECheckBoxState NewCheckState)
```

Лямбда AST · строки 269–274

```
268 Захват лямбды — [WeakQuery]
270 Если (WeakQuery.IsValid())
272   Вызывает WeakQuery->SetEnabled(NewCheckState == ECheckBoxState::Checked)
```

<a id="sym-512596"></a>

## FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 286 · function

```
FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650402(TWeakObjectPtr<UMovieGraphConditionGroupQueryBase> NewQuery)
```

Лямбда AST · строки 286–290

```
285 Захват лямбды — [this]
289 Вызывает DetailLayoutBuilder->ForceRefreshDetails()
```

<a id="sym-512597"></a>

## FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 315 · function

```
FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650502()
```

Лямбда AST · строки 315–317

```
314 Захват лямбды — [WeakQuery]
316 Возвращает WeakQuery.IsValid() && WeakQuery->IsEnabled()
```

<a id="sym-512598"></a>

## FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 323 · function

```
FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650602()
```

Лямбда AST · строки 323–342

```
322 Захват лямбды — [this, WeakQuery]
324 Объявляет — FMenuBuilder ViewOptions(true, nullptr);
326 Вызывает ViewOptions.AddMenuEntry( LOCTEXT("DeleteConditionGroupQuery", "Delete"), LOCTEXT("DeleteConditionGroupQueryTooltip", "Delete this condition group query."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, WeakQuery]() { if (WeakConditionGroup.IsValid() && WeakQuery.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("RemoveConditionGroupQuery", "Remove Condition Group Query")); WeakConditionGroup->RemoveQuery(WeakQuery.Get()); } }), FCanExecuteAction()))
341 Возвращает ViewOptions.MakeWidget()
```

<a id="sym-512599"></a>

## FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650602::__anon93eec7650702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 332 · function

```
FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650602::__anon93eec7650702()
```

Лямбда AST · строки 332–338

```
331 Захват лямбды — [this, WeakQuery]
333 Если (WeakConditionGroup.IsValid() && WeakQuery.IsValid())
335   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveConditionGroupQuery", "Remove Condition Group Query"));
336   Вызывает WeakConditionGroup->RemoveQuery(WeakQuery.Get())
```

<a id="sym-512600"></a>

## FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 364 · function

```
FMovieGraphConditionGroupQueryBuilder::GenerateChildContent::__anon93eec7650802()
```

Лямбда AST · строки 364–366

```
363 Захват лямбды — [&ParentCategory]
365 Вызывает ParentCategory.GetParentLayout().ForceRefreshDetails()
```

<a id="sym-512601"></a>

## FMovieGraphConditionGroupQueryBuilder::AddQueryTypeWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 369 · function

```
void FMovieGraphConditionGroupQueryBuilder::AddQueryTypeWidgets(TWeakObjectPtr<UMovieGraphConditionGroupQueryBase> WeakQuery,IDetailChildrenBuilder & ChildrenBuilder) const
```

AST · строки 369–454

```
371 Если (!WeakQuery.IsValid())
373   Завершает вызов без значения
377 Объявляет — const TArray<TSharedRef<SWidget>> QueryWidgets = WeakQuery->GetWidgets();
378 Если (!QueryWidgets.IsEmpty())
380   Объявляет — TSharedPtr<SVerticalBox> WidgetContainer;
382   Операция — ChildrenBuilder.AddCustomRow(FText()) .WholeRowContent() [ SAssignNew(WidgetContainer, SVerticalBox) ]
389   Перебор — for (const TSharedRef<SWidget>& Widget : WeakQuery->GetWidgets())
391     Операция — WidgetContainer->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBox) .IsEnabled_Lambda([WeakQuery]() { return WeakQuery.IsValid() && WeakQuery->IsEnabled(); }) [ Widget ] ]
406   Завершает вызов без значения
410 Цикл — for (TFieldIterator<FProperty> PropIt(WeakQuery->GetClass()); PropIt; ++PropIt)
412   Объявляет — const FProperty* QueryProperty = *PropIt;
413   Если (!QueryProperty->HasAllPropertyFlags(CPF_Edit))
415     Переходит к следующей итерации — continue;
419   Объявляет — TSharedPtr<IPropertyHandle> QueryPropertyHandle = DetailLayoutBuilder->AddObjectPropertyData({WeakQuery.Get()}, QueryProperty->GetFName());
422   Если (!QueryPropertyHandle || !QueryPropertyHandle.IsValid())
424     Переходит к следующей итерации — continue;
427   Операция — ChildrenBuilder.AddProperty(QueryPropertyHandle.ToSharedRef()) .CustomWidget() .NameContent() [ SNew(SBox) .Padding(0) .IsEnabled_Lambda([WeakQuery]() { return WeakQuery.IsValid() && WeakQuery->IsEnabled(); }) [ QueryPropertyHandle->CreatePropertyNameWidget() ] ] .ValueContent() [ SNew(SBox) .Padding(5.f, 2.f) .IsEnabled_Lambda([WeakQuery]() { return WeakQuery.IsValid() && WeakQuery->IsEnabled(); }) [ QueryPropertyHandle->CreatePropertyValueWidget() ] ]
```

<a id="sym-512602"></a>

## FMovieGraphConditionGroupQueryBuilder::AddQueryTypeWidgets::__anon93eec7650902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 397 · function

```
FMovieGraphConditionGroupQueryBuilder::AddQueryTypeWidgets::__anon93eec7650902()
```

Лямбда AST · строки 397–399

```
396 Захват лямбды — [WeakQuery]
398 Возвращает WeakQuery.IsValid() && WeakQuery->IsEnabled()
```

<a id="sym-512603"></a>

## FMovieGraphConditionGroupQueryBuilder::AddQueryTypeWidgets::__anon93eec7650a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 434 · function

```
FMovieGraphConditionGroupQueryBuilder::AddQueryTypeWidgets::__anon93eec7650a02()
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [WeakQuery]
435 Возвращает WeakQuery.IsValid() && WeakQuery->IsEnabled()
```

<a id="sym-512604"></a>

## FMovieGraphConditionGroupQueryBuilder::AddQueryTypeWidgets::__anon93eec7650b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 446 · function

```
FMovieGraphConditionGroupQueryBuilder::AddQueryTypeWidgets::__anon93eec7650b02()
```

Лямбда AST · строки 446–448

```
445 Захват лямбды — [WeakQuery]
447 Возвращает WeakQuery.IsValid() && WeakQuery->IsEnabled()
```

<a id="sym-512605"></a>

## FMovieGraphConditionGroupBuilder::FMovieGraphConditionGroupBuilder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 456 · function

```
FMovieGraphConditionGroupBuilder::FMovieGraphConditionGroupBuilder(IDetailLayoutBuilder * InDetailBuilder,TSharedRef<IPropertyHandle> InConditionGroupProperty,const uint32 InConditionGroupIndex,TWeakObjectPtr<UMovieGraphCollection> & InWeakCollection)
```

AST · строки 456–462

```
457 Инициализирует — : DetailLayoutBuilder(InDetailBuilder) , ConditionGroupProperty(InConditionGroupProperty) , ConditionGroupIndex(InConditionGroupIndex) , WeakCollection(InWeakCollection)
461 Пустое тело функции.
```

<a id="sym-512606"></a>

## FMovieGraphConditionGroupBuilder::GetName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 464 · function

```
FName FMovieGraphConditionGroupBuilder::GetName() const
```

AST · строки 464–469

```
468 Возвращает NAME_None
```

<a id="sym-512607"></a>

## FMovieGraphConditionGroupBuilder::GenerateHeaderRowContent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 471 · function

```
void FMovieGraphConditionGroupBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 471–598

```
474 Объявляет — const FString GroupName = FString::Printf(TEXT("Condition Group %i"), (ConditionGroupIndex + 1));
477 Объявляет — TWeakObjectPtr<UMovieGraphConditionGroup> InvalidQuery;
478 Объявляет — constexpr int32 InvalidQueryIndex = 0;
479 Объявляет — constexpr bool bIsConditionGroup = true;
481 Операция — NodeRow .DragDropHandler(MakeShared<FMovieGraphCollectionDragDropHandler>(bIsConditionGroup, DetailLayoutBuilder, WeakCollection.Get(), ConditionGroupIndex, InvalidQuery, InvalidQueryIndex)) .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .FilterString(FText::FromString(GroupName)) .PropertyHandleList({ConditionGroupProperty}) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 2.f, 0) [ SNew(SImage) .Image(FAppStyle::GetBrush("ClassIcon.GroupActor")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 2.f, 0) [ SNew(STextBlock) .Text(FText::FromString(GroupName)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) ] ] .ValueContent() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .ToolTip(SNew(SToolTip).Text(LOCTEXT("AddConditionGroupQuery_Tooltip", "Add a condition to this condition group."))) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([this]() { if (WeakCollection.IsValid()) { const TArray<UMovieGraphConditionGroup*>& ConditionGroups = WeakCollection->GetConditionGroups(); if (ConditionGroups.IsValidIndex(ConditionGroupIndex)) { const FScopedTransaction Transaction(LOCTEXT("AddConditionGroupQuery", "Add Condition Group Query")); // Use the Actor Name query as the default ConditionGroups[ConditionGroupIndex]->AddQuery(UMovieGraphConditionGroupQuery_ActorName::StaticClass()); } } return FReply::Handled(); }) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FMovieRenderPipelineStyle::Get(), "MovieRenderGraph.CollectionsTree.SmallComboButton") .ContentPadding(0) .ForegroundColor(FSlateColor::UseForeground()) .HasDownArrow(true) .OnGetMenuContent_Lambda([this]() { FMenuBuilder ViewOptions(true, nullptr); ViewOptions.AddMenuEntry( LOCTEXT("DeleteConditionGroup", "Delete"), LOCTEXT("DeleteConditionGroupTooltip", "Delete this condition group and the queries in it."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { if (WeakCollection.IsValid()) { const TArray<UMovieGraphConditionGroup*>& ConditionGroups = WeakCollection->GetConditionGroups(); if (ConditionGroups.IsValidIndex(ConditionGroupIndex)) { const FScopedTransaction Transaction(LOCTEXT("RemoveConditionGroup", "Remove Condition Group")); WeakCollection->RemoveConditionGroup(ConditionGroups[ConditionGroupIndex]); } } }), FCanExecuteAction())); return ViewOptions.MakeWidget(); }) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(2.f) .FillWidth(1.f) [ SNew(SMovieGraphCollectionTreeOpTypeWidget) .IsConditionGroup(true) .WeakConditionGroup(WeakCollection->GetConditionGroups()[ConditionGroupIndex]) ] ]
```

<a id="sym-512608"></a>

## FMovieGraphConditionGroupBuilder::GenerateHeaderRowContent::__anon93eec7650c02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 526 · function

```
FMovieGraphConditionGroupBuilder::GenerateHeaderRowContent::__anon93eec7650c02()
```

Лямбда AST · строки 526–540

```
525 Захват лямбды — [this]
527 Если (WeakCollection.IsValid())
529   Объявляет — const TArray<UMovieGraphConditionGroup*>& ConditionGroups = WeakCollection->GetConditionGroups();
530   Если (ConditionGroups.IsValidIndex(ConditionGroupIndex))
532     Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddConditionGroupQuery", "Add Condition Group Query"));
535     Вызывает ConditionGroups[ConditionGroupIndex]->AddQuery(UMovieGraphConditionGroupQuery_ActorName::StaticClass())
539 Возвращает FReply::Handled()
```

<a id="sym-512609"></a>

## FMovieGraphConditionGroupBuilder::GenerateHeaderRowContent::__anon93eec7650d02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 560 · function

```
FMovieGraphConditionGroupBuilder::GenerateHeaderRowContent::__anon93eec7650d02()
```

Лямбда AST · строки 560–584

```
559 Захват лямбды — [this]
561 Объявляет — FMenuBuilder ViewOptions(true, nullptr);
563 Вызывает ViewOptions.AddMenuEntry( LOCTEXT("DeleteConditionGroup", "Delete"), LOCTEXT("DeleteConditionGroupTooltip", "Delete this condition group and the queries in it."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { if (WeakCollection.IsValid()) { const TArray<UMovieGraphConditionGroup*>& ConditionGroups = WeakCollection->GetConditionGroups(); if (ConditionGroups.IsValidIndex(ConditionGroupIndex)) { const FScopedTransaction Transaction(LOCTEXT("RemoveConditionGroup", "Remove Condition Group")); WeakCollection->RemoveConditionGroup(ConditionGroups[ConditionGroupIndex]); } } }), FCanExecuteAction()))
583 Возвращает ViewOptions.MakeWidget()
```

<a id="sym-512610"></a>

## FMovieGraphConditionGroupBuilder::GenerateHeaderRowContent::__anon93eec7650d02::__anon93eec7650e02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 569 · function

```
FMovieGraphConditionGroupBuilder::GenerateHeaderRowContent::__anon93eec7650d02::__anon93eec7650e02()
```

Лямбда AST · строки 569–580

```
568 Захват лямбды — [this]
570 Если (WeakCollection.IsValid())
572   Объявляет — const TArray<UMovieGraphConditionGroup*>& ConditionGroups = WeakCollection->GetConditionGroups();
573   Если (ConditionGroups.IsValidIndex(ConditionGroupIndex))
575     Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveConditionGroup", "Remove Condition Group"));
577     Вызывает WeakCollection->RemoveConditionGroup(ConditionGroups[ConditionGroupIndex])
```

<a id="sym-512611"></a>

## FMovieGraphConditionGroupBuilder::GenerateChildContent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 600 · function

```
void FMovieGraphConditionGroupBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 600–607

```
602 Объявляет — UMovieGraphConditionGroup* ConditionGroup = WeakCollection.Get()->GetConditionGroups()[ConditionGroupIndex];
603 Объявляет — const TSharedPtr<IPropertyHandle> QueriesProperty = DetailLayoutBuilder->AddObjectPropertyData({ConditionGroup}, FName(TEXT("Queries")));
605 Вызывает ChildrenBuilder.AddCustomBuilder( MakeShareable(new FMovieGraphConditionGroupQueryBuilder(DetailLayoutBuilder, QueriesProperty.ToSharedRef(), ConditionGroupIndex, MakeWeakObjectPtr(ConditionGroup))))
```

<a id="sym-512612"></a>

## SMovieGraphCollectionTreeOpTypeWidget::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 609 · function

```
void SMovieGraphCollectionTreeOpTypeWidget::Construct(const FArguments & InArgs)
```

AST · строки 609–632

```
611 Записывает в bIsConditionGroup значение InArgs._IsConditionGroup.Get()
612 Записывает в WeakConditionGroup значение InArgs._WeakConditionGroup.Get()
613 Записывает в WeakConditionGroupQuery значение InArgs._WeakConditionGroupQuery.Get()
615 Операция — ChildSlot [ SNew(SComboBox<FName>) .ButtonStyle(FAppStyle::Get(), "NoBorder") .ForegroundColor(FSlateColor::UseForeground()) .IsEnabled(this, &SMovieGraphCollectionTreeOpTypeWidget::IsWidgetEnabled) .OptionsSource(bIsConditionGroup ? GetOpTypes<EMovieGraphConditionGroupOpType>() : GetOpTypes<EMovieGraphConditionGroupQueryOpType>()) .OnSelectionChanged(this, &SMovieGraphCollectionTreeOpTypeWidget::SetOpType) .OnGenerateWidget_Lambda([this](const FName& InOpType) { return GetOpTypeContents(InOpType, bIsConditionGroup); }) .Content() [ GetOpTypeContents(NAME_None, bIsConditionGroup) ] ]
```

<a id="sym-512613"></a>

## SMovieGraphCollectionTreeOpTypeWidget::Construct::__anon93eec7650f02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 624 · function

```
SMovieGraphCollectionTreeOpTypeWidget::Construct::__anon93eec7650f02(const FName& InOpType)
```

Лямбда AST · строки 624–626

```
623 Захват лямбды — [this]
625 Возвращает GetOpTypeContents(InOpType, bIsConditionGroup)
```

<a id="sym-512614"></a>

## SMovieGraphCollectionTreeOpTypeWidget::GetOpTypes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 635 · function

```
TArray<FName> * SMovieGraphCollectionTreeOpTypeWidget::GetOpTypes()
```

AST · строки 635–653

```
637 Операция — static_assert(TIsEnum<T>::Value, "Provided type must be an enum");
639 Объявляет — static TArray<FName> OpTypes;
641 Если (OpTypes.IsEmpty())
643   Объявляет — const UEnum* OpTypeEnum = StaticEnum<T>();
646   Цикл — for (int32 Index = 0; Index < OpTypeEnum->NumEnums() - 1; ++Index)
648     Вызывает OpTypes.Add(FName(OpTypeEnum->GetDisplayNameTextByIndex(Index).ToString()))
652 Возвращает &OpTypes
```

<a id="sym-512615"></a>

## SMovieGraphCollectionTreeOpTypeWidget::GetOpTypeContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 655 · function

```
TSharedRef<SWidget> SMovieGraphCollectionTreeOpTypeWidget::GetOpTypeContents(const FName & InOpName,const bool bIsConditionGroupOp) const
```

AST · строки 655–694

```
657 Объявляет — TSharedPtr<SWidget> OpTypeTextBlock;
661 Если (InOpName == NAME_None)
663   Вызывает SAssignNew(OpTypeTextBlock, STextBlock) .Text_Lambda([this, bIsConditionGroupOp]() { return FText::FromName(bIsConditionGroupOp ? GetCurrentConditionGroupOpType() : GetCurrentConditionGroupQueryOpType()); }) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
670 Иначе
672   Вызывает SAssignNew(OpTypeTextBlock, STextBlock) .Text(FText::FromName(InOpName)) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
677 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0, 0, 7.f, 0) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ OpTypeTextBlock.ToSharedRef() ]
```

<a id="sym-512616"></a>

## SMovieGraphCollectionTreeOpTypeWidget::GetOpTypeContents::__anon93eec7651002

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 665 · function

```
SMovieGraphCollectionTreeOpTypeWidget::GetOpTypeContents::__anon93eec7651002()
```

Лямбда AST · строки 665–667

```
664 Захват лямбды — [this, bIsConditionGroupOp]
666 Возвращает FText::FromName(bIsConditionGroupOp ? GetCurrentConditionGroupOpType() : GetCurrentConditionGroupQueryOpType())
```

<a id="sym-512617"></a>

## SMovieGraphCollectionTreeOpTypeWidget::IsWidgetEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 696 · function

```
bool SMovieGraphCollectionTreeOpTypeWidget::IsWidgetEnabled() const
```

AST · строки 696–711

```
698 Если (bIsConditionGroup && WeakConditionGroup.IsValid())
701   Возвращает !WeakConditionGroup->IsFirstConditionGroup()
704 Если (WeakConditionGroupQuery.IsValid())
707   Возвращает !WeakConditionGroupQuery->IsFirstConditionGroupQuery() && WeakConditionGroupQuery->IsEnabled()
710 Возвращает true
```

<a id="sym-512618"></a>

## SMovieGraphCollectionTreeOpTypeWidget::SetOpType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 713 · function

```
void SMovieGraphCollectionTreeOpTypeWidget::SetOpType(const FName InNewOpType,ESelectInfo::Type SelectInfo) const
```

AST · строки 713–725

```
715 Если (bIsConditionGroup && WeakConditionGroup.IsValid())
717   Объявляет — const UEnum* OpTypeEnum = StaticEnum<EMovieGraphConditionGroupOpType>();
718   Вызывает WeakConditionGroup->SetOperationType(static_cast<EMovieGraphConditionGroupOpType>(OpTypeEnum->GetValueByName(InNewOpType)))
720 Иначе
720   Если (WeakConditionGroupQuery.IsValid())
722     Объявляет — const UEnum* OpTypeEnum = StaticEnum<EMovieGraphConditionGroupQueryOpType>();
723     Вызывает WeakConditionGroupQuery->SetOperationType(static_cast<EMovieGraphConditionGroupQueryOpType>(OpTypeEnum->GetValueByName(InNewOpType)))
```

<a id="sym-512619"></a>

## SMovieGraphCollectionTreeOpTypeWidget::GetCurrentConditionGroupOpType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 727 · function

```
FName SMovieGraphCollectionTreeOpTypeWidget::GetCurrentConditionGroupOpType() const
```

AST · строки 727–739

```
729 Если (WeakConditionGroup.IsValid())
731   Объявляет — const UEnum* OpTypeEnum = StaticEnum<EMovieGraphConditionGroupOpType>();
732   Объявляет — const EMovieGraphConditionGroupOpType OpType = WeakConditionGroup->GetOperationType();
733   Объявляет — const FText DisplayNameText = OpTypeEnum->GetDisplayNameTextByValue(static_cast<__underlying_type(EMovieGraphConditionGroupOpType)>(OpType));
735   Возвращает FName(DisplayNameText.ToString())
738 Возвращает FName()
```

<a id="sym-512620"></a>

## SMovieGraphCollectionTreeOpTypeWidget::GetCurrentConditionGroupQueryOpType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 741 · function

```
FName SMovieGraphCollectionTreeOpTypeWidget::GetCurrentConditionGroupQueryOpType() const
```

AST · строки 741–753

```
743 Если (WeakConditionGroupQuery.IsValid())
745   Объявляет — const UEnum* OpTypeEnum = StaticEnum<EMovieGraphConditionGroupQueryOpType>();
746   Объявляет — const EMovieGraphConditionGroupQueryOpType OpType = WeakConditionGroupQuery->GetOperationType();
747   Объявляет — const FText DisplayNameText = OpTypeEnum->GetDisplayNameTextByValue(static_cast<__underlying_type(EMovieGraphConditionGroupQueryOpType)>(OpType));
749   Возвращает FName(DisplayNameText.ToString())
752 Возвращает FName()
```

<a id="sym-512621"></a>

## SMovieGraphCollectionTreeAddQueryContentWidget::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 755 · function

```
void SMovieGraphCollectionTreeAddQueryContentWidget::Construct(const FArguments & InArgs)
```

AST · строки 755–816

```
757 Объявляет — TWeakObjectPtr<UMovieGraphConditionGroupQueryBase> WeakQuery = InArgs._WeakQuery.Get();
759 Если (!WeakQuery.IsValid())
761   Завершает вызов без значения
765 Объявляет — const TSharedRef<SLayeredImage> AddIcon = SNew(SLayeredImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("LevelEditor.OpenAddContent.Background"));
769 Вызывает AddIcon->AddLayer(FAppStyle::GetBrush("LevelEditor.OpenAddContent.Overlay"))
771 Операция — ChildSlot [ SNew(SComboButton) .ToolTipText(LOCTEXT("AddConditionGroupQueryContent", "Add content to this query.")) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ContentPadding(0) .HasDownArrow(false) .IsEnabled_Lambda([WeakQuery]() { return WeakQuery.IsValid() && WeakQuery->IsEnabled(); }) .OnGetMenuContent_Lambda([WeakQuery]() { if (WeakQuery.IsValid()) { // Call the underlying query to get the contents of the menu. The query will call back to the widget if something was added so the UI has // an opportunity to refresh itself. return WeakQuery->GetAddMenuContents( UMovieGraphConditionGroupQueryBase::FMovieGraphConditionGroupQueryContentsChanged::CreateLambda([]() { FSlateApplication::Get().DismissAllMenus(); })); } return SNullWidget::NullWidget; }) .Visibility_Lambda([WeakQuery]() { if (WeakQuery.IsValid()) { return WeakQuery->HasAddMenu() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) .ButtonContent() [ SNew(SBox) .WidthOverride(16) .HeightOverride(16) [ AddIcon ] ] ]
```

<a id="sym-512622"></a>

## SMovieGraphCollectionTreeAddQueryContentWidget::Construct::__anon93eec7651102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 779 · function

```
SMovieGraphCollectionTreeAddQueryContentWidget::Construct::__anon93eec7651102()
```

Лямбда AST · строки 779–781

```
778 Захват лямбды — [WeakQuery]
780 Возвращает WeakQuery.IsValid() && WeakQuery->IsEnabled()
```

<a id="sym-512623"></a>

## SMovieGraphCollectionTreeAddQueryContentWidget::Construct::__anon93eec7651202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 783 · function

```
SMovieGraphCollectionTreeAddQueryContentWidget::Construct::__anon93eec7651202()
```

Лямбда AST · строки 783–796

```
782 Захват лямбды — [WeakQuery]
784 Если (WeakQuery.IsValid())
788   Возвращает WeakQuery->GetAddMenuContents( UMovieGraphConditionGroupQueryBase::FMovieGraphConditionGroupQueryContentsChanged::CreateLambda([]() { FSlateApplication::Get().DismissAllMenus(); }))
795 Возвращает SNullWidget::NullWidget
```

<a id="sym-512624"></a>

## SMovieGraphCollectionTreeAddQueryContentWidget::Construct::__anon93eec7651202::__anon93eec7651302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 790 · function

```
SMovieGraphCollectionTreeAddQueryContentWidget::Construct::__anon93eec7651202::__anon93eec7651302()
```

Лямбда AST · строки 790–792

```
789 Захват лямбды — []
791 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-512625"></a>

## SMovieGraphCollectionTreeAddQueryContentWidget::Construct::__anon93eec7651402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 798 · function

```
SMovieGraphCollectionTreeAddQueryContentWidget::Construct::__anon93eec7651402()
```

Лямбда AST · строки 798–805

```
797 Захват лямбды — [WeakQuery]
799 Если (WeakQuery.IsValid())
801   Возвращает WeakQuery->HasAddMenu() ? EVisibility::Visible : EVisibility::Collapsed
804 Возвращает EVisibility::Collapsed
```

<a id="sym-512626"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::Construct

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 818 · function

```
void SMovieGraphCollectionTreeQueryTypeSelectorWidget::Construct(const FArguments & InArgs)
```

AST · строки 818–842

```
820 Записывает в WeakConditionGroup значение InArgs._WeakConditionGroup.Get()
821 Записывает в WeakQuery значение InArgs._WeakQuery.Get()
822 Записывает в OnQueryTypeChanged значение InArgs._OnQueryTypeChanged
824 Операция — ChildSlot [ SNew(SComboBox<UClass*>) .IsEnabled_Lambda([this]() { return WeakQuery.IsValid() && WeakQuery->IsEnabled(); }) .OptionsSource(GetAvailableQueryTypes()) .OnSelectionChanged(this, &SMovieGraphCollectionTreeQueryTypeSelectorWidget::SetQueryType) .OnGenerateWidget_Lambda([this](UClass* InClass) { return GetQueryTypeContents(InClass); }) .Content() [ GetQueryTypeContents(nullptr) ] ]
```

<a id="sym-512627"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::Construct::__anon93eec7651502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 828 · function

```
SMovieGraphCollectionTreeQueryTypeSelectorWidget::Construct::__anon93eec7651502()
```

Лямбда AST · строки 828–830

```
827 Захват лямбды — [this]
829 Возвращает WeakQuery.IsValid() && WeakQuery->IsEnabled()
```

<a id="sym-512628"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::Construct::__anon93eec7651602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 834 · function

```
SMovieGraphCollectionTreeQueryTypeSelectorWidget::Construct::__anon93eec7651602(UClass* InClass)
```

Лямбда AST · строки 834–836

```
833 Захват лямбды — [this]
835 Возвращает GetQueryTypeContents(InClass)
```

<a id="sym-512629"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetAvailableQueryTypes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 844 · function

```
TArray<UClass * > * SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetAvailableQueryTypes()
```

AST · строки 844–868

```
846 Объявляет — static TArray<UClass*> QueryTypes;
848 Если (QueryTypes.IsEmpty())
850   Цикл — for (TObjectIterator<UClass> ClassIterator; ClassIterator; ++ClassIterator)
852     Объявляет — UClass* Class = *ClassIterator;
854     Если (Class->IsChildOf(UMovieGraphConditionGroupQueryBase::StaticClass()) && !Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_Hidden))
857       Вызывает QueryTypes.Add(Class)
861   Вызывает QueryTypes.Sort([](const UClass& InClass1, const UClass& InClass2) { return InClass1.GetName().Compare(InClass2.GetName(), ESearchCase::IgnoreCase) < 0; })
867 Возвращает &QueryTypes
```

<a id="sym-512630"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetAvailableQueryTypes::__anon93eec7651702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 862 · function

```
SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetAvailableQueryTypes::__anon93eec7651702(const UClass& InClass1, const UClass& InClass2)
```

Лямбда AST · строки 862–864

```
861 Захват лямбды — []
863 Возвращает InClass1.GetName().Compare(InClass2.GetName(), ESearchCase::IgnoreCase) < 0
```

<a id="sym-512631"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetQueryTypeContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 870 · function

```
TSharedRef<SWidget> SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetQueryTypeContents(UClass * InTypeClass) const
```

AST · строки 870–926

```
872 Объявляет — TSharedPtr<SWidget> QueryTypeTextBlock;
876 Если (InTypeClass == nullptr)
878   Вызывает SAssignNew(QueryTypeTextBlock, STextBlock) .Text_Lambda([this]() { return GetCurrentQueryTypeDisplayName(); }) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
886   Записывает в InTypeClass значение GetCurrentQueryType()
888 Иначе
890   Вызывает SAssignNew(QueryTypeTextBlock, STextBlock) .Text_Lambda([InTypeClass]() { if (const UMovieGraphConditionGroupQueryBase* Query = Cast<UMovieGraphConditionGroupQueryBase>(InTypeClass->GetDefaultObject())) { return Query->GetDisplayName(); } // Show the UClass display name as a backup return InTypeClass->GetDisplayNameText(); }) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
905 Объявляет — const FSlateIcon QueryTypeIcon = InTypeClass ? GetDefault<UMovieGraphConditionGroupQueryBase>(InTypeClass)->GetIcon() : FSlateIcon();
909 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0, 0, 7.f, 0) .AutoWidth() [ SNew(SImage) .Image(QueryTypeIcon.GetIcon()) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ QueryTypeTextBlock.ToSharedRef() ]
```

<a id="sym-512632"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetQueryTypeContents::__anon93eec7651802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 880 · function

```
SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetQueryTypeContents::__anon93eec7651802()
```

Лямбда AST · строки 880–882

```
879 Захват лямбды — [this]
881 Возвращает GetCurrentQueryTypeDisplayName()
```

<a id="sym-512633"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetQueryTypeContents::__anon93eec7651902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 892 · function

```
SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetQueryTypeContents::__anon93eec7651902()
```

Лямбда AST · строки 892–900

```
891 Захват лямбды — [InTypeClass]
893 Если (const UMovieGraphConditionGroupQueryBase* Query = Cast<UMovieGraphConditionGroupQueryBase>(InTypeClass->GetDefaultObject()))
895   Возвращает Query->GetDisplayName()
899 Возвращает InTypeClass->GetDisplayNameText()
```

<a id="sym-512634"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetCurrentQueryTypeDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 928 · function

```
FText SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetCurrentQueryTypeDisplayName() const
```

AST · строки 928–938

```
930 Если (const UClass* CurrentQueryType = GetCurrentQueryType())
932   Вызывает check(CurrentQueryType->IsChildOf(UMovieGraphConditionGroupQueryBase::StaticClass()))
934   Возвращает Cast<UMovieGraphConditionGroupQueryBase>(CurrentQueryType->GetDefaultObject())->GetDisplayName()
937 Возвращает FText()
```

<a id="sym-512635"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetCurrentQueryType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 940 · function

```
UClass * SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetCurrentQueryType() const
```

AST · строки 940–948

```
942 Если (WeakQuery.IsValid())
944   Возвращает WeakQuery->GetClass()
947 Возвращает nullptr
```

<a id="sym-512636"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::SetQueryType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 950 · function

```
void SMovieGraphCollectionTreeQueryTypeSelectorWidget::SetQueryType(UClass * InNewQueryType,ESelectInfo::Type SelectInfo)
```

AST · строки 950–975

```
952 Если (!WeakConditionGroup.IsValid() || !WeakQuery.IsValid())
954   Завершает вызов без значения
957 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeConditionGroupQueryType", "Change Condition Group Query Type"));
959 Объявляет — const int32 ExistingQueryIndex = WeakConditionGroup->GetQueries().Find(WeakQuery.Get());
962 Объявляет — const EMovieGraphConditionGroupQueryOpType PreviousOpType = WeakQuery->GetOperationType();
966 Объявляет — UMovieGraphConditionGroupQueryBase* NewQuery = WeakConditionGroup->AddQuery(InNewQueryType, ExistingQueryIndex != INDEX_NONE ? ExistingQueryIndex : -1);
967 Вызывает NewQuery->SetOperationType(PreviousOpType)
968 Вызывает WeakConditionGroup->RemoveQuery(WeakQuery.Get())
969 Записывает в WeakQuery значение MakeWeakObjectPtr(NewQuery)
971 Если (OnQueryTypeChanged.IsBound())
973   Вызывает OnQueryTypeChanged.Execute(WeakQuery)
```

<a id="sym-512637"></a>

## FMovieGraphCollectionsCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 977 · function

```
TSharedRef<IDetailCustomization> FMovieGraphCollectionsCustomization::MakeInstance()
```

AST · строки 977–980

```
979 Возвращает MakeShared<FMovieGraphCollectionsCustomization>()
```

<a id="sym-512638"></a>

## FMovieGraphCollectionsCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 982 · function

```
void FMovieGraphCollectionsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 982–1054

```
984 Объявляет — TArray<TWeakObjectPtr<UMovieGraphCollectionNode>> CollectionNodes = InDetailBuilder.GetObjectsOfTypeBeingCustomized<UMovieGraphCollectionNode>();
986 Если (CollectionNodes.Num() != 1)
989   Завершает вызов без значения
992 Объявляет — const TWeakObjectPtr<UMovieGraphCollectionNode> CollectionNode = CollectionNodes[0];
993 Если (!CollectionNode.IsValid())
995   Завершает вызов без значения
998 Объявляет — const TObjectPtr<UMovieGraphCollection> Collection = CollectionNode->Collection;
999 Записывает в WeakCollection значение Collection
1002 Объявляет — const TSharedRef<IPropertyHandle> CollectionProperty = InDetailBuilder.GetProperty("Collection");
1003 Вызывает CollectionProperty->MarkHiddenByCustomization()
1005 Объявляет — IDetailCategoryBuilder& CollectionCategory = InDetailBuilder.EditCategory("Collection");
1008 Операция — CollectionCategory.AddCustomRow(FText()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddNewConditionGroup", "Condition Group")) .OnClicked_Lambda([this] { if (WeakCollection.IsValid()) { const FScopedTransaction Transaction(LOCTEXT("AddConditionGroup", "Add Condition Group")); UMovieGraphConditionGroup* NewConditionGroup = WeakCollection->AddConditionGroup(); NewConditionGroup->AddQuery(UMovieGraphConditionGroupQuery_ActorName::StaticClass()); } return FReply::Handled(); }) ] ]
1033 Вызывает CollectionCategory.AddExternalObjectProperty({Collection}, FName(TEXT("CollectionName")))
1035 Объявляет — IDetailCategoryBuilder& ConditionsCategory = InDetailBuilder.EditCategory("Conditions");
1037 Объявляет — const TSharedPtr<IPropertyHandle> ConditionGroupsProperty = InDetailBuilder.AddObjectPropertyData({Collection}, FName(TEXT("ConditionGroups")));
1038 Объявляет — const TSharedPtr<IPropertyHandleArray> ConditionGroupsArrayProperty = ConditionGroupsProperty->AsArray();
1039 Вызывает check(ConditionGroupsArrayProperty)
1042 Объявляет — uint32 NumConditionGroups;
1043 Вызывает ConditionGroupsArrayProperty->GetNumElements(NumConditionGroups)
1044 Цикл — for (uint32 ConditionGroupIndex = 0; ConditionGroupIndex < NumConditionGroups; ++ConditionGroupIndex)
1046   Объявляет — const TSharedRef<IPropertyHandle> ConditionGroupProperty = ConditionGroupsArrayProperty->GetElement(ConditionGroupIndex);
1047   Вызывает ConditionsCategory.AddCustomBuilder(MakeShareable(new FMovieGraphConditionGroupBuilder(DetailBuilder.Pin().Get(), ConditionGroupProperty, ConditionGroupIndex, WeakCollection)))
1050 Вызывает ConditionGroupsArrayProperty->SetOnNumElementsChanged(FSimpleDelegate::CreateSPLambda(this, [&ConditionsCategory]() { ConditionsCategory.GetParentLayout().ForceRefreshDetails(); }))
```

<a id="sym-512639"></a>

## FMovieGraphCollectionsCustomization::CustomizeDetails::__anon93eec7651a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 1018 · function

```
FMovieGraphCollectionsCustomization::CustomizeDetails::__anon93eec7651a02
```

Лямбда AST · строки 1018–1028

```
1017 Захват лямбды — [this]
1019 Если (WeakCollection.IsValid())
1021   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddConditionGroup", "Add Condition Group"));
1023   Объявляет — UMovieGraphConditionGroup* NewConditionGroup = WeakCollection->AddConditionGroup();
1024   Вызывает NewConditionGroup->AddQuery(UMovieGraphConditionGroupQuery_ActorName::StaticClass())
1027 Возвращает FReply::Handled()
```

<a id="sym-512640"></a>

## FMovieGraphCollectionsCustomization::CustomizeDetails::__anon93eec7651b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 1051 · function

```
FMovieGraphCollectionsCustomization::CustomizeDetails::__anon93eec7651b02()
```

Лямбда AST · строки 1051–1053

```
1050 Захват лямбды — [&ConditionsCategory]
1052 Вызывает ConditionsCategory.GetParentLayout().ForceRefreshDetails()
```

<a id="sym-512641"></a>

## FMovieGraphCollectionsCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.cpp, строка 1056 · function

```
void FMovieGraphCollectionsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

AST · строки 1056–1060

```
1058 Записывает в DetailBuilder значение InDetailBuilder
1059 Вызывает CustomizeDetails(*InDetailBuilder)
```

<a id="sym-512642"></a>

## FMovieGraphCollectionDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 19 · prototype

```
FMovieGraphCollectionDragDropOp::DRAG_DROP_OPERATOR_TYPE(FMovieGraphCollectionDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-512643"></a>

## FMovieGraphCollectionDragDropOp::FMovieGraphCollectionDragDropOp

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 21 · prototype

```
FMovieGraphCollectionDragDropOp::FMovieGraphCollectionDragDropOp(const bool bIsConditionGroup,const int32 InitialIndex,TWeakObjectPtr<UMovieGraphConditionGroup> InWeakOwningConditionGroup=nullptr)
```

[Разбор связанной реализации](symbols-0513.md#sym-512579)

<a id="sym-512644"></a>

## FMovieGraphCollectionDragDropOp::Init

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 24 · prototype

```
void FMovieGraphCollectionDragDropOp::Init()
```

[Разбор связанной реализации](symbols-0513.md#sym-512580)

Комментарий исходника

```
Initialize the operation.
```

<a id="sym-512645"></a>

## FMovieGraphCollectionDragDropOp::SetValidTarget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 27 · prototype

```
void FMovieGraphCollectionDragDropOp::SetValidTarget(const bool bIsValidTarget)
```

[Разбор связанной реализации](symbols-0513.md#sym-512581)

Комментарий исходника

```
Set whether the operation is currently valid or not.
```

<a id="sym-512646"></a>

## FMovieGraphCollectionDragDropOp::GetIndex

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 30 · prototype

```
int32 FMovieGraphCollectionDragDropOp::GetIndex() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512582)

Комментарий исходника

```
The index of the condition group or condition group query being dragged.
```

<a id="sym-512647"></a>

## FMovieGraphCollectionDragDropOp::IsConditionGroup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 33 · prototype

```
bool FMovieGraphCollectionDragDropOp::IsConditionGroup() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512583)

Комментарий исходника

```
Whether this operation represents a condition group (true) or condition group query (false).
```

<a id="sym-512648"></a>

## FMovieGraphCollectionDragDropOp::GetOwningConditionGroup

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 36 · prototype

```
TWeakObjectPtr<UMovieGraphConditionGroup> FMovieGraphCollectionDragDropOp::GetOwningConditionGroup() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512584)

Комментарий исходника

```
Get the condition group that owns the query being dragged (nullptr for dragging a condition group).
```

<a id="sym-512649"></a>

## FMovieGraphCollectionDragDropHandler::FMovieGraphCollectionDragDropHandler

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 53 · prototype

```
FMovieGraphCollectionDragDropHandler::FMovieGraphCollectionDragDropHandler(const bool bIsConditionGroup,IDetailLayoutBuilder * InDetailBuilder,UMovieGraphCollection * InCollection,const int32 ConditionGroupIndex,TWeakObjectPtr<UMovieGraphConditionGroup> InWeakConditionGroup,const int32 ConditionGroupQueryIndex)
```

[Разбор связанной реализации](symbols-0513.md#sym-512585)

<a id="sym-512650"></a>

## FMovieGraphCollectionDragDropHandler::CreateDragDropOperation

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 56 · prototype

```
TSharedPtr<FDragDropOperation> FMovieGraphCollectionDragDropHandler::CreateDragDropOperation() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512586)

Комментарий исходника

```
~ Begin IDetailDragDropHandler interface
```

<a id="sym-512651"></a>

## FMovieGraphCollectionDragDropHandler::AcceptDrop

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 57 · prototype

```
bool FMovieGraphCollectionDragDropHandler::AcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512587)

<a id="sym-512652"></a>

## FMovieGraphCollectionDragDropHandler::CanAcceptDrop

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 58 · prototype

```
TOptional<EItemDropZone> FMovieGraphCollectionDragDropHandler::CanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512588)

<a id="sym-512653"></a>

## FMovieGraphConditionGroupQueryBuilder::FMovieGraphConditionGroupQueryBuilder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 85 · prototype

```
FMovieGraphConditionGroupQueryBuilder::FMovieGraphConditionGroupQueryBuilder(IDetailLayoutBuilder * InDetailBuilder,TSharedRef<IPropertyHandle> InConditionGroupQueryProperty,int32 ConditionGroupQueryIndex,const TWeakObjectPtr<UMovieGraphConditionGroup> & InWeakConditionGroup)
```

[Разбор связанной реализации](symbols-0513.md#sym-512589)

<a id="sym-512654"></a>

## FMovieGraphConditionGroupQueryBuilder::GetName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 88 · prototype

```
FName FMovieGraphConditionGroupQueryBuilder::GetName() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512590)

Комментарий исходника

```
~ Begin IDetailCustomNodeBuilder interface
```

<a id="sym-512655"></a>

## FMovieGraphConditionGroupQueryBuilder::InitiallyCollapsed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 89 · function

```
bool FMovieGraphConditionGroupQueryBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–89

```
89 Возвращает false
```

<a id="sym-512656"></a>

## FMovieGraphConditionGroupQueryBuilder::RequiresTick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 90 · function

```
bool FMovieGraphConditionGroupQueryBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–90

```
90 Возвращает false
```

<a id="sym-512657"></a>

## FMovieGraphConditionGroupQueryBuilder::Tick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 91 · function

```
void FMovieGraphConditionGroupQueryBuilder::Tick(float DeltaTime)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-512658"></a>

## FMovieGraphConditionGroupQueryBuilder::GenerateHeaderRowContent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 92 · prototype

```
void FMovieGraphConditionGroupQueryBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-0513.md#sym-512591)

<a id="sym-512659"></a>

## FMovieGraphConditionGroupQueryBuilder::GenerateChildContent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 93 · prototype

```
void FMovieGraphConditionGroupQueryBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0513.md#sym-512592)

<a id="sym-512660"></a>

## FMovieGraphConditionGroupQueryBuilder::AddQueryTypeWidgets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 97 · prototype

```
void FMovieGraphConditionGroupQueryBuilder::AddQueryTypeWidgets(TWeakObjectPtr<UMovieGraphConditionGroupQueryBase> WeakQuery,IDetailChildrenBuilder & ChildrenBuilder) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512601)

<a id="sym-512661"></a>

## FMovieGraphConditionGroupBuilder::FMovieGraphConditionGroupBuilder

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 117 · prototype

```
FMovieGraphConditionGroupBuilder::FMovieGraphConditionGroupBuilder(IDetailLayoutBuilder * InDetailBuilder,TSharedRef<IPropertyHandle> InConditionGroupProperty,const uint32 InConditionGroupIndex,TWeakObjectPtr<UMovieGraphCollection> & InWeakCollection)
```

[Разбор связанной реализации](symbols-0513.md#sym-512605)

<a id="sym-512662"></a>

## FMovieGraphConditionGroupBuilder::GetName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 120 · prototype

```
FName FMovieGraphConditionGroupBuilder::GetName() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512606)

Комментарий исходника

```
~ Begin IDetailCustomNodeBuilder interface
```

<a id="sym-512663"></a>

## FMovieGraphConditionGroupBuilder::InitiallyCollapsed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 121 · function

```
bool FMovieGraphConditionGroupBuilder::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–121

```
121 Возвращает false
```

<a id="sym-512664"></a>

## FMovieGraphConditionGroupBuilder::RequiresTick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 122 · function

```
bool FMovieGraphConditionGroupBuilder::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–122

```
122 Возвращает false
```

<a id="sym-512665"></a>

## FMovieGraphConditionGroupBuilder::Tick

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 123 · function

```
void FMovieGraphConditionGroupBuilder::Tick(float DeltaTime)
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-512666"></a>

## FMovieGraphConditionGroupBuilder::GetPropertyHandle

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 124 · function

```
TSharedPtr<IPropertyHandle> FMovieGraphConditionGroupBuilder::GetPropertyHandle() const
```

AST · строки 124–124

```
124 Возвращает ConditionGroupProperty
```

<a id="sym-512667"></a>

## FMovieGraphConditionGroupBuilder::GenerateHeaderRowContent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 125 · prototype

```
void FMovieGraphConditionGroupBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-0513.md#sym-512607)

<a id="sym-512668"></a>

## FMovieGraphConditionGroupBuilder::GenerateChildContent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 126 · prototype

```
void FMovieGraphConditionGroupBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0513.md#sym-512611)

<a id="sym-512669"></a>

## SMovieGraphCollectionTreeOpTypeWidget::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 149 · function

```
SMovieGraphCollectionTreeOpTypeWidget::SLATE_BEGIN_ARGS(SMovieGraphCollectionTreeOpTypeWidget)
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-512670"></a>

## SMovieGraphCollectionTreeOpTypeWidget::SLATE_ATTRIBUTE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 150 · prototype

```
SMovieGraphCollectionTreeOpTypeWidget::SLATE_ATTRIBUTE(bool,IsConditionGroup)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-512671"></a>

## SMovieGraphCollectionTreeOpTypeWidget::GetOpTypes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 170 · prototype

```
TArray<FName> * SMovieGraphCollectionTreeOpTypeWidget::GetOpTypes()
```

[Разбор связанной реализации](symbols-0513.md#sym-512614)

Комментарий исходника

```
Gets the names of all op types available.
```

<a id="sym-512672"></a>

## SMovieGraphCollectionTreeOpTypeWidget::GetOpTypeContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 173 · prototype

```
TSharedRef<SWidget> SMovieGraphCollectionTreeOpTypeWidget::GetOpTypeContents(const FName & InOpName,const bool bIsConditionGroupOp) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512615)

Комментарий исходника

```
Gets a widget (icon + name) representing the given op.
```

<a id="sym-512673"></a>

## SMovieGraphCollectionTreeOpTypeWidget::IsWidgetEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 176 · prototype

```
bool SMovieGraphCollectionTreeOpTypeWidget::IsWidgetEnabled() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512617)

Комментарий исходника

```
Whether this widget is currently enabled.
```

<a id="sym-512674"></a>

## SMovieGraphCollectionTreeOpTypeWidget::SetOpType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 179 · prototype

```
void SMovieGraphCollectionTreeOpTypeWidget::SetOpType(const FName InNewOpType,ESelectInfo::Type SelectInfo) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512618)

Комментарий исходника

```
Sets the op type for the condition group or condition group query.
```

<a id="sym-512675"></a>

## SMovieGraphCollectionTreeOpTypeWidget::GetCurrentConditionGroupOpType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 182 · prototype

```
FName SMovieGraphCollectionTreeOpTypeWidget::GetCurrentConditionGroupOpType() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512619)

Комментарий исходника

```
Gets the currently-assigned op type for the condition group.
```

<a id="sym-512676"></a>

## SMovieGraphCollectionTreeOpTypeWidget::GetCurrentConditionGroupQueryOpType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 185 · prototype

```
FName SMovieGraphCollectionTreeOpTypeWidget::GetCurrentConditionGroupQueryOpType() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512620)

Комментарий исходника

```
Gets the currently-assigned op type for the condition group query.
```

<a id="sym-512677"></a>

## SMovieGraphCollectionTreeAddQueryContentWidget::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 195 · function

```
SMovieGraphCollectionTreeAddQueryContentWidget::SLATE_BEGIN_ARGS(SMovieGraphCollectionTreeAddQueryContentWidget)
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-512678"></a>

## SMovieGraphCollectionTreeAddQueryContentWidget::SLATE_ATTRIBUTE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 196 · prototype

```
SMovieGraphCollectionTreeAddQueryContentWidget::SLATE_ATTRIBUTE(TWeakObjectPtr<UMovieGraphConditionGroupQueryBase>,WeakQuery)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-512679"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::DECLARE_DELEGATE_OneParam

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 208 · prototype

```
SMovieGraphCollectionTreeQueryTypeSelectorWidget::DECLARE_DELEGATE_OneParam(FOnQueryTypeChanged,TWeakObjectPtr<UMovieGraphConditionGroupQueryBase>)
```

Явное объявление · строки 208–208

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryTypeChanged,TWeakObjectPtr<UMovieGraphConditionGroupQueryBase>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-512680"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::SLATE_BEGIN_ARGS

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 210 · function

```
SMovieGraphCollectionTreeQueryTypeSelectorWidget::SLATE_BEGIN_ARGS(SMovieGraphCollectionTreeQueryTypeSelectorWidget)
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-512681"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::SLATE_ATTRIBUTE

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 211 · prototype

```
SMovieGraphCollectionTreeQueryTypeSelectorWidget::SLATE_ATTRIBUTE(TWeakObjectPtr<UMovieGraphConditionGroup>,WeakConditionGroup)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-512682"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetAvailableQueryTypes

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 220 · prototype

```
TArray<UClass * > * SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetAvailableQueryTypes()
```

[Разбор связанной реализации](symbols-0513.md#sym-512629)

Комментарий исходника

```
Gets the query types which are available to be selected and added to the condition group.
```

<a id="sym-512683"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetQueryTypeContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 223 · prototype

```
TSharedRef<SWidget> SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetQueryTypeContents(UClass * InTypeClass) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512631)

Комментарий исходника

```
Gets the widget that displays an individual query type.
```

<a id="sym-512684"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetCurrentQueryTypeDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 226 · prototype

```
FText SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetCurrentQueryTypeDisplayName() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512634)

Комментарий исходника

```
Gets the display name of the currently selected query.
```

<a id="sym-512685"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetCurrentQueryType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 229 · prototype

```
UClass * SMovieGraphCollectionTreeQueryTypeSelectorWidget::GetCurrentQueryType() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512635)

Комментарий исходника

```
Gets the UClass associated with the currently selected query.
```

<a id="sym-512686"></a>

## SMovieGraphCollectionTreeQueryTypeSelectorWidget::SetQueryType

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 232 · prototype

```
void SMovieGraphCollectionTreeQueryTypeSelectorWidget::SetQueryType(UClass * InNewQueryType,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0513.md#sym-512636)

Комментарий исходника

```
Updates the query to the query type which was selected.
```

<a id="sym-512687"></a>

## FMovieGraphCollectionsCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 249 · prototype

```
TSharedRef<IDetailCustomization> FMovieGraphCollectionsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0513.md#sym-512637)

<a id="sym-512688"></a>

## FMovieGraphCollectionsCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 253 · prototype

```
void FMovieGraphCollectionsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0513.md#sym-512638)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-512689"></a>

## FMovieGraphCollectionsCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCollectionsCustomization.h, строка 254 · prototype

```
void FMovieGraphCollectionsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0513.md#sym-512641)

<a id="sym-512690"></a>

## UE::MovieRenderPipelineEditor::Private::AddVariableAssignments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCustomizationUtils.cpp, строка 18 · function

```
void UE::MovieRenderPipelineEditor::Private::AddVariableAssignments(TArray<TObjectPtr<UMovieJobVariableAssignmentContainer>> & InVariableAssignments,IDetailCategoryBuilder & InCategory,IDetailLayoutBuilder * InDetailBuilder)
```

AST · строки 18–45

```
21 Перебор — for (TObjectPtr<UMovieJobVariableAssignmentContainer>& VariableAssignment : InVariableAssignments)
24   Если (VariableAssignment->GetNumAssignments() <= 0)
26     Переходит к следующей итерации — continue;
30   Объявляет — TSoftObjectPtr<UMovieGraphConfig> SoftGraphConfig = VariableAssignment->GetGraphConfig();
31   Если (const UMovieGraphConfig* GraphConfig = SoftGraphConfig.Get())
33     Объявляет — constexpr bool bForAdvanced = false;
34     Объявляет — constexpr bool bStartExpanded = true;
35     Объявляет — IDetailGroup& GraphGroup = InCategory.AddGroup(GraphConfig->GetFName(), FText::FromString(GraphConfig->GetName()), bForAdvanced, bStartExpanded);
38     Объявляет — TSharedPtr<IPropertyHandle> ValueProperty = InDetailBuilder->AddObjectPropertyData({VariableAssignment}, FName("Value"));
39     Вызывает GraphGroup.AddPropertyRow(ValueProperty.ToSharedRef())
42     Вызывает InCategory.SetCategoryVisibility(true)
```

<a id="sym-512691"></a>

## UE::MovieRenderPipelineEditor::Private::AddTokenAutocompleteToPropertyRow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCustomizationUtils.cpp, строка 47 · function

```
void UE::MovieRenderPipelineEditor::Private::AddTokenAutocompleteToPropertyRow(IDetailPropertyRow * InPropertyRow)
```

AST · строки 47–135

```
50 Объявляет — auto IsDirectoryPathProperty = [](const TSharedPtr<IPropertyHandle>& InPropertyHandle) { const FProperty* Property = InPropertyHandle->GetProperty(); if (const FStructProperty* StructProperty = CastField<FStructProperty>(Property)) { if (const TObjectPtr<UScriptStruct> Struct = StructProperty->Struct) { return Struct->IsChildOf<FDirectoryPath>(); } } return false; };
64 Если (!InPropertyRow)
66   Завершает вызов без значения
71 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = InPropertyRow->GetPropertyHandle();
72 Если (IsDirectoryPathProperty(PropertyHandle))
74   Завершает вызов без значения
79 Если (IsDirectoryPathProperty(PropertyHandle))
81   Если (const TSharedPtr<IPropertyHandle> PathProperty = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FDirectoryPath, Path)))
83     Записывает в PropertyHandle значение PathProperty
88 Объявляет — FNamingTokenFilterArgs NamingTokenFilterArgs;
89 Вызывает NamingTokenFilterArgs.AdditionalNamespacesToInclude.Add(UMovieRenderPipelineNamingTokens::TokenNamespace)
91 Операция — InPropertyRow->CustomWidget() .PropertyHandleList({PropertyHandle}) .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.0f) [ SNew(SNamingTokensEditableTextBox) .Text_Lambda([WeakAutocompleteProperty = PropertyHandle.ToWeakPtr()]() { FString InitialTextString; if (const TSharedPtr<IPropertyHandle> PropertyPin = WeakAutocompleteProperty.Pin()) { PropertyPin->GetValue(InitialTextString); } return FText::FromString(InitialTextString); }) .OnTextCommitted_Lambda([WeakAutocompleteProperty = PropertyHandle.ToWeakPtr()](const FText& InNewText, ETextCommit::Type CommitType) { if (const TSharedPtr<IPropertyHandle> PropertyPin = WeakAutocompleteProperty.Pin()) { const FPropertyAccess::Result Result = PropertyPin->SetValueFromFormattedString(InNewText.ToString()); if (Result != FPropertyAccess::Success) { UE_LOGF(LogMovieRenderPipeline, Warning, "Unable to insert token into format string (could not update FProperty)."); } } }) .Contexts({}) .FilterArgs(NamingTokenFilterArgs) .NamespaceSuggestionPriority({ UMovieRenderPipelineNamingTokens::TokenNamespace }) .IsReadOnly(false) .CanDisplayResolvedText(false) .AllowMultiLine(false) .EnableSuggestionDropdown(true) .TextBoxPadding(FMargin(4)) .Style(&FMovieRenderPipelineStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("MovieRenderPipeline.AutocompleteTextStyle")) .ArgumentStyle(&FMovieRenderPipelineStyle::Get().GetWidgetStyle<FTextBlockStyle>("MovieRenderPipeline.AutocompleteArgumentTextStyle")) ]
```

<a id="sym-512692"></a>

## UE::MovieRenderPipelineEditor::Private::AddTokenAutocompleteToPropertyRow::__anon6ca878570102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCustomizationUtils.cpp, строка 51 · function

```
UE::MovieRenderPipelineEditor::Private::AddTokenAutocompleteToPropertyRow::__anon6ca878570102(const TSharedPtr<IPropertyHandle>& InPropertyHandle)
```

Лямбда AST · строки 51–62

```
50 Захват лямбды — []
52 Объявляет — const FProperty* Property = InPropertyHandle->GetProperty();
53 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
55   Если (const TObjectPtr<UScriptStruct> Struct = StructProperty->Struct)
57     Возвращает Struct->IsChildOf<FDirectoryPath>()
61 Возвращает false
```

<a id="sym-512693"></a>

## UE::MovieRenderPipelineEditor::Private::AddTokenAutocompleteToPropertyRow::__anon6ca878570202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCustomizationUtils.cpp, строка 102 · function

```
UE::MovieRenderPipelineEditor::Private::AddTokenAutocompleteToPropertyRow::__anon6ca878570202()
```

Лямбда AST · строки 102–111

```
101 Захват лямбды — [WeakAutocompleteProperty = PropertyHandle.ToWeakPtr()]
103 Объявляет — FString InitialTextString;
105 Если (const TSharedPtr<IPropertyHandle> PropertyPin = WeakAutocompleteProperty.Pin())
107   Вызывает PropertyPin->GetValue(InitialTextString)
110 Возвращает FText::FromString(InitialTextString)
```

<a id="sym-512694"></a>

## UE::MovieRenderPipelineEditor::Private::AddTokenAutocompleteToPropertyRow::__anon6ca878570302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCustomizationUtils.cpp, строка 113 · function

```
UE::MovieRenderPipelineEditor::Private::AddTokenAutocompleteToPropertyRow::__anon6ca878570302(const FText& InNewText, ETextCommit::Type CommitType)
```

Лямбда AST · строки 113–123

```
112 Захват лямбды — [WeakAutocompleteProperty = PropertyHandle.ToWeakPtr()]
114 Если (const TSharedPtr<IPropertyHandle> PropertyPin = WeakAutocompleteProperty.Pin())
116   Объявляет — const FPropertyAccess::Result Result = PropertyPin->SetValueFromFormattedString(InNewText.ToString());
118   Если (Result != FPropertyAccess::Success)
120     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "Unable to insert token into format string (could not update FProperty).")
```

<a id="sym-512695"></a>

## UE::MovieRenderPipelineEditor::Private::AddVariableAssignments

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCustomizationUtils.h, строка 16 · prototype

```
void UE::MovieRenderPipelineEditor::Private::AddVariableAssignments(TArray<TObjectPtr<UMovieJobVariableAssignmentContainer>> & InVariableAssignments,IDetailCategoryBuilder & InCategory,IDetailLayoutBuilder * InDetailBuilder)
```

[Разбор связанной реализации](symbols-0513.md#sym-512690)

Комментарий исходника

```
Adds InVariableAssignments to the given InCategory. For each graph that is used within InVariableAssignments, a dedicated sub-category (named
the name of the graph) is added under the given category.
```

<a id="sym-512696"></a>

## UE::MovieRenderPipelineEditor::Private::AddTokenAutocompleteToPropertyRow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphCustomizationUtils.h, строка 19 · prototype

```
void UE::MovieRenderPipelineEditor::Private::AddTokenAutocompleteToPropertyRow(IDetailPropertyRow * InPropertyRow)
```

[Разбор связанной реализации](symbols-0513.md#sym-512691)

Комментарий исходника

```
Adds the Naming Tokens token autocomplete widget to the given property row.
```

<a id="sym-512697"></a>

## FMovieGraphExecuteScriptNodeCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphExecuteScriptNodeCustomization.h, строка 16 · function

```
TSharedRef<IDetailCustomization> FMovieGraphExecuteScriptNodeCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FMovieGraphExecuteScriptNodeCustomization>()
```

<a id="sym-512698"></a>

## FMovieGraphExecuteScriptNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphExecuteScriptNodeCustomization.h, строка 23 · function

```
void FMovieGraphExecuteScriptNodeCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

Передаёт управление CustomizeDetails с аргументами *DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-512699"></a>

## FMovieGraphExecuteScriptNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphExecuteScriptNodeCustomization.h, строка 28 · function

```
void FMovieGraphExecuteScriptNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 28–71

```
30 Объявляет — const TSharedRef<IPropertyHandle> ModeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphExecuteScriptNode, Mode));
31 Объявляет — const TSharedRef<IPropertyHandle> EditorOnlyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphExecuteScriptNode, EditorOnlyScript));
32 Объявляет — const TSharedRef<IPropertyHandle> EditorAndRuntimeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphExecuteScriptNode, EditorAndRuntimeScript));
35 Объявляет — auto GetModeValue = [ModeHandle]() -> EMovieGraphExecuteScriptMode { constexpr EMovieGraphExecuteScriptMode InvalidMode = EMovieGraphExecuteScriptMode::Count; if (ModeHandle->IsValidHandle()) { uint8 ModeValue = static_cast<uint8>(InvalidMode); if (ModeHandle->GetValue(ModeValue) == FPropertyAccess::Success) { return static_cast<EMovieGraphExecuteScriptMode>(ModeValue); } } return InvalidMode; };
52 Объявляет — const TAttribute<EVisibility> EditorOnlyVisibleAttr = TAttribute<EVisibility>::Create([GetModeValue]() { return (GetModeValue() == EMovieGraphExecuteScriptMode::EditorOnly) ? EVisibility::Visible : EVisibility::Collapsed; });
57 Объявляет — const TAttribute<EVisibility> EditorAndRuntimeVisibleAttr = TAttribute<EVisibility>::Create([GetModeValue]() { return (GetModeValue() == EMovieGraphExecuteScriptMode::EditorAndRuntime) ? EVisibility::Visible : EVisibility::Collapsed; });
63 Если (IDetailPropertyRow* EditorOnlyRow = DetailBuilder.EditDefaultProperty(EditorOnlyHandle))
65   Вызывает EditorOnlyRow->Visibility(EditorOnlyVisibleAttr)
67 Если (IDetailPropertyRow* EditorAndRuntimeRow = DetailBuilder.EditDefaultProperty(EditorAndRuntimeHandle))
69   Вызывает EditorAndRuntimeRow->Visibility(EditorAndRuntimeVisibleAttr)
```

<a id="sym-512700"></a>

## FMovieGraphExecuteScriptNodeCustomization::CustomizeDetails::__anon31b1f9590102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphExecuteScriptNodeCustomization.h, строка 36 · function

```
EMovieGraphExecuteScriptMode FMovieGraphExecuteScriptNodeCustomization::CustomizeDetails::__anon31b1f9590102()
```

Лямбда AST · строки 36–50

```
35 Захват лямбды — [ModeHandle]
37 Объявляет — constexpr EMovieGraphExecuteScriptMode InvalidMode = EMovieGraphExecuteScriptMode::Count;
39 Если (ModeHandle->IsValidHandle())
41   Объявляет — uint8 ModeValue = static_cast<uint8>(InvalidMode);
43   Если (ModeHandle->GetValue(ModeValue) == FPropertyAccess::Success)
45     Возвращает static_cast<EMovieGraphExecuteScriptMode>(ModeValue)
49 Возвращает InvalidMode
```

<a id="sym-512701"></a>

## FMovieGraphExecuteScriptNodeCustomization::CustomizeDetails::__anon31b1f9590202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphExecuteScriptNodeCustomization.h, строка 53 · function

```
FMovieGraphExecuteScriptNodeCustomization::CustomizeDetails::__anon31b1f9590202()
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [GetModeValue]
54 Возвращает (GetModeValue() == EMovieGraphExecuteScriptMode::EditorOnly) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-512702"></a>

## FMovieGraphExecuteScriptNodeCustomization::CustomizeDetails::__anon31b1f9590302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphExecuteScriptNodeCustomization.h, строка 58 · function

```
FMovieGraphExecuteScriptNodeCustomization::CustomizeDetails::__anon31b1f9590302()
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [GetModeValue]
59 Возвращает (GetModeValue() == EMovieGraphExecuteScriptMode::EditorAndRuntime) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-512703"></a>

## FMovieGraphLightModifierCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 22 · function

```
TSharedRef<IDetailCustomization> FMovieGraphLightModifierCustomization::MakeInstance()
```

AST · строки 22–25

```
24 Возвращает MakeShared<FMovieGraphLightModifierCustomization>()
```

<a id="sym-512704"></a>

## FMovieGraphLightModifierCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 27 · function

```
void FMovieGraphLightModifierCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 27–198

```
30 Объявляет — const TWeakInterfacePtr<IMovieGraphModifierNodeInterface> ModifierNode = GetSelectedModifierNode();
31 Если (!ModifierNode.IsValid())
33   Завершает вызов без значения
37 Объявляет — IDetailCategoryBuilder& CollectionsCategory = InDetailBuilder.EditCategory(FName("Collections"), FText::GetEmpty(), ECategoryPriority::Uncommon);
39 Вызывает CollectionsCategory.HeaderContent ( SNew(SMovieGraphCollectionsHeaderWidget) .WeakModifierInterface(ModifierNode) .OnCollectionPicked_Lambda([this](const FName CollectionName) { CollectionsList->Refresh(); }) , /* bWholeRowContent */ true)
50 Операция — CollectionsCategory.AddCustomRow(FText::GetEmpty()) .WholeRowWidget [ SAssignNew(CollectionsList, SMovieGraphModifierCollectionsList) .WeakModifierInterface(ModifierNode) ]
58 Объявляет — IDetailCategoryBuilder& CustomCategory = InDetailBuilder.EditCategory(FName("Custom"), FText::GetEmpty(), ECategoryPriority::Uncommon);
60 Вызывает CustomCategory.HeaderContent ( SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("CustomHeaderText", "Custom")) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(5.f, 0, 0, 0) [ SNew(SComboButton) .ToolTipText(LOCTEXT("AddCustomLightPropertyTooltip", "Add a light property that will be updated by this modifier.")) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ContentPadding(0) .HasDownArrow(false) .OnGetMenuContent_Lambda([this, ModifierNode]() { return GetCustomMenuContents(ModifierNode); }) .ButtonContent() [ SNew(SBox) .WidthOverride(16) .HeightOverride(16) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.AddCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] , /* bWholeRowContent */ true)
102 Объявляет — const TSharedRef<IPropertyHandle> LightingValuesProperty = InDetailBuilder.GetProperty(TEXT("DynamicProperties"), UMovieGraphNode::StaticClass());
103 Если (LightingValuesProperty->IsValidHandle())
105   Вызывает InDetailBuilder.HideProperty(LightingValuesProperty)
106   Вызывает CustomCategory.AddProperty(LightingValuesProperty)
110 Если (const UMovieGraphLightModifierNode* LightModifierNode = Cast<UMovieGraphLightModifierNode>(ModifierNode.Get()))
112   Если (LightModifierNode->GetNumCustomLightProperties() == 0)
114     Операция — CustomCategory.AddCustomRow(FText::GetEmpty()) .WholeRowWidget .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SBox) .Padding(15.f) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Font(InDetailBuilder.GetDetailFontItalic()) .Text(FText::FromString(TEXT("Add a Custom Light Property"))) ] ]
132 Объявляет — int32 SortOrder = 0;
133 Вызывает InDetailBuilder.EditCategory(FName("Modifier")).SetSortOrder(SortOrder)
134 Вызывает InDetailBuilder.EditCategory(FName("Collections")).SetSortOrder(++SortOrder)
135 Вызывает InDetailBuilder.EditCategory(FName("Light")).SetSortOrder(++SortOrder)
136 Вызывает InDetailBuilder.EditCategory(FName("RayTracing")).SetSortOrder(++SortOrder)
137 Вызывает InDetailBuilder.EditCategory(FName("Custom")).SetSortOrder(++SortOrder)
139 Объявляет — const TSharedRef<IPropertyHandle> IntensityMethodProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, IntensityMethod));
140 Объявляет — const TSharedRef<IPropertyHandle> IntensityUnitsProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, IntensityUnits));
141 Объявляет — const TSharedRef<IPropertyHandle> PointLightIntensityUnitsProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, PointLightIntensityUnits));
142 Объявляет — const TSharedRef<IPropertyHandle> RectLightIntensityUnitsProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, RectLightIntensityUnits));
143 Объявляет — const TSharedRef<IPropertyHandle> SpotLightIntensityUnitsProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, SpotLightIntensityUnits));
149 Вызывает IntensityMethodProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSPLambda(this, [this]() { if (const TSharedPtr<IDetailLayoutBuilder> DetailBuilderPin = DetailBuilder.Pin()) { DetailBuilderPin->ForceRefreshDetails(); } }))
158 Вызывает IntensityUnitsProperty->SetOnPropertyValuePreChange(FSimpleDelegate::CreateSP(this, &FMovieGraphLightModifierCustomization::OnIntensityUnitsValuePreChange, GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, IntensityUnits)))
159 Вызывает PointLightIntensityUnitsProperty->SetOnPropertyValuePreChange(FSimpleDelegate::CreateSP(this, &FMovieGraphLightModifierCustomization::OnIntensityUnitsValuePreChange, GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, PointLightIntensityUnits)))
160 Вызывает RectLightIntensityUnitsProperty->SetOnPropertyValuePreChange(FSimpleDelegate::CreateSP(this, &FMovieGraphLightModifierCustomization::OnIntensityUnitsValuePreChange, GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, RectLightIntensityUnits)))
161 Вызывает SpotLightIntensityUnitsProperty->SetOnPropertyValuePreChange(FSimpleDelegate::CreateSP(this, &FMovieGraphLightModifierCustomization::OnIntensityUnitsValuePreChange, GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, SpotLightIntensityUnits)))
165 Вызывает IntensityUnitsProperty->SetOnPropertyValueChanged( FSimpleDelegate::CreateSP(this, &FMovieGraphLightModifierCustomization::OnIntensityUnitsValueChange, GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, Intensity), GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, IntensityUnits)))
169 Вызывает PointLightIntensityUnitsProperty->SetOnPropertyValueChanged( FSimpleDelegate::CreateSP(this, &FMovieGraphLightModifierCustomization::OnIntensityUnitsValueChange, GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, PointLightIntensity), GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, PointLightIntensityUnits)))
173 Вызывает RectLightIntensityUnitsProperty->SetOnPropertyValueChanged( FSimpleDelegate::CreateSP(this, &FMovieGraphLightModifierCustomization::OnIntensityUnitsValueChange, GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, RectLightIntensity), GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, RectLightIntensityUnits)))
177 Вызывает SpotLightIntensityUnitsProperty->SetOnPropertyValueChanged( FSimpleDelegate::CreateSP(this, &FMovieGraphLightModifierCustomization::OnIntensityUnitsValueChange, GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, SpotLightIntensity), GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, SpotLightIntensityUnits)))
184 Вызывает ShowPropertyConditionally(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, Intensity), EMovieGraphLightModifierIntensityMethod::PointRectSpot)
185 Вызывает ShowPropertyConditionally(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, IntensityUnits), EMovieGraphLightModifierIntensityMethod::PointRectSpot)
186 Вызывает ShowPropertyConditionally(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, PointLightIntensity), EMovieGraphLightModifierIntensityMethod::PerLightActor)
187 Вызывает ShowPropertyConditionally(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, PointLightIntensityUnits), EMovieGraphLightModifierIntensityMethod::PerLightActor)
188 Вызывает ShowPropertyConditionally(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, RectLightIntensity), EMovieGraphLightModifierIntensityMethod::PerLightActor)
189 Вызывает ShowPropertyConditionally(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, RectLightIntensityUnits), EMovieGraphLightModifierIntensityMethod::PerLightActor)
190 Вызывает ShowPropertyConditionally(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, SpotLightIntensity), EMovieGraphLightModifierIntensityMethod::PerLightActor)
191 Вызывает ShowPropertyConditionally(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, SpotLightIntensityUnits), EMovieGraphLightModifierIntensityMethod::PerLightActor)
194 Вызывает InitializeIntensityProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, Intensity), GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, IntensityUnits))
195 Вызывает InitializeIntensityProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, PointLightIntensity), GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, PointLightIntensityUnits))
196 Вызывает InitializeIntensityProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, RectLightIntensity), GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, RectLightIntensityUnits))
197 Вызывает InitializeIntensityProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, SpotLightIntensity), GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, SpotLightIntensityUnits))
```

<a id="sym-512705"></a>

## FMovieGraphLightModifierCustomization::CustomizeDetails::__anonbaa85b4d0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 44 · function

```
FMovieGraphLightModifierCustomization::CustomizeDetails::__anonbaa85b4d0102(const FName CollectionName)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [this]
45 Вызывает CollectionsList->Refresh()
```

<a id="sym-512706"></a>

## FMovieGraphLightModifierCustomization::CustomizeDetails::__anonbaa85b4d0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 84 · function

```
FMovieGraphLightModifierCustomization::CustomizeDetails::__anonbaa85b4d0202()
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [this, ModifierNode]
85 Возвращает GetCustomMenuContents(ModifierNode)
```

<a id="sym-512707"></a>

## FMovieGraphLightModifierCustomization::CustomizeDetails::__anonbaa85b4d0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 150 · function

```
FMovieGraphLightModifierCustomization::CustomizeDetails::__anonbaa85b4d0302()
```

Лямбда AST · строки 150–155

```
149 Захват лямбды — [this]
151 Если (const TSharedPtr<IDetailLayoutBuilder> DetailBuilderPin = DetailBuilder.Pin())
153   Вызывает DetailBuilderPin->ForceRefreshDetails()
```

<a id="sym-512708"></a>

## FMovieGraphLightModifierCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 200 · function

```
void FMovieGraphLightModifierCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

AST · строки 200–204

```
202 Записывает в DetailBuilder значение InDetailBuilder
203 Вызывает CustomizeDetails(*InDetailBuilder)
```

<a id="sym-512709"></a>

## FMovieGraphLightModifierCustomization::FCustomLightingPropertyInfo::FCustomLightingPropertyInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 206 · function

```
FMovieGraphLightModifierCustomization::FCustomLightingPropertyInfo::FCustomLightingPropertyInfo(UClass * LightActorClass,UClass * LightComponentClass,FProperty * LightProperty,const FString & LightPropertyCategory)
```

Границы Ctags · строки 206–214

```
212 Пустое тело функции.
```

<a id="sym-512710"></a>

## FMovieGraphLightModifierCustomization::GetSelectedModifierNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 216 · function

```
TWeakInterfacePtr<IMovieGraphModifierNodeInterface> FMovieGraphLightModifierCustomization::GetSelectedModifierNode() const
```

AST · строки 216–233

```
218 Если (const TSharedPtr<IDetailLayoutBuilder> DetailBuilderPin = DetailBuilder.Pin())
220   Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
221   Вызывает DetailBuilderPin->GetObjectsBeingCustomized(CustomizedObjects)
223   Перебор — for (const TWeakObjectPtr<UObject>& CustomizedObject : CustomizedObjects)
225     Если (CustomizedObject.IsValid() && CustomizedObject->Implements<UMovieGraphModifierNodeInterface>())
227       Возвращает TWeakInterfacePtr<IMovieGraphModifierNodeInterface>(CustomizedObject.Get())
232 Возвращает nullptr
```

<a id="sym-512711"></a>

## FMovieGraphLightModifierCustomization::InitializeIntensityProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 235 · function

```
void FMovieGraphLightModifierCustomization::InitializeIntensityProperty(const FName & InIntensityPropertyName,const FName & InIntensityUnitsPropertyName)
```

AST · строки 235–281

```
237 Если (const TSharedPtr<IDetailLayoutBuilder> DetailBuilderPin = DetailBuilder.Pin())
239   Объявляет — const TSharedRef<IPropertyHandle> IntensityHandle = DetailBuilderPin->GetProperty(InIntensityPropertyName, UMovieGraphLightModifierNode::StaticClass());
240   Объявляет — const TSharedRef<IPropertyHandle> IntensityUnitsHandle = DetailBuilderPin->GetProperty(InIntensityUnitsPropertyName, UMovieGraphLightModifierNode::StaticClass());
242   Объявляет — uint8 IntensityUnits = (uint8)ELightUnits::Candelas;
243   Вызывает IntensityUnitsHandle->GetValue(IntensityUnits)
244   Объявляет — const ELightUnits IntensityUnitsEnum = static_cast<ELightUnits>(IntensityUnits);
246   Если (IntensityUnitsEnum == ELightUnits::EV)
248     Вызывает IntensityHandle->SetInstanceMetaData("UIMin",TEXT("-32.0"))
249     Вызывает IntensityHandle->SetInstanceMetaData("UIMax",TEXT("32.0"))
251   Иначе
253     Объявляет — const float ConversionFactor = ULocalLightComponent::GetUnitsConversionFactor((ELightUnits)0, IntensityUnitsEnum);
255     Вызывает IntensityHandle->SetInstanceMetaData("UIMin",TEXT("0.0"))
256     Вызывает IntensityHandle->SetInstanceMetaData("UIMax", *FString::SanitizeFloat(100000.0f * ConversionFactor))
257     Вызывает IntensityHandle->SetInstanceMetaData("SliderExponent", TEXT("2.0"))
260   Если (IntensityUnitsEnum == ELightUnits::Lumens)
262     Вызывает IntensityHandle->SetInstanceMetaData("Units", TEXT("lm"))
264   Иначе
264     Если (IntensityUnitsEnum == ELightUnits::Candelas)
266       Вызывает IntensityHandle->SetInstanceMetaData("Units", TEXT("cd"))
268     Иначе
268       Если (IntensityUnitsEnum == ELightUnits::EV)
270         Вызывает IntensityHandle->SetInstanceMetaData("Units", TEXT("ev"))
272       Иначе
272         Если (IntensityUnitsEnum == ELightUnits::Nits)
274           Вызывает IntensityHandle->SetInstanceMetaData("Units", TEXT("nt"))
276         Иначе
278           Вызывает IntensityHandle->SetInstanceMetaData("Units", TEXT(""))
```

<a id="sym-512712"></a>

## FMovieGraphLightModifierCustomization::ShowPropertyConditionally

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 283 · function

```
void FMovieGraphLightModifierCustomization::ShowPropertyConditionally(FName IntensityPropertyName,EMovieGraphLightModifierIntensityMethod ShowWithMethod)
```

AST · строки 283–313

```
285 Объявляет — const TSharedPtr<IDetailLayoutBuilder> DetailBuilderPin = DetailBuilder.Pin();
286 Если (!DetailBuilderPin.IsValid())
288   Завершает вызов без значения
291 Объявляет — const TSharedRef<IPropertyHandle> IntensityHandle = DetailBuilderPin->GetProperty(IntensityPropertyName);
292 Объявляет — const TSharedRef<IPropertyHandle> IntensityMethodHandle = DetailBuilderPin->GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphLightModifierNode, IntensityMethod));
294 Если (!IntensityHandle->IsValidHandle() || !IntensityMethodHandle->IsValidHandle())
296   Завершает вызов без значения
299 Если (IDetailPropertyRow* IntensityPropertyRow = DetailBuilderPin->EditDefaultProperty(IntensityHandle))
301   Вызывает IntensityPropertyRow->Visibility(MakeAttributeLambda([IntensityMethodHandle, ShowWithMethod]() { uint8 IntensityMethod = 0; IntensityMethodHandle->GetValue(IntensityMethod); const EVisibility IsVisible = (static_cast<EMovieGraphLightModifierIntensityMethod>(IntensityMethod) == ShowWithMethod) ? EVisibility::Visible : EVisibility::Collapsed; return IsVisible; }))
```

<a id="sym-512713"></a>

## FMovieGraphLightModifierCustomization::ShowPropertyConditionally::__anonbaa85b4d0402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 302 · function

```
FMovieGraphLightModifierCustomization::ShowPropertyConditionally::__anonbaa85b4d0402()
```

Лямбда AST · строки 302–311

```
301 Захват лямбды — [IntensityMethodHandle, ShowWithMethod]
303 Объявляет — uint8 IntensityMethod = 0;
304 Вызывает IntensityMethodHandle->GetValue(IntensityMethod)
306 Объявляет — const EVisibility IsVisible = (static_cast<EMovieGraphLightModifierIntensityMethod>(IntensityMethod) == ShowWithMethod) ? EVisibility::Visible : EVisibility::Collapsed;
310 Возвращает IsVisible
```

<a id="sym-512714"></a>

## FMovieGraphLightModifierCustomization::OnIntensityUnitsValuePreChange

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 315 · function

```
void FMovieGraphLightModifierCustomization::OnIntensityUnitsValuePreChange(FName IntensityUnitsPropertyName)
```

AST · строки 315–325

```
317 Если (const TSharedPtr<IDetailLayoutBuilder> DetailBuilderPin = DetailBuilder.Pin())
319   Объявляет — const TSharedRef<IPropertyHandle> TargetIntensityUnitsHandle = DetailBuilderPin->GetProperty(IntensityUnitsPropertyName, UMovieGraphLightModifierNode::StaticClass());
321   Объявляет — uint8 IntensityUnits = 0;
322   Вызывает TargetIntensityUnitsHandle->GetValue(IntensityUnits)
323   Записывает в PreviousIntensityUnits значение static_cast<ELightUnits>(IntensityUnits)
```

<a id="sym-512715"></a>

## FMovieGraphLightModifierCustomization::OnIntensityUnitsValueChange

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 327 · function

```
void FMovieGraphLightModifierCustomization::OnIntensityUnitsValueChange(const FName IntensityPropertyName,const FName IntensityUnitsPropertyName) const
```

AST · строки 327–350

```
329 Если (const TSharedPtr<IDetailLayoutBuilder> DetailBuilderPin = DetailBuilder.Pin())
331   Объявляет — const TSharedRef<IPropertyHandle> IntensityProperty = DetailBuilderPin->GetProperty(IntensityPropertyName, UMovieGraphLightModifierNode::StaticClass());
332   Объявляет — const TSharedRef<IPropertyHandle> IntensityUnitsProperty = DetailBuilderPin->GetProperty(IntensityUnitsPropertyName, UMovieGraphLightModifierNode::StaticClass());
335   Объявляет — uint8 IntensityUnits = (uint8)ELightUnits::Candelas;
336   Вызывает IntensityUnitsProperty->GetValue(IntensityUnits)
337   Объявляет — const ELightUnits IntensityUnitsEnum = static_cast<ELightUnits>(IntensityUnits);
340   Объявляет — const float ConversionFactor = ULocalLightComponent::GetUnitsConversionFactor(PreviousIntensityUnits, IntensityUnitsEnum);
343   Объявляет — float CurrentIntensity = 0.f;
344   Вызывает IntensityProperty->GetValue(CurrentIntensity)
345   Вызывает IntensityProperty->SetValue(CurrentIntensity * ConversionFactor)
348   Вызывает DetailBuilderPin->ForceRefreshDetails()
```

<a id="sym-512716"></a>

## FMovieGraphLightModifierCustomization::GetCustomLightingProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 352 · function

```
TArray<FMovieGraphLightModifierCustomization::FCustomLightingPropertyInfo> FMovieGraphLightModifierCustomization::GetCustomLightingProperties() const
```

AST · строки 352–434

```
355 Объявляет — static const TArray<FString> AllowedLightingCategories = { TEXT("Light"), TEXT("Performance"), TEXT("LightFunction"), TEXT("LightProfiles"), TEXT("DistanceFieldShadows"), TEXT("RayTracing") };
360 Объявляет — static const TArray<FName> ExcludedClassProperties = { TEXT("LightColor"), TEXT("bAffectsWorld"), TEXT("CastShadows"), TEXT("IndirectLightingIntensity"), TEXT("VolumetricScatteringIntensity"), TEXT("LightingChannels"), TEXT("SamplesPerPixel"), TEXT("Intensity"), TEXT("IntensityUnits") };
365 Объявляет — TArray<FCustomLightingPropertyInfo> CustomLightingProperties;
368 Объявляет — TArray<UClass*> LightClasses;
369 Объявляет — constexpr bool bRecursive = false;
370 Вызывает GetDerivedClasses(ALight::StaticClass(), LightClasses, bRecursive)
371 Вызывает LightClasses.Add(ASkyLight::StaticClass())
374 Перебор — for (UClass* LightClass : LightClasses)
378   Объявляет — const FObjectPropertyBase* LightComponentProperty = nullptr;
379   Цикл — for (TFieldIterator<FProperty> PropertyIt(LightClass, EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated); PropertyIt; ++PropertyIt)
381     Объявляет — const FProperty* LightProperty = *PropertyIt;
383     Объявляет — const FObjectPropertyBase* ObjectPropertyBase = CastField<FObjectPropertyBase>(LightProperty);
384     Если (!ObjectPropertyBase)
386       Переходит к следующей итерации — continue;
389     Если (!ObjectPropertyBase->PropertyClass->IsChildOf(ULightComponentBase::StaticClass()))
391       Переходит к следующей итерации — continue;
394     Записывает в LightComponentProperty значение ObjectPropertyBase
395     Выходит из ближайшего цикла или switch — break;
398   Если (!LightComponentProperty)
400     Переходит к следующей итерации — continue;
404   Цикл — for (TFieldIterator<FProperty> ComponentPropertyIt(LightComponentProperty->PropertyClass, EFieldIteratorFlags::IncludeSuper, EFieldIteratorFlags::ExcludeDeprecated); ComponentPropertyIt; ++ComponentPropertyIt)
406     Объявляет — FProperty* ComponentProperty = *ComponentPropertyIt;
407     Объявляет — const FName PropertyName = ComponentProperty->GetFName();
410     Если (ExcludedClassProperties.Contains(PropertyName))
412       Переходит к следующей итерации — continue;
416     Объявляет — const FString& Category = ComponentProperty->GetMetaData(TEXT("Category"));
417     Если (!AllowedLightingCategories.Contains(Category))
419       Переходит к следующей итерации — continue;
423     Если (!ComponentProperty->HasAnyPropertyFlags(CPF_Edit))
425       Переходит к следующей итерации — continue;
428     Вызывает CustomLightingProperties.Add( FCustomLightingPropertyInfo(LightClass, LightComponentProperty->PropertyClass, ComponentProperty, Category))
433 Возвращает CustomLightingProperties
```

<a id="sym-512717"></a>

## FMovieGraphLightModifierCustomization::GetCustomMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 436 · function

```
TSharedRef<SWidget> FMovieGraphLightModifierCustomization::GetCustomMenuContents(const TWeakInterfacePtr<IMovieGraphModifierNodeInterface> InWeakModifierNode) const
```

AST · строки 436–544

```
438 Объявляет — UMovieGraphLightModifierNode* LightModifier = Cast<UMovieGraphLightModifierNode>(InWeakModifierNode.Get());
439 Если (!IsValid(LightModifier))
441   Возвращает SNullWidget::NullWidget
444 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = false;
445 Объявляет — FMenuBuilder CustomMenu(bShouldCloseWindowAfterMenuSelection, nullptr);
447 Объявляет — const TSharedRef<SWidget> CustomMenuHelpTextWidget = SNew(STextBlock) .Margin(FMargin(10, 5, 10, 5)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Text(LOCTEXT("CustomMenuHelpText", "Add an additional light component property to this modifier."));
453 Объявляет — constexpr bool bNoIndent = true;
454 Вызывает CustomMenu.AddWidget(CustomMenuHelpTextWidget, FText::GetEmpty(), bNoIndent)
456 Объявляет — TArray<FCustomLightingPropertyInfo> PropertiesToDisplay = GetCustomLightingProperties();
459 Объявляет — TMap<UClass*, TArray<FCustomLightingPropertyInfo>> PropertiesByLightClass;
460 Перебор — for (const FCustomLightingPropertyInfo& LightPropertyInfo : PropertiesToDisplay)
462   Вызывает PropertiesByLightClass.FindOrAdd(LightPropertyInfo.LightActorClass).Add(LightPropertyInfo)
465 Вызывает CustomMenu.BeginSection(NAME_None, LOCTEXT("LightActorTypesSectionHeader", "Light Component Types"))
467 Перебор — for (const TPair<UClass*, TArray<FCustomLightingPropertyInfo>>& LightClassPropertiesPair : PropertiesByLightClass)
469   Объявляет — const UClass* LightClass = LightClassPropertiesPair.Key;
470   Объявляет — const TArray<FCustomLightingPropertyInfo>& LightClassProperties = LightClassPropertiesPair.Value;
472   Вызывает CustomMenu.AddSubMenu( LightClass->GetDisplayNameText(), TAttribute<FText>(), FNewMenuDelegate::CreateLambda([InWeakModifierNode, LightClassProperties](FMenuBuilder& MenuBuilder) { // Group properties by category TMap<FString, TArray<FCustomLightingPropertyInfo>> LightPropertiesByCategory; for (const FCustomLightingPropertyInfo& LightProperty : LightClassProperties) { LightPropertiesByCategory.FindOrAdd(LightProperty.LightPropertyCategory).Add(LightProperty); } // Add properties for each property category for (const TPair<FString, TArray<FCustomLightingPropertyInfo>>& LightPropertyPair : LightPropertiesByCategory) { const FString& LightCategory = LightPropertyPair.Key; const TArray<FCustomLightingPropertyInfo>& CategoryProperties = LightPropertyPair.Value; MenuBuilder.BeginSection(NAME_None, FText::FromString(FName::NameToDisplayString(LightCategory, false))); for (const FCustomLightingPropertyInfo& PropertyInfo : CategoryProperties) { MenuBuilder.AddMenuEntry( PropertyInfo.LightProperty->GetDisplayNameText(), TAttribute<FText>(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([InWeakModifierNode, PropertyInfo]() { if (UMovieGraphLightModifierNode* LightModifierMode = Cast<UMovieGraphLightModifierNode>(InWeakModifierNode.Get())) { if (LightModifierMode->HasCustomLightProperty(PropertyInfo.LightComponentClass, PropertyInfo.LightProperty)) { const FScopedTransaction Transaction(LOCTEXT("RemoveCustomLightingProperty", "Remove Custom Lighting Property")); LightModifierMode->RemoveCustomLightProperty(PropertyInfo.LightComponentClass, PropertyInfo.LightProperty); } else { const FScopedTransaction Transaction(LOCTEXT("AddCustomLightingProperty", "Add Custom Lighting Property")); LightModifierMode->AddCustomLightProperty(PropertyInfo.LightComponentClass, PropertyInfo.LightProperty); } } }), FCanExecuteAction::CreateLambda([]() { return true; }), FIsActionChecked::CreateLambda([InWeakModifierNode, PropertyInfo]() { if (const UMovieGraphLightModifierNode* LightModifierMode = Cast<UMovieGraphLightModifierNode>(InWeakModifierNode.Get())) { return LightModifierMode->HasCustomLightProperty(PropertyInfo.LightComponentClass, PropertyInfo.LightProperty); } return false; }) ), NAME_None, EUserInterfaceActionType::ToggleButton); } MenuBuilder.EndSection(); } }), false, FSlateIconFinder::FindIconForClass(LightClass), bShouldCloseWindowAfterMenuSelection)
541 Вызывает CustomMenu.EndSection()
543 Возвращает CustomMenu.MakeWidget()
```

<a id="sym-512718"></a>

## FMovieGraphLightModifierCustomization::GetCustomMenuContents::__anonbaa85b4d0502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 476 · function

```
FMovieGraphLightModifierCustomization::GetCustomMenuContents::__anonbaa85b4d0502(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 476–535

```
475 Захват лямбды — [InWeakModifierNode, LightClassProperties]
478 Объявляет — TMap<FString, TArray<FCustomLightingPropertyInfo>> LightPropertiesByCategory;
479 Перебор — for (const FCustomLightingPropertyInfo& LightProperty : LightClassProperties)
481   Вызывает LightPropertiesByCategory.FindOrAdd(LightProperty.LightPropertyCategory).Add(LightProperty)
485 Перебор — for (const TPair<FString, TArray<FCustomLightingPropertyInfo>>& LightPropertyPair : LightPropertiesByCategory)
487   Объявляет — const FString& LightCategory = LightPropertyPair.Key;
488   Объявляет — const TArray<FCustomLightingPropertyInfo>& CategoryProperties = LightPropertyPair.Value;
490   Вызывает MenuBuilder.BeginSection(NAME_None, FText::FromString(FName::NameToDisplayString(LightCategory, false)))
492   Перебор — for (const FCustomLightingPropertyInfo& PropertyInfo : CategoryProperties)
494     Вызывает MenuBuilder.AddMenuEntry( PropertyInfo.LightProperty->GetDisplayNameText(), TAttribute<FText>(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([InWeakModifierNode, PropertyInfo]() { if (UMovieGraphLightModifierNode* LightModifierMode = Cast<UMovieGraphLightModifierNode>(InWeakModifierNode.Get())) { if (LightModifierMode->HasCustomLightProperty(PropertyInfo.LightComponentClass, PropertyInfo.LightProperty)) { const FScopedTransaction Transaction(LOCTEXT("RemoveCustomLightingProperty", "Remove Custom Lighting Property")); LightModifierMode->RemoveCustomLightProperty(PropertyInfo.LightComponentClass, PropertyInfo.LightProperty); } else { const FScopedTransaction Transaction(LOCTEXT("AddCustomLightingProperty", "Add Custom Lighting Property")); LightModifierMode->AddCustomLightProperty(PropertyInfo.LightComponentClass, PropertyInfo.LightProperty); } } }), FCanExecuteAction::CreateLambda([]() { return true; }), FIsActionChecked::CreateLambda([InWeakModifierNode, PropertyInfo]() { if (const UMovieGraphLightModifierNode* LightModifierMode = Cast<UMovieGraphLightModifierNode>(InWeakModifierNode.Get())) { return LightModifierMode->HasCustomLightProperty(PropertyInfo.LightComponentClass, PropertyInfo.LightProperty); } return false; }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
533   Вызывает MenuBuilder.EndSection()
```

<a id="sym-512719"></a>

## FMovieGraphLightModifierCustomization::GetCustomMenuContents::__anonbaa85b4d0502::__anonbaa85b4d0602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 500 · function

```
FMovieGraphLightModifierCustomization::GetCustomMenuContents::__anonbaa85b4d0502::__anonbaa85b4d0602()
```

Лямбда AST · строки 500–514

```
499 Захват лямбды — [InWeakModifierNode, PropertyInfo]
501 Если (UMovieGraphLightModifierNode* LightModifierMode = Cast<UMovieGraphLightModifierNode>(InWeakModifierNode.Get()))
503   Если (LightModifierMode->HasCustomLightProperty(PropertyInfo.LightComponentClass, PropertyInfo.LightProperty))
505     Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveCustomLightingProperty", "Remove Custom Lighting Property"));
506     Вызывает LightModifierMode->RemoveCustomLightProperty(PropertyInfo.LightComponentClass, PropertyInfo.LightProperty)
508   Иначе
510     Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddCustomLightingProperty", "Add Custom Lighting Property"));
511     Вызывает LightModifierMode->AddCustomLightProperty(PropertyInfo.LightComponentClass, PropertyInfo.LightProperty)
```

<a id="sym-512720"></a>

## FMovieGraphLightModifierCustomization::GetCustomMenuContents::__anonbaa85b4d0502::__anonbaa85b4d0702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 516 · function

```
FMovieGraphLightModifierCustomization::GetCustomMenuContents::__anonbaa85b4d0502::__anonbaa85b4d0702()
```

Лямбда AST · строки 516–518

```
515 Захват лямбды — []
517 Возвращает true
```

<a id="sym-512721"></a>

## FMovieGraphLightModifierCustomization::GetCustomMenuContents::__anonbaa85b4d0502::__anonbaa85b4d0802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.cpp, строка 520 · function

```
FMovieGraphLightModifierCustomization::GetCustomMenuContents::__anonbaa85b4d0502::__anonbaa85b4d0802()
```

Лямбда AST · строки 520–527

```
519 Захват лямбды — [InWeakModifierNode, PropertyInfo]
521 Если (const UMovieGraphLightModifierNode* LightModifierMode = Cast<UMovieGraphLightModifierNode>(InWeakModifierNode.Get()))
523   Возвращает LightModifierMode->HasCustomLightProperty(PropertyInfo.LightComponentClass, PropertyInfo.LightProperty)
526 Возвращает false
```

<a id="sym-512722"></a>

## FMovieGraphLightModifierCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.h, строка 17 · prototype

```
TSharedRef<IDetailCustomization> FMovieGraphLightModifierCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0513.md#sym-512703)

<a id="sym-512723"></a>

## FMovieGraphLightModifierCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.h, строка 21 · prototype

```
void FMovieGraphLightModifierCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0513.md#sym-512704)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-512724"></a>

## FMovieGraphLightModifierCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.h, строка 22 · prototype

```
void FMovieGraphLightModifierCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0513.md#sym-512708)

<a id="sym-512725"></a>

## FMovieGraphLightModifierCustomization::FCustomLightingPropertyInfo::FCustomLightingPropertyInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.h, строка 29 · prototype

```
FMovieGraphLightModifierCustomization::FCustomLightingPropertyInfo::FCustomLightingPropertyInfo()
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-512726"></a>

## FMovieGraphLightModifierCustomization::FCustomLightingPropertyInfo::FCustomLightingPropertyInfo

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.h, строка 30 · prototype

```
FMovieGraphLightModifierCustomization::FCustomLightingPropertyInfo::FCustomLightingPropertyInfo(UClass * LightActorClass,UClass * LightComponentClass,FProperty * LightProperty,const FString & LightPropertyCategory)
```

[Разбор связанной реализации](symbols-0513.md#sym-512709)

<a id="sym-512727"></a>

## FMovieGraphLightModifierCustomization::GetSelectedModifierNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.h, строка 39 · prototype

```
TWeakInterfacePtr<IMovieGraphModifierNodeInterface> FMovieGraphLightModifierCustomization::GetSelectedModifierNode() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512710)

Комментарий исходника

```
Gets the selected modifier node that this customization is displaying.
```

<a id="sym-512728"></a>

## FMovieGraphLightModifierCustomization::GetCustomMenuContents

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.h, строка 42 · prototype

```
TSharedRef<SWidget> FMovieGraphLightModifierCustomization::GetCustomMenuContents(const TWeakInterfacePtr<IMovieGraphModifierNodeInterface> InWeakModifierNode) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512717)

Комментарий исходника

```
Gets the contents of the "Custom" menu.
```

<a id="sym-512729"></a>

## FMovieGraphLightModifierCustomization::InitializeIntensityProperty

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.h, строка 48 · prototype

```
void FMovieGraphLightModifierCustomization::InitializeIntensityProperty(const FName & InIntensityPropertyName,const FName & InIntensityUnitsPropertyName)
```

[Разбор связанной реализации](symbols-0513.md#sym-512711)

Комментарий исходника

```
Initializes the Intensity-related property to display correctly with its associated Intensity Units property. This mostly initializes the
metadata on the Intensity-related property, but may initialize other aspects of the property as well.
```

<a id="sym-512730"></a>

## FMovieGraphLightModifierCustomization::ShowPropertyConditionally

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.h, строка 54 · prototype

```
void FMovieGraphLightModifierCustomization::ShowPropertyConditionally(FName IntensityPropertyName,EMovieGraphLightModifierIntensityMethod ShowWithMethod)
```

[Разбор связанной реализации](symbols-0513.md#sym-512712)

Комментарий исходника

```
Adds a Visibility lambda to the given property, which will conditionally show the property only if the node's Intensity Method
matches the value provided in ShowWithMethod (eg, only show the property when the Intensity Method is set to PointRectSpot).
```

<a id="sym-512731"></a>

## FMovieGraphLightModifierCustomization::OnIntensityUnitsValuePreChange

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.h, строка 57 · prototype

```
void FMovieGraphLightModifierCustomization::OnIntensityUnitsValuePreChange(FName IntensityUnitsPropertyName)
```

[Разбор связанной реализации](symbols-0513.md#sym-512714)

Комментарий исходника

```
Handles value pre-change logic for the Intensity Units property.
```

<a id="sym-512732"></a>

## FMovieGraphLightModifierCustomization::OnIntensityUnitsValueChange

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.h, строка 60 · prototype

```
void FMovieGraphLightModifierCustomization::OnIntensityUnitsValueChange(FName IntensityPropertyName,FName IntensityUnitsPropertyName) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512715)

Комментарий исходника

```
Handles value-change logic for the Intensity Units property.
```

<a id="sym-512733"></a>

## FMovieGraphLightModifierCustomization::GetCustomLightingProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphLightModifierCustomization.h, строка 65 · prototype

```
TArray<FCustomLightingPropertyInfo> FMovieGraphLightModifierCustomization::GetCustomLightingProperties() const
```

Комментарий исходника

```
Gets all of the properties that should be displayed in the "Custom" properties menu.
```

<a id="sym-512734"></a>

## FMovieGraphMaterialParameterCollectionModifierNodeCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMaterialParameterCollectionModifierNodeCustomization.h, строка 19 · function

```
TSharedRef<IDetailCustomization> FMovieGraphMaterialParameterCollectionModifierNodeCustomization::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FMovieGraphMaterialParameterCollectionModifierNodeCustomization>()
```

<a id="sym-512735"></a>

## FMovieGraphMaterialParameterCollectionModifierNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMaterialParameterCollectionModifierNodeCustomization.h, строка 26 · function

```
void FMovieGraphMaterialParameterCollectionModifierNodeCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

Передаёт управление CustomizeDetails с аргументами *DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-512736"></a>

## FMovieGraphMaterialParameterCollectionModifierNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMaterialParameterCollectionModifierNodeCustomization.h, строка 31 · function

```
void FMovieGraphMaterialParameterCollectionModifierNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 31–97

```
33 Объявляет — static const FName ScalarParamsGroupName = FName(TEXT("ScalarParams"));
34 Объявляет — static const FName VectorParamsGroupName = FName(TEXT("VectorParams"));
36 Объявляет — static const FText ScalarParamsGroupText = LOCTEXT("MPCNode_ScalarParameters", "Scalar Parameters");
37 Объявляет — static const FText VectorParamsGroupText = LOCTEXT("MPCNode_VectorParameters", "Vector Parameters");
39 Перебор — for (const TWeakObjectPtr<UMovieGraphMaterialParameterCollectionModifierNode>& MPCNode : DetailBuilder.GetObjectsOfTypeBeingCustomized<UMovieGraphMaterialParameterCollectionModifierNode>())
43   Объявляет — const TSharedRef<IPropertyHandle> MpcAssetHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphMaterialParameterCollectionModifierNode, MaterialParameterCollection));
44   Вызывает MpcAssetHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([&DetailBuilder]() { DetailBuilder.ForceRefreshDetails(); }))
51   Вызывает DetailBuilder.HideCategory("Properties")
53   Объявляет — const TSharedRef<IPropertyHandle> DynamicPropertiesHandle = DetailBuilder.GetProperty(TEXT("DynamicProperties"), UMovieGraphNode::StaticClass());
54   Если (!DynamicPropertiesHandle->IsValidHandle())
56     Переходит к следующей итерации — continue;
60   Объявляет — TArray<TSharedPtr<IPropertyHandle>> PropertyBagChildHandles = DynamicPropertiesHandle->AddChildStructure(MakeShared<FInstancePropertyBagStructureDataProvider>(*MPCNode->GetMutableDynamicProperties_Unsafe()));
64   Объявляет — TMap<FString, TMap<FName, IDetailGroup*>> CategoryToGroupMap;
67   Перебор — for (const TSharedPtr<IPropertyHandle>& ChildHandle : PropertyBagChildHandles)
69     Объявляет — const FString CategoryName = ChildHandle->GetMetaData(FName(TEXT("Category")));
72     Если (CategoryName.IsEmpty())
74       Переходит к следующей итерации — continue;
78     Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(FName(CategoryName));
80     Объявляет — const bool bIsScalar = (ChildHandle->GetPropertyClass() == FFloatProperty::StaticClass());
81     Объявляет — const FText& GroupText = bIsScalar ? ScalarParamsGroupText : VectorParamsGroupText;
82     Объявляет — const FName& GroupName = bIsScalar ? ScalarParamsGroupName : VectorParamsGroupName;
85     Объявляет — IDetailGroup*& ParamGroup = CategoryToGroupMap.FindOrAdd(CategoryName).FindOrAdd(GroupName);
86     Если (!ParamGroup)
88       Объявляет — constexpr bool bForAdvanced = false;
89       Объявляет — constexpr bool bStartExpanded = true;
90       Записывает в ParamGroup значение &CategoryBuilder.AddGroup(GroupName, GroupText, bForAdvanced, bStartExpanded)
94     Вызывает ParamGroup->AddPropertyRow(ChildHandle.ToSharedRef())
```

<a id="sym-512737"></a>

## FMovieGraphMaterialParameterCollectionModifierNodeCustomization::CustomizeDetails::__anon1f10287c0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMaterialParameterCollectionModifierNodeCustomization.h, строка 45 · function

```
FMovieGraphMaterialParameterCollectionModifierNodeCustomization::CustomizeDetails::__anon1f10287c0102()
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [&DetailBuilder]
46 Вызывает DetailBuilder.ForceRefreshDetails()
```

<a id="sym-512738"></a>

## FMovieGraphMemberCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMemberCustomization.h, строка 25 · function

```
TSharedRef<IDetailCustomization> FMovieGraphMemberCustomization::MakeInstance()
```

AST · строки 25–28

```
27 Возвращает MakeShared<FMovieGraphMemberCustomization>()
```

<a id="sym-512739"></a>

## FMovieGraphMemberCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMemberCustomization.h, строка 32 · function

```
void FMovieGraphMemberCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

Передаёт управление CustomizeDetails с аргументами *DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-512740"></a>

## FMovieGraphMemberCustomization::OnNameChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMemberCustomization.h, строка 37 · function

```
void FMovieGraphMemberCustomization::OnNameChanged(const FText & InText,UMovieGraphMember * MovieGraphMember) const
```

AST · строки 37–46

```
39 Вызывает NameEditableTextBox->SetError(FText::GetEmpty())
41 Объявляет — FText Error;
42 Если (!MovieGraphMember->CanRename(InText, Error))
44   Вызывает NameEditableTextBox->SetError(Error)
```

<a id="sym-512741"></a>

## FMovieGraphMemberCustomization::OnNameCommitted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMemberCustomization.h, строка 48 · function

```
void FMovieGraphMemberCustomization::OnNameCommitted(const FText & InText,ETextCommit::Type Arg,UMovieGraphMember * MovieGraphMember) const
```

AST · строки 48–56

```
50 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetMemberName_Transaction", "Set Graph Member Name"));
52 Если (MovieGraphMember->SetMemberName(InText.ToString()))
54   Вызывает NameEditableTextBox->SetError(FText::GetEmpty())
```

<a id="sym-512742"></a>

## FMovieGraphMemberCustomization::IsPinTypeAllowed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMemberCustomization.h, строка 58 · function

```
bool FMovieGraphMemberCustomization::IsPinTypeAllowed(const FEdGraphPinType & InPinType) const
```

AST · строки 58–67

```
61 Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Interface)
63   Возвращает false
66 Возвращает true
```

<a id="sym-512743"></a>

## FMovieGraphMemberCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMemberCustomization.h, строка 69 · function

```
void FMovieGraphMemberCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 69–286

```
71 Объявляет — static const FText NameLabel = LOCTEXT("MemberPropertyLabel_Name", "Name");
72 Объявляет — static const FText CategoryLabel = LOCTEXT("MemberPropertyLabel_Category", "Category");
73 Объявляет — static const FText TypeLabel = LOCTEXT("MemberPropertyLabel_Type", "Type");
75 Объявляет — TSharedRef<IPropertyUtilities> PropUtils = DetailBuilder.GetPropertyUtilities();
77 Объявляет — auto GetFilteredVariableTypeTree = [this](TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>>& TypeTree, ETypeTreeFilter TypeTreeFilter) { // Most types from the schema are allowed check(GetDefault<UEdGraphSchema_K2>()); GetDefault<UPropertyBagSchema>()->GetVariableTypeTree(TypeTree, TypeTreeFilter); // Filter out disallowed types for (int32 Index = 0; Index < TypeTree.Num(); ) { TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>& PinType = TypeTree[Index]; if (!PinType.IsValid()) { return; } constexpr bool bForceLoadedSubCategoryObject = false; if (!IsPinTypeAllowed(PinType->GetPinType(bForceLoadedSubCategoryObject))) { TypeTree.RemoveAt(Index); continue; } for (int32 ChildIndex = 0; ChildIndex < PinType->Children.Num(); ) { TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> Child = PinType->Children[ChildIndex]; if (Child.IsValid()) { if (!IsPinTypeAllowed(Child->GetPinType(bForceLoadedSubCategoryObject))) { PinType->Children.RemoveAt(ChildIndex); continue; } } ++ChildIndex; } ++Index; } };
117 Объявляет — auto PinInfoChanged = [PropUtils](const FEdGraphPinType& PinType, const TWeakObjectPtr<UMovieGraphMember>& GraphMember) { // The SPinTypeSelector popup might outlive this details view, so the member could be invalid if (GraphMember.IsValid()) { GraphMember->SetValueType(UMoviePipelineEdGraphNodeBase::GetValueTypeFromPinType(PinType), PinType.PinSubCategoryObject.Get()); // Need the ForceRefresh to make sure the details panel refreshes immediately after the data type change. // Can result in a crash without it. PropUtils->ForceRefresh(); } };
130 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
131 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
133 Перебор — for (const TWeakObjectPtr<UObject>& CustomizedObject : ObjectsBeingCustomized)
138   Объявляет — const UMovieGraphInterfaceBase* InterfaceBase = Cast<UMovieGraphInterfaceBase>(CustomizedObject);
139   Объявляет — TWeakObjectPtr WeakInterfaceBase(InterfaceBase);
141   Объявляет — UMovieGraphMember* MemberObject = Cast<UMovieGraphMember>(CustomizedObject);
142   Если (!MemberObject)
144     Переходит к следующей итерации — continue;
147   Объявляет — const bool bIsEditable = MemberObject->IsEditable();
150   Объявляет — IDetailCategoryBuilder& GeneralCategory = DetailBuilder.EditCategory("General");
151   Операция — GeneralCategory.AddCustomRow(FText::GetEmpty()) .FilterString(NameLabel) .IsEnabled(bIsEditable) .NameContent() [ SNew(STextBlock) .Text(NameLabel) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() [ SAssignNew(NameEditableTextBox, SEditableTextBox) .Text_Lambda([MemberObject]() { return FText::FromString(MemberObject->GetMemberName()); }) .OnTextChanged(this, &FMovieGraphMemberCustomization::OnNameChanged, MemberObject) .OnTextCommitted(this, &FMovieGraphMemberCustomization::OnNameCommitted, MemberObject) .SelectAllTextWhenFocused(true) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
172   Если (UMovieGraphVariable* VariableMember = Cast<UMovieGraphVariable>(MemberObject))
174     Операция — GeneralCategory.AddCustomRow(FText::GetEmpty()) .FilterString(CategoryLabel) .IsEnabled(bIsEditable) .NameContent() [ SNew(STextBlock) .Text(CategoryLabel) .ToolTipText(LOCTEXT("MemberPropertyTooltip_Category", "The category assigned to the variable. Use a '|' to separate category names to create a category hierarchy (eg, Settings|Resolution).")) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() [ SNew(SEditableTextBox) .Text_Lambda([VariableMember]() { return FText::FromString(VariableMember->GetCategory()); }) .OnTextCommitted_Lambda([VariableMember](const FText& InNewCategory, ETextCommit::Type TextCommitType) { const FScopedTransaction Transaction(LOCTEXT("SetVariableCategory", "Set Variable Category")); VariableMember->SetCategory(InNewCategory.ToString()); }) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
200   Объявляет — TWeakObjectPtr<UMovieGraphMember> WeakMemberObject = MakeWeakObjectPtr(MemberObject);
204   Объявляет — TAttribute<bool> IsEnabledAttribute = TAttribute<bool>::CreateLambda([WeakInterfaceBase, WeakMemberObject]() { if (WeakInterfaceBase.IsValid() && WeakMemberObject.IsValid()) { return !WeakInterfaceBase->bIsBranch && WeakMemberObject->IsEditable(); } if (WeakMemberObject.IsValid()) { return WeakMemberObject->IsEditable(); } return false; });
219   Объявляет — IDetailCategoryBuilder& ValueCategory = DetailBuilder.EditCategory("Value");
220   Операция — ValueCategory.AddCustomRow(FText::GetEmpty()) .FilterString(TypeLabel) .IsEnabled(IsEnabledAttribute) .NameContent() [ SNew(STextBlock) .Text(TypeLabel) .Font(DetailBuilder.GetDetailFont()) ] .ValueContent() [ SNew(SBox) .Padding(FMargin(6.f, 0.f)) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateLambda(GetFilteredVariableTypeTree)) .TargetPinType_Lambda([WeakMemberObject]() { // The SPinTypeSelector popup might outlive this details view, so the member could be invalid if (!WeakMemberObject.IsValid()) { return FEdGraphPinType(); } constexpr bool bIsBranch = false; constexpr bool bIsWildcard = false; return UMoviePipelineEdGraphNodeBase::GetPinType(WeakMemberObject->GetValueType(), bIsBranch, bIsWildcard, WeakMemberObject->GetValueTypeObject()); }) .OnPinTypeChanged_Lambda(PinInfoChanged, WeakMemberObject) .Schema(GetDefault<UPropertyBagSchema>()) .bAllowArrays(false) .TypeTreeFilter(ETypeTreeFilter::None) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
258   Объявляет — const TSharedRef<IPropertyHandle> ValueProperty = DetailBuilder.GetProperty("MultiValueContainer", UMovieGraphValueContainer::StaticClass());
259   Если (ValueProperty->IsValidHandle())
262     Объявляет — const TSharedPtr<IPropertyHandle> ValuesProperty = ValueProperty->GetChildHandle("Values");
263     Если (ValuesProperty.IsValid() && ValuesProperty->IsValidHandle())
265       Вызывает DetailBuilder.HideProperty(ValueProperty)
266       Объявляет — IDetailPropertyRow& ValuePropertyRow = DetailBuilder.EditCategory("Value").AddProperty(ValuesProperty);
269       Если (InterfaceBase)
271         Вызывает ValuePropertyRow.IsEnabled( TAttribute<bool>::CreateLambda([WeakInterfaceBase]() { return WeakInterfaceBase.IsValid() ? !WeakInterfaceBase->bIsBranch : false; }))
279       Если (const UMovieGraphVariable* Variable = Cast<UMovieGraphVariable>(CustomizedObject))
281         Вызывает ValuePropertyRow.IsEnabled(Variable->IsEditable())
```

<a id="sym-512744"></a>

## FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMemberCustomization.h, строка 78 · function

```
FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830102(TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>>& TypeTree, ETypeTreeFilter TypeTreeFilter)
```

Лямбда AST · строки 78–115

```
77 Захват лямбды — [this]
80 Вызывает check(GetDefault<UEdGraphSchema_K2>())
81 Вызывает GetDefault<UPropertyBagSchema>()->GetVariableTypeTree(TypeTree, TypeTreeFilter)
84 Цикл — for (int32 Index = 0; Index < TypeTree.Num(); )
86   Объявляет — TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>& PinType = TypeTree[Index];
87   Если (!PinType.IsValid())
89     Завершает вызов без значения
92   Объявляет — constexpr bool bForceLoadedSubCategoryObject = false;
93   Если (!IsPinTypeAllowed(PinType->GetPinType(bForceLoadedSubCategoryObject)))
95     Вызывает TypeTree.RemoveAt(Index)
96     Переходит к следующей итерации — continue;
99   Цикл — for (int32 ChildIndex = 0; ChildIndex < PinType->Children.Num(); )
101     Объявляет — TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> Child = PinType->Children[ChildIndex];
102     Если (Child.IsValid())
104       Если (!IsPinTypeAllowed(Child->GetPinType(bForceLoadedSubCategoryObject)))
106         Вызывает PinType->Children.RemoveAt(ChildIndex)
107         Переходит к следующей итерации — continue;
110     Операция — ++ChildIndex
113   Операция — ++Index
```

<a id="sym-512745"></a>

## FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMemberCustomization.h, строка 118 · function

```
FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830202(const FEdGraphPinType& PinType, const TWeakObjectPtr<UMovieGraphMember>& GraphMember)
```

Лямбда AST · строки 118–128

```
117 Захват лямбды — [PropUtils]
120 Если (GraphMember.IsValid())
122   Вызывает GraphMember->SetValueType(UMoviePipelineEdGraphNodeBase::GetValueTypeFromPinType(PinType), PinType.PinSubCategoryObject.Get())
126   Вызывает PropUtils->ForceRefresh()
```

<a id="sym-512746"></a>

## FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMemberCustomization.h, строка 163 · function

```
FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830302()
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — [MemberObject]
163 Возвращает FText::FromString(MemberObject->GetMemberName())
```

<a id="sym-512747"></a>

## FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMemberCustomization.h, строка 188 · function

```
FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830402()
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [VariableMember]
189 Возвращает FText::FromString(VariableMember->GetCategory())
```

<a id="sym-512748"></a>

## FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMemberCustomization.h, строка 192 · function

```
FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830502(const FText& InNewCategory, ETextCommit::Type TextCommitType)
```

Лямбда AST · строки 192–195

```
191 Захват лямбды — [VariableMember]
193 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetVariableCategory", "Set Variable Category"));
194 Вызывает VariableMember->SetCategory(InNewCategory.ToString())
```

<a id="sym-512749"></a>

## FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMemberCustomization.h, строка 205 · function

```
FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830602()
```

Лямбда AST · строки 205–216

```
204 Захват лямбды — [WeakInterfaceBase, WeakMemberObject]
206 Если (WeakInterfaceBase.IsValid() && WeakMemberObject.IsValid())
208   Возвращает !WeakInterfaceBase->bIsBranch && WeakMemberObject->IsEditable()
210 Если (WeakMemberObject.IsValid())
212   Возвращает WeakMemberObject->IsEditable()
215 Возвращает false
```

<a id="sym-512750"></a>

## FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMemberCustomization.h, строка 238 · function

```
FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830702()
```

Лямбда AST · строки 238–248

```
237 Захват лямбды — [WeakMemberObject]
240 Если (!WeakMemberObject.IsValid())
242   Возвращает FEdGraphPinType()
245 Объявляет — constexpr bool bIsBranch = false;
246 Объявляет — constexpr bool bIsWildcard = false;
247 Возвращает UMoviePipelineEdGraphNodeBase::GetPinType(WeakMemberObject->GetValueType(), bIsBranch, bIsWildcard, WeakMemberObject->GetValueTypeObject())
```

<a id="sym-512751"></a>

## FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMemberCustomization.h, строка 273 · function

```
FMovieGraphMemberCustomization::CustomizeDetails::__anon3dbd4f830802()
```

Лямбда AST · строки 273–275

```
272 Захват лямбды — [WeakInterfaceBase]
274 Возвращает WeakInterfaceBase.IsValid() ? !WeakInterfaceBase->bIsBranch : false
```

<a id="sym-512752"></a>

## FMovieGraphMetadataAttributeCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMetadataAttributeCustomization.h, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieGraphMetadataAttributeCustomization::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FMovieGraphMetadataAttributeCustomization>()
```

<a id="sym-512753"></a>

## FMovieGraphMetadataAttributeCustomization::CustomizeHeader

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMetadataAttributeCustomization.h, строка 29 · function

```
void FMovieGraphMetadataAttributeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 29–84

```
31 Записывает в StructPropertyHandle значение InStructPropertyHandle
33 Объявляет — const TSharedRef<IPropertyHandle> NamePropertyHandle = StructPropertyHandle->GetChildHandle( GET_MEMBER_NAME_CHECKED(FMovieGraphMetadataAttribute, Name)).ToSharedRef();
35 Объявляет — const TSharedRef<IPropertyHandle> ValuePropertyHandle = StructPropertyHandle->GetChildHandle( GET_MEMBER_NAME_CHECKED(FMovieGraphMetadataAttribute, Value)).ToSharedRef();
37 Объявляет — const TSharedRef<IPropertyHandle> IsEnabledPropertyHandle = StructPropertyHandle->GetChildHandle( GET_MEMBER_NAME_CHECKED(FMovieGraphMetadataAttribute, bIsEnabled)).ToSharedRef();
40 Операция — HeaderRow .NameContent() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 2) .AutoWidth() .HAlign(HAlign_Left) [ SNew(SCheckBox) .IsChecked(this, &FMovieGraphMetadataAttributeCustomization::IsCheckBoxChecked, IsEnabledPropertyHandle) .OnCheckStateChanged(this, &FMovieGraphMetadataAttributeCustomization::OnCheckBoxCheckStateChanged, IsEnabledPropertyHandle) ] + SHorizontalBox::Slot() .Padding(5, 2) .FillWidth(1.f) [ SNew(SMoviePipelineFormatTokenAutoCompleteBox) .TextHandle(NamePropertyHandle) .Suggestions(SMoviePipelineFormatTokenAutoCompleteBox::GetFileNameFormatSuggestions()) .IsEnabled(this, &FMovieGraphMetadataAttributeCustomization::IsEnabled, IsEnabledPropertyHandle) .HintText(LOCTEXT("MetadataAttributeNameInputHintText", "Attribute Name")) ] ] .ValueContent() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 2) .FillWidth(1.f) [ SNew(SMoviePipelineFormatTokenAutoCompleteBox) .TextHandle(ValuePropertyHandle) .Suggestions(SMoviePipelineFormatTokenAutoCompleteBox::GetFileNameFormatSuggestions()) .IsEnabled(this, &FMovieGraphMetadataAttributeCustomization::IsEnabled, IsEnabledPropertyHandle) .HintText(LOCTEXT("MetadataAttributeValueInputHintText", "Attribute Value")) ] ]
```

<a id="sym-512754"></a>

## FMovieGraphMetadataAttributeCustomization::CustomizeChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMetadataAttributeCustomization.h, строка 86 · function

```
void FMovieGraphMetadataAttributeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-512755"></a>

## FMovieGraphMetadataAttributeCustomization::IsCheckBoxChecked

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMetadataAttributeCustomization.h, строка 90 · function

```
ECheckBoxState FMovieGraphMetadataAttributeCustomization::IsCheckBoxChecked(TSharedRef<IPropertyHandle> PropertyHandle) const
```

AST · строки 90–99

```
92 Объявляет — bool bValue = false;
93 Если (PropertyHandle->IsValidHandle() && (PropertyHandle->GetValue(bValue) != FPropertyAccess::Fail))
95   Возвращает bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
98 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-512756"></a>

## FMovieGraphMetadataAttributeCustomization::OnCheckBoxCheckStateChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMetadataAttributeCustomization.h, строка 101 · function

```
void FMovieGraphMetadataAttributeCustomization::OnCheckBoxCheckStateChanged(ECheckBoxState NewState,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 101–108

```
103 Если (PropertyHandle->IsValidHandle())
105   Объявляет — const bool bValue = (NewState == ECheckBoxState::Checked) ? true : false;
106   Вызывает PropertyHandle->SetValue(bValue)
```

<a id="sym-512757"></a>

## FMovieGraphMetadataAttributeCustomization::IsEnabled

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMetadataAttributeCustomization.h, строка 110 · function

```
bool FMovieGraphMetadataAttributeCustomization::IsEnabled(TSharedRef<IPropertyHandle> InIsEnabledPropertyHandle) const
```

AST · строки 110–119

```
112 Объявляет — bool bValue = false;
113 Если (InIsEnabledPropertyHandle->IsValidHandle() && (InIsEnabledPropertyHandle->GetValue(bValue) != FPropertyAccess::Fail))
115   Возвращает bValue
118 Возвращает false
```

<a id="sym-512758"></a>

## FMovieGraphModifiersCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphModifiersCustomization.cpp, строка 17 · function

```
TSharedRef<IDetailCustomization> FMovieGraphModifiersCustomization::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShared<FMovieGraphModifiersCustomization>()
```

<a id="sym-512759"></a>

## FMovieGraphModifiersCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphModifiersCustomization.cpp, строка 22 · function

```
void FMovieGraphModifiersCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 22–75

```
25 Объявляет — const TWeakInterfacePtr<IMovieGraphModifierNodeInterface> ModifierNode = GetSelectedModifierNode();
26 Если (!ModifierNode.IsValid())
28   Завершает вызов без значения
32 Объявляет — IDetailCategoryBuilder& CollectionCategory = InDetailBuilder.EditCategory(FName("Collection"), FText::GetEmpty(), ECategoryPriority::Uncommon);
33 Вызывает CollectionCategory.HeaderContent ( SNew(SMovieGraphCollectionsHeaderWidget) .WeakModifierInterface(ModifierNode) .OnCollectionPicked_Lambda([this](const FName CollectionName) { CollectionsList->Refresh(); }) , /* bWholeRowContent */ true)
44 Операция — CollectionCategory.AddCustomRow(FText::GetEmpty()) .WholeRowWidget [ SAssignNew(CollectionsList, SMovieGraphModifierCollectionsList) .WeakModifierInterface(ModifierNode) ]
52 Перебор — for (UMovieGraphModifierBase* Modifier : ModifierNode->GetAllModifiers())
54   Если (!Modifier)
56     Переходит к следующей итерации — continue;
59   Объявляет — const UClass* ModifierClass = Modifier->GetClass();
60   Объявляет — const FText DisplayName = Modifier->GetModifierName();
63   Объявляет — IDetailCategoryBuilder& Category = InDetailBuilder.EditCategory(FName(DisplayName.ToString()), DisplayName, ECategoryPriority::Uncommon);
65   Цикл — for (TFieldIterator<FProperty> PropertyIterator(ModifierClass); PropertyIterator; ++PropertyIterator)
68     Объявляет — const FProperty* ModifierProperty = *PropertyIterator;
69     Если (ModifierProperty && ModifierProperty->HasAnyPropertyFlags(CPF_Edit) && !ModifierProperty->HasMetaData(TEXT("InlineEditConditionToggle")))
71       Вызывает Category.AddExternalObjectProperty({Modifier}, ModifierProperty->GetFName())
```

<a id="sym-512760"></a>

## FMovieGraphModifiersCustomization::CustomizeDetails::__anon5eaf32e80102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphModifiersCustomization.cpp, строка 38 · function

```
FMovieGraphModifiersCustomization::CustomizeDetails::__anon5eaf32e80102(const FName CollectionName)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [this]
39 Вызывает CollectionsList->Refresh()
```

<a id="sym-512761"></a>

## FMovieGraphModifiersCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphModifiersCustomization.cpp, строка 77 · function

```
void FMovieGraphModifiersCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

AST · строки 77–81

```
79 Записывает в DetailBuilder значение InDetailBuilder
80 Вызывает CustomizeDetails(*InDetailBuilder)
```

<a id="sym-512762"></a>

## FMovieGraphModifiersCustomization::GetSelectedModifierNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphModifiersCustomization.cpp, строка 83 · function

```
TWeakInterfacePtr<IMovieGraphModifierNodeInterface> FMovieGraphModifiersCustomization::GetSelectedModifierNode() const
```

AST · строки 83–102

```
85 Если (const TSharedPtr<IDetailLayoutBuilder> DetailBuilderPin = DetailBuilder.Pin())
87   Объявляет — TArray<TWeakObjectPtr<UMovieGraphModifierNode>> ModifierNodes = DetailBuilderPin->GetObjectsOfTypeBeingCustomized<UMovieGraphModifierNode>();
89   Если (ModifierNodes.Num() != 1)
91     Возвращает nullptr
94   Объявляет — const TWeakObjectPtr<UMovieGraphModifierNode> ModifierNode = ModifierNodes[0];
95   Если (ModifierNode.IsValid() && ModifierNode->Implements<UMovieGraphModifierNodeInterface>())
97     Возвращает TWeakInterfacePtr<IMovieGraphModifierNodeInterface>(ModifierNode.Get())
101 Возвращает nullptr
```

<a id="sym-512763"></a>

## FMovieGraphModifiersCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphModifiersCustomization.h, строка 15 · prototype

```
TSharedRef<IDetailCustomization> FMovieGraphModifiersCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0513.md#sym-512758)

<a id="sym-512764"></a>

## FMovieGraphModifiersCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphModifiersCustomization.h, строка 19 · prototype

```
void FMovieGraphModifiersCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0513.md#sym-512759)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-512765"></a>

## FMovieGraphModifiersCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphModifiersCustomization.h, строка 20 · prototype

```
void FMovieGraphModifiersCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0513.md#sym-512761)

<a id="sym-512766"></a>

## FMovieGraphModifiersCustomization::GetSelectedModifierNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphModifiersCustomization.h, строка 25 · prototype

```
TWeakInterfacePtr<IMovieGraphModifierNodeInterface> FMovieGraphModifiersCustomization::GetSelectedModifierNode() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512762)

Комментарий исходника

```
Gets the selected modifier node that this customization is displaying.
```

<a id="sym-512767"></a>

## FMovieGraphMultiLayerEXRNodeCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMultiLayerEXRNodeCustomization.h, строка 16 · function

```
TSharedRef<IDetailCustomization> FMovieGraphMultiLayerEXRNodeCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FMovieGraphMultiLayerEXRNodeCustomization>()
```

<a id="sym-512768"></a>

## FMovieGraphMultiLayerEXRNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMultiLayerEXRNodeCustomization.h, строка 23 · function

```
void FMovieGraphMultiLayerEXRNodeCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

Передаёт управление CustomizeDetails с аргументами *DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-512769"></a>

## FMovieGraphMultiLayerEXRNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMultiLayerEXRNodeCustomization.h, строка 28 · function

```
void FMovieGraphMultiLayerEXRNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 28–72

```
30 Объявляет — const TArray<TWeakObjectPtr<UMovieGraphImageSequenceOutputNode_EXR>> ExrNodes = DetailBuilder.GetObjectsOfTypeBeingCustomized<UMovieGraphImageSequenceOutputNode_EXR>();
32 Если (ExrNodes.IsEmpty())
34   Завершает вызов без значения
37 Объявляет — const TSharedRef<IPropertyHandle> CompressionLevelProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphImageSequenceOutputNode_EXR, CompressionLevel));
38 Объявляет — const TAttribute<EVisibility> CompressionLevelVisibleAttr = TAttribute<EVisibility>::Create([ExrNodes]() { for (const TWeakObjectPtr<UMovieGraphImageSequenceOutputNode_EXR>& ExrNode : ExrNodes) { if (const UMovieGraphImageSequenceOutputNode_EXR* ExrNodePtr = ExrNode.Get()) { if (ExrNodePtr->Compression == EEXRCompressionFormat::DWAA || ExrNodePtr->Compression == EEXRCompressionFormat::DWAB) { return EVisibility::Visible; } } } return EVisibility::Collapsed; });
53 Если (IDetailPropertyRow* CompressionLevelRow = DetailBuilder.EditDefaultProperty(CompressionLevelProperty))
55   Вызывает CompressionLevelRow->Visibility(CompressionLevelVisibleAttr)
59 Объявляет — const TSharedRef<IPropertyHandle> CompositeOntoFinalImageProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphImageSequenceOutputNode_EXR, bCompositeOntoFinalImage));
60 Объявляет — const TSharedRef<IPropertyHandle> BurnInFileNameFormatProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphImageSequenceOutputNode_EXR, BurnInFileNameFormat));
63 Объявляет — const TArray<TWeakObjectPtr<UMovieGraphImageSequenceOutputNode_MultiLayerEXR>> MultiLayerExrNodes = DetailBuilder.GetObjectsOfTypeBeingCustomized<UMovieGraphImageSequenceOutputNode_MultiLayerEXR>();
65 Если (MultiLayerExrNodes.IsEmpty())
67   Завершает вызов без значения
70 Вызывает DetailBuilder.HideProperty(CompositeOntoFinalImageProperty)
71 Вызывает DetailBuilder.HideProperty(BurnInFileNameFormatProperty)
```

<a id="sym-512770"></a>

## FMovieGraphMultiLayerEXRNodeCustomization::CustomizeDetails::__anoncd68a3280102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphMultiLayerEXRNodeCustomization.h, строка 39 · function

```
FMovieGraphMultiLayerEXRNodeCustomization::CustomizeDetails::__anoncd68a3280102()
```

Лямбда AST · строки 39–52

```
38 Захват лямбды — [ExrNodes]
40 Перебор — for (const TWeakObjectPtr<UMovieGraphImageSequenceOutputNode_EXR>& ExrNode : ExrNodes)
42   Если (const UMovieGraphImageSequenceOutputNode_EXR* ExrNodePtr = ExrNode.Get())
44     Если (ExrNodePtr->Compression == EEXRCompressionFormat::DWAA || ExrNodePtr->Compression == EEXRCompressionFormat::DWAB)
46       Возвращает EVisibility::Visible
51 Возвращает EVisibility::Collapsed
```

<a id="sym-512771"></a>

## FMovieGraphNamedResolutionCustomization::~FMovieGraphNamedResolutionCustomization

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 21 · function

```
FMovieGraphNamedResolutionCustomization::~FMovieGraphNamedResolutionCustomization()
```

AST · строки 21–28

```
23 Объявляет — UMovieGraphProjectSettings* MovieGraphProjectSettings = GetMutableDefault<UMovieGraphProjectSettings>();
24 Если (ensureAlwaysMsgf(MovieGraphProjectSettings, TEXT("%hs: Failed to find UMovieGraphProjectSettings!"), __FUNCTION__))
26   Вызывает MovieGraphProjectSettings->OnSettingChanged().Remove(OnProjectSettingsModifiedHandle)
```

<a id="sym-512772"></a>

## FMovieGraphNamedResolutionCustomization::CustomizeHeader

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 30 · function

```
void FMovieGraphNamedResolutionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 30–70

```
32 Записывает в StructPropertyHandle значение InStructPropertyHandle
34 Объявляет — const TSharedPtr<IPropertyHandle> ResolutionPropertyHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMovieGraphNamedResolution, Resolution));
37 Записывает в ProfileNamePropertyHandle значение InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMovieGraphNamedResolution, ProfileName))
38 Записывает в ResolutionXPropertyHandle значение ResolutionPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIntPoint, X))
39 Записывает в ResolutionYPropertyHandle значение ResolutionPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FIntPoint, Y))
42 Вызывает UpdateComboBoxOptions()
44 Записывает в ComboBoxWidget значение CreateComboBoxWidget()
48 Записывает в LockedAspectRatio значение CalculateAspectRatio()
51 Вызывает BindToOnProjectSettingsModified()
53 Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() // Show "Resolution" as the row name ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 2, 8, 2) .HAlign(HAlign_Fill) [ ComboBoxWidget.ToSharedRef() ] ]
```

<a id="sym-512773"></a>

## FMovieGraphNamedResolutionCustomization::CustomizeChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 72 · function

```
void FMovieGraphNamedResolutionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 72–78

```
75 Вызывает AddCustomRowForResolutionAxis(EAxis::X, StructBuilder, ResolutionXPropertyHandle->GeneratePathToProperty(), ResolutionXPropertyHandle->CreatePropertyNameWidget(), MakeAspectRatioLockWidget())
76 Вызывает AddCustomRowForResolutionAxis(EAxis::Y, StructBuilder, ResolutionYPropertyHandle->GeneratePathToProperty(), ResolutionYPropertyHandle->CreatePropertyNameWidget())
77 Вызывает UpdateAspectRatioLockImage()
```

<a id="sym-512774"></a>

## FMovieGraphNamedResolutionCustomization::MakeWidgetForOptionInDropdown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 80 · function

```
TSharedRef<SWidget> FMovieGraphNamedResolutionCustomization::MakeWidgetForOptionInDropdown(FName InOption) const
```

AST · строки 80–90

```
83 Объявляет — const bool bSuppressResolution = InOption == FMovieGraphNamedResolution::CustomEntryName;
85 Возвращает SNew(STextBlock) .Text(this, &FMovieGraphNamedResolutionCustomization::GetWidgetTextForOption, InOption, bSuppressResolution) .ToolTipText(this, &FMovieGraphNamedResolutionCustomization::GetWidgetTooltipTextForOption, InOption) .Font(this, &FMovieGraphNamedResolutionCustomization::GetWidgetFontForOptions)
```

<a id="sym-512775"></a>

## FMovieGraphNamedResolutionCustomization::MakeWidgetForSelectedItem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 92 · function

```
TSharedRef<SWidget> FMovieGraphNamedResolutionCustomization::MakeWidgetForSelectedItem() const
```

AST · строки 92–101

```
96 Возвращает SNew(STextBlock) .Text(this, &FMovieGraphNamedResolutionCustomization::GetWidgetTextForCurrent) .ToolTipText(this, &FMovieGraphNamedResolutionCustomization::GetWidgetTooltipTextForCurrent) .Font(this, &FMovieGraphNamedResolutionCustomization::GetWidgetFontForOptions)
```

<a id="sym-512776"></a>

## FMovieGraphNamedResolutionCustomization::CreateComboBoxWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 103 · function

```
TSharedRef<SWidget> FMovieGraphNamedResolutionCustomization::CreateComboBoxWidget()
```

AST · строки 103–118

```
105 Объявляет — FName LoadedOption = NAME_None;
106 Вызывает ProfileNamePropertyHandle->GetValue(LoadedOption)
108 Возвращает SNew(SComboBox<FName>) .OnComboBoxOpening(this, &FMovieGraphNamedResolutionCustomization::UpdateComboBoxOptions) .OptionsSource(&ComboBoxOptions) .OnSelectionChanged(this, &FMovieGraphNamedResolutionCustomization::OnComboBoxSelectionChanged) .OnGenerateWidget(this, &FMovieGraphNamedResolutionCustomization::MakeWidgetForOptionInDropdown) .InitiallySelectedItem(LoadedOption) [ MakeWidgetForSelectedItem() ]
```

<a id="sym-512777"></a>

## FMovieGraphNamedResolutionCustomization::GetWidgetTextForOption

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 120 · function

```
FText FMovieGraphNamedResolutionCustomization::GetWidgetTextForOption(const FName InOption,const bool bSuppressResolution) const
```

AST · строки 120–155

```
124 Объявляет — FMovieGraphNamedResolution NamedResolution;
126 Если (UMovieGraphBlueprintLibrary::IsNamedResolutionValid(InOption))
128   Записывает в NamedResolution значение UMovieGraphBlueprintLibrary::NamedResolutionFromProfile(InOption)
130 Иначе
132   Объявляет — FIntPoint CurrentInternalSize;
133   Вызывает ResolutionXPropertyHandle->GetValue(CurrentInternalSize.X)
134   Вызывает ResolutionYPropertyHandle->GetValue(CurrentInternalSize.Y)
137   Записывает в NamedResolution значение UMovieGraphBlueprintLibrary::NamedResolutionFromSize(CurrentInternalSize.X, CurrentInternalSize.Y)
140 Объявляет — FNumberFormattingOptions FormattingOptions;
141 Записывает в FormattingOptions.UseGrouping значение false
143 Если (bSuppressResolution)
145   Возвращает FText::Format(LOCTEXT("NamedResolutionComboboxItemWidgetText_NoResolution", "{0}"), FText::FromName(NamedResolution.ProfileName))
148 Иначе
150   Возвращает FText::Format(LOCTEXT("NamedResolutionComboboxItemWidgetText", "{0} - {1}x{2}"), FText::FromName(NamedResolution.ProfileName), FText::AsNumber(NamedResolution.Resolution.X, &FormattingOptions), FText::AsNumber(NamedResolution.Resolution.Y, &FormattingOptions))
```

<a id="sym-512778"></a>

## FMovieGraphNamedResolutionCustomization::GetWidgetTooltipTextForOption

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 157 · function

```
FText FMovieGraphNamedResolutionCustomization::GetWidgetTooltipTextForOption(const FName InOption) const
```

AST · строки 157–178

```
161 Объявляет — FMovieGraphNamedResolution NamedResolution;
163 Если (UMovieGraphBlueprintLibrary::IsNamedResolutionValid(InOption))
165   Записывает в NamedResolution значение UMovieGraphBlueprintLibrary::NamedResolutionFromProfile(InOption)
167 Иначе
169   Объявляет — FIntPoint CurrentInternalSize;
170   Вызывает ResolutionXPropertyHandle->GetValue(CurrentInternalSize.X)
171   Вызывает ResolutionYPropertyHandle->GetValue(CurrentInternalSize.Y)
174   Записывает в NamedResolution значение UMovieGraphBlueprintLibrary::NamedResolutionFromSize(CurrentInternalSize.X, CurrentInternalSize.Y)
177 Возвращает FText::FromString(NamedResolution.Description)
```

<a id="sym-512779"></a>

## FMovieGraphNamedResolutionCustomization::GetWidgetTextForCurrent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 180 · function

```
FText FMovieGraphNamedResolutionCustomization::GetWidgetTextForCurrent() const
```

AST · строки 180–191

```
182 Объявляет — FName LoadedOption = NAME_None;
183 Если (ProfileNamePropertyHandle->GetValue(LoadedOption) == FPropertyAccess::Result::Success)
186   Объявляет — const bool bSuppressResolution = false;
187   Возвращает GetWidgetTextForOption(LoadedOption, bSuppressResolution)
190 Возвращает FText()
```

<a id="sym-512780"></a>

## FMovieGraphNamedResolutionCustomization::GetWidgetTooltipTextForCurrent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 193 · function

```
FText FMovieGraphNamedResolutionCustomization::GetWidgetTooltipTextForCurrent() const
```

AST · строки 193–203

```
195 Объявляет — FName LoadedOption = NAME_None;
196 Если (ProfileNamePropertyHandle->GetValue(LoadedOption) == FPropertyAccess::Result::Success)
199   Возвращает GetWidgetTooltipTextForOption(LoadedOption)
202 Возвращает FText()
```

<a id="sym-512781"></a>

## FMovieGraphNamedResolutionCustomization::UpdateComboBoxOptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 205 · function

```
void FMovieGraphNamedResolutionCustomization::UpdateComboBoxOptions()
```

AST · строки 205–222

```
207 Вызывает ComboBoxOptions.Reset(ComboBoxOptions.Num())
209 Объявляет — const UMovieGraphProjectSettings* MovieGraphProjectSettings = GetDefault<UMovieGraphProjectSettings>();
210 Если (ensureAlwaysMsgf(MovieGraphProjectSettings, TEXT("%hs: Failed to find UMovieGraphProjectSettings!"), __FUNCTION__))
212   Перебор — for (const FMovieGraphNamedResolution& Resolution : MovieGraphProjectSettings->DefaultNamedResolutions)
214     Вызывает ComboBoxOptions.AddUnique(Resolution.ProfileName)
221 Вызывает ComboBoxOptions.AddUnique(FMovieGraphNamedResolution::CustomEntryName)
```

<a id="sym-512782"></a>

## FMovieGraphNamedResolutionCustomization::BindToOnProjectSettingsModified

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 224 · function

```
void FMovieGraphNamedResolutionCustomization::BindToOnProjectSettingsModified()
```

AST · строки 224–231

```
226 Объявляет — UMovieGraphProjectSettings* MovieGraphProjectSettings = GetMutableDefault<UMovieGraphProjectSettings>();
227 Если (ensureAlwaysMsgf(MovieGraphProjectSettings, TEXT("%hs: Unable to get UMovieGraphProjectSettings."), __FUNCTION__))
229   Записывает в OnProjectSettingsModifiedHandle значение MovieGraphProjectSettings->OnSettingChanged().AddSP(this, &FMovieGraphNamedResolutionCustomization::OnProjectSettingsChanged)
```

<a id="sym-512783"></a>

## FMovieGraphNamedResolutionCustomization::UpdateAspectRatioLockImage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 233 · function

```
void FMovieGraphNamedResolutionCustomization::UpdateAspectRatioLockImage()
```

AST · строки 233–242

```
237 Если (AspectRatioLockImage)
239   Вызывает AspectRatioLockImage->SetImage(GetAspectRatioLockBrush())
240   Вызывает AspectRatioLockImage->SetToolTipText(GetAspectRatioLockTooltipText())
```

<a id="sym-512784"></a>

## FMovieGraphNamedResolutionCustomization::ToggleAspectRatioLock

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 244 · function

```
void FMovieGraphNamedResolutionCustomization::ToggleAspectRatioLock()
```

AST · строки 244–256

```
246 Если (LockedAspectRatio.IsSet())
248   Вызывает LockedAspectRatio.Reset()
250 Иначе
252   Записывает в LockedAspectRatio значение CalculateAspectRatio()
255 Вызывает UpdateAspectRatioLockImage()
```

<a id="sym-512785"></a>

## FMovieGraphNamedResolutionCustomization::GetAspectRatioLockBrush

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 258 · function

```
const FSlateBrush * FMovieGraphNamedResolutionCustomization::GetAspectRatioLockBrush() const
```

AST · строки 258–261

```
260 Возвращает LockedAspectRatio.IsSet() ? FAppStyle::GetBrush(TEXT("Icons.Link")) : FAppStyle::GetBrush(TEXT("Icons.Unlink"))
```

<a id="sym-512786"></a>

## FMovieGraphNamedResolutionCustomization::GetAspectRatioLockTooltipText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 263 · function

```
FText FMovieGraphNamedResolutionCustomization::GetAspectRatioLockTooltipText() const
```

AST · строки 263–268

```
265 Возвращает LockedAspectRatio.IsSet() ? FText::Format(LOCTEXT("LockedAspectRatioTooltipFormat", "Click to unlock Aspect Ratio ({0})"), FText::AsNumber(LockedAspectRatio.GetValue())) : LOCTEXT("UnlockedAspectRatioTooltip", "Click to lock the Aspect Ratio")
```

<a id="sym-512787"></a>

## FMovieGraphNamedResolutionCustomization::MakeAspectRatioLockWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 270 · function

```
TSharedRef<SWidget> FMovieGraphNamedResolutionCustomization::MakeAspectRatioLockWidget()
```

AST · строки 270–285

```
272 Возвращает SNew(SButton) .OnClicked_Lambda([this]() { ToggleAspectRatioLock(); return FReply::Handled(); }) .ContentPadding(FMargin(0, 0, 4, 0)) .ButtonStyle(FAppStyle::Get(), "NoBorder") [ SAssignNew(AspectRatioLockImage, SImage) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-512788"></a>

## FMovieGraphNamedResolutionCustomization::MakeAspectRatioLockWidget::__anonbad7f6df0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 274 · function

```
FMovieGraphNamedResolutionCustomization::MakeAspectRatioLockWidget::__anonbad7f6df0102()
```

Лямбда AST · строки 274–278

```
273 Захват лямбды — [this]
275 Вызывает ToggleAspectRatioLock()
277 Возвращает FReply::Handled()
```

<a id="sym-512789"></a>

## FMovieGraphNamedResolutionCustomization::CalculateAspectRatio

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 287 · function

```
float FMovieGraphNamedResolutionCustomization::CalculateAspectRatio()
```

AST · строки 287–297

```
289 Объявляет — float X = 1;
290 Объявляет — float Y = 1;
292 Объявляет — FIntPoint EffectiveResolution = GetEffectiveResolution();
293 Записывает в X значение (float)EffectiveResolution.X
294 Записывает в Y значение (float)EffectiveResolution.Y
296 Возвращает X / Y
```

<a id="sym-512790"></a>

## MovieGraph::Private::RoundToNearestEvenNumber

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 301 · function

```
int32 MovieGraph::Private::RoundToNearestEvenNumber(double InNumberToRound)
```

AST · строки 301–308

```
304 Объявляет — const int32 Floored = FMath::FloorToInt(InNumberToRound);
305 Объявляет — const int32 Ceiled = FMath::CeilToInt(InNumberToRound);
307 Возвращает Floored % 2 == 0 ? Floored : Ceiled
```

<a id="sym-512791"></a>

## FMovieGraphNamedResolutionCustomization::GetEffectiveResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 311 · function

```
FIntPoint FMovieGraphNamedResolutionCustomization::GetEffectiveResolution() const
```

AST · строки 311–333

```
316 Объявляет — FIntPoint Resolution;
317 Объявляет — FName ProfileName;
318 Вызывает ProfileNamePropertyHandle->GetValue(ProfileName)
320 Если (UMovieGraphBlueprintLibrary::IsNamedResolutionValid(ProfileName))
322   Объявляет — FMovieGraphNamedResolution ResolutionFromPreset = UMovieGraphBlueprintLibrary::NamedResolutionFromProfile(ProfileName);
323   Записывает в Resolution значение ResolutionFromPreset.Resolution
325 Иначе
328   Вызывает ResolutionXPropertyHandle->GetValue(Resolution.X)
329   Вызывает ResolutionYPropertyHandle->GetValue(Resolution.Y)
332 Возвращает Resolution
```

<a id="sym-512792"></a>

## FMovieGraphNamedResolutionCustomization::GetCurrentlySelectedResolutionByAxis

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 335 · function

```
int32 FMovieGraphNamedResolutionCustomization::GetCurrentlySelectedResolutionByAxis(const EAxis::Type Axis)
```

AST · строки 335–344

```
337 Если (!ResolutionXPropertyHandle || !ResolutionYPropertyHandle || !ProfileNamePropertyHandle)
339   Возвращает INDEX_NONE
342 Объявляет — FIntPoint Resolution = GetEffectiveResolution();
343 Возвращает Axis == EAxis::X ? Resolution.X : Resolution.Y
```

<a id="sym-512793"></a>

## FMovieGraphNamedResolutionCustomization::OnCustomSliderBeginMovement

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 346 · function

```
void FMovieGraphNamedResolutionCustomization::OnCustomSliderBeginMovement()
```

AST · строки 346–350

```
349 Записывает в InteractiveResolutionEditTransaction значение MakeUnique<FScopedTransaction>(LOCTEXT("Transaction_EditResolution", "Edit Resolution"))
```

<a id="sym-512794"></a>

## FMovieGraphNamedResolutionCustomization::OnCustomSliderEndMovement

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 352 · function

```
void FMovieGraphNamedResolutionCustomization::OnCustomSliderEndMovement(uint32 NewValue)
```

Передаёт управление InteractiveResolutionEditTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 352–356

```
355 Вызывает InteractiveResolutionEditTransaction.Reset()
```

<a id="sym-512795"></a>

## FMovieGraphNamedResolutionCustomization::OnCustomSliderValueChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 358 · function

```
void FMovieGraphNamedResolutionCustomization::OnCustomSliderValueChanged(uint32 NewValue,EAxis::Type Axis)
```

AST · строки 358–416

```
360 Если (!ResolutionXPropertyHandle || !ResolutionYPropertyHandle || !ProfileNamePropertyHandle)
362   Завершает вызов без значения
369 Объявляет — FScopedTransaction Transaction(LOCTEXT("Transaction_EditResolution", "Edit Resolution"));
373 Объявляет — FName ProfileName;
374 Если (ProfileNamePropertyHandle->GetValue(ProfileName) == FPropertyAccess::Success)
376   Если (ProfileName != FMovieGraphNamedResolution::CustomEntryName)
379     Вызывает ProfileNamePropertyHandle->SetValue(FMovieGraphNamedResolution::CustomEntryName)
384 Объявляет — FIntPoint NewResolution;
385 Вызывает ResolutionXPropertyHandle->GetValue(NewResolution.X)
386 Вызывает ResolutionYPropertyHandle->GetValue(NewResolution.Y)
389 Выбор ветви — switch (Axis)
391   Ветка EAxis::X
393     Записывает в NewResolution.X значение NewValue
394     Если (LockedAspectRatio.IsSet())
396       Объявляет — const double NewYResolution = (double)NewResolution.X / LockedAspectRatio.GetValue();
397       Записывает в NewResolution.Y значение MovieGraph::Private::RoundToNearestEvenNumber(NewYResolution)
399     Выходит из ближайшего цикла или switch — break;
401   Ветка EAxis::Y
403     Записывает в NewResolution.Y значение NewValue
404     Если (LockedAspectRatio.IsSet())
406       Объявляет — const double NewXResolution = (double)NewResolution.Y * LockedAspectRatio.GetValue();
407       Записывает в NewResolution.X значение MovieGraph::Private::RoundToNearestEvenNumber(NewXResolution)
409     Выходит из ближайшего цикла или switch — break;
414 Вызывает ResolutionXPropertyHandle->SetValue(NewResolution.X)
415 Вызывает ResolutionYPropertyHandle->SetValue(NewResolution.Y)
```

<a id="sym-512796"></a>

## FMovieGraphNamedResolutionCustomization::AddCustomRowForResolutionAxis

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 418 · function

```
void FMovieGraphNamedResolutionCustomization::AddCustomRowForResolutionAxis(EAxis::Type Axis,IDetailChildrenBuilder & StructBuilder,const FString & FilterString,TSharedRef<SWidget> NameContentWidget,TSharedPtr<SWidget> AspectRatioLockExtensionWidget)
```

AST · строки 418–460

```
420 Объявляет — const FSlateFontInfo PropertyFontStyle = FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont") );
421 Объявляет — const TOptional<uint32> PropertyMaxValue = TOptional<uint32>();
423 Объявляет — FDetailWidgetRow& CustomRow = StructBuilder.AddCustomRow(FText::FromString(FilterString)) .NameContent() [ NameContentWidget ] .ValueContent() .HAlign(HAlign_Fill) [ // We make our own widget so that we can edit two variables at once in the callback (for aspect-ratio linked X and Y) SNew(SBox) // Maintain spacing when there would be no extension widget .Padding(0, 0, Axis == EAxis::Y ? 24 /* Assuming image is 16x16 + 8 padding */ : 0, 0) [ SNew(SNumericEntryBox<uint32>) .Font(PropertyFontStyle) .AllowSpin(true) .MinSliderValue(2) .MinValue(2) .MaxValue(PropertyMaxValue) .MaxSliderValue(PropertyMaxValue) .Delta(2) .Value_Lambda([this, Axis] (){ return GetCurrentlySelectedResolutionByAxis(Axis); }) // Lambda to bypass const requirement .OnValueChanged(this, &FMovieGraphNamedResolutionCustomization::OnCustomSliderValueChanged, Axis) .OnBeginSliderMovement(this, &FMovieGraphNamedResolutionCustomization::OnCustomSliderBeginMovement) .OnEndSliderMovement(this, &FMovieGraphNamedResolutionCustomization::OnCustomSliderEndMovement) ] ] .OverrideResetToDefault(FResetToDefaultOverride::Hide());
452 Если (AspectRatioLockExtensionWidget.IsValid())
454   Операция — CustomRow .ExtensionContent() [ AspectRatioLockExtensionWidget.ToSharedRef() ]
```

<a id="sym-512797"></a>

## FMovieGraphNamedResolutionCustomization::AddCustomRowForResolutionAxis::__anonbad7f6df0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 444 · function

```
FMovieGraphNamedResolutionCustomization::AddCustomRowForResolutionAxis::__anonbad7f6df0202()
```

Лямбда AST · строки 444–444

```
444 Захват лямбды — [this, Axis]
444 Возвращает GetCurrentlySelectedResolutionByAxis(Axis)
```

<a id="sym-512798"></a>

## FMovieGraphNamedResolutionCustomization::OnProjectSettingsChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 463 · function

```
void FMovieGraphNamedResolutionCustomization::OnProjectSettingsChanged(UObject *,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 463–469

```
465 Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMovieGraphProjectSettings, DefaultNamedResolutions))
467   Вызывает UpdateComboBoxOptions()
```

<a id="sym-512799"></a>

## FMovieGraphNamedResolutionCustomization::OnComboBoxSelectionChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 471 · function

```
void FMovieGraphNamedResolutionCustomization::OnComboBoxSelectionChanged(const FName NewValue,ESelectInfo::Type InType)
```

AST · строки 471–515

```
474 Объявляет — FMovieGraphNamedResolution NamedResolution;
475 Если (UMovieGraphBlueprintLibrary::IsNamedResolutionValid(NewValue))
478   Записывает в NamedResolution значение UMovieGraphBlueprintLibrary::NamedResolutionFromProfile(NewValue)
480 Иначе
484   Объявляет — FIntPoint CurrentInternalSize;
485   Вызывает ResolutionXPropertyHandle->GetValue(CurrentInternalSize.X)
486   Вызывает ResolutionYPropertyHandle->GetValue(CurrentInternalSize.Y)
489   Записывает в NamedResolution значение UMovieGraphBlueprintLibrary::NamedResolutionFromSize(CurrentInternalSize.X, CurrentInternalSize.Y)
492 Объявляет — const TSharedPtr<IPropertyHandle> PinnedStructPropertyHandle = StructPropertyHandle.Pin();
493 Если (!PinnedStructPropertyHandle)
495   Завершает вызов без значения
498 Объявляет — void* StructData = nullptr;
499 Если (PinnedStructPropertyHandle->GetValueData(StructData) == FPropertyAccess::Success && StructData != nullptr)
502   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("Transaction_AssignPreset", "Assign Preset"));
503   Вызывает PinnedStructPropertyHandle->NotifyPreChange()
505   Вызывает PinnedStructPropertyHandle->EnumerateRawData([NamedResolution](void* RawData, const int32 /*DataIndex*/, const int32 /*NumDatas*/) { FMovieGraphNamedResolution* OldData = static_cast<FMovieGraphNamedResolution*>(RawData); FMovieGraphNamedResolution::StaticStruct()->CopyScriptStruct(RawData, &NamedResolution); return true; })
512   Вызывает PinnedStructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
513   Вызывает PinnedStructPropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-512800"></a>

## FMovieGraphNamedResolutionCustomization::OnComboBoxSelectionChanged::__anonbad7f6df0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.cpp, строка 506 · function

```
FMovieGraphNamedResolutionCustomization::OnComboBoxSelectionChanged::__anonbad7f6df0302(void* RawData, const int32 , const int32 )
```

Лямбда AST · строки 506–510

```
505 Захват лямбды — [NamedResolution]
507 Объявляет — FMovieGraphNamedResolution* OldData = static_cast<FMovieGraphNamedResolution*>(RawData);
508 Вызывает FMovieGraphNamedResolution::StaticStruct()->CopyScriptStruct(RawData, &NamedResolution)
509 Возвращает true
```

<a id="sym-512801"></a>

## FMovieGraphNamedResolutionCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 16 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieGraphNamedResolutionCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FMovieGraphNamedResolutionCustomization>()
```

<a id="sym-512802"></a>

## FMovieGraphNamedResolutionCustomization::~FMovieGraphNamedResolutionCustomization

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 21 · prototype

```
UE_API FMovieGraphNamedResolutionCustomization::~FMovieGraphNamedResolutionCustomization()
```

[Разбор связанной реализации](symbols-0513.md#sym-512771)

<a id="sym-512803"></a>

## FMovieGraphNamedResolutionCustomization::UpdateComboBoxOptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 29 · prototype

```
UE_API void FMovieGraphNamedResolutionCustomization::UpdateComboBoxOptions()
```

[Разбор связанной реализации](symbols-0513.md#sym-512781)

Комментарий исходника

```
Update ComboBoxOptions with the latest values in the Project Settings,
and adds the "Custom" entry as well.
```

<a id="sym-512804"></a>

## FMovieGraphNamedResolutionCustomization::GetWidgetTextForOption

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 36 · prototype

```
UE_API FText FMovieGraphNamedResolutionCustomization::GetWidgetTextForOption(const FName InOption,const bool bSuppressResolution) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512777)

Комментарий исходника

```
Gets the text that should be displayed in the widget for the specified option.
In the form of "{name} - {x}x{y}" unless bSuppressResolution is true, at which
point it will just be in the form of "{name}"
```

<a id="sym-512805"></a>

## FMovieGraphNamedResolutionCustomization::GetWidgetTextForCurrent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 38 · prototype

```
UE_API FText FMovieGraphNamedResolutionCustomization::GetWidgetTextForCurrent() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512779)

Комментарий исходника

```
The above, but for the currently selected (ie: "root" of combo box).
```

<a id="sym-512806"></a>

## FMovieGraphNamedResolutionCustomization::GetWidgetTooltipTextForOption

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 40 · prototype

```
UE_API FText FMovieGraphNamedResolutionCustomization::GetWidgetTooltipTextForOption(const FName InOption) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512778)

Комментарий исходника

```
Gets the description property for the specified option
```

<a id="sym-512807"></a>

## FMovieGraphNamedResolutionCustomization::GetWidgetTooltipTextForCurrent

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 42 · prototype

```
UE_API FText FMovieGraphNamedResolutionCustomization::GetWidgetTooltipTextForCurrent() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512780)

Комментарий исходника

```
The above, but for the currently selected (ie: "root" of combo box).
```

<a id="sym-512808"></a>

## FMovieGraphNamedResolutionCustomization::GetWidgetFontForOptions

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 45 · function

```
FSlateFontInfo FMovieGraphNamedResolutionCustomization::GetWidgetFontForOptions() const
```

Возвращает результат IDetailLayoutBuilder::GetDetailFont без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает IDetailLayoutBuilder::GetDetailFont()
```

<a id="sym-512809"></a>

## FMovieGraphNamedResolutionCustomization::MakeWidgetForOptionInDropdown

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 51 · prototype

```
UE_API TSharedRef<SWidget> FMovieGraphNamedResolutionCustomization::MakeWidgetForOptionInDropdown(FName InOption) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512774)

Комментарий исходника

```
Called to generate a widget for each entry in the dropdown when you open the dropdown.
```

<a id="sym-512810"></a>

## FMovieGraphNamedResolutionCustomization::MakeWidgetForSelectedItem

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 53 · prototype

```
UE_API TSharedRef<SWidget> FMovieGraphNamedResolutionCustomization::MakeWidgetForSelectedItem() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512775)

Комментарий исходника

```
Called to generate the widget for the "root" of the combo box that is always visible.
```

<a id="sym-512811"></a>

## FMovieGraphNamedResolutionCustomization::CreateComboBoxWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 56 · prototype

```
UE_API TSharedRef<SWidget> FMovieGraphNamedResolutionCustomization::CreateComboBoxWidget()
```

[Разбор связанной реализации](symbols-0513.md#sym-512776)

Комментарий исходника

```
Create the actual ComboBox Widget
```

<a id="sym-512812"></a>

## FMovieGraphNamedResolutionCustomization::BindToOnProjectSettingsModified

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 59 · prototype

```
UE_API void FMovieGraphNamedResolutionCustomization::BindToOnProjectSettingsModified()
```

[Разбор связанной реализации](symbols-0513.md#sym-512782)

Комментарий исходника

```
Binds to the Project Settings to know when a user has added or removed a preset.
```

<a id="sym-512813"></a>

## FMovieGraphNamedResolutionCustomization::GetAspectRatioLockBrush

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 62 · prototype

```
UE_API const FSlateBrush * FMovieGraphNamedResolutionCustomization::GetAspectRatioLockBrush() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512785)

Комментарий исходника

```
Get the icon to use for the Aspect Ratio Locked widget, could be a locked or unlocked icon.
```

<a id="sym-512814"></a>

## FMovieGraphNamedResolutionCustomization::GetAspectRatioLockTooltipText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 65 · prototype

```
UE_API FText FMovieGraphNamedResolutionCustomization::GetAspectRatioLockTooltipText() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512786)

Комментарий исходника

```
Get the current tooltip for the aspect ratio lock
```

<a id="sym-512815"></a>

## FMovieGraphNamedResolutionCustomization::CustomizeHeader

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 68 · prototype

```
UE_API void FMovieGraphNamedResolutionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0513.md#sym-512772)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization interface
```

<a id="sym-512816"></a>

## FMovieGraphNamedResolutionCustomization::CustomizeChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 71 · prototype

```
UE_API void FMovieGraphNamedResolutionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0513.md#sym-512773)

<a id="sym-512817"></a>

## FMovieGraphNamedResolutionCustomization::UpdateAspectRatioLockImage

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 77 · prototype

```
UE_API void FMovieGraphNamedResolutionCustomization::UpdateAspectRatioLockImage()
```

[Разбор связанной реализации](symbols-0513.md#sym-512783)

Комментарий исходника

```
Update the aspect ratio lock image based on current lock setting.
```

<a id="sym-512818"></a>

## FMovieGraphNamedResolutionCustomization::ToggleAspectRatioLock

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 80 · prototype

```
UE_API void FMovieGraphNamedResolutionCustomization::ToggleAspectRatioLock()
```

[Разбор связанной реализации](symbols-0513.md#sym-512784)

Комментарий исходника

```
On click, toggle the current lock state.
```

<a id="sym-512819"></a>

## FMovieGraphNamedResolutionCustomization::MakeAspectRatioLockWidget

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 83 · prototype

```
UE_API TSharedRef<SWidget> FMovieGraphNamedResolutionCustomization::MakeAspectRatioLockWidget()
```

[Разбор связанной реализации](symbols-0513.md#sym-512787)

Комментарий исходника

```
Create the Aspect Ratio Lock widget that is added in the customization.
```

<a id="sym-512820"></a>

## FMovieGraphNamedResolutionCustomization::CalculateAspectRatio

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 86 · prototype

```
UE_API float FMovieGraphNamedResolutionCustomization::CalculateAspectRatio()
```

[Разбор связанной реализации](symbols-0513.md#sym-512789)

Комментарий исходника

```
Calculates the aspect ratio of the current resolution.
```

<a id="sym-512821"></a>

## FMovieGraphNamedResolutionCustomization::GetEffectiveResolution

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 93 · prototype

```
UE_API FIntPoint FMovieGraphNamedResolutionCustomization::GetEffectiveResolution() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512791)

Комментарий исходника

```
Gets the effective resolution for the current resolution. For profiles this looks it up in the Project Settings, 
so that if the project setting has been changed since the resolution was last updated, we reflect the correct
value. MRQ will also look it up from the Project Setting at runtime.
```

<a id="sym-512822"></a>

## FMovieGraphNamedResolutionCustomization::OnCustomSliderBeginMovement

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 96 · prototype

```
UE_API void FMovieGraphNamedResolutionCustomization::OnCustomSliderBeginMovement()
```

[Разбор связанной реализации](symbols-0513.md#sym-512793)

Комментарий исходника

```
Called when dragging the slider starts. Used to open a transaction to encapsulate all changes into one.
```

<a id="sym-512823"></a>

## FMovieGraphNamedResolutionCustomization::OnCustomSliderEndMovement

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 98 · prototype

```
UE_API void FMovieGraphNamedResolutionCustomization::OnCustomSliderEndMovement(uint32 NewValue)
```

[Разбор связанной реализации](symbols-0513.md#sym-512794)

Комментарий исходника

```
Called when the slider stops dragging. Closes the transaction.
```

<a id="sym-512824"></a>

## FMovieGraphNamedResolutionCustomization::GetCurrentlySelectedResolutionByAxis

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 101 · prototype

```
UE_API int32 FMovieGraphNamedResolutionCustomization::GetCurrentlySelectedResolutionByAxis(const EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-0513.md#sym-512792)

Комментарий исходника

```
Gets the resolution for the given axis.
```

<a id="sym-512825"></a>

## FMovieGraphNamedResolutionCustomization::OnCustomSliderValueChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 104 · prototype

```
UE_API void FMovieGraphNamedResolutionCustomization::OnCustomSliderValueChanged(uint32 NewValue,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-0513.md#sym-512795)

Комментарий исходника

```
Called when dragging the slider, or after typing in a number and hitting enter.
```

<a id="sym-512826"></a>

## FMovieGraphNamedResolutionCustomization::AddCustomRowForResolutionAxis

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 107 · prototype

```
UE_API void FMovieGraphNamedResolutionCustomization::AddCustomRowForResolutionAxis(EAxis::Type Axis,IDetailChildrenBuilder & StructBuilder,const FString & FilterString,TSharedRef<SWidget> NameContentWidget,TSharedPtr<SWidget> AspectRatioLockExtensionWidget=nullptr)
```

[Разбор связанной реализации](symbols-0513.md#sym-512796)

Комментарий исходника

```
Adds a row to the customization for the given axis.
```

<a id="sym-512827"></a>

## FMovieGraphNamedResolutionCustomization::OnProjectSettingsChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 113 · prototype

```
UE_API void FMovieGraphNamedResolutionCustomization::OnProjectSettingsChanged(UObject *,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0513.md#sym-512798)

Комментарий исходника

```
Callback bound when project setting changes.
```

<a id="sym-512828"></a>

## FMovieGraphNamedResolutionCustomization::OnComboBoxSelectionChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNamedResolutionCustomization.h, строка 116 · prototype

```
UE_API void FMovieGraphNamedResolutionCustomization::OnComboBoxSelectionChanged(const FName NewValue,ESelectInfo::Type InType)
```

[Разбор связанной реализации](symbols-0513.md#sym-512799)

Комментарий исходника

```
Called when the user selects a new preset from the combo box dropdown.
```

<a id="sym-512829"></a>

## FMovieGraphNodeCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNodeCustomization.h, строка 18 · function

```
TSharedRef<IDetailCustomization> FMovieGraphNodeCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FMovieGraphNodeCustomization>()
```

<a id="sym-512830"></a>

## FMovieGraphNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNodeCustomization.h, строка 25 · function

```
void FMovieGraphNodeCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

Передаёт управление CustomizeDetails с аргументами *DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-512831"></a>

## FMovieGraphNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNodeCustomization.h, строка 30 · function

```
void FMovieGraphNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 30–74

```
32 Вызывает AddTokenAutocompleteWidgetToAllEligibleProperties(DetailBuilder)
38 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
39 Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
40 Перебор — for (const TWeakObjectPtr<UObject>& CustomizedObject : ObjectsBeingCustomized)
42   Если (const UMovieGraphNode* Node = Cast<UMovieGraphNode>(CustomizedObject))
44     Если (Node->GetDynamicPropertyDescriptions().IsEmpty())
46       Вызывает DetailBuilder.HideCategory("Properties")
49     Перебор — for (const TPair<FName, UClass*>& HiddenProperty : Node->GetHiddenProperties())
51       Вызывает DetailBuilder.HideProperty(HiddenProperty.Key, HiddenProperty.Value)
58 Если (ObjectsBeingCustomized.Num() > 1)
60   Вызывает DetailBuilder.HideCategory("Properties")
66 Объявляет — IDetailCategoryBuilder& TagsCategory = DetailBuilder.EditCategory("Tags");
67 Вызывает TagsCategory.InitiallyCollapsed(true).SetSortOrder(1000 * ECategoryPriority::Uncommon + 1000)
70 Вызывает DetailBuilder.EditCategory("Naming").SetSortOrder(TagsCategory.GetSortOrder() - 1)
73 Вызывает DetailBuilder.EditCategory("File Output").SetSortOrder(ECategoryPriority::Important)
```

<a id="sym-512832"></a>

## FMovieGraphNodeCustomization::AddTokenAutocompleteWidgetToAllEligibleProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphNodeCustomization.h, строка 79 · function

```
void FMovieGraphNodeCustomization::AddTokenAutocompleteWidgetToAllEligibleProperties(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 79–119

```
81 Объявляет — static const FName MrgTokenAutocompleteMetaDataKey(TEXT("MrgTokenAutocomplete"));
85 Объявляет — TArray<TSharedPtr<IPropertyHandle>> AutocompleteProperties;
86 Объявляет — TArray<FName> CategoryNames;
87 Вызывает DetailBuilder.GetCategoryNames(CategoryNames)
88 Перебор — for (const FName& CategoryName : CategoryNames)
92   Если (CategoryName.ToString().Contains(TEXT("|")))
94     Переходит к следующей итерации — continue;
97   Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(CategoryName);
99   Объявляет — TArray<TSharedRef<IPropertyHandle>> CategoryProperties;
100   Вызывает CategoryBuilder.GetDefaultProperties(CategoryProperties)
102   Перебор — for (const TSharedRef<IPropertyHandle>& CategoryProperty : CategoryProperties)
104     Если (CategoryProperty->HasMetaData(MrgTokenAutocompleteMetaDataKey))
106       Вызывает AutocompleteProperties.Add(CategoryProperty)
112 Перебор — for (const TSharedPtr<IPropertyHandle>& PropertyToModify : AutocompleteProperties)
114   Если (IDetailPropertyRow* PropertyRow = DetailBuilder.EditDefaultProperty(PropertyToModify))
116     Вызывает UE::MovieRenderPipelineEditor::Private::AddTokenAutocompleteToPropertyRow(PropertyRow)
```

<a id="sym-512833"></a>

## FMovieGraphPathTracedRendererNodeCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphPathTracedRendererNodeCustomization.h, строка 17 · function

```
TSharedRef<IDetailCustomization> FMovieGraphPathTracedRendererNodeCustomization::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShared<FMovieGraphPathTracedRendererNodeCustomization>()
```

<a id="sym-512834"></a>

## FMovieGraphPathTracedRendererNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphPathTracedRendererNodeCustomization.h, строка 24 · function

```
void FMovieGraphPathTracedRendererNodeCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

Передаёт управление CustomizeDetails с аргументами *DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-512835"></a>

## FMovieGraphPathTracedRendererNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphPathTracedRendererNodeCustomization.h, строка 29 · function

```
void FMovieGraphPathTracedRendererNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 29–73

```
31 Перебор — for (const TWeakObjectPtr<UMovieGraphPathTracerRenderPassNode>& WeakPathTracerNode : DetailBuilder.GetObjectsOfTypeBeingCustomized<UMovieGraphPathTracerRenderPassNode>())
33   Объявляет — const TAttribute<bool> FrameCountEnabledAttr = TAttribute<bool>::Create([WeakPathTracerNode]() { if (const TStrongObjectPtr<UMovieGraphPathTracerRenderPassNode> PathTracerNodePin = WeakPathTracerNode.Pin()) { return PathTracerNodePin->bOverride_FrameCount > 0; } return false; });
43   Объявляет — const TAttribute<EVisibility> FrameCountVisibleAttr = TAttribute<EVisibility>::Create([WeakPathTracerNode]() { if (const TStrongObjectPtr<UMovieGraphPathTracerRenderPassNode> PathTracerNodePin = WeakPathTracerNode.Pin()) { return (PathTracerNodePin->DenoiserType == EMovieGraphPathTracerDenoiserType::Temporal) ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; });
57   Объявляет — const TSharedRef<IPropertyHandle> FrameCountHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphPathTracerRenderPassNode, FrameCount));
58   Вызывает DetailBuilder.EditDefaultProperty(FrameCountHandle) ->Visibility(FrameCountVisibleAttr) .EditCondition( FrameCountEnabledAttr, FOnBooleanValueChanged::CreateLambda([WeakPathTracerNode](const bool bNewValue) { if (const TStrongObjectPtr<UMovieGraphPathTracerRenderPassNode> PathTracerNodePin = WeakPathTracerNode.Pin()) { FScopedTransaction Transaction(LOCTEXT("FrameCountEditConditionChanged", "Edit Condition Changed")); PathTracerNodePin->Modify(); PathTracerNodePin->bOverride_FrameCount = bNewValue; } }) )
```

<a id="sym-512836"></a>

## FMovieGraphPathTracedRendererNodeCustomization::CustomizeDetails::__anon97c26e880102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphPathTracedRendererNodeCustomization.h, строка 34 · function

```
FMovieGraphPathTracedRendererNodeCustomization::CustomizeDetails::__anon97c26e880102()
```

Лямбда AST · строки 34–41

```
33 Захват лямбды — [WeakPathTracerNode]
35 Если (const TStrongObjectPtr<UMovieGraphPathTracerRenderPassNode> PathTracerNodePin = WeakPathTracerNode.Pin())
37   Возвращает PathTracerNodePin->bOverride_FrameCount > 0
40 Возвращает false
```

<a id="sym-512837"></a>

## FMovieGraphPathTracedRendererNodeCustomization::CustomizeDetails::__anon97c26e880202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphPathTracedRendererNodeCustomization.h, строка 44 · function

```
FMovieGraphPathTracedRendererNodeCustomization::CustomizeDetails::__anon97c26e880202()
```

Лямбда AST · строки 44–51

```
43 Захват лямбды — [WeakPathTracerNode]
45 Если (const TStrongObjectPtr<UMovieGraphPathTracerRenderPassNode> PathTracerNodePin = WeakPathTracerNode.Pin())
47   Возвращает (PathTracerNodePin->DenoiserType == EMovieGraphPathTracerDenoiserType::Temporal) ? EVisibility::Visible : EVisibility::Collapsed
50 Возвращает EVisibility::Collapsed
```

<a id="sym-512838"></a>

## FMovieGraphPathTracedRendererNodeCustomization::CustomizeDetails::__anon97c26e880302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphPathTracedRendererNodeCustomization.h, строка 63 · function

```
FMovieGraphPathTracedRendererNodeCustomization::CustomizeDetails::__anon97c26e880302(const bool bNewValue)
```

Лямбда AST · строки 63–70

```
62 Захват лямбды — [WeakPathTracerNode]
64 Если (const TStrongObjectPtr<UMovieGraphPathTracerRenderPassNode> PathTracerNodePin = WeakPathTracerNode.Pin())
66   Объявляет — FScopedTransaction Transaction(LOCTEXT("FrameCountEditConditionChanged", "Edit Condition Changed"));
67   Вызывает PathTracerNodePin->Modify()
68   Записывает в PathTracerNodePin->bOverride_FrameCount значение bNewValue
```

<a id="sym-512839"></a>

## FMovieGraphPostProcessPassCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphPostProcessPassCustomization.h, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieGraphPostProcessPassCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FMovieGraphPostProcessPassCustomization>()
```

<a id="sym-512840"></a>

## FMovieGraphPostProcessPassCustomization::CustomizeHeader

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphPostProcessPassCustomization.h, строка 25 · function

```
void FMovieGraphPostProcessPassCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 25–39

```
30 Операция — HeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ InStructPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-512841"></a>

## FMovieGraphPostProcessPassCustomization::CustomizeChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphPostProcessPassCustomization.h, строка 41 · function

```
void FMovieGraphPostProcessPassCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 41–65

```
46 Если (!InStructPropertyHandle->IsValidHandle())
48   Завершает вызов без значения
51 Объявляет — uint32 NumChildren;
52 Вызывает InStructPropertyHandle->GetNumChildren(NumChildren)
54 Цикл — for (uint32 Index = 0; Index < NumChildren; ++Index)
56   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = InStructPropertyHandle->GetChildHandle(Index);
57   Объявляет — IDetailPropertyRow& PropertyRow = StructBuilder.AddProperty(ChildHandle.ToSharedRef());
60   Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FMoviePipelinePostProcessPass, Name))
62     Вызывает UE::MovieRenderPipelineEditor::Private::AddTokenAutocompleteToPropertyRow(&PropertyRow)
```

<a id="sym-512842"></a>

## FMovieGraphQuickRenderSettingsCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphQuickRenderSettingsCustomization.h, строка 28 · function

```
TSharedRef<IDetailCustomization> FMovieGraphQuickRenderSettingsCustomization::MakeInstance()
```

AST · строки 28–31

```
30 Возвращает MakeShared<FMovieGraphQuickRenderSettingsCustomization>()
```

<a id="sym-512843"></a>

## FMovieGraphQuickRenderSettingsCustomization::~FMovieGraphQuickRenderSettingsCustomization

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphQuickRenderSettingsCustomization.h, строка 33 · prototype

```
FMovieGraphQuickRenderSettingsCustomization::~FMovieGraphQuickRenderSettingsCustomization()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-512844"></a>

## FMovieGraphQuickRenderSettingsCustomization::PendingDelete

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphQuickRenderSettingsCustomization.h, строка 35 · function

```
void FMovieGraphQuickRenderSettingsCustomization::PendingDelete()
```

AST · строки 35–46

```
40 Вызывает UPackage::PackageSavedWithContextEvent.RemoveAll(this)
42 Если (QuickRenderModeSettings.IsValid())
44   Вызывает QuickRenderModeSettings->OnGraphChangedDelegate.RemoveAll(this)
```

<a id="sym-512845"></a>

## FMovieGraphQuickRenderSettingsCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphQuickRenderSettingsCustomization.h, строка 50 · function

```
void FMovieGraphQuickRenderSettingsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

AST · строки 50–54

```
52 Записывает в DetailBuilder значение InDetailBuilder.Get()
53 Вызывает CustomizeDetails(*InDetailBuilder)
```

<a id="sym-512846"></a>

## FMovieGraphQuickRenderSettingsCustomization::RefreshLayout

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphQuickRenderSettingsCustomization.h, строка 56 · function

```
void FMovieGraphQuickRenderSettingsCustomization::RefreshLayout(const FString &,UPackage *,FObjectPostSaveContext) const
```

AST · строки 56–62

```
58 Вызывает DetailBuilder->ForceRefreshDetails()
61 Вызывает MoviePipeline::RefreshVariableAssignments(QuickRenderModeSettings->GraphPreset.LoadSynchronous(), QuickRenderModeSettings->GraphVariableAssignments, QuickRenderModeSettings.Get())
```

<a id="sym-512847"></a>

## FMovieGraphQuickRenderSettingsCustomization::RefreshLayout

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphQuickRenderSettingsCustomization.h, строка 64 · function

```
void FMovieGraphQuickRenderSettingsCustomization::RefreshLayout() const
```

Передаёт управление DetailBuilder->ForceRefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–68

```
67 Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-512848"></a>

## FMovieGraphQuickRenderSettingsCustomization::UpdateFrameRangePropertyEnableState

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphQuickRenderSettingsCustomization.h, строка 70 · function

```
void FMovieGraphQuickRenderSettingsCustomization::UpdateFrameRangePropertyEnableState() const
```

AST · строки 70–94

```
72 Объявляет — const TAttribute<bool> IsEnabledAttr = TAttribute<bool>::CreateLambda([]() -> bool { const EMovieGraphQuickRenderMode CurrentWindowRenderMode = FMoviePipelineQuickRenderUIState::GetWindowQuickRenderMode(); // Enabling the frame range properties only makes sense for modes that can render more than one frame. const bool bNewEnableState = (CurrentWindowRenderMode == EMovieGraphQuickRenderMode::CurrentSequence) || (CurrentWindowRenderMode == EMovieGraphQuickRenderMode::UseViewportCameraInSequence); return bNewEnableState; });
84 Объявляет — const TSharedRef<IPropertyHandle> FrameRangeTypeProperty = DetailBuilder->GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphQuickRenderModeSettings, FrameRangeType), UMovieGraphQuickRenderModeSettings::StaticClass());
86 Объявляет — const TSharedRef<IPropertyHandle> CustomStartFrameProperty = DetailBuilder->GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphQuickRenderModeSettings, CustomStartFrame), UMovieGraphQuickRenderModeSettings::StaticClass());
88 Объявляет — const TSharedRef<IPropertyHandle> CustomEndFrameProperty = DetailBuilder->GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphQuickRenderModeSettings, CustomEndFrame), UMovieGraphQuickRenderModeSettings::StaticClass());
91 Вызывает DetailBuilder->EditDefaultProperty(FrameRangeTypeProperty)->IsEnabled(IsEnabledAttr)
92 Вызывает DetailBuilder->EditDefaultProperty(CustomStartFrameProperty)->IsEnabled(IsEnabledAttr)
93 Вызывает DetailBuilder->EditDefaultProperty(CustomEndFrameProperty)->IsEnabled(IsEnabledAttr)
```

<a id="sym-512849"></a>

## FMovieGraphQuickRenderSettingsCustomization::UpdateFrameRangePropertyEnableState::__anonaed753f90102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphQuickRenderSettingsCustomization.h, строка 73 · function

```
bool FMovieGraphQuickRenderSettingsCustomization::UpdateFrameRangePropertyEnableState::__anonaed753f90102()
```

Лямбда AST · строки 73–82

```
72 Захват лямбды — []
74 Объявляет — const EMovieGraphQuickRenderMode CurrentWindowRenderMode = FMoviePipelineQuickRenderUIState::GetWindowQuickRenderMode();
77 Объявляет — const bool bNewEnableState = (CurrentWindowRenderMode == EMovieGraphQuickRenderMode::CurrentSequence) || (CurrentWindowRenderMode == EMovieGraphQuickRenderMode::UseViewportCameraInSequence);
81 Возвращает bNewEnableState
```

<a id="sym-512850"></a>

## FMovieGraphQuickRenderSettingsCustomization::AddPostRenderPlayOptionsButton

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphQuickRenderSettingsCustomization.h, строка 97 · function

```
void FMovieGraphQuickRenderSettingsCustomization::AddPostRenderPlayOptionsButton() const
```

AST · строки 97–145

```
99 Объявляет — const TSharedRef<IPropertyHandle> PostRenderBehaviorProperty = DetailBuilder->GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphQuickRenderModeSettings, PostRenderBehavior), UMovieGraphQuickRenderModeSettings::StaticClass());
101 Объявляет — IDetailPropertyRow* PostRenderBehaviorRow = DetailBuilder->EditDefaultProperty(PostRenderBehaviorProperty);
103 Объявляет — TSharedPtr<SWidget> NameWidget;
104 Объявляет — TSharedPtr<SWidget> ValueWidget;
105 Вызывает PostRenderBehaviorRow->GetDefaultWidgets(NameWidget, ValueWidget)
107 Операция — PostRenderBehaviorRow->CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ValueWidget.ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(5.f, 0, 0, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ContentPadding(0) .OnClicked_Lambda([]() { FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "Plugins", "MovieRenderGraphEditorSettings"); return FReply::Handled(); }) .ToolTipText(LOCTEXT("OpenPlaybackPrefs_Tooltip", "Open up the playback preferences which apply to the 'Play Render Output' option.")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("EditorPreferences.TabIcon")) .DesiredSizeOverride(FVector2D(16.f, 16.f)) ] ] ]
```

<a id="sym-512851"></a>

## FMovieGraphQuickRenderSettingsCustomization::AddPostRenderPlayOptionsButton::__anonaed753f90202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphQuickRenderSettingsCustomization.h, строка 131 · function

```
FMovieGraphQuickRenderSettingsCustomization::AddPostRenderPlayOptionsButton::__anonaed753f90202()
```

Лямбда AST · строки 131–135

```
130 Захват лямбды — []
132 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "Plugins", "MovieRenderGraphEditorSettings")
134 Возвращает FReply::Handled()
```

<a id="sym-512852"></a>

## FMovieGraphQuickRenderSettingsCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphQuickRenderSettingsCustomization.h, строка 147 · function

```
void FMovieGraphQuickRenderSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 147–197

```
151 Вызывает UPackage::PackageSavedWithContextEvent.AddSP(this, &FMovieGraphQuickRenderSettingsCustomization::RefreshLayout)
153 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
154 Вызывает InDetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
156 Если (ObjectsBeingCustomized.IsEmpty() || (ObjectsBeingCustomized.Num() > 1))
158   Завершает вызов без значения
161 Записывает в QuickRenderModeSettings значение Cast<UMovieGraphQuickRenderModeSettings>(ObjectsBeingCustomized[0])
162 Если (!QuickRenderModeSettings.IsValid())
164   Завершает вызов без значения
168 Объявляет — const TSharedRef<IPropertyHandle> GraphVariableAssignmentsProperty = InDetailBuilder.GetProperty(TEXT("GraphVariableAssignments"), UMovieGraphQuickRenderModeSettings::StaticClass());
170 Вызывает InDetailBuilder.HideProperty(GraphVariableAssignmentsProperty)
173 Вызывает UpdateFrameRangePropertyEnableState()
176 Вызывает QuickRenderModeSettings->OnGraphChangedDelegate.AddSP(this, &FMovieGraphQuickRenderSettingsCustomization::RefreshLayout)
179 Объявляет — IDetailCategoryBuilder& PrimaryGraphVariablesCategory = InDetailBuilder.EditCategory( "PrimaryGraphVariables", LOCTEXT("PrimaryGraphVariablesCategory", "Primary Graph Variables"));
183 Объявляет — IDetailCategoryBuilder& ConfigurationCategory = InDetailBuilder.EditCategory("Configuration");
184 Объявляет — IDetailCategoryBuilder& QuickRenderCategory = InDetailBuilder.EditCategory("Quick Render");
187 Вызывает PrimaryGraphVariablesCategory.SetCategoryVisibility(false)
188 Вызывает UE::MovieRenderPipelineEditor::Private::AddVariableAssignments(QuickRenderModeSettings->GraphVariableAssignments, PrimaryGraphVariablesCategory, DetailBuilder)
191 Объявляет — int32 SortOrder = 0;
192 Вызывает ConfigurationCategory.SetSortOrder(SortOrder)
193 Вызывает QuickRenderCategory.SetSortOrder(++SortOrder)
194 Вызывает PrimaryGraphVariablesCategory.SetSortOrder(++SortOrder)
196 Вызывает AddPostRenderPlayOptionsButton()
```

<a id="sym-512853"></a>

## FMovieGraphSelectNodeCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphSelectNodeCustomization.h, строка 25 · function

```
TSharedRef<IDetailCustomization> FMovieGraphSelectNodeCustomization::MakeInstance()
```

AST · строки 25–28

```
27 Возвращает MakeShared<FMovieGraphSelectNodeCustomization>()
```

<a id="sym-512854"></a>

## FMovieGraphSelectNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphSelectNodeCustomization.h, строка 32 · function

```
void FMovieGraphSelectNodeCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

Передаёт управление CustomizeDetails с аргументами *DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-512855"></a>

## FMovieGraphSelectNodeCustomization::IsTypeAllowed

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphSelectNodeCustomization.h, строка 37 · function

```
bool FMovieGraphSelectNodeCustomization::IsTypeAllowed(const FEdGraphPinType & PinType) const
```

AST · строки 37–53

```
39 Объявляет — const FName PinCategory = PinType.PinCategory;
42 Возвращает (PinCategory == UMovieGraphSchema::PC_Boolean) || (PinCategory == UMovieGraphSchema::PC_Byte) || (PinCategory == UMovieGraphSchema::PC_Integer) || (PinCategory == UMovieGraphSchema::PC_Int64) || (PinCategory == UMovieGraphSchema::PC_Name) || (PinCategory == UMovieGraphSchema::PC_String) || (PinCategory == UMovieGraphSchema::PC_Text) || (PinCategory == UMovieGraphSchema::PC_Enum) || (PinCategory == UMovieGraphSchema::PC_Class) || (PinCategory == UMovieGraphSchema::PC_SoftClass)
```

<a id="sym-512856"></a>

## FMovieGraphSelectNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphSelectNodeCustomization.h, строка 55 · function

```
void FMovieGraphSelectNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 55–177

```
57 Объявляет — TSharedRef<IPropertyUtilities> PropUtils = DetailBuilder.GetPropertyUtilities();
59 Объявляет — auto GetFilteredVariableTypeTree = [this](TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>>& TypeTree, ETypeTreeFilter TypeTreeFilter) { check(GetDefault<UEdGraphSchema_K2>()); GetDefault<UPropertyBagSchema>()->GetVariableTypeTree(TypeTree, TypeTreeFilter); // Filter items in the tree down to those that are explicitly allowed constexpr bool bForceLoadSubCategoryObject = false; for (int32 Index = 0; Index < TypeTree.Num(); ) { TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>& PinType = TypeTree[Index]; if (!PinType.IsValid()) { return; } if (!IsTypeAllowed(PinType->GetPinType(bForceLoadSubCategoryObject))) { TypeTree.RemoveAt(Index); continue; } for (int32 ChildIndex = 0; ChildIndex < PinType->Children.Num(); ) { TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> Child = PinType->Children[ChildIndex]; if (Child.IsValid()) { if (!IsTypeAllowed(PinType->GetPinType(bForceLoadSubCategoryObject))) { PinType->Children.RemoveAt(ChildIndex); continue; } } ++ChildIndex; } ++Index; } };
98 Перебор — for (TWeakObjectPtr<UMovieGraphSelectNode>& SelectNodeObject : DetailBuilder.GetObjectsOfTypeBeingCustomized<UMovieGraphSelectNode>())
100   Если (!SelectNodeObject.IsValid())
102     Переходит к следующей итерации — continue;
105   Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(FName("General"));
108   Операция — Category.AddCustomRow(LOCTEXT("DataTypeFilterString", "Data Type")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("DataType", "Data Type")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SBox) .Padding(5, 0, 0, 0) [ SNew(SPinTypeSelector, FGetPinTypeTree::CreateLambda(GetFilteredVariableTypeTree)) .TargetPinType_Lambda([SelectNodeObject]() { // The SPinTypeSelector popup might outlive this details view, so the node could be invalid if (!SelectNodeObject.IsValid()) { return FEdGraphPinType(); } constexpr bool bIsBranch = false; constexpr bool bIsWildcard = false; return UMoviePipelineEdGraphNodeBase::GetPinType(SelectNodeObject->GetValueType(), bIsBranch, bIsWildcard, SelectNodeObject->GetValueTypeObject()); }) .OnPinTypeChanged_Lambda([PropUtils, SelectNodeObject](const FEdGraphPinType& InPinType) { // The SPinTypeSelector popup might outlive this details view, so the node could be invalid if (SelectNodeObject.IsValid()) { SelectNodeObject->SetDataType(UMoviePipelineEdGraphNodeBase::GetValueTypeFromPinType(InPinType), InPinType.PinSubCategoryObject.Get()); // Need the ForceRefresh to make sure the details panel refreshes immediately after the data type change. // Can result in a crash without it. PropUtils->ForceRefresh(); } }) .Schema(GetDefault<UPropertyBagSchema>()) .bAllowArrays(false) .TypeTreeFilter(ETypeTreeFilter::None) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
152   Объявляет — const TSharedRef<IPropertyHandle> SelectOptions = DetailBuilder.GetProperty("SelectOptions");
153   Объявляет — const TSharedRef<IPropertyHandle> SelectedOption = DetailBuilder.GetProperty("SelectedOption");
156   Если (SelectOptions->IsValidHandle() && SelectedOption->IsValidHandle())
158     Если (const TSharedPtr<IPropertyHandle> ContainerProperty = SelectOptions->GetChildHandle("MultiValueContainer"))
160       Если (const TSharedPtr<IPropertyHandle> ValuesProperty = ContainerProperty->GetChildHandle("Values"))
162         Вызывает Category.AddProperty(ValuesProperty)
163         Вызывает SelectOptions->MarkHiddenByCustomization()
167     Если (const TSharedPtr<IPropertyHandle> ContainerProperty = SelectedOption->GetChildHandle("MultiValueContainer"))
169       Если (const TSharedPtr<IPropertyHandle> ValuesProperty = ContainerProperty->GetChildHandle("Values"))
171         Вызывает Category.AddProperty(ValuesProperty)
172         Вызывает SelectedOption->MarkHiddenByCustomization()
```

<a id="sym-512857"></a>

## FMovieGraphSelectNodeCustomization::CustomizeDetails::__anon82df22b10102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphSelectNodeCustomization.h, строка 60 · function

```
FMovieGraphSelectNodeCustomization::CustomizeDetails::__anon82df22b10102(TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>>& TypeTree, ETypeTreeFilter TypeTreeFilter)
```

Лямбда AST · строки 60–96

```
59 Захват лямбды — [this]
61 Вызывает check(GetDefault<UEdGraphSchema_K2>())
62 Вызывает GetDefault<UPropertyBagSchema>()->GetVariableTypeTree(TypeTree, TypeTreeFilter)
65 Объявляет — constexpr bool bForceLoadSubCategoryObject = false;
66 Цикл — for (int32 Index = 0; Index < TypeTree.Num(); )
68   Объявляет — TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>& PinType = TypeTree[Index];
69   Если (!PinType.IsValid())
71     Завершает вызов без значения
74   Если (!IsTypeAllowed(PinType->GetPinType(bForceLoadSubCategoryObject)))
76     Вызывает TypeTree.RemoveAt(Index)
77     Переходит к следующей итерации — continue;
80   Цикл — for (int32 ChildIndex = 0; ChildIndex < PinType->Children.Num(); )
82     Объявляет — TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo> Child = PinType->Children[ChildIndex];
83     Если (Child.IsValid())
85       Если (!IsTypeAllowed(PinType->GetPinType(bForceLoadSubCategoryObject)))
87         Вызывает PinType->Children.RemoveAt(ChildIndex)
88         Переходит к следующей итерации — continue;
91     Операция — ++ChildIndex
94   Операция — ++Index
```

<a id="sym-512858"></a>

## FMovieGraphSelectNodeCustomization::CustomizeDetails::__anon82df22b10202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphSelectNodeCustomization.h, строка 122 · function

```
FMovieGraphSelectNodeCustomization::CustomizeDetails::__anon82df22b10202()
```

Лямбда AST · строки 122–132

```
121 Захват лямбды — [SelectNodeObject]
124 Если (!SelectNodeObject.IsValid())
126   Возвращает FEdGraphPinType()
129 Объявляет — constexpr bool bIsBranch = false;
130 Объявляет — constexpr bool bIsWildcard = false;
131 Возвращает UMoviePipelineEdGraphNodeBase::GetPinType(SelectNodeObject->GetValueType(), bIsBranch, bIsWildcard, SelectNodeObject->GetValueTypeObject())
```

<a id="sym-512859"></a>

## FMovieGraphSelectNodeCustomization::CustomizeDetails::__anon82df22b10302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphSelectNodeCustomization.h, строка 134 · function

```
FMovieGraphSelectNodeCustomization::CustomizeDetails::__anon82df22b10302(const FEdGraphPinType& InPinType)
```

Лямбда AST · строки 134–144

```
133 Захват лямбды — [PropUtils, SelectNodeObject]
136 Если (SelectNodeObject.IsValid())
138   Вызывает SelectNodeObject->SetDataType(UMoviePipelineEdGraphNodeBase::GetValueTypeFromPinType(InPinType), InPinType.PinSubCategoryObject.Get())
142   Вызывает PropUtils->ForceRefresh()
```

<a id="sym-512860"></a>

## FMovieGraphSetCVarValueNodeCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphSetCVarValueNodeCustomization.h, строка 20 · function

```
TSharedRef<IDetailCustomization> FMovieGraphSetCVarValueNodeCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FMovieGraphSetCVarValueNodeCustomization>()
```

<a id="sym-512861"></a>

## FMovieGraphSetCVarValueNodeCustomization::GetConsoleVariableText

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphSetCVarValueNodeCustomization.h, строка 26 · function

```
FText FMovieGraphSetCVarValueNodeCustomization::GetConsoleVariableText(TSharedRef<IPropertyHandle> PropertyHandle) const
```

AST · строки 26–35

```
28 Объявляет — FString Value;
29 Если (PropertyHandle->IsValidHandle() && (PropertyHandle->GetValue(Value) != FPropertyAccess::Fail))
31   Возвращает FText::FromString(Value)
34 Возвращает FText()
```

<a id="sym-512862"></a>

## FMovieGraphSetCVarValueNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphSetCVarValueNodeCustomization.h, строка 38 · function

```
void FMovieGraphSetCVarValueNodeCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

Передаёт управление CustomizeDetails с аргументами *DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-512863"></a>

## FMovieGraphSetCVarValueNodeCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphSetCVarValueNodeCustomization.h, строка 43 · function

```
void FMovieGraphSetCVarValueNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 43–88

```
45 Перебор — for (TWeakObjectPtr<UMovieGraphSetCVarValueNode>& SetCVarValueNode : DetailBuilder.GetObjectsOfTypeBeingCustomized<UMovieGraphSetCVarValueNode>())
47   Если (!SetCVarValueNode.IsValid())
49     Переходит к следующей итерации — continue;
52   Объявляет — TSharedRef<IPropertyHandle> CVarNameProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieGraphSetCVarValueNode, Name));
55   Объявляет — IDetailPropertyRow* CVarNameRow = DetailBuilder.EditDefaultProperty(CVarNameProperty);
56   Операция — CVarNameRow->CustomWidget(true) .NameContent() [ CVarNameProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SConsoleVariablesEditorCustomConsoleInputBox) .Font(DetailBuilder.GetDetailFont()) .Text(this, &FMovieGraphSetCVarValueNodeCustomization::GetConsoleVariableText, CVarNameProperty) .HideOnFocusLost(false) .CommitOnFocusLost(true) .ClearOnCommit(false) .HintText(LOCTEXT("ConsoleVariableInputHintText", "Enter Console Variable")) .OnTextChanged_Lambda([this, CVarNameProperty](const FText& NewText) { if (CVarNameProperty->IsValidHandle()) { // Note that the change is marked as Interactive so the graph is not forced to refresh for every character typed CVarNameProperty->SetValue(NewText.ToString(), EPropertyValueSetFlags::InteractiveChange); } }) .OnTextCommitted_Lambda([this, CVarNameProperty](const FText& NewText) { // Committing the text will trigger the graph to update if (CVarNameProperty->IsValidHandle()) { CVarNameProperty->SetValue(NewText.ToString()); } }) ]
```

<a id="sym-512864"></a>

## FMovieGraphSetCVarValueNodeCustomization::CustomizeDetails::__anon52d869660102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphSetCVarValueNodeCustomization.h, строка 71 · function

```
FMovieGraphSetCVarValueNodeCustomization::CustomizeDetails::__anon52d869660102(const FText& NewText)
```

Лямбда AST · строки 71–77

```
70 Захват лямбды — [this, CVarNameProperty]
72 Если (CVarNameProperty->IsValidHandle())
75   Вызывает CVarNameProperty->SetValue(NewText.ToString(), EPropertyValueSetFlags::InteractiveChange)
```

<a id="sym-512865"></a>

## FMovieGraphSetCVarValueNodeCustomization::CustomizeDetails::__anon52d869660202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphSetCVarValueNodeCustomization.h, строка 79 · function

```
FMovieGraphSetCVarValueNodeCustomization::CustomizeDetails::__anon52d869660202(const FText& NewText)
```

Лямбда AST · строки 79–85

```
78 Захват лямбды — [this, CVarNameProperty]
81 Если (CVarNameProperty->IsValidHandle())
83   Вызывает CVarNameProperty->SetValue(NewText.ToString())
```

<a id="sym-512866"></a>

## FMovieGraphShowFlagsCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphShowFlagsCustomization.h, строка 23 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieGraphShowFlagsCustomization::MakeInstance()
```

AST · строки 23–26

```
25 Возвращает MakeShared<FMovieGraphShowFlagsCustomization>()
```

<a id="sym-512867"></a>

## FMovieGraphShowFlagsCustomization::CustomizeHeader

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphShowFlagsCustomization.h, строка 30 · function

```
void FMovieGraphShowFlagsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-512868"></a>

## FMovieGraphShowFlagsCustomization::CustomizeChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphShowFlagsCustomization.h, строка 32 · function

```
void FMovieGraphShowFlagsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 32–177

```
34 Объявляет — static const TMap<EShowFlagGroup, FText> GroupNames = { {SFG_Normal, LOCTEXT("GraphNormalSF", "Normal")}, {SFG_PostProcess, LOCTEXT("GraphPostProcessSF", "Post Processing")}, {SFG_LightTypes, LOCTEXT("GraphLightTypesSF", "Light Types")}, {SFG_LightingComponents, LOCTEXT("GraphLightingComponentsSF", "Lighting Components")}, {SFG_LightingFeatures, LOCTEXT("GraphLightingFeaturesSF", "Lighting Features")}, {SFG_Lumen, LOCTEXT("GraphLumenSF", "Lumen")}, {SFG_MegaLights, LOCTEXT("GraphMegaLightsSF", "MegaLights")}, {SFG_Nanite, LOCTEXT("GraphNaniteSF", "Nanite")}, {SFG_Developer, LOCTEXT("GraphDeveloperSF", "Developer")}, {SFG_Visualize, LOCTEXT("GraphVisualizeSF", "Visualize")}, {SFG_Advanced, LOCTEXT("GraphAdvancedSF", "Advanced")} };
50 Объявляет — static const TMap<EShowFlagGroup, TArray<FName>> ExcludedShowFlagsByGroup = { // Renderer nodes already expose a "Disable Tone Curve" property, so the equivalent show flag is redundant { SFG_PostProcess, { FName(TEXT("ToneCurve")) } } };
58 Вызывает check(PropertyHandle->IsValidHandle())
60 Объявляет — TArray<UObject*> OuterObjects;
61 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
64 Если (UMovieGraphImagePassBaseNode* ImagePassBaseNode = Cast<UMovieGraphImagePassBaseNode>(OuterObjects[0]))
66   Если (!ImagePassBaseNode->GetAllowsShowFlagsCustomization())
68     Завершает вызов без значения
72 Объявляет — const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(PropertyHandle->GetProperty());
73 Объявляет — UMovieGraphShowFlags* ShowFlagObject = Cast<UMovieGraphShowFlags>( ObjectProperty->GetObjectPropertyValue(ObjectProperty->ContainerPtrToValuePtr<void>(OuterObjects[0])));
76 Объявляет — const UClass* NodeClass = OuterObjects[0]->GetClass();
79 Объявляет — TMap<EShowFlagGroup, TArray<FShowFlagData>> GroupedShowFlags;
80 Перебор — for (FShowFlagData& ShowFlag : GetShowFlagMenuItems())
84   Если ((NodeClass == UMovieGraphPathTracerRenderPassNode::StaticClass()) && (ShowFlag.Group == SFG_LightingComponents))
86     Переходит к следующей итерации — continue;
89   Объявляет — TArray<FShowFlagData>& GroupShowFlags = GroupedShowFlags.FindOrAdd(ShowFlag.Group);
90   Вызывает GroupShowFlags.Add(MoveTemp(ShowFlag))
94 Перебор — for (const TTuple<EShowFlagGroup, FText>& ShowFlagGroup : GroupNames)
96   Объявляет — const EShowFlagGroup& Group = ShowFlagGroup.Key;
97   Объявляет — const FText& GroupName = ShowFlagGroup.Value;
99   Объявляет — const TArray<FShowFlagData>* ShowFlags = GroupedShowFlags.Find(Group);
100   Если (!ShowFlags)
102     Переходит к следующей итерации — continue;
105   Объявляет — IDetailGroup& FlagGroup = ChildBuilder.AddGroup(FName(GroupName.ToString()), GroupName);
107   Перебор — for (const FShowFlagData& ShowFlag : *ShowFlags)
110     Объявляет — const TArray<FName>* ExcludedShowFlagsForGroup = ExcludedShowFlagsByGroup.Find(ShowFlag.Group);
111     Если (ExcludedShowFlagsForGroup && ExcludedShowFlagsForGroup->Contains(ShowFlag.ShowFlagName))
113       Переходит к следующей итерации — continue;
116     Объявляет — const uint32 ShowFlagIndex = ShowFlag.EngineShowFlagIndex;
119     Объявляет — const FText ShowFlagText = FText::FromName(ShowFlag.ShowFlagName);
122     Объявляет — FIsResetToDefaultVisible IsResetVisible = FIsResetToDefaultVisible::CreateSPLambda(this, [ShowFlagObject, ShowFlagIndex](TSharedPtr<IPropertyHandle> InChildHandle) { return !ShowFlagObject->IsShowFlagSetToDefaultValue(ShowFlagIndex); });
126     Объявляет — FResetToDefaultHandler ResetHandler = FResetToDefaultHandler::CreateSPLambda(this, [ShowFlagObject, ShowFlagIndex](TSharedPtr<IPropertyHandle> InChildHandle) { const FScopedTransaction Transaction(LOCTEXT("Transaction_ResetShowFlagValue", "Reset to Default")); ShowFlagObject->RevertShowFlagToDefaultValue(ShowFlagIndex); });
131     Объявляет — FResetToDefaultOverride ResetOverride = FResetToDefaultOverride::Create(IsResetVisible, ResetHandler);
133     Операция — FlagGroup.AddWidgetRow() .PropertyHandleList({PropertyHandle}) .OverrideResetToDefault(ResetOverride) .EditCondition( TAttribute<bool>::Create([ShowFlagObject, ShowFlagIndex]() { return ShowFlagObject->IsShowFlagOverridden(ShowFlagIndex); }), FOnBooleanValueChanged::CreateSPLambda(this, [ShowFlagObject, ShowFlagIndex](bool NewValue) { const FScopedTransaction Transaction(LOCTEXT("Transaction_EditShowFlagOverrideState", "Edit Show Flag Override State")); ShowFlagObject->SetShowFlagOverridden(ShowFlagIndex, NewValue); }) ) .FilterString(ShowFlagText) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ShowFlagText) .Font(CustomizationUtils.GetRegularFont()) ] ] .ValueContent() [ SNew(SCheckBox) .IsChecked_Lambda([ShowFlagObject, ShowFlagIndex]() { return ShowFlagObject->IsShowFlagEnabled(ShowFlagIndex) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([ShowFlagObject, ShowFlagIndex](const ECheckBoxState NewState) { const FScopedTransaction Transaction(LOCTEXT("Transaction_EditShowFlagEnableState", "Edit Show Flag Enable State")); const bool bIsUsed = (NewState == ECheckBoxState::Checked); ShowFlagObject->SetShowFlagEnabled(ShowFlagIndex, bIsUsed); }) ]
```

<a id="sym-512869"></a>

## FMovieGraphShowFlagsCustomization::CustomizeChildren::__anonc51904190102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphShowFlagsCustomization.h, строка 123 · function

```
FMovieGraphShowFlagsCustomization::CustomizeChildren::__anonc51904190102(TSharedPtr<IPropertyHandle> InChildHandle)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [ShowFlagObject, ShowFlagIndex]
124 Возвращает !ShowFlagObject->IsShowFlagSetToDefaultValue(ShowFlagIndex)
```

<a id="sym-512870"></a>

## FMovieGraphShowFlagsCustomization::CustomizeChildren::__anonc51904190202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphShowFlagsCustomization.h, строка 127 · function

```
FMovieGraphShowFlagsCustomization::CustomizeChildren::__anonc51904190202(TSharedPtr<IPropertyHandle> InChildHandle)
```

Лямбда AST · строки 127–130

```
126 Захват лямбды — [ShowFlagObject, ShowFlagIndex]
128 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Transaction_ResetShowFlagValue", "Reset to Default"));
129 Вызывает ShowFlagObject->RevertShowFlagToDefaultValue(ShowFlagIndex)
```

<a id="sym-512871"></a>

## FMovieGraphShowFlagsCustomization::CustomizeChildren::__anonc51904190302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphShowFlagsCustomization.h, строка 138 · function

```
FMovieGraphShowFlagsCustomization::CustomizeChildren::__anonc51904190302()
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [ShowFlagObject, ShowFlagIndex]
139 Возвращает ShowFlagObject->IsShowFlagOverridden(ShowFlagIndex)
```

<a id="sym-512872"></a>

## FMovieGraphShowFlagsCustomization::CustomizeChildren::__anonc51904190402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphShowFlagsCustomization.h, строка 142 · function

```
FMovieGraphShowFlagsCustomization::CustomizeChildren::__anonc51904190402(bool NewValue)
```

Лямбда AST · строки 142–145

```
141 Захват лямбды — [ShowFlagObject, ShowFlagIndex]
143 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Transaction_EditShowFlagOverrideState", "Edit Show Flag Override State"));
144 Вызывает ShowFlagObject->SetShowFlagOverridden(ShowFlagIndex, NewValue)
```

<a id="sym-512873"></a>

## FMovieGraphShowFlagsCustomization::CustomizeChildren::__anonc51904190502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphShowFlagsCustomization.h, строка 163 · function

```
FMovieGraphShowFlagsCustomization::CustomizeChildren::__anonc51904190502()
```

Лямбда AST · строки 163–166

```
162 Захват лямбды — [ShowFlagObject, ShowFlagIndex]
164 Возвращает ShowFlagObject->IsShowFlagEnabled(ShowFlagIndex) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-512874"></a>

## FMovieGraphShowFlagsCustomization::CustomizeChildren::__anonc51904190602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphShowFlagsCustomization.h, строка 168 · function

```
FMovieGraphShowFlagsCustomization::CustomizeChildren::__anonc51904190602(const ECheckBoxState NewState)
```

Лямбда AST · строки 168–173

```
167 Захват лямбды — [ShowFlagObject, ShowFlagIndex]
169 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Transaction_EditShowFlagEnableState", "Edit Show Flag Enable State"));
171 Объявляет — const bool bIsUsed = (NewState == ECheckBoxState::Checked);
172 Вызывает ShowFlagObject->SetShowFlagEnabled(ShowFlagIndex, bIsUsed)
```

<a id="sym-512875"></a>

## FMovieGraphVersioningSettingsCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphVersioningSettingsCustomization.h, строка 19 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieGraphVersioningSettingsCustomization::MakeInstance()
```

AST · строки 19–22

```
21 Возвращает MakeShared<FMovieGraphVersioningSettingsCustomization>()
```

<a id="sym-512876"></a>

## FMovieGraphVersioningSettingsCustomization::CustomizeHeader

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphVersioningSettingsCustomization.h, строка 27 · function

```
void FMovieGraphVersioningSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 27–98

```
31 Объявляет — const TSharedRef<IPropertyHandle> AutoVersioningProp = InStructPropertyHandle->GetChildHandle( GET_MEMBER_NAME_CHECKED(FMovieGraphVersioningSettings, bAutoVersioning)).ToSharedRef();
34 Объявляет — const TSharedRef<IPropertyHandle> VersionNumberProp = InStructPropertyHandle->GetChildHandle( GET_MEMBER_NAME_CHECKED(FMovieGraphVersioningSettings, VersionNumber)).ToSharedRef();
37 Операция — HeaderRow .FilterString(VersionNumberProp->GetPropertyDisplayName()) .NameContent() [ // Show "Version Number" as the row name VersionNumberProp->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 2, 8, 2) .HAlign(HAlign_Fill) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([AutoVersioningProp]() { bool bAutoVersioning = false; AutoVersioningProp->GetValue(bAutoVersioning); return bAutoVersioning; }) +SWidgetSwitcher::Slot() [ VersionNumberProp->CreatePropertyValueWidget() ] +SWidgetSwitcher::Slot() [ SNew(SEditableTextBox) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SetByRender", "Set By Render")) .IsEnabled(false) ] ] + SHorizontalBox::Slot() .Padding(0, 2, 8, 2) .AutoWidth() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(8, 0) .AutoWidth() [ AutoVersioningProp->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(0) .AutoWidth() [ AutoVersioningProp->CreatePropertyNameWidget() ] ] ]
```

<a id="sym-512877"></a>

## FMovieGraphVersioningSettingsCustomization::CustomizeHeader::__anon7bf619200102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphVersioningSettingsCustomization.h, строка 55 · function

```
FMovieGraphVersioningSettingsCustomization::CustomizeHeader::__anon7bf619200102()
```

Лямбда AST · строки 55–60

```
54 Захват лямбды — [AutoVersioningProp]
56 Объявляет — bool bAutoVersioning = false;
57 Вызывает AutoVersioningProp->GetValue(bAutoVersioning)
59 Возвращает bAutoVersioning
```

<a id="sym-512878"></a>

## FMovieGraphVersioningSettingsCustomization::CustomizeChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/Graph/MovieGraphVersioningSettingsCustomization.h, строка 101 · function

```
void FMovieGraphVersioningSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 101–103

```
103 Пустое тело функции.
```

<a id="sym-512879"></a>

## AddToggleButtonRow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 64 · function

```
void AddToggleButtonRow(IDetailCategoryBuilder & InCategory,UMoviePipelineBasicConfig * InConfig,const FText & InFilterText,const FText & InRowLabel,TArrayView<const FToggleButtonDef> InButtons,TFunction<bool ()> InGetRowOverride={},TFunction<void (bool)> InSetRowOverride={})
```

AST · строки 64–151

```
73 Объявляет — const bool bHasRowOverride = !!InGetRowOverride;
76 Объявляет — TAttribute<bool> RowEnabled = bHasRowOverride ? TAttribute<bool>::CreateLambda([InGetRowOverride]() { return InGetRowOverride(); }) : TAttribute<bool>(true);
80 Объявляет — TSharedRef<SHorizontalBox> ButtonBox = SNew(SHorizontalBox);
81 Перебор — for (const FToggleButtonDef& Button : InButtons)
83   Объявляет — bool* BoolPtr = Button.Value;
84   Объявляет — TFunction<bool()> CanUncheck = Button.CanUncheck;
85   Операция — ButtonBox->AddSlot() .AutoWidth() .Padding(0, 0, 5, 0) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .IsEnabled(RowEnabled) .IsChecked_Lambda([BoolPtr]() { return *BoolPtr ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([InConfig, BoolPtr, CanUncheck](ECheckBoxState NewState) { if (NewState == ECheckBoxState::Unchecked && CanUncheck && !CanUncheck()) { return; } InConfig->Modify(); *BoolPtr = (NewState == ECheckBoxState::Checked); }) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(Button.Label) ] ]
113 Операция — InCategory.AddCustomRow(InFilterText) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(-2, 0, 2, 0) [ // Single override toggle for the whole row — visible in shot mode only. SNew(SCheckBox) .Visibility(bHasRowOverride ? EVisibility::Visible : EVisibility::Collapsed) .IsChecked_Lambda([bHasRowOverride, InGetRowOverride]() { return (bHasRowOverride && InGetRowOverride()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([InConfig, bHasRowOverride, InSetRowOverride](ECheckBoxState NewState) { if (bHasRowOverride) { InConfig->Modify(); InSetRowOverride(NewState == ECheckBoxState::Checked); } }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InRowLabel) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(RowEnabled) ] ] .ValueContent() [ ButtonBox ]
```

<a id="sym-512880"></a>

## AddToggleButtonRow::__anon8b53c96e0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 77 · function

```
AddToggleButtonRow::__anon8b53c96e0102()
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [InGetRowOverride]
77 Возвращает InGetRowOverride()
```

<a id="sym-512881"></a>

## AddToggleButtonRow::__anon8b53c96e0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 93 · function

```
AddToggleButtonRow::__anon8b53c96e0202()
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [BoolPtr]
94 Возвращает *BoolPtr ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-512882"></a>

## AddToggleButtonRow::__anon8b53c96e0302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 97 · function

```
AddToggleButtonRow::__anon8b53c96e0302(ECheckBoxState NewState)
```

Лямбда AST · строки 97–104

```
96 Захват лямбды — [InConfig, BoolPtr, CanUncheck]
98 Если (NewState == ECheckBoxState::Unchecked && CanUncheck && !CanUncheck())
100   Завершает вызов без значения
102 Вызывает InConfig->Modify()
103 Записывает в *BoolPtr значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-512883"></a>

## AddToggleButtonRow::__anon8b53c96e0402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 126 · function

```
AddToggleButtonRow::__anon8b53c96e0402()
```

Лямбда AST · строки 126–129

```
125 Захват лямбды — [bHasRowOverride, InGetRowOverride]
127 Возвращает (bHasRowOverride && InGetRowOverride()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-512884"></a>

## AddToggleButtonRow::__anon8b53c96e0502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 131 · function

```
AddToggleButtonRow::__anon8b53c96e0502(ECheckBoxState NewState)
```

Лямбда AST · строки 131–137

```
130 Захват лямбды — [InConfig, bHasRowOverride, InSetRowOverride]
132 Если (bHasRowOverride)
134   Вызывает InConfig->Modify()
135   Вызывает InSetRowOverride(NewState == ECheckBoxState::Checked)
```

<a id="sym-512885"></a>

## OptionallyAddShotInlineEditCondition

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 157 · function

```
void OptionallyAddShotInlineEditCondition(IDetailPropertyRow * InRow,UMoviePipelineBasicConfig * InConfig,const bool bIsShot,TFunction<bool ()> InGetFlag,TFunction<void (bool)> InSetFlag)
```

AST · строки 157–180

```
164 Если (!bIsShot || !InRow)
166   Завершает вызов без значения
169 Вызывает InRow->EditCondition( TAttribute<bool>::CreateLambda([InGetFlag]() -> bool { return InGetFlag(); }), FOnBooleanValueChanged::CreateLambda([InConfig, InSetFlag](const bool bNew) { InConfig->Modify(); InSetFlag(bNew); }) )
```

<a id="sym-512886"></a>

## OptionallyAddShotInlineEditCondition::__anon8b53c96e0602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 171 · function

```
bool OptionallyAddShotInlineEditCondition::__anon8b53c96e0602()
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [InGetFlag]
172 Возвращает InGetFlag()
```

<a id="sym-512887"></a>

## OptionallyAddShotInlineEditCondition::__anon8b53c96e0702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 175 · function

```
OptionallyAddShotInlineEditCondition::__anon8b53c96e0702(const bool bNew)
```

Лямбда AST · строки 175–178

```
174 Захват лямбды — [InConfig, InSetFlag]
176 Вызывает InConfig->Modify()
177 Вызывает InSetFlag(bNew)
```

<a id="sym-512888"></a>

## FJobDetailsCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 182 · function

```
TSharedRef<IDetailCustomization> FJobDetailsCustomization::MakeInstance()
```

AST · строки 182–185

```
184 Возвращает MakeShared<FJobDetailsCustomization>()
```

<a id="sym-512889"></a>

## FJobDetailsCustomization::PendingDelete

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 187 · function

```
void FJobDetailsCustomization::PendingDelete()
```

AST · строки 187–204

```
192 Вызывает UPackage::PackageSavedWithContextEvent.RemoveAll(this)
194 Если (SelectedJob.IsValid())
196   Вызывает SelectedJob->OnJobGraphPresetChanged.RemoveAll(this)
197   Вызывает SelectedJob->OnJobConfigModeChanged.RemoveAll(this)
200 Если (SelectedShot.IsValid())
202   Вызывает SelectedShot->OnShotGraphPresetChanged.RemoveAll(this)
```

<a id="sym-512890"></a>

## FJobDetailsCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 206 · function

```
void FJobDetailsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

AST · строки 206–210

```
208 Записывает в DetailBuilder значение InDetailBuilder.Get()
209 Вызывает CustomizeDetails(*InDetailBuilder)
```

<a id="sym-512891"></a>

## FJobDetailsCustomization::RefreshLayout

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 212 · function

```
void FJobDetailsCustomization::RefreshLayout(const FString &,UPackage *,FObjectPostSaveContext) const
```

AST · строки 212–215

```
214 Если (DetailBuilder)
214   Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-512892"></a>

## FJobDetailsCustomization::RefreshLayout

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 217 · function

```
void FJobDetailsCustomization::RefreshLayout(UMoviePipelineExecutorShot *,UMovieGraphConfig *) const
```

AST · строки 217–220

```
219 Если (DetailBuilder)
219   Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-512893"></a>

## FJobDetailsCustomization::RefreshLayout

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 222 · function

```
void FJobDetailsCustomization::RefreshLayout(UMoviePipelineExecutorJob *,UMovieGraphConfig *) const
```

AST · строки 222–225

```
224 Если (DetailBuilder)
224   Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-512894"></a>

## FJobDetailsCustomization::RefreshLayout

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 227 · function

```
void FJobDetailsCustomization::RefreshLayout(UMoviePipelineExecutorJob *,EMoviePipelineConfigMode) const
```

AST · строки 227–230

```
229 Если (DetailBuilder)
229   Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-512895"></a>

## FJobDetailsCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 232 · function

```
void FJobDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 232–392

```
234 Записывает в DetailBuilder значение &InDetailBuilder
238 Вызывает UPackage::PackageSavedWithContextEvent.AddSP(this, &FJobDetailsCustomization::RefreshLayout)
240 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
241 Вызывает InDetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
243 Объявляет — TArray<UMoviePipelineExecutorJob*> SelectedJobs;
244 Объявляет — TArray<UMoviePipelineExecutorShot*> SelectedShots;
246 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : ObjectsBeingCustomized)
248   Если (UMoviePipelineExecutorJob* SelectedJobTemp = Cast<UMoviePipelineExecutorJob>(SelectedObject.Get()))
250     Вызывает SelectedJobs.Add(SelectedJobTemp)
252   Иначе
252     Если (UMoviePipelineExecutorShot* SelectedShotTemp = Cast<UMoviePipelineExecutorShot>(SelectedObject.Get()))
254       Вызывает SelectedShots.Add(SelectedShotTemp)
259 Объявляет — const TSharedRef<IPropertyHandle> JobAssignmentsProperty = InDetailBuilder.GetProperty(TEXT("GraphVariableAssignments"), UMoviePipelineExecutorJob::StaticClass());
261 Объявляет — const TSharedRef<IPropertyHandle> ShotAssignmentsProperty = InDetailBuilder.GetProperty(TEXT("GraphVariableAssignments"), UMoviePipelineExecutorShot::StaticClass());
263 Объявляет — const TSharedRef<IPropertyHandle> ShotPrimaryGraphAssignmentsProperty = InDetailBuilder.GetProperty(TEXT("PrimaryGraphVariableAssignments"), UMoviePipelineExecutorShot::StaticClass());
265 Вызывает InDetailBuilder.HideProperty(JobAssignmentsProperty)
266 Вызывает InDetailBuilder.HideProperty(ShotAssignmentsProperty)
267 Вызывает InDetailBuilder.HideProperty(ShotPrimaryGraphAssignmentsProperty)
268 Вызывает InDetailBuilder.HideProperty( InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMoviePipelineExecutorJob, JobName)))
270 Вызывает InDetailBuilder.HideProperty( InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMoviePipelineExecutorJob, Sequence)))
274 Объявляет — const bool bIsPrimaryJob = (SelectedJobs.Num() == 1) && SelectedShots.IsEmpty();
275 Объявляет — const bool bIsShot = (SelectedShots.Num() == 1) && SelectedJobs.IsEmpty();
276 Если (!bIsPrimaryJob && !bIsShot)
278   Завершает вызов без значения
282 Если (bIsShot)
284   Записывает в SelectedShot значение SelectedShots[0]
285   Вызывает SelectedShot->OnShotGraphPresetChanged.AddSP(this, &FJobDetailsCustomization::RefreshLayout)
288   Если (UMoviePipelineExecutorJob* PrimaryJob = SelectedShot->GetTypedOuter<UMoviePipelineExecutorJob>())
290     Записывает в SelectedJob значение PrimaryJob
291     Вызывает SelectedJob->OnJobGraphPresetChanged.AddSP(this, &FJobDetailsCustomization::RefreshLayout)
292     Вызывает SelectedJob->OnJobConfigModeChanged.AddSP(this, &FJobDetailsCustomization::RefreshLayout)
295 Иначе
297   Записывает в SelectedJob значение SelectedJobs[0]
298   Вызывает SelectedJob->OnJobGraphPresetChanged.AddSP(this, &FJobDetailsCustomization::RefreshLayout)
299   Вызывает SelectedJob->OnJobConfigModeChanged.AddSP(this, &FJobDetailsCustomization::RefreshLayout)
303 Объявляет — UMoviePipelineBasicConfig* BasicConfig = nullptr;
304 Если (SelectedJob.IsValid() && SelectedJob->IsUsingBasicConfiguration())
306   Записывает в BasicConfig значение SelectedJob->GetBasicConfig()
310 Объявляет — IDetailCategoryBuilder& PrimaryGraphVariablesCategory = InDetailBuilder.EditCategory( "PrimaryGraphVariables", LOCTEXT("PrimaryGraphVariablesCategory", "Primary Graph Variables"));
312 Объявляет — IDetailCategoryBuilder& PrimaryGraphVariablesShotOverridesCategory = InDetailBuilder.EditCategory( "PrimaryGraphVariablesShotOverrides", LOCTEXT("PrimaryGraphVariablesShotOverridesCategory", "Primary Graph Variables (shot overrides)"));
314 Объявляет — IDetailCategoryBuilder& ShotGraphVariablesCategory = InDetailBuilder.EditCategory( "ShotGraphVariables", LOCTEXT("ShotGraphVariablesCategory", "Shot Graph Variables"));
318 Вызывает PrimaryGraphVariablesCategory.SetCategoryVisibility(false)
319 Вызывает PrimaryGraphVariablesShotOverridesCategory.SetCategoryVisibility(false)
320 Вызывает ShotGraphVariablesCategory.SetCategoryVisibility(false)
322 Объявляет — const bool bIsGraphMode = SelectedJob.IsValid() && SelectedJob->IsUsingGraphConfiguration();
323 Если (bIsGraphMode)
325   Если (bIsShot)
327     Вызывает UE::MovieRenderPipelineEditor::Private::AddVariableAssignments(SelectedShot->GetGraphVariableAssignments(), ShotGraphVariablesCategory, DetailBuilder)
328     Вызывает UE::MovieRenderPipelineEditor::Private::AddVariableAssignments(SelectedShot->GetPrimaryGraphVariableAssignments(), PrimaryGraphVariablesShotOverridesCategory, DetailBuilder)
330   Иначе
332     Вызывает UE::MovieRenderPipelineEditor::Private::AddVariableAssignments(SelectedJob->GetGraphVariableAssignments(), PrimaryGraphVariablesCategory, DetailBuilder)
336 Объявляет — IDetailCategoryBuilder& MovieRenderPipelineCategory = InDetailBuilder.EditCategory("Movie Render Pipeline");
339 Объявляет — IDetailCategoryBuilder& ConsoleVariableOverridesCategory = InDetailBuilder.EditCategory("Console Variable Overrides");
340 Вызывает ConsoleVariableOverridesCategory.InitiallyCollapsed(true)
343 Если (bIsPrimaryJob)
345   Вызывает AddConfigurationModeRow(MovieRenderPipelineCategory)
355 Объявляет — UMoviePipelineBasicConfig* ActiveConfig = nullptr;
356 Если (BasicConfig && bIsPrimaryJob)
358   Записывает в ActiveConfig значение BasicConfig
360 Иначе
360   Если (BasicConfig && bIsShot && SelectedShot.IsValid())
362     Записывает в ActiveConfig значение SelectedShot->GetBasicShotConfig()
365 Если (ActiveConfig)
367   Вызывает AddBasicConfigOutputTypeProperties(InDetailBuilder, ActiveConfig, bIsShot)
368   Вызывает AddBasicConfigRenderingProperties(InDetailBuilder, ActiveConfig, bIsShot)
372   Объявляет — IDetailCategoryBuilder& OutputCategory = InDetailBuilder.EditCategory("Output");
373   Объявляет — IDetailCategoryBuilder& RenderingCategory = InDetailBuilder.EditCategory("Rendering");
376   Объявляет — int32 SortOrder = 0;
377   Вызывает MovieRenderPipelineCategory.SetSortOrder(SortOrder)
378   Вызывает OutputCategory.SetSortOrder(++SortOrder)
379   Вызывает RenderingCategory.SetSortOrder(++SortOrder)
380   Вызывает ConsoleVariableOverridesCategory.SetSortOrder(++SortOrder)
382 Иначе
385   Объявляет — int32 SortOrder = 0;
386   Вызывает MovieRenderPipelineCategory.SetSortOrder(SortOrder)
387   Вызывает PrimaryGraphVariablesCategory.SetSortOrder(++SortOrder)
388   Вызывает PrimaryGraphVariablesShotOverridesCategory.SetSortOrder(++SortOrder)
389   Вызывает ShotGraphVariablesCategory.SetSortOrder(++SortOrder)
390   Вызывает ConsoleVariableOverridesCategory.SetSortOrder(++SortOrder)
```

<a id="sym-512896"></a>

## FJobDetailsCustomization::AddConfigurationModeRow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 394 · function

```
void FJobDetailsCustomization::AddConfigurationModeRow(IDetailCategoryBuilder & InCategory)
```

AST · строки 394–615

```
396 Объявляет — IDetailLayoutBuilder* CachedBuilder = DetailBuilder;
397 Объявляет — TWeakObjectPtr<UMoviePipelineExecutorJob> WeakJob = SelectedJob;
401 Объявляет — auto SwitchConfigMode = [WeakJob](const EMoviePipelineConfigMode NewMode) { FScopedTransaction Transaction(LOCTEXT("SetConfigMode_Transaction", "Set Configuration Mode")); if (UMoviePipelineExecutorJob* Job = WeakJob.Get()) { if (!Job->SetConfigMode(NewMode)) { // SetConfigMode fails for Graph when no graph is assigned; assign the default // from project settings. AssignDefaultGraphPresetToJob calls SetGraphPreset, // which internally switches ConfigMode to Graph. SMoviePipelineQueueEditor::AssignDefaultGraphPresetToJob(Job); } else if (NewMode == EMoviePipelineConfigMode::Preset) { UMoviePipelineEditorBlueprintLibrary::EnsureJobHasDefaultSettings(Job); } } };
420 Объявляет — static const FSegmentedControlStyle PrimaryConfigModeStyle = []() { FCheckBoxStyle ButtonStyle = FAppStyle::Get().GetWidgetStyle<FSegmentedControlStyle>("SegmentedControl").ControlStyle; ButtonStyle .SetCheckedImage(FSlateRoundedBoxBrush(FStyleColors::Primary, 4.0f)) .SetCheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::PrimaryHover, 4.0f)) .SetCheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::PrimaryPress, 4.0f)) .SetCheckedForegroundColor(FStyleColors::ForegroundHover) .SetCheckedHoveredForegroundColor(FStyleColors::ForegroundHover) .SetCheckedPressedForegroundColor(FStyleColors::ForegroundHover); return FSegmentedControlStyle(FAppStyle::Get().GetWidgetStyle<FSegmentedControlStyle>("SegmentedControl")) .SetControlStyle(ButtonStyle) .SetFirstControlStyle(ButtonStyle) .SetLastControlStyle(ButtonStyle); }();
438 Объявляет — const TSharedRef<SWidget> ConfigButtonBox = SNew(SSegmentedControl<EMoviePipelineConfigMode>) .Style(&PrimaryConfigModeStyle) .Value_Lambda([WeakJob]() { if (const UMoviePipelineExecutorJob* Job = WeakJob.Get()) { return Job->GetConfigMode(); } return EMoviePipelineConfigMode::Preset; }) .OnValueChanged_Lambda([SwitchConfigMode](const EMoviePipelineConfigMode NewMode) { SwitchConfigMode(NewMode); }) + SSegmentedControl<EMoviePipelineConfigMode>::Slot(EMoviePipelineConfigMode::Basic) .Text(LOCTEXT("ConfigMode_Basic", "Basic")) + SSegmentedControl<EMoviePipelineConfigMode>::Slot(EMoviePipelineConfigMode::Graph) .Text(LOCTEXT("ConfigMode_Graph", "Graph")) + SSegmentedControl<EMoviePipelineConfigMode>::Slot(EMoviePipelineConfigMode::Preset) .Text(LOCTEXT("ConfigMode_Preset", "Preset"));
461 Объявляет — TSharedRef<SWidget> SubWidget = SNullWidget::NullWidget;
463 Если (SelectedJob.IsValid() && SelectedJob->GetConfigMode() == EMoviePipelineConfigMode::Basic)
466   Записывает в SubWidget значение SNew(SComboButton) .OnGetMenuContent_Lambda([WeakJob, CachedBuilder]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.BeginSection(NAME_None, LOCTEXT("SaveGraphSection", "Save Movie Render Graph")); { MenuBuilder.AddMenuEntry( LOCTEXT("SaveAsGraphConfig", "Save As Movie Render Graph Config..."), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([WeakJob, CachedBuilder]() { if (WeakJob.IsValid() && UMoviePipelineEditorBlueprintLibrary::SaveBasicConfigAsGraphConfig(WeakJob.Get())) { // SaveBasicConfigAsGraphConfig sets the graph preset on the job, // which switches the config mode to Graph. CachedBuilder->ForceRefreshDetails(); } })) ); } MenuBuilder.EndSection(); MenuBuilder.BeginSection(NAME_None, LOCTEXT("SaveBasicSection", "Save Basic Config")); { MenuBuilder.AddMenuEntry( LOCTEXT("SaveBasicAsDefault", "Save Basic Config As Default"), LOCTEXT("SaveBasicAsDefaultTooltip", "Save the current Basic configuration as the default for new jobs."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([WeakJob]() { if (const UMoviePipelineExecutorJob* Job = WeakJob.Get()) { if (const UMoviePipelineBasicConfig* Config = Job->GetBasicConfig()) { UMoviePipelineBasicConfig::SaveAsDefault(Config); } } })) ); } MenuBuilder.EndSection(); return MenuBuilder.MakeWidget(); }) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 4, 0) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("AssetEditor.SaveAsset")) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(LOCTEXT("SaveBasicButton", "Save...")) ] ]
535 Иначе
535   Если (SelectedJob.IsValid() && SelectedJob->GetConfigMode() == EMoviePipelineConfigMode::Graph)
538     Записывает в SubWidget значение SNew(SObjectPropertyEntryBox) .AllowedClass(UMovieGraphConfig::StaticClass()) .ObjectPath_Lambda([WeakJob]() -> FString { if (WeakJob.IsValid()) { if (const UMovieGraphConfig* Graph = WeakJob->GetGraphPreset()) { return Graph->GetPathName(); } } return FString(); }) .OnObjectChanged_Lambda([WeakJob, CachedBuilder](const FAssetData& AssetData) { if (WeakJob.IsValid()) { WeakJob->Modify(); WeakJob->SetGraphPreset(Cast<UMovieGraphConfig>(AssetData.GetAsset())); CachedBuilder->ForceRefreshDetails(); } }) .AllowClear(true) .DisplayThumbnail(false)
563   Иначе
566     Записывает в SubWidget значение SNew(SObjectPropertyEntryBox) .AllowedClass(UMoviePipelinePrimaryConfig::StaticClass()) .ObjectPath_Lambda([WeakJob]() -> FString { if (WeakJob.IsValid()) { if (const UMoviePipelinePrimaryConfig* Preset = WeakJob->GetPresetOrigin()) { return Preset->GetPathName(); } } return FString(); }) .OnObjectChanged_Lambda([WeakJob, CachedBuilder](const FAssetData& AssetData) { if (WeakJob.IsValid()) { WeakJob->Modify(); WeakJob->SetPresetOrigin(Cast<UMoviePipelinePrimaryConfig>(AssetData.GetAsset())); CachedBuilder->ForceRefreshDetails(); } }) .AllowClear(true) .DisplayThumbnail(false)
593 Операция — InCategory.AddCustomRow(LOCTEXT("ConfigTypeFilter", "Configuration")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ConfigTypeLabel", "Configuration")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 2, 0, 4) [ ConfigButtonBox ] + SVerticalBox::Slot() .AutoHeight() [ SubWidget ] ]
```

<a id="sym-512897"></a>

## FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 402 · function

```
FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0802(const EMoviePipelineConfigMode NewMode)
```

Лямбда AST · строки 402–418

```
401 Захват лямбды — [WeakJob]
403 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetConfigMode_Transaction", "Set Configuration Mode"));
404 Если (UMoviePipelineExecutorJob* Job = WeakJob.Get())
406   Если (!Job->SetConfigMode(NewMode))
411     Вызывает SMoviePipelineQueueEditor::AssignDefaultGraphPresetToJob(Job)
413   Иначе
413     Если (NewMode == EMoviePipelineConfigMode::Preset)
415       Вызывает UMoviePipelineEditorBlueprintLibrary::EnsureJobHasDefaultSettings(Job)
```

<a id="sym-512898"></a>

## FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 421 · function

```
FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0902()
```

Лямбда AST · строки 421–435

```
420 Захват лямбды — []
422 Объявляет — FCheckBoxStyle ButtonStyle = FAppStyle::Get().GetWidgetStyle<FSegmentedControlStyle>("SegmentedControl").ControlStyle;
423 Вызывает ButtonStyle .SetCheckedImage(FSlateRoundedBoxBrush(FStyleColors::Primary, 4.0f)) .SetCheckedHoveredImage(FSlateRoundedBoxBrush(FStyleColors::PrimaryHover, 4.0f)) .SetCheckedPressedImage(FSlateRoundedBoxBrush(FStyleColors::PrimaryPress, 4.0f)) .SetCheckedForegroundColor(FStyleColors::ForegroundHover) .SetCheckedHoveredForegroundColor(FStyleColors::ForegroundHover) .SetCheckedPressedForegroundColor(FStyleColors::ForegroundHover)
431 Возвращает FSegmentedControlStyle(FAppStyle::Get().GetWidgetStyle<FSegmentedControlStyle>("SegmentedControl")) .SetControlStyle(ButtonStyle) .SetFirstControlStyle(ButtonStyle) .SetLastControlStyle(ButtonStyle)
```

<a id="sym-512899"></a>

## FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 442 · function

```
FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0a02()
```

Лямбда AST · строки 442–448

```
441 Захват лямбды — [WeakJob]
443 Если (const UMoviePipelineExecutorJob* Job = WeakJob.Get())
445   Возвращает Job->GetConfigMode()
447 Возвращает EMoviePipelineConfigMode::Preset
```

<a id="sym-512900"></a>

## FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 450 · function

```
FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0b02(const EMoviePipelineConfigMode NewMode)
```

Лямбда AST · строки 450–452

```
449 Захват лямбды — [SwitchConfigMode]
451 Вызывает SwitchConfigMode(NewMode)
```

<a id="sym-512901"></a>

## FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0c02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 468 · function

```
TSharedRef<SWidget> FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0c02()
```

Лямбда AST · строки 468–511

```
467 Захват лямбды — [WeakJob, CachedBuilder]
469 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
471 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("SaveGraphSection", "Save Movie Render Graph"))
473 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveAsGraphConfig", "Save As Movie Render Graph Config..."), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([WeakJob, CachedBuilder]() { if (WeakJob.IsValid() && UMoviePipelineEditorBlueprintLibrary::SaveBasicConfigAsGraphConfig(WeakJob.Get())) { // SaveBasicConfigAsGraphConfig sets the graph preset on the job, // which switches the config mode to Graph. CachedBuilder->ForceRefreshDetails(); } })) )
488 Вызывает MenuBuilder.EndSection()
490 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("SaveBasicSection", "Save Basic Config"))
492 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveBasicAsDefault", "Save Basic Config As Default"), LOCTEXT("SaveBasicAsDefaultTooltip", "Save the current Basic configuration as the default for new jobs."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([WeakJob]() { if (const UMoviePipelineExecutorJob* Job = WeakJob.Get()) { if (const UMoviePipelineBasicConfig* Config = Job->GetBasicConfig()) { UMoviePipelineBasicConfig::SaveAsDefault(Config); } } })) )
508 Вызывает MenuBuilder.EndSection()
510 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-512902"></a>

## FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0c02::__anon8b53c96e0d02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 478 · function

```
FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0c02::__anon8b53c96e0d02()
```

Лямбда AST · строки 478–485

```
477 Захват лямбды — [WeakJob, CachedBuilder]
479 Если (WeakJob.IsValid() && UMoviePipelineEditorBlueprintLibrary::SaveBasicConfigAsGraphConfig(WeakJob.Get()))
483   Вызывает CachedBuilder->ForceRefreshDetails()
```

<a id="sym-512903"></a>

## FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0c02::__anon8b53c96e0e02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 497 · function

```
FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0c02::__anon8b53c96e0e02()
```

Лямбда AST · строки 497–505

```
496 Захват лямбды — [WeakJob]
498 Если (const UMoviePipelineExecutorJob* Job = WeakJob.Get())
500   Если (const UMoviePipelineBasicConfig* Config = Job->GetBasicConfig())
502     Вызывает UMoviePipelineBasicConfig::SaveAsDefault(Config)
```

<a id="sym-512904"></a>

## FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0f02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 541 · function

```
FString FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e0f02()
```

Лямбда AST · строки 541–550

```
540 Захват лямбды — [WeakJob]
542 Если (WeakJob.IsValid())
544   Если (const UMovieGraphConfig* Graph = WeakJob->GetGraphPreset())
546     Возвращает Graph->GetPathName()
549 Возвращает FString()
```

<a id="sym-512905"></a>

## FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e1002

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 552 · function

```
FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e1002(const FAssetData& AssetData)
```

Лямбда AST · строки 552–559

```
551 Захват лямбды — [WeakJob, CachedBuilder]
553 Если (WeakJob.IsValid())
555   Вызывает WeakJob->Modify()
556   Вызывает WeakJob->SetGraphPreset(Cast<UMovieGraphConfig>(AssetData.GetAsset()))
557   Вызывает CachedBuilder->ForceRefreshDetails()
```

<a id="sym-512906"></a>

## FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e1102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 569 · function

```
FString FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e1102()
```

Лямбда AST · строки 569–578

```
568 Захват лямбды — [WeakJob]
570 Если (WeakJob.IsValid())
572   Если (const UMoviePipelinePrimaryConfig* Preset = WeakJob->GetPresetOrigin())
574     Возвращает Preset->GetPathName()
577 Возвращает FString()
```

<a id="sym-512907"></a>

## FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e1202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 580 · function

```
FJobDetailsCustomization::AddConfigurationModeRow::__anon8b53c96e1202(const FAssetData& AssetData)
```

Лямбда AST · строки 580–587

```
579 Захват лямбды — [WeakJob, CachedBuilder]
581 Если (WeakJob.IsValid())
583   Вызывает WeakJob->Modify()
584   Вызывает WeakJob->SetPresetOrigin(Cast<UMoviePipelinePrimaryConfig>(AssetData.GetAsset()))
585   Вызывает CachedBuilder->ForceRefreshDetails()
```

<a id="sym-512908"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 617 · function

```
void FJobDetailsCustomization::AddBasicConfigOutputTypeProperties(IDetailLayoutBuilder & InDetailBuilder,UMoviePipelineBasicConfig * InActiveConfig,const bool bIsShot)
```

AST · строки 617–884

```
622 Объявляет — const TArray<UObject*> ActiveConfigObjects = { InActiveConfig };
624 Объявляет — IDetailCategoryBuilder& OutputCategory = InDetailBuilder.EditCategory( "Output", LOCTEXT("OutputCategory", "Output"));
626 Вызывает OptionallyAddShotInlineEditCondition( OutputCategory.AddExternalObjectProperty(ActiveConfigObjects, GET_MEMBER_NAME_CHECKED(UMoviePipelineBasicConfig, OutputDirectory)), InActiveConfig, bIsShot, [InActiveConfig]{ return !!InActiveConfig->bOverride_OutputDirectory; }, [InActiveConfig](const bool bNewValue){ InActiveConfig->bOverride_OutputDirectory = bNewValue; })
631 Вызывает OptionallyAddShotInlineEditCondition( OutputCategory.AddExternalObjectProperty(ActiveConfigObjects, GET_MEMBER_NAME_CHECKED(UMoviePipelineBasicConfig, FileNameFormat)), InActiveConfig, bIsShot, [InActiveConfig]{ return !!InActiveConfig->bOverride_FileNameFormat; }, [InActiveConfig](const bool bNewValue){ InActiveConfig->bOverride_FileNameFormat = bNewValue; })
636 Вызывает OptionallyAddShotInlineEditCondition( OutputCategory.AddExternalObjectProperty(ActiveConfigObjects, GET_MEMBER_NAME_CHECKED(UMoviePipelineBasicConfig, OutputResolution)), InActiveConfig, bIsShot, [InActiveConfig]{ return !!InActiveConfig->bOverride_OutputResolution; }, [InActiveConfig](const bool bNewValue){ InActiveConfig->bOverride_OutputResolution = bNewValue; })
643 Если (!bIsShot)
645   Вызывает OutputCategory.AddExternalObjectProperty(ActiveConfigObjects, GET_MEMBER_NAME_CHECKED(UMoviePipelineBasicConfig, CustomStartFrame))
646   Вызывает OutputCategory.AddExternalObjectProperty(ActiveConfigObjects, GET_MEMBER_NAME_CHECKED(UMoviePipelineBasicConfig, CustomEndFrame))
650 Объявляет — auto IsValidBasicConfigOutputType = [](const UClass* Class) -> bool { if (Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_Hidden | CLASS_HideDropDown)) { return false; } const UMovieGraphFileOutputNode* CDO = Cast<UMovieGraphFileOutputNode>(Class->GetDefaultObject()); return CDO && !CDO->GetBasicConfigShortDisplayName().IsEmpty(); };
660 Объявляет — auto SortByDisplayName = [](const UClass& A, const UClass& B) { const UMovieGraphFileOutputNode* CDOA = CastChecked<UMovieGraphFileOutputNode>(A.GetDefaultObject()); const UMovieGraphFileOutputNode* CDOB = CastChecked<UMovieGraphFileOutputNode>(B.GetDefaultObject()); return CDOA->GetBasicConfigShortDisplayName().CompareTo(CDOB->GetBasicConfigShortDisplayName()) < 0; };
667 Объявляет — TArray<UClass*> AllOutputNodeClasses;
668 Вызывает GetDerivedClasses(UMovieGraphFileOutputNode::StaticClass(), AllOutputNodeClasses, /*bRecursive=*/ true)
669 Вызывает AllOutputNodeClasses.RemoveAll([&IsValidBasicConfigOutputType](const UClass* Class) { return !IsValidBasicConfigOutputType(Class); })
670 Вызывает AllOutputNodeClasses.Sort(SortByDisplayName)
673 Объявляет — const TAttribute<bool> OutputTypeEnabled = bIsShot ? TAttribute<bool>::CreateLambda([InActiveConfig]() { return !!InActiveConfig->bOverride_EnabledOutputTypes; }) : TAttribute<bool>(true);
679 Объявляет — const TSharedRef<SWrapBox> OutputButtonBox = SNew(SWrapBox).UseAllottedSize(true);
680 Перебор — for (const UClass* OutputClass : AllOutputNodeClasses)
682   Объявляет — TSoftClassPtr<UMovieGraphFileOutputNode> SoftClassPtr(OutputClass);
683   Объявляет — FSoftClassPath ClassPath(OutputClass);
684   Объявляет — const UMovieGraphFileOutputNode* OutputNodeCDO = CastChecked<UMovieGraphFileOutputNode>(OutputClass->GetDefaultObject());
685   Объявляет — FText ButtonLabel = OutputNodeCDO->GetBasicConfigShortDisplayName();
687   Операция — OutputButtonBox->AddSlot() .Padding(0, 0, 5, 2) [ SNew(SCheckBox) .Visibility_Lambda([ClassPath]() { const UMovieRenderGraphEditorSettings* Settings = GetDefault<UMovieRenderGraphEditorSettings>(); return Settings->VisibleBasicConfigOutputTypes.Contains(ClassPath) ? EVisibility::Visible : EVisibility::Collapsed; }) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .IsEnabled(OutputTypeEnabled) .IsChecked_Lambda([InActiveConfig, SoftClassPtr]() { return InActiveConfig->EnabledOutputTypes.Contains(SoftClassPtr) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([InActiveConfig, SoftClassPtr](ECheckBoxState NewState) { if (NewState == ECheckBoxState::Unchecked && InActiveConfig->EnabledOutputTypes.Num() <= 1) { return; } InActiveConfig->Modify(); if (NewState == ECheckBoxState::Checked) { InActiveConfig->EnabledOutputTypes.AddUnique(SoftClassPtr); } else { InActiveConfig->EnabledOutputTypes.Remove(SoftClassPtr); } }) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SmallText") .Text(ButtonLabel) ] ]
730 Объявляет — const TSharedRef<SComboButton> OutputTypeGearMenu = SNew(SComboButton) .HasDownArrow(false) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnGetMenuContent_Lambda([InActiveConfig, AllOutputNodeClasses]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/ false, nullptr); UMovieRenderGraphEditorSettings* MutableSettings = GetMutableDefault<UMovieRenderGraphEditorSettings>(); MenuBuilder.BeginSection(NAME_None, LOCTEXT("BasicOutputTypesSection", "Basic Output Types")); for (const UClass* OutputClass : AllOutputNodeClasses) { FSoftClassPath ClassPath(OutputClass); const UMovieGraphFileOutputNode* OutputNodeCDO = CastChecked<UMovieGraphFileOutputNode>(OutputClass->GetDefaultObject()); FText Label = OutputNodeCDO->GetBasicConfigShortDisplayName(); MenuBuilder.AddMenuEntry( Label, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([MutableSettings, ClassPath, InActiveConfig]() { if (MutableSettings->VisibleBasicConfigOutputTypes.Contains(ClassPath)) { // Don't allow hiding the last enabled output type const TSoftClassPtr<UMovieGraphFileOutputNode> SoftPtr(ClassPath); if (InActiveConfig->EnabledOutputTypes.Contains(SoftPtr) && InActiveConfig->EnabledOutputTypes.Num() <= 1) { return; } MutableSettings->VisibleBasicConfigOutputTypes.Remove(ClassPath); // Remove from EnabledOutputTypes to prevent phantom graph nodes InActiveConfig->Modify(); InActiveConfig->EnabledOutputTypes.Remove(SoftPtr); } else { MutableSettings->VisibleBasicConfigOutputTypes.AddUnique(ClassPath); } MutableSettings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([MutableSettings, ClassPath]() { return MutableSettings->VisibleBasicConfigOutputTypes.Contains(ClassPath); }) ), NAME_None, EUserInterfaceActionType::ToggleButton ); } MenuBuilder.EndSection(); MenuBuilder.AddSeparator(); MenuBuilder.BeginSection(NAME_None); MenuBuilder.AddMenuEntry( LOCTEXT("BurnInClassMenu", "Burn In Class"), LOCTEXT("BurnInClassMenuTooltip", "Show the Burn In Class property in Basic Config"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([MutableSettings]() { MutableSettings->bShowBurnInForBasicConfig = !MutableSettings->bShowBurnInForBasicConfig; MutableSettings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([MutableSettings]() { return MutableSettings->bShowBurnInForBasicConfig; }) ), NAME_None, EUserInterfaceActionType::ToggleButton ); MenuBuilder.EndSection(); return MenuBuilder.MakeWidget(); }) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .ColorAndOpacity(FSlateColor::UseForeground()) ];
820 Операция — OutputCategory.AddCustomRow(LOCTEXT("OutputTypeFilter", "Output Type")) .NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(-2, 0, 2, 0) [ // Override toggle — visible only in shot mode SNew(SCheckBox) .Visibility(bIsShot ? EVisibility::Visible : EVisibility::Collapsed) .IsChecked_Lambda([InActiveConfig]() { return InActiveConfig->bOverride_EnabledOutputTypes ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([InActiveConfig](const ECheckBoxState NewState) { InActiveConfig->Modify(); InActiveConfig->bOverride_EnabledOutputTypes = (NewState == ECheckBoxState::Checked) ? 1 : 0; }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("OutputTypeLabel", "Output Type")) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsEnabled(OutputTypeEnabled) ] ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ OutputButtonBox ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) [ OutputTypeGearMenu ] ]
872 Если (IDetailPropertyRow* BurnInRow = OutputCategory.AddExternalObjectProperty(ActiveConfigObjects, GET_MEMBER_NAME_CHECKED(UMoviePipelineBasicConfig, BurnInClass)))
875   Вызывает BurnInRow->Visibility(TAttribute<EVisibility>::CreateLambda([]() { const UMovieRenderGraphEditorSettings* Settings = GetDefault<UMovieRenderGraphEditorSettings>(); return Settings->bShowBurnInForBasicConfig ? EVisibility::Visible : EVisibility::Collapsed; }))
880   Вызывает OptionallyAddShotInlineEditCondition(BurnInRow, InActiveConfig, bIsShot, [InActiveConfig]{ return !!InActiveConfig->bOverride_BurnInClass; }, [InActiveConfig](const bool bInNewValue){ InActiveConfig->bOverride_BurnInClass = bInNewValue; })
```

<a id="sym-512909"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 629 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1302
```

Лямбда AST · строки 629–629

```
629 Захват лямбды — [InActiveConfig]
629 Возвращает !!InActiveConfig->bOverride_OutputDirectory
```

<a id="sym-512910"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 630 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1402(const bool bNewValue)
```

Лямбда AST · строки 630–630

```
630 Захват лямбды — [InActiveConfig]
630 Записывает в InActiveConfig->bOverride_OutputDirectory значение bNewValue
```

<a id="sym-512911"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 634 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1502
```

Лямбда AST · строки 634–634

```
634 Захват лямбды — [InActiveConfig]
634 Возвращает !!InActiveConfig->bOverride_FileNameFormat
```

<a id="sym-512912"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 635 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1602(const bool bNewValue)
```

Лямбда AST · строки 635–635

```
635 Захват лямбды — [InActiveConfig]
635 Записывает в InActiveConfig->bOverride_FileNameFormat значение bNewValue
```

<a id="sym-512913"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 639 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1702
```

Лямбда AST · строки 639–639

```
639 Захват лямбды — [InActiveConfig]
639 Возвращает !!InActiveConfig->bOverride_OutputResolution
```

<a id="sym-512914"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 640 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1802(const bool bNewValue)
```

Лямбда AST · строки 640–640

```
640 Захват лямбды — [InActiveConfig]
640 Записывает в InActiveConfig->bOverride_OutputResolution значение bNewValue
```

<a id="sym-512915"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 651 · function

```
bool FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1902(const UClass* Class)
```

Лямбда AST · строки 651–658

```
650 Захват лямбды — []
652 Если (Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_Hidden | CLASS_HideDropDown))
654   Возвращает false
656 Объявляет — const UMovieGraphFileOutputNode* CDO = Cast<UMovieGraphFileOutputNode>(Class->GetDefaultObject());
657 Возвращает CDO && !CDO->GetBasicConfigShortDisplayName().IsEmpty()
```

<a id="sym-512916"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 661 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1a02(const UClass& A, const UClass& B)
```

Лямбда AST · строки 661–665

```
660 Захват лямбды — []
662 Объявляет — const UMovieGraphFileOutputNode* CDOA = CastChecked<UMovieGraphFileOutputNode>(A.GetDefaultObject());
663 Объявляет — const UMovieGraphFileOutputNode* CDOB = CastChecked<UMovieGraphFileOutputNode>(B.GetDefaultObject());
664 Возвращает CDOA->GetBasicConfigShortDisplayName().CompareTo(CDOB->GetBasicConfigShortDisplayName()) < 0
```

<a id="sym-512917"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 669 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1b02(const UClass* Class)
```

Лямбда AST · строки 669–669

```
669 Захват лямбды — [&IsValidBasicConfigOutputType]
669 Возвращает !IsValidBasicConfigOutputType(Class)
```

<a id="sym-512918"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1c02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 674 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1c02()
```

Лямбда AST · строки 674–674

```
674 Захват лямбды — [InActiveConfig]
674 Возвращает !!InActiveConfig->bOverride_EnabledOutputTypes
```

<a id="sym-512919"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1d02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 692 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1d02()
```

Лямбда AST · строки 692–696

```
691 Захват лямбды — [ClassPath]
693 Объявляет — const UMovieRenderGraphEditorSettings* Settings = GetDefault<UMovieRenderGraphEditorSettings>();
694 Возвращает Settings->VisibleBasicConfigOutputTypes.Contains(ClassPath) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-512920"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1e02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 700 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1e02()
```

Лямбда AST · строки 700–703

```
699 Захват лямбды — [InActiveConfig, SoftClassPtr]
701 Возвращает InActiveConfig->EnabledOutputTypes.Contains(SoftClassPtr) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-512921"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1f02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 705 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e1f02(ECheckBoxState NewState)
```

Лямбда AST · строки 705–719

```
704 Захват лямбды — [InActiveConfig, SoftClassPtr]
706 Если (NewState == ECheckBoxState::Unchecked && InActiveConfig->EnabledOutputTypes.Num() <= 1)
708   Завершает вызов без значения
710 Вызывает InActiveConfig->Modify()
711 Если (NewState == ECheckBoxState::Checked)
713   Вызывает InActiveConfig->EnabledOutputTypes.AddUnique(SoftClassPtr)
715 Иначе
717   Вызывает InActiveConfig->EnabledOutputTypes.Remove(SoftClassPtr)
```

<a id="sym-512922"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2002

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 734 · function

```
TSharedRef<SWidget> FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2002()
```

Лямбда AST · строки 734–811

```
733 Захват лямбды — [InActiveConfig, AllOutputNodeClasses]
735 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/ false, nullptr);
736 Объявляет — UMovieRenderGraphEditorSettings* MutableSettings = GetMutableDefault<UMovieRenderGraphEditorSettings>();
738 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("BasicOutputTypesSection", "Basic Output Types"))
739 Перебор — for (const UClass* OutputClass : AllOutputNodeClasses)
741   Объявляет — FSoftClassPath ClassPath(OutputClass);
742   Объявляет — const UMovieGraphFileOutputNode* OutputNodeCDO = CastChecked<UMovieGraphFileOutputNode>(OutputClass->GetDefaultObject());
743   Объявляет — FText Label = OutputNodeCDO->GetBasicConfigShortDisplayName();
745   Вызывает MenuBuilder.AddMenuEntry( Label, FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([MutableSettings, ClassPath, InActiveConfig]() { if (MutableSettings->VisibleBasicConfigOutputTypes.Contains(ClassPath)) { // Don't allow hiding the last enabled output type const TSoftClassPtr<UMovieGraphFileOutputNode> SoftPtr(ClassPath); if (InActiveConfig->EnabledOutputTypes.Contains(SoftPtr) && InActiveConfig->EnabledOutputTypes.Num() <= 1) { return; } MutableSettings->VisibleBasicConfigOutputTypes.Remove(ClassPath); // Remove from EnabledOutputTypes to prevent phantom graph nodes InActiveConfig->Modify(); InActiveConfig->EnabledOutputTypes.Remove(SoftPtr); } else { MutableSettings->VisibleBasicConfigOutputTypes.AddUnique(ClassPath); } MutableSettings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([MutableSettings, ClassPath]() { return MutableSettings->VisibleBasicConfigOutputTypes.Contains(ClassPath); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
784 Вызывает MenuBuilder.EndSection()
786 Вызывает MenuBuilder.AddSeparator()
788 Вызывает MenuBuilder.BeginSection(NAME_None)
789 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BurnInClassMenu", "Burn In Class"), LOCTEXT("BurnInClassMenuTooltip", "Show the Burn In Class property in Basic Config"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([MutableSettings]() { MutableSettings->bShowBurnInForBasicConfig = !MutableSettings->bShowBurnInForBasicConfig; MutableSettings->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([MutableSettings]() { return MutableSettings->bShowBurnInForBasicConfig; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
808 Вызывает MenuBuilder.EndSection()
810 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-512923"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2002::__anon8b53c96e2102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 751 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2002::__anon8b53c96e2102()
```

Лямбда AST · строки 751–773

```
750 Захват лямбды — [MutableSettings, ClassPath, InActiveConfig]
752 Если (MutableSettings->VisibleBasicConfigOutputTypes.Contains(ClassPath))
755   Объявляет — const TSoftClassPtr<UMovieGraphFileOutputNode> SoftPtr(ClassPath);
756   Если (InActiveConfig->EnabledOutputTypes.Contains(SoftPtr) && InActiveConfig->EnabledOutputTypes.Num() <= 1)
758     Завершает вызов без значения
761   Вызывает MutableSettings->VisibleBasicConfigOutputTypes.Remove(ClassPath)
764   Вызывает InActiveConfig->Modify()
765   Вызывает InActiveConfig->EnabledOutputTypes.Remove(SoftPtr)
767 Иначе
769   Вызывает MutableSettings->VisibleBasicConfigOutputTypes.AddUnique(ClassPath)
772 Вызывает MutableSettings->SaveConfig()
```

<a id="sym-512924"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2002::__anon8b53c96e2202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 776 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2002::__anon8b53c96e2202()
```

Лямбда AST · строки 776–778

```
775 Захват лямбды — [MutableSettings, ClassPath]
777 Возвращает MutableSettings->VisibleBasicConfigOutputTypes.Contains(ClassPath)
```

<a id="sym-512925"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2002::__anon8b53c96e2302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 795 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2002::__anon8b53c96e2302()
```

Лямбда AST · строки 795–798

```
794 Захват лямбды — [MutableSettings]
796 Записывает в MutableSettings->bShowBurnInForBasicConfig значение !MutableSettings->bShowBurnInForBasicConfig
797 Вызывает MutableSettings->SaveConfig()
```

<a id="sym-512926"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2002::__anon8b53c96e2402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 801 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2002::__anon8b53c96e2402()
```

Лямбда AST · строки 801–803

```
800 Захват лямбды — [MutableSettings]
802 Возвращает MutableSettings->bShowBurnInForBasicConfig
```

<a id="sym-512927"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 833 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2502()
```

Лямбда AST · строки 833–836

```
832 Захват лямбды — [InActiveConfig]
834 Возвращает InActiveConfig->bOverride_EnabledOutputTypes ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-512928"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 838 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2602(const ECheckBoxState NewState)
```

Лямбда AST · строки 838–841

```
837 Захват лямбды — [InActiveConfig]
839 Вызывает InActiveConfig->Modify()
840 Записывает в InActiveConfig->bOverride_EnabledOutputTypes значение (NewState == ECheckBoxState::Checked) ? 1 : 0
```

<a id="sym-512929"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 876 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2702()
```

Лямбда AST · строки 876–879

```
875 Захват лямбды — []
877 Объявляет — const UMovieRenderGraphEditorSettings* Settings = GetDefault<UMovieRenderGraphEditorSettings>();
878 Возвращает Settings->bShowBurnInForBasicConfig ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-512930"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 881 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2802
```

Лямбда AST · строки 881–881

```
881 Захват лямбды — [InActiveConfig]
881 Возвращает !!InActiveConfig->bOverride_BurnInClass
```

<a id="sym-512931"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 882 · function

```
FJobDetailsCustomization::AddBasicConfigOutputTypeProperties::__anon8b53c96e2902(const bool bInNewValue)
```

Лямбда AST · строки 882–882

```
882 Захват лямбды — [InActiveConfig]
882 Записывает в InActiveConfig->bOverride_BurnInClass значение bInNewValue
```

<a id="sym-512932"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 886 · function

```
void FJobDetailsCustomization::AddBasicConfigRenderingProperties(IDetailLayoutBuilder & InDetailBuilder,UMoviePipelineBasicConfig * InActiveConfig,const bool bIsShot)
```

AST · строки 886–1002

```
891 Объявляет — const TArray<UObject*> ActiveConfigObjects = { InActiveConfig };
893 Объявляет — IDetailCategoryBuilder& RenderingCategory = InDetailBuilder.EditCategory( "Rendering", LOCTEXT("RenderingCategory", "Rendering"));
895 Вызывает RenderingCategory.SetShowAdvanced(false)
899 Объявляет — const FToggleButtonDef RendererButtons[] = { { LOCTEXT("DeferredToggle", "Deferred"), &InActiveConfig->bUseDeferredRenderer, [InActiveConfig]{ return !!InActiveConfig->bUsePathTracedRenderer; } }, { LOCTEXT("PathTracedToggle", "Path Traced"), &InActiveConfig->bUsePathTracedRenderer, [InActiveConfig]{ return !!InActiveConfig->bUseDeferredRenderer; } }, };
905 Вызывает AddToggleButtonRow(RenderingCategory, InActiveConfig, LOCTEXT("RendererFilter", "Renderer"), LOCTEXT("RendererLabel", "Renderer"), RendererButtons, // Row override: enabled in shot mode, controlling both renderer flags together. bIsShot ? TFunction<bool()>([InActiveConfig]{ return !!InActiveConfig->bOverride_bUseDeferredRenderer; }) : TFunction<bool()>{}, bIsShot ? TFunction<void(bool)>([InActiveConfig](const bool bNewValue) { InActiveConfig->bOverride_bUseDeferredRenderer = bNewValue; InActiveConfig->bOverride_bUsePathTracedRenderer = bNewValue; }) : TFunction<void(bool)>{})
922 Вызывает OptionallyAddShotInlineEditCondition( RenderingCategory.AddExternalObjectProperty(ActiveConfigObjects, GET_MEMBER_NAME_CHECKED(UMoviePipelineBasicConfig, NumWarmUpFrames)), InActiveConfig, bIsShot, [InActiveConfig]{ return !!InActiveConfig->bOverride_NumWarmUpFrames; }, [InActiveConfig](bool v){ InActiveConfig->bOverride_NumWarmUpFrames = v; })
928 Вызывает OptionallyAddShotInlineEditCondition( RenderingCategory.AddExternalObjectProperty(ActiveConfigObjects, GET_MEMBER_NAME_CHECKED(UMoviePipelineBasicConfig, TemporalSampleCount)), InActiveConfig, bIsShot, [InActiveConfig]{ return !!InActiveConfig->bOverride_TemporalSampleCount; }, [InActiveConfig](bool v){ InActiveConfig->bOverride_TemporalSampleCount = v; })
936 Объявляет — const TAttribute<EVisibility> DeferredVisibility = TAttribute<EVisibility>::CreateLambda([InActiveConfig]() { return InActiveConfig->bUseDeferredRenderer ? EVisibility::Visible : EVisibility::Collapsed; });
940 Объявляет — const TAttribute<EVisibility> PathTracedVisibility = TAttribute<EVisibility>::CreateLambda([InActiveConfig]() { return InActiveConfig->bUsePathTracedRenderer ? EVisibility::Visible : EVisibility::Collapsed; });
946 Объявляет — IDetailGroup& DeferredGroup = RenderingCategory.AddGroup("DeferredRenderer", LOCTEXT("DeferredRendererGroup", "Deferred Renderer"), /*bForAdvanced=*/ false, /*bStartExpanded=*/ true);
948 Операция — DeferredGroup.HeaderRow() .Visibility(DeferredVisibility) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("DeferredRendererGroup", "Deferred Renderer")) ]
957 Объявляет — IDetailPropertyRow& DeferredSpatialRow = DeferredGroup.AddExternalObjectProperty(ActiveConfigObjects, GET_MEMBER_NAME_CHECKED(UMoviePipelineBasicConfig, DeferredSpatialSampleCount), EPropertyLocation::Default, FAddPropertyParams());
959 Вызывает DeferredSpatialRow.Visibility(DeferredVisibility)
960 Вызывает OptionallyAddShotInlineEditCondition(&DeferredSpatialRow, InActiveConfig, bIsShot, [InActiveConfig]{ return !!InActiveConfig->bOverride_DeferredSpatialSampleCount; }, [InActiveConfig](const bool bNewValue){ InActiveConfig->bOverride_DeferredSpatialSampleCount = bNewValue; })
965 Объявляет — IDetailPropertyRow& DeferredAntiAliasingRow = DeferredGroup.AddExternalObjectProperty(ActiveConfigObjects, GET_MEMBER_NAME_CHECKED(UMoviePipelineBasicConfig, DeferredAntiAliasingMethod), EPropertyLocation::Default, FAddPropertyParams());
967 Вызывает DeferredAntiAliasingRow.Visibility(DeferredVisibility)
968 Вызывает OptionallyAddShotInlineEditCondition(&DeferredAntiAliasingRow, InActiveConfig, bIsShot, [InActiveConfig]{ return !!InActiveConfig->bOverride_DeferredAntiAliasingMethod; }, [InActiveConfig](const bool bNewValue){ InActiveConfig->bOverride_DeferredAntiAliasingMethod = bNewValue; })
975 Объявляет — IDetailGroup& PathTracedGroup = RenderingCategory.AddGroup("PathTracedRenderer", LOCTEXT("PathTracedRendererGroup", "Path Traced Renderer"), /*bForAdvanced=*/ false, /*bStartExpanded=*/ true);
977 Операция — PathTracedGroup.HeaderRow() .Visibility(PathTracedVisibility) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("PathTracedRendererGroup", "Path Traced Renderer")) ]
986 Объявляет — IDetailPropertyRow& PathTracerSpatialRow = PathTracedGroup.AddExternalObjectProperty(ActiveConfigObjects, GET_MEMBER_NAME_CHECKED(UMoviePipelineBasicConfig, PathTracedSpatialSampleCount), EPropertyLocation::Default, FAddPropertyParams());
988 Вызывает PathTracerSpatialRow.Visibility(PathTracedVisibility)
989 Вызывает OptionallyAddShotInlineEditCondition(&PathTracerSpatialRow, InActiveConfig, bIsShot, [InActiveConfig]{ return !!InActiveConfig->bOverride_PathTracedSpatialSampleCount; }, [InActiveConfig](const bool bNewValue){ InActiveConfig->bOverride_PathTracedSpatialSampleCount = bNewValue; })
994 Объявляет — IDetailPropertyRow& PathTracerDenoiserRow = PathTracedGroup.AddExternalObjectProperty(ActiveConfigObjects, GET_MEMBER_NAME_CHECKED(UMoviePipelineBasicConfig, PathTracedDenoiserType), EPropertyLocation::Default, FAddPropertyParams());
996 Вызывает PathTracerDenoiserRow.Visibility(PathTracedVisibility)
997 Вызывает OptionallyAddShotInlineEditCondition(&PathTracerDenoiserRow, InActiveConfig, bIsShot, [InActiveConfig]{ return !!InActiveConfig->bOverride_PathTracedDenoiserType; }, [InActiveConfig](const bool bNewValue){ InActiveConfig->bOverride_PathTracedDenoiserType = bNewValue; })
```

<a id="sym-512933"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e2a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 901 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e2a02
```

Лямбда AST · строки 901–901

```
901 Захват лямбды — [InActiveConfig]
901 Возвращает !!InActiveConfig->bUsePathTracedRenderer
```

<a id="sym-512934"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e2b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 903 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e2b02
```

Лямбда AST · строки 903–903

```
903 Захват лямбды — [InActiveConfig]
903 Возвращает !!InActiveConfig->bUseDeferredRenderer
```

<a id="sym-512935"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e2c02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 911 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e2c02
```

Лямбда AST · строки 911–911

```
911 Захват лямбды — [InActiveConfig]
911 Возвращает !!InActiveConfig->bOverride_bUseDeferredRenderer
```

<a id="sym-512936"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e2d02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 915 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e2d02(const bool bNewValue)
```

Лямбда AST · строки 915–918

```
914 Захват лямбды — [InActiveConfig]
916 Записывает в InActiveConfig->bOverride_bUseDeferredRenderer значение bNewValue
917 Записывает в InActiveConfig->bOverride_bUsePathTracedRenderer значение bNewValue
```

<a id="sym-512937"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e2e02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 926 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e2e02
```

Лямбда AST · строки 926–926

```
926 Захват лямбды — [InActiveConfig]
926 Возвращает !!InActiveConfig->bOverride_NumWarmUpFrames
```

<a id="sym-512938"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e2f02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 927 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e2f02(bool v)
```

Лямбда AST · строки 927–927

```
927 Захват лямбды — [InActiveConfig]
927 Записывает в InActiveConfig->bOverride_NumWarmUpFrames значение v
```

<a id="sym-512939"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3002

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 932 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3002
```

Лямбда AST · строки 932–932

```
932 Захват лямбды — [InActiveConfig]
932 Возвращает !!InActiveConfig->bOverride_TemporalSampleCount
```

<a id="sym-512940"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 933 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3102(bool v)
```

Лямбда AST · строки 933–933

```
933 Захват лямбды — [InActiveConfig]
933 Записывает в InActiveConfig->bOverride_TemporalSampleCount значение v
```

<a id="sym-512941"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 937 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3202()
```

Лямбда AST · строки 937–939

```
936 Захват лямбды — [InActiveConfig]
938 Возвращает InActiveConfig->bUseDeferredRenderer ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-512942"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3302

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 941 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3302()
```

Лямбда AST · строки 941–943

```
940 Захват лямбды — [InActiveConfig]
942 Возвращает InActiveConfig->bUsePathTracedRenderer ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-512943"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3402

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 961 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3402
```

Лямбда AST · строки 961–961

```
961 Захват лямбды — [InActiveConfig]
961 Возвращает !!InActiveConfig->bOverride_DeferredSpatialSampleCount
```

<a id="sym-512944"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3502

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 962 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3502(const bool bNewValue)
```

Лямбда AST · строки 962–962

```
962 Захват лямбды — [InActiveConfig]
962 Записывает в InActiveConfig->bOverride_DeferredSpatialSampleCount значение bNewValue
```

<a id="sym-512945"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3602

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 969 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3602
```

Лямбда AST · строки 969–969

```
969 Захват лямбды — [InActiveConfig]
969 Возвращает !!InActiveConfig->bOverride_DeferredAntiAliasingMethod
```

<a id="sym-512946"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3702

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 970 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3702(const bool bNewValue)
```

Лямбда AST · строки 970–970

```
970 Захват лямбды — [InActiveConfig]
970 Записывает в InActiveConfig->bOverride_DeferredAntiAliasingMethod значение bNewValue
```

<a id="sym-512947"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3802

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 990 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3802
```

Лямбда AST · строки 990–990

```
990 Захват лямбды — [InActiveConfig]
990 Возвращает !!InActiveConfig->bOverride_PathTracedSpatialSampleCount
```

<a id="sym-512948"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3902

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 991 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3902(const bool bNewValue)
```

Лямбда AST · строки 991–991

```
991 Захват лямбды — [InActiveConfig]
991 Записывает в InActiveConfig->bOverride_PathTracedSpatialSampleCount значение bNewValue
```

<a id="sym-512949"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3a02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 998 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3a02
```

Лямбда AST · строки 998–998

```
998 Захват лямбды — [InActiveConfig]
998 Возвращает !!InActiveConfig->bOverride_PathTracedDenoiserType
```

<a id="sym-512950"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3b02

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.cpp, строка 999 · function

```
FJobDetailsCustomization::AddBasicConfigRenderingProperties::__anon8b53c96e3b02(const bool bNewValue)
```

Лямбда AST · строки 999–999

```
999 Захват лямбды — [InActiveConfig]
999 Записывает в InActiveConfig->bOverride_PathTracedDenoiserType значение bNewValue
```

<a id="sym-512951"></a>

## FJobDetailsCustomization::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.h, строка 27 · prototype

```
TSharedRef<IDetailCustomization> FJobDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0513.md#sym-512888)

<a id="sym-512952"></a>

## FJobDetailsCustomization::~FJobDetailsCustomization

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.h, строка 28 · prototype

```
FJobDetailsCustomization::~FJobDetailsCustomization()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-512953"></a>

## FJobDetailsCustomization::PendingDelete

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.h, строка 30 · prototype

```
void FJobDetailsCustomization::PendingDelete()
```

[Разбор связанной реализации](symbols-0513.md#sym-512889)

<a id="sym-512954"></a>

## FJobDetailsCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.h, строка 34 · prototype

```
void FJobDetailsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0513.md#sym-512890)

Комментарий исходника

```
~ Begin IDetailCustomization interface
```

<a id="sym-512955"></a>

## FJobDetailsCustomization::CustomizeDetails

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.h, строка 35 · prototype

```
void FJobDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0513.md#sym-512895)

<a id="sym-512956"></a>

## FJobDetailsCustomization::RefreshLayout

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.h, строка 39 · prototype

```
void FJobDetailsCustomization::RefreshLayout(const FString &,UPackage *,FObjectPostSaveContext) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512891)

<a id="sym-512957"></a>

## FJobDetailsCustomization::RefreshLayout

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.h, строка 40 · prototype

```
void FJobDetailsCustomization::RefreshLayout(UMoviePipelineExecutorShot *,UMovieGraphConfig *) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512892)

<a id="sym-512958"></a>

## FJobDetailsCustomization::RefreshLayout

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.h, строка 41 · prototype

```
void FJobDetailsCustomization::RefreshLayout(UMoviePipelineExecutorJob *,UMovieGraphConfig *) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512893)

<a id="sym-512959"></a>

## FJobDetailsCustomization::RefreshLayout

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.h, строка 42 · prototype

```
void FJobDetailsCustomization::RefreshLayout(UMoviePipelineExecutorJob *,EMoviePipelineConfigMode) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512894)

<a id="sym-512960"></a>

## FJobDetailsCustomization::AddConfigurationModeRow

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.h, строка 45 · prototype

```
void FJobDetailsCustomization::AddConfigurationModeRow(IDetailCategoryBuilder & InCategory)
```

[Разбор связанной реализации](symbols-0513.md#sym-512896)

Комментарий исходника

```
Adds the Configuration mode row (segmented control + mode-dependent sub-widget) for primary jobs.
```

<a id="sym-512961"></a>

## FJobDetailsCustomization::AddBasicConfigOutputTypeProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.h, строка 48 · prototype

```
void FJobDetailsCustomization::AddBasicConfigOutputTypeProperties(IDetailLayoutBuilder & InDetailBuilder,UMoviePipelineBasicConfig * InActiveConfig,bool bIsShot)
```

[Разбор связанной реализации](symbols-0513.md#sym-512908)

Комментарий исходника

```
Adds the Output category with output type buttons, gear menu, and per-property override toggles.
```

<a id="sym-512962"></a>

## FJobDetailsCustomization::AddBasicConfigRenderingProperties

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/JobCustomization.h, строка 51 · prototype

```
void FJobDetailsCustomization::AddBasicConfigRenderingProperties(IDetailLayoutBuilder & InDetailBuilder,UMoviePipelineBasicConfig * InActiveConfig,bool bIsShot)
```

[Разбор связанной реализации](symbols-0513.md#sym-512932)

Комментарий исходника

```
Adds the Rendering category with renderer toggles and per-renderer sub-groups.
```

<a id="sym-512963"></a>

## FMoviePipelineJobNameEditSink::GetSupportedClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/MoviePipelineNameEditSinks.h, строка 12 · function

```
UClass * FMoviePipelineJobNameEditSink::GetSupportedClass() const
```

Возвращает результат UMoviePipelineExecutorJob::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает UMoviePipelineExecutorJob::StaticClass()
```

<a id="sym-512964"></a>

## FMoviePipelineJobNameEditSink::GetObjectDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/MoviePipelineNameEditSinks.h, строка 17 · function

```
FText FMoviePipelineJobNameEditSink::GetObjectDisplayName(UObject * Object) const
```

AST · строки 17–21

```
19 Объявляет — const UMoviePipelineExecutorJob* Job = CastChecked<UMoviePipelineExecutorJob>(Object);
20 Возвращает FText::FromString(Job->JobName)
```

<a id="sym-512965"></a>

## FMoviePipelineJobNameEditSink::IsObjectDisplayNameReadOnly

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/MoviePipelineNameEditSinks.h, строка 23 · function

```
bool FMoviePipelineJobNameEditSink::IsObjectDisplayNameReadOnly(UObject * Object) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–26

```
25 Возвращает false
```

<a id="sym-512966"></a>

## FMoviePipelineJobNameEditSink::SetObjectDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/MoviePipelineNameEditSinks.h, строка 28 · function

```
bool FMoviePipelineJobNameEditSink::SetObjectDisplayName(UObject * Object,FString DisplayName)
```

AST · строки 28–38

```
30 Объявляет — UMoviePipelineExecutorJob* Job = CastChecked<UMoviePipelineExecutorJob>(Object);
31 Если (Job->JobName != DisplayName)
33   Вызывает Job->Modify()
34   Записывает в Job->JobName значение MoveTemp(DisplayName)
35   Возвращает true
37 Возвращает false
```

<a id="sym-512967"></a>

## FMoviePipelineJobNameEditSink::GetObjectNameTooltip

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/MoviePipelineNameEditSinks.h, строка 40 · function

```
FText FMoviePipelineJobNameEditSink::GetObjectNameTooltip(UObject * Object) const
```

Возвращает результат NSLOCTEXT с аргументами "MoviePipelineJobNameEditSink", "JobNameTooltip", "The name of this render job". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает NSLOCTEXT("MoviePipelineJobNameEditSink", "JobNameTooltip", "The name of this render job")
```

<a id="sym-512968"></a>

## FMoviePipelineShotNameEditSink::GetSupportedClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/MoviePipelineNameEditSinks.h, строка 50 · function

```
UClass * FMoviePipelineShotNameEditSink::GetSupportedClass() const
```

Возвращает результат UMoviePipelineExecutorShot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает UMoviePipelineExecutorShot::StaticClass()
```

<a id="sym-512969"></a>

## FMoviePipelineShotNameEditSink::GetObjectDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/MoviePipelineNameEditSinks.h, строка 55 · function

```
FText FMoviePipelineShotNameEditSink::GetObjectDisplayName(UObject * Object) const
```

AST · строки 55–59

```
57 Объявляет — const UMoviePipelineExecutorShot* Shot = CastChecked<UMoviePipelineExecutorShot>(Object);
58 Возвращает FText::FromString(FString::Printf(TEXT("%s %s"), *Shot->OuterName, *Shot->InnerName))
```

<a id="sym-512970"></a>

## FMoviePipelineShotNameEditSink::IsObjectDisplayNameReadOnly

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/MoviePipelineNameEditSinks.h, строка 61 · function

```
bool FMoviePipelineShotNameEditSink::IsObjectDisplayNameReadOnly(UObject * Object) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–64

```
63 Возвращает true
```

<a id="sym-512971"></a>

## FMoviePipelineShotNameEditSink::GetObjectNameTooltip

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/MoviePipelineNameEditSinks.h, строка 66 · function

```
FText FMoviePipelineShotNameEditSink::GetObjectNameTooltip(UObject * Object) const
```

Возвращает результат NSLOCTEXT с аргументами "MoviePipelineJobNameEditSink", "ShotNameTooltip", "The name of this shot". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает NSLOCTEXT("MoviePipelineJobNameEditSink", "ShotNameTooltip", "The name of this shot")
```

<a id="sym-512972"></a>

## FPostProcessPassCustomization_MRQ::MakeInstance

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/PostProcessPassCustomization.h, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> FPostProcessPassCustomization_MRQ::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShared<FPostProcessPassCustomization_MRQ>()
```

<a id="sym-512973"></a>

## FPostProcessPassCustomization_MRQ::CustomizeHeader

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/PostProcessPassCustomization.h, строка 24 · function

```
void FPostProcessPassCustomization_MRQ::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 24–36

```
27 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-512974"></a>

## FPostProcessPassCustomization_MRQ::CustomizeChildren

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Customizations/PostProcessPassCustomization.h, строка 38 · function

```
void FPostProcessPassCustomization_MRQ::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 38–60

```
40 Объявляет — static const TArray<FName> HiddenPropertyNames = { // The "Use Lossless Compression" property is not implemented for MRQ, only MRG GET_MEMBER_NAME_CHECKED(FMoviePipelinePostProcessPass, bUseLosslessCompression) };
47 Объявляет — uint32 NumChildren;
48 Если (InStructPropertyHandle->GetNumChildren(NumChildren) == FPropertyAccess::Success)
50   Цикл — for (uint32 Index = 0; Index < NumChildren; Index++)
52     Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = InStructPropertyHandle->GetChildHandle(Index);
54     Если (!HiddenPropertyNames.Contains(ChildProperty->GetProperty()->GetFName()))
56       Вызывает StructBuilder.AddProperty(ChildProperty.ToSharedRef())
```

<a id="sym-512975"></a>

## UAssetDefinition_MovieGraphConfig::GetAssetClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/AssetDefinition_MovieGraphConfig.cpp, строка 10 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MovieGraphConfig::GetAssetClass() const
```

Возвращает результат UMovieGraphConfig::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UMovieGraphConfig::StaticClass()
```

<a id="sym-512976"></a>

## UAssetDefinition_MovieGraphConfig::OpenAssets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/AssetDefinition_MovieGraphConfig.cpp, строка 15 · function

```
EAssetCommandResult UAssetDefinition_MovieGraphConfig::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 15–24

```
17 Перебор — for (UMovieGraphConfig* GraphToEdit : OpenArgs.LoadObjects<UMovieGraphConfig>())
19   Объявляет — TSharedRef<FMovieGraphAssetToolkit> MovieGraphEditor = MakeShared<FMovieGraphAssetToolkit>();
20   Вызывает MovieGraphEditor->InitMovieGraphAssetToolkit(EToolkitMode::Standalone, OpenArgs.ToolkitHost, GraphToEdit)
23 Возвращает EAssetCommandResult::Handled
```

<a id="sym-512977"></a>

## UAssetDefinition_MovieGraphConfig::GetAssetDisplayName

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/AssetDefinition_MovieGraphConfig.h, строка 17 · function

```
FText UAssetDefinition_MovieGraphConfig::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_MovieGraphConfig", "Movie Render Graph Config". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_MovieGraphConfig", "Movie Render Graph Config")
```

<a id="sym-512978"></a>

## UAssetDefinition_MovieGraphConfig::GetAssetColor

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/AssetDefinition_MovieGraphConfig.h, строка 18 · function

```
FLinearColor UAssetDefinition_MovieGraphConfig::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(80, 200, 80))
```

<a id="sym-512979"></a>

## UAssetDefinition_MovieGraphConfig::GetAssetClass

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/AssetDefinition_MovieGraphConfig.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MovieGraphConfig::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512975)

<a id="sym-512980"></a>

## UAssetDefinition_MovieGraphConfig::GetAssetCategories

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/AssetDefinition_MovieGraphConfig.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MovieGraphConfig::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { EAssetCategoryPaths::Cinematics };
23 Возвращает Categories
```

<a id="sym-512981"></a>

## UAssetDefinition_MovieGraphConfig::OpenAssets

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/AssetDefinition_MovieGraphConfig.h, строка 25 · prototype

```
EAssetCommandResult UAssetDefinition_MovieGraphConfig::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0513.md#sym-512976)

<a id="sym-512982"></a>

## UMoviePipelineEdGraph::CreateNodeFromRuntimeNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 21 · prototype

```
UMoviePipelineEdGraphNodeBase * UMoviePipelineEdGraph::CreateNodeFromRuntimeNode(UMovieGraphNode * InRuntimeNode)
```

[Разбор связанной реализации](symbols-0513.md#sym-512997)

<a id="sym-512983"></a>

## UMoviePipelineEdGraph::CreateNodeFromRuntimeNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 22 · prototype

```
UMoviePipelineEdGraphNodeBase * UMoviePipelineEdGraph::CreateNodeFromRuntimeNode(UMovieGraphNode * InRuntimeNode)
```

[Разбор связанной реализации](symbols-0513.md#sym-512997)

<a id="sym-512984"></a>

## UMoviePipelineEdGraph::CreateNodeFromRuntimeNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 23 · prototype

```
UMoviePipelineEdGraphNodeBase * UMoviePipelineEdGraph::CreateNodeFromRuntimeNode(UMovieGraphNode * InRuntimeNode)
```

[Разбор связанной реализации](symbols-0513.md#sym-512997)

<a id="sym-512985"></a>

## UMoviePipelineEdGraph::CreateNodeFromRuntimeNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 24 · prototype

```
UMoviePipelineEdGraphNodeBase * UMoviePipelineEdGraph::CreateNodeFromRuntimeNode(UMovieGraphNode * InRuntimeNode)
```

[Разбор связанной реализации](symbols-0513.md#sym-512997)

<a id="sym-512986"></a>

## UMoviePipelineEdGraph::CreateNodeFromRuntimeNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 25 · prototype

```
UMoviePipelineEdGraphNodeBase * UMoviePipelineEdGraph::CreateNodeFromRuntimeNode(UMovieGraphNode * InRuntimeNode)
```

[Разбор связанной реализации](symbols-0513.md#sym-512997)

<a id="sym-512987"></a>

## UMoviePipelineEdGraph::GetPipelineGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 27 · function

```
UMovieGraphConfig * UMoviePipelineEdGraph::GetPipelineGraph() const
```

AST · строки 27–30

```
29 Возвращает CastChecked<UMovieGraphConfig>(GetOuter())
```

<a id="sym-512988"></a>

## UMoviePipelineEdGraph::InitFromRuntimeGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 32 · function

```
void UMoviePipelineEdGraph::InitFromRuntimeGraph(UMovieGraphConfig * InGraph)
```

AST · строки 32–136

```
34 Вызывает check(InGraph)
40 Объявляет — auto ClearStaleGraphNode = [this](UMovieGraphNode* RuntimeNode) { if (RuntimeNode && RuntimeNode->GraphNode && (!IsValid(RuntimeNode->GraphNode) || RuntimeNode->GraphNode->GetOuter() != this)) { RuntimeNode->GraphNode = nullptr; } };
48 Вызывает ClearStaleGraphNode(InGraph->GetInputNode())
49 Вызывает ClearStaleGraphNode(InGraph->GetOutputNode())
50 Перебор — for (const TObjectPtr<UMovieGraphNode>& RuntimeNode : InGraph->GetNodes())
52   Вызывает ClearStaleGraphNode(RuntimeNode.Get())
55 Объявляет — TMap<UMovieGraphNode*, UMoviePipelineEdGraphNodeBase*> NodeLookup;
59 Объявляет — UMovieGraphNode* InputNode = InGraph->GetInputNode();
60 Объявляет — UMoviePipelineEdGraphNodeBase* EdInputNode = Cast<UMoviePipelineEdGraphNodeBase>(InputNode->GraphNode);
61 Если (!EdInputNode)
63   Записывает в EdInputNode значение CreateNodeFromRuntimeNode<UMoviePipelineEdGraphNodeInput>(InputNode)
66 Вызывает NodeLookup.Add(InputNode, EdInputNode)
71 Объявляет — UMovieGraphNode* OutputNode = InGraph->GetOutputNode();
72 Объявляет — UMoviePipelineEdGraphNodeBase* EdOutputNode = Cast<UMoviePipelineEdGraphNodeBase>(OutputNode->GraphNode);
73 Если (!EdOutputNode)
75   Записывает в EdOutputNode значение CreateNodeFromRuntimeNode<UMoviePipelineEdGraphNodeOutput>(OutputNode)
78 Вызывает NodeLookup.Add(OutputNode, EdOutputNode)
82 Перебор — for (const TObjectPtr<UMovieGraphNode>& RuntimeNode : InGraph->GetNodes())
85   Если (RuntimeNode->GraphNode)
87     Вызывает NodeLookup.Add(RuntimeNode, Cast<UMoviePipelineEdGraphNodeBase>(RuntimeNode->GraphNode))
88     Переходит к следующей итерации — continue;
91   Если (RuntimeNode->IsA<UMovieGraphVariableNode>())
93     Вызывает NodeLookup.Add(RuntimeNode, CreateNodeFromRuntimeNode<UMoviePipelineEdGraphVariableNode>(RuntimeNode))
95   Иначе
95     Если (RuntimeNode.IsA<UMovieGraphSubgraphNode>())
97       Вызывает NodeLookup.Add(RuntimeNode, CreateNodeFromRuntimeNode<UMoviePipelineEdGraphSubgraphNode>(RuntimeNode))
99     Иначе
99       Если (RuntimeNode.IsA<UMovieGraphRerouteNode>())
101         Вызывает NodeLookup.Add(RuntimeNode, CreateNodeFromRuntimeNode<UMoviePipelineEdGraphRerouteNode>(RuntimeNode))
103       Иначе
105         Вызывает NodeLookup.Add(RuntimeNode, CreateNodeFromRuntimeNode<UMoviePipelineEdGraphNode>(RuntimeNode))
111 Перебор — for (const TPair<UMovieGraphNode*, UMoviePipelineEdGraphNodeBase*>& Pair : NodeLookup)
113   Объявляет — constexpr bool bCreateInboundLinks = false;
114   Объявляет — constexpr bool bCreateOutboundLinks = true;
115   Вызывает CreateLinks(Pair.Value, bCreateInboundLinks, bCreateOutboundLinks, NodeLookup)
133 Вызывает RegisterDelegates(InGraph)
135 Записывает в bInitialized значение true
```

<a id="sym-512989"></a>

## UMoviePipelineEdGraph::InitFromRuntimeGraph::__anonc3efb3db0102

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 41 · function

```
UMoviePipelineEdGraph::InitFromRuntimeGraph::__anonc3efb3db0102(UMovieGraphNode* RuntimeNode)
```

Лямбда AST · строки 41–47

```
40 Захват лямбды — [this]
42 Если (RuntimeNode && RuntimeNode->GraphNode && (!IsValid(RuntimeNode->GraphNode) || RuntimeNode->GraphNode->GetOuter() != this))
45   Записывает в RuntimeNode->GraphNode значение nullptr
```

<a id="sym-512990"></a>

## UMoviePipelineEdGraph::RegisterDelegates

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 138 · function

```
void UMoviePipelineEdGraph::RegisterDelegates(UMovieGraphConfig * InGraph)
```

AST · строки 138–149

```
140 Если (!InGraph->OnGraphChangedDelegate.IsBoundToObject(this))
142   Вызывает InGraph->OnGraphChangedDelegate.AddUObject(this, &UMoviePipelineEdGraph::OnGraphConfigChanged)
145 Если (!InGraph->OnGraphNodesDeletedDelegate.IsBoundToObject(this))
147   Вызывает InGraph->OnGraphNodesDeletedDelegate.AddUObject(this, &UMoviePipelineEdGraph::OnGraphNodesDeleted)
```

<a id="sym-512991"></a>

## UMoviePipelineEdGraph::CreateLinks

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 151 · function

```
void UMoviePipelineEdGraph::CreateLinks(UMoviePipelineEdGraphNodeBase * InGraphNode,bool bCreateInboundLinks,bool bCreateOutboundLinks)
```

AST · строки 151–167

```
153 Вызывает check(InGraphNode)
156 Объявляет — TMap<UMovieGraphNode*, UMoviePipelineEdGraphNodeBase*> RuntimeNodeToEdNodeMap;
158 Перебор — for (const TObjectPtr<UEdGraphNode>& EdGraphNode : Nodes)
160   Если (UMoviePipelineEdGraphNodeBase* MovieEdNode = Cast<UMoviePipelineEdGraphNodeBase>(EdGraphNode))
162     Вызывает RuntimeNodeToEdNodeMap.Add(MovieEdNode->GetRuntimeNode(), MovieEdNode)
166 Вызывает CreateLinks(InGraphNode, bCreateInboundLinks, bCreateOutboundLinks, RuntimeNodeToEdNodeMap)
```

<a id="sym-512992"></a>

## UMoviePipelineEdGraph::ReconstructGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 169 · function

```
void UMoviePipelineEdGraph::ReconstructGraph()
```

Передаёт управление OnGraphConfigChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает OnGraphConfigChanged()
```

<a id="sym-512993"></a>

## UMoviePipelineEdGraph::CreateLinks

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 174 · function

```
void UMoviePipelineEdGraph::CreateLinks(UMoviePipelineEdGraphNodeBase * InGraphNode,bool bCreateInboundLinks,bool bCreateOutboundLinks,const TMap<UMovieGraphNode *,UMoviePipelineEdGraphNodeBase * > & RuntimeNodeToEdNodeMap)
```

AST · строки 174–228

```
177 Вызывает check(InGraphNode)
178 Объявляет — const UMovieGraphNode* RuntimeNode = InGraphNode->GetRuntimeNode();
179 Вызывает check(RuntimeNode)
181 Объявляет — auto CreateLinks = [&](const TArray<UMovieGraphPin*>& Pins, EEdGraphPinDirection PrimaryDirection) { for (const UMovieGraphPin* Pin : Pins) { UEdGraphPin* EdPin = InGraphNode->FindPin(Pin->Properties.Label, PrimaryDirection); if (!EdPin) { UE_LOGF(LogMovieRenderPipeline, Error, "Invalid Pin for %ls", *Pin->Properties.Label.ToString()); continue; } for (const UMovieGraphEdge* Edge : Pin->Edges) { if (!Edge || !Edge->IsValid()) { UE_LOGF(LogMovieRenderPipeline, Error, "Invalid edge for Pin: %ls", *Pin->Properties.Label.ToString()); continue; } UMovieGraphPin* OtherPin = PrimaryDirection == EEdGraphPinDirection::EGPD_Input ? Edge->InputPin : Edge->OutputPin; if (UMoviePipelineEdGraphNodeBase* const* ConnectedGraphNode = RuntimeNodeToEdNodeMap.Find(OtherPin->Node)) { EEdGraphPinDirection SecondaryDirection = PrimaryDirection == EEdGraphPinDirection::EGPD_Input ? EEdGraphPinDirection::EGPD_Output : EEdGraphPinDirection::EGPD_Input; if (UEdGraphPin* OutEdPin = (*ConnectedGraphNode)->FindPin(OtherPin->Properties.Label, SecondaryDirection)) { OutEdPin->MakeLinkTo(EdPin); } else { UE_LOGF(LogMovieRenderPipeline, Error, "Could not create link to Pin %ls from Node %ls", *Pin->Properties.Label.ToString(), *OtherPin->Node->GetFName().ToString()); continue; } } } } };
220 Если (bCreateInboundLinks)
222   Вызывает CreateLinks(RuntimeNode->GetInputPins(), EEdGraphPinDirection::EGPD_Input)
224 Если (bCreateOutboundLinks)
226   Вызывает CreateLinks(RuntimeNode->GetOutputPins(), EEdGraphPinDirection::EGPD_Output)
```

<a id="sym-512994"></a>

## UMoviePipelineEdGraph::CreateLinks::__anonc3efb3db0202

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 182 · function

```
UMoviePipelineEdGraph::CreateLinks::__anonc3efb3db0202(const TArray<UMovieGraphPin*>& Pins, EEdGraphPinDirection PrimaryDirection)
```

Лямбда AST · строки 182–218

```
181 Захват лямбды — [&]
183 Перебор — for (const UMovieGraphPin* Pin : Pins)
185   Объявляет — UEdGraphPin* EdPin = InGraphNode->FindPin(Pin->Properties.Label, PrimaryDirection);
186   Если (!EdPin)
188     Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Invalid Pin for %ls", *Pin->Properties.Label.ToString())
189     Переходит к следующей итерации — continue;
192   Перебор — for (const UMovieGraphEdge* Edge : Pin->Edges)
194     Если (!Edge || !Edge->IsValid())
196       Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Invalid edge for Pin: %ls", *Pin->Properties.Label.ToString())
197       Переходит к следующей итерации — continue;
200     Объявляет — UMovieGraphPin* OtherPin = PrimaryDirection == EEdGraphPinDirection::EGPD_Input ? Edge->InputPin : Edge->OutputPin;
202     Если (UMoviePipelineEdGraphNodeBase* const* ConnectedGraphNode = RuntimeNodeToEdNodeMap.Find(OtherPin->Node))
204       Объявляет — EEdGraphPinDirection SecondaryDirection = PrimaryDirection == EEdGraphPinDirection::EGPD_Input ? EEdGraphPinDirection::EGPD_Output : EEdGraphPinDirection::EGPD_Input;
206       Если (UEdGraphPin* OutEdPin = (*ConnectedGraphNode)->FindPin(OtherPin->Properties.Label, SecondaryDirection))
208         Вызывает OutEdPin->MakeLinkTo(EdPin)
210       Иначе
212         Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Could not create link to Pin %ls from Node %ls", *Pin->Properties.Label.ToString(), *OtherPin->Node->GetFName().ToString())
213         Переходит к следующей итерации — continue;
```

<a id="sym-512995"></a>

## UMoviePipelineEdGraph::OnGraphConfigChanged

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 230 · function

```
void UMoviePipelineEdGraph::OnGraphConfigChanged()
```

AST · строки 230–238

```
234 Перебор — for (const TObjectPtr<UEdGraphNode>& Node: Nodes)
236   Вызывает Node->ReconstructNode()
```

<a id="sym-512996"></a>

## UMoviePipelineEdGraph::OnGraphNodesDeleted

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 240 · function

```
void UMoviePipelineEdGraph::OnGraphNodesDeleted(TArray<UMovieGraphNode * > DeletedNodes)
```

AST · строки 240–264

```
242 Объявляет — TArray<TObjectPtr<UEdGraphNode>> EdGraphNodesToDelete;
244 Перебор — for (const TObjectPtr<UEdGraphNode>& Node : Nodes)
246   Если (!Node)
248     Переходит к следующей итерации — continue;
251   Если (const UMoviePipelineEdGraphNodeBase* GraphNode = Cast<UMoviePipelineEdGraphNodeBase>(Node.Get()))
253     Если (DeletedNodes.Contains(GraphNode->GetRuntimeNode()))
255       Вызывает EdGraphNodesToDelete.Add(Node)
260 Перебор — for (TObjectPtr<UEdGraphNode>& EdNodeToDelete : EdGraphNodesToDelete)
262   Вызывает RemoveNode(EdNodeToDelete)
```

<a id="sym-512997"></a>

## UMoviePipelineEdGraph::CreateNodeFromRuntimeNode

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.cpp, строка 267 · function

```
UMoviePipelineEdGraphNodeBase * UMoviePipelineEdGraph::CreateNodeFromRuntimeNode(UMovieGraphNode * InRuntimeNode)
```

AST · строки 267–277

```
269 Объявляет — const bool bSelectNewNode = false;
271 Объявляет — FGraphNodeCreator<T> NodeCreator(*this);
272 Объявляет — UMoviePipelineEdGraphNodeBase* NewNode = NodeCreator.CreateNode(bSelectNewNode);
273 Вызывает NewNode->Construct(InRuntimeNode)
274 Вызывает NodeCreator.Finalize()
276 Возвращает NewNode
```

<a id="sym-512998"></a>

## UMoviePipelineEdGraph::InitFromRuntimeGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.h, строка 31 · prototype

```
void UMoviePipelineEdGraph::InitFromRuntimeGraph(UMovieGraphConfig * InGraph)
```

[Разбор связанной реализации](symbols-0513.md#sym-512988)

Комментарий исходника

```
Initialize this Editor Graph from a Runtime Graph.

This is typically called when the editor representation of the runtime graph is initially created (in order to ensure there are editor
equivalents of all runtime nodes, connections, etc). However, it can also be called to ensure that all runtime objects have editor
equivalents even after initial editor graph creation. This can be useful when, for example, nodes are created via the Python API (which
creates runtime nodes), and editor nodes need to be created afterwards.
```

<a id="sym-512999"></a>

## UMoviePipelineEdGraph::RegisterDelegates

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.h, строка 34 · prototype

```
void UMoviePipelineEdGraph::RegisterDelegates(UMovieGraphConfig * InGraph)
```

[Разбор связанной реализации](symbols-0513.md#sym-512990)

Комментарий исходника

```
Register delegates that relate to the runtime graph.
```

<a id="sym-513000"></a>

## UMoviePipelineEdGraph::GetPipelineGraph

Plugins/MovieScene/MovieRenderPipeline/Source/MovieRenderPipelineEditor/Private/Graph/MovieEdGraph.h, строка 37 · prototype

```
class:UMovieGraphConfig * UMoviePipelineEdGraph::GetPipelineGraph() const
```

[Разбор связанной реализации](symbols-0513.md#sym-512987)

Комментарий исходника

```
Returns the runtime UMovieGraphConfig that contains this editor graph
```

