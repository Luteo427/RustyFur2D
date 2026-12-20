# Записи 185001–186000

[По модулям](README.md) · [Предыдущий том](symbols-0185.md) · [Следующий том](symbols-0187.md)

<a id="sym-185001"></a>

## UTransformationFadeCurveFunctionLogarithmic::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 380 · function

```
const double UTransformationFadeCurveFunctionLogarithmic::GetFadeOutCurveValue(const double FadeFraction) const
```

AST · строки 380–387

```
383 Вызывает check(FadeFraction <= 1.f)
384 Вызывает check(FadeFraction >= 0.f)
386 Возвращает FMath::Pow(-FadeFraction + 1.0, FadeCurve)
```

<a id="sym-185002"></a>

## UTransformationFadeCurveFunctionSigmoid::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 389 · function

```
const double UTransformationFadeCurveFunctionSigmoid::GetFadeInCurveValue(const double FadeFraction) const
```

AST · строки 389–416

```
392 Вызывает check(FadeFraction <= 1.f)
393 Вызывает check(FadeFraction >= 0.f)
394 Вызывает check(WaveformTransformationFadePrivate::XMultiplier > 0.0)
396 Если (FadeFraction == 0.f || FadeFraction == 1.f)
398   Возвращает FadeFraction
401 Объявляет — double CurveValue = 1;
402 Объявляет — const double x = FadeFraction;
403 Объявляет — const double a = static_cast<float>(-FMath::Clamp(SigmoidFadeCurve, 0.1f, 1.0f));
404 Объявляет — const double k = 20 * FMath::Pow(a, 5);
406 Если (FadeFraction <= 0.5)
408   Записывает в CurveValue значение -(FMath::Tanh(k * PI * FMath::LogX(10, WaveformTransformationFadePrivate::XMultiplier * x) + ((k * PI) / 2))) / 2 + 0.5
410 Иначе
412   Записывает в CurveValue значение (FMath::Tanh(k * PI * FMath::LogX(10, WaveformTransformationFadePrivate::XMultiplier * (-x + 1)) + ((k * PI) / 2))) / 2 + 0.5
415 Возвращает CurveValue
```

<a id="sym-185003"></a>

## UTransformationFadeCurveFunctionSigmoid::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFade.cpp, строка 418 · function

```
const double UTransformationFadeCurveFunctionSigmoid::GetFadeOutCurveValue(const double FadeFraction) const
```

AST · строки 418–445

```
421 Вызывает check(FadeFraction <= 1.f)
422 Вызывает check(FadeFraction >= 0.f)
423 Вызывает check(WaveformTransformationFadePrivate::XMultiplier > 0.0)
425 Если (FadeFraction == 0.f || FadeFraction == 1.f)
427   Возвращает 1.0 - FadeFraction
430 Объявляет — double CurveValue = 1;
431 Объявляет — const double x = FadeFraction;
432 Объявляет — const double a = static_cast<float>(FMath::Clamp(SigmoidFadeCurve, 0.1f, 1.0f));
433 Объявляет — const double k = 20 * FMath::Pow(a, 5);
435 Если (FadeFraction <= 0.5)
437   Записывает в CurveValue значение -(FMath::Tanh(k * PI * FMath::LogX(10, WaveformTransformationFadePrivate::XMultiplier * x) + ((k * PI) / 2))) / 2 + 0.5
439 Иначе
441   Записывает в CurveValue значение (FMath::Tanh(k * PI * FMath::LogX(10, WaveformTransformationFadePrivate::XMultiplier * (-x + 1)) + ((k * PI) / 2))) / 2 + 0.5
444 Возвращает CurveValue
```

<a id="sym-185004"></a>

## FWaveformTransformationFadeCustomization::MakeInstance

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFadeCustomization.cpp, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FWaveformTransformationFadeCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWaveformTransformationFadeCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает MakeShareable(new FWaveformTransformationFadeCustomization)
```

<a id="sym-185005"></a>

## FWaveformTransformationFadeCustomization::CustomizeHeader

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFadeCustomization.cpp, строка 17 · function

```
void FWaveformTransformationFadeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 17–24

```
20 Объявляет — constexpr bool bDisplayDefaultPropertyButtons = false;
22 Операция — HeaderRow.NameContent()[PropertyHandle->CreatePropertyNameWidget()] .ValueContent()[PropertyHandle->CreatePropertyValueWidget(bDisplayDefaultPropertyButtons)]
```

<a id="sym-185006"></a>

## FWaveformTransformationFadeCustomization::CustomizeChildren

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFadeCustomization.cpp, строка 26 · function

```
void FWaveformTransformationFadeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 26–35

```
29 Объявляет — TSharedPtr<IPropertyHandle> FadeRegionHandle = PropertyHandle->GetChildHandle(UWaveformTransformationFade::GetFadeRegionsPropertyName());
31 Если (FadeRegionHandle && FadeRegionHandle->IsValidHandle())
33   Вызывает ChildBuilder.AddProperty(FadeRegionHandle.ToSharedRef())
```

<a id="sym-185007"></a>

## FWaveformTransformationFadeCustomization::MakeInstance

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFadeCustomization.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FWaveformTransformationFadeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0186.md#sym-185004)

<a id="sym-185008"></a>

## FWaveformTransformationFadeCustomization::CustomizeHeader

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFadeCustomization.h, строка 14 · prototype

```
void FWaveformTransformationFadeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0186.md#sym-185005)

<a id="sym-185009"></a>

## FWaveformTransformationFadeCustomization::CustomizeChildren

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationFadeCustomization.h, строка 16 · prototype

```
void FWaveformTransformationFadeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0186.md#sym-185006)

<a id="sym-185010"></a>

## __anon665060b70111::GetAdjustedCuePoints

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 20 · function

```
const TArray<FSoundWaveCuePoint> __anon665060b70111::GetAdjustedCuePoints(const TArray<FSoundWaveCuePoint> & InCuePoints,const int64 InStartFrameOffset,bool bRemoveTrimmed=false)
```

AST · строки 20–62

```
22 Вызывает check(InStartFrameOffset >= 0)
23 Если (InStartFrameOffset == 0)
25   Возвращает InCuePoints
28 Объявляет — TArray<FSoundWaveCuePoint> FilteredAndAdjustedCuePoints;
29 Вызывает FilteredAndAdjustedCuePoints.Reserve(InCuePoints.Num())
31 Перебор — for (const FSoundWaveCuePoint& Marker : InCuePoints)
33   Объявляет — const int64 NewPosition = Marker.FramePosition - InStartFrameOffset;
35   Если (NewPosition < 0 && bRemoveTrimmed)
38     Если (!Marker.IsLoopRegion() || Marker.FrameLength + NewPosition <= 0)
40       Переходит к следующей итерации — continue;
44   Объявляет — FSoundWaveCuePoint FilteredMarker = Marker;
46   Если (FilteredMarker.IsLoopRegion())
49     Если (NewPosition < 0 && FilteredMarker.FrameLength + NewPosition > 0)
51       Обновляет FilteredMarker.FrameLength операцией += с NewPosition
54     Записывает в FilteredMarker.FrameLength значение FMath::Max(FilteredMarker.FrameLength, UWaveCueArray::MinLoopSize)
57   Записывает в FilteredMarker.FramePosition значение FMath::Max(NewPosition, 0)
58   Вызывает FilteredAndAdjustedCuePoints.Add(FilteredMarker)
61 Возвращает FilteredAndAdjustedCuePoints
```

<a id="sym-185011"></a>

## FWaveTransformationMarkers::FWaveTransformationMarkers

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 65 · function

```
FWaveTransformationMarkers::FWaveTransformationMarkers(double InStartLoopTime,double InEndLoopTime)
```

AST · строки 65–67

```
66 Инициализирует — : StartLoopTime(InStartLoopTime) , EndLoopTime(InEndLoopTime)
67 Пустое тело функции.
```

<a id="sym-185012"></a>

## FWaveTransformationMarkers::ProcessAudio

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 69 · function

```
void FWaveTransformationMarkers::ProcessAudio(Audio::FWaveformTransformationWaveInfo & InOutWaveInfo) const
```

AST · строки 69–143

```
71 Вызывает check(InOutWaveInfo.SampleRate > 0.f && InOutWaveInfo.Audio != nullptr)
73 Объявляет — Audio::FAlignedFloatBuffer& InputAudio = *InOutWaveInfo.Audio;
76 Вызывает check(InOutWaveInfo.NumChannels > 0)
79 Объявляет — int32 InputAudioNum = InputAudio.Num();
80 Объявляет — const int32 ExtraSamples = InputAudioNum % InOutWaveInfo.NumChannels;
81 Если (ExtraSamples > 0)
83   Обновляет InputAudioNum операцией -= с ExtraSamples
85   Вызывает UE_LOGF(LogWaveformTransformation, Log, "Invalid number of Samples, number of samples not divisible by the channel count.")
88 Если (InputAudioNum < InOutWaveInfo.NumChannels)
90   Завершает вызов без значения
93 Вызывает check(StartLoopTime >= 0)
94 Вызывает check(InOutWaveInfo.NumChannels > 0)
96 Объявляет — const int32 LastInputAudioIndex = InputAudioNum - 1;
97 Объявляет — const int32 NumChannelsMinusOne = InOutWaveInfo.NumChannels - 1;
98 Объявляет — const int32 FirstSampleOfLastFrame = LastInputAudioIndex - NumChannelsMinusOne;
99 Объявляет — int32 StartSample = FMath::Min(FMath::FloorToInt32(StartLoopTime * InOutWaveInfo.SampleRate) * InOutWaveInfo.NumChannels, FirstSampleOfLastFrame);
100 Объявляет — int32 EndSample = LastInputAudioIndex;
101 Вызывает check(StartSample <= LastInputAudioIndex)
103 Если (EndLoopTime > 0.f)
105   Объявляет — const int32 EndFrame = FMath::RoundToInt32(EndLoopTime * InOutWaveInfo.SampleRate);
106   Записывает в EndSample значение EndFrame * InOutWaveInfo.NumChannels + NumChannelsMinusOne
109   Записывает в EndSample значение FMath::Min(EndSample, LastInputAudioIndex)
112 Если (StartSample > EndSample - NumChannelsMinusOne)
114   Записывает в StartSample значение FMath::Max(EndSample - NumChannelsMinusOne, 0)
117 Объявляет — const int32 FinalSize = (EndSample - StartSample) + 1;
118 Вызывает check(StartSample + FinalSize <= InputAudioNum)
119 Вызывает check(FinalSize % InOutWaveInfo.NumChannels == 0)
120 Вызывает check(StartSample >= 0)
122 Вызывает ensure(StartSample % InOutWaveInfo.NumChannels == 0)
124 Записывает в InOutWaveInfo.StartSampleOffset значение StartSample
125 Записывает в InOutWaveInfo.NumEditedSamples значение FinalSize
128 Если (FinalSize == InputAudioNum)
130   Завершает вызов без значения
134 Объявляет — TArray<float> TempBuffer;
135 Вызывает TempBuffer.AddUninitialized(FinalSize)
137 Вызывает FMemory::Memcpy(TempBuffer.GetData(), &InputAudio[StartSample], FinalSize * sizeof(float))
139 Вызывает InputAudio.Empty()
140 Вызывает InputAudio.AddUninitialized(FinalSize)
142 Вызывает FMemory::Memcpy(InputAudio.GetData(), TempBuffer.GetData(), FinalSize * sizeof(float))
```

<a id="sym-185013"></a>

## UWaveformTransformationMarkers::UWaveformTransformationMarkers

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 145 · function

```
UWaveformTransformationMarkers::UWaveformTransformationMarkers(const FObjectInitializer & ObjectInitializer)
```

AST · строки 145–153

```
145 Инициализирует — : Super(ObjectInitializer)
147 Если (Markers == nullptr)
149   Записывает в Markers значение ObjectInitializer.CreateDefaultSubobject<UWaveCueArray>(this, TEXT("Markers"))
152 Вызывает Markers->CueChanged.BindLambda([this]() { SetLoopPreviewing(); })
```

<a id="sym-185014"></a>

## UWaveformTransformationMarkers::UWaveformTransformationMarkers::__anon665060b70202

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 152 · function

```
UWaveformTransformationMarkers::UWaveformTransformationMarkers::__anon665060b70202()
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — [this]
152 Вызывает SetLoopPreviewing()
```

<a id="sym-185015"></a>

## UWaveformTransformationMarkers::PostEditChangeProperty

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 156 · function

```
void UWaveformTransformationMarkers::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 156–170

```
158 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
160 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
161 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformTransformationMarkers, Markers))
163   Вызывает check(Markers)
164   Вызывает SetLoopPreviewing()
166 Иначе
168   Вызывает OnTransformationChanged.ExecuteIfBound(true)
```

<a id="sym-185016"></a>

## UWaveformTransformationMarkers::PostEditUndo

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 172 · function

```
void UWaveformTransformationMarkers::PostEditUndo()
```

AST · строки 172–177

```
174 Вызывает AdjustLoopPreviewIfNotAligned()
176 Вызывает Super::PostEditUndo()
```

<a id="sym-185017"></a>

## UWaveformTransformationMarkers::CreateTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 180 · function

```
Audio::FTransformationPtr UWaveformTransformationMarkers::CreateTransformation() const
```

AST · строки 180–183

```
182 Возвращает MakeUnique<FWaveTransformationMarkers>(StartLoopTime, EndLoopTime)
```

<a id="sym-185018"></a>

## UWaveformTransformationMarkers::UpdateConfiguration

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 185 · function

```
void UWaveformTransformationMarkers::UpdateConfiguration(FWaveTransformUObjectConfiguration & InOutConfiguration)
```

AST · строки 185–239

```
187 Вызывает check(Markers != nullptr)
188 Вызывает Markers->InitMarkersIfNotSet(InOutConfiguration.WaveCues)
190 Объявляет — const float InOutDuration = InOutConfiguration.EndTime - InOutConfiguration.StartTime;
193 Вызывает check(InOutConfiguration.SampleRate > 0.f)
194 Вызывает check(InOutConfiguration.StartTime >= 0.f)
195 Вызывает check(InOutDuration > 0.f)
197 Записывает в StartFrameOffset значение static_cast<int64>(InOutConfiguration.StartTime * InOutConfiguration.SampleRate)
198 Записывает в SampleRate значение InOutConfiguration.SampleRate
199 Записывает в AvailableWaveformDuration значение InOutDuration
200 Записывает в NumChannels значение InOutConfiguration.NumChannels
201 Записывает в NumAvailableSamples значение static_cast<int64>(InOutDuration * SampleRate * NumChannels)
203 Если (!bHasLoggedCutByLoop)
205   Перебор — for (FSoundWaveCuePoint& CuePoint : Markers->CuesAndLoops)
207     Если (!CuePoint.IsLoopRegion())
209       Переходит к следующей итерации — continue;
212     Объявляет — const int64 LoopStartSample = CuePoint.FramePosition;
213     Объявляет — const int64 LoopEndSample = CuePoint.FramePosition + CuePoint.FrameLength;
214     Объявляет — const int64 EndSample = FMath::RoundToInt64(InOutConfiguration.EndTime * SampleRate) * NumChannels;
216     Если ((StartFrameOffset > LoopStartSample && StartFrameOffset < LoopEndSample) || (LoopEndSample > EndSample && LoopStartSample < LoopEndSample))
218       Записывает в bHasLoggedCutByLoop значение true
220       Вызывает UE_LOGF(LogWaveformTransformation, Log, "Cutting a loop point with a trim!")
225 Если (!bCachedIsPreviewingLoopRegion)
227   Записывает в bCachedSoundWaveLoopState значение InOutConfiguration.bCachedSoundWaveLoopState
229 Иначе
231   Записывает в InOutConfiguration.StartTime значение StartLoopTime
235 Записывает в bCachedIsPreviewingLoopRegion значение bIsPreviewingLoopRegion
237 Записывает в InOutConfiguration.bIsPreviewingLoopRegion значение bIsPreviewingLoopRegion
238 Записывает в InOutConfiguration.bCachedSoundWaveLoopState значение bCachedSoundWaveLoopState
```

<a id="sym-185019"></a>

## UWaveformTransformationMarkers::OverwriteTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 241 · function

```
void UWaveformTransformationMarkers::OverwriteTransformation()
```

AST · строки 241–245

```
243 Вызывает check(Markers != nullptr)
244 Вызывает Markers->Reset()
```

<a id="sym-185020"></a>

## UWaveformTransformationMarkers::ModifyMarkerLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 248 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UWaveformTransformationMarkers::ModifyMarkerLoopRegion(ELoopModificationControls Modification) const
```

AST · строки 248–252

```
250 Вызывает check(Markers != nullptr)
251 Вызывает Markers->ModifyMarkerLoop.ExecuteIfBound(Modification)
```

<a id="sym-185021"></a>

## UWaveformTransformationMarkers::CycleMarkerLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 254 · function

```
void UWaveformTransformationMarkers::CycleMarkerLoopRegion(ELoopModificationControls Modification) const
```

AST · строки 254–258

```
256 Вызывает check(Markers != nullptr)
257 Вызывает Markers->CycleMarkerLoop.ExecuteIfBound(Modification)
```

<a id="sym-185022"></a>

## UWaveformTransformationMarkers::ModifyMarkerLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 261 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UWaveformTransformationMarkers::ModifyMarkerLoopRegion(ELoopModificationControls Modification,const TArray<float> & PCMArray,float NoiseThreshold)
```

AST · строки 261–388

```
263 Вызывает check(Markers != nullptr)
265 Объявляет — FSoundWaveCuePoint* LoopRegion = GetSelectedMarker();
267 Если (LoopRegion == nullptr)
269   Завершает вызов без значения
272 Вызывает check(Markers)
273 Вызывает check(NumChannels > 0)
274 Вызывает check(NumAvailableSamples > 0)
275 Вызывает check(SizeIncrements.Num() > 0)
276 Вызывает check(SelectedIncrement < SizeIncrements.Num() && SelectedIncrement >= 0)
278 Объявляет — const int64 FramesToShift = static_cast<int64>((SizeIncrements[SelectedIncrement] / 1000.0f) * SampleRate);
280 Если (GEditor && GEditor->Trans)
282   Вызывает GEditor->BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("ModifyingMarkerFrame", "Modifying Marker"), nullptr)
285 Вызывает Markers->Modify()
286 Объявляет — const int64 MaxTotalFrames = static_cast<int64>(NumAvailableSamples) / static_cast<int64>(NumChannels);
287 Вызывает check(MaxTotalFrames > 0)
289 Выбор ветви — switch (Modification)
291   Ветка ELoopModificationControls::None
292     Выходит из ближайшего цикла или switch — break;
293   Ветка ELoopModificationControls::LeftHandleIncrement
295     Обновляет LoopRegion->FramePosition операцией -= с FramesToShift
296     Обновляет LoopRegion->FrameLength операцией += с FramesToShift
298     Выходит из ближайшего цикла или switch — break;
299   Ветка ELoopModificationControls::LeftHandleDecrement
301     Обновляет LoopRegion->FramePosition операцией += с FramesToShift
302     Обновляет LoopRegion->FrameLength операцией -= с FramesToShift
304     Выходит из ближайшего цикла или switch — break;
305   Ветка ELoopModificationControls::RightHandleIncrement
307     Обновляет LoopRegion->FrameLength операцией += с FramesToShift
309     Выходит из ближайшего цикла или switch — break;
310   Ветка ELoopModificationControls::RightHandleDecrement
312     Обновляет LoopRegion->FrameLength операцией -= с FramesToShift
314     Выходит из ближайшего цикла или switch — break;
315   Ветка ELoopModificationControls::IncreaseIncrement
317     Если (SelectedIncrement < SizeIncrements.Num() - 1)
319       Операция — ++SelectedIncrement
322     Выходит из ближайшего цикла или switch — break;
323   Ветка ELoopModificationControls::DecreaseIncrement
325     Если (SelectedIncrement > 0)
327       Операция — --SelectedIncrement
330     Выходит из ближайшего цикла или switch — break;
331   Ветка ELoopModificationControls::LeftHandleNextZeroCrossing
333     Объявляет — const int64 StartFrame = (LoopRegion->FramePosition);
334     Объявляет — const int64 EndFrame = 0;
336     Объявляет — const int64 FramesToMove = GetFramesToNextZeroCrossing(StartFrame, EndFrame, PCMArray, false, NoiseThreshold, NumChannels);
338     Обновляет LoopRegion->FramePosition операцией -= с FramesToMove
339     Обновляет LoopRegion->FrameLength операцией += с FramesToMove
341     Выходит из ближайшего цикла или switch — break;
342   Ветка ELoopModificationControls::LeftHandlePreviousZeroCrossing
344     Объявляет — const int64 StartFrame = (LoopRegion->FramePosition);
346     Объявляет — const int64 EndFrame = FMath::Min((LoopRegion->FramePosition + LoopRegion->FrameLength), MaxTotalFrames-1);
348     Объявляет — const int64 FramesToMove = GetFramesToNextZeroCrossing(StartFrame, EndFrame, PCMArray, true, NoiseThreshold, NumChannels);
350     Обновляет LoopRegion->FramePosition операцией += с FramesToMove
351     Обновляет LoopRegion->FrameLength операцией -= с FramesToMove
353     Выходит из ближайшего цикла или switch — break;
354   Ветка ELoopModificationControls::RightHandleNextZeroCrossing
357     Объявляет — const int64 StartFrame = FMath::Min((LoopRegion->FramePosition + LoopRegion->FrameLength), MaxTotalFrames - 1);
358     Объявляет — const int64 EndFrame = MaxTotalFrames - 1;
360     Обновляет LoopRegion->FrameLength операцией += с GetFramesToNextZeroCrossing(StartFrame, EndFrame, PCMArray, true, NoiseThreshold, NumChannels)
362     Выходит из ближайшего цикла или switch — break;
363   Ветка ELoopModificationControls::RightHandlePreviousZeroCrossing
365     Объявляет — const int64 StartFrame = FMath::Min((LoopRegion->FramePosition + LoopRegion->FrameLength), MaxTotalFrames - 1);
366     Объявляет — const int64 EndFrame = LoopRegion->FramePosition;
368     Обновляет LoopRegion->FrameLength операцией -= с GetFramesToNextZeroCrossing(StartFrame, EndFrame, PCMArray, false, NoiseThreshold, NumChannels)
370   Ветка default
371     Выходит из ближайшего цикла или switch — break;
375 Записывает в LoopRegion->FramePosition значение FMath::Clamp(LoopRegion->FramePosition, 0, MaxTotalFrames - 1)
378 Записывает в LoopRegion->FrameLength значение FMath::Max(LoopRegion->FrameLength, Markers->MinLoopSize)
380 Вызывает PreviewSelectedLoop()
382 Если (GEditor && GEditor->Trans)
384   Вызывает GEditor->EndTransaction()
387 Вызывает OnTransformationChanged.ExecuteIfBound(true)
```

<a id="sym-185023"></a>

## UWaveformTransformationMarkers::CycleMarkerLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 390 · function

```
void UWaveformTransformationMarkers::CycleMarkerLoopRegion(ELoopModificationControls Modification)
```

AST · строки 390–452

```
392 Вызывает check(Markers != nullptr)
394 Объявляет — const int32 MarkerArrayLength = Markers->CuesAndLoops.Num();
396 Объявляет — FSoundWaveCuePoint* SelectedCuePointPtr = nullptr;
399 Если (Markers->SelectedCue == INDEX_NONE && MarkerArrayLength > 0)
401   Выбор ветви — switch (Modification)
403     Ветка ELoopModificationControls::SelectNextLoop
405       Записывает в Markers->SelectedCue значение Markers->CuesAndLoops[0].CuePointID
406       Записывает в SelectedCuePointPtr значение &Markers->CuesAndLoops[0]
408       Выходит из ближайшего цикла или switch — break;
409     Ветка ELoopModificationControls::SelectPreviousLoop
411       Записывает в Markers->SelectedCue значение Markers->CuesAndLoops[MarkerArrayLength - 1].CuePointID
412       Записывает в SelectedCuePointPtr значение &Markers->CuesAndLoops[MarkerArrayLength - 1]
414       Выходит из ближайшего цикла или switch — break;
415     Ветка default
416       Выходит из ближайшего цикла или switch — break;
418   Завершает вызов без значения
422 Цикл — for (int i = 0; i < MarkerArrayLength; i++)
424   Если (Markers->CuesAndLoops[i].CuePointID == Markers->SelectedCue)
427     Если (Modification == ELoopModificationControls::SelectNextLoop)
429       Записывает в Markers->SelectedCue значение Markers->CuesAndLoops[(i + 1) % MarkerArrayLength].CuePointID
430       Записывает в SelectedCuePointPtr значение &Markers->CuesAndLoops[(i + 1) % MarkerArrayLength]
431       Выходит из ближайшего цикла или switch — break;
433     Иначе
433       Если (Modification == ELoopModificationControls::SelectPreviousLoop)
435         Записывает в Markers->SelectedCue значение Markers->CuesAndLoops[(i - 1 + MarkerArrayLength) % MarkerArrayLength].CuePointID
436         Записывает в SelectedCuePointPtr значение &Markers->CuesAndLoops[(i - 1 + MarkerArrayLength) % MarkerArrayLength]
437         Выходит из ближайшего цикла или switch — break;
442 Если (SelectedCuePointPtr && SelectedCuePointPtr->IsLoopRegion())
444   Вызывает PreviewSelectedLoop()
446 Иначе
448   Вызывает ResetLoopPreviewing()
451 Вызывает OnTransformationChanged.ExecuteIfBound(false)
```

<a id="sym-185024"></a>

## UWaveformTransformationMarkers::GetFramesToNextZeroCrossing

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 454 · function

```
int64 UWaveformTransformationMarkers::GetFramesToNextZeroCrossing(int64 StartFrame,int64 EndFrame,const TArray<float> & PCMArray,bool bCheckIncrementing,float NoiseThreshold,int ChannelCount)
```

AST · строки 454–503

```
456 Вызывает check(ChannelCount > 0)
457 Вызывает check(PCMArray.Num() > 0)
459 Вызывает check(StartFrame >= 0)
460 Вызывает check(StartFrame <= (PCMArray.Num() / ChannelCount) - 1)
461 Вызывает check(EndFrame >= 0)
462 Вызывает check(EndFrame <= (PCMArray.Num() / ChannelCount) - 1)
464 Объявляет — int64 FramesMoved = 0;
466 Объявляет — bool bAllSamplesPositiveLastHighNoise = false;
467 Объявляет — bool bAllSamplesNegativeLastHighNoise = false;
470 Записывает в StartFrame значение FMath::Clamp(StartFrame, 0, (PCMArray.Num() / ChannelCount) - 1)
471 Записывает в EndFrame значение FMath::Clamp(EndFrame, 0, (PCMArray.Num() / ChannelCount) - 1)
473 Если (bCheckIncrementing)
475   Вызывает check(EndFrame >= StartFrame)
477   Цикл — for (int64 i = StartFrame; i < EndFrame; i++)
479     Если (CheckZeroCrossingFrame(i * ChannelCount, PCMArray, bAllSamplesPositiveLastHighNoise, bAllSamplesNegativeLastHighNoise, NoiseThreshold, ChannelCount))
481       Возвращает FramesMoved
484     Операция — FramesMoved++
487 Иначе
489   Вызывает check(StartFrame >= EndFrame)
491   Цикл — for (int64 i = StartFrame; i >= EndFrame; i--)
493     Если (CheckZeroCrossingFrame(i * ChannelCount, PCMArray, bAllSamplesPositiveLastHighNoise, bAllSamplesNegativeLastHighNoise, NoiseThreshold, ChannelCount))
495       Возвращает FramesMoved
498     Операция — FramesMoved++
502 Возвращает 0
```

<a id="sym-185025"></a>

## UWaveformTransformationMarkers::CheckZeroCrossingFrame

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 505 · function

```
int64 UWaveformTransformationMarkers::CheckZeroCrossingFrame(int64 CurrentSample,const TArray<float> & PCMArray,bool & bAllSamplesPositiveLastHighNoise,bool & bAllSamplesNegativeLastHighNoise,float NoiseThreshold,int ChannelCount)
```

AST · строки 505–556

```
507 Вызывает check(ChannelCount > 0)
508 Вызывает check(CurrentSample % ChannelCount == 0)
510 Если (CurrentSample + ChannelCount > PCMArray.Num())
512   Возвращает 0
515 Объявляет — int32 PositiveSampleCount = 0;
516 Объявляет — int32 NegativeSampleCount = 0;
517 Объявляет — int32 LowNoiseSampleCount = 0;
520 Цикл — for (int32 ChannelNum = 0; ChannelNum < ChannelCount; ChannelNum++)
522   Объявляет — const float FrameValue = PCMArray[CurrentSample + ChannelNum];
525   Если (FrameValue >= -NoiseThreshold && FrameValue <= NoiseThreshold)
527     Операция — ++NegativeSampleCount
528     Операция — ++PositiveSampleCount
529     Операция — ++LowNoiseSampleCount
531   Иначе
531     Если (FrameValue < 0)
533       Операция — ++NegativeSampleCount
535     Иначе
537       Операция — ++PositiveSampleCount
541 Объявляет — bool bAllSamplesPositive = PositiveSampleCount == ChannelCount;
542 Объявляет — bool bAllSamplesNegative = NegativeSampleCount == ChannelCount;
543 Объявляет — bool bAllSamplesLowNoise = LowNoiseSampleCount == ChannelCount;
547 Объявляет — bool bZeroCrossingOccurred = (bAllSamplesPositive && bAllSamplesNegativeLastHighNoise && !bAllSamplesLowNoise) || (bAllSamplesNegative && bAllSamplesPositiveLastHighNoise && !bAllSamplesLowNoise);
549 Если (!bAllSamplesLowNoise)
551   Записывает в bAllSamplesPositiveLastHighNoise значение bAllSamplesPositive
552   Записывает в bAllSamplesNegativeLastHighNoise значение bAllSamplesNegative
555 Возвращает bZeroCrossingOccurred
```

<a id="sym-185026"></a>

## UWaveformTransformationMarkers::IsLoopRegionActive

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 558 · function

```
bool UWaveformTransformationMarkers::IsLoopRegionActive() const
```

AST · строки 558–566

```
560 Если (bIsPreviewingLoopRegion || EndLoopTime != -1.0)
562   Возвращает true
565 Возвращает false
```

<a id="sym-185027"></a>

## UWaveformTransformationMarkers::SetLoopPreviewing

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 568 · function

```
void UWaveformTransformationMarkers::SetLoopPreviewing()
```

AST · строки 568–635

```
570 Вызывает check(Markers)
571 Объявляет — bool bIsSelectedCuePresent = false;
572 Объявляет — bool bTransformationChanged = false;
573 Объявляет — bool bTransformationChangedWithoutMarkingDirty = false;
575 Перебор — for (FSoundWaveCuePoint& CuePoint : Markers->CuesAndLoops)
577   Если (!bIsSelectedCuePresent && Markers->SelectedCue == CuePoint.CuePointID)
579     Записывает в bIsSelectedCuePresent значение true
581     Если (!CuePoint.IsLoopRegion())
583       Записывает в bTransformationChanged значение ResetLoopPreviewing()
587   Если (CuePoint.IsLoopRegion())
589     Если (CuePoint.FrameLength < Markers->MinLoopSize)
591       Записывает в CuePoint.FrameLength значение FMath::Max(Markers->MinLoopSize, static_cast<int64>(AvailableWaveformDuration * SampleRate * 0.1f))
592       Записывает в bTransformationChanged значение true
595     Если (Markers->SelectedCue == CuePoint.CuePointID && !IsLoopRegionActive())
597       Записывает в bTransformationChangedWithoutMarkingDirty значение true
598       Вызывает PreviewSelectedLoop()
602     Если (IsLoopRegionActive() && Markers->SelectedCue == CuePoint.CuePointID)
604       Вызывает check(SampleRate > 0.f)
605       Вызывает check(EndLoopTime > 0.0)
607       Объявляет — const int64 StartLoopFramePos = (StartLoopTime * SampleRate);
608       Объявляет — const int64 EndLoopFramePos = (EndLoopTime * SampleRate);
610       Если (CuePoint.FramePosition != StartLoopFramePos)
612         Записывает в StartLoopTime значение static_cast<float>(FMath::Max(0, CuePoint.FramePosition - StartFrameOffset)) / SampleRate
613         Вызывает check(StartLoopTime >= 0)
614         Записывает в bTransformationChanged значение true
617       Если (CuePoint.FramePosition + CuePoint.FrameLength != EndLoopFramePos)
619         Записывает в EndLoopTime значение static_cast<float>(CuePoint.FramePosition + CuePoint.FrameLength) / SampleRate
620         Записывает в bTransformationChanged значение true
626 Если (!bIsSelectedCuePresent && Markers->SelectedCue != INDEX_NONE)
628   Записывает в Markers->SelectedCue значение INDEX_NONE
631 Если (Markers->SelectedCue == INDEX_NONE)
633   Записывает в bTransformationChanged значение ResetLoopPreviewing()
```

<a id="sym-185028"></a>

## UWaveformTransformationMarkers::ResetLoopPreviewing

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 637 · function

```
bool UWaveformTransformationMarkers::ResetLoopPreviewing()
```

AST · строки 637–649

```
639 Если (IsLoopRegionActive())
641   Записывает в bIsPreviewingLoopRegion значение false
642   Записывает в StartLoopTime значение 0.0
643   Записывает в EndLoopTime значение -1.0
645   Возвращает true
648 Возвращает false
```

<a id="sym-185029"></a>

## UWaveformTransformationMarkers::AdjustLoopPreviewIfNotAligned

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 651 · function

```
bool UWaveformTransformationMarkers::AdjustLoopPreviewIfNotAligned()
```

AST · строки 651–688

```
653 Вызывает check(Markers)
654 Объявляет — FSoundWaveCuePoint* CuePoint = GetSelectedMarker();
656 Если (Markers->SelectedCue == INDEX_NONE || !IsLoopRegionActive() || CuePoint == nullptr)
658   Возвращает false
661 Вызывает check(SampleRate > 0.f)
663 Объявляет — const int64 StartLoopFramePos = static_cast<int64>(StartLoopTime * SampleRate);
664 Объявляет — const int64 EndLoopFramePos = static_cast<int64>(EndLoopTime * SampleRate);
666 Объявляет — bool bPreviewChanged = false;
668 Объявляет — const int64 CuePointPosDif = FMath::Abs(CuePoint->FramePosition - StartLoopFramePos - StartFrameOffset);
669 Объявляет — const int64 CuePointEndPosDif = FMath::Abs((CuePoint->FramePosition + CuePoint->FrameLength) - EndLoopFramePos - StartFrameOffset);
672 Если (CuePointPosDif > 2)
674   Объявляет — const double PrevStartLoopTime = StartLoopTime;
675   Записывает в StartLoopTime значение static_cast<float>(FMath::Max(0, CuePoint->FramePosition - StartFrameOffset)) / SampleRate
676   Записывает в bPreviewChanged значение (StartLoopTime != PrevStartLoopTime)
680 Если (CuePointEndPosDif > 2)
682   Объявляет — const double PrevEndLoopTime = EndLoopTime;
683   Записывает в EndLoopTime значение static_cast<float>((CuePoint->FramePosition + CuePoint->FrameLength) - StartFrameOffset) / SampleRate
684   Обновляет bPreviewChanged операцией |= с (EndLoopTime != PrevEndLoopTime)
687 Возвращает bPreviewChanged
```

<a id="sym-185030"></a>

## UWaveformTransformationMarkers::OverwriteSoundWaveData

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 691 · function

```
void UWaveformTransformationMarkers::OverwriteSoundWaveData(USoundWave & InOutSoundWave)
```

AST · строки 691–706

```
694 Если (bIsPreviewingLoopRegion)
696   Вызывает check(InOutSoundWave.GetImportedSampleRate() > 0)
697   Объявляет — int64 StartLoopFramePosition = StartLoopTime * InOutSoundWave.GetImportedSampleRate();
698   Записывает в StartFrameOffset значение StartFrameOffset < StartLoopFramePosition ? StartLoopFramePosition : StartFrameOffset
703 Объявляет — const TArray<FSoundWaveCuePoint>& FrameAdjustedCuesAndLoops = GetAdjustedCuePoints(Markers->CuesAndLoops, StartFrameOffset);
705 Вызывает InOutSoundWave.SetSoundWaveCuePoints(FrameAdjustedCuesAndLoops)
```

<a id="sym-185031"></a>

## UWaveformTransformationMarkers::GetTransformationInfo

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 708 · function

```
void UWaveformTransformationMarkers::GetTransformationInfo(FWaveformTransformationInfo & InOutTransformationInfo) const
```

AST · строки 708–715

```
710 Вызывает check(Markers != nullptr)
711 Вызывает InOutTransformationInfo.AllCuePoints.Append(Markers->CuesAndLoops)
713 Объявляет — constexpr bool bRemoveTrimmed = true;
714 Вызывает InOutTransformationInfo.AllCuePointsRelativeToStartTime.Append(GetAdjustedCuePoints(Markers->CuesAndLoops, StartFrameOffset, bRemoveTrimmed))
```

<a id="sym-185032"></a>

## UWaveformTransformationMarkers::GetTransformationHash

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 717 · function

```
FString UWaveformTransformationMarkers::GetTransformationHash() const
```

AST · строки 717–734

```
719 Вызывает check(Markers)
721 Операция — using FPCU = FPlatformCompressionUtilities;
722 Объявляет — FString Hash;
724 Перебор — for (const FSoundWaveCuePoint& CuePoint : Markers->CuesAndLoops)
726   Вызывает FPCU::AppendHash(Hash, TEXT("CPID"), CuePoint.CuePointID)
727   Вызывает FPCU::AppendHash(Hash, TEXT("CPFP"), CuePoint.FramePosition)
728   Вызывает FPCU::AppendHash(Hash, TEXT("CPFL"), CuePoint.FrameLength)
729   Вызывает FPCU::AppendHash(Hash, TEXT("CPILR"), CuePoint.IsLoopRegion())
730   Вызывает FPCU::AppendHash(Hash, TEXT("CPL"), CuePoint.Label)
733 Возвращает Hash
```

<a id="sym-185033"></a>

## UWaveformTransformationMarkers::GetSelectedMarker

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 736 · function

```
FSoundWaveCuePoint * UWaveformTransformationMarkers::GetSelectedMarker() const
```

AST · строки 736–754

```
738 Вызывает check(Markers)
740 Если (Markers->SelectedCue == INDEX_NONE)
742   Возвращает nullptr
745 Цикл — for (int i = 0; i < Markers->CuesAndLoops.Num(); i++)
747   Если (Markers->CuesAndLoops[i].CuePointID == Markers->SelectedCue)
749     Возвращает &Markers->CuesAndLoops[i]
753 Возвращает nullptr
```

<a id="sym-185034"></a>

## UWaveformTransformationMarkers::PreviewSelectedLoop

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 756 · function

```
void UWaveformTransformationMarkers::PreviewSelectedLoop()
```

AST · строки 756–780

```
758 Вызывает check(SampleRate > 0)
759 Вызывает check(NumChannels > 0)
761 Объявляет — const int64 EndFramePosition = StartFrameOffset + (NumAvailableSamples / NumChannels);
763 Перебор — for (FSoundWaveCuePoint CuePoint : Markers->CuesAndLoops)
765   Объявляет — const int64 LoopEndFramePosition = CuePoint.FramePosition + CuePoint.FrameLength;
768   Если (CuePoint.CuePointID == Markers->SelectedCue && CuePoint.IsLoopRegion() && LoopEndFramePosition >= StartFrameOffset && CuePoint.FramePosition < EndFramePosition)
771     Вызывает check(CuePoint.FrameLength > 0)
774     Объявляет — const float StartLoopPosInSeconds = static_cast<float>(CuePoint.FramePosition) / SampleRate;
775     Объявляет — const float EndLoopPosInSeconds = static_cast<float>(LoopEndFramePosition) / SampleRate;
777     Вызывает SetIsPreviewingLoopRegion(static_cast<double>(StartLoopPosInSeconds), static_cast<double>(EndLoopPosInSeconds), true)
```

<a id="sym-185035"></a>

## UWaveformTransformationMarkers::SetIsPreviewingLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 782 · function

```
void UWaveformTransformationMarkers::SetIsPreviewingLoopRegion(double InStartTime,double InEndTime,bool bIsPreviewing)
```

AST · строки 782–790

```
785 Вызывает ResetLoopPreviewing()
787 Записывает в bIsPreviewingLoopRegion значение bIsPreviewing
788 Записывает в StartLoopTime значение InStartTime
789 Записывает в EndLoopTime значение InEndTime
```

<a id="sym-185036"></a>

## UWaveformTransformationMarkers::SelectLoopRegionByKeyboard

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 792 · function

```
void UWaveformTransformationMarkers::SelectLoopRegionByKeyboard(const FKey & PressedKey)
```

AST · строки 792–819

```
794 Вызывает check(Markers)
796 Цикл — for (int i = 0; i < IndexKeyCodes.Num(); i++)
799   Если (Markers->CuesAndLoops.Num() <= i)
801     Завершает вызов без значения
804   Если (PressedKey == IndexKeyCodes[i])
806     Записывает в Markers->SelectedCue значение i
808     Вызывает check(SampleRate > 0)
809     Если (GetSelectedMarker() && GetSelectedMarker()->IsLoopRegion())
811       Вызывает PreviewSelectedLoop()
813     Иначе
815       Вызывает SetIsPreviewingLoopRegion(0.0, -1.0, false)
```

<a id="sym-185037"></a>

## UWaveCueArray::PostEditChangeProperty

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 822 · function

```
void UWaveCueArray::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 822–871

```
824 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
826 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
827 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveCueArray, CuesAndLoops) && CuesAndLoops.Num() > 0)
829   Объявляет — int32 LargestCuePointID = 1;
831   Цикл — for (int32 Index = CuesAndLoops.Num() - 1; Index >= 0; Index--)
833     Если (CuesAndLoops[Index].CuePointID >= LargestCuePointID)
835       Записывает в LargestCuePointID значение CuesAndLoops[Index].CuePointID + 1
840   Если (PropertyChangedEvent.ChangeType & (EPropertyChangeType::ArrayAdd | EPropertyChangeType::ResetToDefault | EPropertyChangeType::Unspecified | EPropertyChangeType::Redirected))
844     Перебор — for (FSoundWaveCuePoint& CuePoint : CuesAndLoops)
846       Если (CuePoint.CuePointID == INDEX_NONE)
848         Записывает в CuePoint.CuePointID значение LargestCuePointID++
854   Иначе
854     Если (PropertyChangedEvent.ChangeType & EPropertyChangeType::Duplicate)
856       Объявляет — int32 PrevCuePointID = INDEX_NONE;
858       Перебор — for (FSoundWaveCuePoint& CuePoint : CuesAndLoops)
860         Если (CuePoint.CuePointID == PrevCuePointID)
862           Записывает в CuePoint.CuePointID значение LargestCuePointID++
865         Записывает в PrevCuePointID значение CuePoint.CuePointID
870 Вызывает CueChanged.ExecuteIfBound()
```

<a id="sym-185038"></a>

## UWaveCueArray::PostEditChangeChainProperty

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 873 · function

```
void UWaveCueArray::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 873–896

```
875 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
878 Записывает в SelectedCue значение INDEX_NONE
879 Если ( PropertyChangedEvent.ChangeType & (EPropertyChangeType::ArrayAdd |EPropertyChangeType::ResetToDefault |EPropertyChangeType::ValueSet |EPropertyChangeType::Duplicate |EPropertyChangeType::Interactive |EPropertyChangeType::ArrayMove |EPropertyChangeType::Redirected) )
887   Если (CuesAndLoops.Num() > 0 && PropertyChangedEvent.PropertyChain.GetActiveMemberNode() != nullptr)
889     Объявляет — int32 MemberNodeIndex = PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()->GetName());
890     Если (MemberNodeIndex >= 0 && MemberNodeIndex < CuesAndLoops.Num())
892       Записывает в SelectedCue значение CuesAndLoops[MemberNodeIndex].CuePointID
```

<a id="sym-185039"></a>

## UWaveCueArray::InitMarkersIfNotSet

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 899 · function

```
void UWaveCueArray::InitMarkersIfNotSet(const TArray<FSoundWaveCuePoint> & InMarkers)
```

AST · строки 899–907

```
902 Если (!bIsInitialized)
904   Записывает в CuesAndLoops значение InMarkers
905   Записывает в bIsInitialized значение true
```

<a id="sym-185040"></a>

## UWaveCueArray::Reset

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 909 · function

```
void UWaveCueArray::Reset()
```

AST · строки 909–913

```
911 Вызывает CuesAndLoops.Empty()
912 Записывает в bIsInitialized значение false
```

<a id="sym-185041"></a>

## UWaveCueArray::EnableLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkers.cpp, строка 916 · function

```
void UWaveCueArray::EnableLoopRegion(FSoundWaveCuePoint * OutSoundWaveCue,bool bSetLoopRegion)
```

AST · строки 916–920

```
918 Вызывает check(OutSoundWaveCue != nullptr)
919 Вызывает OutSoundWaveCue->SetLoopRegion(bSetLoopRegion)
```

<a id="sym-185042"></a>

## FWaveformTransformationMarkersObjectCustomization::MakeInstance

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkersObjectCustomization.cpp, строка 11 · function

```
TSharedRef<IPropertyTypeCustomization> FWaveformTransformationMarkersObjectCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWaveformTransformationMarkersObjectCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает MakeShareable(new FWaveformTransformationMarkersObjectCustomization)
```

<a id="sym-185043"></a>

## FWaveformTransformationMarkersObjectCustomization::CustomizeHeader

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkersObjectCustomization.cpp, строка 16 · function

```
void FWaveformTransformationMarkersObjectCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 16–23

```
19 Объявляет — constexpr bool bDisplayDefaultPropertyButtons = false;
21 Операция — HeaderRow.NameContent()[PropertyHandle->CreatePropertyNameWidget()] .ValueContent()[PropertyHandle->CreatePropertyValueWidget(bDisplayDefaultPropertyButtons)]
```

<a id="sym-185044"></a>

## FWaveformTransformationMarkersObjectCustomization::CustomizeChildren

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkersObjectCustomization.cpp, строка 25 · function

```
void FWaveformTransformationMarkersObjectCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 25–41

```
28 Объявляет — TSharedPtr<IPropertyHandle> MarkersHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UWaveformTransformationMarkers, Markers));
30 Если (!MarkersHandle || !MarkersHandle->IsValidHandle())
32   Завершает вызов без значения
36 Объявляет — TSharedPtr<IPropertyHandle> WaveCueMarkersHandle = MarkersHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UWaveCueArray, CuesAndLoops));
37 Если (WaveCueMarkersHandle && WaveCueMarkersHandle->IsValidHandle())
39   Вызывает ChildBuilder.AddProperty(WaveCueMarkersHandle.ToSharedRef())
```

<a id="sym-185045"></a>

## FWaveformTransformationMarkersObjectCustomization::MakeInstance

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkersObjectCustomization.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FWaveformTransformationMarkersObjectCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0186.md#sym-185042)

<a id="sym-185046"></a>

## FWaveformTransformationMarkersObjectCustomization::CustomizeHeader

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkersObjectCustomization.h, строка 14 · prototype

```
void FWaveformTransformationMarkersObjectCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0186.md#sym-185043)

<a id="sym-185047"></a>

## FWaveformTransformationMarkersObjectCustomization::CustomizeChildren

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationMarkersObjectCustomization.h, строка 16 · prototype

```
void FWaveformTransformationMarkersObjectCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0186.md#sym-185044)

<a id="sym-185048"></a>

## FWaveTransformationNormalize::FWaveTransformationNormalize

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationNormalize.cpp, строка 12 · function

```
FWaveTransformationNormalize::FWaveTransformationNormalize(float InTarget,float InMaxGain,ENormalizationMode InMode)
```

AST · строки 12–15

```
13 Инициализирует — : Target(InTarget) , MaxGain(InMaxGain) , Mode(InMode)
15 Пустое тело функции.
```

<a id="sym-185049"></a>

## FWaveTransformationNormalize::ProcessAudio

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationNormalize.cpp, строка 18 · function

```
void FWaveTransformationNormalize::ProcessAudio(Audio::FWaveformTransformationWaveInfo & InOutWaveInfo) const
```

AST · строки 18–59

```
20 Вызывает check(InOutWaveInfo.Audio != nullptr)
22 Объявляет — Audio::FAlignedFloatBuffer& InputAudio = *InOutWaveInfo.Audio;
24 Объявляет — float PeakDecibelValue = 1.f;
26 Выбор ветви — switch (Mode)
28   Ветка ENormalizationMode::Peak
30     Объявляет — const float PeakLinearValue = Audio::ArrayMaxAbsValue(InputAudio);
31     Записывает в PeakDecibelValue значение Audio::ConvertToDecibels(PeakLinearValue)
32     Выходит из ближайшего цикла или switch — break;
34   Ветка ENormalizationMode::RMS
35     Записывает в PeakDecibelValue значение WaveformAudioAnalysis::GetRMSPeak(InputAudio, InOutWaveInfo.SampleRate, InOutWaveInfo.NumChannels)
36     Записывает в PeakDecibelValue значение Audio::ConvertToDecibels(PeakDecibelValue)
37     Выходит из ближайшего цикла или switch — break;
38   Ветка ENormalizationMode::DWeightedLoudness
39     Записывает в PeakDecibelValue значение WaveformAudioAnalysis::GetLoudnessPeak(InputAudio, InOutWaveInfo.SampleRate, InOutWaveInfo.NumChannels)
40     Выходит из ближайшего цикла или switch — break;
41   Ветка ENormalizationMode::COUNT
42   Ветка default
43     Завершает вызов без значения
46 Объявляет — const float TargetOffset = Target - PeakDecibelValue;
47 Объявляет — const float MakeupGain = FMath::Clamp(TargetOffset, -MaxGain, MaxGain);
48 Объявляет — const float LinearPeakSample = Audio::ArrayMaxAbsValue(InputAudio);
49 Записывает в InOutWaveInfo.StartSampleOffset значение 0
51 Если (MakeupGain != 0.f && LinearPeakSample > 0.f)
54   Объявляет — const float MaxMakeupGain = 1.f / LinearPeakSample;
55   Объявляет — const float ClampedLinearMakeupGain = FMath::Min(Audio::ConvertToLinear(MakeupGain), MaxMakeupGain);
57   Вызывает Audio::ArrayMultiplyByConstantInPlace(InputAudio, ClampedLinearMakeupGain)
```

<a id="sym-185050"></a>

## UWaveformTransformationNormalize::CreateTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationNormalize.cpp, строка 61 · function

```
Audio::FTransformationPtr UWaveformTransformationNormalize::CreateTransformation() const
```

AST · строки 61–64

```
63 Возвращает MakeUnique<FWaveTransformationNormalize>(Target, MaxGain, Mode)
```

<a id="sym-185051"></a>

## UWaveformTransformationNormalize::GetTransformationHash

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationNormalize.cpp, строка 67 · function

```
FString UWaveformTransformationNormalize::GetTransformationHash() const
```

AST · строки 67–77

```
69 Операция — using FPCU = FPlatformCompressionUtilities;
70 Объявляет — FString Hash;
72 Вызывает FPCU::AppendHash(Hash, TEXT("NMG"),MaxGain)
73 Вызывает FPCU::AppendHash(Hash, TEXT("NT"), Target)
74 Вызывает FPCU::AppendHash(Hash, TEXT("NM"), static_cast<uint8>(Mode))
76 Возвращает Hash
```

<a id="sym-185052"></a>

## WaveformTrasnformationTrimFadePrivate::SetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 19 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void WaveformTrasnformationTrimFadePrivate::SetFadeCurve(TObjectPtr<UFadeFunction> FadeFunction,float FadeCurve,float Sharpness)
```

AST · строки 19–38

```
21 Если (FadeFunction->IsA<UFadeCurveFunction>())
23   Объявляет — TObjectPtr<UFadeCurveFunction> CurveFunction = CastChecked<UFadeCurveFunction>(FadeFunction);
25   Если (CurveFunction)
27     Если (!CurveFunction->IsA<UFadeCurveFunctionSigmoid>())
29       Вызывает CurveFunction->SetFadeCurve(FadeCurve)
31     Иначе
33       Вызывает CurveFunction->SetFadeCurve(Sharpness)
```

<a id="sym-185053"></a>

## WaveformTrasnformationTrimFadePrivate::MigrateToTransformationFadeFunction

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 40 · function

```
void WaveformTrasnformationTrimFadePrivate::MigrateToTransformationFadeFunction(const TObjectPtr<UWaveformTransformationFade> & InFadeTransformation,const TObjectPtr<UFadeFunction> & InFadeFunction,TObjectPtr<UTransformationFadeFunction> & NewTransformationFadeFunction)
```

AST · строки 40–98

```
42 Вызывает check(InFadeTransformation)
43 Вызывает check(InFadeFunction)
45 Объявляет — bool bValidFunctionType = true;
47 Если (InFadeFunction->IsA<UFadeCurveFunction>())
49   Объявляет — TObjectPtr<UFadeCurveFunction> CurveFunction = CastChecked<UFadeCurveFunction>(InFadeFunction);
51   Если (CurveFunction)
53     Если (CurveFunction->IsA<UFadeCurveFunctionExponential>())
55       Записывает в NewTransformationFadeFunction значение NewObject<UTransformationFadeCurveFunctionExponential>(InFadeTransformation, UTransformationFadeCurveFunctionExponential::StaticClass(), NAME_None, RF_Transactional)
57     Иначе
57       Если (CurveFunction->IsA<UFadeCurveFunctionLogarithmic>())
59         Записывает в NewTransformationFadeFunction значение NewObject<UTransformationFadeCurveFunctionLogarithmic>(InFadeTransformation, UTransformationFadeCurveFunctionLogarithmic::StaticClass(), NAME_None, RF_Transactional)
61       Иначе
61         Если (CurveFunction->IsA<UFadeCurveFunctionSigmoid>())
63           Записывает в NewTransformationFadeFunction значение NewObject<UTransformationFadeCurveFunctionSigmoid>(InFadeTransformation, UTransformationFadeCurveFunctionSigmoid::StaticClass(), NAME_None, RF_Transactional)
65         Иначе
67           Записывает в bValidFunctionType значение false
70     Если (bValidFunctionType)
72       Объявляет — TObjectPtr<UTransformationFadeCurveFunction> TransformationCurve = CastChecked<UTransformationFadeCurveFunction>(NewTransformationFadeFunction);
74       Если (TransformationCurve)
76         Вызывает TransformationCurve->SetFadeCurve(CurveFunction->GetFadeCurve())
81 Иначе
81   Если (InFadeFunction->IsA<UFadeFunctionLinear>())
83     Записывает в NewTransformationFadeFunction значение NewObject<UTransformationFadeFunctionLinear>(InFadeTransformation, UTransformationFadeFunctionLinear::StaticClass(), NAME_None, RF_Transactional)
85   Иначе
87     Записывает в bValidFunctionType значение false
90 Если (!bValidFunctionType)
92   Вызывает UE_LOGF(LogWaveformTransformation, Warning, "Unknown Curve Function in TrimFade Transformation Migration. Initializing it as exponential")
94   Записывает в NewTransformationFadeFunction значение NewObject<UTransformationFadeCurveFunctionExponential>(InFadeTransformation, UTransformationFadeCurveFunctionExponential::StaticClass(), NAME_None, RF_Transactional)
97 Записывает в NewTransformationFadeFunction->Duration значение InFadeFunction->Duration
```

<a id="sym-185054"></a>

## WaveformTransformationTrimFadeNames::StartTimeName

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 104 · prototype

```
FLazyName WaveformTransformationTrimFadeNames::StartTimeName(GET_MEMBER_NAME_CHECKED (UWaveformTransformationTrimFade,StartTime))
```

Реализация для этой записи пока не установлена.

<a id="sym-185055"></a>

## WaveformTransformationTrimFadeNames::EndTimeName

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 105 · prototype

```
FLazyName WaveformTransformationTrimFadeNames::EndTimeName(GET_MEMBER_NAME_CHECKED (UWaveformTransformationTrimFade,EndTime))
```

Реализация для этой записи пока не установлена.

<a id="sym-185056"></a>

## FWaveTransformationTrimFade::FWaveTransformationTrimFade

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 108 · function

```
FWaveTransformationTrimFade::FWaveTransformationTrimFade(TObjectPtr<UWaveformTransformationFade> InFadeTransformation,double InStartTime,double InEndTime)
```

AST · строки 108–111

```
109 Инициализирует — : FadeTransformation(InFadeTransformation) , StartTime(InStartTime) , EndTime(InEndTime)
111 Пустое тело функции.
```

<a id="sym-185057"></a>

## FWaveTransformationTrimFade::ProcessAudio

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 113 · function

```
void FWaveTransformationTrimFade::ProcessAudio(Audio::FWaveformTransformationWaveInfo & InOutWaveInfo) const
```

AST · строки 113–186

```
115 Вызывает check(InOutWaveInfo.SampleRate > 0.f && InOutWaveInfo.Audio != nullptr)
117 Объявляет — Audio::FAlignedFloatBuffer& InputAudio = *InOutWaveInfo.Audio;
119 Вызывает check(InOutWaveInfo.NumChannels > 0)
121 Объявляет — int32 InputAudioNum = InputAudio.Num();
122 Объявляет — const int32 ExtraSamples = InputAudioNum % InOutWaveInfo.NumChannels;
123 Если (ExtraSamples > 0)
125   Обновляет InputAudioNum операцией -= с ExtraSamples
127   Вызывает UE_LOGF(LogWaveformTransformation, Log, "Invalid number of Samples, number of samples not divisible by the channel count.")
131 Если (InputAudioNum < InOutWaveInfo.NumChannels)
133   Завершает вызов без значения
136 Объявляет — const int32 LastInputAudioIndex = InputAudioNum - 1;
137 Объявляет — const int32 NumChannelsMinusOne = InOutWaveInfo.NumChannels - 1;
138 Объявляет — const int32 FirstSampleOfLastFrame = LastInputAudioIndex - NumChannelsMinusOne;
139 Объявляет — int32 StartSample = FMath::Min(FMath::FloorToInt32(StartTime * InOutWaveInfo.SampleRate) * InOutWaveInfo.NumChannels, FirstSampleOfLastFrame);
140 Объявляет — int32 EndSample = LastInputAudioIndex;
141 Вызывает check(StartSample <= LastInputAudioIndex)
143 Если (EndTime > 0.f)
145   Объявляет — const int32 EndFrame = FMath::RoundToInt32(EndTime * InOutWaveInfo.SampleRate);
146   Записывает в EndSample значение EndFrame * InOutWaveInfo.NumChannels + NumChannelsMinusOne
147   Записывает в EndSample значение FMath::Min(EndSample, LastInputAudioIndex)
150 Если (StartSample > EndSample - NumChannelsMinusOne)
152   Записывает в StartSample значение FMath::Max(EndSample - NumChannelsMinusOne, 0)
155 Вызывает check(StartSample >= 0)
156 Вызывает check(StartSample % InOutWaveInfo.NumChannels == 0)
157 Вызывает check(EndSample >= StartSample)
158 Вызывает check((EndSample - NumChannelsMinusOne) % InOutWaveInfo.NumChannels == 0)
160 Объявляет — const int32 FinalSizeInSamples = (EndSample - StartSample) + 1;
161 Вызывает check(FinalSizeInSamples % InOutWaveInfo.NumChannels == 0)
163 Вызывает check(FinalSizeInSamples <= InputAudio.Num())
164 Вызывает check(FinalSizeInSamples > 0)
166 Объявляет — const bool bApplyTrim = FinalSizeInSamples < InputAudio.Num();
168 Если (bApplyTrim)
170   Вызывает FMemory::Memmove(InputAudio.GetData(), &InputAudio[StartSample], FinalSizeInSamples * sizeof(float))
171   Вызывает InputAudio.SetNum(FinalSizeInSamples, EAllowShrinking::Yes)
174 Записывает в InOutWaveInfo.NumEditedSamples значение InputAudio.Num()
176 Если (FadeTransformation)
178   Вызывает FadeTransformation->CreateTransformation()->ProcessAudio(InOutWaveInfo)
181 Если (bApplyTrim)
184   Записывает в InOutWaveInfo.StartSampleOffset значение StartSample
```

<a id="sym-185058"></a>

## UWaveformTransformationTrimFade::UWaveformTransformationTrimFade

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 188 · function

```
UWaveformTransformationTrimFade::UWaveformTransformationTrimFade(const FObjectInitializer & ObjectInitializer)
```

AST · строки 188–191

```
188 Инициализирует — : Super(ObjectInitializer)
190 Записывает в FadeTransformation значение CreateDefaultSubobject<UWaveformTransformationFade>(TEXT("FadeTransformation"))
```

<a id="sym-185059"></a>

## UWaveformTransformationTrimFade::PostEditChangeProperty

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 194 · function

```
void UWaveformTransformationTrimFade::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 194–217

```
196 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
200 Вызывает ensure(EndTime > StartTime)
201 Объявляет — const float MaxDuration = EndTime - StartTime;
203 Если (FadeTransformation)
205   Вызывает FadeTransformation->LimitFadeRegionsToOne()
207   Если (GetFadeRegion().FadeIn)
209     Записывает в GetFadeRegion().FadeIn->Duration значение FMath::Min(GetFadeRegion().FadeIn->Duration, MaxDuration)
212   Если (GetFadeRegion().FadeOut)
214     Записывает в GetFadeRegion().FadeOut->Duration значение FMath::Min(GetFadeRegion().FadeOut->Duration, MaxDuration)
```

<a id="sym-185060"></a>

## UWaveformTransformationTrimFade::GetTransformationHash

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 219 · function

```
FString UWaveformTransformationTrimFade::GetTransformationHash() const
```

AST с фрагментами · строки 219–267

```
221 Операция — using FPCU = FPlatformCompressionUtilities;
222 Объявляет — FString Hash;
224 Объявляет — float FadeInDuration = 0.f;
225 Объявляет — float FadeInCurve = WaveformTrasnformationTrimFadePrivate::Linear;
227 Объявляет — float FadeOutDuration = 0.f;
228 Объявляет — float FadeOutCurve = WaveformTrasnformationTrimFadePrivate::Linear;
230 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (FadeFunctions.FadeIn)
233 Записывает в FadeInDuration значение FadeFunctions.FadeIn->Duration
234 Если (FadeFunctions.FadeIn.IsA<UFadeCurveFunction>())
236   Объявляет — TObjectPtr<UFadeCurveFunction> CurveFunction = CastChecked<UFadeCurveFunction>(FadeFunctions.FadeIn);
237   Записывает в FadeInCurve значение CurveFunction->GetFadeCurve()
240 Вызывает FPCU::AppendHash(Hash, TEXT("TFIC"), FadeInCurve)
241 Вызывает FPCU::AppendHash(Hash, TEXT("TFID"), FadeInDuration)
244 Если (FadeFunctions.FadeOut)
246   Записывает в FadeOutDuration значение FadeFunctions.FadeOut->Duration
247   Если (FadeFunctions.FadeOut.IsA<UFadeCurveFunction>())
249     Объявляет — TObjectPtr<UFadeCurveFunction> CurveFunction = CastChecked<UFadeCurveFunction>(FadeFunctions.FadeOut);
250     Записывает в FadeOutCurve значение CurveFunction->GetFadeCurve()
253   Вызывает FPCU::AppendHash(Hash, TEXT("TFOC"), FadeOutCurve)
254   Вызывает FPCU::AppendHash(Hash, TEXT("TFOD"), FadeOutDuration)
256 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
263 Вызывает FPCU::AppendHash(Hash, TEXT("TFST"), StartTime)
264 Вызывает FPCU::AppendHash(Hash, TEXT("TFET"), EndTime)
266 Возвращает Hash
```

<a id="sym-185061"></a>

## UWaveformTransformationTrimFade::PostLoad

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 270 · function

```
void UWaveformTransformationTrimFade::PostLoad()
```

AST с фрагментами · строки 270–338

```
272 Вызывает Super::PostLoad()
274 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Overwrite exiting fade in function data with deprecated curve properties to migrate the data to the new properties if (StartFadeTime != 0.f)
278 Если (StartFadeCurve > WaveformTrasnformationTrimFadePrivate::Linear)
280   Записывает в FadeFunctions.FadeIn значение NewObject<UFadeCurveFunctionExponential>(this, UFadeCurveFunctionExponential::StaticClass(), NAME_None, RF_Transactional)
282 Иначе
282   Если (StartFadeCurve < 0.f)
284     Записывает в FadeFunctions.FadeIn значение NewObject<UFadeCurveFunctionSigmoid>(this, UFadeCurveFunctionSigmoid::StaticClass(), NAME_None, RF_Transactional)
286   Иначе
286     Если (StartFadeCurve < WaveformTrasnformationTrimFadePrivate::Linear)
288       Записывает в FadeFunctions.FadeIn значение NewObject<UFadeCurveFunctionLogarithmic>(this, UFadeCurveFunctionLogarithmic::StaticClass(), NAME_None, RF_Transactional)
290     Иначе
290       Если (StartFadeCurve == WaveformTrasnformationTrimFadePrivate::Linear)
292         Записывает в FadeFunctions.FadeIn значение NewObject<UFadeFunctionLinear>(this, UFadeFunctionLinear::StaticClass(), NAME_None, RF_Transactional)
295 Записывает в FadeFunctions.FadeIn->Duration значение StartFadeTime
296 Вызывает WaveformTrasnformationTrimFadePrivate::SetFadeCurve(FadeFunctions.FadeIn, StartFadeCurve, StartSCurveSharpness)
298 Записывает в StartFadeTime значение 0.f
302 Если (EndFadeTime != 0.f)
304   Если (EndFadeCurve > WaveformTrasnformationTrimFadePrivate::Linear)
306     Записывает в FadeFunctions.FadeOut значение NewObject<UFadeCurveFunctionExponential>(this, UFadeCurveFunctionExponential::StaticClass(), NAME_None, RF_Transactional)
308   Иначе
308     Если (EndFadeCurve < 0.f)
310       Записывает в FadeFunctions.FadeOut значение NewObject<UFadeCurveFunctionSigmoid>(this, UFadeCurveFunctionSigmoid::StaticClass(), NAME_None, RF_Transactional)
312     Иначе
312       Если (EndFadeCurve < WaveformTrasnformationTrimFadePrivate::Linear)
314         Записывает в FadeFunctions.FadeOut значение NewObject<UFadeCurveFunctionLogarithmic>(this, UFadeCurveFunctionLogarithmic::StaticClass(), NAME_None, RF_Transactional)
316       Иначе
316         Если (EndFadeCurve == WaveformTrasnformationTrimFadePrivate::Linear)
318           Записывает в FadeFunctions.FadeOut значение NewObject<UFadeFunctionLinear>(this, UFadeFunctionLinear::StaticClass(), NAME_None, RF_Transactional)
321   Записывает в FadeFunctions.FadeOut->Duration значение EndFadeTime
322   Вызывает WaveformTrasnformationTrimFadePrivate::SetFadeCurve(FadeFunctions.FadeOut, EndFadeCurve, EndSCurveSharpness)
324   Записывает в EndFadeTime значение 0.f
327 Если (FadeFunctions.FadeIn || FadeFunctions.FadeOut)
329   Вызывает check(FadeTransformation)
331   Вызывает FadeFunctions.MigrateToTransformationFadeFunction(FadeTransformation, GetMutableFadeRegion())
333   Записывает в FadeFunctions.FadeIn значение nullptr
334   Записывает в FadeFunctions.FadeOut значение nullptr
336 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-185062"></a>

## UWaveformTransformationTrimFade::CreateTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 340 · function

```
Audio::FTransformationPtr UWaveformTransformationTrimFade::CreateTransformation() const
```

AST · строки 340–343

```
342 Возвращает MakeUnique<FWaveTransformationTrimFade>(FadeTransformation, StartTime, EndTime)
```

<a id="sym-185063"></a>

## UWaveformTransformationTrimFade::UpdateConfiguration

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 345 · function

```
void UWaveformTransformationTrimFade::UpdateConfiguration(FWaveTransformUObjectConfiguration & InOutConfiguration)
```

AST · строки 345–359

```
347 Вызывает check(InOutConfiguration.SampleRate > 0.f)
348 Вызывает UpdateDurationProperties(InOutConfiguration.EndTime - InOutConfiguration.StartTime)
350 Записывает в InOutConfiguration.StartTime значение StartTime
351 Записывает в InOutConfiguration.EndTime значение EndTime
354 Объявляет — FWaveTransformUObjectConfiguration InConfiguration = InOutConfiguration;
355 Записывает в InConfiguration.StartTime значение 0.f
356 Записывает в InConfiguration.EndTime значение InOutConfiguration.GetOriginalNumFrames() / InOutConfiguration.SampleRate
358 Вызывает FadeTransformation->UpdateConfiguration(InConfiguration)
```

<a id="sym-185064"></a>

## UWaveformTransformationTrimFade::GetFadeRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 361 · function

```
const FTransformationFadeFunctionData & UWaveformTransformationTrimFade::GetFadeRegion() const
```

Границы Ctags · строки 361–367

```
363 Вызывает check(FadeTransformation)
364 Вызывает check(FadeTransformation->GetFadeRegionsNum() == 1)
366 Возвращает FadeTransformation->GetFadeRegions()[0]
```

<a id="sym-185065"></a>

## UWaveformTransformationTrimFade::GetMutableFadeRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 369 · function

```
FTransformationFadeFunctionData & UWaveformTransformationTrimFade::GetMutableFadeRegion() const
```

Границы Ctags · строки 369–375

```
371 Вызывает check(FadeTransformation)
372 Вызывает check(FadeTransformation->GetFadeRegionsNum() == 1)
374 Возвращает FadeTransformation->GetMutableFadeRegions()[0]
```

<a id="sym-185066"></a>

## UWaveformTransformationTrimFade::UpdateDurationProperties

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 377 · function

```
void UWaveformTransformationTrimFade::UpdateDurationProperties(const float InAvailableDuration)
```

AST · строки 377–383

```
379 Вызывает check(InAvailableDuration > 0.f)
380 Записывает в AvailableWaveformDuration значение InAvailableDuration
381 Записывает в StartTime значение FMath::Clamp(StartTime, 0.f, AvailableWaveformDuration - UE_KINDA_SMALL_NUMBER)
382 Записывает в EndTime значение EndTime < 0 ? EndTime = AvailableWaveformDuration : FMath::Clamp(EndTime, StartTime + UE_KINDA_SMALL_NUMBER, AvailableWaveformDuration)
```

<a id="sym-185067"></a>

## UFadeFunctionLinear::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 385 · function

```
const double UFadeFunctionLinear::GetFadeInCurveValue(const double FadeFraction) const
```

AST · строки 385–391

```
387 Вызывает check(FadeFraction <= 1.f)
388 Вызывает check(FadeFraction >= 0.f)
390 Возвращает FadeFraction
```

<a id="sym-185068"></a>

## UFadeFunctionLinear::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 393 · function

```
const double UFadeFunctionLinear::GetFadeOutCurveValue(const double FadeFraction) const
```

AST · строки 393–399

```
395 Вызывает check(FadeFraction <= 1.f)
396 Вызывает check(FadeFraction >= 0.f)
398 Возвращает 1.0 - FadeFraction
```

<a id="sym-185069"></a>

## UFadeCurveFunctionExponential::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 401 · function

```
const double UFadeCurveFunctionExponential::GetFadeInCurveValue(const double FadeFraction) const
```

AST · строки 401–407

```
403 Вызывает check(FadeFraction <= 1.f)
404 Вызывает check(FadeFraction >= 0.f)
406 Возвращает FMath::Pow(FadeFraction, FadeCurve)
```

<a id="sym-185070"></a>

## UFadeCurveFunctionExponential::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 409 · function

```
const double UFadeCurveFunctionExponential::GetFadeOutCurveValue(const double FadeFraction) const
```

AST · строки 409–416

```
412 Вызывает check(FadeFraction <= 1.f)
413 Вызывает check(FadeFraction >= 0.f)
415 Возвращает FMath::Pow(-FadeFraction + 1.0, FadeCurve)
```

<a id="sym-185071"></a>

## UFadeCurveFunctionLogarithmic::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 418 · function

```
const double UFadeCurveFunctionLogarithmic::GetFadeInCurveValue(const double FadeFraction) const
```

AST · строки 418–424

```
420 Вызывает check(FadeFraction <= 1.f)
421 Вызывает check(FadeFraction >= 0.f)
423 Возвращает FMath::Pow(FadeFraction, FadeCurve)
```

<a id="sym-185072"></a>

## UFadeCurveFunctionLogarithmic::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 426 · function

```
const double UFadeCurveFunctionLogarithmic::GetFadeOutCurveValue(const double FadeFraction) const
```

AST · строки 426–433

```
429 Вызывает check(FadeFraction <= 1.f)
430 Вызывает check(FadeFraction >= 0.f)
432 Возвращает FMath::Pow(-FadeFraction + 1.0, FadeCurve)
```

<a id="sym-185073"></a>

## UFadeCurveFunctionSigmoid::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 435 · function

```
const double UFadeCurveFunctionSigmoid::GetFadeInCurveValue(const double FadeFraction) const
```

AST · строки 435–462

```
438 Вызывает check(FadeFraction <= 1.f)
439 Вызывает check(FadeFraction >= 0.f)
440 Вызывает check(WaveformTrasnformationTrimFadePrivate::XMultiplier > 0.0)
442 Если (FadeFraction == 0.f || FadeFraction == 1.f)
444   Возвращает FadeFraction
447 Объявляет — double CurveValue = 1;
448 Объявляет — const double x = FadeFraction;
449 Объявляет — const double a = static_cast<float>(-FMath::Clamp(SFadeCurve, 0.1f, 1.0f));
450 Объявляет — const double k = 20 * FMath::Pow(a, 5);
452 Если (FadeFraction <= 0.5)
454   Записывает в CurveValue значение -(FMath::Tanh(k * PI * FMath::LogX(10, WaveformTrasnformationTrimFadePrivate::XMultiplier * x) + ((k * PI) / 2))) / 2 + 0.5
456 Иначе
458   Записывает в CurveValue значение (FMath::Tanh(k * PI * FMath::LogX(10, WaveformTrasnformationTrimFadePrivate::XMultiplier * (-x + 1)) + ((k * PI) / 2))) / 2 + 0.5
461 Возвращает CurveValue
```

<a id="sym-185074"></a>

## UFadeCurveFunctionSigmoid::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 464 · function

```
const double UFadeCurveFunctionSigmoid::GetFadeOutCurveValue(const double FadeFraction) const
```

AST · строки 464–491

```
467 Вызывает check(FadeFraction <= 1.f)
468 Вызывает check(FadeFraction >= 0.f)
469 Вызывает check(WaveformTrasnformationTrimFadePrivate::XMultiplier > 0.0)
471 Если (FadeFraction == 0.f || FadeFraction == 1.f)
473   Возвращает 1.0 - FadeFraction
476 Объявляет — double CurveValue = 1;
477 Объявляет — const double x = FadeFraction;
478 Объявляет — const double a = static_cast<float>(FMath::Clamp(SFadeCurve, 0.1f, 1.0f));
479 Объявляет — const double k = 20 * FMath::Pow(a, 5);
481 Если (FadeFraction <= 0.5)
483   Записывает в CurveValue значение -(FMath::Tanh(k * PI * FMath::LogX(10, WaveformTrasnformationTrimFadePrivate::XMultiplier * x) + ((k * PI) / 2))) / 2 + 0.5
485 Иначе
487   Записывает в CurveValue значение (FMath::Tanh(k * PI * FMath::LogX(10, WaveformTrasnformationTrimFadePrivate::XMultiplier * (-x + 1)) + ((k * PI) / 2))) / 2 + 0.5
490 Возвращает CurveValue
```

<a id="sym-185075"></a>

## FFadeFunctionData::MigrateToTransformationFadeFunction

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFade.cpp, строка 493 · function

```
void FFadeFunctionData::MigrateToTransformationFadeFunction(const TObjectPtr<UWaveformTransformationFade> InFadeTransformation,FTransformationFadeFunctionData & NewFadeRegion)
```

AST · строки 493–511

```
495 Вызывает check(InFadeTransformation)
496 Вызывает check(InFadeTransformation->GetFadeRegionsNum() == 1)
498 Если (FadeIn)
500   Вызывает WaveformTrasnformationTrimFadePrivate::MigrateToTransformationFadeFunction(InFadeTransformation, FadeIn, NewFadeRegion.FadeIn)
502   Записывает в FadeIn значение nullptr
505 Если (FadeOut)
507   Вызывает WaveformTrasnformationTrimFadePrivate::MigrateToTransformationFadeFunction(InFadeTransformation, FadeOut, NewFadeRegion.FadeOut)
509   Записывает в FadeOut значение nullptr
```

<a id="sym-185076"></a>

## FWaveformTransformationTrimFadeCustomization::MakeInstance

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFadeCustomization.cpp, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FWaveformTransformationTrimFadeCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWaveformTransformationTrimFadeCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает MakeShareable(new FWaveformTransformationTrimFadeCustomization)
```

<a id="sym-185077"></a>

## FWaveformTransformationTrimFadeCustomization::CustomizeHeader

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFadeCustomization.cpp, строка 17 · function

```
void FWaveformTransformationTrimFadeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 17–24

```
20 Объявляет — constexpr bool bDisplayDefaultPropertyButtons = false;
22 Операция — HeaderRow.NameContent()[PropertyHandle->CreatePropertyNameWidget()] .ValueContent()[PropertyHandle->CreatePropertyValueWidget(bDisplayDefaultPropertyButtons)]
```

<a id="sym-185078"></a>

## FWaveformTransformationTrimFadeCustomization::CustomizeChildren

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFadeCustomization.cpp, строка 26 · function

```
void FWaveformTransformationTrimFadeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 26–165

```
29 Объявляет — IDetailGroup& TrimGroup = ChildBuilder.AddGroup(TEXT("TrimGroup"), FText::FromString(TEXT("Trim")), true);
31 Объявляет — TSharedPtr<IPropertyHandle> StartTimeHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UWaveformTransformationTrimFade, StartTime));
32 Если (StartTimeHandle && StartTimeHandle->IsValidHandle())
34   Вызывает TrimGroup.AddPropertyRow(StartTimeHandle.ToSharedRef())
37 Объявляет — TSharedPtr<IPropertyHandle> EndTimeHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UWaveformTransformationTrimFade, EndTime));
38 Если (EndTimeHandle && EndTimeHandle->IsValidHandle())
40   Вызывает TrimGroup.AddPropertyRow(EndTimeHandle.ToSharedRef())
43 Объявляет — IDetailGroup& FadeGroup = ChildBuilder.AddGroup(TEXT("FadeGroup"), FText::FromString(TEXT("Fade")), true);
45 Объявляет — TSharedPtr<IPropertyHandle> FadeTransformationHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UWaveformTransformationTrimFade, FadeTransformation));
46 Если (FadeTransformationHandle && FadeTransformationHandle->IsValidHandle())
48   Объявляет — TSharedPtr<IPropertyHandle> FadeRegionArrayHandle = FadeTransformationHandle->GetChildHandle(UWaveformTransformationFade::GetFadeRegionsPropertyName());
49   Если (FadeRegionArrayHandle && FadeRegionArrayHandle->IsValidHandle())
51     Объявляет — TSharedPtr<IPropertyHandleArray> FadeRegionArray = FadeRegionArrayHandle->AsArray();
52     Если (FadeRegionArray)
54       Объявляет — uint32 NumRegions = 0;
55       Вызывает FadeRegionArray->GetNumElements(NumRegions)
57       Цикл — for (uint32 Index = 0; Index < NumRegions; Index++)
59         Объявляет — TSharedPtr<IPropertyHandle> FadeRegionHandle = FadeRegionArray->GetElement(Index);
60         Если (FadeRegionHandle && FadeRegionHandle->IsValidHandle())
63           Объявляет — TSharedPtr<IPropertyHandle> FadeInHandle = FadeRegionHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTransformationFadeFunctionData, FadeIn));
64           Если (FadeInHandle && FadeInHandle->IsValidHandle())
66             Объявляет — IDetailGroup& FadeInGroup = FadeGroup.AddGroup(TEXT("FadeInGroup"), FText::FromString(TEXT("Fade In")), true);
67             Вызывает FadeInGroup.AddPropertyRow(FadeInHandle.ToSharedRef())
69             Объявляет — TSharedPtr<IPropertyHandle> FadeInDurHandle = FadeInHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UTransformationFadeFunction, Duration));
70             Если (FadeInDurHandle && FadeInDurHandle->IsValidHandle())
72               Вызывает FadeInGroup.AddPropertyRow(FadeInDurHandle.ToSharedRef())
75             Объявляет — TSharedPtr<IPropertyHandle> FadeInOffsetHandle = FadeInHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UTransformationFadeFunction, FrameOffset));
76             Если (FadeInOffsetHandle && FadeInOffsetHandle->IsValidHandle())
78               Вызывает FadeInOffsetHandle->MarkHiddenByCustomization()
81             Объявляет — UObject* FadeInObject = nullptr;
82             Если (FadeInHandle->GetValue(FadeInObject) == FPropertyAccess::Success && FadeInObject)
84               Если (FadeInObject->IsA<UTransformationFadeCurveFunctionExponential>())
86                 Объявляет — TSharedPtr<IPropertyHandle> FadeCurveHandle = FadeInHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UTransformationFadeCurveFunctionExponential, FadeCurve));
87                 Если (FadeCurveHandle && FadeCurveHandle->IsValidHandle())
89                   Вызывает FadeInGroup.AddPropertyRow(FadeCurveHandle.ToSharedRef())
92               Иначе
92                 Если (FadeInObject->IsA<UTransformationFadeCurveFunctionLogarithmic>())
94                   Объявляет — TSharedPtr<IPropertyHandle> FadeCurveHandle = FadeInHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UTransformationFadeCurveFunctionLogarithmic, FadeCurve));
95                   Если (FadeCurveHandle && FadeCurveHandle->IsValidHandle())
97                     Вызывает FadeInGroup.AddPropertyRow(FadeCurveHandle.ToSharedRef())
100                 Иначе
100                   Если (FadeInObject->IsA<UTransformationFadeCurveFunctionSigmoid>())
102                     Объявляет — TSharedPtr<IPropertyHandle> FadeCurveHandle = FadeInHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UTransformationFadeCurveFunctionSigmoid, SigmoidFadeCurve));
103                     Если (FadeCurveHandle && FadeCurveHandle->IsValidHandle())
105                       Вызывает FadeInGroup.AddPropertyRow(FadeCurveHandle.ToSharedRef())
111           Объявляет — TSharedPtr<IPropertyHandle> FadeOutHandle = FadeRegionHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FTransformationFadeFunctionData, FadeOut));
112           Если (FadeOutHandle && FadeOutHandle->IsValidHandle())
114             Объявляет — IDetailGroup& FadeOutGroup = FadeGroup.AddGroup(TEXT("FadeOutGroup"), FText::FromString(TEXT("Fade Out")), true);
115             Вызывает FadeOutGroup.AddPropertyRow(FadeOutHandle.ToSharedRef())
117             Объявляет — TSharedPtr<IPropertyHandle> FadeInDurHandle = FadeOutHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UTransformationFadeFunction, Duration));
118             Если (FadeInDurHandle && FadeInDurHandle->IsValidHandle())
120               Вызывает FadeOutGroup.AddPropertyRow(FadeInDurHandle.ToSharedRef())
123             Объявляет — TSharedPtr<IPropertyHandle> FadeOutOffsetHandle = FadeOutHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UTransformationFadeFunction, FrameOffset));
124             Если (FadeOutOffsetHandle && FadeOutOffsetHandle->IsValidHandle())
126               Вызывает FadeOutOffsetHandle->MarkHiddenByCustomization()
129             Объявляет — UObject* FadeOutObject = nullptr;
130             Если (FadeOutHandle->GetValue(FadeOutObject) == FPropertyAccess::Success && FadeOutObject)
132               Если (FadeOutObject->IsA<UTransformationFadeCurveFunctionExponential>())
134                 Объявляет — TSharedPtr<IPropertyHandle> FadeCurveHandle = FadeOutHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UTransformationFadeCurveFunctionExponential, FadeCurve));
135                 Если (FadeCurveHandle && FadeCurveHandle->IsValidHandle())
137                   Вызывает FadeOutGroup.AddPropertyRow(FadeCurveHandle.ToSharedRef())
140               Иначе
140                 Если (FadeOutObject->IsA<UTransformationFadeCurveFunctionLogarithmic>())
142                   Объявляет — TSharedPtr<IPropertyHandle> FadeCurveHandle = FadeOutHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UTransformationFadeCurveFunctionLogarithmic, FadeCurve));
143                   Если (FadeCurveHandle && FadeCurveHandle->IsValidHandle())
145                     Вызывает FadeOutGroup.AddPropertyRow(FadeCurveHandle.ToSharedRef())
148                 Иначе
148                   Если (FadeOutObject->IsA<UTransformationFadeCurveFunctionSigmoid>())
150                     Объявляет — TSharedPtr<IPropertyHandle> FadeCurveHandle = FadeOutHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(UTransformationFadeCurveFunctionSigmoid, SigmoidFadeCurve));
151                     Если (FadeCurveHandle && FadeCurveHandle->IsValidHandle())
153                       Вызывает FadeOutGroup.AddPropertyRow(FadeCurveHandle.ToSharedRef())
```

<a id="sym-185079"></a>

## FWaveformTransformationTrimFadeCustomization::MakeInstance

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFadeCustomization.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FWaveformTransformationTrimFadeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0186.md#sym-185076)

<a id="sym-185080"></a>

## FWaveformTransformationTrimFadeCustomization::CustomizeHeader

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFadeCustomization.h, строка 14 · prototype

```
void FWaveformTransformationTrimFadeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0186.md#sym-185077)

<a id="sym-185081"></a>

## FWaveformTransformationTrimFadeCustomization::CustomizeChildren

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationTrimFadeCustomization.h, строка 16 · prototype

```
void FWaveformTransformationTrimFadeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0186.md#sym-185078)

<a id="sym-185082"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationsModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogWaveformTransformation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-185083"></a>

## FWaveformTransformationsModule::StartupModule

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationsModule.cpp, строка 14 · function

```
void FWaveformTransformationsModule::StartupModule()
```

AST · строки 14–41

```
16 Вызывает IModuleInterface::StartupModule()
18 Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::LoadModulePtr<FPropertyEditorModule>("PropertyEditor");
20 Если (PropertyEditorModule == nullptr)
22   Завершает вызов без значения
25 Вызывает PropertyEditorModule->RegisterCustomPropertyTypeLayout( "WaveformTransformationMarkers", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWaveformTransformationMarkersObjectCustomization::MakeInstance) )
30 Вызывает PropertyEditorModule->RegisterCustomPropertyTypeLayout( "WaveformTransformationTrimFade", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWaveformTransformationTrimFadeCustomization::MakeInstance) )
35 Вызывает PropertyEditorModule->RegisterCustomPropertyTypeLayout( "WaveformTransformationFade", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWaveformTransformationFadeCustomization::MakeInstance) )
40 Вызывает PropertyEditorModule->NotifyCustomizationModuleChanged()
```

<a id="sym-185084"></a>

## FWaveformTransformationsModule::ShutdownModule

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationsModule.cpp, строка 43 · function

```
void FWaveformTransformationsModule::ShutdownModule()
```

AST · строки 43–56

```
45 Вызывает IModuleInterface::ShutdownModule()
47 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
49   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
51   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("WaveformTransformationMarkers")
52   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("WaveformTransformationTrimFade")
53   Вызывает PropertyEditorModule.UnregisterCustomPropertyTypeLayout("WaveformTransformationFade")
54   Вызывает PropertyEditorModule.NotifyCustomizationModuleChanged()
```

<a id="sym-185085"></a>

## IMPLEMENT_MODULE

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Private/WaveformTransformationsModule.cpp, строка 58 · prototype

```
IMPLEMENT_MODULE(FWaveformTransformationsModule,WaveformTransformations)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-185086"></a>

## WaveformAudioAnalysis::GetRMSPeak

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformAudioAnalysisFunctions.h, строка 11 · prototype

```
UE_API float WaveformAudioAnalysis::GetRMSPeak(const Audio::FAlignedFloatBuffer & InputAudio,float SampleRate,int32 NumChannels)
```

[Разбор связанной реализации](symbols-0185.md#sym-184975)

<a id="sym-185087"></a>

## WaveformAudioAnalysis::GetLoudnessPeak

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformAudioAnalysisFunctions.h, строка 13 · prototype

```
UE_API float WaveformAudioAnalysis::GetLoudnessPeak(const Audio::FAlignedFloatBuffer & InputAudio,float SampleRate,int32 NumChannels)
```

[Разбор связанной реализации](symbols-0185.md#sym-184978)

<a id="sym-185088"></a>

## WaveformAudioAnalysis::GetPeakSampleValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformAudioAnalysisFunctions.h, строка 15 · prototype

```
UE_API float WaveformAudioAnalysis::GetPeakSampleValue(const Audio::FAlignedFloatBuffer & InputAudio)
```

[Разбор связанной реализации](symbols-0185.md#sym-184980)

<a id="sym-185089"></a>

## WaveformAudioAnalysis::GetLUFS

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformAudioAnalysisFunctions.h, строка 18 · prototype

```
UE_API float WaveformAudioAnalysis::GetLUFS(const Audio::FAlignedFloatBuffer & InputAudio,float SampleRate,int32 NumChannels)
```

[Разбор связанной реализации](symbols-0185.md#sym-184981)

Комментарий исходника

```
Gated Loudness K-Weighted relative to Full Scale (Not-Real-Time)
```

<a id="sym-185090"></a>

## FWaveTransformationEffectChain::FWaveTransformationEffectChain

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationEffectChain.h, строка 16 · prototype

```
UE_API FWaveTransformationEffectChain::FWaveTransformationEffectChain(TArray<TObjectPtr<class USoundEffectSourcePreset>> & InEffectPresets)
```

[Разбор связанной реализации](symbols-0185.md#sym-184982)

<a id="sym-185091"></a>

## FWaveTransformationEffectChain::ProcessAudio

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationEffectChain.h, строка 18 · prototype

```
UE_API void FWaveTransformationEffectChain::ProcessAudio(Audio::FWaveformTransformationWaveInfo & InOutWaveInfo) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184983)

<a id="sym-185092"></a>

## FWaveTransformationEffectChain::SupportsRealtimePreview

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationEffectChain.h, строка 20 · function

```
bool FWaveTransformationEffectChain::SupportsRealtimePreview() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-185093"></a>

## FWaveTransformationEffectChain::FileChangeLengthPriority

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationEffectChain.h, строка 21 · function

```
Audio::ETransformationPriority FWaveTransformationEffectChain::FileChangeLengthPriority() const
```

AST · строки 21–21

```
21 Возвращает Audio::ETransformationPriority::High
```

<a id="sym-185094"></a>

## UWaveformTransformationEffectChain::CreateTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationEffectChain.h, строка 43 · prototype

```
UE_API Audio::FTransformationPtr UWaveformTransformationEffectChain::CreateTransformation() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184984)

<a id="sym-185095"></a>

## UWaveformTransformationEffectChain::GetTransformationHash

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationEffectChain.h, строка 44 · function

```
FString UWaveformTransformationEffectChain::GetTransformationHash() const
```

AST · строки 44–44

```
44 Возвращает ""
```

<a id="sym-185096"></a>

## UTransformationFadeFunction::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 18 · function

```
const double UTransformationFadeFunction::GetFadeInCurveValue(const double FadeFraction) const
```

AST · строки 18–18

```
18 Возвращает FadeFraction
```

<a id="sym-185097"></a>

## UTransformationFadeFunction::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 19 · function

```
const double UTransformationFadeFunction::GetFadeOutCurveValue(const double FadeFraction) const
```

AST · строки 19–19

```
19 Возвращает 1.0 - FadeFraction
```

<a id="sym-185098"></a>

## UTransformationFadeCurveFunction::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 34 · function

```
const double UTransformationFadeCurveFunction::GetFadeInCurveValue(const double FadeFraction) const
```

AST · строки 34–34

```
34 Возвращает FadeFraction
```

<a id="sym-185099"></a>

## UTransformationFadeCurveFunction::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 35 · function

```
const double UTransformationFadeCurveFunction::GetFadeOutCurveValue(const double FadeFraction) const
```

AST · строки 35–35

```
35 Возвращает 1.0 - FadeFraction
```

<a id="sym-185100"></a>

## UTransformationFadeCurveFunction::SetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 37 · function

```
void UTransformationFadeCurveFunction::SetFadeCurve(const float InFadeCurve)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-185101"></a>

## UTransformationFadeCurveFunction::GetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 38 · function

```
const float UTransformationFadeCurveFunction::GetFadeCurve() const
```

AST · строки 38–38

```
38 Возвращает 0.f
```

<a id="sym-185102"></a>

## UTransformationFadeCurveFunction::GetFadeCurvePropertyName

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 39 · function

```
const FText UTransformationFadeCurveFunction::GetFadeCurvePropertyName() const
```

Возвращает результат FText::FromName с аргументами NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает FText::FromName(NAME_None)
```

<a id="sym-185103"></a>

## UTransformationFadeCurveFunction::GetFadeCurveMin

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 42 · function

```
const float UTransformationFadeCurveFunction::GetFadeCurveMin() const
```

AST · строки 42–42

```
42 Возвращает 0.f
```

<a id="sym-185104"></a>

## UTransformationFadeCurveFunction::GetFadeCurveMax

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 43 · function

```
const float UTransformationFadeCurveFunction::GetFadeCurveMax() const
```

AST · строки 43–43

```
43 Возвращает 1.f
```

<a id="sym-185105"></a>

## UTransformationFadeFunctionLinear::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 52 · prototype

```
UE_API const double UTransformationFadeFunctionLinear::GetFadeInCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184996)

<a id="sym-185106"></a>

## UTransformationFadeFunctionLinear::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 53 · prototype

```
UE_API const double UTransformationFadeFunctionLinear::GetFadeOutCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184997)

<a id="sym-185107"></a>

## UTransformationFadeCurveFunctionExponential::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 62 · prototype

```
UE_API const double UTransformationFadeCurveFunctionExponential::GetFadeInCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184998)

<a id="sym-185108"></a>

## UTransformationFadeCurveFunctionExponential::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 63 · prototype

```
UE_API const double UTransformationFadeCurveFunctionExponential::GetFadeOutCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184999)

<a id="sym-185109"></a>

## UTransformationFadeCurveFunctionExponential::SetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 65 · function

```
void UTransformationFadeCurveFunctionExponential::SetFadeCurve(const float InFadeCurve)
```

AST · строки 65–65

```
65 Записывает в FadeCurve значение FMath::Clamp(InFadeCurve, GetFadeCurveMin(), GetFadeCurveMax())
```

<a id="sym-185110"></a>

## UTransformationFadeCurveFunctionExponential::GetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 66 · function

```
const float UTransformationFadeCurveFunctionExponential::GetFadeCurve() const
```

AST · строки 66–66

```
66 Возвращает FadeCurve
```

<a id="sym-185111"></a>

## UTransformationFadeCurveFunctionExponential::GetFadeCurvePropertyName

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 67 · function

```
const FText UTransformationFadeCurveFunctionExponential::GetFadeCurvePropertyName() const
```

AST · строки 67–67

```
67 Возвращает FText::FromName(GET_MEMBER_NAME_CHECKED(UTransformationFadeCurveFunctionExponential, FadeCurve))
```

<a id="sym-185112"></a>

## UTransformationFadeCurveFunctionExponential::GetFadeCurveMin

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 73 · function

```
const float UTransformationFadeCurveFunctionExponential::GetFadeCurveMin() const
```

AST · строки 73–73

```
73 Возвращает 1.f
```

<a id="sym-185113"></a>

## UTransformationFadeCurveFunctionExponential::GetFadeCurveMax

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 74 · function

```
const float UTransformationFadeCurveFunctionExponential::GetFadeCurveMax() const
```

AST · строки 74–74

```
74 Возвращает 10.f
```

<a id="sym-185114"></a>

## UTransformationFadeCurveFunctionLogarithmic::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 83 · prototype

```
UE_API const double UTransformationFadeCurveFunctionLogarithmic::GetFadeInCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0185.md#sym-185000)

<a id="sym-185115"></a>

## UTransformationFadeCurveFunctionLogarithmic::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 84 · prototype

```
UE_API const double UTransformationFadeCurveFunctionLogarithmic::GetFadeOutCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185001)

<a id="sym-185116"></a>

## UTransformationFadeCurveFunctionLogarithmic::SetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 86 · function

```
void UTransformationFadeCurveFunctionLogarithmic::SetFadeCurve(const float InFadeCurve)
```

AST · строки 86–86

```
86 Записывает в FadeCurve значение FMath::Clamp(InFadeCurve, GetFadeCurveMin(), GetFadeCurveMax())
```

<a id="sym-185117"></a>

## UTransformationFadeCurveFunctionLogarithmic::GetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 87 · function

```
const float UTransformationFadeCurveFunctionLogarithmic::GetFadeCurve() const
```

AST · строки 87–87

```
87 Возвращает FadeCurve
```

<a id="sym-185118"></a>

## UTransformationFadeCurveFunctionLogarithmic::GetFadeCurvePropertyName

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 88 · function

```
const FText UTransformationFadeCurveFunctionLogarithmic::GetFadeCurvePropertyName() const
```

AST · строки 88–88

```
88 Возвращает FText::FromName(GET_MEMBER_NAME_CHECKED(UTransformationFadeCurveFunctionLogarithmic, FadeCurve))
```

<a id="sym-185119"></a>

## UTransformationFadeCurveFunctionSigmoid::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 100 · prototype

```
UE_API const double UTransformationFadeCurveFunctionSigmoid::GetFadeInCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185002)

<a id="sym-185120"></a>

## UTransformationFadeCurveFunctionSigmoid::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 101 · prototype

```
UE_API const double UTransformationFadeCurveFunctionSigmoid::GetFadeOutCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185003)

<a id="sym-185121"></a>

## UTransformationFadeCurveFunctionSigmoid::SetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 103 · function

```
void UTransformationFadeCurveFunctionSigmoid::SetFadeCurve(const float InFadeCurve)
```

AST · строки 103–103

```
103 Записывает в SigmoidFadeCurve значение FMath::Clamp(InFadeCurve, GetFadeCurveMin(), GetFadeCurveMax())
```

<a id="sym-185122"></a>

## UTransformationFadeCurveFunctionSigmoid::GetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 104 · function

```
const float UTransformationFadeCurveFunctionSigmoid::GetFadeCurve() const
```

AST · строки 104–104

```
104 Возвращает SigmoidFadeCurve
```

<a id="sym-185123"></a>

## UTransformationFadeCurveFunctionSigmoid::GetFadeCurvePropertyName

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 105 · function

```
const FText UTransformationFadeCurveFunctionSigmoid::GetFadeCurvePropertyName() const
```

AST · строки 105–105

```
105 Возвращает FText::FromName(GET_MEMBER_NAME_CHECKED(UTransformationFadeCurveFunctionSigmoid, SigmoidFadeCurve))
```

<a id="sym-185124"></a>

## FWaveTransformationFade::FWaveTransformationFade

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 138 · prototype

```
UE_API FWaveTransformationFade::FWaveTransformationFade(const TArray<FTransformationFadeFunctionData> & InFadeRegions,const int64 InStartFrameOffset,const int64 InEndFrameOffset)
```

[Разбор связанной реализации](symbols-0185.md#sym-184987)

<a id="sym-185125"></a>

## FWaveTransformationFade::ProcessAudio

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 139 · prototype

```
UE_API void FWaveTransformationFade::ProcessAudio(Audio::FWaveformTransformationWaveInfo & InOutWaveInfo) const
```

[Разбор связанной реализации](symbols-0185.md#sym-184988)

<a id="sym-185126"></a>

## UWaveformTransformationFade::UWaveformTransformationFade

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 157 · prototype

```
UWaveformTransformationFade::UWaveformTransformationFade(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0185.md#sym-184989)

<a id="sym-185127"></a>

## UWaveformTransformationFade::PostEditChangeProperty

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 160 · prototype

```
UE_API void UWaveformTransformationFade::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0185.md#sym-184990)

<a id="sym-185128"></a>

## UWaveformTransformationFade::GetTransformationHash

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 162 · prototype

```
UE_API FString UWaveformTransformationFade::GetTransformationHash() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184991)

<a id="sym-185129"></a>

## UWaveformTransformationFade::CreateTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 167 · prototype

```
UE_API Audio::FTransformationPtr UWaveformTransformationFade::CreateTransformation() const
```

[Разбор связанной реализации](symbols-0185.md#sym-184992)

<a id="sym-185130"></a>

## UWaveformTransformationFade::UpdateConfiguration

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 169 · prototype

```
UE_API void UWaveformTransformationFade::UpdateConfiguration(FWaveTransformUObjectConfiguration & InOutConfiguration)
```

[Разбор связанной реализации](symbols-0185.md#sym-184993)

<a id="sym-185131"></a>

## UWaveformTransformationFade::GetSampleRate

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 171 · function

```
const float UWaveformTransformationFade::GetSampleRate() const
```

AST · строки 171–171

```
171 Возвращает SampleRate
```

<a id="sym-185132"></a>

## UWaveformTransformationFade::GetFadeRegionsNum

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 173 · function

```
const int32 UWaveformTransformationFade::GetFadeRegionsNum() const
```

Возвращает результат FadeRegions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает FadeRegions.Num()
```

<a id="sym-185133"></a>

## UWaveformTransformationFade::GetFadeRegions

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 174 · function

```
const TArray<FTransformationFadeFunctionData> & UWaveformTransformationFade::GetFadeRegions() const
```

Границы Ctags · строки 174–174

```
174 Возвращает FadeRegions
```

<a id="sym-185134"></a>

## UWaveformTransformationFade::GetMutableFadeRegions

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 175 · function

```
TArray<FTransformationFadeFunctionData> & UWaveformTransformationFade::GetMutableFadeRegions()
```

Границы Ctags · строки 175–175

```
175 Возвращает FadeRegions
```

<a id="sym-185135"></a>

## UWaveformTransformationFade::LimitFadeRegionsToOne

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 179 · prototype

```
UE_API void UWaveformTransformationFade::LimitFadeRegionsToOne()
```

[Разбор связанной реализации](symbols-0185.md#sym-184994)

Комментарий исходника

```
Remove all fade regions other than the first one.
Logs a warning if it removes any fade regions
```

<a id="sym-185136"></a>

## UWaveformTransformationFade::GetFadeRegionsPropertyName

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 181 · function

```
FName UWaveformTransformationFade::GetFadeRegionsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UWaveformTransformationFade, FadeRegions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает GET_MEMBER_NAME_CHECKED(UWaveformTransformationFade, FadeRegions)
```

<a id="sym-185137"></a>

## UWaveformTransformationFade::UpdateDurationProperties

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationFade.h, строка 193 · prototype

```
UE_API void UWaveformTransformationFade::UpdateDurationProperties(const float InAvailableDuration)
```

[Разбор связанной реализации](symbols-0185.md#sym-184995)

<a id="sym-185138"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationLog.h, строка 9 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogWaveformTransformation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-185139"></a>

## UWaveCueArray::PostEditChangeProperty

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 38 · prototype

```
UE_API void UWaveCueArray::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185037)

<a id="sym-185140"></a>

## UWaveCueArray::PostEditChangeChainProperty

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 40 · prototype

```
UE_API void UWaveCueArray::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185038)

<a id="sym-185141"></a>

## UWaveCueArray::InitMarkersIfNotSet

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 44 · prototype

```
UE_API void UWaveCueArray::InitMarkersIfNotSet(const TArray<FSoundWaveCuePoint> & InMarkers)
```

[Разбор связанной реализации](symbols-0186.md#sym-185039)

Комментарий исходника

```
If uninitialized, init Marker array
```

<a id="sym-185142"></a>

## UWaveCueArray::Reset

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 46 · prototype

```
UE_API void UWaveCueArray::Reset()
```

[Разбор связанной реализации](symbols-0186.md#sym-185040)

Комментарий исходника

```
Uninitialize and empty Marker array
```

<a id="sym-185143"></a>

## UWaveCueArray::EnableLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 48 · prototype

```
UE_API void UWaveCueArray::EnableLoopRegion(FSoundWaveCuePoint * OutSoundWaveCue,bool bSetLoopRegion=true)
```

[Разбор связанной реализации](symbols-0186.md#sym-185041)

<a id="sym-185144"></a>

## UWaveCueArray::DECLARE_DELEGATE_OneParam

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 57 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UWaveCueArray::DECLARE_DELEGATE_OneParam(ModifyMarkerLoopRegionDelegate,ELoopModificationControls)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (ModifyMarkerLoopRegionDelegate,ELoopModificationControls). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-185145"></a>

## UWaveCueArray::DECLARE_DELEGATE_OneParam

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 62 · prototype

```
UWaveCueArray::DECLARE_DELEGATE_OneParam(CycleMarkerLoopRegionDelegate,ELoopModificationControls)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (CycleMarkerLoopRegionDelegate,ELoopModificationControls). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-185146"></a>

## UWaveCueArray::DECLARE_DELEGATE

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 71 · prototype

```
UWaveCueArray::DECLARE_DELEGATE(OnCueChange)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (OnCueChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-185147"></a>

## FWaveTransformationMarkers::FWaveTransformationMarkers

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 82 · prototype

```
UE_API FWaveTransformationMarkers::FWaveTransformationMarkers(double InStartLoopTime,double InEndLoopTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185011)

<a id="sym-185148"></a>

## FWaveTransformationMarkers::ProcessAudio

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 83 · prototype

```
UE_API void FWaveTransformationMarkers::ProcessAudio(Audio::FWaveformTransformationWaveInfo & InOutWaveInfo) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185012)

<a id="sym-185149"></a>

## FWaveTransformationMarkers::FileChangeLengthPriority

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 85 · function

```
Audio::ETransformationPriority FWaveTransformationMarkers::FileChangeLengthPriority() const
```

AST · строки 85–85

```
85 Возвращает Audio::ETransformationPriority::Low
```

<a id="sym-185150"></a>

## UWaveformTransformationMarkers::UWaveformTransformationMarkers

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 97 · prototype

```
UE_API UWaveformTransformationMarkers::UWaveformTransformationMarkers(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0186.md#sym-185013)

<a id="sym-185151"></a>

## UWaveformTransformationMarkers::PostEditChangeProperty

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 100 · prototype

```
UE_API void UWaveformTransformationMarkers::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185015)

<a id="sym-185152"></a>

## UWaveformTransformationMarkers::PostEditUndo

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 102 · prototype

```
void UWaveformTransformationMarkers::PostEditUndo()
```

[Разбор связанной реализации](symbols-0186.md#sym-185016)

<a id="sym-185153"></a>

## UWaveformTransformationMarkers::CreateTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 118 · prototype

```
UE_API Audio::FTransformationPtr UWaveformTransformationMarkers::CreateTransformation() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185017)

<a id="sym-185154"></a>

## UWaveformTransformationMarkers::UpdateConfiguration

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 120 · prototype

```
UE_API void UWaveformTransformationMarkers::UpdateConfiguration(FWaveTransformUObjectConfiguration & InOutConfiguration)
```

[Разбор связанной реализации](symbols-0186.md#sym-185018)

<a id="sym-185155"></a>

## UWaveformTransformationMarkers::OverwriteTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 121 · prototype

```
UE_API void UWaveformTransformationMarkers::OverwriteTransformation()
```

[Разбор связанной реализации](symbols-0186.md#sym-185019)

<a id="sym-185156"></a>

## UWaveformTransformationMarkers::ModifyMarkerLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 124 · prototype

```
UE_API void UWaveformTransformationMarkers::ModifyMarkerLoopRegion(ELoopModificationControls Modification) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185020)

<a id="sym-185157"></a>

## UWaveformTransformationMarkers::CycleMarkerLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 126 · prototype

```
UE_API void UWaveformTransformationMarkers::CycleMarkerLoopRegion(ELoopModificationControls Modification) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185021)

<a id="sym-185158"></a>

## UWaveformTransformationMarkers::ModifyMarkerLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 129 · prototype

```
UE_API void UWaveformTransformationMarkers::ModifyMarkerLoopRegion(ELoopModificationControls Modification,const TArray<float> & PCMArray,float NoiseThreshold=0.01f)
```

[Разбор связанной реализации](symbols-0186.md#sym-185022)

Комментарий исходника

```
Shift marker and loop region bounds with toolkit commands bound in the waveform editor
```

<a id="sym-185159"></a>

## UWaveformTransformationMarkers::CycleMarkerLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 131 · prototype

```
UE_API void UWaveformTransformationMarkers::CycleMarkerLoopRegion(ELoopModificationControls Modification)
```

[Разбор связанной реализации](symbols-0186.md#sym-185023)

Комментарий исходника

```
Set SelectedCue by cycling through cues and loops with toolkit commands bound in the waveform editor
```

<a id="sym-185160"></a>

## UWaveformTransformationMarkers::GetFramesToNextZeroCrossing

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 133 · prototype

```
UE_API int64 UWaveformTransformationMarkers::GetFramesToNextZeroCrossing(int64 StartFrame,int64 EndFrame,const TArray<float> & PCMArray,bool bCheckIncrementing,float NoiseThreshold,int ChannelCount)
```

[Разбор связанной реализации](symbols-0186.md#sym-185024)

<a id="sym-185161"></a>

## UWaveformTransformationMarkers::CheckZeroCrossingFrame

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 134 · prototype

```
UE_API int64 UWaveformTransformationMarkers::CheckZeroCrossingFrame(int64 CurrentSample,const TArray<float> & PCMArray,bool & bAllSamplesPositiveLastHighNoise,bool & bAllSamplesNegativeLastHighNoise,float NoiseThreshold,int ChannelCount)
```

[Разбор связанной реализации](symbols-0186.md#sym-185025)

<a id="sym-185162"></a>

## UWaveformTransformationMarkers::IsLoopRegionActive

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 136 · prototype

```
UE_API bool UWaveformTransformationMarkers::IsLoopRegionActive() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185026)

<a id="sym-185163"></a>

## UWaveformTransformationMarkers::SetLoopPreviewing

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 137 · prototype

```
UE_API void UWaveformTransformationMarkers::SetLoopPreviewing()
```

[Разбор связанной реализации](symbols-0186.md#sym-185027)

<a id="sym-185164"></a>

## UWaveformTransformationMarkers::ResetLoopPreviewing

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 140 · prototype

```
UE_API bool UWaveformTransformationMarkers::ResetLoopPreviewing()
```

[Разбор связанной реализации](symbols-0186.md#sym-185028)

Комментарий исходника

```
Returns true if reset
```

<a id="sym-185165"></a>

## UWaveformTransformationMarkers::AdjustLoopPreviewIfNotAligned

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 142 · prototype

```
UE_API bool UWaveformTransformationMarkers::AdjustLoopPreviewIfNotAligned()
```

[Разбор связанной реализации](symbols-0186.md#sym-185029)

Комментарий исходника

```
Returns true if reset
```

<a id="sym-185166"></a>

## UWaveformTransformationMarkers::OverwriteSoundWaveData

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 145 · prototype

```
UE_API void UWaveformTransformationMarkers::OverwriteSoundWaveData(USoundWave & InOutSoundWave)
```

[Разбор связанной реализации](symbols-0186.md#sym-185030)

<a id="sym-185167"></a>

## UWaveformTransformationMarkers::GetTransformationInfo

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 146 · prototype

```
UE_API void UWaveformTransformationMarkers::GetTransformationInfo(FWaveformTransformationInfo & InOutTransformationInfo) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185031)

<a id="sym-185168"></a>

## UWaveformTransformationMarkers::GetTransformationHash

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 147 · prototype

```
UE_API FString UWaveformTransformationMarkers::GetTransformationHash() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185032)

<a id="sym-185169"></a>

## UWaveformTransformationMarkers::GetSelectedMarker

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 150 · prototype

```
UE_API FSoundWaveCuePoint * UWaveformTransformationMarkers::GetSelectedMarker() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185033)

<a id="sym-185170"></a>

## UWaveformTransformationMarkers::PreviewSelectedLoop

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 154 · prototype

```
UE_API void UWaveformTransformationMarkers::PreviewSelectedLoop()
```

[Разбор связанной реализации](symbols-0186.md#sym-185034)

<a id="sym-185171"></a>

## UWaveformTransformationMarkers::SetIsPreviewingLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 155 · prototype

```
UE_API void UWaveformTransformationMarkers::SetIsPreviewingLoopRegion(double InStartTime,double InEndTime,bool bIsPreviewing)
```

[Разбор связанной реализации](symbols-0186.md#sym-185035)

<a id="sym-185172"></a>

## UWaveformTransformationMarkers::SelectLoopRegionByKeyboard

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationMarkers.h, строка 156 · prototype

```
UE_API void UWaveformTransformationMarkers::SelectLoopRegionByKeyboard(const FKey & PressedKey)
```

[Разбор связанной реализации](symbols-0186.md#sym-185036)

<a id="sym-185173"></a>

## FWaveTransformationNormalize::FWaveTransformationNormalize

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationNormalize.h, строка 23 · prototype

```
UE_API FWaveTransformationNormalize::FWaveTransformationNormalize(float InTarget,float InMaxGain,ENormalizationMode InMode)
```

[Разбор связанной реализации](symbols-0186.md#sym-185048)

<a id="sym-185174"></a>

## FWaveTransformationNormalize::ProcessAudio

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationNormalize.h, строка 25 · prototype

```
UE_API void FWaveTransformationNormalize::ProcessAudio(Audio::FWaveformTransformationWaveInfo & InOutWaveInfo) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185049)

<a id="sym-185175"></a>

## UWaveformTransformationNormalize::CreateTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationNormalize.h, строка 51 · prototype

```
UE_API Audio::FTransformationPtr UWaveformTransformationNormalize::CreateTransformation() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185050)

<a id="sym-185176"></a>

## UWaveformTransformationNormalize::GetTransformationPriority

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationNormalize.h, строка 52 · function

```
Audio::ETransformationPriority UWaveformTransformationNormalize::GetTransformationPriority() const
```

AST · строки 52–52

```
52 Возвращает Audio::ETransformationPriority::Low
```

<a id="sym-185177"></a>

## UWaveformTransformationNormalize::GetTransformationHash

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationNormalize.h, строка 55 · prototype

```
UE_API FString UWaveformTransformationNormalize::GetTransformationHash() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185051)

<a id="sym-185178"></a>

## UFadeFunction::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 19 · function

```
const double UFadeFunction::GetFadeInCurveValue(const double FadeFraction) const
```

AST · строки 19–19

```
19 Возвращает FadeFraction
```

<a id="sym-185179"></a>

## UFadeFunction::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 20 · function

```
const double UFadeFunction::GetFadeOutCurveValue(const double FadeFraction) const
```

AST · строки 20–20

```
20 Возвращает FadeFraction
```

<a id="sym-185180"></a>

## UFadeCurveFunction::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 33 · function

```
const double UFadeCurveFunction::GetFadeInCurveValue(const double FadeFraction) const
```

AST · строки 33–33

```
33 Возвращает FadeFraction
```

<a id="sym-185181"></a>

## UFadeCurveFunction::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 34 · function

```
const double UFadeCurveFunction::GetFadeOutCurveValue(const double FadeFraction) const
```

AST · строки 34–34

```
34 Возвращает FadeFraction
```

<a id="sym-185182"></a>

## UFadeCurveFunction::SetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 36 · function

```
void UFadeCurveFunction::SetFadeCurve(const float InFadeCurve)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-185183"></a>

## UFadeCurveFunction::GetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 37 · function

```
const float UFadeCurveFunction::GetFadeCurve() const
```

AST · строки 37–37

```
37 Возвращает 0.f
```

<a id="sym-185184"></a>

## UFadeCurveFunction::GetFadeCurvePropertyName

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 38 · function

```
const FText UFadeCurveFunction::GetFadeCurvePropertyName() const
```

Возвращает результат FText::FromName с аргументами NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает FText::FromName(NAME_None)
```

<a id="sym-185185"></a>

## UFadeCurveFunction::GetFadeCurveMin

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 41 · function

```
const float UFadeCurveFunction::GetFadeCurveMin() const
```

AST · строки 41–41

```
41 Возвращает 0.f
```

<a id="sym-185186"></a>

## UFadeCurveFunction::GetFadeCurveMax

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 42 · function

```
const float UFadeCurveFunction::GetFadeCurveMax() const
```

AST · строки 42–42

```
42 Возвращает 1.f
```

<a id="sym-185187"></a>

## UFadeFunctionLinear::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 51 · prototype

```
UE_API const double UFadeFunctionLinear::GetFadeInCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185067)

<a id="sym-185188"></a>

## UFadeFunctionLinear::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 52 · prototype

```
UE_API const double UFadeFunctionLinear::GetFadeOutCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185068)

<a id="sym-185189"></a>

## UFadeCurveFunctionExponential::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 61 · prototype

```
UE_API const double UFadeCurveFunctionExponential::GetFadeInCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185069)

<a id="sym-185190"></a>

## UFadeCurveFunctionExponential::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 62 · prototype

```
UE_API const double UFadeCurveFunctionExponential::GetFadeOutCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185070)

<a id="sym-185191"></a>

## UFadeCurveFunctionExponential::SetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 64 · function

```
void UFadeCurveFunctionExponential::SetFadeCurve(const float InFadeCurve)
```

AST · строки 64–64

```
64 Записывает в FadeCurve значение FMath::Clamp(InFadeCurve, GetFadeCurveMin(), GetFadeCurveMax())
```

<a id="sym-185192"></a>

## UFadeCurveFunctionExponential::GetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 65 · function

```
const float UFadeCurveFunctionExponential::GetFadeCurve() const
```

AST · строки 65–65

```
65 Возвращает FadeCurve
```

<a id="sym-185193"></a>

## UFadeCurveFunctionExponential::GetFadeCurvePropertyName

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 66 · function

```
const FText UFadeCurveFunctionExponential::GetFadeCurvePropertyName() const
```

AST · строки 66–66

```
66 Возвращает FText::FromName(GET_MEMBER_NAME_CHECKED(UFadeCurveFunctionExponential, FadeCurve))
```

<a id="sym-185194"></a>

## UFadeCurveFunctionExponential::GetFadeCurveMin

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 72 · function

```
const float UFadeCurveFunctionExponential::GetFadeCurveMin() const
```

AST · строки 72–72

```
72 Возвращает 1.f
```

<a id="sym-185195"></a>

## UFadeCurveFunctionExponential::GetFadeCurveMax

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 73 · function

```
const float UFadeCurveFunctionExponential::GetFadeCurveMax() const
```

AST · строки 73–73

```
73 Возвращает 10.f
```

<a id="sym-185196"></a>

## UFadeCurveFunctionLogarithmic::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 82 · prototype

```
UE_API const double UFadeCurveFunctionLogarithmic::GetFadeInCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185071)

<a id="sym-185197"></a>

## UFadeCurveFunctionLogarithmic::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 83 · prototype

```
UE_API const double UFadeCurveFunctionLogarithmic::GetFadeOutCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185072)

<a id="sym-185198"></a>

## UFadeCurveFunctionLogarithmic::SetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 85 · function

```
void UFadeCurveFunctionLogarithmic::SetFadeCurve(const float InFadeCurve)
```

AST · строки 85–85

```
85 Записывает в FadeCurve значение FMath::Clamp(InFadeCurve, GetFadeCurveMin(), GetFadeCurveMax())
```

<a id="sym-185199"></a>

## UFadeCurveFunctionLogarithmic::GetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 86 · function

```
const float UFadeCurveFunctionLogarithmic::GetFadeCurve() const
```

AST · строки 86–86

```
86 Возвращает FadeCurve
```

<a id="sym-185200"></a>

## UFadeCurveFunctionLogarithmic::GetFadeCurvePropertyName

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 87 · function

```
const FText UFadeCurveFunctionLogarithmic::GetFadeCurvePropertyName() const
```

AST · строки 87–87

```
87 Возвращает FText::FromName(GET_MEMBER_NAME_CHECKED(UFadeCurveFunctionLogarithmic, FadeCurve))
```

<a id="sym-185201"></a>

## UFadeCurveFunctionSigmoid::GetFadeInCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 99 · prototype

```
UE_API const double UFadeCurveFunctionSigmoid::GetFadeInCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185073)

<a id="sym-185202"></a>

## UFadeCurveFunctionSigmoid::GetFadeOutCurveValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 100 · prototype

```
UE_API const double UFadeCurveFunctionSigmoid::GetFadeOutCurveValue(const double FadeFraction) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185074)

<a id="sym-185203"></a>

## UFadeCurveFunctionSigmoid::SetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 102 · function

```
void UFadeCurveFunctionSigmoid::SetFadeCurve(const float InFadeCurve)
```

AST · строки 102–102

```
102 Записывает в SFadeCurve значение FMath::Clamp(InFadeCurve, GetFadeCurveMin(), GetFadeCurveMax())
```

<a id="sym-185204"></a>

## UFadeCurveFunctionSigmoid::GetFadeCurve

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 103 · function

```
const float UFadeCurveFunctionSigmoid::GetFadeCurve() const
```

AST · строки 103–103

```
103 Возвращает SFadeCurve
```

<a id="sym-185205"></a>

## UFadeCurveFunctionSigmoid::GetFadeCurvePropertyName

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 104 · function

```
const FText UFadeCurveFunctionSigmoid::GetFadeCurvePropertyName() const
```

AST · строки 104–104

```
104 Возвращает FText::FromName(GET_MEMBER_NAME_CHECKED(UFadeCurveFunctionSigmoid, SFadeCurve))
```

<a id="sym-185206"></a>

## FFadeFunctionData::MigrateToTransformationFadeFunction

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 121 · prototype

```
void FFadeFunctionData::MigrateToTransformationFadeFunction(const TObjectPtr<UWaveformTransformationFade> InFadeTransformation,FTransformationFadeFunctionData & NewFadeRegion)
```

[Разбор связанной реализации](symbols-0186.md#sym-185075)

<a id="sym-185207"></a>

## FWaveTransformationTrimFade::FWaveTransformationTrimFade

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 128 · prototype

```
UE_API FWaveTransformationTrimFade::FWaveTransformationTrimFade(TObjectPtr<UWaveformTransformationFade> InFadeTransformation,double InStartTime,double InEndTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185056)

<a id="sym-185208"></a>

## FWaveTransformationTrimFade::ProcessAudio

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 129 · prototype

```
UE_API void FWaveTransformationTrimFade::ProcessAudio(Audio::FWaveformTransformationWaveInfo & InOutWaveInfo) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185057)

<a id="sym-185209"></a>

## FWaveTransformationTrimFade::FileChangeLengthPriority

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 131 · function

```
Audio::ETransformationPriority FWaveTransformationTrimFade::FileChangeLengthPriority() const
```

AST · строки 131–131

```
131 Возвращает Audio::ETransformationPriority::High
```

<a id="sym-185210"></a>

## UWaveformTransformationTrimFade::UWaveformTransformationTrimFade

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 147 · prototype

```
UWaveformTransformationTrimFade::UWaveformTransformationTrimFade(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0186.md#sym-185058)

<a id="sym-185211"></a>

## UWaveformTransformationTrimFade::PostEditChangeProperty

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 150 · prototype

```
UE_API void UWaveformTransformationTrimFade::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185059)

<a id="sym-185212"></a>

## UWaveformTransformationTrimFade::GetTransformationHash

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 152 · prototype

```
UE_API FString UWaveformTransformationTrimFade::GetTransformationHash() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185060)

<a id="sym-185213"></a>

## UWaveformTransformationTrimFade::PostLoad

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 155 · prototype

```
UE_API void UWaveformTransformationTrimFade::PostLoad()
```

[Разбор связанной реализации](symbols-0186.md#sym-185061)

<a id="sym-185214"></a>

## UWaveformTransformationTrimFade::CreateTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 216 · prototype

```
UE_API Audio::FTransformationPtr UWaveformTransformationTrimFade::CreateTransformation() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185062)

<a id="sym-185215"></a>

## UWaveformTransformationTrimFade::UpdateConfiguration

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 218 · prototype

```
UE_API void UWaveformTransformationTrimFade::UpdateConfiguration(FWaveTransformUObjectConfiguration & InOutConfiguration)
```

[Разбор связанной реализации](symbols-0186.md#sym-185063)

<a id="sym-185216"></a>

## UWaveformTransformationTrimFade::GetTransformationPriority

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 219 · function

```
Audio::ETransformationPriority UWaveformTransformationTrimFade::GetTransformationPriority() const
```

AST · строки 219–219

```
219 Возвращает Audio::ETransformationPriority::High
```

<a id="sym-185217"></a>

## UWaveformTransformationTrimFade::GetFadeRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 221 · prototype

```
UE_API const FTransformationFadeFunctionData & UWaveformTransformationTrimFade::GetFadeRegion() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185064)

<a id="sym-185218"></a>

## UWaveformTransformationTrimFade::GetMutableFadeRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 222 · prototype

```
UE_API FTransformationFadeFunctionData & UWaveformTransformationTrimFade::GetMutableFadeRegion() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185065)

<a id="sym-185219"></a>

## UWaveformTransformationTrimFade::UpdateDurationProperties

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationTrimFade.h, строка 226 · prototype

```
UE_API void UWaveformTransformationTrimFade::UpdateDurationProperties(const float InAvailableDuration)
```

[Разбор связанной реализации](symbols-0186.md#sym-185066)

<a id="sym-185220"></a>

## FWaveformTransformationsModule::StartupModule

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationsModule.h, строка 10 · prototype

```
void FWaveformTransformationsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0186.md#sym-185083)

<a id="sym-185221"></a>

## FWaveformTransformationsModule::ShutdownModule

Plugins/Editor/WaveformEditor/Source/WaveformTransformations/Public/WaveformTransformationsModule.h, строка 11 · prototype

```
void FWaveformTransformationsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0186.md#sym-185084)

<a id="sym-185222"></a>

## FWaveformTransformationDurationRenderer::FWaveformTransformationDurationRenderer

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationDurationRenderer.cpp, строка 5 · function

```
FWaveformTransformationDurationRenderer::FWaveformTransformationDurationRenderer(const uint32 InOriginalWaveformNumFrames)
```

AST · строки 5–8

```
6 Инициализирует — : OriginalWaveformNumFrames(InOriginalWaveformNumFrames)
7 Пустое тело функции.
```

<a id="sym-185223"></a>

## FWaveformTransformationDurationRenderer::OnPaint

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationDurationRenderer.cpp, строка 10 · function

```
int32 FWaveformTransformationDurationRenderer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 10–57

```
13 Если (TransformationWaveInfo.NumChannels <= 0)
15   Возвращает LayerId
18 Объявляет — float OriginalWaveformNumFramesDen = static_cast<float>(OriginalWaveformNumFrames * TransformationWaveInfo.NumChannels);
19 Вызывает check(OriginalWaveformNumFramesDen > 0.f)
21 Объявляет — const float StartTimeRatio = static_cast<float>(TransformationWaveInfo.StartFrameOffset) / OriginalWaveformNumFramesDen;
22 Объявляет — const int64 EndSample = TransformationWaveInfo.StartFrameOffset + static_cast<int64>(TransformationWaveInfo.TotalNumSamples);
23 Объявляет — const float EndTimeRatio = static_cast<float>(EndSample) / OriginalWaveformNumFramesDen;
25 Объявляет — const bool bRenderLeftBox = StartTimeRatio >= 0.f;
26 Объявляет — const bool bRenderRightBox = EndTimeRatio <= 1.f;
28 Если (bRenderLeftBox)
30   Объявляет — const float RightMarginX = StartTimeRatio * AllottedGeometry.Size.X;
32   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(RightMarginX, AllottedGeometry.Size.Y), FSlateLayoutTransform()), FAppStyle::GetBrush(WaveformTransformationDurationHiglightParams::BackgroundBrushName), ESlateDrawEffect::None, WaveformTransformationDurationHiglightParams::BoxColor)
42 Если (bRenderRightBox)
44   Объявляет — const float LeftMarginX = EndTimeRatio * AllottedGeometry.Size.X;
46   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(AllottedGeometry.Size.X, AllottedGeometry.Size.Y), FSlateLayoutTransform(FVector2D(LeftMarginX, 0.f))), FAppStyle::GetBrush(WaveformTransformationDurationHiglightParams::BackgroundBrushName), ESlateDrawEffect::None, WaveformTransformationDurationHiglightParams::BoxColor)
56 Возвращает LayerId
```

<a id="sym-185224"></a>

## FWaveformTransformationDurationRenderer::SetOriginalWaveformFrames

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationDurationRenderer.cpp, строка 59 · function

```
void FWaveformTransformationDurationRenderer::SetOriginalWaveformFrames(const uint32 NumFrames)
```

Выполняет присваивание OriginalWaveformNumFrames из NumFrames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в OriginalWaveformNumFrames значение NumFrames
```

<a id="sym-185225"></a>

## FWaveformTransformationFadeRenderer::~FWaveformTransformationFadeRenderer

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 27 · function

```
FWaveformTransformationFadeRenderer::~FWaveformTransformationFadeRenderer()
```

AST · строки 27–36

```
29 Если (FSlateApplication::IsInitialized())
31   Вызывает FSlateApplication::Get().OnFocusChanging().Remove(PopupHandle)
32   Вызывает FSlateApplication::Get().OnApplicationActivationStateChanged().Remove(ApplicationActivationStateHandle)
35 Вызывает OnFadeModeChanged.Unbind()
```

<a id="sym-185226"></a>

## FWaveformTransformationFadeRenderer::OnPaint

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 38 · function

```
int32 FWaveformTransformationFadeRenderer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 38–44

```
40 Записывает в LayerId значение DrawOffsetHandles(AllottedGeometry, OutDrawElements, LayerId)
41 Записывает в LayerId значение DrawFadeCurves(AllottedGeometry, OutDrawElements, LayerId)
43 Возвращает LayerId
```

<a id="sym-185227"></a>

## FWaveformTransformationFadeRenderer::DrawOffsetHandles

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 46 · function

```
int32 FWaveformTransformationFadeRenderer::DrawOffsetHandles(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 46–76

```
48 Объявляет — const float HandleWidth = InteractionHandleSize;
50 Перебор — for (const FFadeRegion& FadeRegion : FadeRegions)
52   Объявляет — FPaintGeometry HandleGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(HandleWidth, HandleWidth), FSlateLayoutTransform(FVector2f(FadeRegion.FadeInStartX, AllottedGeometry.Size.Y - HandleWidth)));
54   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, HandleGeometry, &RoundedBoxBrush, ESlateDrawEffect::None, WaveformFadeRendererColors::FadeInColor )
63   Записывает в HandleGeometry значение AllottedGeometry.ToPaintGeometry(FVector2f(HandleWidth, HandleWidth), FSlateLayoutTransform(FVector2f(FadeRegion.FadeOutEndX - HandleWidth, AllottedGeometry.Size.Y - HandleWidth)))
65   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, HandleGeometry, &RoundedBoxBrush, ESlateDrawEffect::None, WaveformFadeRendererColors::FadeOutColor )
75 Возвращает LayerId
```

<a id="sym-185228"></a>

## FWaveformTransformationFadeRenderer::DrawFadeCurves

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 78 · function

```
int32 FWaveformTransformationFadeRenderer::DrawFadeCurves(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 78–154

```
80 Объявляет — const float HandleWidth = InteractionHandleSize;
81 Объявляет — const float HandleHeight = InteractionHandleSize;
82 Объявляет — const float HandleOffset = 0.0f;
84 Объявляет — const FSlateBrush* FadeInHandleBrush = FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeStart").GetIcon();
85 Объявляет — const FSlateBrush* FadeOutHandleBrush = FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeEnd").GetIcon();
87 Объявляет — FPaintGeometry HandleGeometry;
89 Перебор — for (const FFadeRegion& FadeRegion : FadeRegions)
91   Объявляет — const bool IsFadeInSelected = FadeRegion.FadeInEndInteractionXRange.Contains(MousePosition.X) && FadeRegion.FadeInEndInteractionYRange.Contains(MousePosition.Y);
92   Объявляет — const bool IsFadeOutSelected = FadeRegion.FadeOutStartInteractionXRange.Contains(MousePosition.X) && FadeRegion.FadeOutStartInteractionYRange.Contains(MousePosition.Y);
94   Если (FadeRegion.FadeInCurvePoints.Num() > 0)
96     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), FadeRegion.FadeInCurvePoints, ESlateDrawEffect::None, WaveformFadeRendererColors::LineColor )
105     Объявляет — const float HandleStart = FadeRegion.FadeInCurvePoints.Last(0).X;
106     Записывает в HandleGeometry значение AllottedGeometry.ToPaintGeometry(FVector2f(HandleWidth, HandleHeight), FSlateLayoutTransform(FVector2f(HandleStart - HandleOffset, 0)))
108   Иначе
110     Записывает в HandleGeometry значение AllottedGeometry.ToPaintGeometry(FVector2f(HandleWidth, HandleHeight), FSlateLayoutTransform(FVector2f(FadeRegion.FadeInStartX- HandleOffset, 0)))
113   Вызывает check(FadeInHandleBrush)
114   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, HandleGeometry, FadeInHandleBrush, ESlateDrawEffect::None, IsFadeInSelected ? WaveformFadeRendererColors::SelectionColor : WaveformFadeRendererColors::FadeInColor )
123   Если (FadeRegion.FadeOutCurvePoints.Num() > 0)
125     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), FadeRegion.FadeOutCurvePoints, ESlateDrawEffect::None, WaveformFadeRendererColors::LineColor )
134     Объявляет — const float HandleStart = FadeRegion.FadeOutCurvePoints[0].X - HandleWidth;
135     Записывает в HandleGeometry значение AllottedGeometry.ToPaintGeometry(FVector2f(HandleWidth, HandleHeight), FSlateLayoutTransform(FVector2f(HandleStart + HandleOffset, 0)))
137   Иначе
139     Записывает в HandleGeometry значение AllottedGeometry.ToPaintGeometry(FVector2f(HandleWidth, HandleHeight), FSlateLayoutTransform(FVector2f(FadeRegion.FadeOutEndX - HandleWidth + HandleOffset, 0)))
142   Вызывает check(FadeOutHandleBrush)
143   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, HandleGeometry, FadeOutHandleBrush, ESlateDrawEffect::None, IsFadeOutSelected ? WaveformFadeRendererColors::SelectionColor : WaveformFadeRendererColors::FadeOutColor )
153 Возвращает LayerId
```

<a id="sym-185229"></a>

## FWaveformTransformationFadeRenderer::GenerateFadeCurves

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 156 · function

```
void FWaveformTransformationFadeRenderer::GenerateFadeCurves(const FGeometry & AllottedGeometry)
```

AST · строки 156–267

```
158 Вызывает check(StrongFade)
159 Вызывает check(FadeRegions.Num() == StrongFade->GetFadeRegionsNum())
160 Вызывает check(TransformationWaveInfo.NumChannels > 0)
162 Объявляет — const int64 NumFrames = (TransformationWaveInfo.NumSamplesAvailable / TransformationWaveInfo.NumChannels);
164 Цикл — for (int32 Index = 0; Index < FadeRegions.Num(); Index++)
166   Вызывает check(FadeRegions[Index].FadeInStartX >= 0)
167   Вызывает check(FadeRegions[Index].FadeInEndX >= 0)
168   Вызывает check(StrongFade->GetFadeRegions()[Index].FadeIn)
169   Вызывает check(StrongFade->GetFadeRegions()[Index].FadeOut)
171   Если (StrongFade->GetFadeRegions()[Index].FadeIn->Duration > 0.f && PixelsPerFrame > 0.0)
173     Объявляет — const float FadeInTime = StrongFade->GetFadeRegions()[Index].FadeIn->Duration;
174     Объявляет — const float FadeInFrames = FadeInTime * TransformationWaveInfo.SampleRate;
175     Объявляет — const float FadeInPixelLength = FadeInFrames * PixelsPerFrame;
176     Вызывает check(FadeInPixelLength > 0.f)
178     Объявляет — const uint32 DisplayedFadeInPixelLength = (FadeRegions[Index].FadeInStartX < FadeRegions[Index].FadeInEndX) ? (FadeRegions[Index].FadeInEndX - FadeRegions[Index].FadeInStartX) : 0;
181     Если (DisplayedFadeInPixelLength > (NumFrames * PixelsPerFrame))
184       Завершает вызов без значения
187     Вызывает FadeRegions[Index].FadeInCurvePoints.SetNumUninitialized(DisplayedFadeInPixelLength)
189     Если (DisplayedFadeInPixelLength > 0)
192       Записывает в FadeRegions[Index].FadeInCurvePoints[0] значение FVector2D(FadeRegions[Index].FadeInStartX, AllottedGeometry.Size.Y)
194       Цикл — for (uint32 Pixel = 1; Pixel < DisplayedFadeInPixelLength; ++Pixel)
196         Объявляет — const double FadeFraction = FMath::Clamp(static_cast<float>(Pixel) / FadeInPixelLength, 0.f, 1.f);
197         Объявляет — const double CurveFunction = StrongFade->GetFadeRegions()[Index].FadeIn->GetFadeInCurveValue(FadeFraction);
200         Объявляет — const bool bNeedsFlickerPrevention = (Pixel == DisplayedFadeInPixelLength - 1) && DisplayedFadeInPixelLength != 1;
204         Объявляет — const double CurveValue = bNeedsFlickerPrevention ? 0.f : 1.f - CurveFunction;
206         Объявляет — const uint32 XCoordinate = Pixel + FadeRegions[Index].FadeInStartX;
207         Записывает в FadeRegions[Index].FadeInCurvePoints[Pixel] значение FVector2D(XCoordinate, CurveValue * AllottedGeometry.Size.Y)
210       Вызывает check(FadeRegions[Index].FadeInCurvePoints.Num() > 0)
211       Вызывает check(FadeRegions[Index].FadeInCurvePoints[0].Y == AllottedGeometry.Size.Y)
214   Иначе
216     Вызывает FadeRegions[Index].FadeInCurvePoints.SetNumUninitialized(0)
219   Если (StrongFade->GetFadeRegions()[Index].FadeOut->Duration > 0.f && PixelsPerFrame > 0.0)
221     Объявляет — const float FadeOutTime = StrongFade->GetFadeRegions()[Index].FadeOut->Duration;
222     Объявляет — const float FadeOutFrames = FadeOutTime * TransformationWaveInfo.SampleRate;
223     Объявляет — const float FadeOutPixelLength = FadeOutFrames * PixelsPerFrame;
224     Вызывает check(FadeOutPixelLength > 0.f)
226     Объявляет — const uint32 DisplayedFadeOutPixelLength = (FadeRegions[Index].FadeOutStartX < FadeRegions[Index].FadeOutEndX) ? (FadeRegions[Index].FadeOutEndX - FadeRegions[Index].FadeOutStartX) : 0;
229     Если (DisplayedFadeOutPixelLength > (NumFrames * PixelsPerFrame))
232       Завершает вызов без значения
235     Вызывает FadeRegions[Index].FadeOutCurvePoints.SetNumUninitialized(DisplayedFadeOutPixelLength)
237     Если (DisplayedFadeOutPixelLength > 0)
240       Записывает в FadeRegions[Index].FadeOutCurvePoints[0] значение FVector2D(FadeRegions[Index].FadeOutStartX, 0)
242       Цикл — for (uint32 Pixel = 1; Pixel < DisplayedFadeOutPixelLength; ++Pixel)
244         Объявляет — const double FadeFraction = FMath::Clamp(static_cast<float>(Pixel) / FadeOutPixelLength, 0.f, 1.f);
245         Объявляет — const double CurveFunction = StrongFade->GetFadeRegions()[Index].FadeOut->GetFadeOutCurveValue(FadeFraction);
248         Объявляет — const bool bNeedsFlickerPrevention = (Pixel == DisplayedFadeOutPixelLength - 1) && DisplayedFadeOutPixelLength != 1;
252         Объявляет — const double CurveValue = bNeedsFlickerPrevention ? 1.f : 1.f - CurveFunction;
254         Объявляет — const uint32 XCoordinate = Pixel + FadeRegions[Index].FadeOutStartX;
255         Записывает в FadeRegions[Index].FadeOutCurvePoints[Pixel] значение FVector2D(XCoordinate, CurveValue * AllottedGeometry.Size.Y)
258       Вызывает check(FadeRegions[Index].FadeOutCurvePoints.Num() > 0)
259       Вызывает check(FadeRegions[Index].FadeOutCurvePoints[0].Y == 0.f)
262   Иначе
264     Вызывает FadeRegions[Index].FadeOutCurvePoints.SetNumUninitialized(0)
```

<a id="sym-185230"></a>

## FWaveformTransformationFadeRenderer::OnCursorQuery

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 269 · function

```
FCursorReply FWaveformTransformationFadeRenderer::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 269–290

```
271 Объявляет — const FVector2D LocalCursorPosition = GetLocalCursorPosition(CursorEvent, MyGeometry);
273 Выбор ветви — switch (FadeInteractionTypeAndIndex.Key)
275   Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeInStart
276   Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeInEnd
277   Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeOutStart
278   Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeOutEnd
279     Возвращает FCursorReply::Cursor(EMouseCursor::GrabHandClosed)
280   Ветка default
281     Выходит из ближайшего цикла или switch — break;
284 Если (IsCursorInFadeInteractionRange(LocalCursorPosition, MyGeometry))
286   Возвращает FCursorReply::Cursor(EMouseCursor::GrabHand)
289 Возвращает FCursorReply::Unhandled()
```

<a id="sym-185231"></a>

## FWaveformTransformationFadeRenderer::SetWaveformTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 292 · function

```
void FWaveformTransformationFadeRenderer::SetWaveformTransformation(TObjectPtr<UWaveformTransformationBase> InTransformation)
```

AST · строки 292–300

```
294 Вызывает FWaveformTransformationRendererBase::SetWaveformTransformation(InTransformation)
296 Записывает в StrongFade значение TStrongObjectPtr<UWaveformTransformationFade>(CastChecked<UWaveformTransformationFade>(InTransformation.Get()))
298 Вызывает FadeRegions.Reset()
299 Вызывает FadeRegions.SetNum(StrongFade->GetFadeRegionsNum())
```

<a id="sym-185232"></a>

## FWaveformTransformationFadeRenderer::OnMouseWheel

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 302 · function

```
FReply FWaveformTransformationFadeRenderer::OnMouseWheel(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 302–400

```
304 Вызывает check(StrongFade)
305 Вызывает check(FadeRegions.Num() == StrongFade->GetFadeRegionsNum())
308 Если (FadeInteractionTypeAndIndex.Key != EFadeInteractionType::None)
310   Возвращает FReply::Handled()
313 Объявляет — const FVector2D LocalCursorPosition = GetLocalCursorPosition(MouseEvent, MyGeometry);
315 Цикл — for (int32 Index = 0; Index < FadeRegions.Num(); Index++)
317   Вызывает check(StrongFade->GetFadeRegions()[Index].FadeIn)
318   Вызывает check(StrongFade->GetFadeRegions()[Index].FadeOut)
320   Если (FadeRegions[Index].FadeInEndInteractionXRange.Contains(LocalCursorPosition.X) && FadeRegions[Index].FadeInEndInteractionYRange.Contains(LocalCursorPosition.Y) && StrongFade->GetFadeRegions()[Index].FadeIn.IsA<UTransformationFadeCurveFunction>())
324     Объявляет — const float FadeCurveDelta = MouseEvent.GetWheelDelta() * MouseWheelStep;
325     Объявляет — FText OutPropertyName = FText::FromName(NAME_None);
327     Объявляет — TObjectPtr<UTransformationFadeCurveFunction> FadeIn = CastChecked<UTransformationFadeCurveFunction>(StrongFade->GetFadeRegions()[Index].FadeIn);
329     Записывает в OutPropertyName значение FadeIn->GetFadeCurvePropertyName()
331     Если (!GIsTransacting)
333       Записывает в TransactionResult значение BeginTransaction(TEXT("PropertyEditor"), FText::Format(NSLOCTEXT("PropertyEditor", "SetNumericPropertyTransaction", "Edit {0}"), OutPropertyName), StrongFade.Get())
336       Если (TransactionResult == INDEX_NONE)
338         Вызывает UE_LOGF(LogWaveformTransformation, Warning, "Begin FadeTransformation OnMouseWheel Transaction Failed")
342     Вызывает StrongFade->Modify()
343     Вызывает StrongFade->GetFadeRegions()[Index].FadeIn->Modify()
345     Объявляет — const float FadeCurveValue = FadeIn->GetFadeCurve() + FadeCurveDelta;
346     Вызывает FadeIn->SetFadeCurve(FadeCurveValue)
348     Если (TransactionResult != INDEX_NONE)
350       Вызывает EndTransaction()
351       Записывает в TransactionResult значение INDEX_NONE
354     Вызывает StrongFade->OnTransformationChanged.ExecuteIfBound(true)
356     Возвращает FReply::Handled()
359   Если (FadeRegions[Index].FadeOutStartInteractionXRange.Contains(LocalCursorPosition.X) && FadeRegions[Index].FadeOutStartInteractionYRange.Contains(LocalCursorPosition.Y) && StrongFade->GetFadeRegions()[Index].FadeOut.IsA<UTransformationFadeCurveFunction>())
363     Объявляет — const float FadeCurveDelta = MouseEvent.GetWheelDelta() * MouseWheelStep;
364     Объявляет — FText OutPropertyName = FText::FromName(NAME_None);
366     Объявляет — TObjectPtr<UTransformationFadeCurveFunction> FadeOut = CastChecked<UTransformationFadeCurveFunction>(StrongFade->GetFadeRegions()[Index].FadeOut);
368     Записывает в OutPropertyName значение FadeOut->GetFadeCurvePropertyName()
370     Если (!GIsTransacting)
372       Записывает в TransactionResult значение BeginTransaction(TEXT("PropertyEditor"), FText::Format(NSLOCTEXT("PropertyEditor", "SetNumericPropertyTransaction", "Edit {0}"), OutPropertyName), StrongFade.Get())
375       Если (TransactionResult == INDEX_NONE)
377         Вызывает UE_LOGF(LogWaveformTransformation, Warning, "Begin FadeTransformation OnMouseWheel Transaction Failed")
381     Вызывает StrongFade->Modify()
382     Вызывает StrongFade->GetFadeRegions()[Index].FadeOut->Modify()
384     Объявляет — const float FadeCurveValue = FadeOut->GetFadeCurve() + FadeCurveDelta;
385     Вызывает FadeOut->SetFadeCurve(FadeCurveValue)
387     Если (TransactionResult != INDEX_NONE)
389       Вызывает EndTransaction()
390       Записывает в TransactionResult значение INDEX_NONE
393     Вызывает StrongFade->OnTransformationChanged.ExecuteIfBound(true)
395     Возвращает FReply::Handled()
399 Возвращает FReply::Unhandled()
```

<a id="sym-185233"></a>

## FWaveformTransformationFadeRenderer::GetLocalCursorPosition

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 402 · function

```
FVector2D FWaveformTransformationFadeRenderer::GetLocalCursorPosition(const FPointerEvent & MouseEvent,const FGeometry & EventGeometry) const
```

AST · строки 402–406

```
404 Объявляет — const FVector2D ScreenSpacePosition = MouseEvent.GetScreenSpacePosition();
405 Возвращает EventGeometry.AbsoluteToLocal(ScreenSpacePosition)
```

<a id="sym-185234"></a>

## FWaveformTransformationFadeRenderer::ConvertXRatioToTime

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 408 · function

```
double FWaveformTransformationFadeRenderer::ConvertXRatioToTime(const float InRatio) const
```

AST · строки 408–416

```
410 Вызывает check(TransformationWaveInfo.NumChannels > 0)
411 Вызывает check(TransformationWaveInfo.SampleRate > 0.f)
413 Объявляет — const float NumFrames = TransformationWaveInfo.TotalNumSamples / TransformationWaveInfo.NumChannels;
414 Объявляет — const float FrameSelected = NumFrames * InRatio;
415 Возвращает FrameSelected / TransformationWaveInfo.SampleRate
```

<a id="sym-185235"></a>

## FWaveformTransformationFadeRenderer::Tick

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 418 · function

```
void FWaveformTransformationFadeRenderer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 418–452

```
420 Вызывает check(TransformationWaveInfo.NumChannels > 0)
421 Вызывает check(StrongFade)
423 Объявляет — const float NumFrames = TransformationWaveInfo.TotalNumSamples / TransformationWaveInfo.NumChannels;
425 Вызывает check(NumFrames > 0)
426 Записывает в PixelsPerFrame значение FMath::Max(AllottedGeometry.GetLocalSize().X / NumFrames, 0.0)
428 Объявляет — const int32 NumFadeRegions = StrongFade->GetFadeRegionsNum();
429 Если (NumFadeRegions != FadeRegions.Num())
431   Вызывает FadeRegions.SetNum(NumFadeRegions)
434 Вызывает check(NumFadeRegions == FadeRegions.Num())
436 Цикл — for (int32 Index = 0; Index < NumFadeRegions; Index++)
438   Вызывает check(StrongFade->GetFadeRegions()[Index].FadeIn)
439   Вызывает check(StrongFade->GetFadeRegions()[Index].FadeOut)
441   Записывает в FadeRegions[Index].FadeInStartX значение static_cast<uint32>(FMath::Clamp(StrongFade->GetFadeRegions()[Index].FadeIn->FrameOffset * PixelsPerFrame, 0, UINT32_MAX))
442   Записывает в FadeRegions[Index].FadeOutEndX значение static_cast<uint32>(FMath::Clamp((NumFrames * PixelsPerFrame) - (StrongFade->GetFadeRegions()[Index].FadeOut->FrameOffset * PixelsPerFrame), 0, UINT32_MAX))
443   Записывает в FadeRegions[Index].FadeInEndX значение static_cast<uint32>(FMath::Clamp(StrongFade->GetFadeRegions()[Index].FadeIn->Duration * TransformationWaveInfo.SampleRate * PixelsPerFrame + FadeRegions[Index].FadeInStartX, 0, UINT32_MAX))
444   Записывает в FadeRegions[Index].FadeOutStartX значение static_cast<uint32>(FMath::Clamp(FadeRegions[Index].FadeOutEndX - (StrongFade->GetFadeRegions()[Index].FadeOut->Duration * TransformationWaveInfo.SampleRate * PixelsPerFrame), 0, UINT32_MAX))
447 Объявляет — FVector2D MouseAbsolutePosition = UWidgetLayoutLibrary::GetMousePositionOnPlatform();
448 Записывает в MousePosition значение AllottedGeometry.AbsoluteToLocal(MouseAbsolutePosition)
450 Вызывает GenerateFadeCurves(AllottedGeometry)
451 Вызывает UpdateInteractionRange(AllottedGeometry)
```

<a id="sym-185236"></a>

## FWaveformTransformationFadeRenderer::UpdateInteractionRange

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 454 · function

```
void FWaveformTransformationFadeRenderer::UpdateInteractionRange(const FGeometry & AllottedGeometry)
```

AST · строки 454–476

```
456 Перебор — for (FFadeRegion& FadeRegion : FadeRegions)
458   Вызывает FadeRegion.FadeInStartInteractionXRange.SetLowerBoundValue(FadeRegion.FadeInStartX - InteractionHandleSize)
459   Вызывает FadeRegion.FadeInStartInteractionXRange.SetUpperBoundValue(FadeRegion.FadeInStartX + InteractionHandleSize)
460   Вызывает FadeRegion.FadeInEndInteractionXRange.SetLowerBoundValue(FadeRegion.FadeInEndX - InteractionHandleSize)
461   Вызывает FadeRegion.FadeInEndInteractionXRange.SetUpperBoundValue(FadeRegion.FadeInEndX + InteractionHandleSize)
462   Вызывает FadeRegion.FadeInStartInteractionYRange.SetLowerBoundValue(AllottedGeometry.GetLocalSize().Y - InteractionHandleSize)
463   Вызывает FadeRegion.FadeInStartInteractionYRange.SetUpperBoundValue(AllottedGeometry.GetLocalSize().Y)
464   Вызывает FadeRegion.FadeInEndInteractionYRange.SetLowerBoundValue(0)
465   Вызывает FadeRegion.FadeInEndInteractionYRange.SetUpperBoundValue(InteractionHandleSize)
467   Вызывает FadeRegion.FadeOutStartInteractionXRange.SetLowerBoundValue(FadeRegion.FadeOutStartX - InteractionHandleSize)
468   Вызывает FadeRegion.FadeOutStartInteractionXRange.SetUpperBoundValue(FadeRegion.FadeOutStartX + InteractionHandleSize)
469   Вызывает FadeRegion.FadeOutEndInteractionXRange.SetLowerBoundValue(FadeRegion.FadeOutEndX - InteractionHandleSize)
470   Вызывает FadeRegion.FadeOutEndInteractionXRange.SetUpperBoundValue(FadeRegion.FadeOutEndX + InteractionHandleSize)
471   Вызывает FadeRegion.FadeOutStartInteractionYRange.SetLowerBoundValue(0)
472   Вызывает FadeRegion.FadeOutStartInteractionYRange.SetUpperBoundValue(InteractionHandleSize)
473   Вызывает FadeRegion.FadeOutEndInteractionYRange.SetLowerBoundValue(AllottedGeometry.GetLocalSize().Y - InteractionHandleSize)
474   Вызывает FadeRegion.FadeOutEndInteractionYRange.SetUpperBoundValue(AllottedGeometry.GetLocalSize().Y)
```

<a id="sym-185237"></a>

## FWaveformTransformationFadeRenderer::IsCursorInFadeInteractionRange

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 478 · function

```
bool FWaveformTransformationFadeRenderer::IsCursorInFadeInteractionRange(const FVector2D & InLocalCursorPosition,const FGeometry & WidgetGeometry) const
```

AST · строки 478–492

```
480 Перебор — for (const FFadeRegion& FadeRegion : FadeRegions)
482   Если ((FadeRegion.FadeInStartInteractionXRange.Contains(InLocalCursorPosition.X) && FadeRegion.FadeInStartInteractionYRange.Contains(InLocalCursorPosition.Y)) || (FadeRegion.FadeInEndInteractionXRange.Contains(InLocalCursorPosition.X) && FadeRegion.FadeInEndInteractionYRange.Contains(InLocalCursorPosition.Y)) || (FadeRegion.FadeOutStartInteractionXRange.Contains(InLocalCursorPosition.X) && FadeRegion.FadeOutStartInteractionYRange.Contains(InLocalCursorPosition.Y)) || (FadeRegion.FadeOutEndInteractionXRange.Contains(InLocalCursorPosition.X) && FadeRegion.FadeOutEndInteractionYRange.Contains(InLocalCursorPosition.Y)))
487     Возвращает true
491 Возвращает false
```

<a id="sym-185238"></a>

## FWaveformTransformationFadeRenderer::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 494 · function

```
FReply FWaveformTransformationFadeRenderer::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 494–539

```
496 Вызывает check(StrongFade)
497 Объявляет — const FVector2D LocalCursorPosition = GetLocalCursorPosition(MouseEvent, MyGeometry);
499 Объявляет — const FKey MouseButton = MouseEvent.GetEffectingButton();
501 Записывает в FadeInteractionTypeAndIndex значение GetInteractionTypeAndIndexFromCursorPosition(LocalCursorPosition, MouseButton, MyGeometry)
503 Если (FadeInteractionTypeAndIndex.Key != EFadeInteractionType::None)
505   Если (!GIsTransacting)
507     Записывает в TransactionResult значение BeginTransaction(TEXT("PropertyEditor"), FText::Format(NSLOCTEXT("PropertyEditor", "SetNumericPropertyTransaction", "Edit {0}"), GetPropertyEditedByCurrentInteraction()), StrongFade.Get())
510     Если (TransactionResult == INDEX_NONE)
512       Вызывает UE_LOGF(LogWaveformTransformation, Warning, "Begin FadeTransformation OnMouseButtonDown Transaction Failed")
516   Если (StrongFade->GetFadeRegions().IsValidIndex(FadeInteractionTypeAndIndex.Value))
518     Вызывает check(StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeIn)
519     Вызывает check(StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeOut)
521     Если ((FadeInteractionTypeAndIndex.Key == EFadeInteractionType::ScrubbingFadeInEnd || FadeInteractionTypeAndIndex.Key == EFadeInteractionType::ScrubbingFadeInStart))
524       Вызывает StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeIn->Modify()
526     Иначе
526       Если ((FadeInteractionTypeAndIndex.Key == EFadeInteractionType::ScrubbingFadeOutEnd || FadeInteractionTypeAndIndex.Key == EFadeInteractionType::ScrubbingFadeOutStart))
529         Вызывает StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeOut->Modify()
533   Вызывает StrongFade->Modify()
535   Возвращает FReply::Handled().CaptureMouse(OwnerWidget.AsShared()).PreventThrottling()
538 Возвращает FReply::Unhandled()
```

<a id="sym-185239"></a>

## FWaveformTransformationFadeRenderer::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 542 · function

```
FReply FWaveformTransformationFadeRenderer::OnMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 542–553

```
544 Вызывает check(StrongFade)
545 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && FadeInteractionTypeAndIndex.Key != EFadeInteractionType::None)
547   Вызывает SetPropertyValueDependingOnInteractionType(MouseEvent, MyGeometry, EPropertyChangeType::Interactive)
549   Возвращает FReply::Handled().CaptureMouse(OwnerWidget.AsShared())
552 Возвращает FReply::Unhandled()
```

<a id="sym-185240"></a>

## FWaveformTransformationFadeRenderer::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 555 · function

```
FReply FWaveformTransformationFadeRenderer::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 555–575

```
557 Вызывает check(StrongFade)
558 Если (FadeInteractionTypeAndIndex.Key != EFadeInteractionType::None)
560   Вызывает SetPropertyValueDependingOnInteractionType(MouseEvent, MyGeometry)
562   Если (TransactionResult != INDEX_NONE)
564     Вызывает EndTransaction()
565     Записывает в TransactionResult значение INDEX_NONE
568   Записывает в FadeInteractionTypeAndIndex.Key значение EFadeInteractionType::None
569   Записывает в FadeInteractionTypeAndIndex.Value значение 0
571   Возвращает FReply::Handled().ReleaseMouseCapture()
574 Возвращает FReply::Unhandled()
```

<a id="sym-185241"></a>

## FWaveformTransformationFadeRenderer::SetPropertyValueDependingOnInteractionType

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 577 · function

```
void FWaveformTransformationFadeRenderer::SetPropertyValueDependingOnInteractionType(const FPointerEvent & MouseEvent,const FGeometry & WidgetGeometry,const EPropertyChangeType::Type ChangeType)
```

AST · строки 577–647

```
579 Вызывает check(StrongFade)
580 Вызывает check(PixelsPerFrame > 0.0)
581 Вызывает check(StrongFade->GetSampleRate() > 0)
582 Вызывает check(WidgetGeometry.GetLocalSize().X > 0.f)
583 Объявляет — const FVector2D LocalCursorPosition = GetLocalCursorPosition(MouseEvent, WidgetGeometry);
584 Объявляет — const float LocalCursorXRatio = FMath::Clamp(LocalCursorPosition.X / WidgetGeometry.GetLocalSize().X, 0.f, 1.f);
585 Объявляет — const double SelectedTime = ConvertXRatioToTime(LocalCursorXRatio);
586 Объявляет — const float NumFrames = TransformationWaveInfo.TotalNumSamples / TransformationWaveInfo.NumChannels;
587 Объявляет — const float MaxDuration = NumFrames / StrongFade->GetSampleRate();
589 Если (StrongFade->GetFadeRegions().IsValidIndex(FadeInteractionTypeAndIndex.Value))
591   Вызывает check(StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeIn)
592   Вызывает check(StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeOut)
594   Объявляет — FProperty* Property = nullptr;
596   Выбор ветви — switch (FadeInteractionTypeAndIndex.Key)
598     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::None
599       Выходит из ближайшего цикла или switch — break;
600     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeInStart
602       Записывает в StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeIn->FrameOffset значение FMath::FloorToInt64(LocalCursorPosition.X / PixelsPerFrame)
603       Записывает в Property значение UWaveformTransformationFade::StaticClass()->FindPropertyByName(UWaveformTransformationFade::GetFadeRegionsPropertyName())
605       Выходит из ближайшего цикла или switch — break;
607     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeInEnd
609       Объявляет — float StartFadeDurationValue = 0;
610       Записывает в StartFadeDurationValue значение FMath::Clamp(SelectedTime - (FadeRegions[FadeInteractionTypeAndIndex.Value].FadeInStartX / PixelsPerFrame) / StrongFade->GetSampleRate(), 0.f, MaxDuration)
611       Записывает в StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeIn->Duration значение StartFadeDurationValue
612       Записывает в Property значение UWaveformTransformationFade::StaticClass()->FindPropertyByName(UWaveformTransformationFade::GetFadeRegionsPropertyName())
614       Выходит из ближайшего цикла или switch — break;
616     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeOutStart
618       Объявляет — float EndFadeDurationValue = 0;
619       Объявляет — const float diff = ((FadeRegions[FadeInteractionTypeAndIndex.Value].FadeOutEndX / PixelsPerFrame) / StrongFade->GetSampleRate()) - SelectedTime;
620       Записывает в EndFadeDurationValue значение FMath::Clamp(diff, 0.f, MaxDuration)
621       Записывает в StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeOut->Duration значение EndFadeDurationValue
622       Записывает в Property значение UWaveformTransformationFade::StaticClass()->FindPropertyByName(UWaveformTransformationFade::GetFadeRegionsPropertyName())
624       Выходит из ближайшего цикла или switch — break;
626     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeOutEnd
628       Записывает в StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeOut->FrameOffset значение FMath::FloorToInt64(NumFrames - LocalCursorPosition.X / PixelsPerFrame)
629       Записывает в Property значение UWaveformTransformationFade::StaticClass()->FindPropertyByName(UWaveformTransformationFade::GetFadeRegionsPropertyName())
631       Выходит из ближайшего цикла или switch — break;
633     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::RightClickFadeIn
634     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::RightClickFadeOut
635       Вызывает ShowSelectFadeModeMenuAtCursor(WidgetGeometry, MouseEvent)
636       Выходит из ближайшего цикла или switch — break;
637     Ветка default
638       Выходит из ближайшего цикла или switch — break;
641   Если (Property)
643     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, ChangeType);
644     Вызывает StrongFade->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-185242"></a>

## FWaveformTransformationFadeRenderer::ShowSelectFadeModeMenuAtCursor

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 649 · function

```
void FWaveformTransformationFadeRenderer::ShowSelectFadeModeMenuAtCursor(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 649–855

```
651 Если (!FSlateApplication::IsInitialized())
653   Вызывает UE_LOGF(LogWaveformTransformation, Warning, "FSlateApplication not initialized in WaveformTransformationTrimFadeRenderer.")
655   Завершает вызов без значения
658 Объявляет — const FVector2D LocalWindowMaxPosition = MyGeometry.GetAbsolutePosition() + MyGeometry.GetAbsoluteSize();
659 Объявляет — const FVector2D LocalCursorPosition = MouseEvent.GetScreenSpacePosition();
661 Если (TSharedPtr<SWindow> LockedFadeModeMenuWindow = FadeModeMenuWindow.Pin())
663   Вызывает FSlateApplication::Get().RequestDestroyWindow(LockedFadeModeMenuWindow.ToSharedRef())
664   Вызывает FSlateApplication::Get().OnFocusChanging().Remove(PopupHandle)
665   Вызывает FSlateApplication::Get().OnApplicationActivationStateChanged().Remove(ApplicationActivationStateHandle)
668 Объявляет — TSharedRef<SVerticalBox> MenuContent = SNew(SVerticalBox);
670 Объявляет — TSharedRef<SWindow> MenuWindow = SNew(SWindow) .AutoCenter(EAutoCenter::None) .ScreenPosition(LocalCursorPosition) .SizingRule(ESizingRule::Autosized) .SupportsTransparency(EWindowTransparency::None) .IsPopupWindow(true) .CreateTitleBar(false) [ MenuContent ];
681 Записывает в FadeModeMenuWindow значение MenuWindow
682 Объявляет — TWeakObjectPtr<UWaveformTransformationFade> InWeakFade = StrongFade.Get();
684 Объявляет — TSharedPtr<FDelegateHandle> ApplicationActivationStateHandlePtr = MakeShared<FDelegateHandle>();
685 Записывает в *ApplicationActivationStateHandlePtr значение FSlateApplication::Get().OnApplicationActivationStateChanged().AddLambda([InFadeModeMenuWindow = FadeModeMenuWindow, ApplicationActivationStateHandlePtr](bool isActive) { if (!isActive) { if (TSharedPtr<SWindow> LockedFadeModeMenuWindow = InFadeModeMenuWindow.Pin()) { FSlateApplication::Get().RequestDestroyWindow(LockedFadeModeMenuWindow.ToSharedRef()); FSlateApplication::Get().OnApplicationActivationStateChanged().Remove(*ApplicationActivationStateHandlePtr); } } })
697 Если (ApplicationActivationStateHandle.IsValid())
699   Вызывает FSlateApplication::Get().OnApplicationActivationStateChanged().Remove(ApplicationActivationStateHandle)
702 Записывает в ApplicationActivationStateHandle значение *ApplicationActivationStateHandlePtr
705 Объявляет — TSharedPtr<FDelegateHandle> PopupHandlePtr = MakeShared<FDelegateHandle>();
706 Записывает в *PopupHandlePtr значение FSlateApplication::Get().OnFocusChanging().AddLambda([InFadeModeMenuWindow = FadeModeMenuWindow, PopupHandlePtr, InApplicationActivationStateHandle = ApplicationActivationStateHandle](const FFocusEvent& FocusEvent, const FWeakWidgetPath& WeakWidgetPath , const TSharedPtr<SWidget>& OldWidget, const FWidgetPath& WidgetPath, const TSharedPtr<SWidget>& NewWidget) { if (InFadeModeMenuWindow != nullptr && InFadeModeMenuWindow.IsValid()) { if (TSharedPtr<SWindow> LockedFadeModeMenuWindow = InFadeModeMenuWindow.Pin()) { if (OldWidget && !OldWidget->IsHovered() && LockedFadeModeMenuWindow == OldWidget) { FSlateApplication::Get().RequestDestroyWindow(LockedFadeModeMenuWindow.ToSharedRef()); FSlateApplication::Get().OnFocusChanging().Remove(*PopupHandlePtr); if (InApplicationActivationStateHandle.IsValid()) { FSlateApplication::Get().OnApplicationActivationStateChanged().Remove(InApplicationActivationStateHandle); } } } } })
728 Если (PopupHandle.IsValid())
730   Вызывает FSlateApplication::Get().OnFocusChanging().Remove(PopupHandle)
733 Записывает в PopupHandle значение *PopupHandlePtr
735 Перебор — for (const TPair<EWaveEditorTransformationFadeMode, TSubclassOf<UTransformationFadeFunction>>& FadeOptionPair : UWaveformTransformationFade::FadeModeToFadeFunctionMap)
737   Операция — MenuContent->AddSlot() .Padding(5) .AutoHeight() [ SNew(SButton) .OnClicked_Lambda([InPopupHandle = PopupHandle, InApplicationActivationStateHandle = ApplicationActivationStateHandle, InOnFadeModeChanged = OnFadeModeChanged, InWeakFadeModeMenuWindow = FadeModeMenuWindow, InWeakFade, InteractionTypeAndIndex = FadeInteractionTypeAndIndex, FadeOptionPair, PropertyName = GetPropertyEditedByCurrentInteraction()]() -> FReply { if (TStrongObjectPtr<UWaveformTransformationFade> PinnedFade = InWeakFade.Pin()) { const int32 Index = InteractionTypeAndIndex.Value; if (Index < PinnedFade->GetFadeRegionsNum()) { if (GEditor && GEditor->Trans) { GEditor->BeginTransaction(TEXT("PropertyEditor"), FText::Format(NSLOCTEXT("PropertyEditor", "SetCurveProperty", "Set Curve"), PropertyName), PinnedFade.Get()); } PinnedFade->Modify(); if (InteractionTypeAndIndex.Key == FWaveformTransformationFadeRenderer::EFadeInteractionType::RightClickFadeIn) { if (PinnedFade->GetFadeRegions()[Index].FadeIn) { const float Duration = PinnedFade->GetFadeRegions()[Index].FadeIn->Duration; const int64 Offset = PinnedFade->GetFadeRegions()[Index].FadeIn->FrameOffset; PinnedFade->GetMutableFadeRegions()[Index].FadeIn = NewObject<UTransformationFadeFunction>(PinnedFade.Get(), FadeOptionPair.Value.Get(), NAME_None, RF_Transactional); PinnedFade->GetFadeRegions()[Index].FadeIn->Duration = Duration; PinnedFade->GetFadeRegions()[Index].FadeIn->FrameOffset = Offset; } } else if (InteractionTypeAndIndex.Key == FWaveformTransformationFadeRenderer::EFadeInteractionType::RightClickFadeOut) { if (PinnedFade->GetFadeRegions()[Index].FadeOut) { const float Duration = PinnedFade->GetFadeRegions()[Index].FadeOut->Duration; const int64 Offset = PinnedFade->GetFadeRegions()[Index].FadeOut->FrameOffset; PinnedFade->GetMutableFadeRegions()[Index].FadeOut = NewObject<UTransformationFadeFunction>(PinnedFade.Get(), FadeOptionPair.Value.Get(), NAME_None, RF_Transactional); PinnedFade->GetFadeRegions()[Index].FadeOut->Duration = Duration; PinnedFade->GetFadeRegions()[Index].FadeOut->FrameOffset = Offset; } } if (GEditor && GEditor->Trans) { GEditor->EndTransaction(); } PinnedFade->PostEditChange(); InOnFadeModeChanged.ExecuteIfBound(); } } TSharedPtr<SWindow> LockedFadeModeMenuWindow = InWeakFadeModeMenuWindow.Pin(); if (LockedFadeModeMenuWindow) { FSlateApplication::Get().RequestDestroyWindow(LockedFadeModeMenuWindow.ToSharedRef()); if (InPopupHandle.IsValid()) { FSlateApplication::Get().OnFocusChanging().Remove(InPopupHandle); } if (InApplicationActivationStateHandle.IsValid()) { FSlateApplication::Get().OnApplicationActivationStateChanged().Remove(InApplicationActivationStateHandle); } } return FReply::Handled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SImage) .Image(GetFadeModeIcon(FadeOptionPair.Key).GetIcon()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(5) [ SNew(STextBlock) .Text(FText::FromString(StaticEnum<EWaveEditorTransformationFadeMode>()->GetNameStringByValue(static_cast<int64>(FadeOptionPair.Key)))) ] ] ]
834 Вызывает FSlateApplication::Get().AddWindow(MenuWindow)
838 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([InFadeModeMenuWindow = FadeModeMenuWindow, LocalCursorPosition, LocalWindowMaxPosition](float DeltaTime) { if (TSharedPtr<SWindow> LockedFadeModeMenuWindow = InFadeModeMenuWindow.Pin()) { const FVector2D WindowSize = LockedFadeModeMenuWindow->GetSizeInScreen(); if (WindowSize.X > 0.0 && LocalCursorPosition.X + WindowSize.X > LocalWindowMaxPosition.X) { check(WindowSize.Y > 0.0); const double XPosition = FMath::Max(0.0, LocalCursorPosition.X - WindowSize.X); LockedFadeModeMenuWindow->MoveWindowTo(FVector2D(XPosition, LocalCursorPosition.Y)); } } return false; // return false to only execute once }))
```

<a id="sym-185243"></a>

## FWaveformTransformationFadeRenderer::ShowSelectFadeModeMenuAtCursor::__anon9894b7600102

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 686 · function

```
FWaveformTransformationFadeRenderer::ShowSelectFadeModeMenuAtCursor::__anon9894b7600102(bool isActive)
```

Лямбда AST · строки 686–695

```
685 Захват лямбды — [InFadeModeMenuWindow = FadeModeMenuWindow, ApplicationActivationStateHandlePtr]
687 Если (!isActive)
689   Если (TSharedPtr<SWindow> LockedFadeModeMenuWindow = InFadeModeMenuWindow.Pin())
691     Вызывает FSlateApplication::Get().RequestDestroyWindow(LockedFadeModeMenuWindow.ToSharedRef())
692     Вызывает FSlateApplication::Get().OnApplicationActivationStateChanged().Remove(*ApplicationActivationStateHandlePtr)
```

<a id="sym-185244"></a>

## FWaveformTransformationFadeRenderer::ShowSelectFadeModeMenuAtCursor::__anon9894b7600202

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 709 · function

```
FWaveformTransformationFadeRenderer::ShowSelectFadeModeMenuAtCursor::__anon9894b7600202(const FFocusEvent& FocusEvent, const FWeakWidgetPath& WeakWidgetPath , const TSharedPtr<SWidget>& OldWidget, const FWidgetPath& WidgetPath, const TSharedPtr<SWidget>& NewWidget)
```

Лямбда AST · строки 709–726

```
706 Захват лямбды — [InFadeModeMenuWindow = FadeModeMenuWindow, PopupHandlePtr, InApplicationActivationStateHandle = ApplicationActivationStateHandle]
710 Если (InFadeModeMenuWindow != nullptr && InFadeModeMenuWindow.IsValid())
712   Если (TSharedPtr<SWindow> LockedFadeModeMenuWindow = InFadeModeMenuWindow.Pin())
714     Если (OldWidget && !OldWidget->IsHovered() && LockedFadeModeMenuWindow == OldWidget)
716       Вызывает FSlateApplication::Get().RequestDestroyWindow(LockedFadeModeMenuWindow.ToSharedRef())
717       Вызывает FSlateApplication::Get().OnFocusChanging().Remove(*PopupHandlePtr)
719       Если (InApplicationActivationStateHandle.IsValid())
721         Вызывает FSlateApplication::Get().OnApplicationActivationStateChanged().Remove(InApplicationActivationStateHandle)
```

<a id="sym-185245"></a>

## FWaveformTransformationFadeRenderer::ShowSelectFadeModeMenuAtCursor::__anon9894b7600302

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 745 · function

```
FReply FWaveformTransformationFadeRenderer::ShowSelectFadeModeMenuAtCursor::__anon9894b7600302()
```

Лямбда AST · строки 745–811

```
742 Захват лямбды — [InPopupHandle = PopupHandle, InApplicationActivationStateHandle = ApplicationActivationStateHandle, InOnFadeModeChanged = OnFadeModeChanged, InWeakFadeModeMenuWindow = FadeModeMenuWindow, InWeakFade, InteractionTypeAndIndex = FadeInteractionTypeAndIndex, FadeOptionPair, PropertyName = GetPropertyEditedByCurrentInteraction()]
746 Если (TStrongObjectPtr<UWaveformTransformationFade> PinnedFade = InWeakFade.Pin())
748   Объявляет — const int32 Index = InteractionTypeAndIndex.Value;
750   Если (Index < PinnedFade->GetFadeRegionsNum())
752     Если (GEditor && GEditor->Trans)
754       Вызывает GEditor->BeginTransaction(TEXT("PropertyEditor"), FText::Format(NSLOCTEXT("PropertyEditor", "SetCurveProperty", "Set Curve"), PropertyName), PinnedFade.Get())
757     Вызывает PinnedFade->Modify()
759     Если (InteractionTypeAndIndex.Key == FWaveformTransformationFadeRenderer::EFadeInteractionType::RightClickFadeIn)
761       Если (PinnedFade->GetFadeRegions()[Index].FadeIn)
763         Объявляет — const float Duration = PinnedFade->GetFadeRegions()[Index].FadeIn->Duration;
764         Объявляет — const int64 Offset = PinnedFade->GetFadeRegions()[Index].FadeIn->FrameOffset;
766         Записывает в PinnedFade->GetMutableFadeRegions()[Index].FadeIn значение NewObject<UTransformationFadeFunction>(PinnedFade.Get(), FadeOptionPair.Value.Get(), NAME_None, RF_Transactional)
767         Записывает в PinnedFade->GetFadeRegions()[Index].FadeIn->Duration значение Duration
768         Записывает в PinnedFade->GetFadeRegions()[Index].FadeIn->FrameOffset значение Offset
771     Иначе
771       Если (InteractionTypeAndIndex.Key == FWaveformTransformationFadeRenderer::EFadeInteractionType::RightClickFadeOut)
773         Если (PinnedFade->GetFadeRegions()[Index].FadeOut)
775           Объявляет — const float Duration = PinnedFade->GetFadeRegions()[Index].FadeOut->Duration;
776           Объявляет — const int64 Offset = PinnedFade->GetFadeRegions()[Index].FadeOut->FrameOffset;
778           Записывает в PinnedFade->GetMutableFadeRegions()[Index].FadeOut значение NewObject<UTransformationFadeFunction>(PinnedFade.Get(), FadeOptionPair.Value.Get(), NAME_None, RF_Transactional)
779           Записывает в PinnedFade->GetFadeRegions()[Index].FadeOut->Duration значение Duration
780           Записывает в PinnedFade->GetFadeRegions()[Index].FadeOut->FrameOffset значение Offset
784     Если (GEditor && GEditor->Trans)
786       Вызывает GEditor->EndTransaction()
789     Вызывает PinnedFade->PostEditChange()
790     Вызывает InOnFadeModeChanged.ExecuteIfBound()
794 Объявляет — TSharedPtr<SWindow> LockedFadeModeMenuWindow = InWeakFadeModeMenuWindow.Pin();
795 Если (LockedFadeModeMenuWindow)
797   Вызывает FSlateApplication::Get().RequestDestroyWindow(LockedFadeModeMenuWindow.ToSharedRef())
799   Если (InPopupHandle.IsValid())
801     Вызывает FSlateApplication::Get().OnFocusChanging().Remove(InPopupHandle)
804   Если (InApplicationActivationStateHandle.IsValid())
806     Вызывает FSlateApplication::Get().OnApplicationActivationStateChanged().Remove(InApplicationActivationStateHandle)
810 Возвращает FReply::Handled()
```

<a id="sym-185246"></a>

## FWaveformTransformationFadeRenderer::ShowSelectFadeModeMenuAtCursor::__anon9894b7600402

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 839 · function

```
FWaveformTransformationFadeRenderer::ShowSelectFadeModeMenuAtCursor::__anon9894b7600402(float DeltaTime)
```

Лямбда AST · строки 839–854

```
838 Захват лямбды — [InFadeModeMenuWindow = FadeModeMenuWindow, LocalCursorPosition, LocalWindowMaxPosition]
840 Если (TSharedPtr<SWindow> LockedFadeModeMenuWindow = InFadeModeMenuWindow.Pin())
842   Объявляет — const FVector2D WindowSize = LockedFadeModeMenuWindow->GetSizeInScreen();
844   Если (WindowSize.X > 0.0 && LocalCursorPosition.X + WindowSize.X > LocalWindowMaxPosition.X)
846     Вызывает check(WindowSize.Y > 0.0)
848     Объявляет — const double XPosition = FMath::Max(0.0, LocalCursorPosition.X - WindowSize.X);
849     Вызывает LockedFadeModeMenuWindow->MoveWindowTo(FVector2D(XPosition, LocalCursorPosition.Y))
853 Возвращает false
```

<a id="sym-185247"></a>

## FWaveformTransformationFadeRenderer::GetFadeModeIcon

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 857 · function

```
const FSlateIcon FWaveformTransformationFadeRenderer::GetFadeModeIcon(const EWaveEditorTransformationFadeMode & FadeMode) const
```

AST · строки 857–893

```
859 Если (FadeInteractionTypeAndIndex.Key == FWaveformTransformationFadeRenderer::EFadeInteractionType::RightClickFadeIn)
861   Выбор ветви — switch (FadeMode)
863     Ветка EWaveEditorTransformationFadeMode::Linear
864       Возвращает FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeInLinear")
865     Ветка EWaveEditorTransformationFadeMode::Exponential
866       Возвращает FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeInExponential")
867     Ветка EWaveEditorTransformationFadeMode::Logarithmic
868       Возвращает FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeInLogarithmic")
869     Ветка EWaveEditorTransformationFadeMode::Sigmoid
870       Возвращает FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeInSigmoid")
871     Ветка default
872       Возвращает FSlateIcon()
875 Иначе
875   Если (FadeInteractionTypeAndIndex.Key == FWaveformTransformationFadeRenderer::EFadeInteractionType::RightClickFadeOut)
877     Выбор ветви — switch (FadeMode)
879       Ветка EWaveEditorTransformationFadeMode::Linear
880         Возвращает FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeOutLinear")
881       Ветка EWaveEditorTransformationFadeMode::Exponential
882         Возвращает FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeOutExponential")
883       Ветка EWaveEditorTransformationFadeMode::Logarithmic
884         Возвращает FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeOutLogarithmic")
885       Ветка EWaveEditorTransformationFadeMode::Sigmoid
886         Возвращает FSlateIcon(FAudioWidgetsStyle::StyleName, "AudioWidgetsStyle.FadeOutSigmoid")
887       Ветка default
888         Возвращает FSlateIcon()
892 Возвращает FSlateIcon()
```

<a id="sym-185248"></a>

## FWaveformTransformationFadeRenderer::GetInteractionTypeAndIndexFromCursorPosition

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 895 · function

```
TPair<FWaveformTransformationFadeRenderer::EFadeInteractionType,int32> FWaveformTransformationFadeRenderer::GetInteractionTypeAndIndexFromCursorPosition(const FVector2D & InLocalCursorPosition,const FKey MouseButton,const FGeometry & WidgetGeometry) const
```

AST · строки 895–936

```
897 Цикл — for (int32 Index = 0; Index < FadeRegions.Num(); Index++)
899   Если (MouseButton == EKeys::LeftMouseButton)
901     Если (FadeRegions[Index].FadeInStartInteractionXRange.Contains(InLocalCursorPosition.X) && FadeRegions[Index].FadeInStartInteractionYRange.Contains(InLocalCursorPosition.Y))
903       Возвращает TPair<EFadeInteractionType, int32>(EFadeInteractionType::ScrubbingFadeInStart, Index)
906     Если (FadeRegions[Index].FadeInEndInteractionXRange.Contains(InLocalCursorPosition.X) && FadeRegions[Index].FadeInEndInteractionYRange.Contains(InLocalCursorPosition.Y))
908       Возвращает TPair<EFadeInteractionType, int32>(EFadeInteractionType::ScrubbingFadeInEnd, Index)
911     Если (FadeRegions[Index].FadeOutStartInteractionXRange.Contains(InLocalCursorPosition.X) && FadeRegions[Index].FadeOutStartInteractionYRange.Contains(InLocalCursorPosition.Y))
913       Возвращает TPair<EFadeInteractionType, int32>(EFadeInteractionType::ScrubbingFadeOutStart, Index)
916     Если (FadeRegions[Index].FadeOutEndInteractionXRange.Contains(InLocalCursorPosition.X) && FadeRegions[Index].FadeOutEndInteractionYRange.Contains(InLocalCursorPosition.Y))
918       Возвращает TPair<EFadeInteractionType, int32>(EFadeInteractionType::ScrubbingFadeOutEnd, Index)
921   Иначе
921     Если (MouseButton == EKeys::RightMouseButton)
923       Если (FadeRegions[Index].FadeInEndInteractionXRange.Contains(InLocalCursorPosition.X) && FadeRegions[Index].FadeInEndInteractionYRange.Contains(InLocalCursorPosition.Y))
925         Возвращает TPair<EFadeInteractionType, int32>(EFadeInteractionType::RightClickFadeIn, Index)
928       Если (FadeRegions[Index].FadeOutStartInteractionXRange.Contains(InLocalCursorPosition.X) && FadeRegions[Index].FadeOutStartInteractionYRange.Contains(InLocalCursorPosition.Y))
930         Возвращает TPair<EFadeInteractionType, int32>(EFadeInteractionType::RightClickFadeOut, Index)
935 Возвращает TPair<EFadeInteractionType, int32>(EFadeInteractionType::None, 0)
```

<a id="sym-185249"></a>

## FWaveformTransformationFadeRenderer::GetPropertyEditedByCurrentInteraction

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.cpp, строка 938 · function

```
FText FWaveformTransformationFadeRenderer::GetPropertyEditedByCurrentInteraction() const
```

AST · строки 938–982

```
941 Объявляет — FText OutPropertyName = FText::FromName(NAME_None);
943 Если (StrongFade->GetFadeRegions().IsValidIndex(FadeInteractionTypeAndIndex.Value))
945   Вызывает check(StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeIn)
946   Вызывает check(StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeOut)
948   Выбор ветви — switch (FadeInteractionTypeAndIndex.Key)
950     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::None
951       Выходит из ближайшего цикла или switch — break;
952     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeInStart
953       Записывает в OutPropertyName значение FText::Format(FText::FromString("{0}::{1}"), FText::FromName(GET_MEMBER_NAME_CHECKED(FTransformationFadeFunctionData, FadeIn)), FText::FromName(GET_MEMBER_NAME_CHECKED(UTransformationFadeFunction, FrameOffset)))
957       Выходит из ближайшего цикла или switch — break;
958     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeInEnd
959       Записывает в OutPropertyName значение FText::Format(FText::FromString("{0}::{1}"), FText::FromName(GET_MEMBER_NAME_CHECKED(FTransformationFadeFunctionData, FadeIn)), FText::FromName(GET_MEMBER_NAME_CHECKED(UTransformationFadeFunction, Duration)))
963       Выходит из ближайшего цикла или switch — break;
964     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeOutStart
965       Записывает в OutPropertyName значение FText::Format(FText::FromString("{0}::{1}"), FText::FromName(GET_MEMBER_NAME_CHECKED(FTransformationFadeFunctionData, FadeOut)), FText::FromName(GET_MEMBER_NAME_CHECKED(UTransformationFadeFunction, Duration)))
969       Выходит из ближайшего цикла или switch — break;
970     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeOutEnd
971       Записывает в OutPropertyName значение FText::Format(FText::FromString("{0}::{1}"), FText::FromName(GET_MEMBER_NAME_CHECKED(FTransformationFadeFunctionData, FadeOut)), FText::FromName(GET_MEMBER_NAME_CHECKED(UTransformationFadeFunction, FrameOffset)))
975       Выходит из ближайшего цикла или switch — break;
976     Ветка default
977       Выходит из ближайшего цикла или switch — break;
981 Возвращает MoveTemp(OutPropertyName)
```

<a id="sym-185250"></a>

## FWaveformTransformationFadeRenderer::FWaveformTransformationFadeRenderer

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 34 · function

```
FWaveformTransformationFadeRenderer::FWaveformTransformationFadeRenderer()
```

AST · строки 34–34

```
34 Инициализирует — : RoundedBoxBrush(FLinearColor::Green, 2)
34 Пустое тело функции.
```

<a id="sym-185251"></a>

## FWaveformTransformationFadeRenderer::~FWaveformTransformationFadeRenderer

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 35 · prototype

```
FWaveformTransformationFadeRenderer::~FWaveformTransformationFadeRenderer()
```

[Разбор связанной реализации](symbols-0186.md#sym-185225)

<a id="sym-185252"></a>

## FWaveformTransformationFadeRenderer::OnPaint

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 37 · prototype

```
int32 FWaveformTransformationFadeRenderer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185226)

<a id="sym-185253"></a>

## FWaveformTransformationFadeRenderer::Tick

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 38 · prototype

```
void FWaveformTransformationFadeRenderer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185235)

<a id="sym-185254"></a>

## FWaveformTransformationFadeRenderer::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 39 · prototype

```
FReply FWaveformTransformationFadeRenderer::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185238)

<a id="sym-185255"></a>

## FWaveformTransformationFadeRenderer::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 40 · prototype

```
FReply FWaveformTransformationFadeRenderer::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185240)

<a id="sym-185256"></a>

## FWaveformTransformationFadeRenderer::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 41 · prototype

```
FReply FWaveformTransformationFadeRenderer::OnMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185239)

<a id="sym-185257"></a>

## FWaveformTransformationFadeRenderer::OnMouseWheel

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 42 · prototype

```
FReply FWaveformTransformationFadeRenderer::OnMouseWheel(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185232)

<a id="sym-185258"></a>

## FWaveformTransformationFadeRenderer::OnCursorQuery

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 43 · prototype

```
FCursorReply FWaveformTransformationFadeRenderer::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185230)

<a id="sym-185259"></a>

## FWaveformTransformationFadeRenderer::SetWaveformTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 45 · prototype

```
void FWaveformTransformationFadeRenderer::SetWaveformTransformation(TObjectPtr<UWaveformTransformationBase> InTransformation)
```

[Разбор связанной реализации](symbols-0186.md#sym-185231)

<a id="sym-185260"></a>

## FWaveformTransformationFadeRenderer::DrawOffsetHandles

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 48 · prototype

```
int32 FWaveformTransformationFadeRenderer::DrawOffsetHandles(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185227)

<a id="sym-185261"></a>

## FWaveformTransformationFadeRenderer::DrawFadeCurves

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 49 · prototype

```
int32 FWaveformTransformationFadeRenderer::DrawFadeCurves(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185228)

<a id="sym-185262"></a>

## FWaveformTransformationFadeRenderer::GenerateFadeCurves

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 50 · prototype

```
void FWaveformTransformationFadeRenderer::GenerateFadeCurves(const FGeometry & AllottedGeometry)
```

[Разбор связанной реализации](symbols-0186.md#sym-185229)

<a id="sym-185263"></a>

## FWaveformTransformationFadeRenderer::UpdateInteractionRange

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 51 · prototype

```
void FWaveformTransformationFadeRenderer::UpdateInteractionRange(const FGeometry & AllottedGeometry)
```

[Разбор связанной реализации](symbols-0186.md#sym-185236)

<a id="sym-185264"></a>

## FWaveformTransformationFadeRenderer::IsCursorInFadeInteractionRange

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 53 · prototype

```
bool FWaveformTransformationFadeRenderer::IsCursorInFadeInteractionRange(const FVector2D & InLocalCursorPosition,const FGeometry & WidgetGeometry) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185237)

<a id="sym-185265"></a>

## FWaveformTransformationFadeRenderer::GetPropertyEditedByCurrentInteraction

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 55 · prototype

```
FText FWaveformTransformationFadeRenderer::GetPropertyEditedByCurrentInteraction() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185249)

<a id="sym-185266"></a>

## FWaveformTransformationFadeRenderer::GetLocalCursorPosition

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 56 · prototype

```
FVector2D FWaveformTransformationFadeRenderer::GetLocalCursorPosition(const FPointerEvent & MouseEvent,const FGeometry & EventGeometry) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185233)

<a id="sym-185267"></a>

## FWaveformTransformationFadeRenderer::ConvertXRatioToTime

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 57 · prototype

```
double FWaveformTransformationFadeRenderer::ConvertXRatioToTime(const float InRatio) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185234)

<a id="sym-185268"></a>

## FWaveformTransformationFadeRenderer::GetInteractionTypeAndIndexFromCursorPosition

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 79 · prototype

```
TPair<EFadeInteractionType,int32> FWaveformTransformationFadeRenderer::GetInteractionTypeAndIndexFromCursorPosition(const FVector2D & InLocalCursorPosition,const FKey MouseButton,const FGeometry & WidgetGeometry) const
```

Реализация для этой записи пока не установлена.

<a id="sym-185269"></a>

## FWaveformTransformationFadeRenderer::SetPropertyValueDependingOnInteractionType

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 80 · prototype

```
void FWaveformTransformationFadeRenderer::SetPropertyValueDependingOnInteractionType(const FPointerEvent & MouseEvent,const FGeometry & WidgetGeometry,const EPropertyChangeType::Type ChangeType=EPropertyChangeType::ValueSet)
```

[Разбор связанной реализации](symbols-0186.md#sym-185241)

<a id="sym-185270"></a>

## FWaveformTransformationFadeRenderer::ShowSelectFadeModeMenuAtCursor

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 81 · prototype

```
void FWaveformTransformationFadeRenderer::ShowSelectFadeModeMenuAtCursor(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185242)

<a id="sym-185271"></a>

## FWaveformTransformationFadeRenderer::GetFadeModeIcon

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 82 · prototype

```
const FSlateIcon FWaveformTransformationFadeRenderer::GetFadeModeIcon(const EWaveEditorTransformationFadeMode & FadeMode) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185247)

<a id="sym-185272"></a>

## FWaveformTransformationFadeRenderer::DECLARE_DELEGATE

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationFadeRenderer.h, строка 93 · prototype

```
FWaveformTransformationFadeRenderer::DECLARE_DELEGATE(FOnFadeModeChanged)
```

Явное объявление · строки 93–93

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFadeModeChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-185273"></a>

## FWaveformTransformationMarkerRenderer::FWaveformTransformationMarkerRenderer

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 18 · function

```
FWaveformTransformationMarkerRenderer::FWaveformTransformationMarkerRenderer()
```

AST · строки 18–55

```
20 Объявляет — const UWaveformTransformationsWidgetsSettings* Settings = GetDefault<UWaveformTransformationsWidgetsSettings>();
21 Вызывает check(Settings)
22 Записывает в OnSettingChangedDelegateHandle значение Settings->OnSettingChanged().AddLambda([this](const FName& PropertyName, const UWaveformTransformationsWidgetsSettings* Settings) { check(Settings); if (PropertyName.IsNone()) { MarkerColor = Settings->MarkerColor; SetLoopColors(Settings->LoopColors); LabelTextColor = Settings->LabelTextColor; LabelFontSize = Settings->LabelFontSize; return; } if (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformTransformationsWidgetsSettings, MarkerColor)) { MarkerColor = Settings->MarkerColor; } if (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformTransformationsWidgetsSettings, LoopColors)) { SetLoopColors(Settings->LoopColors); } if (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformTransformationsWidgetsSettings, LabelTextColor)) { LabelTextColor = Settings->LabelTextColor; } if (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformTransformationsWidgetsSettings, LabelFontSize)) { LabelFontSize = Settings->LabelFontSize; } })
54 Вызывает ApplyWidgetSettings(Settings)
```

<a id="sym-185274"></a>

## FWaveformTransformationMarkerRenderer::FWaveformTransformationMarkerRenderer::__anon7b385b450102

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 23 · function

```
FWaveformTransformationMarkerRenderer::FWaveformTransformationMarkerRenderer::__anon7b385b450102(const FName& PropertyName, const UWaveformTransformationsWidgetsSettings* Settings)
```

Лямбда AST · строки 23–52

```
22 Захват лямбды — [this]
24 Вызывает check(Settings)
26 Если (PropertyName.IsNone())
28   Записывает в MarkerColor значение Settings->MarkerColor
29   Вызывает SetLoopColors(Settings->LoopColors)
30   Записывает в LabelTextColor значение Settings->LabelTextColor
31   Записывает в LabelFontSize значение Settings->LabelFontSize
33   Завершает вызов без значения
36 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformTransformationsWidgetsSettings, MarkerColor))
38   Записывает в MarkerColor значение Settings->MarkerColor
40 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformTransformationsWidgetsSettings, LoopColors))
42   Вызывает SetLoopColors(Settings->LoopColors)
44 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformTransformationsWidgetsSettings, LabelTextColor))
46   Записывает в LabelTextColor значение Settings->LabelTextColor
48 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UWaveformTransformationsWidgetsSettings, LabelFontSize))
50   Записывает в LabelFontSize значение Settings->LabelFontSize
```

<a id="sym-185275"></a>

## FWaveformTransformationMarkerRenderer::~FWaveformTransformationMarkerRenderer

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 57 · function

```
FWaveformTransformationMarkerRenderer::~FWaveformTransformationMarkerRenderer()
```

AST · строки 57–68

```
59 Вызывает FSlateApplication::Get().OnFocusChanging().Remove(PopupHandle)
60 Вызывает FSlateApplication::Get().OnApplicationActivationStateChanged().Remove(ApplicationActivationStateHandle)
62 Если (OnSettingChangedDelegateHandle.IsValid())
64   Объявляет — const UWaveformTransformationsWidgetsSettings* Settings = GetDefault<UWaveformTransformationsWidgetsSettings>();
65   Вызывает check(Settings)
66   Вызывает Settings->OnSettingChanged().Remove(OnSettingChangedDelegateHandle)
```

<a id="sym-185276"></a>

## FWaveformTransformationMarkerRenderer::OnPaint

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 70 · function

```
int32 FWaveformTransformationMarkerRenderer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 70–75

```
72 Записывает в LayerId значение DrawMarkerHandles(AllottedGeometry, OutDrawElements, LayerId)
74 Возвращает LayerId
```

<a id="sym-185277"></a>

## FWaveformTransformationMarkerRenderer::DrawMarkerHandles

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 77 · function

```
int32 FWaveformTransformationMarkerRenderer::DrawMarkerHandles(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 77–256

```
79 Объявляет — TArray<FVector2D> LinePoints;
80 Вызывает LinePoints.SetNumUninitialized(2)
82 Вызывает check(TransformationWaveInfo.NumChannels > 0)
83 Объявляет — const float MarkerHeight = AllottedGeometry.Size.Y * InteractionRatioYDelta;
84 Объявляет — constexpr float MarkerWidth = InteractionPixelXDelta * 0.8;
85 Объявляет — FSlateRoundedBoxBrush RoundedBoxBrush(FLinearColor::Red, 2);
86 Объявляет — FSlateFontInfo Font = FAppStyle::GetFontStyle("Regular");
87 Записывает в Font.Size значение LabelFontSize
89 Объявляет — uint32 ColorIndex = 0;
91 Если (LoopPoints.Num() > 0)
93   Вызывает check(LoopColors.Num() > 0)
95 Перебор — for (const FSoundWaveCuePoint& LoopRegion : LoopPoints)
97   Объявляет — const float LoopRegionPosition = static_cast<float>(LoopRegion.FramePosition) * PixelsPerFrame;
98   Записывает в LinePoints[0] значение FVector2D(LoopRegionPosition, 0.f)
99   Записывает в LinePoints[1] значение FVector2D(LoopRegionPosition, AllottedGeometry.Size.Y)
101   Записывает в ColorIndex значение (ColorIndex + 1) % LoopColors.Num()
103   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, LoopColors[ColorIndex], false )
114   Объявляет — const float MarkerCenter = LoopRegionPosition;
115   Объявляет — const float HandleStart = MarkerCenter - MarkerWidth / 2;
116   Объявляет — const float LoopRegionPixelLength = static_cast<float>(LoopRegion.FrameLength) * PixelsPerFrame;
117   Объявляет — FSlateBrush Brush;
118   Объявляет — FPaintGeometry HandleGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(MarkerWidth, MarkerHeight), FSlateLayoutTransform(FVector2f(HandleStart, 0)));
119   Объявляет — FPaintGeometry LoopBoxGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(LoopRegionPixelLength, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(MarkerCenter, 0)));
120   Записывает в LinePoints[0] значение FVector2D(LoopRegionPosition + LoopRegionPixelLength, 0.f)
121   Записывает в LinePoints[1] значение FVector2D(LoopRegionPosition + LoopRegionPixelLength, AllottedGeometry.Size.Y)
123   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, LoopColors[ColorIndex], false )
133   Объявляет — FLinearColor LoopBoxColor = LoopColors[ColorIndex];
136   Записывает в LoopBoxColor значение LoopColors[ColorIndex]
138   Объявляет — float colorMultiplier = 0.5;
140   Вызывает check(MarkersArray.IsValid())
142   Если (MarkersArray->SelectedCue != INDEX_NONE && MarkersArray->SelectedCue == LoopRegion.CuePointID)
144     Записывает в colorMultiplier значение 0.9f
147   Обновляет LoopBoxColor.A операцией *= с colorMultiplier
148   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, LoopBoxGeometry, &Brush, ESlateDrawEffect::None, LoopBoxColor )
158   Если (static_cast<float>(LoopRegion.FrameLength) < LoopHandlePixelWidth * 2.f)
160     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, HandleGeometry, &RoundedBoxBrush, ESlateDrawEffect::None, LoopColors[ColorIndex] )
170   Объявляет — FVector2D TextOffset(MarkerCenter + MarkerWidth, 0);
171   Вызывает FSlateDrawElement::MakeText( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(AllottedGeometry.Size, FSlateLayoutTransform(TextOffset)), LoopRegion.Label, Font, ESlateDrawEffect::None, LabelTextColor )
182   Объявляет — const bool DrawRegionHandles = (HighlightedCue != INDEX_NONE && HighlightedCue == LoopRegion.CuePointID && static_cast<float>(LoopRegion.FrameLength) > LoopHandlePixelWidth);
184   Если (DrawRegionHandles)
186     Объявляет — FPaintGeometry LeftHandleGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(LoopHandlePixelWidth, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(LoopRegionPosition, 0)));
187     Объявляет — FPaintGeometry RightHandleGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(LoopHandlePixelWidth, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(LoopRegionPosition + LoopRegionPixelLength - LoopHandlePixelWidth, 0)));
188     Объявляет — const bool bIsLeftHandleHighlighted = IsPositionInLoopHandleArea(MousePosition, AllottedGeometry, LoopRegion, true);
189     Объявляет — const bool bIsRightHandleHighlighted = IsPositionInLoopHandleArea(MousePosition, AllottedGeometry, LoopRegion, false);
191     Объявляет — FString HighlightHex = TEXT("#0078D7");
192     Объявляет — FColor HighlightColor = FColor::FromHex(HighlightHex);
193     Объявляет — FLinearColor HighlightLinearColor = FLinearColor::FromSRGBColor(HighlightColor);
195     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, LeftHandleGeometry, &Brush, ESlateDrawEffect::None, bIsLeftHandleHighlighted ? HighlightLinearColor : FLinearColor::White )
204     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, RightHandleGeometry, &Brush, ESlateDrawEffect::None, bIsRightHandleHighlighted ? HighlightLinearColor : FLinearColor::White )
215 Перебор — for (const FSoundWaveCuePoint& Marker : CuePoints)
217   Объявляет — const float MarkerPosition = static_cast<float>(Marker.FramePosition) * static_cast<float>(PixelsPerFrame);
218   Записывает в LinePoints[0] значение FVector2D(MarkerPosition, 0.f)
219   Записывает в LinePoints[1] значение FVector2D(MarkerPosition, AllottedGeometry.Size.Y)
221   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, MarkerColor, false )
231   Объявляет — const float HandleStart = MarkerPosition - MarkerWidth / 2;
232   Объявляет — FPaintGeometry HandleGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(MarkerWidth, MarkerHeight), FSlateLayoutTransform(FVector2f(HandleStart, 0)));
234   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, HandleGeometry, &RoundedBoxBrush, ESlateDrawEffect::None, MarkersArray->SelectedCue == Marker.CuePointID ? SelectedMarkerColor : MarkerColor )
243   Объявляет — FVector2D TextOffset(MarkerPosition + MarkerWidth, 0);
244   Вызывает FSlateDrawElement::MakeText( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(AllottedGeometry.Size, FSlateLayoutTransform(TextOffset)), Marker.Label, Font, ESlateDrawEffect::None, LabelTextColor )
255 Возвращает LayerId
```

<a id="sym-185278"></a>

## FWaveformTransformationMarkerRenderer::SetWaveformTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 258 · function

```
void FWaveformTransformationMarkerRenderer::SetWaveformTransformation(TObjectPtr<UWaveformTransformationBase> InTransformation)
```

AST · строки 258–264

```
260 Вызывает FWaveformTransformationRendererBase::SetWaveformTransformation(InTransformation)
261 Записывает в StrongMarkersTransformation значение TStrongObjectPtr<UWaveformTransformationMarkers>(CastChecked<UWaveformTransformationMarkers>(InTransformation.Get()))
263 Записывает в MarkersArray значение TStrongObjectPtr<UWaveCueArray>(CastChecked<UWaveCueArray>(StrongMarkersTransformation->Markers))
```

<a id="sym-185279"></a>

## FWaveformTransformationMarkerRenderer::Tick

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 266 · function

```
void FWaveformTransformationMarkerRenderer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 266–359

```
268 Вызывает check(TransformationWaveInfo.NumChannels > 0)
269 Объявляет — const float NumFrames = static_cast<float>(TransformationWaveInfo.TotalNumSamples) / static_cast<float>(TransformationWaveInfo.NumChannels);
270 Вызывает check(NumFrames > 0)
271 Записывает в PixelsPerFrame значение FMath::Max(AllottedGeometry.GetLocalSize().X / NumFrames, UE_SMALL_NUMBER)
272 Вызывает ensure(PixelsPerFrame > 0)
273 Вызывает MarkerInInteractionRange.SetMinLoopSize((LoopHandlePixelWidth / PixelsPerFrame) * 3)
275 Объявляет — FVector2D MouseAbsolutePosition = UWidgetLayoutLibrary::GetMousePositionOnPlatform();
276 Записывает в MousePosition значение AllottedGeometry.AbsoluteToLocal(MouseAbsolutePosition)
278 Вызывает check(StrongMarkersTransformation)
279 Вызывает check(MarkersArray != nullptr)
281 Объявляет — TMap<int32, FSoundWaveCuePoint> CuePointMap;
282 Вызывает CuePointMap.Reserve(MarkersArray->CuesAndLoops.Num())
284 Объявляет — bool bIsMarkerInInteractionRangeValid = false;
285 Объявляет — bool bFixedDuplicateCuePoints = false;
286 Перебор — for (const FSoundWaveCuePoint& Marker : MarkersArray->CuesAndLoops)
290   Вызывает ensure(Marker.CuePointID != INDEX_NONE)
291   Если (!CuePointMap.Contains(Marker.CuePointID))
293     Вызывает CuePointMap.Emplace(Marker.CuePointID, Marker)
295   Иначе
295     Если (Marker.FrameLength > 0)
297       Записывает в CuePointMap[Marker.CuePointID].FrameLength значение Marker.FrameLength
298       Вызывает CuePointMap[Marker.CuePointID].SetLoopRegion(true)
299       Записывает в bFixedDuplicateCuePoints значение true
302   Если (&Marker == MarkerInInteractionRange.GetMarker())
304     Записывает в bIsMarkerInInteractionRangeValid значение true
307   Вызывает check(TransformationWaveInfo.NumChannels > 0)
308   Объявляет — int64 StartFrameOffset = TransformationWaveInfo.StartFrameOffset / TransformationWaveInfo.NumChannels;
309   Объявляет — int64 NumAvailableSamples = static_cast<int64>(TransformationWaveInfo.NumSamplesAvailable) / TransformationWaveInfo.NumChannels;
312   Если (Marker.CuePointID == MarkersArray->SelectedCue && Marker.IsLoopRegion() && (Marker.FramePosition + Marker.FrameLength < StartFrameOffset || Marker.FramePosition > StartFrameOffset + NumAvailableSamples))
315     Вызывает MarkersArray->Modify(bMarkFileDirty)
316     Записывает в MarkersArray->SelectedCue значение INDEX_NONE
318     Если (StrongMarkersTransformation->ResetLoopPreviewing())
320       Вызывает StrongMarkersTransformation->OnTransformationChanged.ExecuteIfBound(true)
324     Вызывает EndTransaction()
328 Вызывает StrongMarkersTransformation->AdjustLoopPreviewIfNotAligned()
331 Если (!bIsMarkerInInteractionRangeValid)
333   Вызывает MarkerInInteractionRange.SetMarkerInInteractionRange(nullptr)
336 Если (bFixedDuplicateCuePoints && !CuePointMap.IsEmpty())
338   Вызывает BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("RectifyingMarkerArray", "Rectify Marker Array (Fixed duplicate values)"), StrongMarkersTransformation.Get())
339   Вызывает MarkersArray->Modify()
340   Вызывает CuePointMap.GenerateValueArray(MarkersArray->CuesAndLoops)
341   Вызывает EndTransaction()
344 Вызывает CuePoints.Empty()
345 Вызывает LoopPoints.Empty()
346 Перебор — for (TPair<int32, FSoundWaveCuePoint>& Pair : CuePointMap)
348   Если (Pair.Value.IsLoopRegion())
350     Вызывает LoopPoints.Add(MoveTemp(Pair.Value))
352   Иначе
354     Вызывает CuePoints.Add(MoveTemp(Pair.Value))
358 Вызывает CuePointMap.Empty()
```

<a id="sym-185280"></a>

## FWaveformTransformationMarkerRenderer::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 361 · function

```
FReply FWaveformTransformationMarkerRenderer::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 361–373

```
363 Объявляет — const FVector2D LocalCursorPosition = GetLocalCursorPosition(MouseEvent, MyGeometry);
365 Записывает в MarkerInteractionType значение EvaluateInteractionTypeFromCursorPosition(LocalCursorPosition, MyGeometry, MouseEvent.GetEffectingButton())
367 Если (MarkerInteractionType != EMarkerInteractionType::None)
369   Возвращает FReply::Handled().CaptureMouse(OwnerWidget.AsShared()).PreventThrottling()
372 Возвращает FReply::Unhandled()
```

<a id="sym-185281"></a>

## FWaveformTransformationMarkerRenderer::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 375 · function

```
FReply FWaveformTransformationMarkerRenderer::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 375–423

```
377 Вызывает check(StrongMarkersTransformation)
379 Если (MarkersArray == nullptr)
381   Возвращает FReply::Unhandled()
384 Объявляет — bool bHasTransformationChanged = false;
386 Если (MarkersArray->SelectedCue == INDEX_NONE)
388   Записывает в bHasTransformationChanged значение StrongMarkersTransformation->ResetLoopPreviewing()
390 Иначе
392   Вызывает PreviewSelectedLoop()
393   Записывает в bHasTransformationChanged значение true
396 Если (MarkerInteractionType != EMarkerInteractionType::None)
398   Объявляет — bool bMarkDirty = MarkerInteractionType == EMarkerInteractionType::ScrubbingMarkerHandleLeft || MarkerInteractionType == EMarkerInteractionType::ScrubbingMarkerHandleRight;
400   Вызывает StrongMarkersTransformation->Modify(bMarkDirty)
401   Вызывает SetPropertyValueDependingOnInteractionType(MouseEvent, MyGeometry)
404   Если (MarkerInteractionType == EMarkerInteractionType::ScrubbingMarkerHandleLeft || MarkerInteractionType == EMarkerInteractionType::ScrubbingMarkerHandleRight || MarkerInteractionType == EMarkerInteractionType::LoopHandle || MarkerInteractionType == EMarkerInteractionType::MarkerHandle)
407     Вызывает EndTransaction()
410   Записывает в MarkerInteractionType значение EMarkerInteractionType::None
412   Вызывает StrongMarkersTransformation->OnTransformationChanged.ExecuteIfBound(bHasTransformationChanged)
414   Возвращает FReply::Handled().ReleaseMouseCapture()
417 Если (bHasTransformationChanged)
419   Вызывает StrongMarkersTransformation->OnTransformationChanged.ExecuteIfBound(true)
422 Возвращает FReply::Unhandled()
```

<a id="sym-185282"></a>

## FWaveformTransformationMarkerRenderer::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 425 · function

```
FReply FWaveformTransformationMarkerRenderer::OnMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 425–452

```
427 Вызывает check(StrongMarkersTransformation)
428 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && MarkerInteractionType != EMarkerInteractionType::None)
430   Вызывает SetPropertyValueDependingOnInteractionType(MouseEvent, MyGeometry)
431   Вызывает StrongMarkersTransformation->OnTransformationRenderChanged.ExecuteIfBound()
433   Возвращает FReply::Handled().CaptureMouse(OwnerWidget.AsShared())
436 Если (MarkersArray == nullptr)
438   Возвращает FReply::Unhandled()
442 Записывает в HighlightedCue значение INDEX_NONE
443 Перебор — for (const FSoundWaveCuePoint& CuePoint : MarkersArray->CuesAndLoops)
445   Если (CuePoint.IsLoopRegion() && IsPositionInLoopArea(MousePosition, MyGeometry, &CuePoint))
447     Записывает в HighlightedCue значение CuePoint.CuePointID
451 Возвращает FReply::Unhandled()
```

<a id="sym-185283"></a>

## FWaveformTransformationMarkerRenderer::OnCursorQuery

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 454 · function

```
FCursorReply FWaveformTransformationMarkerRenderer::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 454–495

```
457 Если (MarkerInteractionType == EMarkerInteractionType::MarkerHandle)
459   Возвращает FCursorReply::Cursor(EMouseCursor::GrabHandClosed)
462 Если (MarkersArray == nullptr)
464   Возвращает FCursorReply::Unhandled()
468 Перебор — for (const FSoundWaveCuePoint& CuePoint : MarkersArray->CuesAndLoops)
470   Объявляет — const bool bIsLeftHandleHighlighted = IsPositionInLoopHandleArea(MousePosition, MyGeometry, CuePoint, true) || (MarkerInteractionType == EMarkerInteractionType::ScrubbingMarkerHandleLeft && HighlightedCue == CuePoint.CuePointID);
472   Объявляет — const bool bIsRightHandleHighlighted = IsPositionInLoopHandleArea(MousePosition, MyGeometry, CuePoint, false) || (MarkerInteractionType == EMarkerInteractionType::ScrubbingMarkerHandleRight && HighlightedCue == CuePoint.CuePointID);
475   Если (CuePoint.IsLoopRegion() && (bIsLeftHandleHighlighted || bIsRightHandleHighlighted))
477     Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
479   Иначе
479     Если (!CuePoint.IsLoopRegion() && IsPositionInInteractionRange(CuePoint.FramePosition, MousePosition, MyGeometry))
481       Возвращает FCursorReply::Cursor(EMouseCursor::GrabHand)
486 Перебор — for (const FSoundWaveCuePoint& CuePoint : MarkersArray->CuesAndLoops)
488   Если (CuePoint.IsLoopRegion() && IsPositionInLoopArea(MousePosition, MyGeometry, &CuePoint))
490     Возвращает FCursorReply::Cursor(EMouseCursor::GrabHand)
494 Возвращает FCursorReply::Unhandled()
```

<a id="sym-185284"></a>

## FWaveformTransformationMarkerRenderer::OnKeyUp

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 497 · function

```
FReply FWaveformTransformationMarkerRenderer::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает FReply::Handled()
```

<a id="sym-185285"></a>

## FWaveformTransformationMarkerRenderer::ApplyWidgetSettings

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 502 · function

```
void FWaveformTransformationMarkerRenderer::ApplyWidgetSettings(const UWaveformTransformationsWidgetsSettings * Settings)
```

AST с фрагментами · строки 502–510

```
504 Вызывает check(Settings)
506 Записывает в MarkerColor значение Settings->MarkerColor
507 Вызывает SetLoopColors(Settings->LoopColors)
508 Записывает в LabelTextColor значение Settings->LabelTextColor
509 Записывает в LabelFontSize значение Settings->LabelFontSize
```

<a id="sym-185286"></a>

## FWaveformTransformationMarkerRenderer::SetLoopColors

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 512 · function

```
void FWaveformTransformationMarkerRenderer::SetLoopColors(const TArray<FLinearColor> & InColors)
```

AST · строки 512–519

```
514 Записывает в LoopColors значение InColors
515 Если (LoopColors.Num() < 1)
517   Записывает в LoopColors значение WaveformTransformationWidgetSharedDefaults::DefaultLoopColors
```

<a id="sym-185287"></a>

## FWaveformTransformationMarkerRenderer::IsPositionInInteractionRange

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 521 · function

```
bool FWaveformTransformationMarkerRenderer::IsPositionInInteractionRange(const int64 InFramePosition,const FVector2D & InLocalCursorPosition,const FGeometry & WidgetGeometry) const
```

AST · строки 521–531

```
523 Объявляет — TRange InteractionRange(TRange<float>::Inclusive(static_cast<float>(InFramePosition) * PixelsPerFrame - InteractionPixelXDelta, static_cast<float>(InFramePosition) * PixelsPerFrame + InteractionPixelXDelta));
524 Если (InteractionRange.Contains(InLocalCursorPosition.X) && InLocalCursorPosition.Y < WidgetGeometry.GetLocalSize().Y * InteractionRatioYDelta)
527   Возвращает true
530 Возвращает false
```

<a id="sym-185288"></a>

## FWaveformTransformationMarkerRenderer::IsPositionInLoopArea

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 533 · function

```
bool FWaveformTransformationMarkerRenderer::IsPositionInLoopArea(const FVector2D & InLocalCursorPosition,const FGeometry & WidgetGeometry,const FSoundWaveCuePoint * CueMarker,bool IncludeHandleArea) const
```

AST · строки 533–558

```
535 Вызывает check(TransformationWaveInfo.NumChannels > 0)
536 Вызывает check(CueMarker != nullptr)
537 Вызывает ensure(LoopHandlePixelWidth > 0)
539 Объявляет — float LoopRegionPosition = static_cast<float>(CueMarker->FramePosition) * static_cast<float>(PixelsPerFrame);
540 Объявляет — float LoopRegionPixelLength = static_cast<float>(CueMarker->FrameLength) * static_cast<float>(PixelsPerFrame);
543 Если (!IncludeHandleArea)
545   Обновляет LoopRegionPosition операцией += с LoopHandlePixelWidth
546   Обновляет LoopRegionPixelLength операцией -= с LoopHandlePixelWidth * 2
549 Вызывает check(LoopRegionPixelLength >= 0)
551 Если (InLocalCursorPosition.X >= LoopRegionPosition && InLocalCursorPosition.X <= LoopRegionPosition + LoopRegionPixelLength && InLocalCursorPosition.Y <= WidgetGeometry.GetLocalSize().Y && InLocalCursorPosition.Y >= 0)
554   Возвращает true
557 Возвращает false
```

<a id="sym-185289"></a>

## FWaveformTransformationMarkerRenderer::IsPositionInLoopHandleArea

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 560 · function

```
bool FWaveformTransformationMarkerRenderer::IsPositionInLoopHandleArea(const FVector2D & InLocalCursorPosition,const FGeometry & WidgetGeometry,const FSoundWaveCuePoint & CueMarker,bool IsLeftHandle) const
```

AST · строки 560–577

```
562 Вызывает check(TransformationWaveInfo.NumChannels > 0)
563 Вызывает ensure(LoopHandlePixelWidth > 0)
565 Объявляет — float LoopRegionPosition = IsLeftHandle ? static_cast<float>(CueMarker.FramePosition) * static_cast<float>(PixelsPerFrame) : (static_cast<float>(CueMarker.FramePosition + CueMarker.FrameLength) * static_cast<float>(PixelsPerFrame)) - LoopHandlePixelWidth;
570 Если (static_cast<float>(InLocalCursorPosition.X) > LoopRegionPosition && static_cast<float>(InLocalCursorPosition.X) < LoopRegionPosition + LoopHandlePixelWidth && static_cast<float>(InLocalCursorPosition.Y) < WidgetGeometry.GetLocalSize().Y && InLocalCursorPosition.Y > 0.0)
573   Возвращает true
576 Возвращает false
```

<a id="sym-185290"></a>

## FWaveformTransformationMarkerRenderer::SetMarkerInInteractionRange

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 580 · function

```
bool FWaveformTransformationMarkerRenderer::SetMarkerInInteractionRange(const FVector2D & InLocalCursorPosition,const FGeometry & WidgetGeometry)
```

AST · строки 580–644

```
582 Вызывает check(TransformationWaveInfo.NumChannels > 0)
583 Вызывает check(TransformationWaveInfo.SampleRate > 0)
584 Вызывает ensure(LoopHandlePixelWidth > 0)
585 Вызывает check(MarkersArray != nullptr)
587 Вызывает InteractionRanges.Reset(MarkersArray->CuesAndLoops.Num())
589 Перебор — for (FSoundWaveCuePoint& CuePoint : MarkersArray->CuesAndLoops)
591   Если (IsPositionInInteractionRange(CuePoint.FramePosition, InLocalCursorPosition, WidgetGeometry))
593     Вызывает MarkerInInteractionRange.SetMarkerInInteractionRange(&CuePoint)
594     Записывает в MarkersArray->SelectedCue значение CuePoint.CuePointID
596     Возвращает true
599   Если (CuePoint.FrameLength == 0)
601     Переходит к следующей итерации — continue;
605   Если (IsPositionInLoopHandleArea(InLocalCursorPosition, WidgetGeometry, CuePoint, true) || IsPositionInLoopHandleArea(InLocalCursorPosition, WidgetGeometry, CuePoint, false))
607     Вызывает MarkerInInteractionRange.SetMarkerInInteractionRange(&CuePoint, true)
609     Возвращает true
613 Вызывает check(PixelsPerFrame > 0)
616 Перебор — for (FSoundWaveCuePoint& CuePoint : MarkersArray->CuesAndLoops)
618   Если (CuePoint.IsLoopRegion() && IsPositionInLoopArea(InLocalCursorPosition, WidgetGeometry, &CuePoint))
620     Объявляет — const int64 LoopRegionPosition = static_cast<int64>(InLocalCursorPosition.X / PixelsPerFrame - static_cast<double>(CuePoint.FramePosition));
622     Вызывает MarkerInInteractionRange.SetMarkerInInteractionRange(&CuePoint, false, LoopRegionPosition)
623     Записывает в MarkersArray->SelectedCue значение CuePoint.CuePointID
625     Вызывает SetActiveLoopRegion(MarkersArray->SelectedCue)
627     Возвращает true
632 Вызывает MarkerInInteractionRange.SetMarkerInInteractionRange(nullptr)
634 Если (MarkersArray->SelectedCue == INDEX_NONE)
636   Вызывает StrongMarkersTransformation->ResetLoopPreviewing()
638 Иначе
640   Вызывает PreviewSelectedLoop()
643 Возвращает false
```

<a id="sym-185291"></a>

## FWaveformTransformationMarkerRenderer::SelectLoopArea

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 646 · function

```
bool FWaveformTransformationMarkerRenderer::SelectLoopArea(const FVector2D & InLocalCursorPosition,const FGeometry & WidgetGeometry)
```

AST · строки 646–665

```
648 Вызывает check(TransformationWaveInfo.NumChannels > 0)
649 Вызывает ensure(LoopHandlePixelWidth > 0)
651 Перебор — for (FSoundWaveCuePoint& LoopRegion : LoopPoints)
654   Если (LoopRegion.IsLoopRegion() && IsPositionInLoopArea(InLocalCursorPosition, WidgetGeometry, &LoopRegion))
656     Вызывает SetActiveLoopRegion(LoopRegion.CuePointID)
658     Возвращает true
662 Записывает в MarkersArray->SelectedCue значение INDEX_NONE
664 Возвращает false
```

<a id="sym-185292"></a>

## FWaveformTransformationMarkerRenderer::SetActiveLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 667 · function

```
void FWaveformTransformationMarkerRenderer::SetActiveLoopRegion(int32 CuePointID)
```

AST · строки 667–687

```
669 Вызывает check(StrongMarkersTransformation.IsValid())
670 Вызывает check(MarkersArray != nullptr)
672 Вызывает MarkersArray->Modify(false)
673 Записывает в MarkersArray->SelectedCue значение CuePointID
675 Вызывает check(TransformationWaveInfo.SampleRate > 0)
677 Если (CuePointID == INDEX_NONE || StrongMarkersTransformation->GetSelectedMarker() == nullptr || !StrongMarkersTransformation->GetSelectedMarker()->IsLoopRegion())
679   Вызывает SetIsPreviewingLoopRegion(0.0, -1.0, false)
681 Иначе
683   Вызывает PreviewSelectedLoop()
686 Вызывает EndTransaction()
```

<a id="sym-185293"></a>

## FWaveformTransformationMarkerRenderer::PreviewSelectedLoop

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 689 · function

```
void FWaveformTransformationMarkerRenderer::PreviewSelectedLoop()
```

AST · строки 689–716

```
691 Вызывает check(TransformationWaveInfo.SampleRate > 0)
692 Вызывает check(TransformationWaveInfo.NumChannels > 0)
694 Объявляет — const int64 StartFrameOffset = TransformationWaveInfo.StartFrameOffset / TransformationWaveInfo.NumChannels;
695 Объявляет — const int64 EndFramePosition = StartFrameOffset + TransformationWaveInfo.NumSamplesAvailable / TransformationWaveInfo.NumChannels;
697 Перебор — for (FSoundWaveCuePoint CuePoint : MarkersArray->CuesAndLoops)
699   Объявляет — const int64 LoopEndFramePosition = CuePoint.FramePosition + CuePoint.FrameLength;
702   Если (CuePoint.CuePointID == MarkersArray->SelectedCue && CuePoint.IsLoopRegion() && LoopEndFramePosition >= StartFrameOffset && CuePoint.FramePosition <= EndFramePosition)
705     Вызывает check(CuePoint.FrameLength > 0)
708     Объявляет — const float StartLoopPosInSeconds = static_cast<float>(FMath::Max(0, CuePoint.FramePosition - StartFrameOffset)) / TransformationWaveInfo.SampleRate;
709     Объявляет — const float EndLoopPosInSeconds = static_cast<float>(LoopEndFramePosition - StartFrameOffset) / TransformationWaveInfo.SampleRate;
711     Вызывает check(StartLoopPosInSeconds >= 0)
713     Вызывает SetIsPreviewingLoopRegion(static_cast<double>(StartLoopPosInSeconds), static_cast<double>(EndLoopPosInSeconds), true)
```

<a id="sym-185294"></a>

## FWaveformTransformationMarkerRenderer::SetIsPreviewingLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 718 · function

```
void FWaveformTransformationMarkerRenderer::SetIsPreviewingLoopRegion(double InStartTime,double InEndTime,bool bIsPreviewing)
```

AST · строки 718–724

```
720 Вызывает check(StrongMarkersTransformation)
722 Вызывает StrongMarkersTransformation->ResetLoopPreviewing()
723 Вызывает StrongMarkersTransformation->SetLoopPreviewing()
```

<a id="sym-185295"></a>

## FWaveformTransformationMarkerRenderer::GetLocalCursorPosition

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 726 · function

```
FVector2D FWaveformTransformationMarkerRenderer::GetLocalCursorPosition(const FPointerEvent & MouseEvent,const FGeometry & EventGeometry)
```

AST · строки 726–731

```
728 Объявляет — const FVector2D ScreenSpacePosition = MouseEvent.GetScreenSpacePosition();
730 Возвращает EventGeometry.AbsoluteToLocal(ScreenSpacePosition)
```

<a id="sym-185296"></a>

## FWaveformTransformationMarkerRenderer::EvaluateInteractionTypeFromCursorPosition

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 733 · function

```
FWaveformTransformationMarkerRenderer::EMarkerInteractionType FWaveformTransformationMarkerRenderer::EvaluateInteractionTypeFromCursorPosition(const FVector2D & InLocalCursorPosition,const FGeometry & WidgetGeometry,const FKey MouseButton)
```

AST · строки 733–801

```
735 Вызывает check(StrongMarkersTransformation)
736 Если (MouseButton == EKeys::RightMouseButton)
738   Если (SetMarkerInInteractionRange(InLocalCursorPosition, WidgetGeometry) && MarkerInInteractionRange.GetMarker() != nullptr)
740     Возвращает EMarkerInteractionType::RightClickMarker
744 Если (MouseButton != EKeys::LeftMouseButton)
746   Возвращает EMarkerInteractionType::None
749 Если (MarkersArray == nullptr)
751   Возвращает EMarkerInteractionType::None
754 Перебор — for (FSoundWaveCuePoint CuePoint : MarkersArray->CuesAndLoops)
756   Если (!CuePoint.IsLoopRegion())
758     Переходит к следующей итерации — continue;
761   Если (IsPositionInLoopHandleArea(InLocalCursorPosition, WidgetGeometry, CuePoint, true))
763     Вызывает SetMarkerInInteractionRange(InLocalCursorPosition, WidgetGeometry)
764     Вызывает BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("ResizingMarker", "Resizing Marker"), StrongMarkersTransformation.Get())
765     Вызывает MarkersArray->Modify(bMarkFileDirty)
766     Возвращает EMarkerInteractionType::ScrubbingMarkerHandleLeft
769   Если (IsPositionInLoopHandleArea(InLocalCursorPosition, WidgetGeometry, CuePoint, false))
771     Вызывает SetMarkerInInteractionRange(InLocalCursorPosition, WidgetGeometry)
772     Вызывает BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("ResizingMarker", "Resizing Marker"), StrongMarkersTransformation.Get())
773     Вызывает MarkersArray->Modify(bMarkFileDirty)
774     Возвращает EMarkerInteractionType::ScrubbingMarkerHandleRight
778 Если (SetMarkerInInteractionRange(InLocalCursorPosition, WidgetGeometry))
780   Вызывает BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("MoveMarker", "Move Marker"), StrongMarkersTransformation.Get())
781   Вызывает MarkersArray->Modify(bMarkFileDirty)
782   Возвращает EMarkerInteractionType::MarkerHandle
785 Если (SelectLoopArea(InLocalCursorPosition, WidgetGeometry))
787   Вызывает SetMarkerInInteractionRange(InLocalCursorPosition, WidgetGeometry)
788   Вызывает BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("MoveLoop", "Move Loop"), StrongMarkersTransformation.Get())
789   Вызывает MarkersArray->Modify(bMarkFileDirty)
790   Возвращает EMarkerInteractionType::LoopHandle
792 Иначе
794   Если (StrongMarkersTransformation->IsLoopRegionActive())
796     Возвращает EMarkerInteractionType::DeselectRegion
800 Возвращает EMarkerInteractionType::None
```

<a id="sym-185297"></a>

## FWaveformTransformationMarkerRenderer::SetPropertyValueDependingOnInteractionType

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 803 · function

```
void FWaveformTransformationMarkerRenderer::SetPropertyValueDependingOnInteractionType(const FPointerEvent & MouseEvent,const FGeometry & WidgetGeometry)
```

AST · строки 803–857

```
805 Вызывает ensure(PixelsPerFrame > 0)
807 Объявляет — const FVector2D LocalCursorPosition = GetLocalCursorPosition(MouseEvent, WidgetGeometry);
808 Объявляет — const float LocalCursorXClamped = FMath::Clamp(LocalCursorPosition.X, 0.f, WidgetGeometry.GetLocalSize().X);
810 Выбор ветви — switch (MarkerInteractionType)
812   Ветка EMarkerInteractionType::None
813     Выходит из ближайшего цикла или switch — break;
814   Ветка EMarkerInteractionType::MarkerHandle
816     Вызывает check(PixelsPerFrame > 0)
817     Вызывает MarkerInInteractionRange.SetMarkerPosition(LocalCursorXClamped / PixelsPerFrame, false)
819     Выходит из ближайшего цикла или switch — break;
820   Ветка EMarkerInteractionType::ScrubbingMarkerHandleRight
822     Если (MarkerInInteractionRange.GetMarker())
824       Вызывает check(PixelsPerFrame > 0)
825       Вызывает check(TransformationWaveInfo.NumChannels > 0)
826       Вызывает MarkerInInteractionRange.SetMarkerPosition((LocalCursorXClamped / PixelsPerFrame), false)
827       Записывает в HighlightedCue значение MarkerInInteractionRange.GetMarker()->CuePointID
830     Выходит из ближайшего цикла или switch — break;
831   Ветка EMarkerInteractionType::ScrubbingMarkerHandleLeft
833     Если (MarkerInInteractionRange.GetMarker())
835       Вызывает check(PixelsPerFrame > 0)
836       Вызывает check(TransformationWaveInfo.NumChannels > 0)
837       Вызывает MarkerInInteractionRange.SetMarkerPosition((LocalCursorXClamped / PixelsPerFrame), true)
838       Записывает в HighlightedCue значение MarkerInInteractionRange.GetMarker()->CuePointID
841     Выходит из ближайшего цикла или switch — break;
842   Ветка EMarkerInteractionType::LoopHandle
844     Если (MarkerInInteractionRange.GetMarker())
846       Вызывает check(PixelsPerFrame > 0)
847       Вызывает MarkerInInteractionRange.SetMarkerPosition(LocalCursorXClamped / PixelsPerFrame, true)
850     Выходит из ближайшего цикла или switch — break;
851   Ветка EMarkerInteractionType::RightClickMarker
853     Вызывает ShowConvertToLoopAtMarker(WidgetGeometry, MouseEvent, MarkerInInteractionRange.GetMarker())
855     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-185298"></a>

## FWaveformTransformationMarkerRenderer::ShowConvertToLoopAtMarker

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 859 · function

```
void FWaveformTransformationMarkerRenderer::ShowConvertToLoopAtMarker(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,FSoundWaveCuePoint * CueToModify)
```

AST · строки 859–1031

```
861 Вызывает check(CueToModify)
862 Вызывает check(StrongMarkersTransformation)
863 Вызывает check(MarkersArray != nullptr)
864 Объявляет — const FVector2D LocalWindowMaxPosition = MyGeometry.GetAbsolutePosition() + MyGeometry.GetAbsoluteSize();
865 Объявляет — const FVector2D LocalCursorPosition = MouseEvent.GetScreenSpacePosition();
867 Объявляет — TSharedRef<SVerticalBox> MenuContent = SNew(SVerticalBox);
869 Если (TSharedPtr<SWindow> LockedLoopMenuWindow = CreateLoopMenuWindow.Pin())
871   Вызывает FSlateApplication::Get().RequestDestroyWindow(LockedLoopMenuWindow.ToSharedRef())
872   Вызывает FSlateApplication::Get().OnFocusChanging().Remove(PopupHandle)
873   Вызывает FSlateApplication::Get().OnApplicationActivationStateChanged().Remove(ApplicationActivationStateHandle)
876 Объявляет — TSharedRef<SWindow> MenuWindow = SNew(SWindow) .AutoCenter(EAutoCenter::None) .Type(EWindowType::Menu) .ScreenPosition(LocalCursorPosition) .SizingRule(ESizingRule::Autosized) .SupportsTransparency(EWindowTransparency::None) .IsPopupWindow(true) .CreateTitleBar(false) [ MenuContent ];
888 Записывает в CreateLoopMenuWindow значение MenuWindow
889 Объявляет — TWeakObjectPtr<UWaveformTransformationMarkers> WeakMarkersTransformation = StrongMarkersTransformation.Get();
891 Операция — MenuContent->AddSlot() .AutoHeight() [ SNew(SButton) .Text(LOCTEXT("WaveformTransformationMarkerRendererToggleLoop", "Toggle between Marker - Loop Region")) .OnClicked_Lambda([this, InCreateLoopMenuWindow = CreateLoopMenuWindow, WeakMarkersTransformation, CueToModify, MinLoopSize = MarkerInInteractionRange.GetMinLoopSize()]() -> FReply { if (TStrongObjectPtr<UWaveformTransformationMarkers> LockedMarkers = WeakMarkersTransformation.Pin()) { if (GEditor && GEditor->Trans) { GEditor->BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("ConvertMarkerToLoop", "Convert Marker To Loop"), LockedMarkers.Get()); } LockedMarkers->Markers->Modify(bMarkFileDirty); if (CueToModify->FrameLength < MinLoopSize) { CueToModify->FrameLength = MinLoopSize; } LockedMarkers->Markers->EnableLoopRegion(CueToModify, !CueToModify->IsLoopRegion()); LockedMarkers->Markers->SelectedCue = CueToModify->CuePointID; if (StrongMarkersTransformation != nullptr) { SetActiveLoopRegion(LockedMarkers->Markers->SelectedCue); constexpr bool bMarkDirty = true; StrongMarkersTransformation->OnTransformationChanged.ExecuteIfBound(bMarkDirty); } } if (GEditor && GEditor->Trans) { GEditor->EndTransaction(); } if (TSharedPtr<SWindow> LockedFadeModeMenuWindow = InCreateLoopMenuWindow.Pin()) { FSlateApplication::Get().RequestDestroyWindow(LockedFadeModeMenuWindow.ToSharedRef()); } return FReply::Handled(); }) ]
938 Операция — MenuContent->AddSlot() .AutoHeight() [ SNew(SButton) .Text(LOCTEXT("WaveformTransformationMarkerRendererDelete", "Delete")) .OnClicked_Lambda([this, CueToModify]() -> FReply { BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("Delete", "Delete"), nullptr); MarkersArray->Modify(); if (CueToModify->IsLoopRegion()) { SetIsPreviewingLoopRegion(0.0, -1.0, false); } for (int32 i = 0; i < MarkersArray->CuesAndLoops.Num(); i++) { if (CueToModify->CuePointID == MarkersArray->CuesAndLoops[i].CuePointID) { MarkersArray->CuesAndLoops.RemoveAt(i); } } MarkersArray->SelectedCue = INDEX_NONE; constexpr bool bMarkDirty = true; StrongMarkersTransformation->OnTransformationChanged.ExecuteIfBound(bMarkDirty); EndTransaction(); if (TSharedPtr<SWindow> LockedFadeModeMenuWindow = CreateLoopMenuWindow.Pin()) { FSlateApplication::Get().RequestDestroyWindow(LockedFadeModeMenuWindow.ToSharedRef()); } return FReply::Handled(); }) ]
976 Вызывает FSlateApplication::Get().AddWindow(MenuWindow)
978 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this, InCreateLoopMenuWindow = CreateLoopMenuWindow, LocalCursorPosition, LocalWindowMaxPosition](float DeltaTime) { if (TSharedPtr<SWindow> LockedLoopMenuWindow = InCreateLoopMenuWindow.Pin()) { const FVector2D WindowSize = LockedLoopMenuWindow->GetSizeInScreen(); if (WindowSize.X > 0.0 && LocalCursorPosition.X + WindowSize.X > LocalWindowMaxPosition.X) { check(WindowSize.Y > 0.0); const double XPosition = FMath::Max(0.0, LocalCursorPosition.X - WindowSize.X); LockedLoopMenuWindow->MoveWindowTo(FVector2D(XPosition, LocalCursorPosition.Y)); } const FVector2D SizeScalar(1.1f, 0.8f); // Computed size is too skinny and too tall so we apply this scalar FVector2D ComputedSize = LockedLoopMenuWindow->ComputeWindowSizeForContent(LockedLoopMenuWindow->GetContent()->GetDesiredSize()); ComputedSize *= SizeScalar; LockedLoopMenuWindow->Resize(ComputedSize); } return false; // return false to only execute once }))
1001 Вызывает FSlateApplication::Get().OnFocusChanging().Remove(PopupHandle)
1002 Вызывает FSlateApplication::Get().OnApplicationActivationStateChanged().Remove(ApplicationActivationStateHandle)
1004 Если (TSharedPtr<SWindow> LockedLoopMenuWindow = CreateLoopMenuWindow.Pin())
1005   Записывает в ApplicationActivationStateHandle значение FSlateApplication::Get().OnApplicationActivationStateChanged().AddLambda([InCreateLoopMenuWindow = CreateLoopMenuWindow](bool isActive) { if (!isActive) { if (TSharedPtr<SWindow> LockedLoopMenuWindow = InCreateLoopMenuWindow.Pin()) { FSlateApplication::Get().RequestDestroyWindow(LockedLoopMenuWindow.ToSharedRef()); } } })
1017 Записывает в PopupHandle значение FSlateApplication::Get().OnFocusChanging().AddLambda([this](const FFocusEvent& FocusEvent, const FWeakWidgetPath& WeakWidgetPath , const TSharedPtr<SWidget>& OldWidget, const FWidgetPath& WidgetPath, const TSharedPtr<SWidget>& NewWidget) { if (CreateLoopMenuWindow != nullptr && CreateLoopMenuWindow.IsValid()) { if (TSharedPtr<SWindow> LockedLoopMenuWindow = CreateLoopMenuWindow.Pin()) { if (OldWidget && !OldWidget->IsHovered() && LockedLoopMenuWindow == OldWidget) { FSlateApplication::Get().RequestDestroyWindow(LockedLoopMenuWindow.ToSharedRef()); } } } })
```

<a id="sym-185299"></a>

## FWaveformTransformationMarkerRenderer::ShowConvertToLoopAtMarker::__anon7b385b450202

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 897 · function

```
FReply FWaveformTransformationMarkerRenderer::ShowConvertToLoopAtMarker::__anon7b385b450202()
```

Лямбда AST · строки 897–935

```
896 Захват лямбды — [this, InCreateLoopMenuWindow = CreateLoopMenuWindow, WeakMarkersTransformation, CueToModify, MinLoopSize = MarkerInInteractionRange.GetMinLoopSize()]
898 Если (TStrongObjectPtr<UWaveformTransformationMarkers> LockedMarkers = WeakMarkersTransformation.Pin())
900   Если (GEditor && GEditor->Trans)
902     Вызывает GEditor->BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("ConvertMarkerToLoop", "Convert Marker To Loop"), LockedMarkers.Get())
905   Вызывает LockedMarkers->Markers->Modify(bMarkFileDirty)
907   Если (CueToModify->FrameLength < MinLoopSize)
909     Записывает в CueToModify->FrameLength значение MinLoopSize
912   Вызывает LockedMarkers->Markers->EnableLoopRegion(CueToModify, !CueToModify->IsLoopRegion())
914   Записывает в LockedMarkers->Markers->SelectedCue значение CueToModify->CuePointID
916   Если (StrongMarkersTransformation != nullptr)
918     Вызывает SetActiveLoopRegion(LockedMarkers->Markers->SelectedCue)
920     Объявляет — constexpr bool bMarkDirty = true;
921     Вызывает StrongMarkersTransformation->OnTransformationChanged.ExecuteIfBound(bMarkDirty)
925 Если (GEditor && GEditor->Trans)
927   Вызывает GEditor->EndTransaction()
930 Если (TSharedPtr<SWindow> LockedFadeModeMenuWindow = InCreateLoopMenuWindow.Pin())
932   Вызывает FSlateApplication::Get().RequestDestroyWindow(LockedFadeModeMenuWindow.ToSharedRef())
934 Возвращает FReply::Handled()
```

<a id="sym-185300"></a>

## FWaveformTransformationMarkerRenderer::ShowConvertToLoopAtMarker::__anon7b385b450302

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 944 · function

```
FReply FWaveformTransformationMarkerRenderer::ShowConvertToLoopAtMarker::__anon7b385b450302()
```

Лямбда AST · строки 944–973

```
943 Захват лямбды — [this, CueToModify]
945 Вызывает BeginTransaction(TEXT("PropertyEditor"), LOCTEXT("Delete", "Delete"), nullptr)
947 Вызывает MarkersArray->Modify()
948 Если (CueToModify->IsLoopRegion())
950   Вызывает SetIsPreviewingLoopRegion(0.0, -1.0, false)
953 Цикл — for (int32 i = 0; i < MarkersArray->CuesAndLoops.Num(); i++)
955   Если (CueToModify->CuePointID == MarkersArray->CuesAndLoops[i].CuePointID)
957     Вызывает MarkersArray->CuesAndLoops.RemoveAt(i)
961 Записывает в MarkersArray->SelectedCue значение INDEX_NONE
963 Объявляет — constexpr bool bMarkDirty = true;
964 Вызывает StrongMarkersTransformation->OnTransformationChanged.ExecuteIfBound(bMarkDirty)
966 Вызывает EndTransaction()
968 Если (TSharedPtr<SWindow> LockedFadeModeMenuWindow = CreateLoopMenuWindow.Pin())
970   Вызывает FSlateApplication::Get().RequestDestroyWindow(LockedFadeModeMenuWindow.ToSharedRef())
972 Возвращает FReply::Handled()
```

<a id="sym-185301"></a>

## FWaveformTransformationMarkerRenderer::ShowConvertToLoopAtMarker::__anon7b385b450402

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 979 · function

```
FWaveformTransformationMarkerRenderer::ShowConvertToLoopAtMarker::__anon7b385b450402(float DeltaTime)
```

Лямбда AST · строки 979–999

```
978 Захват лямбды — [this, InCreateLoopMenuWindow = CreateLoopMenuWindow, LocalCursorPosition, LocalWindowMaxPosition]
980 Если (TSharedPtr<SWindow> LockedLoopMenuWindow = InCreateLoopMenuWindow.Pin())
982   Объявляет — const FVector2D WindowSize = LockedLoopMenuWindow->GetSizeInScreen();
984   Если (WindowSize.X > 0.0 && LocalCursorPosition.X + WindowSize.X > LocalWindowMaxPosition.X)
986     Вызывает check(WindowSize.Y > 0.0)
988     Объявляет — const double XPosition = FMath::Max(0.0, LocalCursorPosition.X - WindowSize.X);
989     Вызывает LockedLoopMenuWindow->MoveWindowTo(FVector2D(XPosition, LocalCursorPosition.Y))
992   Объявляет — const FVector2D SizeScalar(1.1f, 0.8f);
993   Объявляет — FVector2D ComputedSize = LockedLoopMenuWindow->ComputeWindowSizeForContent(LockedLoopMenuWindow->GetContent()->GetDesiredSize());
994   Обновляет ComputedSize операцией *= с SizeScalar
995   Вызывает LockedLoopMenuWindow->Resize(ComputedSize)
998 Возвращает false
```

<a id="sym-185302"></a>

## FWaveformTransformationMarkerRenderer::ShowConvertToLoopAtMarker::__anon7b385b450502

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 1006 · function

```
FWaveformTransformationMarkerRenderer::ShowConvertToLoopAtMarker::__anon7b385b450502(bool isActive)
```

Лямбда AST · строки 1006–1014

```
1005 Захват лямбды — [InCreateLoopMenuWindow = CreateLoopMenuWindow]
1007 Если (!isActive)
1009   Если (TSharedPtr<SWindow> LockedLoopMenuWindow = InCreateLoopMenuWindow.Pin())
1011     Вызывает FSlateApplication::Get().RequestDestroyWindow(LockedLoopMenuWindow.ToSharedRef())
```

<a id="sym-185303"></a>

## FWaveformTransformationMarkerRenderer::ShowConvertToLoopAtMarker::__anon7b385b450602

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 1019 · function

```
FWaveformTransformationMarkerRenderer::ShowConvertToLoopAtMarker::__anon7b385b450602(const FFocusEvent& FocusEvent, const FWeakWidgetPath& WeakWidgetPath , const TSharedPtr<SWidget>& OldWidget, const FWidgetPath& WidgetPath, const TSharedPtr<SWidget>& NewWidget)
```

Лямбда AST · строки 1019–1030

```
1017 Захват лямбды — [this]
1020 Если (CreateLoopMenuWindow != nullptr && CreateLoopMenuWindow.IsValid())
1022   Если (TSharedPtr<SWindow> LockedLoopMenuWindow = CreateLoopMenuWindow.Pin())
1024     Если (OldWidget && !OldWidget->IsHovered() && LockedLoopMenuWindow == OldWidget)
1026       Вызывает FSlateApplication::Get().RequestDestroyWindow(LockedLoopMenuWindow.ToSharedRef())
```

<a id="sym-185304"></a>

## FWaveformTransformationMarkerRenderer::FMarkerInInteractionRange::SetMarkerInInteractionRange

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 1033 · function

```
void FWaveformTransformationMarkerRenderer::FMarkerInInteractionRange::SetMarkerInInteractionRange(FSoundWaveCuePoint * InMarkerPtr,const bool InIsLoopRegionEndMarker,int64 GrabXOffset)
```

Границы Ctags · строки 1033–1038

```
1035 Записывает в MarkerPtr значение InMarkerPtr
1036 Записывает в IsLoopRegionEndMarker значение InIsLoopRegionEndMarker
1037 Записывает в GrabOffset значение GrabXOffset
```

<a id="sym-185305"></a>

## FWaveformTransformationMarkerRenderer::FMarkerInInteractionRange::SetMarkerPosition

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.cpp, строка 1040 · function

```
void FWaveformTransformationMarkerRenderer::FMarkerInInteractionRange::SetMarkerPosition(const float InPosition,bool bIsLeft)
```

Границы Ctags · строки 1040–1064

```
1042 Вызывает check(MarkerPtr)
1044 Если (IsLoopRegionEndMarker)
1047   Если (bIsLeft)
1049     Объявляет — int64 MoveDifference = MarkerPtr->FramePosition - static_cast<int64>(InPosition);
1050     Объявляет — int64 NewFrameLength = FMath::Max(MinLoopSize, MarkerPtr->FrameLength + MoveDifference);
1052     Записывает в MarkerPtr->FramePosition значение static_cast<int64>(InPosition)
1053     Записывает в MarkerPtr->FrameLength значение NewFrameLength
1055   Иначе
1057     Записывает в MarkerPtr->FrameLength значение FMath::Max(static_cast<int64>(InPosition), MarkerPtr->FramePosition + MinLoopSize) - MarkerPtr->FramePosition
1060 Иначе
1062   Записывает в MarkerPtr->FramePosition значение FMath::Max(0, static_cast<int64>(InPosition) - GrabOffset)
```

<a id="sym-185306"></a>

## FWaveformTransformationMarkerRenderer::FWaveformTransformationMarkerRenderer

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 14 · prototype

```
FWaveformTransformationMarkerRenderer::FWaveformTransformationMarkerRenderer()
```

[Разбор связанной реализации](symbols-0186.md#sym-185273)

<a id="sym-185307"></a>

## FWaveformTransformationMarkerRenderer::~FWaveformTransformationMarkerRenderer

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 15 · prototype

```
FWaveformTransformationMarkerRenderer::~FWaveformTransformationMarkerRenderer()
```

[Разбор связанной реализации](symbols-0186.md#sym-185275)

<a id="sym-185308"></a>

## FWaveformTransformationMarkerRenderer::OnPaint

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 17 · prototype

```
int32 FWaveformTransformationMarkerRenderer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185276)

<a id="sym-185309"></a>

## FWaveformTransformationMarkerRenderer::Tick

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 18 · prototype

```
void FWaveformTransformationMarkerRenderer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185279)

<a id="sym-185310"></a>

## FWaveformTransformationMarkerRenderer::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 19 · prototype

```
FReply FWaveformTransformationMarkerRenderer::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185280)

<a id="sym-185311"></a>

## FWaveformTransformationMarkerRenderer::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 20 · prototype

```
FReply FWaveformTransformationMarkerRenderer::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185281)

<a id="sym-185312"></a>

## FWaveformTransformationMarkerRenderer::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 21 · prototype

```
FReply FWaveformTransformationMarkerRenderer::OnMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185282)

<a id="sym-185313"></a>

## FWaveformTransformationMarkerRenderer::OnCursorQuery

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 22 · prototype

```
FCursorReply FWaveformTransformationMarkerRenderer::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185283)

<a id="sym-185314"></a>

## FWaveformTransformationMarkerRenderer::OnKeyUp

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 23 · prototype

```
FReply FWaveformTransformationMarkerRenderer::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185284)

<a id="sym-185315"></a>

## FWaveformTransformationMarkerRenderer::SetWaveformTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 25 · prototype

```
void FWaveformTransformationMarkerRenderer::SetWaveformTransformation(TObjectPtr<UWaveformTransformationBase> InTransformation)
```

[Разбор связанной реализации](symbols-0186.md#sym-185278)

<a id="sym-185316"></a>

## FWaveformTransformationMarkerRenderer::DrawMarkerHandles

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 28 · prototype

```
int32 FWaveformTransformationMarkerRenderer::DrawMarkerHandles(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185277)

<a id="sym-185317"></a>

## FWaveformTransformationMarkerRenderer::ApplyWidgetSettings

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 30 · prototype

```
void FWaveformTransformationMarkerRenderer::ApplyWidgetSettings(const UWaveformTransformationsWidgetsSettings * Settings)
```

[Разбор связанной реализации](symbols-0186.md#sym-185285)

<a id="sym-185318"></a>

## FWaveformTransformationMarkerRenderer::SetLoopColors

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 32 · prototype

```
void FWaveformTransformationMarkerRenderer::SetLoopColors(const TArray<FLinearColor> & InColors)
```

[Разбор связанной реализации](symbols-0186.md#sym-185286)

<a id="sym-185319"></a>

## FWaveformTransformationMarkerRenderer::IsPositionInInteractionRange

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 34 · prototype

```
bool FWaveformTransformationMarkerRenderer::IsPositionInInteractionRange(const int64 InFramePosition,const FVector2D & InLocalCursorPosition,const FGeometry & WidgetGeometry) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185287)

<a id="sym-185320"></a>

## FWaveformTransformationMarkerRenderer::IsPositionInLoopArea

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 35 · prototype

```
bool FWaveformTransformationMarkerRenderer::IsPositionInLoopArea(const FVector2D & InLocalCursorPosition,const FGeometry & WidgetGeometry,const FSoundWaveCuePoint * CueMarker,bool IncludeHandleArea=true) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185288)

<a id="sym-185321"></a>

## FWaveformTransformationMarkerRenderer::IsPositionInLoopHandleArea

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 36 · prototype

```
bool FWaveformTransformationMarkerRenderer::IsPositionInLoopHandleArea(const FVector2D & InLocalCursorPosition,const FGeometry & WidgetGeometry,const FSoundWaveCuePoint & CueMarker,bool IsLeftHandle) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185289)

<a id="sym-185322"></a>

## FWaveformTransformationMarkerRenderer::SetMarkerInInteractionRange

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 37 · prototype

```
bool FWaveformTransformationMarkerRenderer::SetMarkerInInteractionRange(const FVector2D & InLocalCursorPosition,const FGeometry & WidgetGeometry)
```

[Разбор связанной реализации](symbols-0186.md#sym-185290)

<a id="sym-185323"></a>

## FWaveformTransformationMarkerRenderer::SelectLoopArea

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 38 · prototype

```
bool FWaveformTransformationMarkerRenderer::SelectLoopArea(const FVector2D & InLocalCursorPosition,const FGeometry & WidgetGeometry)
```

[Разбор связанной реализации](symbols-0186.md#sym-185291)

<a id="sym-185324"></a>

## FWaveformTransformationMarkerRenderer::SetActiveLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 39 · prototype

```
void FWaveformTransformationMarkerRenderer::SetActiveLoopRegion(int32 CuePointID)
```

[Разбор связанной реализации](symbols-0186.md#sym-185292)

<a id="sym-185325"></a>

## FWaveformTransformationMarkerRenderer::PreviewSelectedLoop

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 40 · prototype

```
void FWaveformTransformationMarkerRenderer::PreviewSelectedLoop()
```

[Разбор связанной реализации](symbols-0186.md#sym-185293)

<a id="sym-185326"></a>

## FWaveformTransformationMarkerRenderer::SetIsPreviewingLoopRegion

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 41 · prototype

```
void FWaveformTransformationMarkerRenderer::SetIsPreviewingLoopRegion(double InStartTime,double InEndTime,bool bIsPreviewing)
```

[Разбор связанной реализации](symbols-0186.md#sym-185294)

<a id="sym-185327"></a>

## FWaveformTransformationMarkerRenderer::GetLocalCursorPosition

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 42 · prototype

```
FVector2D FWaveformTransformationMarkerRenderer::GetLocalCursorPosition(const FPointerEvent & MouseEvent,const FGeometry & EventGeometry)
```

[Разбор связанной реализации](symbols-0186.md#sym-185295)

<a id="sym-185328"></a>

## FWaveformTransformationMarkerRenderer::FMarkerInInteractionRange::SetMarkerInInteractionRange

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 60 · prototype

```
void FWaveformTransformationMarkerRenderer::FMarkerInInteractionRange::SetMarkerInInteractionRange(FSoundWaveCuePoint * InMarkerPtr,const bool InIsLoopRegionEndMarker=false,int64 GrabXOffset=0)
```

[Разбор связанной реализации](symbols-0186.md#sym-185304)

<a id="sym-185329"></a>

## FWaveformTransformationMarkerRenderer::FMarkerInInteractionRange::GetMarker

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 61 · function

```
FSoundWaveCuePoint * FWaveformTransformationMarkerRenderer::FMarkerInInteractionRange::GetMarker() const
```

AST · строки 61–61

```
61 Возвращает MarkerPtr
```

<a id="sym-185330"></a>

## FWaveformTransformationMarkerRenderer::FMarkerInInteractionRange::SetMarkerPosition

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 62 · prototype

```
void FWaveformTransformationMarkerRenderer::FMarkerInInteractionRange::SetMarkerPosition(const float InPosition,bool bIsLeft)
```

[Разбор связанной реализации](symbols-0186.md#sym-185305)

<a id="sym-185331"></a>

## FWaveformTransformationMarkerRenderer::FMarkerInInteractionRange::SetMinLoopSize

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 63 · function

```
void FWaveformTransformationMarkerRenderer::FMarkerInInteractionRange::SetMinLoopSize(int64 value)
```

AST · строки 63–63

```
63 Записывает в MinLoopSize значение FMath::Max(UWaveCueArray::MinLoopSize, value)
```

<a id="sym-185332"></a>

## FWaveformTransformationMarkerRenderer::FMarkerInInteractionRange::GetMinLoopSize

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 64 · function

```
const int64 FWaveformTransformationMarkerRenderer::FMarkerInInteractionRange::GetMinLoopSize() const
```

AST · строки 64–64

```
64 Возвращает MinLoopSize
```

<a id="sym-185333"></a>

## FWaveformTransformationMarkerRenderer::EvaluateInteractionTypeFromCursorPosition

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 73 · prototype

```
EMarkerInteractionType FWaveformTransformationMarkerRenderer::EvaluateInteractionTypeFromCursorPosition(const FVector2D & InLocalCursorPosition,const FGeometry & WidgetGeometry,const FKey MouseButton)
```

[Разбор связанной реализации](symbols-0186.md#sym-185296)

<a id="sym-185334"></a>

## FWaveformTransformationMarkerRenderer::SetPropertyValueDependingOnInteractionType

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 74 · prototype

```
void FWaveformTransformationMarkerRenderer::SetPropertyValueDependingOnInteractionType(const FPointerEvent & MouseEvent,const FGeometry & WidgetGeometry)
```

[Разбор связанной реализации](symbols-0186.md#sym-185297)

<a id="sym-185335"></a>

## FWaveformTransformationMarkerRenderer::ShowConvertToLoopAtMarker

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationMarkersRenderer.h, строка 76 · prototype

```
void FWaveformTransformationMarkerRenderer::ShowConvertToLoopAtMarker(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,FSoundWaveCuePoint * CueToModify)
```

[Разбор связанной реализации](symbols-0186.md#sym-185298)

<a id="sym-185336"></a>

## FWaveformTransformationRendererBase::OnPaint

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererBase.cpp, строка 11 · function

```
int32 FWaveformTransformationRendererBase::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 11–14

```
13 Возвращает LayerId
```

<a id="sym-185337"></a>

## FWaveformTransformationRendererBase::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererBase.cpp, строка 16 · function

```
FReply FWaveformTransformationRendererBase::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FReply::Unhandled()
```

<a id="sym-185338"></a>

## FWaveformTransformationRendererBase::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererBase.cpp, строка 21 · function

```
FReply FWaveformTransformationRendererBase::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FReply::Unhandled()
```

<a id="sym-185339"></a>

## FWaveformTransformationRendererBase::OnMouseButtonDoubleClick

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererBase.cpp, строка 26 · function

```
FReply FWaveformTransformationRendererBase::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FReply::Unhandled()
```

<a id="sym-185340"></a>

## FWaveformTransformationRendererBase::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererBase.cpp, строка 31 · function

```
FReply FWaveformTransformationRendererBase::OnMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FReply::Unhandled()
```

<a id="sym-185341"></a>

## FWaveformTransformationRendererBase::OnMouseWheel

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererBase.cpp, строка 36 · function

```
FReply FWaveformTransformationRendererBase::OnMouseWheel(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FReply::Unhandled()
```

<a id="sym-185342"></a>

## FWaveformTransformationRendererBase::OnCursorQuery

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererBase.cpp, строка 41 · function

```
FCursorReply FWaveformTransformationRendererBase::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат FCursorReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FCursorReply::Unhandled()
```

<a id="sym-185343"></a>

## FWaveformTransformationRendererBase::OnKeyUp

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererBase.cpp, строка 46 · function

```
FReply FWaveformTransformationRendererBase::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FReply::Unhandled()
```

<a id="sym-185344"></a>

## FWaveformTransformationRendererBase::SetTransformationWaveInfo

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererBase.cpp, строка 51 · function

```
void FWaveformTransformationRendererBase::SetTransformationWaveInfo(const FWaveformTransformationRenderInfo & InWaveInfo)
```

Выполняет присваивание TransformationWaveInfo из InWaveInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в TransformationWaveInfo значение InWaveInfo
```

<a id="sym-185345"></a>

## FWaveformTransformationRendererBase::SetPropertyHandles

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererBase.cpp, строка 56 · function

```
void FWaveformTransformationRendererBase::SetPropertyHandles(const TArray<TSharedRef<IPropertyHandle>> & InPropertyHandles)
```

AST с фрагментами · строки 56–61

```
58 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CachedPropertyHandles = InPropertyHandles;
60 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-185346"></a>

## FWaveformTransformationRendererBase::GetPropertyHandle

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererBase.cpp, строка 63 · function

```
TSharedPtr<IPropertyHandle> FWaveformTransformationRendererBase::GetPropertyHandle(const FName & PropertyName) const
```

AST с фрагментами · строки 63–80

```
65 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<IPropertyHandle> HandlePtr = nullptr;
68 Перебор — for (const TSharedRef<IPropertyHandle>& PropertyHandle : CachedPropertyHandles)
70   Если (PropertyHandle.Get().GetProperty()->GetFName() == PropertyName)
72     Вызывает check(PropertyHandle.Get().IsValidHandle())
73     Возвращает PropertyHandle
77 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS check(HandlePtr)
79 Возвращает HandlePtr
```

<a id="sym-185347"></a>

## FWaveformTransformationRendererBase::BeginTransaction

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererBase.cpp, строка 82 · function

```
int32 FWaveformTransformationRendererBase::BeginTransaction(const TCHAR * TransactionContext,const FText & Description,UObject * PrimaryObject)
```

AST · строки 82–90

```
84 Если (GEditor && GEditor->Trans)
86   Возвращает GEditor->BeginTransaction(TransactionContext, Description, PrimaryObject)
89 Возвращает INDEX_NONE
```

<a id="sym-185348"></a>

## FWaveformTransformationRendererBase::EndTransaction

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererBase.cpp, строка 92 · function

```
int32 FWaveformTransformationRendererBase::EndTransaction()
```

Возвращает результат GEditor->EndTransaction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает GEditor->EndTransaction()
```

<a id="sym-185349"></a>

## FWaveformTransformationRendererMapper::Get

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererMapper.cpp, строка 5 · function

```
FWaveformTransformationRendererMapper & FWaveformTransformationRendererMapper::Get()
```

Границы Ctags · строки 5–9

```
7 Вызывает check(Instance)
8 Возвращает *Instance
```

<a id="sym-185350"></a>

## FWaveformTransformationRendererMapper::Init

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererMapper.cpp, строка 11 · function

```
void FWaveformTransformationRendererMapper::Init()
```

AST · строки 11–17

```
13 Если (Instance == nullptr)
15   Записывает в Instance значение MakeUnique<FWaveformTransformationRendererMapper>()
```

<a id="sym-185351"></a>

## FWaveformTransformationRendererMapper::UnregisterRenderer

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererMapper.cpp, строка 19 · function

```
void FWaveformTransformationRendererMapper::UnregisterRenderer(const UClass * SupportedTransformation)
```

AST с фрагментами · строки 19–23

```
21 Вызывает check(Instance) Instance->TransformationsTypeMap.FindAndRemoveChecked(SupportedTransformation)
```

<a id="sym-185352"></a>

## FWaveformTransformationRendererMapper::GetRenderer

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationRendererMapper.cpp, строка 25 · function

```
FWaveformTransformRendererInstantiator * FWaveformTransformationRendererMapper::GetRenderer(const UClass * WaveformTransformationClass)
```

AST с фрагментами · строки 25–29

```
27 Вызывает check(Instance)
28 Возвращает Instance->TransformationsTypeMap.Find(WaveformTransformationClass)
```

<a id="sym-185353"></a>

## FWaveformTransformationTrimFadeRenderer::Tick

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationTrimFadeRenderer.cpp, строка 14 · function

```
void FWaveformTransformationTrimFadeRenderer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 14–52

```
16 Вызывает check(TransformationWaveInfo.NumChannels > 0)
17 Вызывает check(StrongFade)
18 Вызывает check(StrongTrimFade)
20 Объявляет — const float NumFrames = TransformationWaveInfo.TotalNumSamples / TransformationWaveInfo.NumChannels;
22 Вызывает check(NumFrames > 0)
23 Записывает в PixelsPerFrame значение FMath::Max(AllottedGeometry.GetLocalSize().X / NumFrames, 0.0)
25 Объявляет — const int32 NumFadeRegions = StrongFade->GetFadeRegionsNum();
26 Если (NumFadeRegions != FadeRegions.Num())
28   Вызывает FadeRegions.SetNum(NumFadeRegions)
31 Вызывает check(NumFadeRegions == FadeRegions.Num())
33 Цикл — for (int32 Index = 0; Index < NumFadeRegions; Index++)
35   Вызывает check(StrongFade->GetFadeRegions()[Index].FadeIn)
36   Вызывает check(StrongFade->GetFadeRegions()[Index].FadeOut)
38   Объявляет — const double FirstFrame = FMath::Clamp((StrongTrimFade->StartTime * TransformationWaveInfo.SampleRate), 0.f, NumFrames);
39   Объявляет — const double EndFrame = FMath::Clamp((StrongTrimFade->EndTime * TransformationWaveInfo.SampleRate), FirstFrame, NumFrames);
41   Записывает в FadeRegions[Index].FadeInStartX значение static_cast<uint32>(FMath::Clamp((FirstFrame * PixelsPerFrame), 0, UINT32_MAX))
42   Записывает в FadeRegions[Index].FadeOutEndX значение static_cast<uint32>(FMath::Clamp((EndFrame * PixelsPerFrame), 0, UINT32_MAX))
43   Записывает в FadeRegions[Index].FadeInEndX значение static_cast<uint32>(FMath::Clamp(StrongFade->GetFadeRegions()[Index].FadeIn->Duration * TransformationWaveInfo.SampleRate * PixelsPerFrame + FadeRegions[Index].FadeInStartX, 0, UINT32_MAX))
44   Записывает в FadeRegions[Index].FadeOutStartX значение static_cast<uint32>(FMath::Clamp(FadeRegions[Index].FadeOutEndX - (StrongFade->GetFadeRegions()[Index].FadeOut->Duration * TransformationWaveInfo.SampleRate * PixelsPerFrame), 0, UINT32_MAX))
47 Объявляет — FVector2D MouseAbsolutePosition = UWidgetLayoutLibrary::GetMousePositionOnPlatform();
48 Записывает в MousePosition значение AllottedGeometry.AbsoluteToLocal(MouseAbsolutePosition)
50 Вызывает GenerateFadeCurves(AllottedGeometry)
51 Вызывает UpdateInteractionRange(AllottedGeometry)
```

<a id="sym-185354"></a>

## FWaveformTransformationTrimFadeRenderer::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationTrimFadeRenderer.cpp, строка 54 · function

```
FReply FWaveformTransformationTrimFadeRenderer::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 54–65

```
56 Вызывает check(StrongTrimFade)
57 Объявляет — FReply Reply = FWaveformTransformationFadeRenderer::OnMouseButtonDown(OwnerWidget, MyGeometry, MouseEvent);
59 Если (FadeInteractionTypeAndIndex.Key != EFadeInteractionType::None)
61   Вызывает StrongTrimFade->Modify()
64 Возвращает Reply
```

<a id="sym-185355"></a>

## FWaveformTransformationTrimFadeRenderer::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationTrimFadeRenderer.cpp, строка 67 · function

```
FReply FWaveformTransformationTrimFadeRenderer::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 67–88

```
69 Вызывает check(StrongTrimFade)
71 Если (FadeInteractionTypeAndIndex.Key != EFadeInteractionType::None)
73   Вызывает SetPropertyValueDependingOnInteractionType(MouseEvent, MyGeometry)
75   Если (TransactionResult != INDEX_NONE)
77     Вызывает EndTransaction()
78     Записывает в TransactionResult значение INDEX_NONE
81   Записывает в FadeInteractionTypeAndIndex.Key значение EFadeInteractionType::None
82   Записывает в FadeInteractionTypeAndIndex.Value значение 0
84   Возвращает FReply::Handled().ReleaseMouseCapture()
87 Возвращает FReply::Unhandled()
```

<a id="sym-185356"></a>

## FWaveformTransformationTrimFadeRenderer::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationTrimFadeRenderer.cpp, строка 90 · function

```
FReply FWaveformTransformationTrimFadeRenderer::OnMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 90–101

```
92 Вызывает check(StrongTrimFade)
93 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && FadeInteractionTypeAndIndex.Key != EFadeInteractionType::None)
95   Вызывает SetPropertyValueDependingOnInteractionType(MouseEvent, MyGeometry, EPropertyChangeType::Interactive)
97   Возвращает FReply::Handled().CaptureMouse(OwnerWidget.AsShared())
100 Возвращает FReply::Unhandled()
```

<a id="sym-185357"></a>

## FWaveformTransformationTrimFadeRenderer::SetWaveformTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationTrimFadeRenderer.cpp, строка 103 · function

```
void FWaveformTransformationTrimFadeRenderer::SetWaveformTransformation(TObjectPtr<UWaveformTransformationBase> InTransformation)
```

AST · строки 103–118

```
105 Записывает в StrongTrimFade значение TStrongObjectPtr<UWaveformTransformationTrimFade>(CastChecked<UWaveformTransformationTrimFade>(InTransformation.Get()))
106 Вызывает check(StrongTrimFade->FadeTransformation)
108 Вызывает FWaveformTransformationFadeRenderer::SetWaveformTransformation(StrongTrimFade->FadeTransformation)
110 Объявляет — TWeakObjectPtr<UWaveformTransformationTrimFade> InWeakTrimFade = StrongTrimFade.Get();
111 Вызывает OnFadeModeChanged.BindLambda([InWeakTrimFade]() { if (TStrongObjectPtr<UWaveformTransformationTrimFade> PinnedTrimFade = InWeakTrimFade.Pin()) { PinnedTrimFade->PostEditChange(); } })
```

<a id="sym-185358"></a>

## FWaveformTransformationTrimFadeRenderer::SetWaveformTransformation::__anon4736361c0102

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationTrimFadeRenderer.cpp, строка 112 · function

```
FWaveformTransformationTrimFadeRenderer::SetWaveformTransformation::__anon4736361c0102()
```

Лямбда AST · строки 112–117

```
111 Захват лямбды — [InWeakTrimFade]
113 Если (TStrongObjectPtr<UWaveformTransformationTrimFade> PinnedTrimFade = InWeakTrimFade.Pin())
115   Вызывает PinnedTrimFade->PostEditChange()
```

<a id="sym-185359"></a>

## FWaveformTransformationTrimFadeRenderer::SetPropertyValueDependingOnInteractionType

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationTrimFadeRenderer.cpp, строка 120 · function

```
void FWaveformTransformationTrimFadeRenderer::SetPropertyValueDependingOnInteractionType(const FPointerEvent & MouseEvent,const FGeometry & WidgetGeometry,const EPropertyChangeType::Type ChangeType)
```

AST · строки 120–191

```
122 Вызывает check(StrongFade)
123 Вызывает check(StrongTrimFade)
124 Вызывает check(PixelsPerFrame > 0.0)
125 Вызывает check(StrongFade->GetSampleRate() > 0)
126 Вызывает check(WidgetGeometry.GetLocalSize().X > 0.f)
127 Объявляет — const FVector2D LocalCursorPosition = GetLocalCursorPosition(MouseEvent, WidgetGeometry);
128 Объявляет — const float LocalCursorXRatio = FMath::Clamp(LocalCursorPosition.X / WidgetGeometry.GetLocalSize().X, 0.f, 1.f);
129 Объявляет — const double SelectedTime = ConvertXRatioToTime(LocalCursorXRatio);
130 Объявляет — const float NumFrames = TransformationWaveInfo.TotalNumSamples / TransformationWaveInfo.NumChannels;
131 Объявляет — const float MaxDuration = NumFrames / StrongFade->GetSampleRate();
133 Если (StrongFade->GetFadeRegions().IsValidIndex(FadeInteractionTypeAndIndex.Value))
135   Вызывает check(StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeIn)
136   Вызывает check(StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeOut)
138   Объявляет — FProperty* Property = nullptr;
140   Выбор ветви — switch (FadeInteractionTypeAndIndex.Key)
142     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::None
143       Выходит из ближайшего цикла или switch — break;
144     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeInStart
146       Записывает в StrongTrimFade->StartTime значение FMath::Min(SelectedTime, StrongTrimFade->EndTime)
147       Записывает в Property значение UWaveformTransformationTrimFade::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UWaveformTransformationTrimFade, StartTime))
149       Выходит из ближайшего цикла или switch — break;
151     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeInEnd
153       Объявляет — float StartFadeDurationValue = 0;
154       Записывает в StartFadeDurationValue значение FMath::Clamp(SelectedTime - (FadeRegions[FadeInteractionTypeAndIndex.Value].FadeInStartX / PixelsPerFrame) / StrongFade->GetSampleRate(), 0.f, MaxDuration)
155       Записывает в StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeIn->Duration значение StartFadeDurationValue
156       Записывает в Property значение UWaveformTransformationTrimFade::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UWaveformTransformationTrimFade, FadeTransformation))
158       Выходит из ближайшего цикла или switch — break;
160     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeOutStart
162       Объявляет — float EndFadeDurationValue = 0;
163       Объявляет — const float diff = ((FadeRegions[FadeInteractionTypeAndIndex.Value].FadeOutEndX / PixelsPerFrame) / StrongFade->GetSampleRate()) - SelectedTime;
164       Записывает в EndFadeDurationValue значение FMath::Clamp(diff, 0.f, MaxDuration)
165       Записывает в StrongFade->GetFadeRegions()[FadeInteractionTypeAndIndex.Value].FadeOut->Duration значение EndFadeDurationValue
166       Записывает в Property значение UWaveformTransformationTrimFade::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UWaveformTransformationTrimFade, FadeTransformation))
168       Выходит из ближайшего цикла или switch — break;
170     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::ScrubbingFadeOutEnd
172       Записывает в StrongTrimFade->EndTime значение FMath::Max(SelectedTime, StrongTrimFade->StartTime)
173       Записывает в Property значение UWaveformTransformationTrimFade::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UWaveformTransformationTrimFade, EndTime))
175       Выходит из ближайшего цикла или switch — break;
177     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::RightClickFadeIn
178     Ветка FWaveformTransformationFadeRenderer::EFadeInteractionType::RightClickFadeOut
179       Вызывает ShowSelectFadeModeMenuAtCursor(WidgetGeometry, MouseEvent)
180       Выходит из ближайшего цикла или switch — break;
181     Ветка default
182       Выходит из ближайшего цикла или switch — break;
185   Если (Property)
187     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, ChangeType);
188     Вызывает StrongTrimFade->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-185360"></a>

## FWaveformTransformationTrimFadeRenderer::Tick

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationTrimFadeRenderer.h, строка 15 · prototype

```
void FWaveformTransformationTrimFadeRenderer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185353)

<a id="sym-185361"></a>

## FWaveformTransformationTrimFadeRenderer::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationTrimFadeRenderer.h, строка 16 · prototype

```
FReply FWaveformTransformationTrimFadeRenderer::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185354)

<a id="sym-185362"></a>

## FWaveformTransformationTrimFadeRenderer::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationTrimFadeRenderer.h, строка 17 · prototype

```
FReply FWaveformTransformationTrimFadeRenderer::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185355)

<a id="sym-185363"></a>

## FWaveformTransformationTrimFadeRenderer::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationTrimFadeRenderer.h, строка 18 · prototype

```
FReply FWaveformTransformationTrimFadeRenderer::OnMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185356)

<a id="sym-185364"></a>

## FWaveformTransformationTrimFadeRenderer::SetWaveformTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationTrimFadeRenderer.h, строка 20 · prototype

```
void FWaveformTransformationTrimFadeRenderer::SetWaveformTransformation(TObjectPtr<UWaveformTransformationBase> InTransformation)
```

[Разбор связанной реализации](symbols-0186.md#sym-185357)

<a id="sym-185365"></a>

## FWaveformTransformationTrimFadeRenderer::SetPropertyValueDependingOnInteractionType

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationTrimFadeRenderer.h, строка 24 · prototype

```
void FWaveformTransformationTrimFadeRenderer::SetPropertyValueDependingOnInteractionType(const FPointerEvent & MouseEvent,const FGeometry & WidgetGeometry,const EPropertyChangeType::Type ChangeType=EPropertyChangeType::ValueSet)
```

[Разбор связанной реализации](symbols-0186.md#sym-185359)

<a id="sym-185366"></a>

## FWaveformTransformationsWidgetsModule::StartupModule

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsModule.cpp, строка 15 · function

```
void FWaveformTransformationsWidgetsModule::StartupModule()
```

AST · строки 15–21

```
17 Объявляет — FWaveformTransformationRendererMapper& RendererMapper = FWaveformTransformationRendererMapper::Get();
18 Вызывает RendererMapper.RegisterRenderer<FWaveformTransformationFadeRenderer>(UWaveformTransformationFade::StaticClass())
19 Вызывает RendererMapper.RegisterRenderer<FWaveformTransformationTrimFadeRenderer>(UWaveformTransformationTrimFade::StaticClass())
20 Вызывает RendererMapper.RegisterRenderer<FWaveformTransformationMarkerRenderer>(UWaveformTransformationMarkers::StaticClass())
```

<a id="sym-185367"></a>

## FWaveformTransformationsWidgetsModule::ShutdownModule

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsModule.cpp, строка 23 · function

```
void FWaveformTransformationsWidgetsModule::ShutdownModule()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-185368"></a>

## UWaveformTransformationsWidgetsSettings::UWaveformTransformationsWidgetsSettings

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsSettings.cpp, строка 7 · function

```
UWaveformTransformationsWidgetsSettings::UWaveformTransformationsWidgetsSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–14

```
8 Инициализирует — : Super(ObjectInitializer) , MarkerColor(WaveformTransformationWidgetSharedDefaults::DefaultMarkerColor) , LoopColors(WaveformTransformationWidgetSharedDefaults::DefaultLoopColors) , LabelTextColor(WaveformTransformationWidgetSharedDefaults::DefaultLabelTextColor) , LabelFontSize(WaveformTransformationWidgetSharedDefaults::DefaultLabelFontSize)
13 Пустое тело функции.
```

<a id="sym-185369"></a>

## UWaveformTransformationsWidgetsSettings::GetCategoryName

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsSettings.cpp, строка 16 · function

```
FName UWaveformTransformationsWidgetsSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает TEXT("Plugins")
```

<a id="sym-185370"></a>

## UWaveformTransformationsWidgetsSettings::GetSectionName

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsSettings.cpp, строка 21 · function

```
FName UWaveformTransformationsWidgetsSettings::GetSectionName() const
```

Возвращает результат TEXT с аргументами "Waveform Transformations Display". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает TEXT("Waveform Transformations Display")
```

<a id="sym-185371"></a>

## UWaveformTransformationsWidgetsSettings::GetSectionText

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsSettings.cpp, строка 27 · function

```
FText UWaveformTransformationsWidgetsSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "WaveformTransformationsDisplay", "WaveformTransformationsDisplaySettingsSection", "Waveform Transformations Display". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает NSLOCTEXT("WaveformTransformationsDisplay", "WaveformTransformationsDisplaySettingsSection", "Waveform Transformations Display")
```

<a id="sym-185372"></a>

## UWaveformTransformationsWidgetsSettings::PostEditChangeProperty

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsSettings.cpp, строка 32 · function

```
void UWaveformTransformationsWidgetsSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 32–40

```
34 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
36 Если (PropertyChangedEvent.Property != nullptr)
38   Вызывает SettingsChangedDelegate.Broadcast(PropertyChangedEvent.GetPropertyName(), this)
```

<a id="sym-185373"></a>

## UWaveformTransformationsWidgetsSettings::PostEditUndo

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsSettings.cpp, строка 42 · function

```
void UWaveformTransformationsWidgetsSettings::PostEditUndo()
```

AST · строки 42–47

```
44 Вызывает Super::PostEditUndo()
46 Вызывает SettingsChangedDelegate.Broadcast(NAME_None, this)
```

<a id="sym-185374"></a>

## UWaveformTransformationsWidgetsSettings::OnSettingChanged

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsSettings.cpp, строка 49 · function

```
FOnWaveformTransformationsWidgetsSettingsChanged & UWaveformTransformationsWidgetsSettings::OnSettingChanged()
```

Границы Ctags · строки 49–52

```
51 Возвращает SettingsChangedDelegate
```

<a id="sym-185375"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsSettings.h, строка 9 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnWaveformTransformationsWidgetsSettingsChanged,const FName &,const UWaveformTransformationsWidgetsSettings *)
```

Явное объявление · строки 9–9

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWaveformTransformationsWidgetsSettingsChanged,const FName &,const UWaveformTransformationsWidgetsSettings *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-185376"></a>

## UWaveformTransformationsWidgetsSettings::UWaveformTransformationsWidgetsSettings

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsSettings.h, строка 27 · prototype

```
UWaveformTransformationsWidgetsSettings::UWaveformTransformationsWidgetsSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0186.md#sym-185368)

<a id="sym-185377"></a>

## UWaveformTransformationsWidgetsSettings::GetCategoryName

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsSettings.h, строка 30 · prototype

```
FName UWaveformTransformationsWidgetsSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185369)

Комментарий исходника

```
~ Begin UDeveloperSettings interface
```

<a id="sym-185378"></a>

## UWaveformTransformationsWidgetsSettings::GetSectionName

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsSettings.h, строка 32 · prototype

```
FName UWaveformTransformationsWidgetsSettings::GetSectionName() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185370)

<a id="sym-185379"></a>

## UWaveformTransformationsWidgetsSettings::GetSectionText

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsSettings.h, строка 35 · prototype

```
FText UWaveformTransformationsWidgetsSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185371)

<a id="sym-185380"></a>

## UWaveformTransformationsWidgetsSettings::PostEditChangeProperty

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsSettings.h, строка 37 · prototype

```
void UWaveformTransformationsWidgetsSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185372)

<a id="sym-185381"></a>

## UWaveformTransformationsWidgetsSettings::PostEditUndo

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsSettings.h, строка 38 · prototype

```
void UWaveformTransformationsWidgetsSettings::PostEditUndo()
```

[Разбор связанной реализации](symbols-0186.md#sym-185373)

<a id="sym-185382"></a>

## UWaveformTransformationsWidgetsSettings::OnSettingChanged

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Private/WaveformTransformationsWidgetsSettings.h, строка 41 · prototype

```
FOnWaveformTransformationsWidgetsSettingsChanged & UWaveformTransformationsWidgetsSettings::OnSettingChanged()
```

[Разбор связанной реализации](symbols-0186.md#sym-185374)

<a id="sym-185383"></a>

## IWaveformTransformationRenderer::~IWaveformTransformationRenderer

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/IWaveformTransformationRenderer.h, строка 33 · prototype

```
IWaveformTransformationRenderer::~IWaveformTransformationRenderer()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-185384"></a>

## IWaveformTransformationRenderer::OnPaint

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/IWaveformTransformationRenderer.h, строка 36 · prototype

```
int32 IWaveformTransformationRenderer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-185385"></a>

## IWaveformTransformationRenderer::Tick

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/IWaveformTransformationRenderer.h, строка 37 · prototype

```
void IWaveformTransformationRenderer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-185386"></a>

## IWaveformTransformationRenderer::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/IWaveformTransformationRenderer.h, строка 38 · prototype

```
FReply IWaveformTransformationRenderer::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-185387"></a>

## IWaveformTransformationRenderer::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/IWaveformTransformationRenderer.h, строка 39 · prototype

```
FReply IWaveformTransformationRenderer::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-185388"></a>

## IWaveformTransformationRenderer::OnMouseButtonDoubleClick

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/IWaveformTransformationRenderer.h, строка 40 · prototype

```
FReply IWaveformTransformationRenderer::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-185389"></a>

## IWaveformTransformationRenderer::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/IWaveformTransformationRenderer.h, строка 41 · prototype

```
FReply IWaveformTransformationRenderer::OnMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-185390"></a>

## IWaveformTransformationRenderer::OnMouseWheel

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/IWaveformTransformationRenderer.h, строка 42 · prototype

```
FReply IWaveformTransformationRenderer::OnMouseWheel(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-185391"></a>

## IWaveformTransformationRenderer::OnMouseEnter

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/IWaveformTransformationRenderer.h, строка 43 · prototype

```
void IWaveformTransformationRenderer::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-185392"></a>

## IWaveformTransformationRenderer::OnMouseLeave

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/IWaveformTransformationRenderer.h, строка 44 · prototype

```
void IWaveformTransformationRenderer::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-185393"></a>

## IWaveformTransformationRenderer::OnCursorQuery

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/IWaveformTransformationRenderer.h, строка 45 · prototype

```
FCursorReply IWaveformTransformationRenderer::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-185394"></a>

## IWaveformTransformationRenderer::OnKeyUp

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/IWaveformTransformationRenderer.h, строка 46 · prototype

```
FReply IWaveformTransformationRenderer::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-185395"></a>

## IWaveformTransformationRenderer::SetTransformationWaveInfo

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/IWaveformTransformationRenderer.h, строка 49 · prototype

```
void IWaveformTransformationRenderer::SetTransformationWaveInfo(const FWaveformTransformationRenderInfo & InWaveInfo)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-185396"></a>

## IWaveformTransformationRenderer::SetWaveformTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/IWaveformTransformationRenderer.h, строка 51 · prototype

```
void IWaveformTransformationRenderer::SetWaveformTransformation(TObjectPtr<UWaveformTransformationBase> InTransformation)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-185397"></a>

## IWaveformTransformationRenderer::SetPropertyHandles

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/IWaveformTransformationRenderer.h, строка 55 · prototype

```
void IWaveformTransformationRenderer::SetPropertyHandles(const TArray<TSharedRef<IPropertyHandle>> & InPropertyHandles)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-185398"></a>

## FWaveformTransformationDurationRenderer::FWaveformTransformationDurationRenderer

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationDurationRenderer.h, строка 22 · prototype

```
UE_API FWaveformTransformationDurationRenderer::FWaveformTransformationDurationRenderer(const uint32 InOriginalWaveformNumFrames)
```

[Разбор связанной реализации](symbols-0186.md#sym-185222)

<a id="sym-185399"></a>

## FWaveformTransformationDurationRenderer::OnPaint

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationDurationRenderer.h, строка 24 · prototype

```
UE_API int32 FWaveformTransformationDurationRenderer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185223)

<a id="sym-185400"></a>

## FWaveformTransformationDurationRenderer::SetOriginalWaveformFrames

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationDurationRenderer.h, строка 25 · prototype

```
UE_API void FWaveformTransformationDurationRenderer::SetOriginalWaveformFrames(const uint32 NumFrames)
```

[Разбор связанной реализации](symbols-0186.md#sym-185224)

<a id="sym-185401"></a>

## FWaveformTransformationRendererBase::FWaveformTransformationRendererBase

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 14 · prototype

```
FWaveformTransformationRendererBase::FWaveformTransformationRendererBase()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-185402"></a>

## FWaveformTransformationRendererBase::OnPaint

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 16 · prototype

```
UE_API int32 FWaveformTransformationRendererBase::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185336)

<a id="sym-185403"></a>

## FWaveformTransformationRendererBase::Tick

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 17 · function

```
void FWaveformTransformationRendererBase::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Границы Ctags · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-185404"></a>

## FWaveformTransformationRendererBase::OnMouseButtonDown

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 18 · prototype

```
UE_API FReply FWaveformTransformationRendererBase::OnMouseButtonDown(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185337)

<a id="sym-185405"></a>

## FWaveformTransformationRendererBase::OnMouseButtonUp

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 19 · prototype

```
UE_API FReply FWaveformTransformationRendererBase::OnMouseButtonUp(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185338)

<a id="sym-185406"></a>

## FWaveformTransformationRendererBase::OnMouseButtonDoubleClick

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 20 · prototype

```
UE_API FReply FWaveformTransformationRendererBase::OnMouseButtonDoubleClick(SWidget & OwnerWidget,const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185339)

<a id="sym-185407"></a>

## FWaveformTransformationRendererBase::OnMouseMove

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 21 · prototype

```
UE_API FReply FWaveformTransformationRendererBase::OnMouseMove(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185340)

<a id="sym-185408"></a>

## FWaveformTransformationRendererBase::OnMouseWheel

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 22 · prototype

```
UE_API FReply FWaveformTransformationRendererBase::OnMouseWheel(SWidget & OwnerWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185341)

<a id="sym-185409"></a>

## FWaveformTransformationRendererBase::OnMouseEnter

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 23 · function

```
void FWaveformTransformationRendererBase::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Границы Ctags · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-185410"></a>

## FWaveformTransformationRendererBase::OnMouseLeave

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 24 · function

```
void FWaveformTransformationRendererBase::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Границы Ctags · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-185411"></a>

## FWaveformTransformationRendererBase::OnCursorQuery

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 25 · prototype

```
UE_API FCursorReply FWaveformTransformationRendererBase::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185342)

<a id="sym-185412"></a>

## FWaveformTransformationRendererBase::OnKeyUp

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 26 · prototype

```
UE_API FReply FWaveformTransformationRendererBase::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185343)

<a id="sym-185413"></a>

## FWaveformTransformationRendererBase::SetTransformationWaveInfo

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 28 · prototype

```
UE_API void FWaveformTransformationRendererBase::SetTransformationWaveInfo(const FWaveformTransformationRenderInfo & InWaveInfo)
```

[Разбор связанной реализации](symbols-0186.md#sym-185344)

<a id="sym-185414"></a>

## FWaveformTransformationRendererBase::SetWaveformTransformation

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 29 · function

```
void FWaveformTransformationRendererBase::SetWaveformTransformation(TObjectPtr<UWaveformTransformationBase> InTransformation)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-185415"></a>

## FWaveformTransformationRendererBase::SetPropertyHandles

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 32 · prototype

```
UE_API void FWaveformTransformationRendererBase::SetPropertyHandles(const TArray<TSharedRef<IPropertyHandle>> & InPropertyHandles)
```

[Разбор связанной реализации](symbols-0186.md#sym-185345)

<a id="sym-185416"></a>

## FWaveformTransformationRendererBase::GetPropertyHandle

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 36 · prototype

```
UE_API TSharedPtr<IPropertyHandle> FWaveformTransformationRendererBase::GetPropertyHandle(const FName & PropertyName) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185346)

<a id="sym-185417"></a>

## FWaveformTransformationRendererBase::GetPropertyValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 40 · function

```
T FWaveformTransformationRendererBase::GetPropertyValue(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 40–46

```
42 Вызывает check(PropertyHandle.IsValid())
43 Объявляет — T OutValue;
44 Вызывает PropertyHandle->GetValue(OutValue)
45 Возвращает OutValue
```

<a id="sym-185418"></a>

## FWaveformTransformationRendererBase::SetPropertyValue

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 50 · function

```
void FWaveformTransformationRendererBase::SetPropertyValue(const FName & PropertyName,const T Value,const EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

AST · строки 50–54

```
52 Объявляет — TSharedPtr<IPropertyHandle> Handle = GetPropertyHandle(PropertyName);
53 Вызывает Handle->SetValue(Value, Flags)
```

<a id="sym-185419"></a>

## FWaveformTransformationRendererBase::BeginTransaction

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 56 · prototype

```
UE_API int32 FWaveformTransformationRendererBase::BeginTransaction(const TCHAR * TransactionContext,const FText & Description,UObject * PrimaryObject)
```

[Разбор связанной реализации](symbols-0186.md#sym-185347)

<a id="sym-185420"></a>

## FWaveformTransformationRendererBase::EndTransaction

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererBase.h, строка 57 · prototype

```
UE_API int32 FWaveformTransformationRendererBase::EndTransaction()
```

[Разбор связанной реализации](symbols-0186.md#sym-185348)

<a id="sym-185421"></a>

## FWaveformTransformationRendererMapper::Get

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererMapper.h, строка 15 · prototype

```
UE_API FWaveformTransformationRendererMapper & FWaveformTransformationRendererMapper::Get()
```

[Разбор связанной реализации](symbols-0186.md#sym-185349)

Комментарий исходника

```
Access the singleton instance for mapper
```

<a id="sym-185422"></a>

## FWaveformTransformationRendererMapper::Init

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererMapper.h, строка 16 · prototype

```
UE_API void FWaveformTransformationRendererMapper::Init()
```

[Разбор связанной реализации](symbols-0186.md#sym-185350)

<a id="sym-185423"></a>

## FWaveformTransformationRendererMapper::RegisterRenderer

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererMapper.h, строка 19 · function

```
bool FWaveformTransformationRendererMapper::RegisterRenderer(const UClass * SupportedTransformation)
```

AST с фрагментами · строки 19–29

```
21 Объявляет — FWaveformTransformRendererInstantiator Instantiator = []() { return MakeShared<ConcreteRendererType>(); };
26 Вызывает check(Instance) Instance->TransformationsTypeMap.Add(SupportedTransformation, Instantiator)
28 Возвращает true
```

<a id="sym-185424"></a>

## FWaveformTransformationRendererMapper::RegisterRenderer::__anon3bb69bde0102

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererMapper.h, строка 22 · function

```
FWaveformTransformationRendererMapper::RegisterRenderer::__anon3bb69bde0102()
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — []
23 Возвращает MakeShared<ConcreteRendererType>()
```

<a id="sym-185425"></a>

## FWaveformTransformationRendererMapper::UnregisterRenderer

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererMapper.h, строка 31 · prototype

```
UE_API void FWaveformTransformationRendererMapper::UnregisterRenderer(const UClass * SupportedTransformation)
```

[Разбор связанной реализации](symbols-0186.md#sym-185351)

<a id="sym-185426"></a>

## FWaveformTransformationRendererMapper::GetRenderer

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationRendererMapper.h, строка 33 · prototype

```
UE_API FWaveformTransformRendererInstantiator * FWaveformTransformationRendererMapper::GetRenderer(const UClass * WaveformTransformationClass)
```

[Разбор связанной реализации](symbols-0186.md#sym-185352)

<a id="sym-185427"></a>

## FWaveformTransformationsWidgetsModule::StartupModule

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationsWidgetsModule.h, строка 10 · prototype

```
void FWaveformTransformationsWidgetsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0186.md#sym-185366)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-185428"></a>

## FWaveformTransformationsWidgetsModule::ShutdownModule

Plugins/Editor/WaveformEditor/Source/WaveformTransformationsWidgets/Public/WaveformTransformationsWidgetsModule.h, строка 11 · prototype

```
void FWaveformTransformationsWidgetsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0186.md#sym-185367)

<a id="sym-185429"></a>

## UHLODBuilderCustomHLODActorSettings::UHLODBuilderCustomHLODActorSettings

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderCustomHLODActor.cpp, строка 7 · function

```
UHLODBuilderCustomHLODActorSettings::UHLODBuilderCustomHLODActorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-185430"></a>

## UHLODBuilderCustomHLODActor::UHLODBuilderCustomHLODActor

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderCustomHLODActor.cpp, строка 12 · function

```
UHLODBuilderCustomHLODActor::UHLODBuilderCustomHLODActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-185431"></a>

## UHLODBuilderCustomHLODActor::GetSettingsClass

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderCustomHLODActor.cpp, строка 17 · function

```
TSubclassOf<UHLODBuilderSettings> UHLODBuilderCustomHLODActor::GetSettingsClass() const
```

Возвращает результат UHLODBuilderCustomHLODActorSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает UHLODBuilderCustomHLODActorSettings::StaticClass()
```

<a id="sym-185432"></a>

## UHLODBuilderCustomHLODActor::Build

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderCustomHLODActor.cpp, строка 22 · function

```
TArray<UActorComponent * > UHLODBuilderCustomHLODActor::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<UActorComponent * > & InSourceComponents) const
```

AST · строки 22–25

```
24 Возвращает {}
```

<a id="sym-185433"></a>

## UHLODBuilderInstancingSettings::UHLODBuilderInstancingSettings

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderInstancing.cpp, строка 13 · function

```
UHLODBuilderInstancingSettings::UHLODBuilderInstancingSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–21

```
14 Инициализирует — : Super(ObjectInitializer) , bDisallowNanite(false) , InstanceFilteringType(EInstanceFilteringType::FilterNone) , MinimumExtent(0) , MinimumArea(0) , MinimumVolume(0)
20 Пустое тело функции.
```

<a id="sym-185434"></a>

## UHLODBuilderInstancingSettings::ComputeHLODHash

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderInstancing.cpp, строка 23 · function

```
void UHLODBuilderInstancingSettings::ComputeHLODHash(FHLODHashBuilder & InHashBuilder) const
```

AST · строки 23–48

```
26 Объявляет — FString HLODBaseKey = TEXT("5197F75BF850402EABA5D29E4D8BB1DA");
27 Вызывает InHashBuilder.HashField(HLODBaseKey, TEXT("MeshInstancingBaseKey"))
28 Вызывает InHashBuilder.HashField(bDisallowNanite, TEXT("DissallowNanite"))
30 Если (InstanceFilteringType != EInstanceFilteringType::FilterNone)
32   Вызывает InHashBuilder.HashField(InstanceFilteringType, TEXT("InstanceFilteringType"))
33   Выбор ветви — switch (InstanceFilteringType)
35     Ветка EInstanceFilteringType::FilterMinimumExtent
36       Вызывает InHashBuilder.HashField(MinimumExtent, TEXT("MinimumExtent"))
37       Выходит из ближайшего цикла или switch — break;
38     Ветка EInstanceFilteringType::FilterMinimumArea
39       Вызывает InHashBuilder.HashField(MinimumArea, TEXT("MinimumArea"))
40       Выходит из ближайшего цикла или switch — break;
41     Ветка EInstanceFilteringType::FilterMinimumVolume
42       Вызывает InHashBuilder.HashField(MinimumVolume, TEXT("MinimumVolume"))
43       Выходит из ближайшего цикла или switch — break;
44     Ветка default
45       Вызывает unimplemented()
```

<a id="sym-185435"></a>

## UHLODBuilderInstancing::UHLODBuilderInstancing

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderInstancing.cpp, строка 51 · function

```
UHLODBuilderInstancing::UHLODBuilderInstancing(const FObjectInitializer & ObjectInitializer)
```

AST · строки 51–54

```
52 Инициализирует — : Super(ObjectInitializer)
53 Пустое тело функции.
```

<a id="sym-185436"></a>

## UHLODBuilderInstancing::GetSettingsClass

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderInstancing.cpp, строка 56 · function

```
TSubclassOf<UHLODBuilderSettings> UHLODBuilderInstancing::GetSettingsClass() const
```

Возвращает результат UHLODBuilderInstancingSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает UHLODBuilderInstancingSettings::StaticClass()
```

<a id="sym-185437"></a>

## UHLODBuilderInstancing::Build

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderInstancing.cpp, строка 61 · function

```
TArray<UActorComponent * > UHLODBuilderInstancing::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<UActorComponent * > & InSourceComponents) const
```

AST · строки 61–128

```
63 Объявляет — const UHLODBuilderInstancingSettings& InstancingSettings = *CastChecked<UHLODBuilderInstancingSettings>(HLODBuilderSettings);
65 Объявляет — int32 NumInstancesTotal = 0;
66 Объявляет — int32 NumInstancesRejected = 0;
68 Объявляет — auto FilterInstances = [&InstancingSettings, &NumInstancesTotal, &NumInstancesRejected](const FBox& InInstanceBounds) { bool bPassFilter = true; switch (InstancingSettings.InstanceFilteringType) { case EInstanceFilteringType::FilterMinimumExtent: { double MaxExtent = InInstanceBounds.GetExtent().GetMax(); bPassFilter = MaxExtent >= InstancingSettings.MinimumExtent; break; } case EInstanceFilteringType::FilterMinimumArea: { FVector Extent = InInstanceBounds.GetExtent(); double Area = 8 * (Extent.X * Extent.Y + Extent.X * Extent.Z + Extent.Y * Extent.Z); bPassFilter = Area >= InstancingSettings.MinimumArea; break; } case EInstanceFilteringType::FilterMinimumVolume: { double Volume = InInstanceBounds.GetVolume(); bPassFilter = Volume >= InstancingSettings.MinimumVolume; break; } } NumInstancesTotal++; NumInstancesRejected += bPassFilter ? 0 : 1; return bPassFilter; };
101 Объявляет — TArray<UActorComponent*> HLODComponents = UHLODBuilder::BatchInstances(InSourceComponents, FilterInstances);
103 Если (NumInstancesRejected > 0)
105   Вызывает UE_LOGF(LogHLODBuilder, Log, "UHLODBuilderInstancing: Filter rejected %d out of %d instances", NumInstancesRejected, NumInstancesTotal)
109 Если (InstancingSettings.bDisallowNanite)
111   Перебор — for (UActorComponent* HLODComponent : HLODComponents)
113     Если (UStaticMeshComponent* SMComponent = Cast<UStaticMeshComponent>(HLODComponent))
115       Если (UStaticMesh* StaticMesh = SMComponent->GetStaticMesh())
117         Если (!SMComponent->bDisallowNanite && StaticMesh->HasValidNaniteData())
119           Записывает в SMComponent->bDisallowNanite значение true
120           Вызывает SMComponent->MarkRenderStateDirty()
127 Возвращает HLODComponents
```

<a id="sym-185438"></a>

## UHLODBuilderInstancing::Build::__anon83a29e270102

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderInstancing.cpp, строка 69 · function

```
UHLODBuilderInstancing::Build::__anon83a29e270102(const FBox& InInstanceBounds)
```

Лямбда AST · строки 69–99

```
68 Захват лямбды — [&InstancingSettings, &NumInstancesTotal, &NumInstancesRejected]
70 Объявляет — bool bPassFilter = true;
72 Выбор ветви — switch (InstancingSettings.InstanceFilteringType)
74   Ветка EInstanceFilteringType::FilterMinimumExtent
76     Объявляет — double MaxExtent = InInstanceBounds.GetExtent().GetMax();
77     Записывает в bPassFilter значение MaxExtent >= InstancingSettings.MinimumExtent
78     Выходит из ближайшего цикла или switch — break;
80   Ветка EInstanceFilteringType::FilterMinimumArea
82     Объявляет — FVector Extent = InInstanceBounds.GetExtent();
83     Объявляет — double Area = 8 * (Extent.X * Extent.Y + Extent.X * Extent.Z + Extent.Y * Extent.Z);
84     Записывает в bPassFilter значение Area >= InstancingSettings.MinimumArea
85     Выходит из ближайшего цикла или switch — break;
87   Ветка EInstanceFilteringType::FilterMinimumVolume
89     Объявляет — double Volume = InInstanceBounds.GetVolume();
90     Записывает в bPassFilter значение Volume >= InstancingSettings.MinimumVolume
91     Выходит из ближайшего цикла или switch — break;
95 Операция — NumInstancesTotal++
96 Обновляет NumInstancesRejected операцией += с bPassFilter ? 0 : 1
98 Возвращает bPassFilter
```

<a id="sym-185439"></a>

## UHLODBuilderMeshApproximate::UHLODBuilderMeshApproximate

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshApproximate.cpp, строка 28 · function

```
UHLODBuilderMeshApproximate::UHLODBuilderMeshApproximate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–31

```
29 Инициализирует — : Super(ObjectInitializer)
30 Пустое тело функции.
```

<a id="sym-185440"></a>

## UHLODBuilderMeshApproximateSettings::UHLODBuilderMeshApproximateSettings

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshApproximate.cpp, строка 33 · function

```
UHLODBuilderMeshApproximateSettings::UHLODBuilderMeshApproximateSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 33–42

```
34 Инициализирует — : Super(ObjectInitializer)
36 Ветка препроцессора — #if WITH_EDITORONLY_DATA
37   Если (!IsTemplate())
39     Записывает в HLODMaterial значение GEngine->DefaultHLODFlattenMaterial
```

<a id="sym-185441"></a>

## UHLODBuilderMeshApproximateSettings::ComputeHLODHash

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshApproximate.cpp, строка 44 · function

```
void UHLODBuilderMeshApproximateSettings::ComputeHLODHash(FHLODHashBuilder & InHashBuilder) const
```

AST · строки 44–51

```
47 Объявляет — FString HLODBaseKey = TEXT("4E9BB187B38645A08B424895C5268B8A");
48 Вызывает InHashBuilder.HashField(HLODBaseKey, TEXT("MeshApproximateBaseKey"))
49 Вызывает InHashBuilder.HashField(MeshApproximationSettings, TEXT("MeshApproximationSettingsHash"))
50 Операция — InHashBuilder << HLODMaterial
```

<a id="sym-185442"></a>

## UHLODBuilderMeshApproximate::GetSettingsClass

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshApproximate.cpp, строка 53 · function

```
TSubclassOf<UHLODBuilderSettings> UHLODBuilderMeshApproximate::GetSettingsClass() const
```

Возвращает результат UHLODBuilderMeshApproximateSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает UHLODBuilderMeshApproximateSettings::StaticClass()
```

<a id="sym-185443"></a>

## UHLODBuilderMeshApproximate::Build

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshApproximate.cpp, строка 58 · function

```
TArray<UActorComponent * > UHLODBuilderMeshApproximate::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<UActorComponent * > & InSourceComponents) const
```

AST · строки 58–203

```
60 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UHLODBuilderMeshApproximate::Build)
62 Объявляет — IGeometryProcessing_ApproximateActors::FInput Input;
63 Записывает в Input.Components значение InSourceComponents
65 Объявляет — IGeometryProcessingInterfacesModule& GeomProcInterfaces = FModuleManager::Get().LoadModuleChecked<IGeometryProcessingInterfacesModule>("GeometryProcessingInterfaces");
66 Объявляет — IGeometryProcessing_ApproximateActors* ApproxActorsAPI = GeomProcInterfaces.GetApproximateActorsImplementation();
72 Объявляет — const UHLODBuilderMeshApproximateSettings* MeshApproximateSettings = CastChecked<UHLODBuilderMeshApproximateSettings>(HLODBuilderSettings);
73 Объявляет — FMeshApproximationSettings UseSettings = MeshApproximateSettings->MeshApproximationSettings;
74 Объявляет — UMaterialInterface* HLODMaterial = MeshApproximateSettings->HLODMaterial;
77 Если (UseSettings.MaterialSettings.TextureSizingType == TextureSizingType_AutomaticFromMeshDrawDistance)
79   Записывает в UseSettings.MaterialSettings.MeshMinDrawDistance значение InHLODBuildContext.MinVisibleDistance
82 Объявляет — IGeometryProcessing_ApproximateActors::FOptions Options = ApproxActorsAPI->ConstructOptions(UseSettings);
83 Записывает в Options.BasePackagePath значение InHLODBuildContext.AssetsOuter->GetPackage()->GetName()
84 Записывает в Options.bGenerateLightmapUVs значение false
85 Записывает в Options.bCreatePhysicsBody значение false
86 Записывает в Options.bBuildReversedIndexBuffer значение false
89 Записывает в Options.BakeMaterial значение HLODMaterial
90 Если (!FMaterialUtilities::IsValidFlattenMaterial(Options.BakeMaterial))
92   Записывает в Options.BakeMaterial значение GEngine->DefaultFlattenMaterial
94 Записывает в Options.BaseColorTexParamName значение FName(FMaterialUtilities::GetFlattenMaterialTextureName(EFlattenMaterialProperties::Diffuse, Options.BakeMaterial))
95 Записывает в Options.NormalTexParamName значение FName(FMaterialUtilities::GetFlattenMaterialTextureName(EFlattenMaterialProperties::Normal, Options.BakeMaterial))
96 Записывает в Options.MetallicTexParamName значение FName(FMaterialUtilities::GetFlattenMaterialTextureName(EFlattenMaterialProperties::Metallic, Options.BakeMaterial))
97 Записывает в Options.RoughnessTexParamName значение FName(FMaterialUtilities::GetFlattenMaterialTextureName(EFlattenMaterialProperties::Roughness, Options.BakeMaterial))
98 Записывает в Options.SpecularTexParamName значение FName(FMaterialUtilities::GetFlattenMaterialTextureName(EFlattenMaterialProperties::Specular, Options.BakeMaterial))
99 Записывает в Options.EmissiveTexParamName значение FName("EmissiveHDRTexture")
100 Записывает в Options.bUsePackedMRS значение true
101 Записывает в Options.PackedMRSTexParamName значение FName("PackedTexture")
104 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents = FilterComponents<UPrimitiveComponent>(InSourceComponents);
105 Если (UseSettings.MaterialSettings.ResolveTexelDensity(PrimitiveComponents, Options.MeshTexelDensity))
107   Записывает в Options.TextureSizePolicy значение IGeometryProcessing_ApproximateActors::ETextureSizePolicy::TexelDensity
111 Объявляет — const FString NewAssetNamePrefix(TEXT("NEWASSET_"));
112 Объявляет — FString PackagePath = InHLODBuildContext.AssetsOuter->GetPackage()->GetName();
113 Объявляет — FString AssetName = InHLODBuildContext.AssetsBaseName;
114 Записывает в Options.BasePackagePath значение PackagePath / NewAssetNamePrefix + AssetName
117 Объявляет — IGeometryProcessing_ApproximateActors::FResults Results;
118 Вызывает ApproxActorsAPI->ApproximateActors(Input, Options, Results)
120 Объявляет — TArray<UActorComponent*> Components;
121 Если (Results.ResultCode == IGeometryProcessing_ApproximateActors::EResultCode::Success)
123   Объявляет — auto ProcessNewAsset = [&InHLODBuildContext, &NewAssetNamePrefix](UObject* NewAsset) { // Move asset out of the temp package and into its final package { FString AssetName = NewAsset->GetName(); AssetName.RemoveFromStart(NewAssetNamePrefix); UObject* AssetToReplace = StaticFindObjectFast(UObject::StaticClass(), InHLODBuildContext.AssetsOuter, *AssetName); if (AssetToReplace) { // Move the previous asset to the transient package AssetToReplace->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional); } UPackage* TempPackage = NewAsset->GetPackage(); // Rename the asset to its final destination NewAsset->Rename(*AssetName, InHLODBuildContext.AssetsOuter, REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch); NewAsset->ClearFlags(RF_Public | RF_Standalone); NewAsset->SetFlags(InHLODBuildContext.AssetsObjectFlags); // Clean up flags on the temp package. It is not useful anymore. TempPackage->ClearDirtyFlag(); TempPackage->SetFlags(RF_Transient); TempPackage->ClearFlags(RF_Public | RF_Standalone); } };
151   Вызывает Algo::ForEach(Results.NewMeshAssets, ProcessNewAsset)
152   Вызывает Algo::ForEach(Results.NewMaterials, ProcessNewAsset)
153   Вызывает Algo::ForEach(Results.NewTextures, ProcessNewAsset)
155   Перебор — for (UStaticMesh* StaticMesh : Results.NewMeshAssets)
157     Объявляет — UStaticMeshComponent* Component = NewObject<UStaticMeshComponent>();
158     Вызывает Component->SetStaticMesh(StaticMesh)
160     Вызывает Components.Add(Component)
163   Перебор — for (UMaterialInterface* Material : Results.NewMaterials)
165     Объявляет — UMaterialInstance* MaterialInst = CastChecked<UMaterialInstance>(Material);
167     Объявляет — FStaticParameterSet StaticParameterSet;
169     Объявляет — auto SetStaticSwitch = [&StaticParameterSet](FName ParamName, bool bSet) { if (bSet) { FStaticSwitchParameter SwitchParameter; SwitchParameter.ParameterInfo.Name = ParamName; SwitchParameter.Value = true; SwitchParameter.bOverride = true; StaticParameterSet.StaticSwitchParameters.Add(SwitchParameter); } };
182     Вызывает SetStaticSwitch("UseBaseColor", Options.bBakeBaseColor)
183     Вызывает SetStaticSwitch("UseDiffuse", Options.bBakeBaseColor)
184     Вызывает SetStaticSwitch("UseRoughness", Options.bBakeRoughness)
185     Вызывает SetStaticSwitch("UseMetallic", Options.bBakeMetallic)
186     Вызывает SetStaticSwitch("UseSpecular", Options.bBakeSpecular)
187     Вызывает SetStaticSwitch("UseEmissive", Options.bBakeEmissive)
188     Вызывает SetStaticSwitch("UseEmissiveColor", Options.bBakeEmissive)
189     Вызывает SetStaticSwitch("UseEmissiveHDR", Options.bBakeEmissive)
190     Вызывает SetStaticSwitch("UseNormal", Options.bBakeNormalMap)
191     Вызывает SetStaticSwitch("PackMetallic", Options.bUsePackedMRS)
192     Вызывает SetStaticSwitch("PackSpecular", Options.bUsePackedMRS)
193     Вызывает SetStaticSwitch("PackRoughness", Options.bUsePackedMRS)
196     Вызывает MaterialInst->UpdateStaticPermutation(StaticParameterSet)
197     Вызывает MaterialInst->InitStaticPermutation()
198     Вызывает MaterialInst->PostEditChange()
202 Возвращает Components
```

<a id="sym-185444"></a>

## UHLODBuilderMeshApproximate::Build::__anon0e420cf00102

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshApproximate.cpp, строка 124 · function

```
UHLODBuilderMeshApproximate::Build::__anon0e420cf00102(UObject* NewAsset)
```

Лямбда AST · строки 124–149

```
123 Захват лямбды — [&InHLODBuildContext, &NewAssetNamePrefix]
127 Объявляет — FString AssetName = NewAsset->GetName();
128 Вызывает AssetName.RemoveFromStart(NewAssetNamePrefix)
130 Объявляет — UObject* AssetToReplace = StaticFindObjectFast(UObject::StaticClass(), InHLODBuildContext.AssetsOuter, *AssetName);
131 Если (AssetToReplace)
134   Вызывает AssetToReplace->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional)
137 Объявляет — UPackage* TempPackage = NewAsset->GetPackage();
140 Вызывает NewAsset->Rename(*AssetName, InHLODBuildContext.AssetsOuter, REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
141 Вызывает NewAsset->ClearFlags(RF_Public | RF_Standalone)
142 Вызывает NewAsset->SetFlags(InHLODBuildContext.AssetsObjectFlags)
145 Вызывает TempPackage->ClearDirtyFlag()
146 Вызывает TempPackage->SetFlags(RF_Transient)
147 Вызывает TempPackage->ClearFlags(RF_Public | RF_Standalone)
```

<a id="sym-185445"></a>

## UHLODBuilderMeshApproximate::Build::__anon0e420cf00202

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshApproximate.cpp, строка 170 · function

```
UHLODBuilderMeshApproximate::Build::__anon0e420cf00202(FName ParamName, bool bSet)
```

Лямбда AST · строки 170–179

```
169 Захват лямбды — [&StaticParameterSet]
171 Если (bSet)
173   Объявляет — FStaticSwitchParameter SwitchParameter;
174   Записывает в SwitchParameter.ParameterInfo.Name значение ParamName
175   Записывает в SwitchParameter.Value значение true
176   Записывает в SwitchParameter.bOverride значение true
177   Вызывает StaticParameterSet.StaticSwitchParameters.Add(SwitchParameter)
```

<a id="sym-185446"></a>

## UHLODBuilderMeshMerge::UHLODBuilderMeshMerge

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshMerge.cpp, строка 26 · function

```
UHLODBuilderMeshMerge::UHLODBuilderMeshMerge(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–29

```
27 Инициализирует — : Super(ObjectInitializer)
28 Пустое тело функции.
```

<a id="sym-185447"></a>

## UHLODBuilderMeshMergeSettings::UHLODBuilderMeshMergeSettings

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshMerge.cpp, строка 31 · function

```
UHLODBuilderMeshMergeSettings::UHLODBuilderMeshMergeSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 31–54

```
32 Инициализирует — : Super(ObjectInitializer)
34 Ветка препроцессора — #if WITH_EDITORONLY_DATA
35   Если (!IsTemplate())
37     Записывает в HLODMaterial значение GEngine->DefaultHLODFlattenMaterial
41 Если (IsTemplate())
43   Вызывает HLOD_ADD_STRUCT_SETTING_FILTER(BasicSettings, FMaterialProxySettings, bNormalMap)
44   Вызывает HLOD_ADD_STRUCT_SETTING_FILTER(BasicSettings, FMaterialProxySettings, bTangentMap)
45   Вызывает HLOD_ADD_STRUCT_SETTING_FILTER(BasicSettings, FMaterialProxySettings, bMetallicMap)
46   Вызывает HLOD_ADD_STRUCT_SETTING_FILTER(BasicSettings, FMaterialProxySettings, bRoughnessMap)
47   Вызывает HLOD_ADD_STRUCT_SETTING_FILTER(BasicSettings, FMaterialProxySettings, bSpecularMap)
48   Вызывает HLOD_ADD_STRUCT_SETTING_FILTER(BasicSettings, FMaterialProxySettings, bEmissiveMap)
50   Вызывает HLOD_ADD_STRUCT_SETTING_FILTER(BasicSettings, FMeshMergingSettings, MaterialSettings)
52   Вызывает HLOD_ADD_CLASS_SETTING_FILTER(BasicSettings, UHLODBuilderMeshMergeSettings, MeshMergeSettings)
```

<a id="sym-185448"></a>

## UHLODBuilderMeshMergeSettings::ComputeHLODHash

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshMerge.cpp, строка 56 · function

```
void UHLODBuilderMeshMergeSettings::ComputeHLODHash(FHLODHashBuilder & InHashBuilder) const
```

AST · строки 56–75

```
59 Объявляет — FString HLODBaseKey = TEXT("F906DCC49BCB4102A821B20D64C6E93B");
60 Вызывает InHashBuilder.HashField(HLODBaseKey, TEXT("MeshMergeBaseKey"))
62 Вызывает InHashBuilder.HashField(MeshMergeSettings, TEXT("MeshMergeSettingsHash"))
64 Если (MeshMergeSettings.bMergeMaterials)
66   Объявляет — IMaterialBakingModule& Module = FModuleManager::Get().LoadModuleChecked<IMaterialBakingModule>("MaterialBaking");
67   Вызывает InHashBuilder.HashField(Module.GetCRC(), TEXT("MaterialBakingModuleHash"))
69   Объявляет — static const auto MeshMergeUtilitiesUVGenerationMethodCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("MeshMergeUtilities.UVGenerationMethod"));
70   Объявляет — int32 MeshMergeUtilitiesUVGenerationMethod = (MeshMergeUtilitiesUVGenerationMethodCVar != nullptr) ? MeshMergeUtilitiesUVGenerationMethodCVar->GetInt() : 0;
71   Вызывает InHashBuilder.HashField(MeshMergeUtilitiesUVGenerationMethod, TEXT("MeshMergeUtilitiesUVGenerationMethod"))
74 Операция — InHashBuilder << HLODMaterial
```

<a id="sym-185449"></a>

## UHLODBuilderMeshMerge::GetSettingsClass

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshMerge.cpp, строка 77 · function

```
TSubclassOf<UHLODBuilderSettings> UHLODBuilderMeshMerge::GetSettingsClass() const
```

Возвращает результат UHLODBuilderMeshMergeSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает UHLODBuilderMeshMergeSettings::StaticClass()
```

<a id="sym-185450"></a>

## UHLODBuilderMeshMerge::Build

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshMerge.cpp, строка 82 · function

```
TArray<UActorComponent * > UHLODBuilderMeshMerge::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<UActorComponent * > & InSourceComponents) const
```

AST · строки 82–119

```
84 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UHLODBuilderMeshMerge::CreateComponents)
86 Объявляет — TArray<UPrimitiveComponent*> SourcePrimitiveComponents = FilterComponents<UPrimitiveComponent>(InSourceComponents);
88 Объявляет — TArray<UObject*> Assets;
89 Объявляет — FVector MergedActorLocation;
91 Объявляет — const UHLODBuilderMeshMergeSettings* MeshMergeSettings = CastChecked<UHLODBuilderMeshMergeSettings>(HLODBuilderSettings);
92 Объявляет — FMeshMergingSettings UseSettings = MeshMergeSettings->MeshMergeSettings;
93 Объявляет — UMaterialInterface* HLODMaterial = MeshMergeSettings->HLODMaterial;
96 Если (UseSettings.MaterialSettings.TextureSizingType == TextureSizingType_AutomaticFromMeshDrawDistance)
98   Записывает в UseSettings.MaterialSettings.MeshMinDrawDistance значение InHLODBuildContext.MinVisibleDistance
101 Объявляет — const IMeshMergeUtilities& MeshMergeUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
102 Вызывает MeshMergeUtilities.MergeComponentsToStaticMesh(SourcePrimitiveComponents, InHLODBuildContext.BuildWorld, UseSettings, HLODMaterial, InHLODBuildContext.AssetsOuter->GetPackage(), InHLODBuildContext.AssetsBaseName, Assets, MergedActorLocation, 0.25f, false)
104 Объявляет — UStaticMeshComponent* Component = nullptr;
105 Вызывает Algo::ForEach(Assets, [this, &Component, &MergedActorLocation, &InHLODBuildContext](UObject* Asset) { Asset->ClearFlags(RF_Public | RF_Standalone); if (Cast<UStaticMesh>(Asset)) { Asset->SetFlags(InHLODBuildContext.AssetsObjectFlags); Component = NewObject<UStaticMeshComponent>(); Component->SetStaticMesh(static_cast<UStaticMesh*>(Asset)); Component->SetWorldLocation(MergedActorLocation); } })
118 Возвращает { Component }
```

<a id="sym-185451"></a>

## UHLODBuilderMeshMerge::Build::__anone1fe05f60102

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshMerge.cpp, строка 106 · function

```
UHLODBuilderMeshMerge::Build::__anone1fe05f60102(UObject* Asset)
```

Лямбда AST · строки 106–116

```
105 Захват лямбды — [this, &Component, &MergedActorLocation, &InHLODBuildContext]
107 Вызывает Asset->ClearFlags(RF_Public | RF_Standalone)
109 Если (Cast<UStaticMesh>(Asset))
111   Вызывает Asset->SetFlags(InHLODBuildContext.AssetsObjectFlags)
112   Записывает в Component значение NewObject<UStaticMeshComponent>()
113   Вызывает Component->SetStaticMesh(static_cast<UStaticMesh*>(Asset))
114   Вызывает Component->SetWorldLocation(MergedActorLocation)
```

<a id="sym-185452"></a>

## UHLODBuilderMeshSimplify::UHLODBuilderMeshSimplify

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshSimplify.cpp, строка 25 · function

```
UHLODBuilderMeshSimplify::UHLODBuilderMeshSimplify(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–28

```
26 Инициализирует — : Super(ObjectInitializer)
27 Пустое тело функции.
```

<a id="sym-185453"></a>

## UHLODBuilderMeshSimplifySettings::UHLODBuilderMeshSimplifySettings

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshSimplify.cpp, строка 30 · function

```
UHLODBuilderMeshSimplifySettings::UHLODBuilderMeshSimplifySettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–39

```
31 Инициализирует — : Super(ObjectInitializer)
33 Ветка препроцессора — #if WITH_EDITORONLY_DATA
34   Если (!IsTemplate())
36     Записывает в HLODMaterial значение GEngine->DefaultHLODFlattenMaterial
```

<a id="sym-185454"></a>

## UHLODBuilderMeshSimplifySettings::ComputeHLODHash

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshSimplify.cpp, строка 41 · function

```
void UHLODBuilderMeshSimplifySettings::ComputeHLODHash(FHLODHashBuilder & InHashBuilder) const
```

AST · строки 41–58

```
44 Объявляет — FString HLODBaseKey = TEXT("833ECCC91448424CACC620661712928A");
45 Вызывает InHashBuilder.HashField(HLODBaseKey, TEXT("MeshSimplifyBaseKey"))
47 Вызывает InHashBuilder.HashField(MeshSimplifySettings, TEXT("MeshSimplifySettingsHash"))
49 Объявляет — IMaterialBakingModule& Module = FModuleManager::Get().LoadModuleChecked<IMaterialBakingModule>("MaterialBaking");
50 Объявляет — uint32 MaterialBakingModuleCRC = Module.GetCRC();
51 Вызывает InHashBuilder.HashField(MaterialBakingModuleCRC, TEXT("MaterialBakingModuleCRC"))
53 Объявляет — static const auto MeshMergeUtilitiesUVGenerationMethodCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("MeshMergeUtilities.UVGenerationMethod"));
54 Объявляет — int32 MeshMergeUtilitiesUVGenerationMethod = (MeshMergeUtilitiesUVGenerationMethodCVar != nullptr) ? MeshMergeUtilitiesUVGenerationMethodCVar->GetInt() : 0;
55 Вызывает InHashBuilder.HashField(MeshMergeUtilitiesUVGenerationMethod, TEXT("MeshMergeUtilitiesUVGenerationMethod"))
57 Операция — InHashBuilder << HLODMaterial
```

<a id="sym-185455"></a>

## UHLODBuilderMeshSimplify::GetSettingsClass

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshSimplify.cpp, строка 60 · function

```
TSubclassOf<UHLODBuilderSettings> UHLODBuilderMeshSimplify::GetSettingsClass() const
```

Возвращает результат UHLODBuilderMeshSimplifySettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает UHLODBuilderMeshSimplifySettings::StaticClass()
```

<a id="sym-185456"></a>

## UHLODBuilderMeshSimplify::Build

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshSimplify.cpp, строка 65 · function

```
TArray<UActorComponent * > UHLODBuilderMeshSimplify::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<UActorComponent * > & InSourceComponents) const
```

AST · строки 65–131

```
67 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UHLODBuilderMeshSimplifySettings::Build)
69 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents = FilterComponents<UStaticMeshComponent>(InSourceComponents);
71 Объявляет — const UHLODBuilderMeshSimplifySettings* MeshSimplifySettings = CastChecked<UHLODBuilderMeshSimplifySettings>(HLODBuilderSettings);
72 Объявляет — FMeshProxySettings UseSettings = MeshSimplifySettings->MeshSimplifySettings;
73 Объявляет — UMaterialInterface* HLODMaterial = MeshSimplifySettings->HLODMaterial;
76 Если (UseSettings.MaterialSettings.TextureSizingType == TextureSizingType_AutomaticFromMeshDrawDistance)
78   Записывает в UseSettings.MaterialSettings.MeshMinDrawDistance значение InHLODBuildContext.MinVisibleDistance
82 Объявляет — static const float ScreenX = 1920;
83 Объявляет — static const float ScreenY = 1080;
84 Объявляет — static const float HalfFOVRad = FMath::DegreesToRadians(45.0f);
85 Объявляет — static const FMatrix ProjectionMatrix = FPerspectiveMatrix(HalfFOVRad, ScreenX, ScreenY, 0.01f);
88 Объявляет — auto GetComponentsBounds = [&]() -> FBoxSphereBounds { FBoxSphereBounds::Builder BoundsBuilder; for (UActorComponent* Component : InSourceComponents) { if (USceneComponent* SceneComponent = Cast<USceneComponent>(Component)) { BoundsBuilder += SceneComponent->Bounds; } } return BoundsBuilder; };
103 Объявляет — float ScreenSizePercent = ComputeBoundsScreenSize(FVector::ZeroVector, static_cast<float>(GetComponentsBounds().SphereRadius), FVector(0.0f, 0.0f, InHLODBuildContext.MinVisibleDistance), ProjectionMatrix);
104 Записывает в UseSettings.ScreenSize значение FMath::RoundToInt(ScreenSizePercent * ScreenX)
106 Объявляет — TArray<UObject*> Assets;
107 Объявляет — FCreateProxyDelegate ProxyDelegate;
108 Вызывает ProxyDelegate.BindLambda([&Assets](const FGuid Guid, TArray<UObject*>& InAssetsCreated) { Assets = InAssetsCreated; })
110 Объявляет — const IMeshMergeUtilities& MeshMergeUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
111 Вызывает MeshMergeUtilities.CreateProxyMesh(StaticMeshComponents, UseSettings, HLODMaterial, InHLODBuildContext.AssetsOuter->GetPackage(), InHLODBuildContext.AssetsBaseName, FGuid::NewGuid(), ProxyDelegate, true)
114 Объявляет — TArray<UActorComponent*> Components;
116 Вызывает Algo::ForEach(Assets, [this, &Components, &InHLODBuildContext](UObject* Asset) { Asset->ClearFlags(RF_Public | RF_Standalone); if (Cast<UStaticMesh>(Asset)) { Asset->SetFlags(InHLODBuildContext.AssetsObjectFlags); UStaticMeshComponent* SMComponent = NewObject<UStaticMeshComponent>(); SMComponent->SetStaticMesh(static_cast<UStaticMesh*>(Asset)); Components.Add(SMComponent); } })
130 Возвращает Components
```

<a id="sym-185457"></a>

## UHLODBuilderMeshSimplify::Build::__anon06cd9ef30102

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshSimplify.cpp, строка 89 · function

```
FBoxSphereBounds UHLODBuilderMeshSimplify::Build::__anon06cd9ef30102()
```

Лямбда AST · строки 89–101

```
88 Захват лямбды — [&]
90 Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
92 Перебор — for (UActorComponent* Component : InSourceComponents)
94   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Component))
96     Обновляет BoundsBuilder операцией += с SceneComponent->Bounds
100 Возвращает BoundsBuilder
```

<a id="sym-185458"></a>

## UHLODBuilderMeshSimplify::Build::__anon06cd9ef30202

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshSimplify.cpp, строка 108 · function

```
UHLODBuilderMeshSimplify::Build::__anon06cd9ef30202(const FGuid Guid, TArray<UObject*>& InAssetsCreated)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [&Assets]
108 Записывает в Assets значение InAssetsCreated
```

<a id="sym-185459"></a>

## UHLODBuilderMeshSimplify::Build::__anon06cd9ef30302

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Builders/HLODBuilderMeshSimplify.cpp, строка 117 · function

```
UHLODBuilderMeshSimplify::Build::__anon06cd9ef30302(UObject* Asset)
```

Лямбда AST · строки 117–128

```
116 Захват лямбды — [this, &Components, &InHLODBuildContext]
118 Вызывает Asset->ClearFlags(RF_Public | RF_Standalone)
120 Если (Cast<UStaticMesh>(Asset))
122   Вызывает Asset->SetFlags(InHLODBuildContext.AssetsObjectFlags)
123   Объявляет — UStaticMeshComponent* SMComponent = NewObject<UStaticMeshComponent>();
124   Вызывает SMComponent->SetStaticMesh(static_cast<UStaticMesh*>(Asset))
126   Вызывает Components.Add(SMComponent)
```

<a id="sym-185460"></a>

## UWorldPartitionHLODModifierMeshDestruction::UWorldPartitionHLODModifierMeshDestruction

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.cpp, строка 21 · function

```
UWorldPartitionHLODModifierMeshDestruction::UWorldPartitionHLODModifierMeshDestruction(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–24

```
22 Инициализирует — : Super(ObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-185461"></a>

## UWorldPartitionHLODModifierMeshDestruction::CanModifyHLOD

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.cpp, строка 28 · function

```
bool UWorldPartitionHLODModifierMeshDestruction::CanModifyHLOD(TSubclassOf<UHLODBuilder> InHLODBuilderClass) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-185462"></a>

## FDestructionMeshMergeExtension::FDestructionMeshMergeExtension

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.cpp, строка 42 · function

```
FDestructionMeshMergeExtension::FDestructionMeshMergeExtension()
```

AST · строки 42–45

```
44 Вызывает FModuleManager::LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities().RegisterExtension(this)
```

<a id="sym-185463"></a>

## FDestructionMeshMergeExtension::~FDestructionMeshMergeExtension

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.cpp, строка 47 · function

```
FDestructionMeshMergeExtension::~FDestructionMeshMergeExtension()
```

AST · строки 47–50

```
49 Вызывает FModuleManager::LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities().UnregisterExtension(this)
```

<a id="sym-185464"></a>

## FDestructionMeshMergeExtension::OnCreatedMergedRawMeshes

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.cpp, строка 52 · function

```
void FDestructionMeshMergeExtension::OnCreatedMergedRawMeshes(const TArray<UStaticMeshComponent * > & MergedComponents,const class FMeshMergeDataTracker & DataTracker,TArray<FMeshDescription> & MergedMeshLODs)
```

AST · строки 52–104

```
54 Вызывает check(DestructibleActors.IsEmpty())
57 Объявляет — FMeshDescription& MergedMesh = MergedMeshLODs[0];
58 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = MergedMesh.VertexInstanceAttributes().GetAttributesRef<FVector4f>(MeshAttribute::VertexInstance::Color);
59 Перебор — for (FVertexInstanceID VertexInstanceID : MergedMesh.VertexInstances().GetElementIDs())
61   Записывает в VertexInstanceColors[VertexInstanceID] значение FVector4f(0.0f, 0.0f, 0.0f, 0.0f)
64 Объявляет — const uint32 MergedMeshVertexInstancesNum = MergedMesh.VertexInstances().Num();
66 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < MergedComponents.Num(); ++ComponentIndex)
69   Объявляет — const uint32 ComponentVertexColorIndexStart = DataTracker.GetComponentToWedgeMappng(ComponentIndex, /*LODIndex=*/0);
70   Если (ComponentVertexColorIndexStart == INDEX_NONE)
72     Переходит к следующей итерации — continue;
76   Объявляет — uint32 ComponentVertexColorIndexEnd = MergedMeshVertexInstancesNum;
77   Цикл — for (int32 NextComponentIndex = ComponentIndex + 1; NextComponentIndex < MergedComponents.Num(); ++NextComponentIndex)
80     Объявляет — uint32 NextComponentVertexColorIndexStart = DataTracker.GetComponentToWedgeMappng(NextComponentIndex, /*LODIndex=*/0);
81     Если (NextComponentVertexColorIndexStart != INDEX_NONE)
83       Записывает в ComponentVertexColorIndexEnd значение NextComponentVertexColorIndexStart
84       Выходит из ближайшего цикла или switch — break;
88   Объявляет — FColor ActorColor = FColor::Black;
89   Объявляет — UStaticMeshComponent* StaticMeshComponent = MergedComponents[ComponentIndex];
90   Если (AActor* Actor = StaticMeshComponent->GetOwner())
92     Если (Actor->Implements<UWorldPartitionDestructibleInHLODInterface>())
94       Объявляет — uint32 ActorIndex = DestructibleActors.AddUnique(Actor->GetFName());
95       Записывает в ActorColor.DWColor() значение ActorIndex + 1
99   Цикл — for (uint32 ComponentVertexColorIndex = ComponentVertexColorIndexStart; ComponentVertexColorIndex < ComponentVertexColorIndexEnd; ++ComponentVertexColorIndex)
101     Записывает в VertexInstanceColors[FVertexInstanceID(ComponentVertexColorIndex)] значение FLinearColor(ActorColor)
```

<a id="sym-185465"></a>

## FDestructionMeshMergeExtension::OnCreatedProxyMaterial

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.cpp, строка 106 · function

```
void FDestructionMeshMergeExtension::OnCreatedProxyMaterial(const TArray<UStaticMeshComponent * > & MergedComponents,UMaterialInterface * ProxyMaterial)
```

AST · строки 106–141

```
108 Объявляет — UMaterialInstanceConstant* Instance = Cast<UMaterialInstanceConstant>(ProxyMaterial);
109 Если (!Instance)
111   Завершает вызов без значения
114 Объявляет — TSet<AActor*> DestructibleActorsSet;
115 Перебор — for (UStaticMeshComponent* Component : MergedComponents)
117   Если (Component->GetOwner()->Implements<UWorldPartitionDestructibleInHLODInterface>())
119     Вызывает DestructibleActorsSet.Add(Component->GetOwner())
124 Объявляет — const static FName EnableInstanceDestroyingParamName(TEXT("EnableInstanceDestroying"));
125 Объявляет — FGuid ParamGUID;
126 Объявляет — bool bEnableInstanceDestroying = false;
127 Объявляет — bool bFoundParam = Instance->GetStaticSwitchParameterValue(EnableInstanceDestroyingParamName, bEnableInstanceDestroying, ParamGUID);
128 Если (bFoundParam && bEnableInstanceDestroying)
130   Вызывает Instance->SetScalarParameterValueEditorOnly(FMaterialParameterInfo("NumInstances"), static_cast<float>(FMath::RoundUpToPowerOfTwo(DestructibleActorsSet.Num())))
131   Записывает в Instance->BasePropertyOverrides.TwoSided значение false
132   Записывает в Instance->BasePropertyOverrides.bOverride_TwoSided значение true
134   Объявляет — FStaticParameterSet CurrentParameters = Instance->GetStaticParameters();
136   Вызывает Instance->UpdateStaticPermutation(CurrentParameters)
137   Вызывает Instance->InitStaticPermutation()
139   Записывает в DestructibleMaterial значение Instance
```

<a id="sym-185466"></a>

## UWorldPartitionHLODModifierMeshDestruction::BeginHLODBuild

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.cpp, строка 144 · function

```
void UWorldPartitionHLODModifierMeshDestruction::BeginHLODBuild(const FHLODBuildContext & InHLODBuildContext)
```

AST · строки 144–149

```
146 Записывает в CachedWorldPosition значение InHLODBuildContext.WorldPosition
148 Записывает в DestructionMeshMergeExtension значение MakeUnique<FDestructionMeshMergeExtension>()
```

<a id="sym-185467"></a>

## UWorldPartitionHLODModifierMeshDestruction::EndHLODBuild

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.cpp, строка 151 · function

```
void UWorldPartitionHLODModifierMeshDestruction::EndHLODBuild(TArray<UActorComponent * > & InOutComponents)
```

AST · строки 151–297

```
153 Объявляет — UMaterialInterface* DestructibleMaterial = DestructionMeshMergeExtension->DestructibleMaterial;
154 Объявляет — TArray<FName> DestructibleActors = DestructionMeshMergeExtension->DestructibleActors;
155 Объявляет — FHLODInstancingPackedMappingData PackedISMData;
157 Объявляет — TArray<UHLODInstancedStaticMeshComponent*> HLODISMCs;
158 Вызывает Algo::TransformIf(InOutComponents, HLODISMCs, [](UActorComponent* InComponent) { return InComponent->IsA<UHLODInstancedStaticMeshComponent>(); }, [](UActorComponent* InComponent) { return CastChecked<UHLODInstancedStaticMeshComponent>(InComponent); })
160 Если (!HLODISMCs.IsEmpty())
162   Операция — struct FISMActorMapping { uint32 ActorIndex; // Index of the source actor in the DestructibleActors array uint32 ComponentIndex; // Index of the HLOD component in the HLODISMCs array uint32 InstancingStart; // Start of the range of instances associated with ActorIndex in the HLOD component uint32 InstancingCount; // Number of instances associated with ActorIndex in the HLOD component }
169   Объявляет — TArray<FISMActorMapping> ISMActorMapping;
171   Объявляет — TArray<UHLODInstancedStaticMeshComponent*> DestructibleHLODISMCs;
174   Перебор — for (UHLODInstancedStaticMeshComponent* Component : HLODISMCs)
176     Перебор — for (const FISMComponentBatcher::FComponentToInstancesMapping& ComponentToInstancesMapping : Component->GetSourceComponentsToInstancesMap())
178       Объявляет — const UActorComponent* SourceComponent = ComponentToInstancesMapping.Component;
179       Объявляет — const AActor* SourceActor = SourceComponent->GetOwner();
180       Если (SourceActor->Implements<UWorldPartitionDestructibleInHLODInterface>())
183         Если (DestructibleHLODISMCs.IsEmpty() || DestructibleHLODISMCs.Last() != Component)
185           Вызывает DestructibleHLODISMCs.Add(Component)
188         Объявляет — uint32 ActorIndex = DestructibleActors.AddUnique(SourceActor->GetFName());
189         Вызывает ISMActorMapping.Emplace(ActorIndex, DestructibleHLODISMCs.Num() - 1, ComponentToInstancesMapping.InstancesStart, ComponentToInstancesMapping.InstancesCount)
195   Вызывает ISMActorMapping.Sort([](const FISMActorMapping& A, const FISMActorMapping& B) { if (A.ActorIndex != B.ActorIndex) { return A.ActorIndex < B.ActorIndex; } if (A.ComponentIndex != B.ComponentIndex) { return A.ComponentIndex < B.ComponentIndex; } check(A.InstancingStart != B.InstancingStart); return A.InstancingStart < B.InstancingStart; })
212   Если (!ISMActorMapping.IsEmpty())
214     Объявляет — int32 Write = 0;
216     Цикл — for (int32 Read = 1; Read < ISMActorMapping.Num(); ++Read)
218       Объявляет — FISMActorMapping& Current = ISMActorMapping[Write];
219       Объявляет — const FISMActorMapping& Next = ISMActorMapping[Read];
221       Объявляет — const bool bSameActorAndComp = (Current.ActorIndex == Next.ActorIndex) && (Current.ComponentIndex == Next.ComponentIndex);
226       Объявляет — const bool bConsecutive = bSameActorAndComp && (Next.InstancingStart == Current.InstancingStart + Current.InstancingCount);
230       Если (bConsecutive)
233         Обновляет Current.InstancingCount операцией += с Next.InstancingCount
235       Иначе
238         Операция — ++Write
239         Если (Write != Read)
241           Записывает в ISMActorMapping[Write] значение Next
247     Вызывает ISMActorMapping.SetNum(Write + 1, EAllowShrinking::No)
250   Записывает в PackedISMData.ISMCs значение DestructibleHLODISMCs
253   Объявляет — int32 CurrentIndex = 0;
254   Цикл с условием — while (CurrentIndex < ISMActorMapping.Num())
256     Объявляет — uint32 CurrentActorIndex = ISMActorMapping[CurrentIndex].ActorIndex;
257     Объявляет — uint32 ConsecutiveCount = 1;
258     Цикл с условием — while (CurrentIndex + ConsecutiveCount < (uint32)ISMActorMapping.Num() && ISMActorMapping[CurrentIndex + ConsecutiveCount].ActorIndex == CurrentActorIndex)
260       Операция — ConsecutiveCount++
264     Если (ConsecutiveCount == 1)
266       Объявляет — const FISMActorMapping& Mapping = ISMActorMapping[CurrentIndex];
267       Вызывает PackedISMData.PerActorMappingData.Emplace(CurrentActorIndex, FActorInstanceMappingsRef::MakeMappingInline(Mapping.ComponentIndex, Mapping.InstancingStart, Mapping.InstancingCount))
269     Иначе
272       Вызывает PackedISMData.PerActorMappingData.Emplace(CurrentActorIndex, FActorInstanceMappingsRef::MakeMappingRange(PackedISMData.ComponentsMapping.Num(), ConsecutiveCount))
274       Цикл — for (uint32 ComponentMappingIndex = 0; ComponentMappingIndex < ConsecutiveCount; ComponentMappingIndex++)
276         Объявляет — const FISMActorMapping& ComponentMapping = ISMActorMapping[CurrentIndex + ComponentMappingIndex];
277         Вызывает PackedISMData.ComponentsMapping.Emplace(FComponentInstanceMapping::Make(ComponentMapping.ComponentIndex, ComponentMapping.InstancingStart, ComponentMapping.InstancingCount))
281     Обновляет CurrentIndex операцией += с ConsecutiveCount
285 Если (!DestructibleActors.IsEmpty())
287   Объявляет — UWorldPartitionDestructibleHLODComponent* DestructibleHLODComponent = NewObject<UWorldPartitionDestructibleHLODComponent>();
288   Вызывает DestructibleHLODComponent->SetIsReplicated(true)
289   Вызывает DestructibleHLODComponent->SetWorldLocation(CachedWorldPosition)
290   Вызывает DestructibleHLODComponent->SetDestructibleActors(DestructibleActors)
291   Вызывает DestructibleHLODComponent->SetDestructibleHLODMaterial(DestructibleMaterial)
292   Вызывает DestructibleHLODComponent->SetHLODInstancingPackedMappingData(MoveTemp(PackedISMData))
293   Вызывает InOutComponents.Add(DestructibleHLODComponent)
296 Вызывает DestructionMeshMergeExtension.Reset()
```

<a id="sym-185468"></a>

## UWorldPartitionHLODModifierMeshDestruction::EndHLODBuild::__anon62907d8a0102

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.cpp, строка 158 · function

```
UWorldPartitionHLODModifierMeshDestruction::EndHLODBuild::__anon62907d8a0102(UActorComponent* InComponent)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-185468)

<a id="sym-185469"></a>

## UWorldPartitionHLODModifierMeshDestruction::EndHLODBuild::__anon62907d8a0202

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.cpp, строка 158 · function

```
UWorldPartitionHLODModifierMeshDestruction::EndHLODBuild::__anon62907d8a0202(UActorComponent* InComponent)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-185469)

<a id="sym-185470"></a>

## UWorldPartitionHLODModifierMeshDestruction::EndHLODBuild::__anon62907d8a0302

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.cpp, строка 196 · function

```
UWorldPartitionHLODModifierMeshDestruction::EndHLODBuild::__anon62907d8a0302(const FISMActorMapping& A, const FISMActorMapping& B)
```

Лямбда AST · строки 196–209

```
195 Захват лямбды — []
197 Если (A.ActorIndex != B.ActorIndex)
199   Возвращает A.ActorIndex < B.ActorIndex
202 Если (A.ComponentIndex != B.ComponentIndex)
204   Возвращает A.ComponentIndex < B.ComponentIndex
207 Вызывает check(A.InstancingStart != B.InstancingStart)
208 Возвращает A.InstancingStart < B.InstancingStart
```

<a id="sym-185471"></a>

## UWorldPartitionHLODModifierMeshDestruction::MustBeLoadedOnServer

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.cpp, строка 299 · function

```
bool UWorldPartitionHLODModifierMeshDestruction::MustBeLoadedOnServer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 299–303

```
302 Возвращает true
```

<a id="sym-185472"></a>

## UHLODRebuildPolicyHashCompare::ComputeDataForRebuildPolicy

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyHashCompare.cpp, строка 8 · function

```
UHLODRebuildPolicyData * UHLODRebuildPolicyHashCompare::ComputeDataForRebuildPolicy(const AWorldPartitionHLOD * InHLODActor,const TArray<UActorComponent * > & InSourceComponents,const UHLODRebuildPolicyData * InExistingPolicyData) const
```

AST · строки 8–20

```
10 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UHLODRebuildPolicyHashCompare::ComputeDataForRebuildPolicy)
12 Объявляет — FHLODHashBuilder HashBuilder;
13 Вызывает ComputeHLODHash(HashBuilder, InHLODActor, InSourceComponents)
15 Объявляет — UHLODRebuildPolicyHashData* HashData = NewObject<UHLODRebuildPolicyHashData>();
16 Записывает в HashData->HLODHash значение HashBuilder.GetCrc()
17 Записывает в HashData->HLODHashReport значение HashBuilder.BuildHashReport()
19 Возвращает HashData
```

<a id="sym-185473"></a>

## UHLODRebuildPolicyHashCompare::Evaluate

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyHashCompare.cpp, строка 22 · function

```
EHLODRebuildPolicyDecision UHLODRebuildPolicyHashCompare::Evaluate(const AWorldPartitionHLOD * InHLODActor,const UHLODRebuildPolicyData * InOldData,const UHLODRebuildPolicyData * InNewData,FString & OutReason) const
```

AST с фрагментами · строки 22–36

```
24 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UHLODRebuildPolicyHashCompare::Evaluate)
26 Объявляет — const UHLODRebuildPolicyHashData* OldData = Cast<UHLODRebuildPolicyHashData>(InOldData);
27 Объявляет — const UHLODRebuildPolicyHashData* NewData = CastChecked<UHLODRebuildPolicyHashData>(InNewData);
30 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const uint32 OldHash = OldData ? OldData->HLODHash : InHLODActor->GetHLODHash();
32 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const uint32 NewHash = NewData->HLODHash;
35 Возвращает OldHash != NewHash ? EHLODRebuildPolicyDecision::ApproveRebuild : EHLODRebuildPolicyDecision::RejectRebuild
```

<a id="sym-185474"></a>

## UHLODRebuildPolicyHashCompare::ComputeHLODHash

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyHashCompare.cpp, строка 38 · function

```
void UHLODRebuildPolicyHashCompare::ComputeHLODHash(FHLODHashBuilder & InHashBuilder,const AWorldPartitionHLOD * InHLODActor,const TArray<UActorComponent * > & InSourceComponents) const
```

AST · строки 38–62

```
41 Объявляет — FString HLODBaseKey = TEXT("0D33837AB1A04CC2AEEB04C5C217DE96");
42 Вызывает InHashBuilder.HashField(HLODBaseKey, TEXT("HLODBaseKey"))
45 Если (ensure(InHLODActor->GetSourceActors()))
47   Вызывает InHLODActor->GetSourceActors()->ComputeHLODHash(InHashBuilder)
51 Вызывает InHashBuilder.HashField(InHLODActor->GetMinVisibleDistance(), TEXT("MinVisibleDistance"))
54 Объявляет — TSubclassOf<UHLODInstancedStaticMeshComponent> HLODISMComponentClass = UHLODBuilder::GetInstancedStaticMeshComponentClass();
55 Если (HLODISMComponentClass != UHLODInstancedStaticMeshComponent::StaticClass())
57   Вызывает InHashBuilder.HashField(HLODISMComponentClass->GetPathName(), TEXT("HLODISMComponentClass"))
61 Вызывает UHLODBuilder::ComputeHLODHash(InHashBuilder, InSourceComponents)
```

<a id="sym-185475"></a>

## BuildOrthoMatrix

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 85 · function

```
FMatrix BuildOrthoMatrix(float InOrthoWidth,float InOrthoHeight)
```

AST · строки 85–94

```
87 Объявляет — const double ZOffset = UE_FLOAT_HUGE_DISTANCE / 2.0;
88 Возвращает FReversedZOrthoMatrix( InOrthoWidth / 2.0f, InOrthoHeight / 2.0f, 0.5f / ZOffset, ZOffset )
```

<a id="sym-185476"></a>

## GetScreenSize

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 96 · function

```
uint32 GetScreenSize(const FBoxSphereBounds & InBounds,double InExpectedDrawDistance)
```

AST · строки 96–107

```
99 Объявляет — static const float ScreenX = 1920;
100 Объявляет — static const float ScreenY = 1080;
101 Объявляет — static const float HalfFOVRad = FMath::DegreesToRadians(45.0f);
102 Объявляет — static const FMatrix ProjectionMatrix = FPerspectiveMatrix(HalfFOVRad, ScreenX, ScreenY, 0.01);
104 Объявляет — float ScreenSizePercent = ComputeBoundsScreenSize(FVector::ZeroVector, (float)InBounds.SphereRadius, FVector(0.0, 0.0, InExpectedDrawDistance), ProjectionMatrix);
105 Объявляет — float ScreenSizePixel = ScreenSizePercent * ScreenX;
106 Возвращает (uint32)FMath::CeilToInt32(ScreenSizePixel)
```

<a id="sym-185477"></a>

## PerformSceneWarmup

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 109 · function

```
void PerformSceneWarmup(UWorld * InCaptureWorld,const TArray<UActorComponent * > & InSourceComponents)
```

AST · строки 109–169

```
111 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Internal::PerformSceneWarmup)
114 Вызывает FlushAsyncLoading()
119 Объявляет — TSet<UMaterialInterface*> MaterialsToCache;
120 Объявляет — FObjectCacheContextScope ObjectCacheScope;
122 Перебор — for (UActorComponent* HLODRelevantComponent : InSourceComponents)
124   Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(HLODRelevantComponent))
126     Объявляет — TObjectCacheIterator<UMaterialInterface> UsedMaterials = ObjectCacheScope.GetContext().GetUsedMaterials(PrimitiveComponent->GetPrimitiveComponentInterface());
127     Перебор — for (UMaterialInterface* MaterialInterface : UsedMaterials)
129       Цикл с условием — while (MaterialInterface && !MaterialsToCache.Contains(MaterialInterface))
131         Если (!MaterialInterface->IsComplete())
133           Вызывает MaterialsToCache.Add(MaterialInterface)
136         Объявляет — UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(MaterialInterface);
137         Записывает в MaterialInterface значение MaterialInstance ? MaterialInstance->Parent.Get() : nullptr
138       Операция — ;
143 Если (MaterialsToCache.Num())
145   Объявляет — FMaterialUpdateContext UpdateContext(FMaterialUpdateContext::EOptions::SyncWithRenderingThread);
146   Перебор — for (UMaterialInterface* Material : MaterialsToCache)
150     Вызывает UpdateContext.AddMaterialInterface(Material)
151     Вызывает Material->CacheShaders(EMaterialShaderPrecompileMode::Default)
157 Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
160 Вызывает UTexture::ForceUpdateTextureStreaming()
163 Вызывает IStreamingManager::Get().StreamAllResources(0.0f)
166 Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks()
168 Вызывает InCaptureWorld->SendAllEndOfFrameUpdates()
```

<a id="sym-185478"></a>

## PerformSceneRender

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 171 · function

```
void PerformSceneRender(FCanvas * InCanvas,FSceneViewFamily * InViewFamily)
```

AST · строки 171–193

```
173 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Internal::PerformSceneRender)
175 Операция — GFrameCounter++
177 Вызывает ENQUEUE_RENDER_COMMAND(BeginFrameCommand)( [CurrentFrameCounter = GFrameCounter](FRHICommandListImmediate& RHICmdList) { GFrameCounterRenderThread = CurrentFrameCounter; GFrameNumberRenderThread++; FCoreDelegates::OnBeginFrameRT.Broadcast(); })
185 Вызывает GetRendererModule().BeginRenderingViewFamily(InCanvas, InViewFamily)
187 Вызывает ENQUEUE_RENDER_COMMAND(EndFrameCommand)( [](FRHICommandListImmediate& RHICmdList) { FCoreDelegates::OnEndFrameRT.Broadcast(); RHICmdList.EndFrame(); })
```

<a id="sym-185479"></a>

## PerformSceneRender::__anon2129cd580102

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 179 · function

```
PerformSceneRender::__anon2129cd580102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 179–183

```
178 Захват лямбды — [CurrentFrameCounter = GFrameCounter]
180 Записывает в GFrameCounterRenderThread значение CurrentFrameCounter
181 Операция — GFrameNumberRenderThread++
182 Вызывает FCoreDelegates::OnBeginFrameRT.Broadcast()
```

<a id="sym-185480"></a>

## PerformSceneRender::__anon2129cd580202

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 189 · function

```
PerformSceneRender::__anon2129cd580202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 189–192

```
188 Захват лямбды — []
190 Вызывает FCoreDelegates::OnEndFrameRT.Broadcast()
191 Вызывает RHICmdList.EndFrame()
```

<a id="sym-185481"></a>

## PerformViewWarmup

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 195 · function

```
void PerformViewWarmup(FCanvas * InCanvas,FSceneViewFamily * InViewFamily,uint32 InWarmupFrameCount)
```

AST · строки 195–221

```
197 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Internal::PerformViewWarmup)
199 Объявляет — bool bCompilingAssets = false;
200 Объявляет — uint32 NumRender = 0;
202 Тело цикла — do
204   Вызывает PerformSceneRender(InCanvas, InViewFamily)
206   Операция — NumRender++
209   Вызывает FlushRenderingCommands()
212   Записывает в bCompilingAssets значение FAssetCompilingManager::Get().GetNumRemainingAssets() > 0
213   Если (bCompilingAssets)
215     Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
218     Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks()
202 Условие продолжения — (bCompilingAssets || NumRender < InWarmupFrameCount)
```

<a id="sym-185482"></a>

## RenderSceneToTexture

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 223 · function

```
TSharedPtr<FRHIGPUTextureReadback> RenderSceneToTexture(FSceneInterface * InScene,const bool bInPerformWarmup,uint32 InWarmupFrameCount,EHLODCaptureImageType InCaptureType,const FVector & InViewOrigin,const FRotator & InViewRotation,const FMatrix & InProjectionMatrix,const TSet<FPrimitiveComponentId> & InVisibleComponents,UTextureRenderTarget2D * InRenderTargetTexture)
```

AST · строки 223–325

```
225 Объявляет — const FSceneCaptureConfig& CaptureConfig = CaptureConfigs[InCaptureType];
227 Объявляет — FEngineShowFlags ShowFlags(ESFIM_Game);
228 Вызывает ApplyViewMode(CaptureConfig.ViewModeIndex, /*bPerspective=*/false, ShowFlags)
229 Вызывает ShowFlags.DisableAdvancedFeatures()
230 Вызывает ShowFlags.SetAmbientCubemap(false)
231 Вызывает ShowFlags.SetAmbientOcclusion(false)
232 Вызывает ShowFlags.SetAntiAliasing(true)
233 Вызывает ShowFlags.SetTemporalAA(false)
234 Вызывает ShowFlags.SetAtmosphere(false)
235 Вызывает ShowFlags.SetBloom(false)
236 Вызывает ShowFlags.SetCameraImperfections(false)
237 Вызывает ShowFlags.SetCapsuleShadows(false)
238 Вызывает ShowFlags.SetCloud(false)
239 Вызывает ShowFlags.SetColorGrading(false)
240 Вызывает ShowFlags.SetContactShadows(false)
241 Вызывает ShowFlags.SetDepthOfField(false)
242 Вызывает ShowFlags.SetDistanceFieldAO(false)
243 Вызывает ShowFlags.SetDynamicShadows(false)
244 Вызывает ShowFlags.SetEyeAdaptation(false)
245 Вызывает ShowFlags.SetFog(false)
246 Вызывает ShowFlags.SetGlobalIllumination(false)
247 Вызывает ShowFlags.SetGrain(false)
248 Вызывает ShowFlags.SetHighResScreenshotMask(false)
249 Вызывает ShowFlags.SetHMDDistortion(false)
250 Вызывает ShowFlags.SetIndirectLightingCache(false)
251 Вызывает ShowFlags.SetLightShafts(false)
252 Вызывает ShowFlags.SetLensFlares(false)
253 Вызывает ShowFlags.SetMotionBlur(false)
254 Вызывает ShowFlags.SetOnScreenDebug(false)
255 Вызывает ShowFlags.SetPostProcessing(true)
256 Вызывает ShowFlags.SetReflectionEnvironment(false)
257 Вызывает ShowFlags.SetScreenPercentage(false)
258 Вызывает ShowFlags.SetScreenSpaceReflections(false)
259 Вызывает ShowFlags.SetSeparateTranslucency(false)
260 Вызывает ShowFlags.SetSkyLighting(false)
261 Вызывает ShowFlags.SetStereoRendering(false)
262 Вызывает ShowFlags.SetTonemapper(false)
263 Вызывает ShowFlags.SetToneCurve(false)
264 Вызывает ShowFlags.SetVignette(false)
265 Вызывает ShowFlags.SetVolumetricFog(false)
266 Вызывает ShowFlags.SetVolumetricLightmap(false)
268 Вызывает ShowFlags.SetVisualizeBuffer(CaptureConfig.ViewModeIndex == VMI_VisualizeBuffer)
269 Вызывает ShowFlags.SetPostProcessMaterial(CaptureConfig.ViewModeIndex == VMI_VisualizeBuffer)
271 Вызывает ShowFlags.SetLighting(InCaptureType == EHLODCaptureImageType::Capture_Emissive)
274 Объявляет — static const FGameTime CaptureTime;
276 Объявляет — FTextureRenderTargetResource* RenderTargetResource = InRenderTargetTexture->GameThread_GetRenderTargetResource();
278 Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues(RenderTargetResource, InScene, ShowFlags) .SetTime(CaptureTime) .SetRealtimeUpdate(false) );
283 Вызывает ViewFamily.SetScreenPercentageInterface(new FLegacyScreenPercentageDriver(ViewFamily, 1.0f))
285 Объявляет — static const FMatrix ViewPlanesMatrix = FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1));
291 Объявляет — FSceneViewInitOptions ViewInitOptions;
292 Вызывает ViewInitOptions.SetViewRectangle(FIntRect(0, 0, InRenderTargetTexture->SizeX, InRenderTargetTexture->SizeY))
293 Записывает в ViewInitOptions.BackgroundColor значение FLinearColor(FColor(0, 0, 0, 0))
294 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
295 Записывает в ViewInitOptions.ViewOrigin значение InViewOrigin
296 Записывает в ViewInitOptions.ViewRotationMatrix значение FInverseRotationMatrix(InViewRotation) * ViewPlanesMatrix
297 Записывает в ViewInitOptions.ProjectionMatrix значение InProjectionMatrix
299 Если (InVisibleComponents.Num() > 0)
301   Записывает в ViewInitOptions.ShowOnlyPrimitives значение InVisibleComponents
304 Объявляет — FSceneView* NewView = new FSceneView(ViewInitOptions);
305 Записывает в NewView->CurrentBufferVisualizationMode значение CaptureConfig.VisualizationMode
306 Вызывает ViewFamily.Views.Add(NewView)
308 Объявляет — FCanvas Canvas(RenderTargetResource, NULL, CaptureTime, InScene->GetFeatureLevel());
310 Если (bInPerformWarmup)
312   Вызывает PerformViewWarmup(&Canvas, &ViewFamily, InWarmupFrameCount)
315 Вызывает PerformSceneRender(&Canvas, &ViewFamily)
317 Объявляет — TSharedPtr<FRHIGPUTextureReadback> ReadbackRequest = MakeShared<FRHIGPUTextureReadback>(TEXT("HLODSceneCaptureReadback"));
319 Вызывает ENQUEUE_RENDER_COMMAND(HLODSceneCapture)([ReadbackRequest = ReadbackRequest, RenderTargetResource](FRHICommandListImmediate& RHICmdList) mutable { ReadbackRequest->EnqueueCopy(RHICmdList, RenderTargetResource->GetRenderTargetTexture()); })
324 Возвращает ReadbackRequest
```

<a id="sym-185483"></a>

## RenderSceneToTexture::__anon2129cd580302

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 320 · function

```
RenderSceneToTexture::__anon2129cd580302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 320–322

```
319 Захват лямбды — [ReadbackRequest = ReadbackRequest, RenderTargetResource]
321 Вызывает ReadbackRequest->EnqueueCopy(RHICmdList, RenderTargetResource->GetRenderTargetTexture())
```

<a id="sym-185484"></a>

## SavePNG

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 327 · function

```
void SavePNG(const TArray<FColor> & InPixels,int32 InImageWidth,int32 InImageHeight,const FString & InFilename)
```

AST · строки 327–339

```
329 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SavePNG)
331 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
332 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG);
334 Если (ImageWrapper.IsValid() && ImageWrapper->SetRaw(InPixels.GetData(), InPixels.NumBytes(), InImageWidth, InImageHeight, ERGBFormat::BGRA, 8))
336   Объявляет — TArray64<uint8> RawData = ImageWrapper->GetCompressed();
337   Вызывает FFileHelper::SaveArrayToFile(RawData, *InFilename)
```

<a id="sym-185485"></a>

## AreBoxesWithinPercent

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 342 · function

```
bool AreBoxesWithinPercent(const FBox & InCandidate,const FBox & InReference,double InPercent)
```

AST · строки 342–355

```
344 Объявляет — const double Alpha = FMath::Clamp(InPercent, 0.f, 1.f);
346 Объявляет — FVector RefSize = InReference.GetSize();
347 Записывает в RefSize.X значение FMath::Max(RefSize.X, KINDA_SMALL_NUMBER)
348 Записывает в RefSize.Y значение FMath::Max(RefSize.Y, KINDA_SMALL_NUMBER)
349 Записывает в RefSize.Z значение FMath::Max(RefSize.Z, KINDA_SMALL_NUMBER)
351 Объявляет — const double WorstMin = ((InCandidate.Min - InReference.Min).GetAbs() / RefSize).GetMax();
352 Объявляет — const double WorstMax = ((InCandidate.Max - InReference.Max).GetAbs() / RefSize).GetMax();
354 Возвращает FMath::Max(WorstMin, WorstMax) <= Alpha
```

<a id="sym-185486"></a>

## UHLODRebuildPolicyImageCompare::UHLODRebuildPolicyImageCompare

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 358 · function

```
UHLODRebuildPolicyImageCompare::UHLODRebuildPolicyImageCompare(const FObjectInitializer & ObjectInitializer)
```

AST · строки 358–361

```
359 Инициализирует — : Super(ObjectInitializer)
360 Пустое тело функции.
```

<a id="sym-185487"></a>

## UHLODRebuildPolicyImageCompare::ComputeDataForRebuildPolicy

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 363 · function

```
UHLODRebuildPolicyData * UHLODRebuildPolicyImageCompare::ComputeDataForRebuildPolicy(const AWorldPartitionHLOD * InHLODActor,const TArray<UActorComponent * > & InSourceComponents,const UHLODRebuildPolicyData * InExistingPolicyData) const
```

AST с фрагментами · строки 363–551

```
365 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UHLODRebuildPolicyImageCompare::ComputeDataForRebuildPolicy)
367 Если (InSourceComponents.IsEmpty())
369   Возвращает nullptr
374 Объявляет — static IConsoleVariable* CVarPropagateAlpha = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PostProcessing.PropagateAlpha"));
375 Вызывает CVarPropagateAlpha->Set(true, EConsoleVariableFlags(ECVF_SetByCode | ECVF_Set_NoSinkCall_Unsafe))
376 Операция — ON_SCOPE_EXIT { CVarPropagateAlpha->Unset(EConsoleVariableFlags(ECVF_SetByCode | ECVF_Set_NoSinkCall_Unsafe)); }
381 Объявляет — UWorld* CaptureWorld = InSourceComponents[0]->GetWorld();
383 Вызывает PerformSceneWarmup(CaptureWorld, InSourceComponents)
385 Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
386 Объявляет — TSet<FPrimitiveComponentId> VisibleComponents;
387 Перебор — for (UActorComponent* HLODRelevantComponent : InSourceComponents)
389   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(HLODRelevantComponent))
391     Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(SceneComponent))
393       Обновляет BoundsBuilder операцией += с PrimitiveComponent->GetBounds().GetBox()
394       Вызывает VisibleComponents.Add(PrimitiveComponent->GetPrimitiveSceneId())
398 Объявляет — FBox TargetBounds = FBoxSphereBounds(BoundsBuilder).GetBox();
400 Объявляет — const UHLODRebuildPolicyImageData* ExistingPolicyData = Cast<UHLODRebuildPolicyImageData>(InExistingPolicyData);
401 Если (ExistingPolicyData)
403   Если (AreBoxesWithinPercent(TargetBounds, ExistingPolicyData->CaptureBounds, CaptureImageMargin))
405     Записывает в TargetBounds значение ExistingPolicyData->CaptureBounds
409 Объявляет — FVector CameraTarget = TargetBounds.GetCenter();
410 Объявляет — double CaptureDistance = TargetBounds.GetExtent().GetMin() + InHLODActor->GetMinVisibleDistance();
412 Объявляет — UHLODRebuildPolicyImageData* ImageData = NewObject<UHLODRebuildPolicyImageData>();
413 Записывает в ImageData->CaptureBounds значение TargetBounds
414 Вызывает ImageData->CaptureFrames.Reserve(UE_ARRAY_COUNT(CaptureAngles))
416 Объявляет — const uint32 MinImageSize = 16;
417 Объявляет — uint32 ImageSize = FMath::Clamp(GetScreenSize(TargetBounds, CaptureDistance), MinImageSize, MaxImageSize);
420 Объявляет — bool bPerformedWarmup = false;
423 Операция — struct FPendingReadback { uint32 AngleIndex; uint32 ImageIndex; UTextureRenderTarget2D* RenderTargetTexture; TSharedPtr<FRHIGPUTextureReadback> TextureReadback; TArray<FColor>& Pixels; }
433 Цикл — for (uint32 AngleIndex = 0; AngleIndex < UE_ARRAY_COUNT(CaptureAngles); ++AngleIndex)
435   Объявляет — const FRotator& CaptureAngle = CaptureAngles[AngleIndex];
437   Объявляет — FHLODCaptureFrame& CaptureFrame = ImageData->CaptureFrames.Emplace_GetRef();
439   Записывает в CaptureFrame.CameraLocation значение CameraTarget + CaptureAngle.Vector() * CaptureDistance
440   Записывает в CaptureFrame.CameraRotation значение CaptureAngle
441   Записывает в CaptureFrame.OrthoWidth значение (float)TargetBounds.GetSize().Length() * (1 + CaptureImageMargin)
444   Цикл — for (uint32 CaptureIndex = 0; CaptureIndex < EHLODCaptureImageType::Num; ++CaptureIndex)
446     Объявляет — EHLODCaptureImageType CaptureType = (EHLODCaptureImageType)CaptureIndex;
448     Объявляет — FMatrix ProjectionMatrix = BuildOrthoMatrix(CaptureFrame.OrthoWidth, CaptureFrame.OrthoWidth);
450     Объявляет — UTextureRenderTarget2D* RenderTargetTexture = NewObject<UTextureRenderTarget2D>();
451     Вызывает RenderTargetTexture->InitCustomFormat(ImageSize, ImageSize, PF_B8G8R8A8, false)
453     Объявляет — TSharedPtr<FRHIGPUTextureReadback> TextureReadback = RenderSceneToTexture( CaptureWorld->Scene, !bPerformedWarmup, WarmupFrameCount, CaptureType, CaptureFrame.CameraLocation, CaptureFrame.CameraRotation, ProjectionMatrix, VisibleComponents, RenderTargetTexture);
464     Объявляет — FPendingReadback PendingReadback = { AngleIndex, CaptureType, RenderTargetTexture, TextureReadback, CaptureFrame.Images[CaptureType].Pixels };
465     Вызывает ENQUEUE_RENDER_COMMAND(PerformReadback)( [PendingReadback, ImageSize](FRHICommandListImmediate& RHICmdList) mutable { TRACE_CPUPROFILER_EVENT_SCOPE(DrainAllReadbacks); // Wait until the GPU copy finished. while (!PendingReadback.TextureReadback->IsReady()) { RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread); FPlatformProcess::SleepNoStats(0.0f); } int32 RowPitchInPixels = 0; const void* Src = PendingReadback.TextureReadback->Lock(RowPitchInPixels); const int32 RowPitchInBytes = RowPitchInPixels * sizeof(FColor); const uint32 DstBytesPerRow = ImageSize * sizeof(FColor); PendingReadback.Pixels.SetNumUninitialized(ImageSize * ImageSize); uint8* Dst = reinterpret_cast<uint8*>(PendingReadback.Pixels.GetData()); for (uint32 y = 0; y < ImageSize; ++y) { FMemory::Memcpy(Dst + y * DstBytesPerRow, static_cast<const uint8*>(Src) + y * RowPitchInBytes, DstBytesPerRow); } PendingReadback.TextureReadback->Unlock(); })
494   Записывает в bPerformedWarmup значение true
497 Вызывает FlushRenderingCommands()
502 Вызывает ParallelFor(ImageData->CaptureFrames.Num(), [&](int32 iCaptureFrame) { FHLODCaptureFrame& CaptureFrame = ImageData->CaptureFrames[iCaptureFrame]; for (int32 ImageIndex = 0; ImageIndex < EHLODCaptureImageType::Num; ++ImageIndex) { const FSceneCaptureConfig& CaptureConfig = CaptureConfigs[ImageIndex]; FHLODCaptureImage& Image = CaptureFrame.Images[ImageIndex]; Image.Width = ImageSize; Image.Height = ImageSize; Image.BytesPerPixel = CaptureConfig.BytesPerPixel; TArray<FColor>& Pixels = Image.Pixels; TArray<FColor>& PixelsAlpha = CaptureFrame.Images[Capture_AlphaMask].Pixels; if (ImageIndex == Capture_AlphaMask) { for (int32 iPixel = 0; iPixel < Pixels.Num(); ++iPixel) { Pixels[iPixel].A = 255 - Pixels[iPixel].A; Pixels[iPixel].R = 255; Pixels[iPixel].G = 255; Pixels[iPixel].B = 255; } } else { for (int32 iPixel = 0; iPixel < Pixels.Num(); ++iPixel) { Pixels[iPixel].A = PixelsAlpha[iPixel].A; } } } })
538 Объявляет — FHLODHashBuilder HashBuilder;
539 Объявляет — const UWorldPartitionHLODSourceActors* HLODSourceActors = InHLODActor->GetSourceActors();
540 Объявляет — const UHLODLayer* HLODLayer = HLODSourceActors ? HLODSourceActors->GetHLODLayer() : nullptr;
541 Если (HLODLayer)
543   Вызывает HLODLayer->ComputeHLODHash(HashBuilder)
544   Записывает в ImageData->HLODLayerHash значение HashBuilder.GetCrc()
547 Записывает в ImageData->bNeedsDataCompression значение true
548 Записывает в ImageData->bNeedsDataDecompression значение false
550 Возвращает ImageData
```

<a id="sym-185488"></a>

## UHLODRebuildPolicyImageCompare::ComputeDataForRebuildPolicy::__anon2129cd580402

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 467 · function

```
UHLODRebuildPolicyImageCompare::ComputeDataForRebuildPolicy::__anon2129cd580402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 467–491

```
466 Захват лямбды — [PendingReadback, ImageSize]
468 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DrainAllReadbacks)
471 Цикл с условием — while (!PendingReadback.TextureReadback->IsReady())
473   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
474   Вызывает FPlatformProcess::SleepNoStats(0.0f)
477 Объявляет — int32 RowPitchInPixels = 0;
478 Объявляет — const void* Src = PendingReadback.TextureReadback->Lock(RowPitchInPixels);
479 Объявляет — const int32 RowPitchInBytes = RowPitchInPixels * sizeof(FColor);
480 Объявляет — const uint32 DstBytesPerRow = ImageSize * sizeof(FColor);
482 Вызывает PendingReadback.Pixels.SetNumUninitialized(ImageSize * ImageSize)
483 Объявляет — uint8* Dst = reinterpret_cast<uint8*>(PendingReadback.Pixels.GetData());
485 Цикл — for (uint32 y = 0; y < ImageSize; ++y)
487   Вызывает FMemory::Memcpy(Dst + y * DstBytesPerRow, static_cast<const uint8*>(Src) + y * RowPitchInBytes, DstBytesPerRow)
490 Вызывает PendingReadback.TextureReadback->Unlock()
```

<a id="sym-185489"></a>

## UHLODRebuildPolicyImageCompare::ComputeDataForRebuildPolicy::__anon2129cd580502

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 503 · function

```
UHLODRebuildPolicyImageCompare::ComputeDataForRebuildPolicy::__anon2129cd580502(int32 iCaptureFrame)
```

Лямбда AST · строки 503–536

```
502 Захват лямбды — [&]
504 Объявляет — FHLODCaptureFrame& CaptureFrame = ImageData->CaptureFrames[iCaptureFrame];
506 Цикл — for (int32 ImageIndex = 0; ImageIndex < EHLODCaptureImageType::Num; ++ImageIndex)
508   Объявляет — const FSceneCaptureConfig& CaptureConfig = CaptureConfigs[ImageIndex];
510   Объявляет — FHLODCaptureImage& Image = CaptureFrame.Images[ImageIndex];
511   Записывает в Image.Width значение ImageSize
512   Записывает в Image.Height значение ImageSize
513   Записывает в Image.BytesPerPixel значение CaptureConfig.BytesPerPixel
515   Объявляет — TArray<FColor>& Pixels = Image.Pixels;
516   Объявляет — TArray<FColor>& PixelsAlpha = CaptureFrame.Images[Capture_AlphaMask].Pixels;
518   Если (ImageIndex == Capture_AlphaMask)
520     Цикл — for (int32 iPixel = 0; iPixel < Pixels.Num(); ++iPixel)
522       Записывает в Pixels[iPixel].A значение 255 - Pixels[iPixel].A
523       Записывает в Pixels[iPixel].R значение 255
524       Записывает в Pixels[iPixel].G значение 255
525       Записывает в Pixels[iPixel].B значение 255
528   Иначе
530     Цикл — for (int32 iPixel = 0; iPixel < Pixels.Num(); ++iPixel)
532       Записывает в Pixels[iPixel].A значение PixelsAlpha[iPixel].A
```

<a id="sym-185490"></a>

## CompareStructuralSimilarity

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 554 · function

```
void CompareStructuralSimilarity(int32 InImageWidth,int32 InImageHeight,const TArray<FColor> & InPixelsA,const TArray<FColor> & InPixelsB,SetErrorFunc && InSetErrorFunc,float & OutMaxLocalDifference,float & OutGlobalDifference)
```

AST · строки 554–713

```
558 Объявляет — static const int32 BitsPerComponent = 8;
559 Объявляет — static const double K1 = 0.01;
560 Объявляет — static const double K2 = 0.03;
561 Объявляет — static const double L = (1 << BitsPerComponent) - 1;
562 Объявляет — static const double C1 = FMath::Pow(K1 * L, 2);
563 Объявляет — static const double C2 = FMath::Pow(K2 * L, 2);
565 Объявляет — double WeightedSSIM = 0.0;
566 Объявляет — double MaxWindowDSSIM = 0;
569 Объявляет — double WeightedTotalAlpha = 0.0;
573 Объявляет — constexpr int32 KernelRadius = 5;
574 Объявляет — constexpr int32 KernelSize = KernelRadius * 2 + 1;
575 Объявляет — static const TStaticArray<double, KernelSize> Kernel = [] { TStaticArray<double, KernelSize> K{}; const double Sigma = 1.5; const double TwoSigma2 = 2.0 * Sigma * Sigma; double Sum = 0.0; for (int i = -KernelRadius; i <= KernelRadius; ++i) { const double Value = FMath::Exp(-(double)(i * i) / TwoSigma2); K[i + KernelRadius] = Value; Sum += Value; } for (int i = 0; i < KernelSize; ++i) { K[i] /= Sum; } return K; }();
596 Объявляет — const FColor* PixelsA = InPixelsA.GetData();
597 Объявляет — const FColor* PixelsB = InPixelsB.GetData();
599 Цикл — for (int32 X = 0; X < InImageWidth; ++X)
601   Цикл — for (int32 Y = 0; Y < InImageHeight; ++Y)
604     Объявляет — double SumW = 0.0;
605     Объявляет — double SumA_R = 0.0, SumB_R = 0.0, SumAA_R = 0.0, SumBB_R = 0.0, SumAB_R = 0.0;
606     Объявляет — double SumA_G = 0.0, SumB_G = 0.0, SumAA_G = 0.0, SumBB_G = 0.0, SumAB_G = 0.0;
607     Объявляет — double SumA_B = 0.0, SumB_B = 0.0, SumAA_B = 0.0, SumBB_B = 0.0, SumAB_B = 0.0;
609     Цикл — for (int dy = -KernelRadius; dy <= KernelRadius; ++dy)
611       Объявляет — const int32 yy = FMath::Clamp(Y + dy, 0, InImageHeight - 1);
612       Объявляет — const double WeightY = Kernel[dy + KernelRadius];
614       Цикл — for (int dx = -KernelRadius; dx <= KernelRadius; ++dx)
616         Объявляет — const int32 xx = FMath::Clamp(X + dx, 0, InImageWidth - 1);
617         Объявляет — const double Weight = WeightY * Kernel[dx + KernelRadius];
620         Объявляет — const FColor& CA = PixelsA[xx + yy * InImageWidth];
621         Объявляет — const FColor& CB = PixelsB[xx + yy * InImageWidth];
622         Объявляет — const double AlphaA = CA.A / 255.0;
623         Объявляет — const double AlphaB = CB.A / 255.0;
624         Объявляет — const double WeightedAlpha = (AlphaA + AlphaB) - (AlphaA * AlphaB);
625         Если (WeightedAlpha > 0.0)
627           Объявляет — const double WA = Weight * WeightedAlpha;
628           Обновляет SumW операцией += с WA
630           Объявляет — const double Ar = (double)CA.R;
631           Объявляет — const double Br = (double)CB.R;
632           Обновляет SumA_R операцией += с WA * Ar
632           Обновляет SumB_R операцией += с WA * Br
632           Обновляет SumAA_R операцией += с WA * Ar * Ar
632           Обновляет SumBB_R операцией += с WA * Br * Br
632           Обновляет SumAB_R операцией += с WA * Ar * Br
634           Если (!bSingleChannel)
636             Объявляет — const double Ag = (double)CA.G;
637             Объявляет — const double Bg = (double)CB.G;
638             Обновляет SumA_G операцией += с WA * Ag
638             Обновляет SumB_G операцией += с WA * Bg
638             Обновляет SumAA_G операцией += с WA * Ag * Ag
638             Обновляет SumBB_G операцией += с WA * Bg * Bg
638             Обновляет SumAB_G операцией += с WA * Ag * Bg
640             Объявляет — const double Ab = (double)CA.B;
641             Объявляет — const double Bb = (double)CB.B;
642             Обновляет SumA_B операцией += с WA * Ab
642             Обновляет SumB_B операцией += с WA * Bb
642             Обновляет SumAA_B операцией += с WA * Ab * Ab
642             Обновляет SumBB_B операцией += с WA * Bb * Bb
642             Обновляет SumAB_B операцией += с WA * Ab * Bb
648     Объявляет — double WindowSSIM = 1.0;
649     Объявляет — double WindowDSSIM = 0.0;
650     Объявляет — double WindowAlphaWeight = 0.0;
653     Если (SumW > 0.0)
655       Объявляет — auto ChannelSSIM = [&](double SumA, double SumB, double SumAA, double SumBB, double SumAB) -> double { const double AverageAChannel = SumA / SumW; const double AverageBChannel = SumB / SumW; double VarianceAChannel = SumAA / SumW - AverageAChannel * AverageAChannel; double VarianceBChannel = SumBB / SumW - AverageBChannel * AverageBChannel; double CovarianceABChannel = SumAB / SumW - AverageAChannel * AverageBChannel; VarianceAChannel = FMath::Max(0.0, VarianceAChannel); VarianceBChannel = FMath::Max(0.0, VarianceBChannel); const double LuminanceChannel = (2.0 * AverageAChannel * AverageBChannel + C1) / (AverageAChannel * AverageAChannel + AverageBChannel * AverageBChannel + C1); const double ContrastChannel = (2.0 * CovarianceABChannel + C2) / (VarianceAChannel + VarianceBChannel + C2); return LuminanceChannel * ContrastChannel; };
673       Объявляет — const double SSIM_R = ChannelSSIM(SumA_R, SumB_R, SumAA_R, SumBB_R, SumAB_R);
675       Если (!bSingleChannel)
677         Объявляет — const double SSIM_G = ChannelSSIM(SumA_G, SumB_G, SumAA_G, SumBB_G, SumAB_G);
678         Объявляет — const double SSIM_B = ChannelSSIM(SumA_B, SumB_B, SumAA_B, SumBB_B, SumAB_B);
679         Записывает в WindowSSIM значение (SSIM_R + SSIM_G + SSIM_B) / 3.0
681       Иначе
683         Записывает в WindowSSIM значение SSIM_R
687       Объявляет — const FColor& CA = PixelsA[X + Y * InImageWidth];
688       Объявляет — const FColor& CB = PixelsB[X + Y * InImageWidth];
689       Объявляет — const double AlphaA = CA.A / 255.0;
690       Объявляет — const double AlphaB = CB.A / 255.0;
691       Объявляет — const double WeightedAlpha = (AlphaA + AlphaB) - (AlphaA * AlphaB);
692       Записывает в WindowAlphaWeight значение WeightedAlpha
695     Записывает в WindowSSIM значение FMath::Clamp(WindowSSIM, -1.0, 1.0)
696     Записывает в WindowDSSIM значение (1 - WindowSSIM) / 2
698     Вызывает InSetErrorFunc(X, Y, WindowDSSIM)
700     Записывает в MaxWindowDSSIM значение FMath::Max(MaxWindowDSSIM, WindowDSSIM)
703     Обновляет WeightedSSIM операцией += с WindowSSIM * WindowAlphaWeight
704     Обновляет WeightedTotalAlpha операцией += с WindowAlphaWeight
708 Объявляет — double SSIM = (WeightedTotalAlpha > 0.0) ? (WeightedSSIM / WeightedTotalAlpha) : 1.0;
709 Объявляет — double DSSIM = (1.0 - SSIM) / 2.0;
711 Записывает в OutMaxLocalDifference значение (float)FMath::Clamp(MaxWindowDSSIM, 0.0, 1.0)
712 Записывает в OutGlobalDifference значение (float)FMath::Clamp(DSSIM, 0.0, 1.0)
```

<a id="sym-185491"></a>

## CompareStructuralSimilarity::__anon2129cd580602

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 576 · function

```
CompareStructuralSimilarity::__anon2129cd580602
```

Лямбда AST · строки 576–592

```
575 Захват лямбды — []
577 Объявляет — TStaticArray<double, KernelSize> K{};
578 Объявляет — const double Sigma = 1.5;
579 Объявляет — const double TwoSigma2 = 2.0 * Sigma * Sigma;
580 Объявляет — double Sum = 0.0;
581 Цикл — for (int i = -KernelRadius; i <= KernelRadius; ++i)
583   Объявляет — const double Value = FMath::Exp(-(double)(i * i) / TwoSigma2);
584   Записывает в K[i + KernelRadius] значение Value
585   Обновляет Sum операцией += с Value
587 Цикл — for (int i = 0; i < KernelSize; ++i)
589   Обновляет K[i] операцией /= с Sum
591 Возвращает K
```

<a id="sym-185492"></a>

## CompareStructuralSimilarity::__anon2129cd580702

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 656 · function

```
double CompareStructuralSimilarity::__anon2129cd580702(double SumA, double SumB, double SumAA, double SumBB, double SumAB)
```

Лямбда AST · строки 656–671

```
655 Захват лямбды — [&]
657 Объявляет — const double AverageAChannel = SumA / SumW;
658 Объявляет — const double AverageBChannel = SumB / SumW;
660 Объявляет — double VarianceAChannel = SumAA / SumW - AverageAChannel * AverageAChannel;
661 Объявляет — double VarianceBChannel = SumBB / SumW - AverageBChannel * AverageBChannel;
662 Объявляет — double CovarianceABChannel = SumAB / SumW - AverageAChannel * AverageBChannel;
664 Записывает в VarianceAChannel значение FMath::Max(0.0, VarianceAChannel)
665 Записывает в VarianceBChannel значение FMath::Max(0.0, VarianceBChannel)
667 Объявляет — const double LuminanceChannel = (2.0 * AverageAChannel * AverageBChannel + C1) / (AverageAChannel * AverageAChannel + AverageBChannel * AverageBChannel + C1);
668 Объявляет — const double ContrastChannel = (2.0 * CovarianceABChannel + C2) / (VarianceAChannel + VarianceBChannel + C2);
670 Возвращает LuminanceChannel * ContrastChannel
```

<a id="sym-185493"></a>

## Compare

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 727 · function

```
FComparisonResult Compare(const FHLODCaptureFrame & InFrameA,const FHLODCaptureFrame & InFrameB,uint32 InCaptureFrameIdx,EHLODCaptureImageType InImageType,bool bInGatherErrorImage)
```

AST · строки 727–766

```
729 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CompareStructuralSimilarity)
731 Объявляет — FComparisonResult ComparisonResult;
732 Записывает в ComparisonResult.ImageA значение &InFrameA.Images[InImageType]
733 Записывает в ComparisonResult.ImageB значение &InFrameB.Images[InImageType]
734 Записывает в ComparisonResult.CaptureType значение InImageType
735 Записывает в ComparisonResult.ComparisonName значение FString::Printf(TEXT("Frame%d_%s"), InCaptureFrameIdx, CaptureConfigs[InImageType].CaptureName)
737 Вызывает check(ComparisonResult.ImageA->Width == ComparisonResult.ImageB->Width)
738 Вызывает check(ComparisonResult.ImageA->Height == ComparisonResult.ImageB->Height)
740 Если (bInGatherErrorImage)
742   Вызывает ComparisonResult.ErrorResult.SetNumUninitialized(ComparisonResult.ImageA->Width * ComparisonResult.ImageA->Height)
745 Объявляет — auto SetError = [&](int32 x, int32 y, double WindowDSSIM) { if (bInGatherErrorImage) { uint8 QuantizedError = FColor::QuantizeUNormFloatTo8((float)WindowDSSIM); FColor ErrorColor(QuantizedError, QuantizedError, QuantizedError, 255); ComparisonResult.ErrorResult[y * ComparisonResult.ImageA->Width + x] = ErrorColor; } };
755 Объявляет — const bool bSingleChannel = ComparisonResult.ImageA->BytesPerPixel == 1;
756 Если (bSingleChannel)
758   Вызывает CompareStructuralSimilarity<true>(ComparisonResult.ImageA->Width, ComparisonResult.ImageA->Height, ComparisonResult.ImageA->Pixels, ComparisonResult.ImageB->Pixels, SetError, ComparisonResult.MaxLocalDSSIM, ComparisonResult.DSSIM)
760 Иначе
762   Вызывает CompareStructuralSimilarity<false>(ComparisonResult.ImageA->Width, ComparisonResult.ImageA->Height, ComparisonResult.ImageA->Pixels, ComparisonResult.ImageB->Pixels, SetError, ComparisonResult.MaxLocalDSSIM, ComparisonResult.DSSIM)
765 Возвращает ComparisonResult
```

<a id="sym-185494"></a>

## Compare::__anon2129cd580802

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 746 · function

```
Compare::__anon2129cd580802(int32 x, int32 y, double WindowDSSIM)
```

Лямбда AST · строки 746–753

```
745 Захват лямбды — [&]
747 Если (bInGatherErrorImage)
749   Объявляет — uint8 QuantizedError = FColor::QuantizeUNormFloatTo8((float)WindowDSSIM);
750   Объявляет — FColor ErrorColor(QuantizedError, QuantizedError, QuantizedError, 255);
751   Записывает в ComparisonResult.ErrorResult[y * ComparisonResult.ImageA->Width + x] значение ErrorColor
```

<a id="sym-185495"></a>

## ExecuteDebugComparison

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 768 · function

```
void ExecuteDebugComparison(const TArray<FComparisonResult> & InComparisonResults,float MaximumLocalErrorTolerance,float MaximumGlobalErrorTolerance)
```

AST · строки 768–841

```
770 Объявляет — const FString RunLabel = TEXT("HLOD_") + FDateTime::Now().ToString(TEXT("%Y-%m-%d_%H-%M-%S"));
771 Объявляет — const FString ReportsRoot = FPaths::AutomationReportsDir();
772 Объявляет — const FString ImportRoot = FPaths::Combine(ReportsRoot, RunLabel);
773 Объявляет — const FString SubjectName = TEXT("HLOD");
775 Объявляет — auto MakePathRelative = [&](const FString& Abs) { FString Rel = Abs; FPaths::MakePathRelativeTo(Rel, *ImportRoot); return Rel; };
782 Перебор — for (const FComparisonResult& ComparisonResult : InComparisonResults)
784   Объявляет — const FString PairName = ComparisonResult.ComparisonName;
785   Объявляет — const FString ReportDir = FPaths::Combine(ImportRoot, PairName);
786   Объявляет — const FString OldImagePath = FPaths::Combine(ReportDir, TEXT("Approved.png"));
787   Объявляет — const FString NewImagePath = FPaths::Combine(ReportDir, TEXT("Incoming.png"));
788   Объявляет — const FString DeltaPath = FPaths::Combine(ReportDir, TEXT("Delta.png"));
789   Объявляет — const FString JsonPath = FPaths::Combine(ReportDir, TEXT("Report.json"));
791   Вызывает IFileManager::Get().MakeDirectory(*ReportDir, /*Tree=*/true)
793   Вызывает SavePNG(ComparisonResult.ImageA->Pixels, ComparisonResult.ImageA->Width, ComparisonResult.ImageA->Height, OldImagePath)
794   Вызывает SavePNG(ComparisonResult.ImageB->Pixels, ComparisonResult.ImageB->Width, ComparisonResult.ImageB->Height, NewImagePath)
795   Вызывает SavePNG(ComparisonResult.ErrorResult, ComparisonResult.ImageA->Width, ComparisonResult.ImageA->Height, DeltaPath)
797   Объявляет — FImageComparisonResult Result;
798   Записывает в Result.ApprovedFilePath значение OldImagePath
799   Записывает в Result.ReportApprovedFilePath значение MakePathRelative(OldImagePath)
800   Записывает в Result.IncomingFilePath значение NewImagePath
801   Записывает в Result.ReportIncomingFilePath значение MakePathRelative(NewImagePath)
802   Записывает в Result.ComparisonFilePath значение DeltaPath
803   Записывает в Result.ReportComparisonFilePath значение MakePathRelative(DeltaPath)
805   Записывает в Result.ScreenshotPath значение PairName
806   Записывает в Result.IdealApprovedFolderPath значение FPaths::GetPath(OldImagePath)
807   Записывает в Result.CreationTime значение FDateTime::Now()
808   Записывает в Result.bSkipAttachingImages значение false
810   Записывает в Result.MaxLocalDifference значение ComparisonResult.MaxLocalDSSIM
811   Записывает в Result.GlobalDifference значение ComparisonResult.DSSIM
813   Объявляет — FImageTolerance ImageTolerance;
814   Записывает в ImageTolerance.IgnoreAntiAliasing значение true
815   Записывает в ImageTolerance.IgnoreColors значение true
816   Записывает в ImageTolerance.MaximumGlobalError значение MaximumGlobalErrorTolerance
817   Записывает в ImageTolerance.MaximumLocalError значение MaximumLocalErrorTolerance
818   Записывает в Result.Tolerance значение ImageTolerance
820   Объявляет — FString Json;
821   Если (FJsonObjectConverter::UStructToJsonObjectString(Result, Json))
823     Вызывает FFileHelper::SaveStringToFile(Json, *JsonPath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
827 Объявляет — IScreenShotToolsModule& Tools = FModuleManager::LoadModuleChecked<IScreenShotToolsModule>("ScreenShotComparisonTools");
828 Объявляет — IScreenShotManagerPtr Manager = Tools.GetScreenShotManager();
829 Вызывает Manager->OpenComparisonReportsAsync(ImportRoot)
831 Объявляет — IScreenShotComparisonModule& ComparisonUI = FModuleManager::LoadModuleChecked<IScreenShotComparisonModule>("ScreenShotComparison");
833 Объявляет — TSharedRef<SWidget> Browser = ComparisonUI.CreateScreenShotComparison(Manager.ToSharedRef());
835 Объявляет — TSharedRef<SWindow> Win = SNew(SWindow) .Title(FText::FromString(TEXT("Image Comparison"))) .ClientSize(FVector2D(1200, 800)) [Browser];
840 Вызывает FSlateApplication::Get().AddWindow(Win)
```

<a id="sym-185496"></a>

## ExecuteDebugComparison::__anon2129cd580902

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 776 · function

```
ExecuteDebugComparison::__anon2129cd580902(const FString& Abs)
```

Лямбда AST · строки 776–780

```
775 Захват лямбды — [&]
777 Объявляет — FString Rel = Abs;
778 Вызывает FPaths::MakePathRelativeTo(Rel, *ImportRoot)
779 Возвращает Rel
```

<a id="sym-185497"></a>

## UHLODRebuildPolicyImageCompare::Evaluate

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 844 · function

```
EHLODRebuildPolicyDecision UHLODRebuildPolicyImageCompare::Evaluate(const AWorldPartitionHLOD * InHLODActor,const UHLODRebuildPolicyData * InOldData,const UHLODRebuildPolicyData * InNewData,FString & OutReason) const
```

AST · строки 844–953

```
846 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UHLODRebuildPolicyImageCompare::Evaluate)
848 Объявляет — const UHLODRebuildPolicyImageData* OldData = Cast<UHLODRebuildPolicyImageData>(InOldData);
849 Объявляет — const UHLODRebuildPolicyImageData* NewData = CastChecked<UHLODRebuildPolicyImageData>(InNewData);
851 Если (OldData == nullptr)
853   Записывает в OutReason значение TEXT("no old data to compare with")
854   Возвращает EHLODRebuildPolicyDecision::None
862 Если (OldData->HLODLayerHash != NewData->HLODLayerHash)
864   Записывает в OutReason значение TEXT("hlod layer settings were modified")
865   Возвращает EHLODRebuildPolicyDecision::ApproveRebuild
868 Если (OldData->CaptureFrames.Num() != NewData->CaptureFrames.Num())
870   Записывает в OutReason значение FString::Printf(TEXT("number of frames to compare differ, %d vs %d"), OldData->CaptureFrames.Num(), NewData->CaptureFrames.Num())
871   Возвращает EHLODRebuildPolicyDecision::None
874 Цикл — for (int32 CaptureFrameIdx = 0; CaptureFrameIdx < OldData->CaptureFrames.Num(); ++CaptureFrameIdx)
876   Объявляет — const FHLODCaptureFrame& FrameA = OldData->CaptureFrames[CaptureFrameIdx];
877   Объявляет — const FHLODCaptureFrame& FrameB = NewData->CaptureFrames[CaptureFrameIdx];
879   Цикл — for (int32 ImageIdx = 0; ImageIdx < EHLODCaptureImageType::Num; ++ImageIdx)
881     Объявляет — const FHLODCaptureImage& ImageA = FrameA.Images[ImageIdx];
882     Объявляет — const FHLODCaptureImage& ImageB = FrameB.Images[ImageIdx];
884     Если ((ImageA.Width != ImageB.Width) || (ImageA.Height != ImageB.Height))
886       Записывает в OutReason значение FString::Printf(TEXT("image sizes differ, %dx%d vs %dx%d"), ImageA.Width, ImageA.Height, ImageB.Width, ImageB.Height)
887       Возвращает EHLODRebuildPolicyDecision::None
890     Если (ImageA.BytesPerPixel != ImageB.BytesPerPixel)
892       Записывает в OutReason значение FString::Printf(TEXT("image bpp differ, %d vs %d"), ImageA.BytesPerPixel, ImageB.BytesPerPixel)
893       Возвращает EHLODRebuildPolicyDecision::None
899 Объявляет — bool bDataValid = true;
900 Обновляет bDataValid операцией &= с OldData->DecompressData()
901 Обновляет bDataValid операцией &= с NewData->DecompressData()
902 Если (!bDataValid)
904   Записывает в OutReason значение TEXT("failed to decompress data")
905   Возвращает EHLODRebuildPolicyDecision::None
908 Объявляет — const int32 NumFrames = OldData->CaptureFrames.Num();
909 Объявляет — const int32 NumComparisonPerFrame = (EHLODCaptureImageType::Num - 1);
911 Объявляет — TArray<FComparisonResult> ComparisonResults;
912 Вызывает ComparisonResults.SetNum(NumFrames * NumComparisonPerFrame)
914 Вызывает ParallelFor(ComparisonResults.Num(), [&](int32 Idx) { int32 CaptureFrameIdx = Idx / NumComparisonPerFrame; const FHLODCaptureFrame& FrameA = OldData->CaptureFrames[CaptureFrameIdx]; const FHLODCaptureFrame& FrameB = NewData->CaptureFrames[CaptureFrameIdx]; EHLODCaptureImageType ImageIdx = (EHLODCaptureImageType)((Idx % NumComparisonPerFrame) + 1); // +1 as we do not compare the alpha mask directly ComparisonResults[Idx] = Compare(FrameA, FrameB, CaptureFrameIdx, ImageIdx, GWorldPartitionHLODRebuildPolicyImageCompareDebugImageDiff); })
926 Если (GWorldPartitionHLODRebuildPolicyImageCompareDebugImageDiff)
928   Вызывает ExecuteDebugComparison(ComparisonResults, MaximumLocalError, MaximumGlobalError)
931 Объявляет — double MaxLocalDiff = 0.0f;
932 Объявляет — double MaxGlobalDiff = 0.0f;
933 Перебор — for (const FComparisonResult& ComparisonResult : ComparisonResults)
935   Записывает в MaxLocalDiff значение FMath::Max(MaxLocalDiff, ComparisonResult.MaxLocalDSSIM)
936   Записывает в MaxGlobalDiff значение FMath::Max(MaxGlobalDiff, ComparisonResult.DSSIM)
939 Если (MaxGlobalDiff > MaximumGlobalError)
941   Записывает в OutReason значение FString::Printf(TEXT("global diff: %.2f%% > thres: %.2f%%"), MaxGlobalDiff * 100, MaximumGlobalError * 100)
942   Возвращает EHLODRebuildPolicyDecision::ApproveRebuild
945 Если (MaxLocalDiff > MaximumLocalError)
947   Записывает в OutReason значение FString::Printf(TEXT("local diff: %.2f%% > thres: %.2f%%"), MaxLocalDiff * 100, MaximumLocalError * 100)
948   Возвращает EHLODRebuildPolicyDecision::ApproveRebuild
951 Записывает в OutReason значение FString::Printf(TEXT("global diff: %.2f%% < thres: %.2f%%, local diff: %.2f%% < thres: %.2f%%"), MaxGlobalDiff * 100, MaximumGlobalError * 100, MaxLocalDiff * 100, MaximumLocalError * 100)
952 Возвращает EHLODRebuildPolicyDecision::RejectRebuild
```

<a id="sym-185498"></a>

## UHLODRebuildPolicyImageCompare::Evaluate::__anon2129cd580a02

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 915 · function

```
UHLODRebuildPolicyImageCompare::Evaluate::__anon2129cd580a02(int32 Idx)
```

Лямбда AST · строки 915–923

```
914 Захват лямбды — [&]
916 Объявляет — int32 CaptureFrameIdx = Idx / NumComparisonPerFrame;
917 Объявляет — const FHLODCaptureFrame& FrameA = OldData->CaptureFrames[CaptureFrameIdx];
918 Объявляет — const FHLODCaptureFrame& FrameB = NewData->CaptureFrames[CaptureFrameIdx];
920 Объявляет — EHLODCaptureImageType ImageIdx = (EHLODCaptureImageType)((Idx % NumComparisonPerFrame) + 1);
922 Записывает в ComparisonResults[Idx] значение Compare(FrameA, FrameB, CaptureFrameIdx, ImageIdx, GWorldPartitionHLODRebuildPolicyImageCompareDebugImageDiff)
```

<a id="sym-185499"></a>

## UHLODRebuildPolicyImageData::PreSave

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 955 · function

```
void UHLODRebuildPolicyImageData::PreSave(FObjectPreSaveContext InObjectSaveContext)
```

AST · строки 955–965

```
957 Вызывает Super::PreSave(InObjectSaveContext)
959 Если (InObjectSaveContext.IsFromAutoSave())
961   Завершает вызов без значения
964 Вызывает CompressData()
```

<a id="sym-185500"></a>

## UHLODRebuildPolicyImageData::CompressData

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 970 · function

```
void UHLODRebuildPolicyImageData::CompressData() const
```

AST · строки 970–1054

```
972 Если (!bNeedsDataCompression)
974   Завершает вызов без значения
977 Объявляет — UHLODRebuildPolicyImageData& MutableThis = *const_cast<UHLODRebuildPolicyImageData*>(this);
980 Вызывает ParallelFor(CaptureFrames.Num(), [&](int32 AngleIndex) { FHLODCaptureFrame& CaptureFrame = MutableThis.CaptureFrames[AngleIndex]; for (uint32 ImageIndex = 0; ImageIndex < EHLODCaptureImageType::Num; ++ImageIndex) { FHLODCaptureImage& CaptureImage = CaptureFrame.Images[ImageIndex]; if (!CaptureImage.Pixels.IsEmpty()) { uint8 DataVersion = HLOD_IMAGE_COMPARISON_DATA_VERSION; FAnsiString ImageTypeString(StaticEnum<EHLODCaptureImageType>()->GetNameStringByValue(ImageIndex)); FAnsiString ImageName = FAnsiString::Printf("Angle%d_%s", AngleIndex, *ImageTypeString); int32 ImageNameLen = ImageName.Len(); int32 UncompressedSize = CaptureImage.Pixels.Num() * CaptureImage.BytesPerPixel; TArray<uint8> UncompressedBuffer; UncompressedBuffer.SetNumUninitialized(UncompressedSize); if (ImageIndex == Capture_AlphaMask) { for (int32 iPixel = 0; iPixel < CaptureImage.Pixels.Num(); ++iPixel) { UncompressedBuffer[iPixel] = CaptureImage.Pixels[iPixel].A; } } else if (CaptureImage.BytesPerPixel == 1) { for (int32 iPixel = 0; iPixel < CaptureImage.Pixels.Num(); ++iPixel) { UncompressedBuffer[iPixel] = CaptureImage.Pixels[iPixel].R; } } else if (CaptureImage.BytesPerPixel == 3) { for (int32 iPixel = 0; iPixel < CaptureImage.Pixels.Num(); ++iPixel) { UncompressedBuffer[iPixel * 3 + 0] = CaptureImage.Pixels[iPixel].R; UncompressedBuffer[iPixel * 3 + 1] = CaptureImage.Pixels[iPixel].G; UncompressedBuffer[iPixel * 3 + 2] = CaptureImage.Pixels[iPixel].B; } } else { checkNoEntry(); } TArray<uint8> CompressedBuffer; CompressedBuffer.SetNumUninitialized(UncompressedSize); int32 CompressedSize = UncompressedSize; FCompression::CompressMemory(NAME_Zlib, CompressedBuffer.GetData(), CompressedSize, UncompressedBuffer.GetData(), UncompressedSize, COMPRESS_BiasSize); CompressedBuffer.SetNum(CompressedSize); // Write all the info to a buffer that can be read easily outside of UE FMemoryWriter MemoryWriter(CaptureImage.PixelsCompressed); MemoryWriter.Serialize((void*)HLOD_IMAGE_COMPARISON_MAGIC_MARKER, sizeof(HLOD_IMAGE_COMPARISON_MAGIC_MARKER) - 1); MemoryWriter << DataVersion; MemoryWriter << ImageNameLen; MemoryWriter.Serialize((void*)*ImageName, ImageNameLen); MemoryWriter << CaptureImage.Width; MemoryWriter << CaptureImage.Height; MemoryWriter << CaptureImage.BytesPerPixel; MemoryWriter << UncompressedSize; MemoryWriter << CompressedBuffer; } else { CaptureImage.PixelsCompressed.Empty(); } } })
1053 Записывает в MutableThis.bNeedsDataCompression значение false
```

<a id="sym-185501"></a>

## UHLODRebuildPolicyImageData::CompressData::__anon2129cd580b02

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 981 · function

```
UHLODRebuildPolicyImageData::CompressData::__anon2129cd580b02(int32 AngleIndex)
```

Лямбда AST · строки 981–1051

```
980 Захват лямбды — [&]
982 Объявляет — FHLODCaptureFrame& CaptureFrame = MutableThis.CaptureFrames[AngleIndex];
984 Цикл — for (uint32 ImageIndex = 0; ImageIndex < EHLODCaptureImageType::Num; ++ImageIndex)
986   Объявляет — FHLODCaptureImage& CaptureImage = CaptureFrame.Images[ImageIndex];
988   Если (!CaptureImage.Pixels.IsEmpty())
990     Объявляет — uint8 DataVersion = HLOD_IMAGE_COMPARISON_DATA_VERSION;
992     Объявляет — FAnsiString ImageTypeString(StaticEnum<EHLODCaptureImageType>()->GetNameStringByValue(ImageIndex));
993     Объявляет — FAnsiString ImageName = FAnsiString::Printf("Angle%d_%s", AngleIndex, *ImageTypeString);
994     Объявляет — int32 ImageNameLen = ImageName.Len();
995     Объявляет — int32 UncompressedSize = CaptureImage.Pixels.Num() * CaptureImage.BytesPerPixel;
997     Объявляет — TArray<uint8> UncompressedBuffer;
998     Вызывает UncompressedBuffer.SetNumUninitialized(UncompressedSize)
1000     Если (ImageIndex == Capture_AlphaMask)
1002       Цикл — for (int32 iPixel = 0; iPixel < CaptureImage.Pixels.Num(); ++iPixel)
1004         Записывает в UncompressedBuffer[iPixel] значение CaptureImage.Pixels[iPixel].A
1007     Иначе
1007       Если (CaptureImage.BytesPerPixel == 1)
1009         Цикл — for (int32 iPixel = 0; iPixel < CaptureImage.Pixels.Num(); ++iPixel)
1011           Записывает в UncompressedBuffer[iPixel] значение CaptureImage.Pixels[iPixel].R
1014       Иначе
1014         Если (CaptureImage.BytesPerPixel == 3)
1016           Цикл — for (int32 iPixel = 0; iPixel < CaptureImage.Pixels.Num(); ++iPixel)
1018             Записывает в UncompressedBuffer[iPixel * 3 + 0] значение CaptureImage.Pixels[iPixel].R
1019             Записывает в UncompressedBuffer[iPixel * 3 + 1] значение CaptureImage.Pixels[iPixel].G
1020             Записывает в UncompressedBuffer[iPixel * 3 + 2] значение CaptureImage.Pixels[iPixel].B
1023         Иначе
1025           Вызывает checkNoEntry()
1028     Объявляет — TArray<uint8> CompressedBuffer;
1029     Вызывает CompressedBuffer.SetNumUninitialized(UncompressedSize)
1030     Объявляет — int32 CompressedSize = UncompressedSize;
1031     Вызывает FCompression::CompressMemory(NAME_Zlib, CompressedBuffer.GetData(), CompressedSize, UncompressedBuffer.GetData(), UncompressedSize, COMPRESS_BiasSize)
1032     Вызывает CompressedBuffer.SetNum(CompressedSize)
1035     Объявляет — FMemoryWriter MemoryWriter(CaptureImage.PixelsCompressed);
1036     Вызывает MemoryWriter.Serialize((void*)HLOD_IMAGE_COMPARISON_MAGIC_MARKER, sizeof(HLOD_IMAGE_COMPARISON_MAGIC_MARKER) - 1)
1037     Операция — MemoryWriter << DataVersion
1038     Операция — MemoryWriter << ImageNameLen
1039     Вызывает MemoryWriter.Serialize((void*)*ImageName, ImageNameLen)
1040     Операция — MemoryWriter << CaptureImage.Width
1041     Операция — MemoryWriter << CaptureImage.Height
1042     Операция — MemoryWriter << CaptureImage.BytesPerPixel
1043     Операция — MemoryWriter << UncompressedSize
1044     Операция — MemoryWriter << CompressedBuffer
1046   Иначе
1048     Вызывает CaptureImage.PixelsCompressed.Empty()
```

<a id="sym-185502"></a>

## UHLODRebuildPolicyImageData::DecompressData

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 1056 · function

```
bool UHLODRebuildPolicyImageData::DecompressData() const
```

AST · строки 1056–1208

```
1058 Если (!bNeedsDataDecompression)
1060   Возвращает true
1063 Объявляет — UHLODRebuildPolicyImageData& MutableThis = *const_cast<UHLODRebuildPolicyImageData*>(this);
1065 Объявляет — TAtomic<uint32> ErrorCount(0);
1067 Вызывает ParallelFor(CaptureFrames.Num(), [&](int32 AngleIndex) { FHLODCaptureFrame& CaptureFrame = MutableThis.CaptureFrames[AngleIndex]; for (uint32 ImageIndex = 0; ImageIndex < EHLODCaptureImageType::Num; ++ImageIndex) { FHLODCaptureImage& CaptureImage = CaptureFrame.Images[ImageIndex]; // Clear any stale data CaptureImage.Pixels.Reset(); // Nothing to do? if (CaptureImage.PixelsCompressed.IsEmpty()) { ErrorCount++; continue; } FMemoryReader Reader(CaptureImage.PixelsCompressed, /*bIsPersistent*/ true); // Validate header if (Reader.TotalSize() < sizeof(HLOD_IMAGE_COMPARISON_MAGIC_MARKER) - 1) { UE_LOGF(LogTemp, Warning, "HLOD image buffer too small (angle %d, image %d).", AngleIndex, ImageIndex); ErrorCount++; continue; } ANSICHAR Header[sizeof(HLOD_IMAGE_COMPARISON_MAGIC_MARKER)] = { 0 }; Reader.Serialize(Header, sizeof(HLOD_IMAGE_COMPARISON_MAGIC_MARKER) - 1); if (FCStringAnsi::Strncmp(Header, HLOD_IMAGE_COMPARISON_MAGIC_MARKER, sizeof(HLOD_IMAGE_COMPARISON_MAGIC_MARKER) - 1) != 0) { UE_LOGF(LogTemp, Warning, "HLOD image header mismatch (angle %d, image %d).", AngleIndex, ImageIndex); ErrorCount++; continue; } // Version - Currently unused but might be useful to extend/modify the stored data in the future uint8 DataVersion = HLOD_IMAGE_COMPARISON_DATA_VERSION; Reader << DataVersion; // Image name (discarded after read; only used for external tooling) int32 ImageNameLen = 0; Reader << ImageNameLen; if (ImageNameLen < 0 || (int64)Reader.Tell() + ImageNameLen >(int64)Reader.TotalSize()) { UE_LOGF(LogTemp, Warning, "Invalid image name length (angle %d, image %d).", AngleIndex, ImageIndex); ErrorCount++; continue; } if (ImageNameLen > 0) { TArray<ANSICHAR> NameBytes; NameBytes.SetNumUninitialized(ImageNameLen); Reader.Serialize(NameBytes.GetData(), ImageNameLen); } // Dimensions int32 Width; int32 Height; uint8 BytesPerPixel; Reader << Width; Reader << Height; Reader << BytesPerPixel; check(CaptureImage.Width == Width); check(CaptureImage.Height == Height); check(CaptureImage.BytesPerPixel == BytesPerPixel); // Uncompressed size int32 UncompressedSize = 0; Reader << UncompressedSize; // Compressed payload (serialized TArray<uint8>) TArray<uint8> CompressedBuffer; Reader << CompressedBuffer; // Inflate if (UncompressedSize <= 0 || CompressedBuffer.Num() <= 0) { UE_LOGF(LogTemp, Warning, "Invalid sizes while decompressing HLOD image (angle %d, image %d).", AngleIndex, ImageIndex); ErrorCount++; continue; } TArray<uint8> UncompressedBuffer; UncompressedBuffer.SetNumUninitialized(UncompressedSize); int32 OutSize = UncompressedSize; const bool bOk = FCompression::UncompressMemory(NAME_Zlib, UncompressedBuffer.GetData(), OutSize, CompressedBuffer.GetData(),CompressedBuffer.Num()); if (!bOk || OutSize != UncompressedSize) { UE_LOGF(LogTemp, Warning, "Failed to uncompress HLOD image (angle %d, image %d).", AngleIndex, ImageIndex); CaptureImage.Pixels.Empty(); ErrorCount++; continue; } CaptureImage.Pixels.SetNumUninitialized(Width * Height); if (ImageIndex == Capture_AlphaMask) { for (int32 iPixel = 0; iPixel < CaptureImage.Pixels.Num(); ++iPixel) { CaptureImage.Pixels[iPixel] = FColor(255, 255, 255, UncompressedBuffer[iPixel]); } } else if (CaptureImage.BytesPerPixel == 1) { for (int32 iPixel = 0; iPixel < CaptureImage.Pixels.Num(); ++iPixel) { const uint8 R = UncompressedBuffer[iPixel]; const uint8 A = CaptureFrame.Images[Capture_AlphaMask].Pixels[iPixel].A; // Safe to dereference as it's the first image processed
					CaptureImage.Pixels[iPixel] = FColor(R, R, R, A);
				}
			}
			else if (CaptureImage.BytesPerPixel == 3)
			{
				for (int32 iPixel = 0; iPixel < CaptureImage.Pixels.Num(); ++iPixel)
				{
					const uint8 R = UncompressedBuffer[iPixel * CaptureImage.BytesPerPixel + 0];
					const uint8 G = UncompressedBuffer[iPixel * CaptureImage.BytesPerPixel + 1];
					const uint8 B = UncompressedBuffer[iPixel * CaptureImage.BytesPerPixel + 2];
					const uint8 A = CaptureFrame.Images[Capture_AlphaMask].Pixels[iPixel].A; // Safe to dereference as it's the first image processed CaptureImage.Pixels[iPixel] = FColor(R, G, B, A); } } else { checkNoEntry(); ErrorCount++; } } })
1205 Записывает в MutableThis.bNeedsDataDecompression значение false
1207 Возвращает ErrorCount == 0
```

<a id="sym-185503"></a>

## UHLODRebuildPolicyImageData::DecompressData::__anon2129cd580c02

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.cpp, строка 1068 · function

```
UHLODRebuildPolicyImageData::DecompressData::__anon2129cd580c02(int32 AngleIndex)
```

Лямбда AST · строки 1068–1203

```
1067 Захват лямбды — [&]
1069 Объявляет — FHLODCaptureFrame& CaptureFrame = MutableThis.CaptureFrames[AngleIndex];
1071 Цикл — for (uint32 ImageIndex = 0; ImageIndex < EHLODCaptureImageType::Num; ++ImageIndex)
1073   Объявляет — FHLODCaptureImage& CaptureImage = CaptureFrame.Images[ImageIndex];
1076   Вызывает CaptureImage.Pixels.Reset()
1079   Если (CaptureImage.PixelsCompressed.IsEmpty())
1081     Операция — ErrorCount++
1082     Переходит к следующей итерации — continue;
1085   Объявляет — FMemoryReader Reader(CaptureImage.PixelsCompressed, /*bIsPersistent*/ true);
1088   Если (Reader.TotalSize() < sizeof(HLOD_IMAGE_COMPARISON_MAGIC_MARKER) - 1)
1090     Вызывает UE_LOGF(LogTemp, Warning, "HLOD image buffer too small (angle %d, image %d).", AngleIndex, ImageIndex)
1091     Операция — ErrorCount++
1092     Переходит к следующей итерации — continue;
1095   Объявляет — ANSICHAR Header[sizeof(HLOD_IMAGE_COMPARISON_MAGIC_MARKER)] = { 0 };
1096   Вызывает Reader.Serialize(Header, sizeof(HLOD_IMAGE_COMPARISON_MAGIC_MARKER) - 1)
1098   Если (FCStringAnsi::Strncmp(Header, HLOD_IMAGE_COMPARISON_MAGIC_MARKER, sizeof(HLOD_IMAGE_COMPARISON_MAGIC_MARKER) - 1) != 0)
1100     Вызывает UE_LOGF(LogTemp, Warning, "HLOD image header mismatch (angle %d, image %d).", AngleIndex, ImageIndex)
1101     Операция — ErrorCount++
1102     Переходит к следующей итерации — continue;
1106   Объявляет — uint8 DataVersion = HLOD_IMAGE_COMPARISON_DATA_VERSION;
1107   Операция — Reader << DataVersion
1110   Объявляет — int32 ImageNameLen = 0;
1111   Операция — Reader << ImageNameLen
1113   Если (ImageNameLen < 0 || (int64)Reader.Tell() + ImageNameLen >(int64)Reader.TotalSize())
1115     Вызывает UE_LOGF(LogTemp, Warning, "Invalid image name length (angle %d, image %d).", AngleIndex, ImageIndex)
1116     Операция — ErrorCount++
1117     Переходит к следующей итерации — continue;
1120   Если (ImageNameLen > 0)
1122     Объявляет — TArray<ANSICHAR> NameBytes;
1123     Вызывает NameBytes.SetNumUninitialized(ImageNameLen)
1124     Вызывает Reader.Serialize(NameBytes.GetData(), ImageNameLen)
1128   Объявляет — int32 Width;
1129   Объявляет — int32 Height;
1130   Объявляет — uint8 BytesPerPixel;
1131   Операция — Reader << Width
1132   Операция — Reader << Height
1133   Операция — Reader << BytesPerPixel
1135   Вызывает check(CaptureImage.Width == Width)
1136   Вызывает check(CaptureImage.Height == Height)
1137   Вызывает check(CaptureImage.BytesPerPixel == BytesPerPixel)
1140   Объявляет — int32 UncompressedSize = 0;
1141   Операция — Reader << UncompressedSize
1144   Объявляет — TArray<uint8> CompressedBuffer;
1145   Операция — Reader << CompressedBuffer
1148   Если (UncompressedSize <= 0 || CompressedBuffer.Num() <= 0)
1150     Вызывает UE_LOGF(LogTemp, Warning, "Invalid sizes while decompressing HLOD image (angle %d, image %d).", AngleIndex, ImageIndex)
1151     Операция — ErrorCount++
1152     Переходит к следующей итерации — continue;
1155   Объявляет — TArray<uint8> UncompressedBuffer;
1156   Вызывает UncompressedBuffer.SetNumUninitialized(UncompressedSize)
1157   Объявляет — int32 OutSize = UncompressedSize;
1159   Объявляет — const bool bOk = FCompression::UncompressMemory(NAME_Zlib, UncompressedBuffer.GetData(), OutSize, CompressedBuffer.GetData(),CompressedBuffer.Num());
1160   Если (!bOk || OutSize != UncompressedSize)
1162     Вызывает UE_LOGF(LogTemp, Warning, "Failed to uncompress HLOD image (angle %d, image %d).", AngleIndex, ImageIndex)
1163     Вызывает CaptureImage.Pixels.Empty()
1164     Операция — ErrorCount++
1165     Переходит к следующей итерации — continue;
1168   Вызывает CaptureImage.Pixels.SetNumUninitialized(Width * Height)
1170   Если (ImageIndex == Capture_AlphaMask)
1172     Цикл — for (int32 iPixel = 0; iPixel < CaptureImage.Pixels.Num(); ++iPixel)
1174       Записывает в CaptureImage.Pixels[iPixel] значение FColor(255, 255, 255, UncompressedBuffer[iPixel])
1177   Иначе
1177     Если (CaptureImage.BytesPerPixel == 1)
1179       Цикл — for (int32 iPixel = 0; iPixel < CaptureImage.Pixels.Num(); ++iPixel)
1181         Объявляет — const uint8 R = UncompressedBuffer[iPixel];
1182         Объявляет — const uint8 A = CaptureFrame.Images[Capture_AlphaMask].Pixels[iPixel].A;
1183         Записывает в CaptureImage.Pixels[iPixel] значение FColor(R, R, R, A)
1186     Иначе
1186       Если (CaptureImage.BytesPerPixel == 3)
1188         Цикл — for (int32 iPixel = 0; iPixel < CaptureImage.Pixels.Num(); ++iPixel)
1190           Объявляет — const uint8 R = UncompressedBuffer[iPixel * CaptureImage.BytesPerPixel + 0];
1191           Объявляет — const uint8 G = UncompressedBuffer[iPixel * CaptureImage.BytesPerPixel + 1];
1192           Объявляет — const uint8 B = UncompressedBuffer[iPixel * CaptureImage.BytesPerPixel + 2];
1193           Объявляет — const uint8 A = CaptureFrame.Images[Capture_AlphaMask].Pixels[iPixel].A;
1194           Записывает в CaptureImage.Pixels[iPixel] значение FColor(R, G, B, A)
1197       Иначе
1199         Вызывает checkNoEntry()
1200         Операция — ErrorCount++
```

<a id="sym-185504"></a>

## FPerHLODLayerKey::FPerHLODLayerKey

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 69 · function

```
FPerHLODLayerKey::FPerHLODLayerKey(UHLODLayer * InLayer,bool bInCustomHLOD)
```

AST · строки 69–72

```
70 Инициализирует — : Layer(InLayer) , bCustomHLOD(bInCustomHLOD)
72 Пустое тело функции.
```

<a id="sym-185505"></a>

## FPerHLODLayerKey::operator ==

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 74 · function

```
bool FPerHLODLayerKey::operator ==(const FPerHLODLayerKey & Other) const
```

AST · строки 74–77

```
76 Возвращает Layer == Other.Layer && bCustomHLOD == Other.bCustomHLOD
```

<a id="sym-185506"></a>

## GetTypeHash

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 79 · function

```
uint32 GetTypeHash(const FPerHLODLayerKey & Key)
```

AST · строки 79–82

```
81 Возвращает HashCombine(GetTypeHash(Key.Layer), GetTypeHash(Key.bCustomHLOD))
```

<a id="sym-185507"></a>

## AddSourceActor

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 91 · function

```
void AddSourceActor(const FStreamingGenerationActorDescView & ActorDescView,const FName WorldPackageName,FPerHLODLayerData & PerHLODLayerData)
```

AST · строки 91–153

```
93 Объявляет — const FName ActorPath = *ActorDescView.GetActorSoftPath().ToString();
95 Объявляет — const UActorDescContainerInstance* ContainerInstance = ActorDescView.GetContainerInstance();
96 Вызывает check(ContainerInstance)
98 Объявляет — const FActorContainerID& ContainerID = ContainerInstance->GetContainerID();
99 Объявляет — const FTransform ContainerTransform = ContainerInstance->GetTransform();
100 Объявляет — const FName ContainerPackage = ContainerInstance->GetContainerPackage();
102 Обновляет PerHLODLayerData.Bounds операцией += с ActorDescView.GetRuntimeBounds()
104 Объявляет — FGuid ActorInstanceGuid = ContainerID.GetActorGuid(ActorDescView.GetGuid());
105 Объявляет — FWorldPartitionRuntimeCellObjectMapping& ActorMapping = PerHLODLayerData.SourceActors.FindOrAdd(ActorInstanceGuid);
106 Если (!ActorMapping.ActorInstanceGuid.IsValid())
108   Записывает в ActorMapping значение FWorldPartitionRuntimeCellObjectMapping( ActorDescView.GetActorPackage(), *ActorDescView.GetActorSoftPath().ToString(), ActorDescView.GetBaseClass(), ActorDescView.GetNativeClass(), ContainerID, ContainerTransform, ActorDescView.GetEditorOnlyParentTransform(), ContainerPackage, WorldPackageName, ActorInstanceGuid, false)
122   Объявляет — const FStreamingGenerationActorDescViewMap& ActorDescViewMap = ActorDescView.GetActorDescViewMap();
123   Перебор — for (const FGuid& ReferenceGuid : ActorDescView.GetReferences())
125     Объявляет — const FStreamingGenerationActorDescView& RefActorDescView = ActorDescViewMap.FindByGuidChecked(ReferenceGuid);
126     Вызывает AddSourceActor(RefActorDescView, WorldPackageName, PerHLODLayerData)
130   Перебор — for (const FGuid& EditorReferenceGuid : ActorDescView.GetEditorReferences())
132     Объявляет — const FWorldPartitionActorDescInstance& ReferenceActorDesc = ContainerInstance->GetActorDescInstanceChecked(EditorReferenceGuid);
133     Объявляет — FGuid EditorRefInstanceGuid = ContainerID.GetActorGuid(EditorReferenceGuid);
134     Объявляет — FWorldPartitionRuntimeCellObjectMapping& EditorRefMapping = PerHLODLayerData.SourceActors.FindOrAdd(EditorRefInstanceGuid);
135     Если (!EditorRefMapping.ActorInstanceGuid.IsValid())
137       Записывает в EditorRefMapping значение FWorldPartitionRuntimeCellObjectMapping( ReferenceActorDesc.GetActorPackage(), *ReferenceActorDesc.GetActorSoftPath().ToString(), ReferenceActorDesc.GetBaseClass(), ReferenceActorDesc.GetNativeClass(), ContainerID, ContainerTransform, FTransform::Identity, ContainerPackage, WorldPackageName, EditorRefInstanceGuid, true )
```

<a id="sym-185508"></a>

## ComputeHLODActorUniqueHash

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 155 · function

```
uint64 ComputeHLODActorUniqueHash(const UHLODLayer * HLODLayer,const FGuid CellGuid,bool bCustomHLOD)
```

AST · строки 155–193

```
157 Объявляет — uint64 HLODActorHash = 0;
158 Если (!CVarHLODUseLegacy32BitNameHash.GetValueOnGameThread())
160   Объявляет — const FString HLODLayerName = HLODLayer->GetName();
161   Записывает в HLODActorHash значение CityHash64WithSeed(reinterpret_cast<const char*>(HLODLayerName.GetCharArray().GetData()), HLODLayerName.GetCharArray().Num() * sizeof(FString::ElementType), HLODActorHash)
162   Записывает в HLODActorHash значение CityHash64WithSeed((char*)&CellGuid, sizeof(FGuid), HLODActorHash)
163   Если (HLODLayer->GetHLODActorClass() != AWorldPartitionHLOD::StaticClass())
165     Объявляет — const FString HLODActorClassPathName = HLODLayer->GetHLODActorClass()->GetPathName();
166     Записывает в HLODActorHash значение CityHash64WithSeed(reinterpret_cast<const char*>(HLODActorClassPathName.GetCharArray().GetData()), HLODActorClassPathName.GetCharArray().Num() * sizeof(FString::ElementType), HLODActorHash)
168   Если (bCustomHLOD)
170     Объявляет — static const FString CustomHLODText(TEXT("CustomHLOD"));
171     Записывает в HLODActorHash значение CityHash64WithSeed(reinterpret_cast<const char*>(CustomHLODText.GetCharArray().GetData()), CustomHLODText.GetCharArray().Num() * sizeof(FString::ElementType), HLODActorHash)
174 Иначе
176   Объявляет — const uint32 HLODLayerNameHash = FCrc::StrCrc32(*HLODLayer->GetName());
177   Объявляет — const uint32 CellGuidHash = GetTypeHash(CellGuid);
178   Объявляет — uint32 HLODActorHash32 = HashCombineFast(HLODLayerNameHash, CellGuidHash);
179   Если (HLODLayer->GetHLODActorClass() != AWorldPartitionHLOD::StaticClass())
181     Объявляет — const uint32 HLODActorClassHash = FCrc::StrCrc32(*HLODLayer->GetHLODActorClass()->GetPathName());
182     Записывает в HLODActorHash32 значение HashCombineFast(HLODActorHash32, HLODActorClassHash)
184   Если (bCustomHLOD)
186     Объявляет — static const FString CustomHLODText(TEXT("CustomHLOD"));
187     Объявляет — const uint32 CustomHLODTextHash = GetTypeHash(CustomHLODText);
188     Записывает в HLODActorHash32 значение HashCombineFast(HLODActorHash32, CustomHLODTextHash)
190   Записывает в HLODActorHash значение HLODActorHash32
192 Возвращает HLODActorHash
```

<a id="sym-185509"></a>

## FWorldPartitionHLODUtilities::CreateHLODActors

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 195 · function

```
TArray<AWorldPartitionHLOD * > FWorldPartitionHLODUtilities::CreateHLODActors(FHLODCreationContext & InCreationContext,const FHLODCreationParams & InCreationParams,const TArray<IStreamingGenerationContext::FActorInstance> & InActors)
```

AST с фрагментами · строки 195–452

```
197 Объявляет — TMap<FPerHLODLayerKey, FPerHLODLayerData> PerHLODLayerDataMap;
199 Объявляет — FName WorldPackageName = InCreationParams.WorldPartition->GetWorld()->GetPackage()->GetFName();
201 Перебор — for (const IStreamingGenerationContext::FActorInstance& ActorInstance : InActors)
203   Объявляет — const FStreamingGenerationActorDescView& ActorDescView = ActorInstance.GetActorDescView();
205   Если (ActorDescView.GetActorIsHLODRelevant())
207     Если (!ActorInstance.ActorSetInstance->bIsSpatiallyLoaded)
209       Вызывает UE_LOGF(LogHLODBuilder, Warning, "Tried to included non-spatially loaded actor %ls into HLOD", *ActorDescView.GetActorName().ToString())
210       Переходит к следующей итерации — continue;
213     Если (UHLODLayer* HLODLayer = Cast<UHLODLayer>(ActorDescView.GetHLODLayer().TryLoad()))
215       Если (HLODLayer->GetLayerType() == EHLODLayerType::CustomHLODActor)
219         Если (HLODLayer->GetParentLayer())
221           Записывает в HLODLayer значение HLODLayer->GetParentLayer()
223         Иначе
225           Переходит к следующей итерации — continue;
229       Объявляет — const bool bIsCustomHLODActor = ActorDescView.GetActorNativeClass()->IsChildOf<AWorldPartitionCustomHLOD>();
230       Объявляет — FPerHLODLayerData& PerHLODLayerData = PerHLODLayerDataMap.FindOrAdd(FPerHLODLayerKey(HLODLayer, bIsCustomHLODActor));
231       Вызывает AddSourceActor(ActorDescView, WorldPackageName, PerHLODLayerData)
236 Объявляет — TArray<AWorldPartitionHLOD*> HLODActors;
237 Перебор — for (auto& Pair : PerHLODLayerDataMap)
239   Объявляет — const UHLODLayer* HLODLayer = Pair.Key.Layer;
240   Объявляет — const bool bCustomHLOD = Pair.Key.bCustomHLOD;
241   Объявляет — const FBox& Bounds = Pair.Value.Bounds;
242   Объявляет — TMap<FGuid, FWorldPartitionRuntimeCellObjectMapping>& SourceActorsMap = Pair.Value.SourceActors;
243   Вызывает check(!SourceActorsMap.IsEmpty())
245   Объявляет — uint64 HLODActorHash = ComputeHLODActorUniqueHash(HLODLayer, InCreationParams.CellGuid, bCustomHLOD);
246   Объявляет — FName HLODActorName = *FString::Printf(TEXT("%s_%016" UINT64_x_FMT), *HLODLayer->GetName(), HLODActorHash);
247   Объявляет — FName HLODResourcesPackagePath = NAME_None;
248   Если (!InCreationParams.HLODResourcesFolder.IsNone())
250     Записывает в HLODResourcesPackagePath значение (FName(InCreationParams.HLODResourcesFolder.ToString() + HLODActorName.ToString()))
253   Объявляет — AWorldPartitionHLOD* HLODActor = nullptr;
254   Объявляет — FWorldPartitionHandle HLODActorHandle;
255   Если (InCreationContext.HLODActorDescs.RemoveAndCopyValue(HLODActorName, HLODActorHandle))
257     Вызывает InCreationContext.ActorReferences.Add(HLODActorHandle.ToReference())
258     Записывает в HLODActor значение CastChecked<AWorldPartitionHLOD>(HLODActorHandle.GetActor())
262   Объявляет — TWeakObjectPtr<AWorldPartitionHLOD> HLODActorPtr;
263   Если (HLODActor == nullptr && InCreationContext.UnsavedHLODActors.RemoveAndCopyValue(HLODActorName, HLODActorPtr))
265     Записывает в HLODActor значение HLODActorPtr.Get()
268   Объявляет — FHLODCreationFilterContext FilterContext;
269   Записывает в FilterContext.Bounds значение Bounds
270   Объявляет — const bool bPassesAllFilters = UE::HLOD::CreationFilter::PassesFilters(InCreationParams.Filters, FilterContext);
271   Если (!bPassesAllFilters)
273     Если (HLODActor)
276       Вызывает HLODActors.Add(HLODActor)
278     Переходит к следующей итерации — continue;
281   Объявляет — bool bNewActor = HLODActor == nullptr;
282   Если (bNewActor)
284     Объявляет — FContentBundleActivationScope Activationscope(InCreationParams.ContentBundleGuid);
285     Объявляет — FScopedOverrideSpawningLevelMountPointObject EDLScope(InCreationParams.GetExternalDataLayerAsset());
287     Объявляет — FActorSpawnParameters SpawnParams;
288     Записывает в SpawnParams.Name значение HLODActorName
289     Записывает в SpawnParams.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Required_Fatal
290     Записывает в HLODActor значение InCreationParams.TargetWorld->SpawnActor<AWorldPartitionHLOD>(HLODLayer->GetHLODActorClass(), SpawnParams)
292     Вызывает check(HLODActor->GetContentBundleGuid() == InCreationParams.ContentBundleGuid)
293     Вызывает check(HLODActor->GetExternalDataLayerAsset() == InCreationParams.GetExternalDataLayerAsset())
295     Вызывает HLODActor->SetSourceCellGuid(InCreationParams.CellGuid)
298     Перебор — for (const UDataLayerInstance* DataLayerInstance : InCreationParams.DataLayerInstances)
300       Если (!DataLayerInstance->IsA<UExternalDataLayerInstance>())
302         Вызывает HLODActor->AddDataLayer(DataLayerInstance)
306     Вызывает HLODActor->SetHLODResourcesPackagePath(HLODResourcesPackagePath)
308   Иначе
310     Вызывает check(HLODActor->GetSourceCellGuid() == InCreationParams.CellGuid)
311     Вызывает check(HLODActor->GetClass() == HLODLayer->GetHLODActorClass())
312     Вызывает check(HLODActor->GetExternalDataLayerAsset() == InCreationParams.GetExternalDataLayerAsset())
315   Объявляет — const TCHAR* DirtyReason = nullptr;
318   Объявляет — UWorldPartitionHLODSourceActorsFromCell* HLODSourceActors = Cast<UWorldPartitionHLODSourceActorsFromCell>(HLODActor->GetSourceActors());
319   Если (!HLODSourceActors)
321     Записывает в HLODSourceActors значение NewObject<UWorldPartitionHLODSourceActorsFromCell>(HLODActor)
322     Вызывает HLODSourceActors->SetHLODLayer(HLODLayer)
323     Вызывает HLODActor->SetSourceActors(HLODSourceActors)
324     Записывает в DirtyReason значение TEXT("SourceActors")
326   Вызывает check(HLODSourceActors->GetHLODLayer() == HLODLayer)
330   Объявляет — TArray<FWorldPartitionRuntimeCellObjectMapping> SourceActorsArray;
331   Вызывает SourceActorsMap.KeySort(TLess<FGuid>())
332   Вызывает SourceActorsMap.GenerateValueArray(SourceActorsArray)
334   Если (InCreationParams.bIsStandalone)
336     Перебор — for (FWorldPartitionRuntimeCellObjectMapping& SourceActor : SourceActorsArray)
338       Если (SourceActor.ContainerID.IsMainContainer())
341         Записывает в SourceActor.ContainerID значение FActorContainerID(FActorContainerID::GetMainContainerID(), FGuid::NewDeterministicGuid(SourceActor.ContainerPackage.ToString()))
346   Объявляет — bool bSourceActorsChanged = HLODSourceActors->GetActors().Num() != SourceActorsArray.Num();
347   Если (!bSourceActorsChanged)
349     Объявляет — const uint32 NewHash = UWorldPartitionHLODSourceActorsFromCell::GetSourceActorsHash(SourceActorsArray);
350     Объявляет — const uint32 PreviousHash = UWorldPartitionHLODSourceActorsFromCell::GetSourceActorsHash(HLODSourceActors->GetActors());
351     Записывает в bSourceActorsChanged значение NewHash != PreviousHash
354   Если (bSourceActorsChanged)
356     Вызывает HLODSourceActors->SetActors(MoveTemp(SourceActorsArray))
357     Записывает в DirtyReason значение TEXT("SourceActors")
362   Объявляет — const FName RuntimeGrid = InCreationParams.GetRuntimeGrid(HLODLayer);
363   Если (HLODActor->GetRuntimeGrid() != RuntimeGrid)
365     Вызывает HLODActor->SetRuntimeGrid(RuntimeGrid)
366     Записывает в DirtyReason значение TEXT("RuntimeGrid")
370   Объявляет — const bool bIsSpatiallyLoadedHLOD = !RuntimeGrid.IsNone();
371   Если (HLODActor->GetIsSpatiallyLoaded() != bIsSpatiallyLoadedHLOD)
373     Вызывает HLODActor->SetIsSpatiallyLoaded(bIsSpatiallyLoadedHLOD)
374     Записывает в DirtyReason значение TEXT("SpatiallyLoaded")
378   Если (HLODActor->GetLODLevel() != InCreationParams.HLODLevel)
380     Вызывает HLODActor->SetLODLevel(InCreationParams.HLODLevel)
381     Записывает в DirtyReason значение TEXT("HLODLevel")
385   Если (HLODActor->DoesRequireWarmup() != HLODLayer->DoesRequireWarmup())
387     Вызывает HLODActor->SetRequireWarmup(HLODLayer->DoesRequireWarmup())
388     Записывает в DirtyReason значение TEXT("DoesRequireWarmup")
392   Объявляет — UHLODLayer* ParentHLODLayer = bIsSpatiallyLoadedHLOD ? HLODLayer->GetParentLayer() : nullptr;
393   Если (HLODActor->GetHLODLayer() != ParentHLODLayer)
395     Вызывает HLODActor->SetHLODLayer(ParentHLODLayer)
396     Записывает в DirtyReason значение TEXT("ParentHLODLayer")
400   Объявляет — const FString ActorLabel = FString::Printf(TEXT("%s/%s%s"), *HLODLayer->GetName(), *InCreationParams.CellName, bCustomHLOD ? TEXT("_CustomHLOD") : TEXT(""));
401   Если (HLODActor->GetActorLabel() != ActorLabel)
403     Вызывает HLODActor->SetActorLabel(ActorLabel)
404     Записывает в DirtyReason значение TEXT("ActorLabel")
408   Объявляет — const FName FolderPath(FString::Printf(TEXT("HLOD/%s"), *HLODLayer->GetName()));
409   Если (HLODActor->GetFolderPath() != FolderPath)
411     Вызывает HLODActor->SetFolderPath(FolderPath)
412     Записывает в DirtyReason значение TEXT("FolderPath")
416   Если (!HLODActor->GetHLODBounds().Equals(Bounds))
418     Вызывает HLODActor->SetHLODBounds(Bounds)
419     Записывает в DirtyReason значение TEXT("HLODBounds")
423   Если (!FMath::IsNearlyEqual(HLODActor->GetMinVisibleDistance(), InCreationParams.MinVisibleDistance))
425     Вызывает HLODActor->SetMinVisibleDistance(InCreationParams.MinVisibleDistance)
426     Записывает в DirtyReason значение TEXT("MinVisibleDistance")
429   Если (HLODActor->IsStandalone() != InCreationParams.bIsStandalone)
431     Вызывает HLODActor->SetIsStandalone(InCreationParams.bIsStandalone)
432     Записывает в DirtyReason значение TEXT("Standalone")
435   Если (HLODActor->GetHLODResourcesPackagePath() != HLODResourcesPackagePath)
437     Вызывает UE_LOGF(LogHLODBuilder, Error, "Changing or removing HLOD's external resources package path is not supported. Please delete HLODs and try again.")
441   Если (DirtyReason)
443     Вызывает HLODActor->MarkPackageDirty()
444     Вызывает HLODActor->UpdateHLODBuildReportHeader()
445     Вызывает UE_CLOGF(!bNewActor, LogHLODBuilder, Log, "Marking existing HLOD actor \"%ls\" dirty, reason \"%ls\".", *HLODActor->GetActorLabel(), DirtyReason)
448   Вызывает HLODActors.Add(HLODActor)
451 Возвращает HLODActors
```

<a id="sym-185510"></a>

## FWorldPartitionHLODUtilities::GetHLODBuilderClass

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 454 · function

```
TSubclassOf<UHLODBuilder> FWorldPartitionHLODUtilities::GetHLODBuilderClass(const UHLODLayer * InHLODLayer)
```

AST · строки 454–481

```
456 Объявляет — EHLODLayerType HLODLayerType = InHLODLayer->GetLayerType();
457 Выбор ветви — switch (HLODLayerType)
459   Ветка EHLODLayerType::Instancing
460     Возвращает UHLODBuilderInstancing::StaticClass()
462   Ветка EHLODLayerType::MeshMerge
463     Возвращает UHLODBuilderMeshMerge::StaticClass()
465   Ветка EHLODLayerType::MeshSimplify
466     Возвращает UHLODBuilderMeshSimplify::StaticClass()
468   Ветка EHLODLayerType::MeshApproximate
469     Возвращает UHLODBuilderMeshApproximate::StaticClass()
471   Ветка EHLODLayerType::Custom
472     Возвращает InHLODLayer->GetHLODBuilderClass()
474   Ветка EHLODLayerType::CustomHLODActor
475     Возвращает UHLODBuilderCustomHLODActor::StaticClass()
477   Ветка default
478     Вызывает checkf(false, TEXT("Unsupported type"))
479     Возвращает nullptr
```

<a id="sym-185511"></a>

## FWorldPartitionHLODUtilities::CreateHLODBuilderSettings

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 483 · function

```
UHLODBuilderSettings * FWorldPartitionHLODUtilities::CreateHLODBuilderSettings(UHLODLayer * InHLODLayer)
```

AST · строки 483–525

```
486 Объявляет — TSubclassOf<UHLODBuilder> HLODBuilderClass = GetHLODBuilderClass(InHLODLayer);
487 Если (!HLODBuilderClass)
489   Возвращает NewObject<UHLODBuilderSettings>(InHLODLayer, UHLODBuilderSettings::StaticClass())
493 Объявляет — TSubclassOf<UHLODBuilderSettings> HLODBuilderSettingsClass = HLODBuilderClass->GetDefaultObject<UHLODBuilder>()->GetSettingsClass();
494 Если (!ensure(HLODBuilderSettingsClass))
496   Возвращает NewObject<UHLODBuilderSettings>(InHLODLayer, UHLODBuilderSettings::StaticClass())
499 Объявляет — UHLODBuilderSettings* HLODBuilderSettings = NewObject<UHLODBuilderSettings>(InHLODLayer, HLODBuilderSettingsClass);
502 Если (InHLODLayer->GetHLODBuilderSettings() == nullptr)
504   Объявляет — EHLODLayerType HLODLayerType = InHLODLayer->GetLayerType();
505   Выбор ветви — switch (HLODLayerType)
507     Ветка EHLODLayerType::MeshMerge
508       Записывает в CastChecked<UHLODBuilderMeshMergeSettings>(HLODBuilderSettings)->MeshMergeSettings значение InHLODLayer->MeshMergeSettings_DEPRECATED
509       Записывает в CastChecked<UHLODBuilderMeshMergeSettings>(HLODBuilderSettings)->HLODMaterial значение InHLODLayer->HLODMaterial_DEPRECATED.LoadSynchronous()
510       Выходит из ближайшего цикла или switch — break;
512     Ветка EHLODLayerType::MeshSimplify
513       Записывает в CastChecked<UHLODBuilderMeshSimplifySettings>(HLODBuilderSettings)->MeshSimplifySettings значение InHLODLayer->MeshSimplifySettings_DEPRECATED
514       Записывает в CastChecked<UHLODBuilderMeshSimplifySettings>(HLODBuilderSettings)->HLODMaterial значение InHLODLayer->HLODMaterial_DEPRECATED.LoadSynchronous()
515       Выходит из ближайшего цикла или switch — break;
517     Ветка EHLODLayerType::MeshApproximate
518       Записывает в CastChecked<UHLODBuilderMeshApproximateSettings>(HLODBuilderSettings)->MeshApproximationSettings значение InHLODLayer->MeshApproximationSettings_DEPRECATED
519       Записывает в CastChecked<UHLODBuilderMeshApproximateSettings>(HLODBuilderSettings)->HLODMaterial значение InHLODLayer->HLODMaterial_DEPRECATED.LoadSynchronous()
520       Выходит из ближайшего цикла или switch — break;
521   Операция — ;
524 Возвращает HLODBuilderSettings
```

<a id="sym-185512"></a>

## GatherInputStats

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 527 · function

```
void GatherInputStats(AWorldPartitionHLOD * InHLODActor,const TArray<UActorComponent * > InHLODRelevantComponents)
```

AST · строки 527–579

```
529 Объявляет — int64 NumActors = 0;
530 Объявляет — int64 NumTriangles = 0;
531 Объявляет — int64 NumVertices = 0;
533 Объявляет — TSet<AActor*> HLODRelevantActors;
535 Перебор — for (UActorComponent* HLODRelevantComponent : InHLODRelevantComponents)
537   Объявляет — bool bAlreadyInSet = false;
538   Объявляет — AActor* SubActor = HLODRelevantActors.FindOrAdd(HLODRelevantComponent->GetOwner(), &bAlreadyInSet);
540   Если (!bAlreadyInSet)
542     Если (AWorldPartitionHLOD* SubHLODActor = Cast<AWorldPartitionHLOD>(SubActor))
544       Обновляет NumActors операцией += с SubHLODActor->GetStat(FWorldPartitionHLODStats::InputActorCount)
545       Обновляет NumTriangles операцией += с SubHLODActor->GetStat(FWorldPartitionHLODStats::InputTriangleCount)
546       Обновляет NumVertices операцией += с SubHLODActor->GetStat(FWorldPartitionHLODStats::InputVertexCount)
548     Иначе
550       Операция — NumActors++
554   Если (!SubActor->IsA<AWorldPartitionHLOD>())
556     Если (UStaticMeshComponent* SMComponent = Cast<UStaticMeshComponent>(HLODRelevantComponent))
558       Объявляет — const UStaticMesh* StaticMesh = SMComponent->GetStaticMesh();
559       Объявляет — const FStaticMeshRenderData* RenderData = StaticMesh ? StaticMesh->GetRenderData() : nullptr;
560       Объявляет — const bool bHasRenderData = RenderData && !RenderData->LODResources.IsEmpty();
562       Если (bHasRenderData)
564         Объявляет — const UInstancedStaticMeshComponent* ISMComponent = Cast<UInstancedStaticMeshComponent>(SMComponent);
565         Объявляет — const int64 LOD0TriCount = RenderData->LODResources[0].GetNumTriangles();
566         Объявляет — const int64 LOD0VtxCount = RenderData->LODResources[0].GetNumVertices();
567         Объявляет — const int64 NumInstances = ISMComponent ? ISMComponent->GetInstanceCount() : 1;
569         Обновляет NumTriangles операцией += с LOD0TriCount * NumInstances
570         Обновляет NumVertices операцией += с LOD0VtxCount * NumInstances
576 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::InputActorCount, NumActors)
577 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::InputTriangleCount, NumTriangles)
578 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::InputVertexCount, NumVertices)
```

<a id="sym-185513"></a>

## GatherOutputStats

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 581 · function

```
void GatherOutputStats(AWorldPartitionHLOD * InHLODActor)
```

AST · строки 581–712

```
583 Объявляет — const UPackage* HLODResourcesPackage = InHLODActor->GetHLODResourcesPackage();
584 Вызывает check(HLODResourcesPackage)
588 Объявляет — TArray<UStaticMesh*> StaticMeshes;
589 Объявляет — TArray<UTexture*> Textures;
590 Объявляет — TArray<UMaterialInstance*> MaterialInstances;
592 Вызывает ForEachObjectWithPackage(HLODResourcesPackage, [&](UObject* Object) { if (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object)) { StaticMeshes.Add(StaticMesh); } else if (UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Object)) { MaterialInstances.Add(MaterialInstance); } else if (UTexture* Texture = Cast<UTexture>(Object)) { Textures.Add(Texture); } return true; }, EGetObjectsFlags::None)
610 Объявляет — int64 MeshResourceSize = 0;
612 Объявляет — int64 InstanceCount = 0;
613 Объявляет — int64 NaniteTriangleCount = 0;
614 Объявляет — int64 NaniteVertexCount = 0;
615 Объявляет — int64 TriangleCount = 0;
616 Объявляет — int64 VertexCount = 0;
617 Объявляет — int64 UVChannelCount = 0;
619 Вызывает InHLODActor->ForEachComponent<UInstancedStaticMeshComponent>(false, [&](const UInstancedStaticMeshComponent* ISMC) { InstanceCount += ISMC->GetInstanceCount(); })
624 Вызывает FStaticMeshCompilingManager::Get().FinishCompilation(StaticMeshes)
626 Перебор — for (UStaticMesh* StaticMesh : StaticMeshes)
628   Обновляет MeshResourceSize операцией += с StaticMesh->GetResourceSizeBytes(EResourceSizeMode::Exclusive)
630   Обновляет TriangleCount операцией += с StaticMesh->GetNumTriangles(0)
631   Обновляет VertexCount операцией += с StaticMesh->GetNumVertices(0)
632   Записывает в UVChannelCount значение FMath::Max(UVChannelCount, StaticMesh->GetNumTexCoords(0))
634   Обновляет NaniteTriangleCount операцией += с StaticMesh->GetNumNaniteTriangles()
635   Обновляет NaniteVertexCount операцией += с StaticMesh->GetNumNaniteVertices()
639 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::MeshInstanceCount, InstanceCount)
640 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::MeshNaniteTriangleCount, NaniteTriangleCount)
641 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::MeshNaniteVertexCount, NaniteVertexCount)
642 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::MeshTriangleCount, TriangleCount)
643 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::MeshVertexCount, VertexCount)
644 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::MeshUVChannelCount, UVChannelCount)
648 Объявляет — int64 TexturesResourceSize = 0;
650 Объявляет — int64 BaseColorTextureSize = 0;
651 Объявляет — int64 NormalTextureSize = 0;
652 Объявляет — int64 EmissiveTextureSize = 0;
653 Объявляет — int64 MetallicTextureSize = 0;
654 Объявляет — int64 RoughnessTextureSize = 0;
655 Объявляет — int64 SpecularTextureSize = 0;
657 Вызывает FTextureCompilingManager::Get().FinishCompilation(Textures)
659 Перебор — for (UMaterialInstance* MaterialInstance : MaterialInstances)
662   Объявляет — auto GetTextureSize = [&](const TArray<FName>& TextureParamNames) -> int64 { for (FName TextureParamName : TextureParamNames) { UTexture* Texture = nullptr; MaterialInstance->GetTextureParameterValue(TextureParamName, Texture, true); if (Texture && Texture->GetPackage() == HLODResourcesPackage) { TexturesResourceSize += Texture->GetResourceSizeBytes(EResourceSizeMode::Exclusive); return FMath::RoundToInt64(Texture->GetSurfaceWidth()); } } return 0; };
679   Объявляет — int64 LocalBaseColorTextureSize = GetTextureSize({ "BaseColorTexture", "DiffuseTexture" });
680   Объявляет — int64 LocalNormalTextureSize = GetTextureSize({ "NormalTexture" });
681   Объявляет — int64 LocalEmissiveTextureSize = GetTextureSize({ "EmissiveTexture", "EmissiveColorTexture" });
682   Объявляет — int64 LocalMetallicTextureSize = GetTextureSize({ "MetallicTexture" });
683   Объявляет — int64 LocalRoughnessTextureSize = GetTextureSize({ "RoughnessTexture" });
684   Объявляет — int64 LocalSpecularTextureSize = GetTextureSize({ "SpecularTexture" });
686   Объявляет — int64 MRSTextureSize = GetTextureSize({ "PackedTexture" });
687   Если (MRSTextureSize != 0)
689     Записывает в LocalMetallicTextureSize значение LocalRoughnessTextureSize = LocalSpecularTextureSize = MRSTextureSize
692   Записывает в BaseColorTextureSize значение FMath::Max(BaseColorTextureSize, LocalBaseColorTextureSize)
693   Записывает в NormalTextureSize значение FMath::Max(NormalTextureSize, LocalNormalTextureSize)
694   Записывает в EmissiveTextureSize значение FMath::Max(EmissiveTextureSize, LocalEmissiveTextureSize)
695   Записывает в MetallicTextureSize значение FMath::Max(MetallicTextureSize, LocalMetallicTextureSize)
696   Записывает в RoughnessTextureSize значение FMath::Max(RoughnessTextureSize, LocalRoughnessTextureSize)
697   Записывает в SpecularTextureSize значение FMath::Max(SpecularTextureSize, LocalSpecularTextureSize)
701 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::MaterialBaseColorTextureSize, BaseColorTextureSize)
702 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::MaterialNormalTextureSize, NormalTextureSize)
703 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::MaterialEmissiveTextureSize, EmissiveTextureSize)
704 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::MaterialMetallicTextureSize, MetallicTextureSize)
705 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::MaterialRoughnessTextureSize, RoughnessTextureSize)
706 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::MaterialSpecularTextureSize, SpecularTextureSize)
710 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::MemoryMeshResourceSizeBytes, MeshResourceSize)
711 Вызывает InHLODActor->SetStat(FWorldPartitionHLODStats::MemoryTexturesResourceSizeBytes, TexturesResourceSize)
```

<a id="sym-185514"></a>

## GatherOutputStats::__anon51a42d720102

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 593 · function

```
GatherOutputStats::__anon51a42d720102(UObject* Object)
```

Лямбда AST · строки 593–607

```
592 Захват лямбды — [&]
594 Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Object))
596   Вызывает StaticMeshes.Add(StaticMesh)
598 Иначе
598   Если (UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(Object))
600     Вызывает MaterialInstances.Add(MaterialInstance)
602   Иначе
602     Если (UTexture* Texture = Cast<UTexture>(Object))
604       Вызывает Textures.Add(Texture)
606 Возвращает true
```

<a id="sym-185515"></a>

## GatherOutputStats::__anon51a42d720202

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 620 · function

```
GatherOutputStats::__anon51a42d720202(const UInstancedStaticMeshComponent* ISMC)
```

Лямбда AST · строки 620–622

```
619 Захват лямбды — [&]
621 Обновляет InstanceCount операцией += с ISMC->GetInstanceCount()
```

<a id="sym-185516"></a>

## GatherOutputStats::__anon51a42d720302

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 663 · function

```
int64 GatherOutputStats::__anon51a42d720302(const TArray<FName>& TextureParamNames)
```

Лямбда AST · строки 663–677

```
662 Захват лямбды — [&]
664 Перебор — for (FName TextureParamName : TextureParamNames)
666   Объявляет — UTexture* Texture = nullptr;
667   Вызывает MaterialInstance->GetTextureParameterValue(TextureParamName, Texture, true)
669   Если (Texture && Texture->GetPackage() == HLODResourcesPackage)
671     Обновляет TexturesResourceSize операцией += с Texture->GetResourceSizeBytes(EResourceSizeMode::Exclusive)
672     Возвращает FMath::RoundToInt64(Texture->GetSurfaceWidth())
676 Возвращает 0
```

<a id="sym-185517"></a>

## GatherHLODRelevantComponents

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 715 · function

```
TArray<UActorComponent * > GatherHLODRelevantComponents(UWorld * InWorld,const UWorldPartitionHLODSourceActors & InSourceActors)
```

AST · строки 715–745

```
717 Объявляет — TSet<UActorComponent*> HLODRelevantComponents;
719 Цикл — for (TActorIterator<AActor> It(InWorld); It; ++It)
721   Если (!InSourceActors.IsHLODRelevant(*It))
723     Переходит к следующей итерации — continue;
727   Перебор — for (UActorComponent* HLODRelevantComponentForActor : It->GetHLODRelevantComponents())
730     Объявляет — TArray<UActorComponent*> HLODProxyComponents = HLODRelevantComponentForActor->GetHLODProxyComponents();
731     Если (!HLODProxyComponents.IsEmpty())
734       Вызывает HLODRelevantComponents.Append(HLODProxyComponents)
736     Иначе
739       Вызывает HLODRelevantComponents.Add(HLODRelevantComponentForActor)
744 Возвращает HLODRelevantComponents.Array()
```

<a id="sym-185518"></a>

## MirrorRuntimeVirtualTextureVolumes

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 749 · function

```
void MirrorRuntimeVirtualTextureVolumes(UWorld * InSourceWorld,UWorld * InTargetWorld)
```

AST · строки 749–789

```
751 Объявляет — TArray<ARuntimeVirtualTextureVolume*> SourceRVTVolumes;
752 Цикл — for (TActorIterator<ARuntimeVirtualTextureVolume> It(InSourceWorld); It; ++It)
754   Вызывает SourceRVTVolumes.Add(*It)
757 Если (SourceRVTVolumes.Num())
759   Объявляет — UActorContainer* ActorContainer = NewObject<UActorContainer>(InSourceWorld->PersistentLevel);
761   Перебор — for (ARuntimeVirtualTextureVolume* SourceVolume : SourceRVTVolumes)
763     Вызывает SourceVolume->UObject::Rename(nullptr, ActorContainer, REN_DoNotDirty)
764     Вызывает ActorContainer->Actors.Add(SourceVolume->GetFName(), SourceVolume)
767   Объявляет — FObjectDuplicationParameters Parameters(ActorContainer, InTargetWorld->PersistentLevel);
768   Записывает в Parameters.DestClass значение ActorContainer->GetClass()
769   Записывает в Parameters.FlagMask значение RF_AllFlags & ~(RF_MarkAsRootSet | RF_MarkAsNative | RF_HasExternalPackage)
770   Записывает в Parameters.InternalFlagMask значение EInternalObjectFlags_AllFlags
771   Вызывает Parameters.DuplicationSeed.Add(InSourceWorld->PersistentLevel, InTargetWorld->PersistentLevel)
773   Объявляет — UActorContainer* ActorContainerDup = (UActorContainer*)StaticDuplicateObjectEx(Parameters);
774   Вызывает check(ActorContainerDup)
776   Перебор — for (TPair<FName, AActor*> Pair : ActorContainerDup->Actors)
778     Вызывает Pair.Value->Rename(nullptr, InTargetWorld->PersistentLevel, REN_DoNotDirty)
781   Перебор — for (ARuntimeVirtualTextureVolume* SourceVolume : SourceRVTVolumes)
783     Вызывает SourceVolume->UObject::Rename(nullptr, InSourceWorld->PersistentLevel, REN_DoNotDirty)
786   Вызывает ActorContainer->MarkAsGarbage()
787   Вызывает ActorContainerDup->MarkAsGarbage()
```

<a id="sym-185519"></a>

## LoadRuntimeVirtualTextureWriters

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 795 · function

```
void LoadRuntimeVirtualTextureWriters(AWorldPartitionHLOD * InHLODActor,UWorld * InTargetWorld)
```

AST · строки 795–844

```
797 Объявляет — UWorld* SourceWorld = InHLODActor->GetWorld();
798 Объявляет — UWorldPartition* WorldPartition = SourceWorld ? SourceWorld->GetWorldPartition() : nullptr;
799 Объявляет — const UWorldPartitionHLODSourceActorsFromCell* SourceActors = Cast<UWorldPartitionHLODSourceActorsFromCell>(InHLODActor->GetSourceActors());
800 Объявляет — const UHLODLayer* HLODLayer = SourceActors ? SourceActors->GetHLODLayer() : nullptr;
801 Объявляет — const UHLODBuilderSettings* HLODBuilderSettings = HLODLayer ? HLODLayer->GetHLODBuilderSettings() : nullptr;
802 Если (WorldPartition == nullptr || HLODBuilderSettings == nullptr || HLODBuilderSettings->IsReusingSourceMaterials() || !TActorIterator<ARuntimeVirtualTextureVolume>(InTargetWorld))
804   Завершает вызов без значения
807 Объявляет — TSet<FGuid> SourceActorGuids;
808 Перебор — for (const FWorldPartitionRuntimeCellObjectMapping& SourceActor : SourceActors->GetActors())
810   Вызывает SourceActorGuids.Add(SourceActor.ActorInstanceGuid)
814 Объявляет — const FBox QueryBounds = InHLODActor->GetHLODBounds().ExpandBy(-1.0);
815 Объявляет — const FName WorldPackageName = SourceWorld->GetPackage()->GetFName();
817 Объявляет — TArray<FWorldPartitionRuntimeCellObjectMapping> WriterMappings;
818 Вызывает FWorldPartitionHelpers::ForEachIntersectingActorDescInstance(WorldPartition, QueryBounds, AActor::StaticClass(), [&SourceActorGuids, WorldPackageName, &WriterMappings](const FWorldPartitionActorDescInstance* ActorDescInstance) { const UActorDescContainerInstance* ContainerInstance = ActorDescInstance->GetContainerInstance(); const FGuid ActorInstanceGuid = ContainerInstance->GetContainerID().GetActorGuid(ActorDescInstance->GetGuid()); const bool bWritesRuntimeVirtualTexture = ActorDescInstance->GetActorDesc()->HasProperty(UPrimitiveComponent::RVTActorDescProperty); if (bWritesRuntimeVirtualTexture && !ActorDescInstance->GetActorIsEditorOnly() && !SourceActorGuids.Contains(ActorInstanceGuid)) { WriterMappings.Emplace(ActorDescInstance->GetActorPackage(), *ActorDescInstance->GetActorSoftPath().ToString(), ActorDescInstance->GetBaseClass(), ActorDescInstance->GetNativeClass(), ContainerInstance->GetContainerID(), ContainerInstance->GetTransform(), FTransform::Identity, ContainerInstance->GetContainerPackage(), WorldPackageName, ActorInstanceGuid, false); } return true; })
830 Если (WriterMappings.IsEmpty())
832   Завершает вызов без значения
835 Вызывает UE_LOGF(LogHLODBuilder, Verbose, "Loading %d actor(s) writing to runtime virtual textures for HLOD actor \"%ls\"", WriterMappings.Num(), *InHLODActor->GetActorLabel())
838 Объявляет — UWorldPartitionHLODSourceActorsFromCell* WriterSourceActors = NewObject<UWorldPartitionHLODSourceActorsFromCell>(InHLODActor, NAME_None, RF_Transient);
839 Вызывает WriterSourceActors->SetActors(MoveTemp(WriterMappings))
841 Объявляет — bool bDirty = false;
842 Вызывает WriterSourceActors->LoadSourceActors(bDirty, InTargetWorld)
843 Вызывает WriterSourceActors->MarkAsGarbage()
```

<a id="sym-185520"></a>

## LoadRuntimeVirtualTextureWriters::__anon51a42d720402

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 819 · function

```
LoadRuntimeVirtualTextureWriters::__anon51a42d720402(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 819–828

```
818 Захват лямбды — [&SourceActorGuids, WorldPackageName, &WriterMappings]
820 Объявляет — const UActorDescContainerInstance* ContainerInstance = ActorDescInstance->GetContainerInstance();
821 Объявляет — const FGuid ActorInstanceGuid = ContainerInstance->GetContainerID().GetActorGuid(ActorDescInstance->GetGuid());
822 Объявляет — const bool bWritesRuntimeVirtualTexture = ActorDescInstance->GetActorDesc()->HasProperty(UPrimitiveComponent::RVTActorDescProperty);
823 Если (bWritesRuntimeVirtualTexture && !ActorDescInstance->GetActorIsEditorOnly() && !SourceActorGuids.Contains(ActorInstanceGuid))
825   Вызывает WriterMappings.Emplace(ActorDescInstance->GetActorPackage(), *ActorDescInstance->GetActorSoftPath().ToString(), ActorDescInstance->GetBaseClass(), ActorDescInstance->GetNativeClass(), ContainerInstance->GetContainerID(), ContainerInstance->GetTransform(), FTransform::Identity, ContainerInstance->GetContainerPackage(), WorldPackageName, ActorInstanceGuid, false)
827 Возвращает true
```

<a id="sym-185521"></a>

## LoadSourceActors

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 846 · function

```
bool LoadSourceActors(AWorldPartitionHLOD * InHLODActor,UWorld * TargetWorld,bool & bOutIsDirty)
```

AST · строки 846–913

```
850 Если (InHLODActor->GetLODLevel() > 0)
852   Вызывает UPackage::WaitForAsyncFileWrites()
856 Вызывает MirrorRuntimeVirtualTextureVolumes(InHLODActor->GetWorld(), TargetWorld)
858 Объявляет — bool bLoadSuccess = InHLODActor->GetSourceActors()->LoadSourceActors(bOutIsDirty, TargetWorld);
859 Вызывает UE_CLOGF(bOutIsDirty, LogHLODBuilder, Warning, "HLOD actor \"%ls\" needs to be rebuilt as it didn't succeed in loading all actors.", *InHLODActor->GetActorLabel())
861 Если (bLoadSuccess)
863   Вызывает LoadRuntimeVirtualTextureWriters(InHLODActor, TargetWorld)
866   Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
869   Вызывает FAssetCompilingManager::Get().ProcessAsyncTasks()
876   Объявляет — const float STREAMING_WAIT_DT = 0.1f;
877   Цикл с условием — while (IStreamingManager::Get().StreamAllResources(STREAMING_WAIT_DT) > 0)
879     Тело цикла — do
882       Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
883       Вызывает FTSTicker::GetCoreTicker().Tick(static_cast<float>(FApp::GetDeltaTime()))
879     Условие продолжения — (IStreamingManager::Get().BlockTillAllRequestsFinished(STREAMING_WAIT_DT, true) > 0)
889   Цикл — for (TActorIterator<AActor> It(TargetWorld); It; ++It)
891     Вызывает It->ForEachComponent<UPrimitiveComponent>(false, [](UPrimitiveComponent* PrimComp) { TArray<UMaterialInterface*> UsedMaterials; PrimComp->GetUsedMaterials(UsedMaterials); for (UMaterialInterface* Mat : UsedMaterials) { // Walk the full parent chain — the incomplete shader map may be on a parent MIC, not the leaf UMaterialInterface* Current = Mat; while (Current) { Current->EnsureIsComplete(); UMaterialInstance* MI = Cast<UMaterialInstance>(Current); Current = MI ? MI->Parent.Get() : nullptr; } } })
909   Вызывает GShaderCompilingManager->FinishAllCompilation()
912 Возвращает bLoadSuccess
```

<a id="sym-185522"></a>

## LoadSourceActors::__anon51a42d720502

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 892 · function

```
LoadSourceActors::__anon51a42d720502(UPrimitiveComponent* PrimComp)
```

Лямбда AST · строки 892–906

```
891 Захват лямбды — []
893 Объявляет — TArray<UMaterialInterface*> UsedMaterials;
894 Вызывает PrimComp->GetUsedMaterials(UsedMaterials)
895 Перебор — for (UMaterialInterface* Mat : UsedMaterials)
898   Объявляет — UMaterialInterface* Current = Mat;
899   Цикл с условием — while (Current)
901     Вызывает Current->EnsureIsComplete()
902     Объявляет — UMaterialInstance* MI = Cast<UMaterialInstance>(Current);
903     Записывает в Current значение MI ? MI->Parent.Get() : nullptr
```

<a id="sym-185523"></a>

## UnloadSourceActors

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 915 · function

```
void UnloadSourceActors(ULevelStreaming * InLevelStreaming)
```

AST · строки 915–935

```
917 Объявляет — UWorld* World = InLevelStreaming->GetWorld();
919 Вызывает InLevelStreaming->SetShouldBeVisibleInEditor(false)
920 Вызывает InLevelStreaming->SetIsRequestingUnloadAndRemoval(true)
922 Если (ULevel* Level = InLevelStreaming->GetLoadedLevel())
924   Вызывает World->RemoveLevel(Level)
925   Вызывает World->FlushLevelStreaming()
928   Объявляет — UPackage* Package = Level->GetPackage();
929   Объявляет — UWorld* PackageWorld = UWorld::FindWorldInPackage(Package);
930   Если (ensure(PackageWorld))
932     Вызывает PackageWorld->DestroyWorld(false)
```

<a id="sym-185524"></a>

## FWorldPartitionHLODUtilities::BuildHLOD

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 937 · function

```
bool FWorldPartitionHLODUtilities::BuildHLOD(const FHLODBuildParams & InBuildParams)
```

AST с фрагментами · строки 937–1293

```
939 Объявляет — FAutoScopedDurationTimer TotalTimeScope;
942 Объявляет — int64 LoadTimeMS = 0;
943 Объявляет — int64 BuildTimeMS = 0;
944 Объявляет — int64 TotalTimeMS = 0;
946 Объявляет — AWorldPartitionHLOD* HLODActor = InBuildParams.HLODActor;
949 Объявляет — bool bIsDirty = false;
951 Объявляет — const bool bInformEngineOfWorld = false;
952 Объявляет — const bool bAddToRoot = true;
953 Объявляет — UPackage* BuildHLODPackage = NewObject<UPackage>(nullptr, *MakeUniqueObjectName(nullptr, UPackage::StaticClass(), TEXT("/Temp/BuildHLODPackage")).ToString(), RF_Transient);
954 Объявляет — UWorld* BuildHLODWorld = UWorld::CreateWorld(EWorldType::Editor, bInformEngineOfWorld, TEXT("BuildHLODWorld"), BuildHLODPackage, bAddToRoot);
955 Вызывает check(BuildHLODWorld)
957 Объявляет — UWorld* SourceWorld = HLODActor->GetWorld();
959 Операция — ON_SCOPE_EXIT { BuildHLODWorld->DestroyWorld(bInformEngineOfWorld)
967 Цикл — for (TActorIterator<ARuntimeVirtualTextureVolume> It(SourceWorld); It; ++It)
969   Если (URuntimeVirtualTextureComponent* RVTComponent = It->VirtualTextureComponent)
971     Вызывает RVTComponent->MarkRenderStateDirty()
980 Если (!IsRunningCommandlet())
982   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-185525"></a>

## FWorldPartitionHLODUtilities::BuildHLOD::__anon51a42d720602

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 1044 · function

```
FWorldPartitionHLODUtilities::BuildHLOD::__anon51a42d720602(UObject* Obj)
```

Лямбда AST · строки 1044–1049

```
1043 Захват лямбды — [&ObjectsToRename]
1045 Если (!Obj->IsA<AActor>() && !Obj->IsA<UWorld>())
1047   Вызывает ObjectsToRename.Add(Obj)
```

<a id="sym-185526"></a>

## FWorldPartitionHLODUtilities::BuildHLOD::__anon51a42d720702

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 1200 · function

```
FWorldPartitionHLODUtilities::BuildHLOD::__anon51a42d720702(UObject* Obj)
```

Лямбда AST · строки 1200–1215

```
1199 Захват лямбды — [&HLODAssets]
1201 Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Obj))
1203   Вызывает HLODAssets.StaticMeshes.Add(StaticMesh)
1206 Если (UTexture* Texture = Cast<UTexture>(Obj))
1208   Вызывает HLODAssets.Textures.Add(Texture)
1211 Если (UMaterialInterface* Material = Cast<UMaterialInterface>(Obj))
1213   Вызывает HLODAssets.Materials.Add(Material)
```

<a id="sym-185527"></a>

## FWorldPartitionHLODUtilities::SetHLODBuildEvaluator

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.cpp, строка 1295 · function

```
void FWorldPartitionHLODUtilities::SetHLODBuildEvaluator(IWorldPartitionHLODUtilities::FHLODBuildEvaluator BuildEvaluatorDelegate)
```

Выполняет присваивание HLODBuildEvaluatorDelegate из BuildEvaluatorDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1295–1298

```
1297 Записывает в HLODBuildEvaluatorDelegate значение BuildEvaluatorDelegate
```

<a id="sym-185528"></a>

## IMPLEMENT_MODULE

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartitionHLODUtilitiesModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FWorldPartitionHLODUtilitiesModule,WorldPartitionHLODUtilities)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-185529"></a>

## FWorldPartitionHLODUtilitiesModule::StartupModule

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartitionHLODUtilitiesModule.cpp, строка 10 · function

```
void FWorldPartitionHLODUtilitiesModule::StartupModule()
```

Выполняет присваивание Utilities из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в Utilities значение nullptr
```

<a id="sym-185530"></a>

## FWorldPartitionHLODUtilitiesModule::ShutdownModule

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartitionHLODUtilitiesModule.cpp, строка 15 · function

```
void FWorldPartitionHLODUtilitiesModule::ShutdownModule()
```

AST · строки 15–22

```
17 Если (Utilities)
19   Операция — delete Utilities
20   Записывает в Utilities значение nullptr
```

<a id="sym-185531"></a>

## FWorldPartitionHLODUtilitiesModule::GetUtilities

Plugins/Editor/WorldPartitionHLODUtilities/Source/Private/WorldPartitionHLODUtilitiesModule.cpp, строка 24 · function

```
IWorldPartitionHLODUtilities * FWorldPartitionHLODUtilitiesModule::GetUtilities()
```

AST · строки 24–32

```
26 Если (Utilities == nullptr)
28   Записывает в Utilities значение new FWorldPartitionHLODUtilities()
31 Возвращает Utilities
```

<a id="sym-185532"></a>

## UHLODBuilderCustomHLODActorSettings::IsReusingSourceMaterials

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderCustomHLODActor.h, строка 14 · function

```
bool UHLODBuilderCustomHLODActorSettings::IsReusingSourceMaterials() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–14

```
14 Возвращает true
```

<a id="sym-185533"></a>

## UHLODBuilderCustomHLODActor::GetSettingsClass

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderCustomHLODActor.h, строка 23 · prototype

```
TSubclassOf<UHLODBuilderSettings> UHLODBuilderCustomHLODActor::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185431)

<a id="sym-185534"></a>

## UHLODBuilderCustomHLODActor::Build

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderCustomHLODActor.h, строка 24 · prototype

```
TArray<UActorComponent * > UHLODBuilderCustomHLODActor::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<UActorComponent * > & InSourceComponents) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185432)

<a id="sym-185535"></a>

## UHLODBuilderInstancingSettings::ComputeHLODHash

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderInstancing.h, строка 25 · prototype

```
UE_API void UHLODBuilderInstancingSettings::ComputeHLODHash(FHLODHashBuilder & InHashBuilder) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185434)

<a id="sym-185536"></a>

## UHLODBuilderInstancingSettings::IsReusingSourceMaterials

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderInstancing.h, строка 30 · function

```
bool UHLODBuilderInstancingSettings::IsReusingSourceMaterials() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-185537"></a>

## UHLODBuilderInstancing::RequiresWarmup

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderInstancing.h, строка 68 · function

```
bool UHLODBuilderInstancing::RequiresWarmup() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-185538"></a>

## UHLODBuilderInstancing::ShouldIgnoreBatchingPolicy

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderInstancing.h, строка 69 · function

```
bool UHLODBuilderInstancing::ShouldIgnoreBatchingPolicy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-185539"></a>

## UHLODBuilderInstancing::GetSettingsClass

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderInstancing.h, строка 70 · prototype

```
UE_API TSubclassOf<UHLODBuilderSettings> UHLODBuilderInstancing::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185436)

<a id="sym-185540"></a>

## UHLODBuilderInstancing::Build

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderInstancing.h, строка 71 · prototype

```
UE_API TArray<UActorComponent * > UHLODBuilderInstancing::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<UActorComponent * > & InSourceComponents) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185437)

<a id="sym-185541"></a>

## UHLODBuilderMeshApproximateSettings::ComputeHLODHash

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderMeshApproximate.h, строка 19 · prototype

```
void UHLODBuilderMeshApproximateSettings::ComputeHLODHash(FHLODHashBuilder & InHashBuilder) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185441)

<a id="sym-185542"></a>

## UHLODBuilderMeshApproximate::GetSettingsClass

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderMeshApproximate.h, строка 40 · prototype

```
TSubclassOf<UHLODBuilderSettings> UHLODBuilderMeshApproximate::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185442)

<a id="sym-185543"></a>

## UHLODBuilderMeshApproximate::Build

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderMeshApproximate.h, строка 41 · prototype

```
TArray<UActorComponent * > UHLODBuilderMeshApproximate::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<UActorComponent * > & InSourceComponents) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185443)

<a id="sym-185544"></a>

## UHLODBuilderMeshMergeSettings::ComputeHLODHash

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderMeshMerge.h, строка 19 · prototype

```
void UHLODBuilderMeshMergeSettings::ComputeHLODHash(FHLODHashBuilder & InHashBuilder) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185448)

<a id="sym-185545"></a>

## UHLODBuilderMeshMergeSettings::IsReusingSourceMaterials

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderMeshMerge.h, строка 25 · function

```
bool UHLODBuilderMeshMergeSettings::IsReusingSourceMaterials() const
```

Возвращает результат применения оператора ! к MeshMergeSettings.bMergeMaterials.

AST · строки 25–25

```
25 Возвращает !MeshMergeSettings.bMergeMaterials
```

<a id="sym-185546"></a>

## UHLODBuilderMeshMerge::GetSettingsClass

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderMeshMerge.h, строка 46 · prototype

```
TSubclassOf<UHLODBuilderSettings> UHLODBuilderMeshMerge::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185449)

<a id="sym-185547"></a>

## UHLODBuilderMeshMerge::Build

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderMeshMerge.h, строка 47 · prototype

```
TArray<UActorComponent * > UHLODBuilderMeshMerge::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<UActorComponent * > & InSourceComponents) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185450)

<a id="sym-185548"></a>

## UHLODBuilderMeshSimplifySettings::ComputeHLODHash

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderMeshSimplify.h, строка 19 · prototype

```
void UHLODBuilderMeshSimplifySettings::ComputeHLODHash(FHLODHashBuilder & InHashBuilder) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185454)

<a id="sym-185549"></a>

## UHLODBuilderMeshSimplify::GetSettingsClass

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderMeshSimplify.h, строка 40 · prototype

```
TSubclassOf<UHLODBuilderSettings> UHLODBuilderMeshSimplify::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185455)

<a id="sym-185550"></a>

## UHLODBuilderMeshSimplify::Build

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Builders/HLODBuilderMeshSimplify.h, строка 41 · prototype

```
TArray<UActorComponent * > UHLODBuilderMeshSimplify::Build(const FHLODBuildContext & InHLODBuildContext,const TArray<UActorComponent * > & InSourceComponents) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185456)

<a id="sym-185551"></a>

## UWorldPartitionHLODModifierMeshDestruction::CanModifyHLOD

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.h, строка 20 · prototype

```
UE_API bool UWorldPartitionHLODModifierMeshDestruction::CanModifyHLOD(TSubclassOf<UHLODBuilder> InHLODBuilderClass) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185461)

<a id="sym-185552"></a>

## UWorldPartitionHLODModifierMeshDestruction::BeginHLODBuild

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.h, строка 21 · prototype

```
UE_API void UWorldPartitionHLODModifierMeshDestruction::BeginHLODBuild(const FHLODBuildContext & InHLODBuildContext)
```

[Разбор связанной реализации](symbols-0186.md#sym-185466)

<a id="sym-185553"></a>

## UWorldPartitionHLODModifierMeshDestruction::EndHLODBuild

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.h, строка 22 · prototype

```
UE_API void UWorldPartitionHLODModifierMeshDestruction::EndHLODBuild(TArray<UActorComponent * > & InOutComponents)
```

[Разбор связанной реализации](symbols-0186.md#sym-185467)

<a id="sym-185554"></a>

## UWorldPartitionHLODModifierMeshDestruction::MustBeLoadedOnServer

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Modifiers/HLODModifierMeshDestruction.h, строка 23 · prototype

```
UE_API bool UWorldPartitionHLODModifierMeshDestruction::MustBeLoadedOnServer() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185471)

<a id="sym-185555"></a>

## UHLODRebuildPolicyHashData::ToString

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyHashCompare.h, строка 15 · function

```
FString UHLODRebuildPolicyHashData::ToString() const
```

AST · строки 15–15

```
15 Возвращает HLODHashReport
```

<a id="sym-185556"></a>

## UHLODRebuildPolicyHashCompare::GetRebuildPolicyDataType

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyHashCompare.h, строка 39 · function

```
TSubclassOf<UHLODRebuildPolicyData> UHLODRebuildPolicyHashCompare::GetRebuildPolicyDataType() const
```

Возвращает результат UHLODRebuildPolicyHashData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает UHLODRebuildPolicyHashData::StaticClass()
```

<a id="sym-185557"></a>

## UHLODRebuildPolicyHashCompare::Evaluate

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyHashCompare.h, строка 40 · prototype

```
EHLODRebuildPolicyDecision UHLODRebuildPolicyHashCompare::Evaluate(const AWorldPartitionHLOD * InHLODActor,const UHLODRebuildPolicyData * InOldData,const UHLODRebuildPolicyData * InNewData,FString & OutReason) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185473)

<a id="sym-185558"></a>

## UHLODRebuildPolicyHashCompare::ComputeDataForRebuildPolicy

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyHashCompare.h, строка 41 · prototype

```
UHLODRebuildPolicyData * UHLODRebuildPolicyHashCompare::ComputeDataForRebuildPolicy(const AWorldPartitionHLOD * InHLODActor,const TArray<UActorComponent * > & InSourceComponents,const UHLODRebuildPolicyData * InExistingPolicyData) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185472)

<a id="sym-185559"></a>

## UHLODRebuildPolicyHashCompare::ComputeHLODHash

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyHashCompare.h, строка 44 · prototype

```
void UHLODRebuildPolicyHashCompare::ComputeHLODHash(FHLODHashBuilder & InHashBuilder,const AWorldPartitionHLOD * InHLODActor,const TArray<UActorComponent * > & InSourceComponents) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185474)

<a id="sym-185560"></a>

## FHLODCaptureImage::FHLODCaptureImage

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.h, строка 32 · function

```
FHLODCaptureImage::FHLODCaptureImage()
```

AST · строки 32–36

```
33 Инициализирует — : Width(0) , Height(0) , BytesPerPixel(0)
36 Пустое тело функции.
```

<a id="sym-185561"></a>

## FHLODCaptureFrame::FHLODCaptureFrame

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.h, строка 59 · function

```
FHLODCaptureFrame::FHLODCaptureFrame()
```

AST · строки 59–64

```
60 Инициализирует — : CameraLocation(ForceInitToZero) , CameraRotation(ForceInitToZero) , OrthoWidth(0.0f)
63 Пустое тело функции.
```

<a id="sym-185562"></a>

## UHLODRebuildPolicyImageData::CompressData

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.h, строка 100 · prototype

```
void UHLODRebuildPolicyImageData::CompressData() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185500)

<a id="sym-185563"></a>

## UHLODRebuildPolicyImageData::DecompressData

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.h, строка 101 · prototype

```
bool UHLODRebuildPolicyImageData::DecompressData() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185502)

<a id="sym-185564"></a>

## UHLODRebuildPolicyImageData::PreSave

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.h, строка 105 · prototype

```
void UHLODRebuildPolicyImageData::PreSave(FObjectPreSaveContext InObjectSaveContext)
```

[Разбор связанной реализации](symbols-0186.md#sym-185499)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-185565"></a>

## UHLODRebuildPolicyImageCompare::GetRebuildPolicyDataType

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.h, строка 122 · function

```
TSubclassOf<UHLODRebuildPolicyData> UHLODRebuildPolicyImageCompare::GetRebuildPolicyDataType() const
```

Возвращает результат UHLODRebuildPolicyImageData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает UHLODRebuildPolicyImageData::StaticClass()
```

<a id="sym-185566"></a>

## UHLODRebuildPolicyImageCompare::Evaluate

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.h, строка 123 · prototype

```
EHLODRebuildPolicyDecision UHLODRebuildPolicyImageCompare::Evaluate(const AWorldPartitionHLOD * InHLODActor,const UHLODRebuildPolicyData * InOldData,const UHLODRebuildPolicyData * InNewData,FString & OutReason) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185497)

<a id="sym-185567"></a>

## UHLODRebuildPolicyImageCompare::ComputeDataForRebuildPolicy

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/RebuildPolicies/HLODRebuildPolicyImageCompare.h, строка 124 · prototype

```
UHLODRebuildPolicyData * UHLODRebuildPolicyImageCompare::ComputeDataForRebuildPolicy(const AWorldPartitionHLOD * InHLODActor,const TArray<UActorComponent * > & InSourceComponents,const UHLODRebuildPolicyData * InExistingPolicyData) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185487)

<a id="sym-185568"></a>

## FWorldPartitionHLODUtilities::CreateHLODActors

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.h, строка 13 · prototype

```
TArray<AWorldPartitionHLOD * > FWorldPartitionHLODUtilities::CreateHLODActors(FHLODCreationContext & InCreationContext,const FHLODCreationParams & InCreationParams,const TArray<IStreamingGenerationContext::FActorInstance> & InActors)
```

[Разбор связанной реализации](symbols-0186.md#sym-185509)

<a id="sym-185569"></a>

## FWorldPartitionHLODUtilities::BuildHLOD

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.h, строка 14 · prototype

```
bool FWorldPartitionHLODUtilities::BuildHLOD(const FHLODBuildParams & InBuildParams)
```

[Разбор связанной реализации](symbols-0186.md#sym-185524)

<a id="sym-185570"></a>

## FWorldPartitionHLODUtilities::GetHLODBuilderClass

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.h, строка 15 · prototype

```
TSubclassOf<UHLODBuilder> FWorldPartitionHLODUtilities::GetHLODBuilderClass(const UHLODLayer * InHLODLayer)
```

[Разбор связанной реализации](symbols-0186.md#sym-185510)

<a id="sym-185571"></a>

## FWorldPartitionHLODUtilities::CreateHLODBuilderSettings

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.h, строка 16 · prototype

```
UHLODBuilderSettings * FWorldPartitionHLODUtilities::CreateHLODBuilderSettings(UHLODLayer * InHLODLayer)
```

[Разбор связанной реализации](symbols-0186.md#sym-185511)

<a id="sym-185572"></a>

## FWorldPartitionHLODUtilities::SetHLODBuildEvaluator

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartition/HLOD/Utilities/WorldPartitionHLODUtilities.h, строка 17 · prototype

```
void FWorldPartitionHLODUtilities::SetHLODBuildEvaluator(IWorldPartitionHLODUtilities::FHLODBuildEvaluator BuildEvaluatorDelegate)
```

[Разбор связанной реализации](symbols-0186.md#sym-185527)

<a id="sym-185573"></a>

## FWorldPartitionHLODUtilitiesModule::ShutdownModule

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartitionHLODUtilitiesModule.h, строка 15 · prototype

```
UE_API void FWorldPartitionHLODUtilitiesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0186.md#sym-185530)

<a id="sym-185574"></a>

## FWorldPartitionHLODUtilitiesModule::StartupModule

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartitionHLODUtilitiesModule.h, строка 16 · prototype

```
UE_API void FWorldPartitionHLODUtilitiesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0186.md#sym-185529)

<a id="sym-185575"></a>

## FWorldPartitionHLODUtilitiesModule::GetUtilities

Plugins/Editor/WorldPartitionHLODUtilities/Source/Public/WorldPartitionHLODUtilitiesModule.h, строка 18 · prototype

```
UE_API IWorldPartitionHLODUtilities * FWorldPartitionHLODUtilitiesModule::GetUtilities()
```

[Разбор связанной реализации](symbols-0186.md#sym-185531)

<a id="sym-185576"></a>

## FEnhancedActionKeyMapping::GetPlayerMappableKeySettings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedActionKeyMapping.cpp, строка 27 · function

```
UPlayerMappableKeySettings * FEnhancedActionKeyMapping::GetPlayerMappableKeySettings() const
```

AST · строки 27–39

```
29 Выбор ветви — switch (SettingBehavior)
31   Ветка EPlayerMappableKeySettingBehaviors::InheritSettingsFromAction
32     Возвращает Action != nullptr ? Action->GetPlayerMappableKeySettings() : nullptr
33   Ветка EPlayerMappableKeySettingBehaviors::OverrideSettings
34     Возвращает PlayerMappableKeySettings
35   Ветка EPlayerMappableKeySettingBehaviors::IgnoreSettings
36     Возвращает nullptr
38 Возвращает nullptr
```

<a id="sym-185577"></a>

## FEnhancedActionKeyMapping::FEnhancedActionKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedActionKeyMapping.cpp, строка 41 · function

```
FEnhancedActionKeyMapping::FEnhancedActionKeyMapping(const UInputAction * InAction,const FKey InKey)
```

AST · строки 41–46

```
42 Инициализирует — : Action(InAction) , Key(InKey) , bShouldBeIgnored(false) , bHasAlwaysTickTrigger(false)
46 Пустое тело функции.
```

<a id="sym-185578"></a>

## FEnhancedActionKeyMapping::GetMappingName

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedActionKeyMapping.cpp, строка 48 · function

```
FName FEnhancedActionKeyMapping::GetMappingName() const
```

AST · строки 48–58

```
50 Если (IsPlayerMappable())
52   Если (UPlayerMappableKeySettings* MappableKeySettings = GetPlayerMappableKeySettings())
54     Возвращает MappableKeySettings->MakeMappingName(this)
57 Возвращает NAME_None
```

<a id="sym-185579"></a>

## FEnhancedActionKeyMapping::GetDisplayName

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedActionKeyMapping.cpp, строка 60 · function

```
const FText & FEnhancedActionKeyMapping::GetDisplayName() const
```

Границы Ctags · строки 60–67

```
62 Если (UPlayerMappableKeySettings* MappableKeySettings = GetPlayerMappableKeySettings())
64   Возвращает MappableKeySettings->DisplayName
66 Возвращает FText::GetEmpty()
```

<a id="sym-185580"></a>

## FEnhancedActionKeyMapping::GetDisplayCategory

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedActionKeyMapping.cpp, строка 69 · function

```
const FText & FEnhancedActionKeyMapping::GetDisplayCategory() const
```

Границы Ctags · строки 69–76

```
71 Если (UPlayerMappableKeySettings* MappableKeySettings = GetPlayerMappableKeySettings())
73   Возвращает MappableKeySettings->DisplayCategory
75 Возвращает FText::GetEmpty()
```

<a id="sym-185581"></a>

## FEnhancedActionKeyMapping::IsPlayerMappable

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedActionKeyMapping.cpp, строка 78 · function

```
bool FEnhancedActionKeyMapping::IsPlayerMappable() const
```

AST · строки 78–81

```
80 Возвращает GetPlayerMappableKeySettings() != nullptr
```

<a id="sym-185582"></a>

## FEnhancedActionKeyMapping::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedActionKeyMapping.cpp, строка 84 · function

```
EDataValidationResult FEnhancedActionKeyMapping::IsDataValid(FDataValidationContext & Context) const
```

AST с фрагментами · строки 84–215

```
86 Объявляет — EDataValidationResult Result = EDataValidationResult::Valid;
89 Если (Action == nullptr)
91   Записывает в Result значение EDataValidationResult::Invalid
92   Вызывает Context.AddError(LOCTEXT("NullInputAction", "A mapping cannot have an empty input action!"))
96 Если (PlayerMappableKeySettings != nullptr)
98   Записывает в Result значение CombineDataValidationResults(Result, PlayerMappableKeySettings->IsDataValid(Context))
104 Если (UE::EnhancedInput::CVarCheckForEmptyKeyMappingsDuringValidation.GetValueOnAnyThread() && Key == EKeys::Invalid)
106   Записывает в Result значение EDataValidationResult::Invalid
108   Объявляет — FFormatNamedArguments Args;
109   Вызывает Args.Add(TEXT("ActionName"), FText::FromString(GetNameSafe(Action)))
111   Объявляет — const FText ErrorMsg = FText::Format( LOCTEXT("MappedToInvalidKey", "Mapping to Input Action {ActionName}. \nEnhanced Input Key Mappings cannot be mapped to EKeys::Invalid when 'EnhancedInput.Mappings.bCheckForEmptyKeyMappingsDuringValidation' is true!"), Args);
116   Вызывает Context.AddError(ErrorMsg)
120 Объявляет — bool bContextContainsComboTrigger = false;
121 Объявляет — bool bContextContainsNonComboTrigger = false;
122 Перебор — for (const UInputTrigger* Trigger : Triggers)
124   Если (Trigger != nullptr)
126     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // check if it the trigger is a combo or not Trigger->IsA(UInputTriggerCombo::StaticClass()) ? bContextContainsComboTrigger = true : bContextContainsNonComboTrigger = true;
129     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Result = CombineDataValidationResults(Result, Trigger->IsDataValid(Context));
133   Иначе
135     Записывает в Result значение EDataValidationResult::Invalid
136     Объявляет — FFormatNamedArguments Args;
137     Вызывает Args.Add("InputActionName", FText::FromString(GetNameSafe(Action)))
138     Вызывает Context.AddError(FText::Format(LOCTEXT("NullInputTriggerWithAction", "There cannot be a null Input Trigger on a key mapping for Input Action '{InputActionName}'"), Args))
142 Если (Action)
144   Объявляет — bool bInputActionContainsComboTrigger = false;
145   Объявляет — bool bInputActionContainsNonComboTrigger = false;
147   Перебор — for (const UInputTrigger* Trigger : Action->Triggers)
149     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Trigger != nullptr)
152     Операция — Trigger->IsA(UInputTriggerCombo::StaticClass()) ? bInputActionContainsComboTrigger = true : bInputActionContainsNonComboTrigger = true
154     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
157   Объявляет — FFormatNamedArguments Args;
158   Вызывает Args.Add("InputActionName", FText::FromName(Action->GetFName()))
159   Вызывает Args.Add("KeyBeingMapped", Key.GetDisplayName())
160   Объявляет — FText DefaultComboNonComboWarning = LOCTEXT("DefaultComboNonComboWarningText", "The mapping of {InputActionName} to {KeyBeingMapped} has a Combo Trigger ({ComboTriggerLocation}) with additional non-combo triggers ({NonComboTriggerLocation}). Mixing Combo Triggers with other types of Triggers is not supported. Consider putting the Combo Trigger(s) on a seperate mapping or making a seperate Input Action for them.");
161   Если (bContextContainsComboTrigger)
163     Вызывает Args.Add("ComboTriggerLocation", LOCTEXT("ComboInContextText", "From the Mapping Context"))
164     Если (bContextContainsNonComboTrigger)
166       Записывает в Result значение EDataValidationResult::Invalid
167       Вызывает Args.Add("NonComboTriggerLocation", LOCTEXT("NonComboInContextText", "From the Mapping Context"))
168       Вызывает Context.AddError(FText::Format(DefaultComboNonComboWarning, Args))
171     Если (bInputActionContainsNonComboTrigger)
173       Вызывает Args.Add("NonComboTriggerLocation", LOCTEXT("NonComboInInputActionText", "From the Input Action"))
174       Записывает в Result значение EDataValidationResult::Invalid
175       Вызывает Context.AddError(FText::Format(DefaultComboNonComboWarning, Args))
179   Если (bInputActionContainsComboTrigger)
181     Вызывает Args.Add("ComboTriggerLocation", LOCTEXT("ComboInInputActionText", "From the Input Action"))
183     Если (bContextContainsNonComboTrigger)
185       Записывает в Result значение EDataValidationResult::Invalid
186       Вызывает Args.Add("NonComboTriggerLocation", LOCTEXT("NonComboInContextText", "From the Mapping Context"))
187       Вызывает Context.AddError(FText::Format(DefaultComboNonComboWarning, Args))
190     Если (bInputActionContainsNonComboTrigger)
192       Вызывает Args.Add("NonComboTriggerLocation", LOCTEXT("NonComboInInputActionText", "From the Input Action"))
193       Записывает в Result значение EDataValidationResult::Invalid
194       Вызывает Context.AddError(FText::Format(DefaultComboNonComboWarning, Args))
200 Перебор — for (const UInputModifier* Modifier : Modifiers)
202   Если (Modifier != nullptr)
204     Записывает в Result значение CombineDataValidationResults(Result, Modifier->IsDataValid(Context))
206   Иначе
208     Записывает в Result значение EDataValidationResult::Invalid
209     Объявляет — FFormatNamedArguments Args;
210     Вызывает Args.Add("InputActionName", FText::FromString(GetNameSafe(Action)))
211     Вызывает Context.AddError(FText::Format(LOCTEXT("NullInputModifierWithAction", "There cannot be a null Input Modifier on a key mapping for Input Action '{InputActionName}'"), Args))
214 Возвращает Result
```

<a id="sym-185583"></a>

## FEnhancedActionKeyMapping::operator ==

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedActionKeyMapping.cpp, строка 219 · function

```
bool FEnhancedActionKeyMapping::operator ==(const FEnhancedActionKeyMapping & Other) const
```

AST · строки 219–225

```
221 Возвращает (Action == Other.Action && Key == Other.Key && Triggers == Other.Triggers && Modifiers == Other.Modifiers)
```

<a id="sym-185584"></a>

## UEnhancedInputActionDelegateBinding::UEnhancedInputActionDelegateBinding

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputActionDelegateBinding.cpp, строка 8 · function

```
UEnhancedInputActionDelegateBinding::UEnhancedInputActionDelegateBinding(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-185585"></a>

## UEnhancedInputActionDelegateBinding::BindToInputComponent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputActionDelegateBinding.cpp, строка 13 · function

```
void UEnhancedInputActionDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

AST · строки 13–25

```
15 Объявляет — UEnhancedInputComponent* Component = Cast<UEnhancedInputComponent>(InputComponent);
16 Если (!Component)
18   Завершает вызов без значения
21 Перебор — for(const FBlueprintEnhancedInputActionBinding& Binding : InputActionDelegateBindings)
23   Вызывает Component->BindAction(Binding.InputAction.Get(), Binding.TriggerEvent, ObjectToBindTo, Binding.FunctionNameToBind)
```

<a id="sym-185586"></a>

## UEnhancedInputActionValueBinding::UEnhancedInputActionValueBinding

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputActionDelegateBinding.cpp, строка 27 · function

```
UEnhancedInputActionValueBinding::UEnhancedInputActionValueBinding(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–30

```
28 Инициализирует — : Super(ObjectInitializer)
29 Пустое тело функции.
```

<a id="sym-185587"></a>

## UEnhancedInputActionValueBinding::BindToInputComponent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputActionDelegateBinding.cpp, строка 32 · function

```
void UEnhancedInputActionValueBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

AST · строки 32–44

```
34 Объявляет — UEnhancedInputComponent* Component = Cast<UEnhancedInputComponent>(InputComponent);
35 Если (!Component)
37   Завершает вызов без значения
40 Перебор — for (const FBlueprintEnhancedInputActionBinding& Binding : InputActionValueBindings)
42   Вызывает Component->BindActionValue(Binding.InputAction)
```

<a id="sym-185588"></a>

## UEnhancedInputComponent::UEnhancedInputComponent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 10 · function

```
UEnhancedInputComponent::UEnhancedInputComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–15

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в Priority значение -1
14 Записывает в bBlockInput значение false
```

<a id="sym-185589"></a>

## UEnhancedInputComponent::ShouldCheckForLegacyKeyConsumption

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 17 · function

```
bool UEnhancedInputComponent::ShouldCheckForLegacyKeyConsumption() const
```

AST · строки 17–20

```
19 Возвращает bShouldCheckForLegacyKeyConsumption
```

<a id="sym-185590"></a>

## UEnhancedInputComponent::SetShouldFireDelegatesInEditor

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 22 · function

```
void UEnhancedInputComponent::SetShouldFireDelegatesInEditor(const bool bInNewValue)
```

AST · строки 22–34

```
24 Записывает в bShouldFireDelegatesInEditor значение bInNewValue
27 Если (HasBindings())
29   Перебор — for (auto& Binding : GetActionEventBindings())
31     Вызывает Binding->SetShouldFireWithEditorScriptGuard(bShouldFireDelegatesInEditor)
```

<a id="sym-185591"></a>

## UEnhancedInputComponent::HasBindings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 36 · function

```
bool UEnhancedInputComponent::HasBindings() const
```

AST · строки 36–39

```
38 Возвращает GetActionEventBindings().Num() > 0 || GetActionValueBindings().Num() > 0 || GetDebugKeyBindings().Num() > 0 || Super::HasBindings()
```

<a id="sym-185592"></a>

## UEnhancedInputComponent::ClearActionBindings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 41 · function

```
void UEnhancedInputComponent::ClearActionBindings()
```

AST · строки 41–46

```
43 Вызывает Super::ClearActionBindings()
45 Вызывает ClearActionEventBindings()
```

<a id="sym-185593"></a>

## UEnhancedInputComponent::ClearBindingsForObject

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 48 · function

```
void UEnhancedInputComponent::ClearBindingsForObject(UObject * InOwner)
```

AST · строки 48–59

```
50 Вызывает Super::ClearBindingsForObject(InOwner)
52 Цикл — for (int32 Index = EnhancedActionEventBindings.Num() - 1; Index >= 0; --Index)
54   Если (EnhancedActionEventBindings[Index]->IsBoundToObject(InOwner))
56     Вызывает EnhancedActionEventBindings.RemoveAtSwap(Index, EAllowShrinking::No)
```

<a id="sym-185594"></a>

## RemoveBindingByIndex

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 62 · function

```
bool RemoveBindingByIndex(TArray<T> & Bindings,const int32 BindingIndex)
```

AST · строки 62–70

```
64 Если (BindingIndex >= 0 && BindingIndex < Bindings.Num())
66   Вызывает Bindings.RemoveAt(BindingIndex, EAllowShrinking::No)
67   Возвращает true
69 Возвращает false
```

<a id="sym-185595"></a>

## UEnhancedInputComponent::RemoveActionEventBinding

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 72 · function

```
bool UEnhancedInputComponent::RemoveActionEventBinding(const int32 BindingIndex)
```

Возвращает результат RemoveBindingByIndex с аргументами EnhancedActionEventBindings, BindingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает RemoveBindingByIndex(EnhancedActionEventBindings, BindingIndex)
```

<a id="sym-185596"></a>

## UEnhancedInputComponent::RemoveActionValueBinding

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 77 · function

```
bool UEnhancedInputComponent::RemoveActionValueBinding(const int32 BindingIndex)
```

Возвращает результат RemoveBindingByIndex с аргументами EnhancedActionValueBindings, BindingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает RemoveBindingByIndex(EnhancedActionValueBindings, BindingIndex)
```

<a id="sym-185597"></a>

## UEnhancedInputComponent::RemoveDebugKeyBinding

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 82 · function

```
bool UEnhancedInputComponent::RemoveDebugKeyBinding(const int32 BindingIndex)
```

Возвращает результат RemoveBindingByIndex с аргументами DebugKeyBindings, BindingIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает RemoveBindingByIndex(DebugKeyBindings, BindingIndex)
```

<a id="sym-185598"></a>

## UEnhancedInputComponent::RemoveBindingByHandle

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 87 · function

```
bool UEnhancedInputComponent::RemoveBindingByHandle(const uint32 Handle)
```

AST · строки 87–99

```
89 Объявляет — auto TryRemove = [](auto& Bindings, auto Predicate) { int32 EventFoundIndex = Bindings.IndexOfByPredicate(Predicate); return EventFoundIndex != INDEX_NONE && RemoveBindingByIndex(Bindings, EventFoundIndex); };
96 Возвращает TryRemove(EnhancedActionEventBindings, [Handle](const TUniquePtr<FEnhancedInputActionEventBinding>& Binding) { return Binding->GetHandle() == Handle; }) || TryRemove(EnhancedActionValueBindings, [Handle](const FEnhancedInputActionValueBinding& Binding) { return Binding.GetHandle() == Handle; }) || TryRemove(DebugKeyBindings, [Handle](const TUniquePtr<FInputDebugKeyBinding>& Binding) { return Binding->GetHandle() == Handle; })
```

<a id="sym-185599"></a>

## UEnhancedInputComponent::RemoveBindingByHandle::__anone46960940102

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 90 · function

```
UEnhancedInputComponent::RemoveBindingByHandle::__anone46960940102(auto& Bindings, auto Predicate)
```

Лямбда AST · строки 90–93

```
89 Захват лямбды — []
91 Объявляет — int32 EventFoundIndex = Bindings.IndexOfByPredicate(Predicate);
92 Возвращает EventFoundIndex != INDEX_NONE && RemoveBindingByIndex(Bindings, EventFoundIndex)
```

<a id="sym-185600"></a>

## UEnhancedInputComponent::RemoveBindingByHandle::__anone46960940202

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 96 · function

```
UEnhancedInputComponent::RemoveBindingByHandle::__anone46960940202(const TUniquePtr<FEnhancedInputActionEventBinding>& Binding)
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [Handle]
96 Возвращает Binding->GetHandle() == Handle
```

<a id="sym-185601"></a>

## UEnhancedInputComponent::RemoveBindingByHandle::__anone46960940302

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 97 · function

```
UEnhancedInputComponent::RemoveBindingByHandle::__anone46960940302(const FEnhancedInputActionValueBinding& Binding)
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [Handle]
97 Возвращает Binding.GetHandle() == Handle
```

<a id="sym-185602"></a>

## UEnhancedInputComponent::RemoveBindingByHandle::__anone46960940402

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 98 · function

```
UEnhancedInputComponent::RemoveBindingByHandle::__anone46960940402(const TUniquePtr<FInputDebugKeyBinding>& Binding)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [Handle]
98 Возвращает Binding->GetHandle() == Handle
```

<a id="sym-185603"></a>

## UEnhancedInputComponent::RemoveBinding

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 101 · function

```
bool UEnhancedInputComponent::RemoveBinding(const FInputBindingHandle & BindingToRemove)
```

AST · строки 101–104

```
103 Возвращает RemoveBindingByHandle(BindingToRemove.GetHandle())
```

<a id="sym-185604"></a>

## UEnhancedInputComponent::GetBoundActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 106 · function

```
FInputActionValue UEnhancedInputComponent::GetBoundActionValue(const UInputAction * Action) const
```

AST · строки 106–116

```
108 Перебор — for (const FEnhancedInputActionValueBinding& Binding : GetActionValueBindings())
110   Если (Binding.GetAction() == Action)
112     Возвращает Binding.GetValue()
115 Возвращает FInputActionValue(Action ? Action->ValueType : EInputActionValueType::Axis3D, FVector::ZeroVector)
```

<a id="sym-185605"></a>

## FInputBindingHandle::FInputBindingHandle

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputComponent.cpp, строка 121 · function

```
FInputBindingHandle::FInputBindingHandle()
```

AST · строки 121–125

```
124 Записывает в Handle значение GInputBindingHandle++
```

<a id="sym-185606"></a>

## UEnhancedInputDeveloperSettings::UEnhancedInputDeveloperSettings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputDeveloperSettings.cpp, строка 11 · function

```
UEnhancedInputDeveloperSettings::UEnhancedInputDeveloperSettings(const FObjectInitializer & Initializer)
```

AST · строки 11–24

```
12 Инициализирует — : Super(Initializer) , UserSettingsClass(UEnhancedInputUserSettings::StaticClass()) , DefaultPlayerMappableKeyProfileClass(UEnhancedPlayerMappableKeyProfile::StaticClass()) , DefaultWorldInputClass(UEnhancedPlayerInput::StaticClass()) , bSendTriggeredEventsWhenInputIsFlushed(true) , bEnableUserSettings(true) , bEnableDefaultMappingContexts(true) , bShouldOnlyTriggerLastActionInChord(true) , bEnableInputModeFiltering(true) , bEnableWorldSubsystem(false)
23 Вызывает PlatformSettings.Initialize(UEnhancedInputPlatformSettings::StaticClass())
```

<a id="sym-185607"></a>

## UE::Input::RebuildAllControlMappings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 22 · function

```
void UE::Input::RebuildAllControlMappings(const TArray<FString> & Args)
```

AST · строки 22–28

```
24 Вызывает UEnhancedInputLibrary::ForEachSubsystem([Args](IEnhancedInputSubsystemInterface* Subsystem) { Subsystem->RequestRebuildControlMappings(); })
```

<a id="sym-185608"></a>

## UE::Input::RebuildAllControlMappings::__anon72dafdf60102

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 25 · function

```
UE::Input::RebuildAllControlMappings::__anon72dafdf60102(IEnhancedInputSubsystemInterface* Subsystem)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [Args]
26 Вызывает Subsystem->RequestRebuildControlMappings()
```

<a id="sym-185609"></a>

## UEnhancedInputLibrary::ForEachSubsystem

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 37 · function

```
void UEnhancedInputLibrary::ForEachSubsystem(TFunctionRef<void (IEnhancedInputSubsystemInterface *)> SubsystemPredicate)
```

AST · строки 37–53

```
40 Если (GetDefault<UEnhancedInputDeveloperSettings>()->bEnableWorldSubsystem)
42   Цикл — for (TObjectIterator<UEnhancedInputWorldSubsystem> It; It; ++It)
44     Вызывает SubsystemPredicate(Cast<IEnhancedInputSubsystemInterface>(*It))
49 Цикл — for (TObjectIterator<UEnhancedInputLocalPlayerSubsystem> It; It; ++It)
51   Вызывает SubsystemPredicate(Cast<IEnhancedInputSubsystemInterface>(*It))
```

<a id="sym-185610"></a>

## UEnhancedInputLibrary::RequestRebuildControlMappingsUsingContext

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 55 · function

```
void UEnhancedInputLibrary::RequestRebuildControlMappingsUsingContext(const UInputMappingContext * Context,bool bForceImmediately)
```

AST · строки 55–67

```
57 Вызывает ForEachSubsystem([Context, bForceImmediately](IEnhancedInputSubsystemInterface* Subsystem) { check(Subsystem); if (Subsystem && Subsystem->HasMappingContext(Context)) { FModifyContextOptions Options {}; Options.bForceImmediately = bForceImmediately; Subsystem->RequestRebuildControlMappings(Options); } })
```

<a id="sym-185611"></a>

## UEnhancedInputLibrary::RequestRebuildControlMappingsUsingContext::__anon72dafdf60202

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 58 · function

```
UEnhancedInputLibrary::RequestRebuildControlMappingsUsingContext::__anon72dafdf60202(IEnhancedInputSubsystemInterface* Subsystem)
```

Лямбда AST · строки 58–66

```
57 Захват лямбды — [Context, bForceImmediately]
59 Вызывает check(Subsystem)
60 Если (Subsystem && Subsystem->HasMappingContext(Context))
62   Объявляет — FModifyContextOptions Options {};
63   Записывает в Options.bForceImmediately значение bForceImmediately
64   Вызывает Subsystem->RequestRebuildControlMappings(Options)
```

<a id="sym-185612"></a>

## UEnhancedInputLibrary::GetBoundActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 69 · function

```
FInputActionValue UEnhancedInputLibrary::GetBoundActionValue(AActor * Actor,const UInputAction * Action)
```

AST · строки 69–90

```
71 Если (Actor && Action)
73   Объявляет — UEnhancedInputComponent* EIC = Cast<UEnhancedInputComponent>(Actor->InputComponent);
74   Возвращает EIC ? EIC->GetBoundActionValue(Action) : FInputActionValue(Action->ValueType, FVector::ZeroVector)
76 Иначе
78   Если (!Actor)
80     Вызывает UE_LOGF(LogEnhancedInput, Error, "UEnhancedInputLibrary::GetBoundActionValue was called with an invalid Actor!")
83   Если (!Action)
85     Вызывает UE_LOGF(LogEnhancedInput, Error, "UEnhancedInputLibrary::GetBoundActionValue was called with an invalid Action!")
87   Вызывает ensureMsgf(false, TEXT("Invalid GetBoundActionValue call. Check logs for details!"))
89 Возвращает FInputActionValue()
```

<a id="sym-185613"></a>

## UEnhancedInputLibrary::BreakInputActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 93 · function

```
void UEnhancedInputLibrary::BreakInputActionValue(FInputActionValue InActionValue,double & X,double & Y,double & Z,EInputActionValueType & Type)
```

AST · строки 93–100

```
95 Объявляет — FVector AsAxis3D = InActionValue.Get<FInputActionValue::Axis3D>();
96 Записывает в X значение AsAxis3D.X
97 Записывает в Y значение AsAxis3D.Y
98 Записывает в Z значение AsAxis3D.Z
99 Записывает в Type значение InActionValue.GetValueType()
```

<a id="sym-185614"></a>

## UEnhancedInputLibrary::GetPlayerMappableKeySettings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 102 · function

```
UPlayerMappableKeySettings * UEnhancedInputLibrary::GetPlayerMappableKeySettings(const FEnhancedActionKeyMapping & ActionKeyMapping)
```

Возвращает результат ActionKeyMapping.GetPlayerMappableKeySettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает ActionKeyMapping.GetPlayerMappableKeySettings()
```

<a id="sym-185615"></a>

## UEnhancedInputLibrary::GetMappingName

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 107 · function

```
FName UEnhancedInputLibrary::GetMappingName(const FEnhancedActionKeyMapping & ActionKeyMapping)
```

Возвращает результат ActionKeyMapping.GetMappingName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает ActionKeyMapping.GetMappingName()
```

<a id="sym-185616"></a>

## UEnhancedInputLibrary::IsActionKeyMappingPlayerMappable

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 112 · function

```
bool UEnhancedInputLibrary::IsActionKeyMappingPlayerMappable(const FEnhancedActionKeyMapping & ActionKeyMapping)
```

Возвращает результат ActionKeyMapping.IsPlayerMappable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает ActionKeyMapping.IsPlayerMappable()
```

<a id="sym-185617"></a>

## UEnhancedInputLibrary::MakeInputActionValueOfType

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 117 · function

```
FInputActionValue UEnhancedInputLibrary::MakeInputActionValueOfType(double X,double Y,double Z,const EInputActionValueType ValueType)
```

AST · строки 117–120

```
119 Возвращает FInputActionValue(ValueType, FVector(X, Y, Z))
```

<a id="sym-185618"></a>

## UEnhancedInputLibrary::Conv_InputActionValueToBool

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 124 · function

```
bool UEnhancedInputLibrary::Conv_InputActionValueToBool(FInputActionValue InValue)
```

AST · строки 124–127

```
126 Возвращает InValue.Get<bool>()
```

<a id="sym-185619"></a>

## UEnhancedInputLibrary::Conv_InputActionValueToAxis1D

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 129 · function

```
double UEnhancedInputLibrary::Conv_InputActionValueToAxis1D(FInputActionValue InValue)
```

AST · строки 129–132

```
131 Возвращает static_cast<double>(InValue.Get<FInputActionValue::Axis1D>())
```

<a id="sym-185620"></a>

## UEnhancedInputLibrary::Conv_InputActionValueToAxis2D

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 134 · function

```
FVector2D UEnhancedInputLibrary::Conv_InputActionValueToAxis2D(FInputActionValue InValue)
```

AST · строки 134–137

```
136 Возвращает InValue.Get<FInputActionValue::Axis2D>()
```

<a id="sym-185621"></a>

## UEnhancedInputLibrary::Conv_InputActionValueToAxis3D

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 139 · function

```
FVector UEnhancedInputLibrary::Conv_InputActionValueToAxis3D(FInputActionValue InValue)
```

AST · строки 139–142

```
141 Возвращает InValue.Get<FInputActionValue::Axis3D>()
```

<a id="sym-185622"></a>

## UEnhancedInputLibrary::Conv_InputActionValueToString

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 144 · function

```
FString UEnhancedInputLibrary::Conv_InputActionValueToString(FInputActionValue ActionValue)
```

Возвращает результат ActionValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает ActionValue.ToString()
```

<a id="sym-185623"></a>

## UEnhancedInputLibrary::Conv_TriggerEventValueToString

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 149 · function

```
FString UEnhancedInputLibrary::Conv_TriggerEventValueToString(const ETriggerEvent TriggerEvent)
```

Возвращает результат UE::Input::LexToString с аргументами TriggerEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает UE::Input::LexToString(TriggerEvent)
```

<a id="sym-185624"></a>

## UEnhancedInputLibrary::FlushPlayerInput

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputLibrary.cpp, строка 154 · function

```
void UEnhancedInputLibrary::FlushPlayerInput(APlayerController * PlayerController)
```

AST · строки 154–160

```
156 Если (PlayerController)
158   Вызывает PlayerController->FlushPressedKeys()
```

<a id="sym-185625"></a>

## DEFINE_LOG_CATEGORY

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 25 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS DEFINE_LOG_CATEGORY(LogEnhancedInput)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-185626"></a>

## FEnhancedInputModule::StartupModule

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 32 · prototype

```
void FEnhancedInputModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-185627"></a>

## FEnhancedInputModule::ShutdownModule

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 33 · prototype

```
void FEnhancedInputModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0186.md#sym-185640)

<a id="sym-185628"></a>

## FEnhancedInputModule::Tick

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 37 · prototype

```
void FEnhancedInputModule::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185641)

Комментарий исходника

```
FTickableGameObject interface
```

<a id="sym-185629"></a>

## FEnhancedInputModule::GetTickableTickType

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 39 · function

```
ETickableTickType FEnhancedInputModule::GetTickableTickType() const
```

AST · строки 39–48

```
42 Если (IsRunningDedicatedServer())
44   Возвращает ETickableTickType::Never
47 Возвращает ETickableTickType::Always
```

<a id="sym-185630"></a>

## FEnhancedInputModule::GetStatId

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 50 · function

```
TStatId FEnhancedInputModule::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FEnhancedInputModule, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FEnhancedInputModule, STATGROUP_Tickables)
```

<a id="sym-185631"></a>

## FEnhancedInputModule::IsTickableWhenPaused

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 55 · function

```
bool FEnhancedInputModule::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–58

```
57 Возвращает true
```

<a id="sym-185632"></a>

## FEnhancedInputModule::GetLibrary

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 61 · function

```
UEnhancedInputLibrary * FEnhancedInputModule::GetLibrary()
```

AST · строки 61–65

```
63 Вызывает ensureAlwaysMsgf(Library, TEXT("Trying to access the enhanced input library after the plugin has been unloaded!"))
64 Возвращает Library
```

<a id="sym-185633"></a>

## FEnhancedInputModule::ParseValue

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 67 · function

```
FInputActionValue FEnhancedInputModule::ParseValue(const TArray<FString> & Args,FInputActionValue Default)
```

AST · строки 67–106

```
69 Объявляет — FInputActionValue Value(Default);
70 Если (Args.Num() > 1)
73   Объявляет — FString ValueStr;
74   Цикл — for (int32 i = 1; i < Args.Num(); ++i)
76     Обновляет ValueStr операцией += с Args[i]
79     Если (i < Args.Num() - 1)
81       Обновляет ValueStr операцией += с " "
85   Объявляет — FVector2D Value2D;
86   Объявляет — FVector Value3D;
88   Если (Value3D.InitFromString(ValueStr))
90     Записывает в Value значение Value3D
92   Иначе
92     Если (Value2D.InitFromString(ValueStr))
94       Записывает в Value значение Value2D
96     Иначе
96       Если (ValueStr.IsNumeric())
98         Записывает в Value значение FCString::Atof(*ValueStr)
100       Иначе
102         Записывает в Value значение ValueStr.ToBool()
105 Возвращает Value
```

<a id="sym-185634"></a>

## FEnhancedInputModule::EnableForcedAction

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 108 · function

```
void FEnhancedInputModule::EnableForcedAction(const TArray<FString> & Args,UWorld * World)
```

AST · строки 108–139

```
110 Объявляет — APlayerController* PC = World->GetFirstPlayerController();
111 Если (!PC)
113   Завершает вызов без значения
116 Если (!Args.Num())
118   Вызывает PC->ClientMessage(TEXT("Expected arguments:\\n   <action> - Name of action to force each tick\\n   <value> - Value to apply. Valid examples are: true, 0.4, \"X=1.0, Y=-2.0\", \"X=0.1, Y=0.2, Z=0.3\""))
119   Завершает вызов без значения
122 Если (!Cast<UEnhancedPlayerInput>(PC->PlayerInput))
124   Вызывает PC->ClientMessage(TEXT("Player controller is not using the Enhanced Input system."))
125   Завершает вызов без значения
128 Объявляет — UInputAction* Action = FindFirstObject<UInputAction>(*Args[0], EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("EnableForcedAction"));
129 Если (!Action)
131   Вызывает PC->ClientMessage(TEXT("Failed to find action '%s'."), *Args[0])
132   Завершает вызов без значения
135 Если (UEnhancedInputLocalPlayerSubsystem* Subsystem = ULocalPlayer::GetSubsystem<UEnhancedInputLocalPlayerSubsystem>(PC->GetLocalPlayer()))
137   Вызывает Subsystem->ApplyForcedInput(Action, ParseValue(Args, FInputActionValue(true)))
```

<a id="sym-185635"></a>

## FEnhancedInputModule::DisableForcedAction

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 141 · function

```
void FEnhancedInputModule::DisableForcedAction(const TArray<FString> & Args,UWorld * World)
```

AST · строки 141–166

```
143 Объявляет — APlayerController* PC = World->GetFirstPlayerController();
144 Если (!PC)
146   Завершает вызов без значения
149 Если (!Args.Num())
151   Вызывает PC->ClientMessage(TEXT("Expected arguments:\\n   <action> - Name of action to stop forcing"))
152   Завершает вызов без значения
155 Объявляет — UInputAction* Action = FindFirstObject<UInputAction>(*Args[0], EFindFirstObjectOptions::None, ELogVerbosity::Warning, TEXT("DisableForcedAction"));
156 Если (!Action)
158   Вызывает PC->ClientMessage(TEXT("Failed to find action '%s'."), *Args[0])
159   Завершает вызов без значения
162 Если (UEnhancedInputLocalPlayerSubsystem* Subsystem = ULocalPlayer::GetSubsystem<UEnhancedInputLocalPlayerSubsystem>(PC->GetLocalPlayer()))
164   Вызывает Subsystem->RemoveForcedInput(Action)
```

<a id="sym-185636"></a>

## FEnhancedInputModule::EnableForcedKey

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 168 · function

```
void FEnhancedInputModule::EnableForcedKey(const TArray<FString> & Args,UWorld * World)
```

AST · строки 168–193

```
170 Объявляет — APlayerController* PC = World->GetFirstPlayerController();
171 Если (!PC)
173   Завершает вызов без значения
176 Если (!Args.Num())
178   Вызывает PC->ClientMessage(TEXT("Expected arguments:\\n   <key> - Name of key to force each tick\\n   <value> - Value to apply. Valid examples are: true, 0.4"))
179   Завершает вызов без значения
182 Объявляет — FKey FoundKey(FName(*Args[0], FNAME_Find));
183 Если (!FoundKey.IsValid())
185   Вызывает PC->ClientMessage(FString::Printf(TEXT("Failed to locate a key named '%s'"), *Args[0]))
186   Завершает вызов без значения
189 Если (UEnhancedInputLocalPlayerSubsystem* Subsystem = ULocalPlayer::GetSubsystem<UEnhancedInputLocalPlayerSubsystem>(PC->GetLocalPlayer()))
191   Вызывает Subsystem->ApplyForcedInput(FoundKey, ParseValue(Args, FInputActionValue(1.f)))
```

<a id="sym-185637"></a>

## FEnhancedInputModule::DisableForcedKey

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 195 · function

```
void FEnhancedInputModule::DisableForcedKey(const TArray<FString> & Args,UWorld * World)
```

AST · строки 195–221

```
197 Объявляет — APlayerController* PC = World->GetFirstPlayerController();
198 Если (!PC)
200   Завершает вызов без значения
203 Если (!Args.Num())
205   Вызывает PC->ClientMessage(TEXT("Expected arguments:\\n   <key> - Name of key to stop forcing"))
206   Завершает вызов без значения
209 Объявляет — FKey FoundKey(FName(*Args[0], FNAME_Find));
210 Если (!FoundKey.IsValid())
212   Вызывает PC->ClientMessage(FString::Printf(TEXT("Failed to locate a key named '%s'"), *Args[0]))
213   Завершает вызов без значения
217 Если (UEnhancedInputLocalPlayerSubsystem* Subsystem = ULocalPlayer::GetSubsystem<UEnhancedInputLocalPlayerSubsystem>(PC->GetLocalPlayer()))
219   Вызывает Subsystem->RemoveForcedInput(FoundKey)
```

<a id="sym-185638"></a>

## FEnhancedInputModule::OnShowDebugInfo

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 223 · prototype

```
void FEnhancedInputModule::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0186.md#sym-185643)

<a id="sym-185639"></a>

## IMPLEMENT_MODULE

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 234 · function

```
IMPLEMENT_MODULE(FEnhancedInputModule,EnhancedInput)
```

Границы Ctags с фрагментами · строки 234–281

```
238 Записывает в Library значение NewObject<UEnhancedInputLibrary>(GetTransientPackage(), UEnhancedInputLibrary::StaticClass(), NAME_None)
239 Вызывает Library->AddToRoot()
241 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FName NAME_EnhancedInput(TEXT("EnhancedInput"));
243 Вызывает EKeys::AddMenuCategoryDisplayInfo(NAME_EnhancedInput, LOCTEXT("EnhancedInputSubCateogry", "Enhanced Input"), TEXT("GraphEditor.KeyEvent_16x"))
244 Вызывает EKeys::AddKey(FKeyDetails(FEnhancedInputKeys::ComboKey, LOCTEXT("ComboKey", "Combo Key (Deprecated)"), FKeyDetails::NotActionBindableKey, NAME_EnhancedInput))
245 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!IsRunningDedicatedServer())
249 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
250   Вызывает AHUD::OnShowDebugInfo.AddStatic(&FEnhancedInputModule::OnShowDebugInfo)
253 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("Input.+action"), TEXT("Provide the named action with a constant input value each frame"), FConsoleCommandWithWorldAndArgsDelegate::CreateRaw(this, &FEnhancedInputModule::EnableForcedAction), ECVF_Cheat ))
260 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("Input.-action"), TEXT("Stop forcing the named action value each frame"), FConsoleCommandWithWorldAndArgsDelegate::CreateRaw(this, &FEnhancedInputModule::DisableForcedAction), ECVF_Cheat ))
267 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("Input.+key"), TEXT("Provide the named key with a constant input value each frame"), FConsoleCommandWithWorldAndArgsDelegate::CreateRaw(this, &FEnhancedInputModule::EnableForcedKey), ECVF_Cheat ))
274 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("Input.-key"), TEXT("Stop forcing the named key each frame"), FConsoleCommandWithWorldAndArgsDelegate::CreateRaw(this, &FEnhancedInputModule::DisableForcedKey), ECVF_Cheat ))
```

<a id="sym-185640"></a>

## FEnhancedInputModule::ShutdownModule

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 283 · function

```
void FEnhancedInputModule::ShutdownModule()
```

AST · строки 283–296

```
286 Перебор — for (IConsoleCommand* Command : ConsoleCommands)
288   Вызывает IConsoleManager::Get().UnregisterConsoleObject(Command)
291 Если (!GExitPurge)
293   Вызывает Library->RemoveFromRoot()
295 Записывает в Library значение nullptr
```

<a id="sym-185641"></a>

## FEnhancedInputModule::Tick

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 298 · function

```
void FEnhancedInputModule::Tick(float DeltaTime)
```

AST · строки 298–329

```
300 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FEnhancedInputModule::Tick)
303 Если (LastFrameNumberWeTicked == GFrameCounter)
305   Завершает вызов без значения
307 Записывает в LastFrameNumberWeTicked значение GFrameCounter
315 Если (GetDefault<UEnhancedInputDeveloperSettings>()->bEnableWorldSubsystem)
317   Цикл — for (TObjectIterator<UEnhancedInputWorldSubsystem> It; It; ++It)
319     Вызывает (*It)->TickPlayerInput(DeltaTime)
323 Вызывает UEnhancedInputLibrary::ForEachSubsystem([DeltaTime](IEnhancedInputSubsystemInterface* Subsystem) { Subsystem->RebuildControlMappings(); Subsystem->TickForcedInput(DeltaTime); Subsystem->HandleControlMappingRebuildDelegate(); })
```

<a id="sym-185642"></a>

## FEnhancedInputModule::Tick::__anone80b3f070102

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 324 · function

```
FEnhancedInputModule::Tick::__anone80b3f070102(IEnhancedInputSubsystemInterface* Subsystem)
```

Лямбда AST · строки 324–328

```
323 Захват лямбды — [DeltaTime]
325 Вызывает Subsystem->RebuildControlMappings()
326 Вызывает Subsystem->TickForcedInput(DeltaTime)
327 Вызывает Subsystem->HandleControlMappingRebuildDelegate()
```

<a id="sym-185643"></a>

## FEnhancedInputModule::OnShowDebugInfo

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputModule.cpp, строка 332 · function

```
void FEnhancedInputModule::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

AST · строки 332–422

```
334 Объявляет — static const FName NAME_EnhancedInput("EnhancedInput");
335 Объявляет — static const FName NAME_WorldSubsystemInput("WorldSubsystemInput");
336 Объявляет — static const FName NAME_InputSettings("InputSettings");
338 Если (Canvas)
340   Если (HUD->ShouldDisplayDebug(NAME_EnhancedInput))
342     Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
343     Вызывает DisplayDebugManager.SetFont(GEngine->GetSmallFont())
344     Вызывает DisplayDebugManager.SetDrawColor(FColor::Yellow)
345     Вызывает DisplayDebugManager.DrawString(TEXT("ENHANCED INPUT"))
347     Объявляет — bool bFoundValidDebugTarget = false;
350     Если (APawn* TargetPawn = Cast<APawn>(HUD->GetCurrentDebugTargetActor()))
352       Если (APlayerController* PlayerController = Cast<APlayerController>(TargetPawn->GetController()))
354         Если (const ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(PlayerController->Player))
356           Если (UEnhancedInputLocalPlayerSubsystem* EnhancedInputSubsystem = ULocalPlayer::GetSubsystem<UEnhancedInputLocalPlayerSubsystem>(LocalPlayer))
358             Вызывает EnhancedInputSubsystem->ShowDebugInfo(Canvas)
359             Записывает в bFoundValidDebugTarget значение true
365     Если (!bFoundValidDebugTarget)
367       Вызывает DisplayDebugManager.SetDrawColor(FColor::Red)
368       Вызывает DisplayDebugManager.DrawString(TEXT("Debug Target is not valid for Enhanced Input Debug Display"))
372   Если (HUD->ShouldDisplayDebug(NAME_WorldSubsystemInput))
374     Цикл — for (TObjectIterator<UEnhancedInputWorldSubsystem> It; It; ++It)
376       Вызывает It->ShowDebugInfo(Canvas)
380   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
382     Если (HUD->ShouldDisplayDebug(NAME_InputSettings))
384       Объявляет — const APawn* TargetPawn = Cast<APawn>(HUD->GetCurrentDebugTargetActor());
385       Объявляет — const APlayerController* TargetPlayerController = TargetPawn ? TargetPawn->GetController<APlayerController>() : Cast<APlayerController>(HUD->GetCurrentDebugTargetActor());
386       Объявляет — const ULocalPlayer* TargetLocalPlayer = TargetPlayerController ? TargetPlayerController->GetLocalPlayer() : nullptr;
387       Объявляет — const UEnhancedInputLocalPlayerSubsystem* TargetEnhancedInputSubsystem = TargetPlayerController ? TargetLocalPlayer->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>() : nullptr;
390       Если (!TargetEnhancedInputSubsystem)
392         Объявляет — TObjectIterator<UEnhancedInputLocalPlayerSubsystem> FirstFoundInputSubsystem;
393         Если (FirstFoundInputSubsystem)
395           Записывает в TargetEnhancedInputSubsystem значение *FirstFoundInputSubsystem
399       Если (TargetEnhancedInputSubsystem)
401         Если (UEnhancedInputUserSettings* Settings = TargetEnhancedInputSubsystem->GetUserSettings())
403           Вызывает Settings->ShowDebugInfo(Canvas)
405         Иначе
407           Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
408           Вызывает DisplayDebugManager.SetFont(GEngine->GetLargeFont())
409           Вызывает DisplayDebugManager.SetDrawColor(FColor::Red)
410           Вызывает DisplayDebugManager.DrawString(TEXT("No Input User Settings found! Did you enable it in project settings?"))
417 Иначе
420   Вызывает IEnhancedInputSubsystemInterface::PurgeDebugVisualizations()
```

<a id="sym-185644"></a>

## UEnhancedInputPlatformData::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputPlatformSettings.cpp, строка 18 · function

```
EDataValidationResult UEnhancedInputPlatformData::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 18–46

```
20 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
22 Перебор — for (const TPair<TObjectPtr<const UInputMappingContext>, TObjectPtr<const UInputMappingContext>>& Pair : MappingContextRedirects)
24   Если (!Pair.Key)
26     Записывает в Result значение CombineDataValidationResults(Result, EDataValidationResult::Invalid)
28     Объявляет — FFormatNamedArguments Args;
29     Вызывает Args.Add(TEXT("AssetPath"), FText::FromString(GetPathName()))
30     Объявляет — const FText NullKeyError = FText::Format(LOCTEXT("NullKeyError", "'{AssetPath}' does not have a valid key in the MappingContextRedirects!"), Args);
31     Вызывает Context.AddError(NullKeyError)
34   Если (!Pair.Value)
36     Записывает в Result значение CombineDataValidationResults(Result, EDataValidationResult::Invalid)
38     Объявляет — FFormatNamedArguments Args;
39     Вызывает Args.Add(TEXT("AssetPath"), FText::FromString(GetPathName()))
40     Объявляет — const FText NullValueError = FText::Format(LOCTEXT("NullValueError", "'{AssetPath}' does not have a valid value in the MappingContextRedirects!"), Args);
41     Вызывает Context.AddError(NullValueError)
45 Возвращает Result
```

<a id="sym-185645"></a>

## UEnhancedInputPlatformData::GetContextRedirect

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputPlatformSettings.cpp, строка 49 · function

```
const UInputMappingContext * UEnhancedInputPlatformData::GetContextRedirect(UInputMappingContext * InContext) const
```

AST · строки 49–56

```
51 Если (const TObjectPtr<const UInputMappingContext>* RedirectToIMC = MappingContextRedirects.Find(InContext))
53   Возвращает RedirectToIMC->Get()
55 Возвращает InContext
```

<a id="sym-185646"></a>

## UEnhancedInputPlatformSettings::GetAllMappingContextRedirects

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputPlatformSettings.cpp, строка 61 · function

```
void UEnhancedInputPlatformSettings::GetAllMappingContextRedirects(OUT TMap<TObjectPtr<const UInputMappingContext>,TObjectPtr<const UInputMappingContext>> & OutRedirects)
```

AST · строки 61–67

```
63 Вызывает ForEachInputData([&OutRedirects](const UEnhancedInputPlatformData& Data) { OutRedirects.Append(Data.GetMappingContextRedirects()); })
```

<a id="sym-185647"></a>

## UEnhancedInputPlatformSettings::GetAllMappingContextRedirects::__anon54af64d70102

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputPlatformSettings.cpp, строка 64 · function

```
UEnhancedInputPlatformSettings::GetAllMappingContextRedirects::__anon54af64d70102(const UEnhancedInputPlatformData& Data)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [&OutRedirects]
65 Вызывает OutRedirects.Append(Data.GetMappingContextRedirects())
```

<a id="sym-185648"></a>

## UEnhancedInputPlatformSettings::ForEachInputData

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputPlatformSettings.cpp, строка 69 · function

```
void UEnhancedInputPlatformSettings::ForEachInputData(TFunctionRef<void (const UEnhancedInputPlatformData &)> Predicate)
```

AST · строки 69–81

```
71 Перебор — for (TSoftClassPtr<UEnhancedInputPlatformData> InputDataPtr : InputData)
73   Если (TSubclassOf<UEnhancedInputPlatformData> InputDataClass = InputDataPtr.LoadSynchronous())
75     Если (const UEnhancedInputPlatformData* Data = InputDataClass.GetDefaultObject())
77       Вызывает Predicate(*Data)
```

<a id="sym-185649"></a>

## UEnhancedInputPlatformSettings::LoadInputDataClasses

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputPlatformSettings.cpp, строка 84 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UEnhancedInputPlatformSettings::LoadInputDataClasses()
```

AST · строки 84–96

```
86 Если (InputData.Num() != InputDataClasses.Num())
88   Перебор — for (TSoftClassPtr<UEnhancedInputPlatformData> InputDataPtr : InputData)
90     Если (TSubclassOf<UEnhancedInputPlatformData> InputDataClass = InputDataPtr.LoadSynchronous())
92       Вызывает InputDataClasses.Add(InputDataClass)
```

<a id="sym-185650"></a>

## DeepCopyPtrArray

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 54 · function

```
void DeepCopyPtrArray(const TArray<T * > & From,TArray<T * > & To)
```

AST · строки 54–64

```
56 Вызывает To.Empty(From.Num())
57 Перебор — for (T* ToDuplicate : From)
59   Если (ToDuplicate)
61     Вызывает To.Add(DuplicateObject<T>(ToDuplicate, nullptr))
```

<a id="sym-185651"></a>

## DeepCopyPtrArray

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 67 · function

```
void DeepCopyPtrArray(const TArray<T * > & From,TArray<TObjectPtr<T>> & To)
```

AST · строки 67–77

```
69 Вызывает To.Empty(From.Num())
70 Перебор — for (T* ToDuplicate : From)
72   Если (ToDuplicate)
74     Вызывает To.Add(DuplicateObject<T>(ToDuplicate, nullptr))
```

<a id="sym-185652"></a>

## IEnhancedInputSubsystemInterface::InitalizeUserSettings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 79 · function

```
void IEnhancedInputSubsystemInterface::InitalizeUserSettings()
```

AST · строки 79–82

```
80 Пустое тело функции.
```

<a id="sym-185653"></a>

## IEnhancedInputSubsystemInterface::GetUserSettings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 84 · function

```
UEnhancedInputUserSettings * IEnhancedInputSubsystemInterface::GetUserSettings() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 84–88

```
87 Возвращает nullptr
```

<a id="sym-185654"></a>

## IEnhancedInputSubsystemInterface::TrackingKeysForAllActionMappings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 90 · function

```
bool IEnhancedInputSubsystemInterface::TrackingKeysForAllActionMappings()
```

AST · строки 90–93

```
92 Возвращает bTrackKeysForAllActionMappings
```

<a id="sym-185655"></a>

## IEnhancedInputSubsystemInterface::BindUserSettingDelegates

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 95 · function

```
void IEnhancedInputSubsystemInterface::BindUserSettingDelegates()
```

AST · строки 95–114

```
97 Объявляет — UEnhancedInputUserSettings* Settings = GetUserSettings();
98 Если (!Settings)
100   Вызывает UE_LOGF(LogEnhancedInput, Error, "Unable to get the user settings object!")
101   Завершает вызов без значения
106 Если (!GetDefault<UEnhancedInputDeveloperSettings>()->bEnableUserSettings)
108   Вызывает UE_LOGF(LogEnhancedInput, Error, "Attempting to bind to user settings delegates but they are disabled in UEnhancedInputDeveloperSettings!")
109   Завершает вызов без значения
112 Вызывает Settings->OnSettingsChanged.AddUniqueDynamic(this, &IEnhancedInputSubsystemInterface::OnUserSettingsChanged)
113 Вызывает Settings->OnKeyProfileChanged.AddUniqueDynamic(this, &IEnhancedInputSubsystemInterface::OnUserKeyProfileChanged)
```

<a id="sym-185656"></a>

## IEnhancedInputSubsystemInterface::OnUserSettingsChanged

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 116 · function

```
void IEnhancedInputSubsystemInterface::OnUserSettingsChanged(UEnhancedInputUserSettings * Settings)
```

Передаёт управление RequestRebuildControlMappings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–120

```
119 Вызывает RequestRebuildControlMappings()
```

<a id="sym-185657"></a>

## IEnhancedInputSubsystemInterface::OnUserKeyProfileChanged

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 122 · function

```
void IEnhancedInputSubsystemInterface::OnUserKeyProfileChanged(const UEnhancedPlayerMappableKeyProfile * InNewProfile)
```

Передаёт управление RequestRebuildControlMappings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–126

```
125 Вызывает RequestRebuildControlMappings()
```

<a id="sym-185658"></a>

## IEnhancedInputSubsystemInterface::InjectInputForAction

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 128 · function

```
void IEnhancedInputSubsystemInterface::InjectInputForAction(const UInputAction * Action,FInputActionValue RawValue,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

AST · строки 128–134

```
130 Если (UEnhancedPlayerInput* PlayerInput = GetPlayerInput())
132   Вызывает PlayerInput->InjectInputForAction(Action, RawValue, Modifiers, Triggers)
```

<a id="sym-185659"></a>

## IEnhancedInputSubsystemInterface::InjectInputVectorForAction

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 136 · function

```
void IEnhancedInputSubsystemInterface::InjectInputVectorForAction(const UInputAction * Action,FVector Value,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

AST · строки 136–140

```
138 Объявляет — FInputActionValue RawValue((Action != nullptr) ? Action->ValueType : EInputActionValueType::Boolean, Value);
139 Вызывает InjectInputForAction(Action, RawValue, Modifiers, Triggers)
```

<a id="sym-185660"></a>

## IEnhancedInputSubsystemInterface::InjectInputForPlayerMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 142 · function

```
void IEnhancedInputSubsystemInterface::InjectInputForPlayerMapping(const FName MappingName,FInputActionValue RawValue,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

AST · строки 142–145

```
144 Вызывает InjectInputVectorForPlayerMapping(MappingName, RawValue.Get<FVector>(), Modifiers, Triggers)
```

<a id="sym-185661"></a>

## IEnhancedInputSubsystemInterface::StartContinuousInputInjectionForAction

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 147 · function

```
void IEnhancedInputSubsystemInterface::StartContinuousInputInjectionForAction(const UInputAction * Action,FInputActionValue RawValue,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

AST · строки 147–154

```
149 Объявляет — FInjectedInput& Injection = GetContinuouslyInjectedInputs().FindOrAdd(Action);
151 Записывает в Injection.RawValue значение RawValue
152 Вызывает DeepCopyPtrArray<UInputModifier>(Modifiers, Injection.Modifiers)
153 Вызывает DeepCopyPtrArray<UInputTrigger>(Triggers, Injection.Triggers)
```

<a id="sym-185662"></a>

## IEnhancedInputSubsystemInterface::StartContinuousInputInjectionForPlayerMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 156 · function

```
void IEnhancedInputSubsystemInterface::StartContinuousInputInjectionForPlayerMapping(const FName MappingName,FInputActionValue RawValue,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

AST · строки 156–173

```
158 Если (const UEnhancedInputUserSettings* UserSettings = GetUserSettings())
160   Если (const UInputAction* Action = UserSettings->FindInputActionForMapping(MappingName))
162     Вызывает StartContinuousInputInjectionForAction(Action, RawValue, Modifiers, Triggers)
164   Иначе
166     Вызывает UE_LOGF(LogEnhancedInput, Warning, "Could not find a Input Action for mapping name '%ls'", *MappingName.ToString())
169 Иначе
171   Вызывает UE_LOGF(LogEnhancedInput, Warning, "Could not find a valid UEnhancedInputUserSettings object, is it enabled in the project settings?")
```

<a id="sym-185663"></a>

## IEnhancedInputSubsystemInterface::UpdateValueOfContinuousInputInjectionForAction

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 175 · function

```
void IEnhancedInputSubsystemInterface::UpdateValueOfContinuousInputInjectionForAction(const UInputAction * Action,FInputActionValue RawValue)
```

AST · строки 175–181

```
177 Объявляет — FInjectedInput& Injection = GetContinuouslyInjectedInputs().FindOrAdd(Action);
178 Записывает в Injection.RawValue значение RawValue
```

<a id="sym-185664"></a>

## IEnhancedInputSubsystemInterface::UpdateValueOfContinuousInputInjectionForPlayerMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 183 · function

```
void IEnhancedInputSubsystemInterface::UpdateValueOfContinuousInputInjectionForPlayerMapping(const FName MappingName,FInputActionValue RawValue)
```

AST · строки 183–200

```
185 Если (const UEnhancedInputUserSettings* UserSettings = GetUserSettings())
187   Если (const UInputAction* Action = UserSettings->FindInputActionForMapping(MappingName))
189     Вызывает UpdateValueOfContinuousInputInjectionForAction(Action, RawValue)
191   Иначе
193     Вызывает UE_LOGF(LogEnhancedInput, Warning, "Could not find a Input Action for mapping name '%ls'", *MappingName.ToString())
196 Иначе
198   Вызывает UE_LOGF(LogEnhancedInput, Warning, "Could not find a valid UEnhancedInputUserSettings object, is it enabled in the project settings?")
```

<a id="sym-185665"></a>

## IEnhancedInputSubsystemInterface::StopContinuousInputInjectionForAction

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 202 · function

```
void IEnhancedInputSubsystemInterface::StopContinuousInputInjectionForAction(const UInputAction * Action)
```

AST · строки 202–205

```
204 Вызывает GetContinuouslyInjectedInputs().Remove(Action)
```

<a id="sym-185666"></a>

## IEnhancedInputSubsystemInterface::StopContinuousInputInjectionForPlayerMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 207 · function

```
void IEnhancedInputSubsystemInterface::StopContinuousInputInjectionForPlayerMapping(const FName MappingName)
```

AST · строки 207–224

```
209 Если (const UEnhancedInputUserSettings* UserSettings = GetUserSettings())
211   Если (const UInputAction* Action = UserSettings->FindInputActionForMapping(MappingName))
213     Вызывает StopContinuousInputInjectionForAction(Action)
215   Иначе
217     Вызывает UE_LOGF(LogEnhancedInput, Warning, "Could not find a Input Action for mapping name '%ls'", *MappingName.ToString())
220 Иначе
222   Вызывает UE_LOGF(LogEnhancedInput, Warning, "Could not find a valid UEnhancedInputUserSettings object, is it enabled in the project settings?")
```

<a id="sym-185667"></a>

## IEnhancedInputSubsystemInterface::HasContinuousInputInjectionForAction

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 226 · function

```
bool IEnhancedInputSubsystemInterface::HasContinuousInputInjectionForAction(const UInputAction * Action) const
```

AST · строки 226–229

```
228 Возвращает const_cast<IEnhancedInputSubsystemInterface*>(this)->GetContinuouslyInjectedInputs().Contains(Action)
```

<a id="sym-185668"></a>

## IEnhancedInputSubsystemInterface::InjectInputVectorForPlayerMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 231 · function

```
void IEnhancedInputSubsystemInterface::InjectInputVectorForPlayerMapping(const FName MappingName,FVector Value,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

AST · строки 231–249

```
233 Если (const UEnhancedInputUserSettings* UserSettings = GetUserSettings())
235   Если (const UInputAction* Action = UserSettings->FindInputActionForMapping(MappingName))
237     Объявляет — FInputActionValue RawValue(Action->ValueType, Value);
238     Вызывает InjectInputForAction(Action, RawValue, Modifiers, Triggers)
240   Иначе
242     Вызывает UE_LOGF(LogEnhancedInput, Warning, "Could not find a Input Action for mapping name '%ls'", *MappingName.ToString())
245 Иначе
247   Вызывает UE_LOGF(LogEnhancedInput, Warning, "Could not find a valid UEnhancedInputUserSettings object, is it enabled in the project settings?")
```

<a id="sym-185669"></a>

## IEnhancedInputSubsystemInterface::ClearAllMappings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 251 · function

```
void IEnhancedInputSubsystemInterface::ClearAllMappings()
```

AST · строки 251–258

```
253 Если (UEnhancedPlayerInput* PlayerInput = GetPlayerInput())
255   Вызывает PlayerInput->AppliedInputContextData.Empty()
256   Вызывает RequestRebuildControlMappings()
```

<a id="sym-185670"></a>

## IEnhancedInputSubsystemInterface::AddMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 260 · function

```
void IEnhancedInputSubsystemInterface::AddMappingContext(const UInputMappingContext * MappingContext,int32 Priority,const FModifyContextOptions & Options)
```

AST · строки 260–304

```
263 Если (MappingContext)
265   Если (UEnhancedPlayerInput* PlayerInput = GetPlayerInput())
267     Объявляет — const EMappingContextRegistrationTrackingMode TrackingMode = MappingContext->GetRegistrationTrackingMode();
268     Если (TrackingMode == EMappingContextRegistrationTrackingMode::Untracked)
270       Вызывает PlayerInput->AppliedInputContextData.Add(MappingContext, { Priority })
271       Вызывает RequestRebuildControlMappings(Options)
273     Иначе
273       Если (TrackingMode == EMappingContextRegistrationTrackingMode::CountRegistrations)
275         Если (FAppliedInputContextData* IMCDataPtr = PlayerInput->AppliedInputContextData.Find(MappingContext))
277           Операция — IMCDataPtr->RegistrationCount++
279         Иначе
281           Объявляет — constexpr int32 InitialRegistrationCount = 1;
282           Вызывает PlayerInput->AppliedInputContextData.Add(MappingContext, { Priority, InitialRegistrationCount })
283           Вызывает RequestRebuildControlMappings(Options)
286       Иначе
288         Вызывает checkNoEntry()
292   Если (Options.bNotifyUserSettings)
294     Если (UEnhancedInputUserSettings* Settings = GetUserSettings())
296       Вызывает Settings->RegisterInputMappingContext(MappingContext)
300 Иначе
302   Вызывает UE_LOGF(LogEnhancedInput, Warning, "Called AddMappingContext with a null Mapping Context! No changes have been applied.")
```

<a id="sym-185671"></a>

## IEnhancedInputSubsystemInterface::RemoveMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 306 · function

```
void IEnhancedInputSubsystemInterface::RemoveMappingContext(const UInputMappingContext * MappingContext,const FModifyContextOptions & Options)
```

AST · строки 306–348

```
308 Если (MappingContext)
310   Объявляет — bool bDidRemoveMappingContext = false;
311   Если (UEnhancedPlayerInput* PlayerInput = GetPlayerInput())
313     Объявляет — const EMappingContextRegistrationTrackingMode TrackingMode = MappingContext->GetRegistrationTrackingMode();
314     Если (TrackingMode == EMappingContextRegistrationTrackingMode::Untracked)
316       Вызывает PlayerInput->AppliedInputContextData.Remove(MappingContext)
317       Вызывает RequestRebuildControlMappings(Options)
318       Записывает в bDidRemoveMappingContext значение true
320     Иначе
320       Если (TrackingMode == EMappingContextRegistrationTrackingMode::CountRegistrations)
322         Если (FAppliedInputContextData* IMCDataPtr = PlayerInput->AppliedInputContextData.Find(MappingContext))
324           Объявляет — const int32 RegistrationCount = --(IMCDataPtr->RegistrationCount);
325           Вызывает ensureMsgf(RegistrationCount >= 0, TEXT("Input Mapping Context [%s] has a negative registration count without being removed"), *MappingContext->GetName())
326           Если (RegistrationCount <= 0)
328             Вызывает PlayerInput->AppliedInputContextData.Remove(MappingContext)
329             Вызывает RequestRebuildControlMappings(Options)
330             Записывает в bDidRemoveMappingContext значение true
334       Иначе
336         Вызывает checkNoEntry()
340   Если (bDidRemoveMappingContext && Options.bNotifyUserSettings)
342     Если (UEnhancedInputUserSettings* Settings = GetUserSettings())
344       Вызывает Settings->UnregisterInputMappingContext(MappingContext)
```

<a id="sym-185672"></a>

## IEnhancedInputSubsystemInterface::GetInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 350 · function

```
FGameplayTagContainer IEnhancedInputSubsystemInterface::GetInputMode() const
```

AST · строки 350–364

```
352 Вызывает UE_CLOGF(!GetDefault<UEnhancedInputDeveloperSettings>()->bEnableInputModeFiltering, LogEnhancedInput, Warning, "[%s] bEnableInputModeFiltering is false in the Enhanced Input developer settings. Nothing will happen.", __func__)
356 Если (const UEnhancedPlayerInput* Input = GetPlayerInput())
358   Возвращает Input->GetCurrentInputMode()
361 Вызывает UE_LOGF(LogEnhancedInput, Error, "[%hs] Null player input, cannot get the current input mode.", __func__)
363 Возвращает FGameplayTagContainer {}
```

<a id="sym-185673"></a>

## IEnhancedInputSubsystemInterface::SetInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 366 · function

```
void IEnhancedInputSubsystemInterface::SetInputMode(const FGameplayTagContainer & NewMode,const FModifyContextOptions & Options)
```

AST · строки 366–382

```
368 Вызывает UE_CLOGF(!GetDefault<UEnhancedInputDeveloperSettings>()->bEnableInputModeFiltering, LogEnhancedInput, Warning, "[%s] bEnableInputModeFiltering is false in the Enhanced Input developer settings. Nothing will happen.", __func__)
372 Объявляет — UEnhancedPlayerInput* Input = GetPlayerInput();
373 Если (!Input)
375   Вызывает UE_LOGF(LogEnhancedInput, Error, "[%hs] Null player input, unable to set the input mode to '%ls'", __func__, *NewMode.ToString())
376   Завершает вызов без значения
379 Вызывает Input->SetCurrentInputMode(NewMode)
381 Вызывает RequestRebuildControlMappings(Options)
```

<a id="sym-185674"></a>

## IEnhancedInputSubsystemInterface::AppendTagsToInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 384 · function

```
void IEnhancedInputSubsystemInterface::AppendTagsToInputMode(const FGameplayTagContainer & TagsToAdd,const FModifyContextOptions & Options)
```

AST · строки 384–400

```
386 Вызывает UE_CLOGF(!GetDefault<UEnhancedInputDeveloperSettings>()->bEnableInputModeFiltering, LogEnhancedInput, Warning, "[%s] bEnableInputModeFiltering is false in the Enhanced Input developer settings. Nothing will happen.", __func__)
390 Объявляет — UEnhancedPlayerInput* Input = GetPlayerInput();
391 Если (!Input)
393   Вызывает UE_LOGF(LogEnhancedInput, Error, "[%hs] Null player input, unable to append tags '%ls' to the input mode", __func__, *TagsToAdd.ToString())
394   Завершает вызов без значения
397 Вызывает Input->GetCurrentInputMode().AppendTags(TagsToAdd)
399 Вызывает RequestRebuildControlMappings(Options)
```

<a id="sym-185675"></a>

## IEnhancedInputSubsystemInterface::AddTagToInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 402 · function

```
void IEnhancedInputSubsystemInterface::AddTagToInputMode(const FGameplayTag & TagToAdd,const FModifyContextOptions & Options)
```

Передаёт управление AppendTagsToInputMode с аргументами FGameplayTagContainer { TagToAdd }, Options. Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает AppendTagsToInputMode(FGameplayTagContainer { TagToAdd }, Options)
```

<a id="sym-185676"></a>

## IEnhancedInputSubsystemInterface::RemoveTagsFromInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 407 · function

```
void IEnhancedInputSubsystemInterface::RemoveTagsFromInputMode(const FGameplayTagContainer & TagsToRemove,const FModifyContextOptions & Options)
```

AST · строки 407–423

```
409 Вызывает UE_CLOGF(!GetDefault<UEnhancedInputDeveloperSettings>()->bEnableInputModeFiltering, LogEnhancedInput, Warning, "[%s] bEnableInputModeFiltering is false in the Enhanced Input developer settings. Nothing will happen.", __func__)
413 Объявляет — UEnhancedPlayerInput* Input = GetPlayerInput();
414 Если (!Input)
416   Вызывает UE_LOGF(LogEnhancedInput, Error, "[%hs] Null player input, unable to remove tags '%ls' from the input mode", __func__, *TagsToRemove.ToString())
417   Завершает вызов без значения
420 Вызывает Input->GetCurrentInputMode().RemoveTags(TagsToRemove)
422 Вызывает RequestRebuildControlMappings(Options)
```

<a id="sym-185677"></a>

## IEnhancedInputSubsystemInterface::RemoveTagFromInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 425 · function

```
void IEnhancedInputSubsystemInterface::RemoveTagFromInputMode(const FGameplayTag & TagToRemove,const FModifyContextOptions & Options)
```

Передаёт управление RemoveTagsFromInputMode с аргументами FGameplayTagContainer { TagToRemove }, Options. Сам вызов записан как отдельная инструкция.

AST · строки 425–428

```
427 Вызывает RemoveTagsFromInputMode(FGameplayTagContainer { TagToRemove }, Options)
```

<a id="sym-185678"></a>

## IEnhancedInputSubsystemInterface::RequestRebuildControlMappings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 430 · function

```
void IEnhancedInputSubsystemInterface::RequestRebuildControlMappings(const FModifyContextOptions & Options,EInputMappingRebuildType MappingRebuildType)
```

AST · строки 430–440

```
432 Записывает в bMappingRebuildPending значение true
433 Обновляет bIgnoreAllPressedKeysUntilReleaseOnRebuild операцией &= с Options.bIgnoreAllPressedKeysUntilRelease
434 Записывает в MappingRebuildPending значение MappingRebuildType
436 Если (Options.bForceImmediately)
438   Вызывает RebuildControlMappings()
```

<a id="sym-185679"></a>

## IEnhancedInputSubsystemInterface::QueryMapKeyInActiveContextSet

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 442 · function

```
EMappingQueryResult IEnhancedInputSubsystemInterface::QueryMapKeyInActiveContextSet(const UInputMappingContext * InputContext,const UInputAction * Action,FKey Key,TArray<FMappingQueryIssue> & OutIssues,EMappingQueryIssue BlockingIssues)
```

AST · строки 442–462

```
444 Объявляет — UEnhancedPlayerInput* PlayerInput = GetPlayerInput();
445 Если (!PlayerInput)
447   Возвращает EMappingQueryResult::Error_EnhancedInputNotEnabled
451 Объявляет — TMap<TObjectPtr<const UInputMappingContext>, FAppliedInputContextData> OrderedInputContexts = PlayerInput->AppliedInputContextData;
452 Вызывает OrderedInputContexts.ValueSort([](const FAppliedInputContextData& A, const FAppliedInputContextData& B) { return A.Priority > B.Priority; })
454 Объявляет — TArray<UInputMappingContext*> Applied;
455 Вызывает Applied.Reserve(OrderedInputContexts.Num())
456 Перебор — for (const TPair<TObjectPtr<const UInputMappingContext>, FAppliedInputContextData>& ContextPair : OrderedInputContexts)
458   Вызывает Applied.Add(const_cast<UInputMappingContext*>(ToRawPtr(ContextPair.Key)))
461 Возвращает QueryMapKeyInContextSet(Applied, InputContext, Action, Key, OutIssues, BlockingIssues)
```

<a id="sym-185680"></a>

## IEnhancedInputSubsystemInterface::QueryMapKeyInActiveContextSet::__anon9818a1410102

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 452 · function

```
IEnhancedInputSubsystemInterface::QueryMapKeyInActiveContextSet::__anon9818a1410102(const FAppliedInputContextData& A, const FAppliedInputContextData& B)
```

Лямбда AST · строки 452–452

```
452 Захват лямбды — []
452 Возвращает A.Priority > B.Priority
```

<a id="sym-185681"></a>

## IEnhancedInputSubsystemInterface::QueryMapKeyInContextSet

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 464 · function

```
EMappingQueryResult IEnhancedInputSubsystemInterface::QueryMapKeyInContextSet(const TArray<UInputMappingContext * > & PrioritizedActiveContexts,const UInputMappingContext * InputContext,const UInputAction * Action,FKey Key,TArray<FMappingQueryIssue> & OutIssues,EMappingQueryIssue BlockingIssues)
```

AST · строки 464–565

```
466 Если (!Action)
468   Возвращает EMappingQueryResult::Error_InvalidAction
471 Вызывает OutIssues.Reset()
474 Объявляет — EInputActionValueType KeyValueType = FInputActionValue(Key).GetValueType();
475 Если (Action->ValueType != KeyValueType)
478   Если (Action->ValueType != EInputActionValueType::Axis1D || KeyValueType != EInputActionValueType::Boolean)
480     Вызывает OutIssues.Add(KeyValueType < Action->ValueType ? EMappingQueryIssue::ForcesTypePromotion : EMappingQueryIssue::ForcesTypeDemotion)
484 Операция — enum class EStage : uint8 { Pre, Main, Post, }
490 Объявляет — EStage Stage = EStage::Pre;
492 Объявляет — EMappingQueryResult Result = EMappingQueryResult::MappingAvailable;
494 Объявляет — UEnhancedInputUserSettings* CurrentUserSettings = GetUserSettings();
495 Объявляет — UEnhancedPlayerMappableKeyProfile* PlayerKeyProfile = CurrentUserSettings ? CurrentUserSettings->GetActiveKeyProfile() : nullptr;
496 Объявляет — const FString& CurrentProfileId = PlayerKeyProfile ? PlayerKeyProfile->GetProfileIdString() : TEXT("");
499 Перебор — for (const UInputMappingContext* BlockingContext : PrioritizedActiveContexts)
501   Если (!BlockingContext)
503     Переходит к следующей итерации — continue;
507   Если (Stage == EStage::Main)
509     Записывает в Stage значение EStage::Post
511   Иначе
511     Если (BlockingContext == InputContext)
513       Записывает в Stage значение EStage::Main
516   Перебор — for (const FEnhancedActionKeyMapping& Mapping : BlockingContext->GetMappingsForProfile(CurrentProfileId))
518     Если (Mapping.Key == Key && Mapping.Action)
520       Объявляет — FMappingQueryIssue Issue;
523       Если (Stage == EStage::Pre && Mapping.Action->bConsumeInput)
525         Записывает в Issue.Issue значение EMappingQueryIssue::HiddenByExistingMapping
527       Иначе
527         Если (Stage == EStage::Post && Action->bConsumeInput)
529           Записывает в Issue.Issue значение EMappingQueryIssue::HidesExistingMapping
531         Иначе
531           Если (Stage == EStage::Main)
533             Записывает в Issue.Issue значение EMappingQueryIssue::CollisionWithMappingInSameContext
537       Если (Mapping.Action->bReserveAllMappings)
539         Записывает в Issue.Issue значение EMappingQueryIssue::ReservedByAction
542       Если (Issue.Issue != EMappingQueryIssue::NoIssue)
544         Записывает в Issue.BlockingContext значение BlockingContext
545         Записывает в Issue.BlockingAction значение Mapping.Action
546         Вызывает OutIssues.Add(Issue)
548         Если ((Issue.Issue & BlockingIssues) != EMappingQueryIssue::NoIssue)
550           Записывает в Result значение EMappingQueryResult::NotMappable
558 Если (Stage < EStage::Main)
560   Возвращает EMappingQueryResult::Error_InputContextNotInActiveContexts
563 Возвращает Result
```

<a id="sym-185682"></a>

## IEnhancedInputSubsystemInterface::HasTriggerWith

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 567 · function

```
bool IEnhancedInputSubsystemInterface::HasTriggerWith(TFunctionRef<bool (const UInputTrigger *)> TestFn,const TArray<UInputTrigger * > & Triggers)
```

AST · строки 567–577

```
569 Перебор — for (const UInputTrigger* Trigger : Triggers)
571   Если (TestFn(Trigger))
573     Возвращает true
576 Возвращает false
```

<a id="sym-185683"></a>

## IEnhancedInputSubsystemInterface::InjectChordBlockers

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 579 · function

```
void IEnhancedInputSubsystemInterface::InjectChordBlockers(const TArray<int32> & ChordedMappings)
```

AST · строки 579–612

```
581 Объявляет — UEnhancedPlayerInput* PlayerInput = GetPlayerInput();
582 Если (!PlayerInput)
584   Завершает вызов без значения
588 Перебор — for (int32 MappingIndex : ChordedMappings)
590   Объявляет — FEnhancedActionKeyMapping& ChordMapping = PlayerInput->EnhancedActionMappings[MappingIndex];
591   Цикл — for (int32 i = MappingIndex + 1; i < PlayerInput->EnhancedActionMappings.Num(); ++i)
593     Объявляет — FEnhancedActionKeyMapping& Mapping = PlayerInput->EnhancedActionMappings[i];
594     Если (Mapping.Action && Mapping.Key == ChordMapping.Key)
597       Объявляет — auto AnyExplicit = [](const UInputTrigger* Trigger) { return Trigger->GetTriggerType() == ETriggerType::Explicit; };
598       Если (!HasTriggerWith(AnyExplicit, Mapping.Triggers) && !HasTriggerWith(AnyExplicit, Mapping.Action->Triggers))
601         Вызывает Mapping.Triggers.Add(NewObject<UInputTriggerDown>())
602         Записывает в Mapping.Triggers.Last()->ActuationThreshold значение SMALL_NUMBER
605       Объявляет — UInputTriggerChordBlocker* ChordBlocker = NewObject<UInputTriggerChordBlocker>(PlayerInput);
606       Записывает в ChordBlocker->ChordAction значение ChordMapping.Action
608       Вызывает Mapping.Triggers.Add(ChordBlocker)
```

<a id="sym-185684"></a>

## IEnhancedInputSubsystemInterface::InjectChordBlockers::__anon9818a1410202

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 597 · function

```
IEnhancedInputSubsystemInterface::InjectChordBlockers::__anon9818a1410202(const UInputTrigger* Trigger)
```

Лямбда AST · строки 597–597

```
597 Захват лямбды — []
597 Возвращает Trigger->GetTriggerType() == ETriggerType::Explicit
```

<a id="sym-185685"></a>

## IEnhancedInputSubsystemInterface::ApplyAxisPropertyModifiers

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 614 · function

```
void IEnhancedInputSubsystemInterface::ApplyAxisPropertyModifiers(UEnhancedPlayerInput * PlayerInput,FEnhancedActionKeyMapping & Mapping) const
```

AST · строки 614–690

```
624 Если (GGlobalAxisConfigMode_None == GGlobalAxisConfigMode)
626   Завершает вызов без значения
630 Если (GGlobalAxisConfigMode_All != GGlobalAxisConfigMode && !Mapping.Key.IsMouseButton())
633   Завершает вызов без значения
639 Объявляет — FInputAxisProperties AxisProperties;
640 Если (PlayerInput->GetAxisProperties(Mapping.Key, AxisProperties))
642   Объявляет — TArray<TObjectPtr<UInputModifier>> Modifiers;
645   Объявляет — auto HasExistingModifier = [&Mapping](UClass* OfType) { auto TypeMatcher = [&OfType](UInputModifier* Modifier) { return Modifier != nullptr && Modifier->IsA(OfType); }; return Mapping.Modifiers.ContainsByPredicate(TypeMatcher) || Mapping.Action->Modifiers.ContainsByPredicate(TypeMatcher); };
653   Если (AxisProperties.DeadZone > 0.f && !HasExistingModifier(UInputModifierDeadZone::StaticClass()))
656     Объявляет — UInputModifierDeadZone* DeadZone = NewObject<UInputModifierDeadZone>();
657     Записывает в DeadZone->LowerThreshold значение AxisProperties.DeadZone
658     Записывает в DeadZone->Type значение EDeadZoneType::Axial
659     Вызывает Modifiers.Add(DeadZone)
662   Если (AxisProperties.Exponent != 1.f && !HasExistingModifier(UInputModifierResponseCurveExponential::StaticClass()))
665     Объявляет — UInputModifierResponseCurveExponential* Exponent = NewObject<UInputModifierResponseCurveExponential>();
666     Записывает в Exponent->CurveExponent значение FVector::OneVector * AxisProperties.Exponent
667     Вызывает Modifiers.Add(Exponent)
672   Если (AxisProperties.Sensitivity != 1.f /* && !HasExistingModifier(UInputModifierScalar::StaticClass())*/)
675     Объявляет — UInputModifierScalar* Sensitivity = NewObject<UInputModifierScalar>();
676     Записывает в Sensitivity->Scalar значение FVector::OneVector * AxisProperties.Sensitivity
677     Вызывает Modifiers.Add(Sensitivity)
680   Если (AxisProperties.bInvert && !HasExistingModifier(UInputModifierNegate::StaticClass()))
683     Вызывает Modifiers.Add(NewObject<UInputModifierNegate>())
687   Вызывает Swap(Mapping.Modifiers, Modifiers)
688   Вызывает Mapping.Modifiers.Append(Modifiers)
```

<a id="sym-185686"></a>

## IEnhancedInputSubsystemInterface::ApplyAxisPropertyModifiers::__anon9818a1410302

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 646 · function

```
IEnhancedInputSubsystemInterface::ApplyAxisPropertyModifiers::__anon9818a1410302(UClass* OfType)
```

Лямбда AST · строки 646–649

```
645 Захват лямбды — [&Mapping]
647 Объявляет — auto TypeMatcher = [&OfType](UInputModifier* Modifier) { return Modifier != nullptr && Modifier->IsA(OfType); };
648 Возвращает Mapping.Modifiers.ContainsByPredicate(TypeMatcher) || Mapping.Action->Modifiers.ContainsByPredicate(TypeMatcher)
```

<a id="sym-185687"></a>

## IEnhancedInputSubsystemInterface::ApplyAxisPropertyModifiers::__anon9818a1410302::__anon9818a1410402

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 647 · function

```
IEnhancedInputSubsystemInterface::ApplyAxisPropertyModifiers::__anon9818a1410302::__anon9818a1410402(UInputModifier* Modifier)
```

Лямбда AST · строки 647–647

```
647 Захват лямбды — [&OfType]
647 Возвращает Modifier != nullptr && Modifier->IsA(OfType)
```

<a id="sym-185688"></a>

## IEnhancedInputSubsystemInterface::HasMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 692 · function

```
bool IEnhancedInputSubsystemInterface::HasMappingContext(const UInputMappingContext * MappingContext) const
```

AST · строки 692–696

```
694 Объявляет — int32 DummyPri = INDEX_NONE;
695 Возвращает HasMappingContext(MappingContext, DummyPri)
```

<a id="sym-185689"></a>

## IEnhancedInputSubsystemInterface::HasMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 698 · function

```
bool IEnhancedInputSubsystemInterface::HasMappingContext(const UInputMappingContext * MappingContext,int32 & OutFoundPriority) const
```

AST · строки 698–713

```
700 Объявляет — bool bResult = false;
701 Записывает в OutFoundPriority значение INDEX_NONE
703 Если (const UEnhancedPlayerInput* const Input = GetPlayerInput())
705   Если (const FAppliedInputContextData* const FoundInputContextData = Input->AppliedInputContextData.Find(MappingContext))
707     Записывает в OutFoundPriority значение FoundInputContextData->Priority
708     Записывает в bResult значение true
712 Возвращает bResult
```

<a id="sym-185690"></a>

## IEnhancedInputSubsystemInterface::QueryKeysMappedToAction

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 715 · function

```
TArray<FKey> IEnhancedInputSubsystemInterface::QueryKeysMappedToAction(const UInputAction * Action) const
```

AST · строки 715–734

```
717 Объявляет — TArray<FKey> MappedKeys;
719 Если (Action)
721   Если (const UEnhancedPlayerInput* const PlayerInput = GetPlayerInput())
723     Перебор — for (const FEnhancedActionKeyMapping& Mapping : PlayerInput->EnhancedActionMappings)
725       Если (Mapping.Action == Action)
727         Вызывает MappedKeys.AddUnique(Mapping.Key.GetVirtualKey())
733 Возвращает MappedKeys
```

<a id="sym-185691"></a>

## IEnhancedInputSubsystemInterface::GetAllPlayerMappableActionKeyMappings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 736 · function

```
TArray<FEnhancedActionKeyMapping> IEnhancedInputSubsystemInterface::GetAllPlayerMappableActionKeyMappings() const
```

AST · строки 736–752

```
738 Объявляет — TArray<FEnhancedActionKeyMapping> PlayerMappableMappings;
740 Если (const UEnhancedPlayerInput* const PlayerInput = GetPlayerInput())
742   Перебор — for (const FEnhancedActionKeyMapping& Mapping : PlayerInput->EnhancedActionMappings)
744     Если (Mapping.IsPlayerMappable())
746       Вызывает PlayerMappableMappings.AddUnique(Mapping)
751 Возвращает PlayerMappableMappings
```

<a id="sym-185692"></a>

## IEnhancedInputSubsystemInterface::ValidateTrackedMappingContextsAreUnregistered

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 754 · function

```
void IEnhancedInputSubsystemInterface::ValidateTrackedMappingContextsAreUnregistered() const
```

AST · строки 754–767

```
756 Если (UEnhancedPlayerInput* PlayerInput = GetPlayerInput())
758   Перебор — for (const TPair<TObjectPtr<const UInputMappingContext>, FAppliedInputContextData>& Pair : PlayerInput->GetAppliedInputContextData())
760     Если (IsValid(Pair.Key) && Pair.Key->GetRegistrationTrackingMode() != EMappingContextRegistrationTrackingMode::Untracked)
762       Вызывает UE_LOGF(LogEnhancedInput, Warning, "Input Mapping Context [%ls] has tracking mode [%ls] but is still applied and might be leaking, unregister it before deinitialization.", *Pair.Key->GetName(), *UEnum::GetValueAsString(Pair.Key->GetRegistrationTrackingMode()))
```

<a id="sym-185693"></a>

## IEnhancedInputSubsystemInterface::ReorderMappings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 776 · function

```
TArray<FEnhancedActionKeyMapping> IEnhancedInputSubsystemInterface::ReorderMappings(const TArray<FEnhancedActionKeyMapping> & UnorderedMappings,TArray<UEnhancedPlayerInput::FDependentChordTracker> & OUT DependentChordActions)
```

AST · строки 776–884

```
778 Объявляет — TSet<const UInputAction*> ChordingActions;
780 Операция — struct FTriggerEvaluationResults { bool bFoundChordTrigger = false; bool bFoundAlwaysTickTrigger = false; }
787 Объявляет — auto GatherChordingActions = [&ChordingActions, &DependentChordActions](const FEnhancedActionKeyMapping& Mapping) -> FTriggerEvaluationResults { FTriggerEvaluationResults Res = {}; auto EvaluateTriggers = [&Mapping, &ChordingActions, &DependentChordActions, &Res](const TArray<UInputTrigger*>& Triggers)-> FTriggerEvaluationResults { for (const UInputTrigger* Trigger : Triggers) { if (!Trigger) { UE_LOGF(LogEnhancedInput, Error, "Null input trigger detected in mapping to input action '%ls'", *GetNameSafe(Mapping.Action)); continue; } if (const UInputTriggerChordAction* ChordTrigger = Cast<const UInputTriggerChordAction>(Trigger)) { ChordingActions.Add(ChordTrigger->ChordAction); // Keep track of the action itself, and the action it is dependant on DependentChordActions.Emplace(UEnhancedPlayerInput::FDependentChordTracker { Mapping.Action, ChordTrigger->ChordAction }); Res.bFoundChordTrigger = true; } // Keep track of if this trigger is marked as being "always tick". // This is not a great thing to do but some custom triggers may require always being ticked, so allow it as an option Res.bFoundAlwaysTickTrigger |= Trigger->bShouldAlwaysTick; } return Res; }; const FTriggerEvaluationResults MappingResults = EvaluateTriggers(Mapping.Triggers); ensureMsgf(Mapping.Action, TEXT("A key mapping has no associated action!")); const FTriggerEvaluationResults ActionResults = EvaluateTriggers(Mapping.Action->Triggers); // returned the combined results of each individual keymapping and it's associated input action. return FTriggerEvaluationResults { .bFoundChordTrigger = (MappingResults.bFoundChordTrigger || ActionResults.bFoundChordTrigger), .bFoundAlwaysTickTrigger = (MappingResults.bFoundAlwaysTickTrigger || ActionResults.bFoundAlwaysTickTrigger) }; };
831 Объявляет — TArray<FEnhancedActionKeyMapping> ChordedMappings;
832 Объявляет — TArray<FEnhancedActionKeyMapping> OtherMappings;
833 Вызывает OtherMappings.Reserve(UnorderedMappings.Num())
834 Объявляет — int32 NumEmptyMappings = 0;
835 Перебор — for (const FEnhancedActionKeyMapping& Mapping : UnorderedMappings)
837   Если (Mapping.Action)
840     Объявляет — const FTriggerEvaluationResults TriggerEvalResults = GatherChordingActions(Mapping);
843     Объявляет — TArray<FEnhancedActionKeyMapping>& MappingArray = TriggerEvalResults.bFoundChordTrigger ? ChordedMappings : OtherMappings;
846     Объявляет — FEnhancedActionKeyMapping& NewlyAddedMapping = MappingArray.Add_GetRef(Mapping);
847     Записывает в NewlyAddedMapping.bHasAlwaysTickTrigger значение TriggerEvalResults.bFoundAlwaysTickTrigger
849   Иначе
851     Операция — ++NumEmptyMappings
852     Вызывает UE_LOGF(LogEnhancedInput, Warning, "A Key Mapping with a blank action has been added! Ignoring the key mapping to '%ls'", *Mapping.Key.ToString())
856 Объявляет — TArray<FEnhancedActionKeyMapping> OrderedMappings;
857 Вызывает OrderedMappings.Reserve(UnorderedMappings.Num())
861 Объявляет — auto ExtractChords = [&OrderedMappings, &ChordingActions](TArray<FEnhancedActionKeyMapping>& Mappings) { for (int32 i = 0; i < Mappings.Num();) { if (ChordingActions.Contains(Mappings[i].Action)) { OrderedMappings.Add(Mappings[i]); Mappings.RemoveAtSwap(i); // TODO: Do we care about reordering underlying mappings? } else { ++i; } } };
876 Вызывает ExtractChords(ChordedMappings)
877 Вызывает ExtractChords(OtherMappings)
879 Вызывает OrderedMappings.Append(MoveTemp(ChordedMappings))
880 Вызывает OrderedMappings.Append(MoveTemp(OtherMappings))
881 Вызывает checkf(OrderedMappings.Num() == UnorderedMappings.Num() - NumEmptyMappings, TEXT("Number of mappings unexpectedly changed during reorder."))
883 Возвращает OrderedMappings
```

<a id="sym-185694"></a>

## IEnhancedInputSubsystemInterface::ReorderMappings::__anon9818a1410502

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 788 · function

```
FTriggerEvaluationResults IEnhancedInputSubsystemInterface::ReorderMappings::__anon9818a1410502(const FEnhancedActionKeyMapping& Mapping)
```

Лямбда AST · строки 788–828

```
787 Захват лямбды — [&ChordingActions, &DependentChordActions]
789 Объявляет — FTriggerEvaluationResults Res = {};
790 Объявляет — auto EvaluateTriggers = [&Mapping, &ChordingActions, &DependentChordActions, &Res](const TArray<UInputTrigger*>& Triggers)-> FTriggerEvaluationResults { for (const UInputTrigger* Trigger : Triggers) { if (!Trigger) { UE_LOGF(LogEnhancedInput, Error, "Null input trigger detected in mapping to input action '%ls'", *GetNameSafe(Mapping.Action)); continue; } if (const UInputTriggerChordAction* ChordTrigger = Cast<const UInputTriggerChordAction>(Trigger)) { ChordingActions.Add(ChordTrigger->ChordAction); // Keep track of the action itself, and the action it is dependant on DependentChordActions.Emplace(UEnhancedPlayerInput::FDependentChordTracker { Mapping.Action, ChordTrigger->ChordAction }); Res.bFoundChordTrigger = true; } // Keep track of if this trigger is marked as being "always tick". // This is not a great thing to do but some custom triggers may require always being ticked, so allow it as an option Res.bFoundAlwaysTickTrigger |= Trigger->bShouldAlwaysTick; } return Res; };
817 Объявляет — const FTriggerEvaluationResults MappingResults = EvaluateTriggers(Mapping.Triggers);
819 Вызывает ensureMsgf(Mapping.Action, TEXT("A key mapping has no associated action!"))
820 Объявляет — const FTriggerEvaluationResults ActionResults = EvaluateTriggers(Mapping.Action->Triggers);
823 Возвращает FTriggerEvaluationResults { .bFoundChordTrigger = (MappingResults.bFoundChordTrigger || ActionResults.bFoundChordTrigger), .bFoundAlwaysTickTrigger = (MappingResults.bFoundAlwaysTickTrigger || ActionResults.bFoundAlwaysTickTrigger) }
```

<a id="sym-185695"></a>

## IEnhancedInputSubsystemInterface::ReorderMappings::__anon9818a1410502::__anon9818a1410602

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 791 · function

```
FTriggerEvaluationResults IEnhancedInputSubsystemInterface::ReorderMappings::__anon9818a1410502::__anon9818a1410602(const TArray<UInputTrigger*>& Triggers)
```

Лямбда AST · строки 791–815

```
790 Захват лямбды — [&Mapping, &ChordingActions, &DependentChordActions, &Res]
792 Перебор — for (const UInputTrigger* Trigger : Triggers)
794   Если (!Trigger)
796     Вызывает UE_LOGF(LogEnhancedInput, Error, "Null input trigger detected in mapping to input action '%ls'", *GetNameSafe(Mapping.Action))
797     Переходит к следующей итерации — continue;
800   Если (const UInputTriggerChordAction* ChordTrigger = Cast<const UInputTriggerChordAction>(Trigger))
802     Вызывает ChordingActions.Add(ChordTrigger->ChordAction)
805     Вызывает DependentChordActions.Emplace(UEnhancedPlayerInput::FDependentChordTracker { Mapping.Action, ChordTrigger->ChordAction })
807     Записывает в Res.bFoundChordTrigger значение true
812   Обновляет Res.bFoundAlwaysTickTrigger операцией |= с Trigger->bShouldAlwaysTick
814 Возвращает Res
```

<a id="sym-185696"></a>

## IEnhancedInputSubsystemInterface::ReorderMappings::__anon9818a1410702

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 862 · function

```
IEnhancedInputSubsystemInterface::ReorderMappings::__anon9818a1410702(TArray<FEnhancedActionKeyMapping>& Mappings)
```

Лямбда AST · строки 862–875

```
861 Захват лямбды — [&OrderedMappings, &ChordingActions]
863 Цикл — for (int32 i = 0; i < Mappings.Num();)
865   Если (ChordingActions.Contains(Mappings[i].Action))
867     Вызывает OrderedMappings.Add(Mappings[i])
868     Вызывает Mappings.RemoveAtSwap(i)
870   Иначе
872     Операция — ++i
```

<a id="sym-185697"></a>

## IEnhancedInputSubsystemInterface::RebuildControlMappings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 886 · function

```
void IEnhancedInputSubsystemInterface::RebuildControlMappings()
```

AST · строки 886–1203

```
888 Если (MappingRebuildPending == EInputMappingRebuildType::None)
890   Завершает вызов без значения
893 Объявляет — UEnhancedPlayerInput* PlayerInput = GetPlayerInput();
894 Если (!PlayerInput)
897   Завершает вызов без значения
900 Объявляет — const FGameplayTagContainer& CurrentInputMode = PlayerInput->GetCurrentInputMode();
901 Объявляет — const bool bInputModeFilteringEnabled = GetDefault<UEnhancedInputDeveloperSettings>()->bEnableInputModeFiltering;
904 Объявляет — TArray<FEnhancedActionKeyMapping> OldMappings(MoveTemp(PlayerInput->EnhancedActionMappings));
905 Вызывает PlayerInput->ClearAllMappings()
906 Вызывает PlayerInput->KeyConsumptionData.Reset()
907 Вызывает AppliedContextRedirects.Reset()
910 Объявляет — TMap<TObjectPtr<const UInputMappingContext>, FAppliedInputContextData> OrderedInputContexts = PlayerInput->AppliedInputContextData;
913 Если (UEnhancedInputPlatformSettings* PlatformSettings = UEnhancedInputPlatformSettings::Get())
915   Объявляет — TMap<TObjectPtr<const UInputMappingContext>, TObjectPtr<const UInputMappingContext>> ContextRedirects;
916   Вызывает PlatformSettings->GetAllMappingContextRedirects(ContextRedirects)
917   Перебор — for (const TPair<TObjectPtr<const UInputMappingContext>, TObjectPtr<const UInputMappingContext>>& Pair : ContextRedirects)
919     Если (!Pair.Key || !Pair.Value)
921       Вызывает UE_LOGF(LogEnhancedInput, Error, "An invalid Mapping Context Redirect specified in '%ls'", PlatformSettings->GetConfigOverridePlatform())
922       Переходит к следующей итерации — continue;
926     Если (const FAppliedInputContextData* ExistingIMCData = OrderedInputContexts.Find(Pair.Key))
928       Вызывает OrderedInputContexts.Remove(Pair.Key)
929       Вызывает OrderedInputContexts.Add(Pair.Value, *ExistingIMCData)
930       Вызывает AppliedContextRedirects.Add(Pair)
933       Если (PlatformSettings->ShouldLogMappingContextRedirects())
935         Вызывает UE_LOGF( LogEnhancedInput, Log, "'%ls' Redirecting Mapping Context '%ls' -> '%ls'", PlatformSettings->GetConfigOverridePlatform(), *Pair.Key->GetName(), *Pair.Value->GetName() )
947 Вызывает OrderedInputContexts.ValueSort([](const FAppliedInputContextData& A, const FAppliedInputContextData& B) { return A.Priority > B.Priority; })
949 Объявляет — TSet<FKey> AppliedKeys;
951 Объявляет — TArray<int32> ChordedMappings;
954 Вызывает PlayerInput->DependentChordActions.Reset()
956 Объявляет — UEnhancedInputUserSettings* CurrentUserSettings = GetUserSettings();
957 Объявляет — UEnhancedPlayerMappableKeyProfile* PlayerKeyProfile = CurrentUserSettings ? CurrentUserSettings->GetActiveKeyProfile() : nullptr;
962 Объявляет — TArray<FKey> MappedKeysToActionName;
964 Перебор — for (const TPair<TObjectPtr<const UInputMappingContext>, FAppliedInputContextData>& ContextPair : OrderedInputContexts)
967   Объявляет — TArray<FKey> ContextAppliedKeys;
968   Объявляет — const UInputMappingContext* MappingContext = ContextPair.Key;
970   Если (!ensure(IsValid(MappingContext)))
972     Вызывает UE_LOGF(LogEnhancedInput, Error, "[%hs] Encountered an invalid mapping context while rebuilding control mappings. Some inputs may be ignored!", __func__)
973     Переходит к следующей итерации — continue;
978   Если (bInputModeFilteringEnabled && MappingContext->ShouldFilterMappingByInputMode() && !MappingContext->GetInputModeQuery().Matches(CurrentInputMode))
982     Вызывает UE_LOGF(LogEnhancedInput, Verbose, "[%hs] Not applying mappings from IMC '%ls' because it does not meet the requirements of the current input mode '%ls'", __func__, *GetNameSafe(MappingContext), *CurrentInputMode.ToString())
985     Переходит к следующей итерации — continue;
988   Объявляет — TArray<FEnhancedActionKeyMapping> OrderedMappings = ReorderMappings(MappingContext->GetMappingsForProfile(PlayerKeyProfile ? PlayerKeyProfile->GetProfileIdString() : TEXT("")), PlayerInput->DependentChordActions);
990   Перебор — for (FEnhancedActionKeyMapping& Mapping : OrderedMappings)
993     Вызывает MappedKeysToActionName.Reset()
995     Объявляет — const UPlayerMappableKeySettings* KeySettings = Mapping.GetPlayerMappableKeySettings();
998     Если (KeySettings && PlayerKeyProfile && !KeySettings->SupportedKeyProfileIds.IsEmpty() && !KeySettings->SupportedKeyProfileIds.Contains(PlayerKeyProfile->GetProfileIdString()))
1000       Переходит к следующей итерации — continue;
1004     Если (PlayerKeyProfile && GetDefault<UEnhancedInputDeveloperSettings>()->bEnableUserSettings)
1006       Вызывает PlayerKeyProfile->GetPlayerMappedKeysForRebuildControlMappings(Mapping, MappedKeysToActionName)
1010     Объявляет — const bool bIsPlayerMapping = !MappedKeysToActionName.IsEmpty();
1013     Если (!bIsPlayerMapping)
1015       Вызывает MappedKeysToActionName.Add(Mapping.Key)
1018     Перебор — for (const FKey& PlayerMappedKey : MappedKeysToActionName)
1020       Записывает в Mapping.Key значение PlayerMappedKey
1022       Если (bTrackKeysForAllActionMappings)
1025         Объявляет — FKeyConsumptionOptions& Opts = PlayerInput->KeyConsumptionData.FindOrAdd(Mapping.Action);
1026         Вызывает Opts.KeysToConsume.AddUnique(Mapping.Key)
1027         Если (Mapping.Action->bConsumesActionAndAxisMappings)
1029           Обновляет Opts.EventsToCauseConsumption операцией |= с static_cast<ETriggerEvent>(Mapping.Action->TriggerEventsThatConsumeLegacyKeys)
1032       Иначе
1032         Если (Mapping.Action->bConsumesActionAndAxisMappings)
1036           Объявляет — FKeyConsumptionOptions& Opts = PlayerInput->KeyConsumptionData.FindOrAdd(Mapping.Action);
1037           Вызывает Opts.KeysToConsume.AddUnique(Mapping.Key)
1038           Обновляет Opts.EventsToCauseConsumption операцией |= с static_cast<ETriggerEvent>(Mapping.Action->TriggerEventsThatConsumeLegacyKeys)
1041       Если (Mapping.Action && !AppliedKeys.Contains(Mapping.Key))
1044         Объявляет — auto IsChord = [](const UInputTrigger* Trigger) { return Cast<const UInputTriggerChordAction>(Trigger) != nullptr; };
1048         Объявляет — bool bHasActionChords = HasTriggerWith(IsChord, Mapping.Action->Triggers);
1049         Объявляет — bool bHasChords = bHasActionChords || HasTriggerWith(IsChord, Mapping.Triggers);
1052         Если (!bHasChords && Mapping.Action->bConsumeInput)
1054           Вызывает ContextAppliedKeys.Add(Mapping.Key)
1057         Объявляет — int32 NewMappingIndex = PlayerInput->AddMapping(Mapping);
1058         Объявляет — FEnhancedActionKeyMapping& NewMapping = PlayerInput->EnhancedActionMappings[NewMappingIndex];
1061         Вызывает DeepCopyPtrArray<UInputModifier>(Mapping.Modifiers, MutableView(NewMapping.Modifiers))
1063         Вызывает ApplyAxisPropertyModifiers(PlayerInput, NewMapping)
1066         Вызывает DeepCopyPtrArray<UInputTrigger>(Mapping.Triggers, MutableView(NewMapping.Triggers))
1068         Если (bHasChords)
1072           Вызывает ChordedMappings.Add(NewMappingIndex)
1076           Если (bHasActionChords)
1078             Перебор — for (const UInputTrigger* Trigger : Mapping.Action->Triggers)
1080               Если (IsChord(Trigger))
1082                 Вызывает NewMapping.Triggers.Add(DuplicateObject(Trigger, nullptr))
1091   Вызывает AppliedKeys.Append(MoveTemp(ContextAppliedKeys))
1094 Вызывает InjectChordBlockers(ChordedMappings)
1096 Вызывает PlayerInput->ForceRebuildingKeyMaps(false)
1099 Если (MappingRebuildPending == EInputMappingRebuildType::RebuildWithFlush)
1101   Вызывает PlayerInput->ActionInstanceData.Empty()
1103 Иначе
1107   Объявляет — TSet<const UInputAction*> RemovedActions;
1108   Перебор — for (TPair<TObjectPtr<const UInputAction>, FInputActionInstance>& ActionInstance : PlayerInput->ActionInstanceData)
1110     Вызывает RemovedActions.Add(ActionInstance.Key.Get())
1113   Перебор — for (FEnhancedActionKeyMapping& Mapping : PlayerInput->EnhancedActionMappings)
1115     Вызывает RemovedActions.Remove(Mapping.Action)
1118     Объявляет — TArray<FEnhancedActionKeyMapping>::SizeType Idx = OldMappings.IndexOfByPredicate( [&Mapping](const FEnhancedActionKeyMapping& Other) { // Use Equals() to ignore Triggers' values. We want to keep their values from before remapping to
					// prevent resets. Otherwise, triggers like UInputTriggerPressed re-trigger when their value is
					// reset to 0; and time counting triggers, like UInputTriggerHold, restart their time.
					// But don't ignore Modifier and Trigger types and their order in the comparison. If we did, we'd // replace new mappings for old ones with different Trigger and Modifier settings. return Mapping.Equals(Other); });
1129     Если (Idx != INDEX_NONE)
1137       Если (bRespectIMCPriorityForTriggers)
1144         Объявляет — const int32 NumTriggers = FMath::Min(Mapping.Triggers.Num(), OldMappings[Idx].Triggers.Num());
1145         Цикл — for (int32 TriggerIdx = 0; TriggerIdx < NumTriggers; ++TriggerIdx)
1147           Если (Mapping.Triggers[TriggerIdx] && OldMappings[Idx].Triggers[TriggerIdx])
1149             Вызывает Mapping.Triggers[TriggerIdx]->OnTriggerReinstanced(OldMappings[Idx].Triggers[TriggerIdx])
1154         Объявляет — const int32 NumModifiers = FMath::Min(Mapping.Modifiers.Num(), OldMappings[Idx].Modifiers.Num());
1155         Цикл — for (int32 ModifierIdx = 0; ModifierIdx < NumModifiers; ++ModifierIdx)
1157           Если (Mapping.Modifiers[ModifierIdx] && OldMappings[Idx].Modifiers[ModifierIdx])
1159             Вызывает Mapping.Modifiers[ModifierIdx]->OnModifierReinstanced(OldMappings[Idx].Modifiers[ModifierIdx])
1163         Записывает в OldMappings[Idx].Triggers значение MoveTemp(Mapping.Triggers)
1164         Записывает в OldMappings[Idx].Modifiers значение MoveTemp(Mapping.Modifiers)
1167       Записывает в Mapping значение MoveTemp(OldMappings[Idx])
1168       Вызывает OldMappings.RemoveAtSwap(Idx)
1170     Иначе
1176       Если (bIgnoreAllPressedKeysUntilReleaseOnRebuild && Mapping.Action->ValueType == EInputActionValueType::Boolean)
1178         Объявляет — const FKeyState* KeyState = PlayerInput->GetKeyState(Mapping.Key);
1179         Если (KeyState && KeyState->bDown)
1181           Записывает в Mapping.bShouldBeIgnored значение true
1190   Вызывает PlayerInput->NotifyInputActionsUnmapped(RemovedActions)
1195 Перебор — for (FEnhancedActionKeyMapping& Mapping : PlayerInput->EnhancedActionMappings)
1197   Вызывает PlayerInput->InitializeMappingActionModifiers(Mapping)
1200 Записывает в MappingRebuildPending значение EInputMappingRebuildType::None
1201 Записывает в bIgnoreAllPressedKeysUntilReleaseOnRebuild значение true
1202 Записывает в bControlMappingsRebuiltThisTick значение true
```

<a id="sym-185698"></a>

## IEnhancedInputSubsystemInterface::RebuildControlMappings::__anon9818a1410802

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 947 · function

```
IEnhancedInputSubsystemInterface::RebuildControlMappings::__anon9818a1410802(const FAppliedInputContextData& A, const FAppliedInputContextData& B)
```

Лямбда AST · строки 947–947

```
947 Захват лямбды — []
947 Возвращает A.Priority > B.Priority
```

<a id="sym-185699"></a>

## IEnhancedInputSubsystemInterface::RebuildControlMappings::__anon9818a1410902

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 1045 · function

```
IEnhancedInputSubsystemInterface::RebuildControlMappings::__anon9818a1410902(const UInputTrigger* Trigger)
```

Лямбда AST · строки 1045–1047

```
1044 Захват лямбды — []
1046 Возвращает Cast<const UInputTriggerChordAction>(Trigger) != nullptr
```

<a id="sym-185700"></a>

## IEnhancedInputSubsystemInterface::RebuildControlMappings::__anon9818a1410a02

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 1120 · function

```
IEnhancedInputSubsystemInterface::RebuildControlMappings::__anon9818a1410a02(const FEnhancedActionKeyMapping& Other)
```

Лямбда AST · строки 1120–1127

```
1119 Захват лямбды — [&Mapping]
1126 Возвращает Mapping.Equals(Other)
```

<a id="sym-185701"></a>

## InjectKey

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 1206 · function

```
void InjectKey(T * InjectVia,FKey Key,const FInputActionValue & Value,float DeltaTime,const FPlatformUserId OwningUser,const EInputEvent Event=IE_Pressed)
```

AST · строки 1206–1236

```
1208 Объявляет — const FInputDeviceId DeviceToSimulate = IPlatformInputDeviceMapper::Get().GetPrimaryInputDeviceForUser(OwningUser);
1210 Объявляет — auto SimulateKeyPress = [InjectVia, DeltaTime, DeviceToSimulate, Event](const FKey& KeyToSim, const float Value) { FInputKeyEventArgs Args = FInputKeyEventArgs::CreateSimulated( KeyToSim, Event, Value, KeyToSim.IsAnalog() ? 1 : 0, DeviceToSimulate); Args.DeltaTime = DeltaTime; InjectVia->InputKey(Args); };
1224 Если (const EKeys::FPairedKeyDetails* PairDetails = EKeys::GetPairedKeyDetails(Key))
1227   Объявляет — const FVector ValueVector = Value.Get<FVector>();
1228   Вызывает SimulateKeyPress(PairDetails->XKeyDetails->GetKey(), static_cast<float>(ValueVector.X))
1229   Вызывает SimulateKeyPress(PairDetails->YKeyDetails->GetKey(), static_cast<float>(ValueVector.Y))
1231 Иначе
1234   Вызывает SimulateKeyPress(Key, Value.Get<float>())
```

<a id="sym-185702"></a>

## InjectKey::__anon9818a1410b02

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 1211 · function

```
InjectKey::__anon9818a1410b02(const FKey& KeyToSim, const float Value)
```

Лямбда AST · строки 1211–1222

```
1210 Захват лямбды — [InjectVia, DeltaTime, DeviceToSimulate, Event]
1212 Объявляет — FInputKeyEventArgs Args = FInputKeyEventArgs::CreateSimulated( KeyToSim, Event, Value, KeyToSim.IsAnalog() ? 1 : 0, DeviceToSimulate);
1219 Записывает в Args.DeltaTime значение DeltaTime
1221 Вызывает InjectVia->InputKey(Args)
```

<a id="sym-185703"></a>

## IEnhancedInputSubsystemInterface::TickForcedInput

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 1238 · function

```
void IEnhancedInputSubsystemInterface::TickForcedInput(float DeltaTime)
```

AST · строки 1238–1284

```
1240 Объявляет — UEnhancedPlayerInput* PlayerInput = GetPlayerInput();
1241 Если (!PlayerInput)
1243   Завершает вызов без значения
1247 Объявляет — TMap<TObjectPtr<const UInputAction>, FInjectedInput>& ContinuouslyInjectedInputs = GetContinuouslyInjectedInputs();
1248 Перебор — for (TPair<TObjectPtr<const UInputAction>, FInjectedInput>& ContinuousInjection : ContinuouslyInjectedInputs)
1250   Объявляет — TObjectPtr<const UInputAction>& Action = ContinuousInjection.Key;
1251   Если (const UInputAction* InputAction = Action.Get())
1253     Вызывает PlayerInput->InjectInputForAction(InputAction, ContinuousInjection.Value.RawValue, ContinuousInjection.Value.Modifiers, ContinuousInjection.Value.Triggers)
1258 Перебор — for (TPair<TWeakObjectPtr<const UInputAction>, FInputActionValue>& ForcedActionPair : ForcedActions)
1260   Объявляет — TWeakObjectPtr<const UInputAction>& Action = ForcedActionPair.Key;
1261   Если (const UInputAction* InputAction = Action.Get())
1263     Вызывает PlayerInput->InjectInputForAction(InputAction, ForcedActionPair.Value)
1268 Перебор — for (TPair<FKey, FInjectedKeyData>& ForcedKeyPair : ForcedKeys)
1271   Если (APlayerController* Controller = Cast<APlayerController>(PlayerInput->GetOuter()))
1273     Вызывает InjectKey(Controller, ForcedKeyPair.Key, ForcedKeyPair.Value.InputValue, DeltaTime, Controller->GetPlatformUserId())
1275   Иначе
1277     Вызывает InjectKey(PlayerInput, ForcedKeyPair.Key, ForcedKeyPair.Value.InputValue, DeltaTime, PLATFORMUSERID_NONE)
1282   Записывает в ForcedKeyPair.Value.LastInjectedValue значение ForcedKeyPair.Value.InputValue
```

<a id="sym-185704"></a>

## IEnhancedInputSubsystemInterface::HandleControlMappingRebuildDelegate

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 1286 · function

```
void IEnhancedInputSubsystemInterface::HandleControlMappingRebuildDelegate()
```

AST · строки 1286–1294

```
1288 Если (bControlMappingsRebuiltThisTick)
1290   Вызывает ControlMappingsRebuiltThisFrame()
1292   Записывает в bControlMappingsRebuiltThisTick значение false
```

<a id="sym-185705"></a>

## IEnhancedInputSubsystemInterface::ApplyForcedInput

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 1296 · function

```
void IEnhancedInputSubsystemInterface::ApplyForcedInput(const UInputAction * Action,FInputActionValue Value)
```

AST · строки 1296–1300

```
1298 Вызывает check(Action)
1299 Вызывает ForcedActions.Emplace(Action, Value)
```

<a id="sym-185706"></a>

## IEnhancedInputSubsystemInterface::ApplyForcedInput

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 1302 · function

```
void IEnhancedInputSubsystemInterface::ApplyForcedInput(FKey Key,FInputActionValue Value)
```

AST · строки 1302–1308

```
1304 Вызывает check(Key.IsValid())
1306 Объявляет — FInjectedKeyData& Data = ForcedKeys.FindOrAdd(Key);
1307 Записывает в Data.InputValue значение Value
```

<a id="sym-185707"></a>

## IEnhancedInputSubsystemInterface::RemoveForcedInput

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 1310 · function

```
void IEnhancedInputSubsystemInterface::RemoveForcedInput(const UInputAction * Action)
```

Передаёт управление ForcedActions.Remove с аргументами Action. Сам вызов записан как отдельная инструкция.

AST · строки 1310–1313

```
1312 Вызывает ForcedActions.Remove(Action)
```

<a id="sym-185708"></a>

## IEnhancedInputSubsystemInterface::RemoveForcedInput

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterface.cpp, строка 1315 · function

```
void IEnhancedInputSubsystemInterface::RemoveForcedInput(FKey Key)
```

AST · строки 1315–1358

```
1317 Вызывает check(Key.IsValid())
1319 Объявляет — const FInjectedKeyData* InjectedKeyData = ForcedKeys.Find(Key);
1320 Если (!InjectedKeyData)
1323   Завершает вызов без значения
1327 Если (UEnhancedPlayerInput* PlayerInput = GetPlayerInput())
1330   Объявляет — const FPlatformUserId UserId = PlayerInput->GetOwningLocalPlayer()->GetPlatformUserId();
1331   Объявляет — const float DeltaTime = PlayerInput->GetWorld()->GetDeltaSeconds();
1339   Объявляет — const FInputActionValue ValueToInject = Key.IsAnalog() ? -InjectedKeyData->LastInjectedValue.Get<FVector>() : FVector::ZeroVector;
1342   Если (APlayerController* Controller = Cast<APlayerController>(PlayerInput->GetOuter()))
1344     Вызывает InjectKey(Controller, Key, ValueToInject, DeltaTime, UserId, IE_Released)
1346   Иначе
1348     Вызывает InjectKey(PlayerInput, Key, ValueToInject, DeltaTime, UserId, IE_Released)
1353   Вызывает PlayerInput->FlushPressedKeys()
1357 Вызывает ForcedKeys.Remove(Key)
```

<a id="sym-185709"></a>

## FVisualizationTexture::FVisualizationTexture

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 51 · function

```
FVisualizationTexture::FVisualizationTexture(UTexture2D * InTexture)
```

AST · строки 51–57

```
51 Инициализирует — : Texture(InTexture)
53 Если (Texture)
55   Вызывает Texture->AddToRoot()
```

<a id="sym-185710"></a>

## FVisualizationTexture::FVisualizationTexture

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 58 · function

```
FVisualizationTexture::FVisualizationTexture(FVisualizationTexture && Other)
```

AST · строки 58–62

```
60 Записывает в Texture значение Other.Texture
61 Записывает в Other.Texture значение nullptr
```

<a id="sym-185711"></a>

## FVisualizationTexture::operator =

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 63 · function

```
FVisualizationTexture & FVisualizationTexture::operator =(FVisualizationTexture && Other)
```

Границы Ctags · строки 63–68

```
65 Записывает в Texture значение Other.Texture
66 Записывает в Other.Texture значение nullptr
67 Возвращает *this
```

<a id="sym-185712"></a>

## FVisualizationTexture::~FVisualizationTexture

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 69 · function

```
FVisualizationTexture::~FVisualizationTexture()
```

AST · строки 69–75

```
71 Если (!GExitPurge && Texture)
73   Вызывает Texture->RemoveFromRoot()
```

<a id="sym-185713"></a>

## IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 80 · function

```
void IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo(UCanvas * Canvas,const UEnhancedPlayerInput * PlayerInput)
```

AST · строки 80–413

```
82 Если (!Canvas)
84   Завершает вызов без значения
87 Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
89 Если (!PlayerInput)
91   Вызывает DisplayDebugManager.SetDrawColor(FColor::Red)
92   Вызывает DisplayDebugManager.DrawString(TEXT("Invalid Player Input!"))
93   Завершает вызов без значения
96 Вызывает DisplayDebugManager.SetDrawColor(FColor::Cyan)
97 Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Input Mode: %s"), *PlayerInput->GetCurrentInputMode().ToString()))
99 Если (PlayerInput->EnhancedActionMappings.Num() + PlayerInput->LastInjectedActions.Num() == 0)
101   Вызывает DisplayDebugManager.SetDrawColor(FColor::Orange)
102   Вызывает DisplayDebugManager.DrawString(TEXT("No enhanced player input action mappings have been applied to this input."))
104 Иначе
107   Объявляет — TMap<FName, FString> AppliedKeys;
109   Объявляет — auto ColorFromTriggerState = [](ETriggerState TriggerState) { switch (TriggerState) { case ETriggerState::Ongoing: return FColor::Yellow; case ETriggerState::Triggered: return FColor::Green; default: case ETriggerState::None: return FColor::White; } };
120   Объявляет — auto ColorFromTriggerEvent = [](ETriggerEvent TriggerEvent) { switch (TriggerEvent) { case ETriggerEvent::Started: return FColor::Orange; case ETriggerEvent::Ongoing: return FColor::Yellow; case ETriggerEvent::Canceled: return FColor::Red; case ETriggerEvent::Triggered: return FColor::Green; default: case ETriggerEvent::None: return FColor::White; } };
133   Объявляет — TMap<TObjectPtr<const UInputMappingContext>, FAppliedInputContextData> OrderedInputContexts = PlayerInput->AppliedInputContextData;
134   Вызывает OrderedInputContexts.ValueSort([](const FAppliedInputContextData& A, const FAppliedInputContextData& B) { return A.Priority > B.Priority; })
137   Перебор — for (const TPair<TObjectPtr<const UInputMappingContext>, FAppliedInputContextData>& ContextPair : OrderedInputContexts)
139     Объявляет — const UInputMappingContext* AppliedContext = ContextPair.Key.Get();
144     Если (!AppliedContext)
146       Вызывает DisplayDebugManager.SetDrawColor(FColor::Red)
147       Вызывает DisplayDebugManager.DrawString(TEXT("Null Input Mapping Context!"))
148       Переходит к следующей итерации — continue;
152     Объявляет — static FString LastAppliedContextMappingFilter = TEXT("");
153     Объявляет — static TArray<FString> AppliedContextMappingFilters;
154     Если (!LastAppliedContextMappingFilter.Equals(UE::EnhancedInput::EIDebug_ContextMappingFilter, ESearchCase::IgnoreCase))
156       Вызывает AppliedContextMappingFilters.Reset()
157       Записывает в LastAppliedContextMappingFilter значение UE::EnhancedInput::EIDebug_ContextMappingFilter
158       Вызывает LastAppliedContextMappingFilter.ParseIntoArray(AppliedContextMappingFilters, TEXT(","))
159       Перебор — for (FString& Entry : AppliedContextMappingFilters)
161         Вызывает Entry.TrimStartAndEndInline()
166     Объявляет — bool bMatchedContextMappingFilter = AppliedContextMappingFilters.IsEmpty();
167     Перебор — for (const FString& FilterEntry : AppliedContextMappingFilters)
169       Если (AppliedContext->GetName().Contains(FilterEntry, ESearchCase::IgnoreCase))
171         Записывает в bMatchedContextMappingFilter значение true
172         Выходит из ближайшего цикла или switch — break;
175     Если (!bMatchedContextMappingFilter)
177       Переходит к следующей итерации — continue;
180     Вызывает DisplayDebugManager.SetDrawColor(FColor::Yellow)
182     Объявляет — const EMappingContextRegistrationTrackingMode TrackingMode = AppliedContext->GetRegistrationTrackingMode();
183     Объявляет — FString TrackingModeDebugString;
184     Выбор ветви — switch (TrackingMode)
186       Ветка EMappingContextRegistrationTrackingMode::Untracked
188         Выходит из ближайшего цикла или switch — break;
189       Ветка EMappingContextRegistrationTrackingMode::CountRegistrations
190         Записывает в TrackingModeDebugString значение FString::Printf(TEXT(" | Registration Count: %d"), ContextPair.Value.RegistrationCount)
191         Выходит из ближайшего цикла или switch — break;
192       Ветка default
193         Вызывает checkNoEntry()
194         Выходит из ближайшего цикла или switch — break;
198     Если (const TObjectPtr<const UInputMappingContext>* RedirectedContextPtr = AppliedContextRedirects.Find(AppliedContext))
200       Объявляет — const UInputMappingContext* RedirectedContext = *RedirectedContextPtr;
201       Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("  Redirected Context: %s -> %s | Priority: %d | Tracking Mode: %s%s"), *AppliedContext->GetFName().ToString(), *RedirectedContext->GetFName().ToString(), ContextPair.Value.Priority, *UEnum::GetValueAsString(TrackingMode), *TrackingModeDebugString))
209       Записывает в AppliedContext значение RedirectedContext
211     Иначе
213       Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("  Context: %s | Priority: %d | Tracking Mode: %s%s"), *AppliedContext->GetFName().ToString(), ContextPair.Value.Priority, *UEnum::GetValueAsString(TrackingMode), *TrackingModeDebugString))
221     Объявляет — TArray<const UInputAction*> OrderedActions;
222     Объявляет — TMap<const UInputAction*, TArray<FEnhancedActionKeyMapping>> ActionMappings;
223     Перебор — for (const FEnhancedActionKeyMapping& Mapping : AppliedContext->GetMappings())
225       Если (Mapping.Action)
227         Объявляет — TArray<FEnhancedActionKeyMapping>& Mappings = ActionMappings.FindOrAdd(Mapping.Action);
228         Вызывает Mappings.Add(Mapping)
229         Вызывает OrderedActions.AddUnique(Mapping.Action)
235     Объявляет — const TArray<FEnhancedActionKeyMapping>& EnhancedActionMappings = PlayerInput->GetEnhancedActionMappings();
236     Перебор — for (const FEnhancedActionKeyMapping& EnhancedActionMapping : EnhancedActionMappings)
239       Если (TArray<FEnhancedActionKeyMapping>* Mappings = ActionMappings.Find(EnhancedActionMapping.Action))
241         Объявляет — const bool bMappingExistsAlready = Mappings->ContainsByPredicate([&EnhancedActionMapping](const FEnhancedActionKeyMapping& ExistingMapping) { return ExistingMapping.Key == EnhancedActionMapping.Key && ExistingMapping.Action == EnhancedActionMapping.Action; });
246         Если (!bMappingExistsAlready)
248           Вызывает Mappings->Add(EnhancedActionMapping)
253     Вызывает Algo::SortBy(OrderedActions, &UInputAction::GetFName, FNameLexicalLess())
255     Перебор — for (const UInputAction* Action : OrderedActions)
258       Объявляет — static FString LastAppliedInputActionFilter = TEXT("");
259       Объявляет — static TArray<FString> AppliedInputActionFilters;
260       Если (!LastAppliedInputActionFilter.Equals(UE::EnhancedInput::EIDebug_InputActionFilter, ESearchCase::IgnoreCase))
262         Вызывает AppliedInputActionFilters.Reset()
263         Записывает в LastAppliedInputActionFilter значение UE::EnhancedInput::EIDebug_InputActionFilter
264         Вызывает LastAppliedInputActionFilter.ParseIntoArray(AppliedInputActionFilters, TEXT(","))
265         Перебор — for (FString& Entry : AppliedInputActionFilters)
267           Вызывает Entry.TrimStartAndEndInline()
272       Объявляет — bool bMatchedInputActionFilter = AppliedInputActionFilters.IsEmpty();
273       Перебор — for (const FString& FilterEntry : AppliedInputActionFilters)
275         Если (Action->GetName().Contains(FilterEntry, ESearchCase::IgnoreCase))
277           Записывает в bMatchedInputActionFilter значение true
278           Выходит из ближайшего цикла или switch — break;
281       Если (!bMatchedInputActionFilter)
283         Переходит к следующей итерации — continue;
286       Операция — struct FDisplayLine { FDisplayLine(FColor InColor, FString InLine) : Color(InColor), Line(InLine) {} FColor Color; FString Line; }
292       Объявляет — TArray<FDisplayLine> MappingDisplayLine;
294       Объявляет — ETriggerState ActionTriggerState = ETriggerState::None;
296       Объявляет — auto GetTriggerState = [](const TArray<UInputTrigger*> Triggers) { FString TriggerOutput; for (UInputTrigger* Trigger : Triggers) { if (Trigger) { FString State = Trigger->GetDebugState(); if (State.Len()) { TriggerOutput += (TriggerOutput.IsEmpty() ? FString("") : FString(", ")) + State; } } } return !TriggerOutput.IsEmpty() ? "  Triggers: " + TriggerOutput : FString(); };
313       Перебор — for (FEnhancedActionKeyMapping& Mapping : ActionMappings[Action])
315         Объявляет — const bool bIsGamepadKey = Mapping.Key.IsGamepadKey();
316         Объявляет — const bool bIsTouchKey = Mapping.Key.IsTouch();
317         Объявляет — const bool bIsKeyboardKey = !bIsGamepadKey && !bIsTouchKey;
320         Если (bIsGamepadKey && !UE::EnhancedInput::EIDebug_ShowGamepadKeys)
322           Переходит к следующей итерации — continue;
324         Иначе
324           Если (bIsTouchKey && !UE::EnhancedInput::EIDebug_ShowTouchKeys)
326             Переходит к следующей итерации — continue;
328           Иначе
328             Если (bIsKeyboardKey && !UE::EnhancedInput::EIDebug_ShowKeyboardKeys)
330               Переходит к следующей итерации — continue;
333         Объявляет — FString* KeyOwner = AppliedKeys.Find(Mapping.Key.GetFName());
334         Объявляет — FColor DrawColor = FColor::White;
335         Объявляет — const FColor DrawColorInvalid = FColor(64, 64, 64);
337         Объявляет — FString Output = "      ";
339         Объявляет — const FKeyState* KeyState = PlayerInput->GetKeyState(Mapping.Key);
340         Объявляет — FInputActionValue RawValue(FInputActionValue::GetValueTypeFromKey(Mapping.Key), KeyState ? KeyState->RawValue : FVector::ZeroVector);
343         Обновляет Output операцией += с Mapping.Key.GetDisplayName().ToString() + (!KeyOwner && RawValue.GetMagnitudeSq() ? " - ( " + RawValue.ToString() + " ) - " : " - ")
345         Объявляет — auto AnyChords = [](const UInputTrigger* Trigger) { return Cast<const UInputTriggerChordAction>(Trigger) != nullptr; };
346         Объявляет — bool bHasChords = IEnhancedInputSubsystemInterface::HasTriggerWith(AnyChords, Mapping.Triggers) || IEnhancedInputSubsystemInterface::HasTriggerWith(AnyChords, Mapping.Action->Triggers);
347         Если (KeyOwner)
350           Обновляет Output операцией += с "  : OVERRIDDEN BY " + *KeyOwner
351           Записывает в DrawColor значение FColor(64, 64, 64)
353         Иначе
353           Если (!bHasChords && Mapping.Action->bConsumeInput)
356             Вызывает AppliedKeys.Emplace(Mapping.Key.GetFName(), AppliedContext->GetFName().ToString() + ":" + Action->GetFName().ToString())
358           Иначе
358             Если (bHasChords && KeyOwner)
361               Обновляет Output операцией += с "  : Chorded BY " + *KeyOwner
362               Записывает в DrawColor значение FColor(64, 64, 64)
364             Иначе
364               Если (!Mapping.Action->bConsumeInput)
367                 Обновляет Output операцией += с " (Not consuming input)"
369         Обновляет Output операцией += с "  "
371         Объявляет — auto Idx = PlayerInput->EnhancedActionMappings.Find(Mapping);
373         Если (Idx == INDEX_NONE)
375           Записывает в DrawColor значение FColor(64, 64, 64)
377         Иначе
380           Объявляет — const FEnhancedActionKeyMapping& InstancedMapping = PlayerInput->EnhancedActionMappings[Idx];
381           Обновляет Output операцией += с GetTriggerState(InstancedMapping.Triggers)
384         Вызывает MappingDisplayLine.Add(FDisplayLine(DrawColor, Output))
387       Объявляет — const FInputActionInstance* ActionData = PlayerInput->FindActionInstanceData(Action);
389       Вызывает DisplayDebugManager.SetDrawColor(ColorFromTriggerEvent(ActionData ? ActionData->GetTriggerEvent() : ETriggerEvent::None))
390       Объявляет — FString ActionStr(TEXT("    Action: "));
391       Обновляет ActionStr операцией += с Action->GetFName().ToString()
392       Если (ActionData/* && ActionData->GetTriggerEvent() != ETriggerEvent::None*/)
394         Обновляет ActionStr операцией += с FString::Printf(TEXT(" - %s - %.3fs (%s)"), *UEnum::GetValueAsString(TEXT("EnhancedInput.ETriggerEvent"), ActionData->GetTriggerEvent()), ActionData->GetTriggerEvent() == ETriggerEvent::Triggered ? ActionData->GetTriggeredTime() : ActionData->GetElapsedTime(), *ActionData->GetValue().ToString())
395         Обновляет ActionStr операцией += с GetTriggerState(ActionData->GetTriggers())
397       Вызывает DisplayDebugManager.DrawString(ActionStr)
401       Ветка препроцессора — #if WITH_EDITOR
402         Вызывает ShowDebugActionModifiers(Canvas, Action)
405       Перебор — for (const FDisplayLine& DisplayLine : MappingDisplayLine)
407         Вызывает DisplayDebugManager.SetDrawColor(DisplayLine.Color)
408         Вызывает DisplayDebugManager.DrawString(DisplayLine.Line)
```

<a id="sym-185714"></a>

## IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo::__anon45d733a80102

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 110 · function

```
IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo::__anon45d733a80102(ETriggerState TriggerState)
```

Лямбда AST · строки 110–118

```
109 Захват лямбды — []
111 Выбор ветви — switch (TriggerState)
113   Ветка ETriggerState::Ongoing
113     Возвращает FColor::Yellow
114   Ветка ETriggerState::Triggered
114     Возвращает FColor::Green
115   Ветка default
116   Ветка ETriggerState::None
116     Возвращает FColor::White
```

<a id="sym-185715"></a>

## IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo::__anon45d733a80202

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 121 · function

```
IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo::__anon45d733a80202(ETriggerEvent TriggerEvent)
```

Лямбда AST · строки 121–131

```
120 Захват лямбды — []
122 Выбор ветви — switch (TriggerEvent)
124   Ветка ETriggerEvent::Started
124     Возвращает FColor::Orange
125   Ветка ETriggerEvent::Ongoing
125     Возвращает FColor::Yellow
126   Ветка ETriggerEvent::Canceled
126     Возвращает FColor::Red
127   Ветка ETriggerEvent::Triggered
127     Возвращает FColor::Green
128   Ветка default
129   Ветка ETriggerEvent::None
129     Возвращает FColor::White
```

<a id="sym-185716"></a>

## IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo::__anon45d733a80302

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 134 · function

```
IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo::__anon45d733a80302(const FAppliedInputContextData& A, const FAppliedInputContextData& B)
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — []
134 Возвращает A.Priority > B.Priority
```

<a id="sym-185717"></a>

## IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo::__anon45d733a80402

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 242 · function

```
IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo::__anon45d733a80402(const FEnhancedActionKeyMapping& ExistingMapping)
```

Лямбда AST · строки 242–244

```
241 Захват лямбды — [&EnhancedActionMapping]
243 Возвращает ExistingMapping.Key == EnhancedActionMapping.Key && ExistingMapping.Action == EnhancedActionMapping.Action
```

<a id="sym-185718"></a>

## IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo::FDisplayLine::FDisplayLine

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 288 · function

```
IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo::FDisplayLine::FDisplayLine(FColor InColor,FString InLine)
```

AST · строки 288–288

```
288 Инициализирует — : Color(InColor), Line(InLine)
288 Пустое тело функции.
```

<a id="sym-185719"></a>

## IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo::__anon45d733a80502

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 296 · function

```
IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo::__anon45d733a80502(const TArray<UInputTrigger*> Triggers)
```

Лямбда AST · строки 296–310

```
296 Захват лямбды — []
297 Объявляет — FString TriggerOutput;
298 Перебор — for (UInputTrigger* Trigger : Triggers)
300   Если (Trigger)
302     Объявляет — FString State = Trigger->GetDebugState();
303     Если (State.Len())
305       Обновляет TriggerOutput операцией += с (TriggerOutput.IsEmpty() ? FString("") : FString(", ")) + State
309 Возвращает !TriggerOutput.IsEmpty() ? "  Triggers: " + TriggerOutput : FString()
```

<a id="sym-185720"></a>

## IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo::__anon45d733a80602

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 345 · function

```
IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo::__anon45d733a80602(const UInputTrigger* Trigger)
```

Лямбда AST · строки 345–345

```
345 Захват лямбды — []
345 Возвращает Cast<const UInputTriggerChordAction>(Trigger) != nullptr
```

<a id="sym-185721"></a>

## IEnhancedInputSubsystemInterface::ShowDebugInfo

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 415 · function

```
void IEnhancedInputSubsystemInterface::ShowDebugInfo(UCanvas * Canvas)
```

AST · строки 415–452

```
417 Если (!Canvas)
419   Завершает вызов без значения
422 Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
425 Объявляет — UEnhancedPlayerInput* PlayerInput = GetPlayerInput();
426 Если (!PlayerInput)
428   Вызывает DisplayDebugManager.SetDrawColor(FColor::Orange)
429   Вызывает DisplayDebugManager.DrawString(TEXT("This player does not support Enhanced Input. To enable it update Project Settings -> Input -> Default Classes to the Enhanced versions."))
430   Завершает вызов без значения
433 Если (APlayerController* PC = Cast<APlayerController>(PlayerInput->GetOuter()))
435   Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
436   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Player: %s"), *PC->GetFName().ToString()))
451 Вызывает ShowMappingContextDebugInfo(Canvas, PlayerInput)
```

<a id="sym-185722"></a>

## IEnhancedInputSubsystemInterface::GetAllRelevantInputModifiersForDebug

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 455 · function

```
void IEnhancedInputSubsystemInterface::GetAllRelevantInputModifiersForDebug(const UEnhancedPlayerInput * PlayerInput,const FInputActionInstance * InstanceData,OUT TArray<UInputModifier * > & OutModifiers)
```

AST · строки 455–473

```
457 Вызывает OutModifiers.Reset()
460 Вызывает OutModifiers.Append(InstanceData->GetModifiers())
463 Перебор — for (const FEnhancedActionKeyMapping& Mapping : PlayerInput->GetEnhancedActionMappings())
465   Если (Mapping.Action == InstanceData->GetSourceAction())
467     Перебор — for (const TObjectPtr<UInputModifier>& Modifier : Mapping.Modifiers)
469       Вызывает OutModifiers.AddUnique(Modifier.Get())
```

<a id="sym-185723"></a>

## IEnhancedInputSubsystemInterface::ShowDebugActionModifiers

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 475 · function

```
void IEnhancedInputSubsystemInterface::ShowDebugActionModifiers(UCanvas * Canvas,const UInputAction * Action)
```

AST с фрагментами · строки 475–642

```
477 Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
478 Объявляет — const UEnhancedPlayerInput* PlayerInput = GetPlayerInput();
479 Объявляет — const FInputActionInstance* ActionData = PlayerInput ? PlayerInput->FindActionInstanceData(Action) : nullptr;
480 Если (!ActionData)
482   Завершает вызов без значения
490 Объявляет — static TArray<UInputModifier*> Modifiers;
492 Фрагмент с неоднозначным синтаксисом — IEnhancedInputSubsystemInterface::GetAllRelevantInputModifiersForDebug(PlayerInput, ActionData, OUT Modifiers)
492 Операция — ;
494 Если (Modifiers.Num() > 0)
496   Объявляет — const bool bIs1D = ActionData->GetValue().GetValueType() == EInputActionValueType::Axis1D || ActionData->GetValue().GetValueType() == EInputActionValueType::Boolean;
498   Объявляет — const FVector2D VisSize(64, bIs1D ? 1 : 64);
499   Объявляет — const FVector2D VisPad(16.f, 4.f);
500   Объявляет — const FVector2D DrawSize(64, bIs1D ? 16 : 64);
502   Объявляет — int32 FinalYPos = DisplayDebugManager.GetYPos() + DrawSize.Y + VisPad.Y * 2.f + DisplayDebugManager.GetMaxCharHeight();
503   Объявляет — FVector2D VisScreenPos(VisPad.X + DisplayDebugManager.GetXPos(), VisPad.Y + DisplayDebugManager.GetYPos());
505   Объявляет — auto DrawStringAt = [&DisplayDebugManager](const FString& String, float x, float y) { DisplayDebugManager.SetYPos(y); DisplayDebugManager.DrawString(String, x - DisplayDebugManager.GetXPos()); };
510   Объявляет — auto DrawVisualization = [&Canvas, &VisScreenPos, &VisPad, &ActionData, &DrawSize, &DisplayDebugManager, DrawStringAt](UInputModifier* Modifier, UTexture2D* Visualization, const FString& PreSeperator) { Canvas->K2_DrawTexture(Visualization, VisScreenPos, DrawSize, FVector2D::ZeroVector); DisplayDebugManager.SetDrawColor(FColor::White); FString VisName = TEXT("Final"); if (Modifier) { const int32 LabelLen = 10; // TODO: Function of DrawSize.X? static int32 InputModifierIdentifierEnd = UInputModifier::StaticClass()->GetName().Len(); FString ModifierName = Modifier->GetClass()->GetName().Mid(InputModifierIdentifierEnd, LabelLen); // Modifier name without "InputModifier" at the front, clipped to LabelLen max chars VisName = FName::NameToDisplayString(ModifierName, false); } float Width, Height; Canvas->TextSize(GEngine->GetSmallFont(), VisName, Width, Height); DrawStringAt(VisName, VisScreenPos.X + (DrawSize.X - Width) / 2, VisScreenPos.Y + DrawSize.Y); if (PreSeperator.Len()) { Canvas->TextSize(GEngine->GetSmallFont(), PreSeperator, Width, Height); DrawStringAt(PreSeperator, VisScreenPos.X - VisPad.X / 2 - Width / 2, VisScreenPos.Y + DrawSize.Y / 2 - Height / 2); } VisScreenPos.X += DrawSize.X + VisPad.X; };
536   Объявляет — auto BuildSampleOffset = [&VisSize](int32 x, int32 y) { return FVector(x / (VisSize.X - 1) * 2.f - 1.f, y / (VisSize.Y - 1) * 2.f - 1.f, 0.f); };
539   Объявляет — static TArray<FVector> RunningSampleData;
540   Вызывает RunningSampleData.SetNumUninitialized(VisSize.X * VisSize.Y, EAllowShrinking::No)
543   Цикл — for (int32 y = 0; y < VisSize.Y; ++y)
545     Цикл — for (int32 x = 0; x < VisSize.X; ++x)
547       Записывает в RunningSampleData[x + y * VisSize.X] значение BuildSampleOffset(x, y)
551   Объявляет — auto BuildVisualizationTexture = [&VisSize, &Action, BuildSampleOffset](const UObject* Owner, const TArray<FVector>& SampleData) { TArray<FColor> ColorData; ColorData.Reserve(SampleData.Num()); for (int32 y = 0; y < VisSize.Y; ++y) { for (int32 x = 0; x < VisSize.X; ++x) { FVector SampleOffset = BuildSampleOffset(x, y); FVector Result = SampleData[x + y * VisSize.X]; if (const UInputModifier* Modifier = Cast<const UInputModifier>(Owner)) { // Modifiers can apply custom visualizations FColor Color = Modifier->GetVisualizationColor(FInputActionValue(Action->ValueType, SampleOffset), FInputActionValue(Action->ValueType, Result)).ToFColor(false); ColorData.Add(Color); } else { // Non-modifiers (e.g. running total) visualize intensity only. uint8 Intensity = uint8(255 * FMath::Min(1.f, Result.Size2D())); ColorData.Add(FColor(Intensity, Intensity, Intensity)); } } } FCreateTexture2DParameters Params; Params.bDeferCompression = true; Params.CompressionSettings = TC_EditorIcon; // FImageUtils::CreateTexture2D will return null and throw a fatal error unless we have WITH_EDITOR #if WITH_EDITOR return FImageUtils::CreateTexture2D(VisSize.X, VisSize.Y, ColorData, IEnhancedInputModule::Get().GetLibrary(), FString(), EObjectFlags::RF_NoFlags, Params); #else return nullptr; #endif };
589   Объявляет — bool bDrawnAtLeastOneModifier = false;
590   Объявляет — bool bBuiltAtLeastOneModifier = false;
592   Перебор — for (UInputModifier* Modifier : Modifiers)
594     Объявляет — FVisualizationTexture* FoundVis = CachedModifierVisualizations.Find((uint64)Modifier);
595     Объявляет — UTexture2D* Visualization = FoundVis ? FoundVis->Texture : nullptr;
596     Если (!Visualization)
598       Объявляет — static TArray<FVector> SampleData;
599       Вызывает SampleData.Reserve(VisSize.X * VisSize.Y)
600       Вызывает SampleData.Reset()
602       Объявляет — UInputModifier* SampleModifier = DuplicateObject<UInputModifier>(Modifier, GetTransientPackage());
603       Объявляет — UInputModifier* RunningSampleModifier = DuplicateObject<UInputModifier>(Modifier, GetTransientPackage());
604       Цикл — for (int32 y = 0; y < VisSize.Y; ++y)
607         Цикл — for (int32 x = 0; x < VisSize.X; ++x)
609           Объявляет — const float DeltaTime = 0.f;
612           Объявляет — FVector Result = SampleModifier->ModifyRaw(PlayerInput, FInputActionValue(Action->ValueType, BuildSampleOffset(x, y)), DeltaTime).Get<FVector>();
613           Вызывает SampleData.Add(Result)
616           Объявляет — FVector& RunningResult = RunningSampleData[x + y * VisSize.X];
617           Записывает в RunningResult значение RunningSampleModifier->ModifyRaw(PlayerInput, FInputActionValue(Action->ValueType, RunningResult), DeltaTime).Get<FVector>()
622       Записывает в Visualization значение CachedModifierVisualizations.Add((uint64)Modifier, FVisualizationTexture(BuildVisualizationTexture(Modifier, SampleData))).Texture
623       Записывает в bBuiltAtLeastOneModifier значение true
626     Вызывает DrawVisualization(Modifier, Visualization, bDrawnAtLeastOneModifier ? TEXT("+") : TEXT(""))
627     Записывает в bDrawnAtLeastOneModifier значение true
631   Объявляет — FVisualizationTexture* FoundRunningVis = CachedModifierVisualizations.Find((uint64)ActionData);
632   Объявляет — UTexture2D* RunningVis = FoundRunningVis ? FoundRunningVis->Texture : nullptr;
633   Если (!RunningVis)
635     Записывает в RunningVis значение CachedModifierVisualizations.Add((uint64)ActionData, FVisualizationTexture(BuildVisualizationTexture(PlayerInput, RunningSampleData))).Texture
638   Вызывает DrawVisualization(nullptr, RunningVis, TEXT("="))
640   Вызывает DisplayDebugManager.SetYPos(FinalYPos)
```

<a id="sym-185724"></a>

## IEnhancedInputSubsystemInterface::ShowDebugActionModifiers::__anon45d733a80702

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 505 · function

```
IEnhancedInputSubsystemInterface::ShowDebugActionModifiers::__anon45d733a80702(const FString& String, float x, float y)
```

Лямбда AST · строки 505–508

```
505 Захват лямбды — [&DisplayDebugManager]
506 Вызывает DisplayDebugManager.SetYPos(y)
507 Вызывает DisplayDebugManager.DrawString(String, x - DisplayDebugManager.GetXPos())
```

<a id="sym-185725"></a>

## IEnhancedInputSubsystemInterface::ShowDebugActionModifiers::__anon45d733a80802

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 511 · function

```
IEnhancedInputSubsystemInterface::ShowDebugActionModifiers::__anon45d733a80802(UInputModifier* Modifier, UTexture2D* Visualization, const FString& PreSeperator)
```

Лямбда AST · строки 511–534

```
510 Захват лямбды — [&Canvas, &VisScreenPos, &VisPad, &ActionData, &DrawSize, &DisplayDebugManager, DrawStringAt]
512 Вызывает Canvas->K2_DrawTexture(Visualization, VisScreenPos, DrawSize, FVector2D::ZeroVector)
513 Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
515 Объявляет — FString VisName = TEXT("Final");
516 Если (Modifier)
518   Объявляет — const int32 LabelLen = 10;
519   Объявляет — static int32 InputModifierIdentifierEnd = UInputModifier::StaticClass()->GetName().Len();
520   Объявляет — FString ModifierName = Modifier->GetClass()->GetName().Mid(InputModifierIdentifierEnd, LabelLen);
521   Записывает в VisName значение FName::NameToDisplayString(ModifierName, false)
523 Объявляет — float Width, Height;
524 Вызывает Canvas->TextSize(GEngine->GetSmallFont(), VisName, Width, Height)
525 Вызывает DrawStringAt(VisName, VisScreenPos.X + (DrawSize.X - Width) / 2, VisScreenPos.Y + DrawSize.Y)
527 Если (PreSeperator.Len())
529   Вызывает Canvas->TextSize(GEngine->GetSmallFont(), PreSeperator, Width, Height)
530   Вызывает DrawStringAt(PreSeperator, VisScreenPos.X - VisPad.X / 2 - Width / 2, VisScreenPos.Y + DrawSize.Y / 2 - Height / 2)
533 Обновляет VisScreenPos.X операцией += с DrawSize.X + VisPad.X
```

<a id="sym-185726"></a>

## IEnhancedInputSubsystemInterface::ShowDebugActionModifiers::__anon45d733a80902

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 536 · function

```
IEnhancedInputSubsystemInterface::ShowDebugActionModifiers::__anon45d733a80902(int32 x, int32 y)
```

Лямбда AST · строки 536–536

```
536 Захват лямбды — [&VisSize]
536 Возвращает FVector(x / (VisSize.X - 1) * 2.f - 1.f, y / (VisSize.Y - 1) * 2.f - 1.f, 0.f)
```

<a id="sym-185727"></a>

## IEnhancedInputSubsystemInterface::ShowDebugActionModifiers::__anon45d733a80a02

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 552 · function

```
IEnhancedInputSubsystemInterface::ShowDebugActionModifiers::__anon45d733a80a02(const UObject* Owner, const TArray<FVector>& SampleData)
```

Лямбда AST · строки 552–587

```
551 Захват лямбды — [&VisSize, &Action, BuildSampleOffset]
553 Объявляет — TArray<FColor> ColorData;
554 Вызывает ColorData.Reserve(SampleData.Num())
556 Цикл — for (int32 y = 0; y < VisSize.Y; ++y)
558   Цикл — for (int32 x = 0; x < VisSize.X; ++x)
560     Объявляет — FVector SampleOffset = BuildSampleOffset(x, y);
561     Объявляет — FVector Result = SampleData[x + y * VisSize.X];
563     Если (const UInputModifier* Modifier = Cast<const UInputModifier>(Owner))
566       Объявляет — FColor Color = Modifier->GetVisualizationColor(FInputActionValue(Action->ValueType, SampleOffset), FInputActionValue(Action->ValueType, Result)).ToFColor(false);
567       Вызывает ColorData.Add(Color)
569     Иначе
572       Объявляет — uint8 Intensity = uint8(255 * FMath::Min(1.f, Result.Size2D()));
573       Вызывает ColorData.Add(FColor(Intensity, Intensity, Intensity))
578 Объявляет — FCreateTexture2DParameters Params;
579 Записывает в Params.bDeferCompression значение true
580 Записывает в Params.CompressionSettings значение TC_EditorIcon
582 Ветка препроцессора — #if WITH_EDITOR
583   Возвращает FImageUtils::CreateTexture2D(VisSize.X, VisSize.Y, ColorData, IEnhancedInputModule::Get().GetLibrary(), FString(), EObjectFlags::RF_NoFlags, Params)
584   Ветка препроцессора — #else
585     Возвращает nullptr
```

<a id="sym-185728"></a>

## IEnhancedInputSubsystemInterface::PurgeDebugVisualizations

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystemInterfaceDebug.cpp, строка 644 · function

```
void IEnhancedInputSubsystemInterface::PurgeDebugVisualizations()
```

Передаёт управление CachedModifierVisualizations.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 644–647

```
646 Вызывает CachedModifierVisualizations.Empty()
```

<a id="sym-185729"></a>

## DEFINE_LOG_CATEGORY

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogWorldSubsystemInput)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-185730"></a>

## UEnhancedInputLocalPlayerSubsystem::Deinitialize

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 36 · function

```
void UEnhancedInputLocalPlayerSubsystem::Deinitialize()
```

AST · строки 36–41

```
38 Вызывает Super::Deinitialize()
40 Вызывает ValidateTrackedMappingContextsAreUnregistered()
```

<a id="sym-185731"></a>

## UEnhancedInputLocalPlayerSubsystem::PlayerControllerChanged

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 43 · function

```
void UEnhancedInputLocalPlayerSubsystem::PlayerControllerChanged(APlayerController * NewPlayerController)
```

AST · строки 43–71

```
45 Вызывает Super::PlayerControllerChanged(NewPlayerController)
47 Если (GetDefault<UEnhancedInputDeveloperSettings>()->bEnableUserSettings)
49   Вызывает InitalizeUserSettings()
52 Если (UE::Input::EnableDefaultMappingContexts)
55   Перебор — for (const FDefaultContextSetting& DefaultMapping : GetDefault<UEnhancedInputDeveloperSettings>()->DefaultMappingContexts)
57     Если (const UInputMappingContext* IMC = DefaultMapping.InputMappingContext.LoadSynchronous())
59       Если (DefaultMapping.bAddImmediately)
61         Вызывает AddMappingContext(IMC, DefaultMapping.Priority)
64       Если (DefaultMapping.bRegisterWithUserSettings && UserSettings)
66         Вызывает UserSettings->RegisterInputMappingContext(IMC)
```

<a id="sym-185732"></a>

## UEnhancedInputLocalPlayerSubsystem::GetPlayerInput

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 73 · function

```
UEnhancedPlayerInput * UEnhancedInputLocalPlayerSubsystem::GetPlayerInput() const
```

AST · строки 73–84

```
75 Если (ULocalPlayer* LP = GetLocalPlayer())
77   Если (APlayerController* PlayerController = LP->GetPlayerController(GetWorld()))
79     Возвращает Cast<UEnhancedPlayerInput>(PlayerController->PlayerInput)
83 Возвращает nullptr
```

<a id="sym-185733"></a>

## UEnhancedInputLocalPlayerSubsystem::GetUserSettings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 86 · function

```
UEnhancedInputUserSettings * UEnhancedInputLocalPlayerSubsystem::GetUserSettings() const
```

AST · строки 86–89

```
88 Возвращает UserSettings
```

<a id="sym-185734"></a>

## UEnhancedInputLocalPlayerSubsystem::InitalizeUserSettings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 91 · function

```
void UEnhancedInputLocalPlayerSubsystem::InitalizeUserSettings()
```

AST · строки 91–133

```
93 Объявляет — ULocalPlayer* LP = GetLocalPlayer();
95 Если (!LP)
97   Вызывает UE_LOGF(LogEnhancedInput, Error, "Failed to initialize user settings, there is no valid local player!")
98   Завершает вызов без значения
103 Если (UserSettings)
105   Вызывает UserSettings->Initialize(LP)
106   Завершает вызов без значения
109 Если (!GetDefault<UEnhancedInputDeveloperSettings>()->bEnableUserSettings)
111   Вызывает UE_LOGF(LogEnhancedInput, Verbose, "bEnableUserSettings is set to false, skipping creation of UEnhancedInputUserSettings!")
112   Завершает вызов без значения
116 Если (!GetPlayerInput())
118   Вызывает UE_LOGF(LogEnhancedInput, Warning, "UEnhancedInputLocalPlayerSubsystem for Local Player '%ls' does not have a valid PlayerInput object. Failed to load user settings.", *GetNameSafe(LP))
119   Завершает вызов без значения
122 Записывает в UserSettings значение UEnhancedInputUserSettings::LoadOrCreateSettings(LP)
125 Если (ensure(UserSettings))
127   Вызывает BindUserSettingDelegates()
129   Вызывает OnPostUserSettingsInitialized.Broadcast(UserSettings)
131   Вызывает UE_LOGF(LogEnhancedInput, Log, "Enhanced Input local player subsystem has initialized the user settings!")
```

<a id="sym-185735"></a>

## UEnhancedInputLocalPlayerSubsystem::ControlMappingsRebuiltThisFrame

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 135 · function

```
void UEnhancedInputLocalPlayerSubsystem::ControlMappingsRebuiltThisFrame()
```

Передаёт управление ControlMappingsRebuiltDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает ControlMappingsRebuiltDelegate.Broadcast()
```

<a id="sym-185736"></a>

## UEnhancedInputLocalPlayerSubsystem::AddMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 140 · function

```
void UEnhancedInputLocalPlayerSubsystem::AddMappingContext(const UInputMappingContext * MappingContext,int32 Priority,const FModifyContextOptions & Options)
```

AST · строки 140–145

```
142 Вызывает IEnhancedInputSubsystemInterface::AddMappingContext(MappingContext, Priority, Options)
144 Вызывает OnMappingContextAdded.Broadcast(MappingContext)
```

<a id="sym-185737"></a>

## UEnhancedInputLocalPlayerSubsystem::RemoveMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 147 · function

```
void UEnhancedInputLocalPlayerSubsystem::RemoveMappingContext(const UInputMappingContext * MappingContext,const FModifyContextOptions & Options)
```

AST · строки 147–152

```
149 Вызывает IEnhancedInputSubsystemInterface::RemoveMappingContext(MappingContext, Options)
151 Вызывает OnMappingContextRemoved.Broadcast(MappingContext)
```

<a id="sym-185738"></a>

## UEnhancedInputWorldSubsystem::ShouldCreateSubsystem

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 160 · function

```
bool UEnhancedInputWorldSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 160–175

```
162 Если (!Super::ShouldCreateSubsystem(Outer) || !FSlateApplication::IsInitialized())
164   Возвращает false
168 Объявляет — const bool bShouldCreate = GetDefault<UEnhancedInputDeveloperSettings>()->bEnableWorldSubsystem;
169 Если (!bShouldCreate)
171   Вызывает UE_LOGF(LogWorldSubsystemInput, Verbose, "UEnhancedInputDeveloperSettings::bEnableWorldSubsystem is false, the world subsystem will not be created!")
174 Возвращает bShouldCreate
```

<a id="sym-185739"></a>

## UEnhancedInputWorldSubsystem::Initialize

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 177 · function

```
void UEnhancedInputWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 177–203

```
179 Вызывает Super::Initialize(Collection)
181 Объявляет — UClass* PlayerInputClass = nullptr;
182 Если (TSoftClassPtr<UEnhancedPlayerInput> DefaultWorldClass = GetDefault<UEnhancedInputDeveloperSettings>()->DefaultWorldInputClass)
184   Записывает в PlayerInputClass значение DefaultWorldClass.Get()
186 Иначе
188   Записывает в PlayerInputClass значение UEnhancedPlayerInput::StaticClass()
191 Записывает в PlayerInput значение NewObject<UEnhancedPlayerInput>(this, PlayerInputClass, TEXT("EIWorldSubsystem_PlayerInput0"))
192 Вызывает ensureMsgf(PlayerInput, TEXT("UEnhancedInputWorldSubsystem::Initialize failed to create PlayerInput! This subsystem will not tick!"))
194 Если (ensure(FSlateApplication::IsInitialized()))
196   Записывает в InputPreprocessor значение MakeShared<FEnhancedInputWorldProcessor>()
197   Вызывает FSlateApplication::Get().RegisterInputPreProcessor(InputPreprocessor)
201 Вызывает AddDefaultMappingContexts()
202 Вызывает RequestRebuildControlMappings()
```

<a id="sym-185740"></a>

## UEnhancedInputWorldSubsystem::Deinitialize

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 205 · function

```
void UEnhancedInputWorldSubsystem::Deinitialize()
```

AST · строки 205–221

```
207 Вызывает Super::Deinitialize()
209 Если (FSlateApplication::IsInitialized())
211   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(InputPreprocessor)
214 Вызывает ValidateTrackedMappingContextsAreUnregistered()
216 Вызывает InputPreprocessor.Reset()
217 Вызывает CurrentInputStack.Empty()
218 Записывает в PlayerInput значение nullptr
220 Вызывает RemoveDefaultMappingContexts()
```

<a id="sym-185741"></a>

## UEnhancedInputWorldSubsystem::DoesSupportWorldType

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 223 · function

```
bool UEnhancedInputWorldSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

AST · строки 223–227

```
226 Возвращает WorldType == EWorldType::Game || WorldType == EWorldType::PIE
```

<a id="sym-185742"></a>

## UEnhancedInputWorldSubsystem::TickPlayerInput

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 229 · function

```
void UEnhancedInputWorldSubsystem::TickPlayerInput(float DeltaTime)
```

AST · строки 229–255

```
231 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UEnhancedInputWorldSubsystem::TickPlayerInput)
233 Объявляет — static TArray<UInputComponent*> InputStack;
234 Вызывает InputStack.Reset()
238 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UEnhancedInputWorldSubsystem::TickPlayerInput::BuildInputStack)
239 Цикл — for (int32 i = 0; i < CurrentInputStack.Num(); ++i)
241   Если (UInputComponent* IC = CurrentInputStack[i].Get())
243     Вызывает InputStack.Push(IC)
245   Иначе
247     Вызывает CurrentInputStack.RemoveAt(i--)
253 Вызывает PlayerInput->Tick(DeltaTime)
254 Вызывает PlayerInput->ProcessInputStack(InputStack, DeltaTime, GetWorld()->IsPaused())
```

<a id="sym-185743"></a>

## UEnhancedInputWorldSubsystem::AddActorInputComponent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 257 · function

```
void UEnhancedInputWorldSubsystem::AddActorInputComponent(AActor * Actor)
```

AST · строки 257–290

```
259 Если (Actor)
261   Если (TObjectPtr<UInputComponent> InInputComponent = Actor->InputComponent)
263     Объявляет — bool bPushed = false;
264     Вызывает CurrentInputStack.RemoveSingle(InInputComponent)
265     Цикл — for (int32 Index = CurrentInputStack.Num() - 1; Index >= 0; --Index)
267       Объявляет — UInputComponent* IC = CurrentInputStack[Index].Get();
268       Если (IC == nullptr)
270         Вызывает CurrentInputStack.RemoveAt(Index)
272       Иначе
272         Если (IC->Priority <= InInputComponent->Priority)
274           Вызывает CurrentInputStack.Insert(InInputComponent, Index + 1)
275           Записывает в bPushed значение true
276           Выходит из ближайшего цикла или switch — break;
279     Если (!bPushed)
281       Вызывает CurrentInputStack.Insert(InInputComponent, 0)
282       Вызывает RequestRebuildControlMappings()
285   Иначе
287     Вызывает UE_LOGF(LogWorldSubsystemInput, Error, "Attempted to push a null Input Component to the Enhanced Input World Subsystem!")
```

<a id="sym-185744"></a>

## UEnhancedInputWorldSubsystem::RemoveActorInputComponent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 292 · function

```
bool UEnhancedInputWorldSubsystem::RemoveActorInputComponent(AActor * Actor)
```

AST · строки 292–307

```
294 Если (Actor)
296   Если (TObjectPtr<UInputComponent> InInputComponent = Actor->InputComponent)
298     Если (CurrentInputStack.RemoveSingle(InInputComponent) > 0)
300       Вызывает InInputComponent->ClearBindingValues()
301       Вызывает RequestRebuildControlMappings()
302       Возвращает true
306 Возвращает false
```

<a id="sym-185745"></a>

## UEnhancedInputWorldSubsystem::InputKey

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 309 · function

```
bool UEnhancedInputWorldSubsystem::InputKey(const FInputKeyEventArgs & Params)
```

AST · строки 309–319

```
311 Если (PlayerInput)
313   Вызывает UE_LOGF(LogWorldSubsystemInput, VeryVerbose, "EI %ls World Subsystem InputKey : [%ls]", LexToString(GetWorld()->WorldType), *Params.Key.ToString())
314   Возвращает PlayerInput->InputKey(Params)
317 Вызывает ensureAlwaysMsgf(false, TEXT("Attempting to input a key to the EnhancedInputWorldSubsystem, but there is no Player Input!"))
318 Возвращает false
```

<a id="sym-185746"></a>

## UEnhancedInputWorldSubsystem::AddDefaultMappingContexts

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 321 · function

```
void UEnhancedInputWorldSubsystem::AddDefaultMappingContexts()
```

AST · строки 321–348

```
323 Если (GetDefault<UEnhancedInputDeveloperSettings>()->bEnableDefaultMappingContexts)
325   Перебор — for (const FDefaultContextSetting& ContextSetting : GetDefault<UEnhancedInputDeveloperSettings>()->DefaultWorldSubsystemMappingContexts)
327     Если (const UInputMappingContext* IMC = ContextSetting.InputMappingContext.LoadSynchronous())
329       Если (ContextSetting.bAddImmediately)
331         Если (!HasMappingContext(IMC))
333           Объявляет — FModifyContextOptions Opts = {};
334           Записывает в Opts.bNotifyUserSettings значение ContextSetting.bRegisterWithUserSettings
335           Вызывает AddMappingContext(IMC, ContextSetting.Priority, Opts)
338       Иначе
338         Если (ContextSetting.bRegisterWithUserSettings)
340           Если (UEnhancedInputUserSettings* Settings = GetUserSettings())
342             Вызывает Settings->RegisterInputMappingContext(IMC)
```

<a id="sym-185747"></a>

## UEnhancedInputWorldSubsystem::RemoveDefaultMappingContexts

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 350 · function

```
void UEnhancedInputWorldSubsystem::RemoveDefaultMappingContexts()
```

AST · строки 350–364

```
352 Если (GetDefault<UEnhancedInputDeveloperSettings>()->bEnableDefaultMappingContexts)
354   Перебор — for (const FDefaultContextSetting& ContextSetting : GetDefault<UEnhancedInputDeveloperSettings>()->DefaultWorldSubsystemMappingContexts)
356     Если (const UInputMappingContext* IMC = ContextSetting.InputMappingContext.LoadSynchronous())
358       Объявляет — FModifyContextOptions Opts = {};
359       Записывает в Opts.bNotifyUserSettings значение ContextSetting.bRegisterWithUserSettings
360       Вызывает RemoveMappingContext(IMC, Opts)
```

<a id="sym-185748"></a>

## UEnhancedInputWorldSubsystem::GetPlayerInput

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 366 · function

```
UEnhancedPlayerInput * UEnhancedInputWorldSubsystem::GetPlayerInput() const
```

AST · строки 366–369

```
368 Возвращает PlayerInput
```

<a id="sym-185749"></a>

## UEnhancedInputWorldSubsystem::ShowDebugInfo

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputSubsystems.cpp, строка 371 · function

```
void UEnhancedInputWorldSubsystem::ShowDebugInfo(UCanvas * Canvas)
```

AST · строки 371–392

```
373 Если (!Canvas)
375   Завершает вызов без значения
378 Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
380 Объявляет — UEnhancedPlayerInput* WorldSubsystemPlayerInput = GetPlayerInput();
381 Если (!WorldSubsystemPlayerInput)
383   Вызывает DisplayDebugManager.SetDrawColor(FColor::Orange)
384   Вызывает DisplayDebugManager.DrawString(TEXT("This player does not support Enhanced Input."))
385   Завершает вызов без значения
388 Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
389 Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("World Subsystem from %s"), LexToString(GetWorld()->WorldType)))
391 Вызывает ShowMappingContextDebugInfo(Canvas, WorldSubsystemPlayerInput)
```

<a id="sym-185750"></a>

## FEnhancedInputWorldProcessor::Tick

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputWorldProcessor.cpp, строка 10 · function

```
void FEnhancedInputWorldProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

Передаёт управление ProcessAccumulatedPointerInput с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает ProcessAccumulatedPointerInput(DeltaTime)
```

<a id="sym-185751"></a>

## FEnhancedInputWorldProcessor::HandleKeyDownEvent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputWorldProcessor.cpp, строка 15 · function

```
bool FEnhancedInputWorldProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 15–29

```
17 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( InKeyEvent.GetKey(), IE_Pressed, 1.0f, InKeyEvent.GetKey().IsAnalog() ? 1 : 0, InKeyEvent.GetInputDeviceId());
24 Записывает в Params.DeltaTime значение SlateApp.GetDeltaTime()
26 Вызывает InputKeyToSubsystem(Params)
28 Возвращает IInputProcessor::HandleKeyDownEvent(SlateApp, InKeyEvent)
```

<a id="sym-185752"></a>

## FEnhancedInputWorldProcessor::HandleKeyUpEvent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputWorldProcessor.cpp, строка 31 · function

```
bool FEnhancedInputWorldProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 31–44

```
33 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( InKeyEvent.GetKey(), IE_Released, 0.0f, InKeyEvent.GetKey().IsAnalog() ? 1 : 0, InKeyEvent.GetInputDeviceId());
40 Записывает в Params.DeltaTime значение SlateApp.GetDeltaTime()
42 Вызывает InputKeyToSubsystem(Params)
43 Возвращает IInputProcessor::HandleKeyUpEvent(SlateApp, InKeyEvent)
```

<a id="sym-185753"></a>

## FEnhancedInputWorldProcessor::HandleAnalogInputEvent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputWorldProcessor.cpp, строка 46 · function

```
bool FEnhancedInputWorldProcessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

AST · строки 46–59

```
48 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( InAnalogInputEvent.GetKey(), IE_Pressed, InAnalogInputEvent.GetAnalogValue(), 1, InAnalogInputEvent.GetInputDeviceId());
55 Записывает в Params.DeltaTime значение SlateApp.GetDeltaTime()
57 Вызывает InputKeyToSubsystem(Params)
58 Возвращает IInputProcessor::HandleAnalogInputEvent(SlateApp, InAnalogInputEvent)
```

<a id="sym-185754"></a>

## FEnhancedInputWorldProcessor::HandleMouseMoveEvent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputWorldProcessor.cpp, строка 61 · function

```
bool FEnhancedInputWorldProcessor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 61–66

```
63 Вызывает UpdateCachedPointerPosition(MouseEvent)
65 Возвращает IInputProcessor::HandleMouseMoveEvent(SlateApp, MouseEvent)
```

<a id="sym-185755"></a>

## FEnhancedInputWorldProcessor::HandleMouseButtonDownEvent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputWorldProcessor.cpp, строка 68 · function

```
bool FEnhancedInputWorldProcessor::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 68–82

```
70 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( MouseEvent.GetEffectingButton(), IE_Pressed, 1.0f, 0, MouseEvent.GetInputDeviceId(), MouseEvent.IsTouchEvent());
78 Записывает в Params.DeltaTime значение SlateApp.GetDeltaTime()
80 Вызывает InputKeyToSubsystem(Params)
81 Возвращает IInputProcessor::HandleMouseButtonDownEvent(SlateApp, MouseEvent)
```

<a id="sym-185756"></a>

## FEnhancedInputWorldProcessor::HandleMouseButtonUpEvent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputWorldProcessor.cpp, строка 84 · function

```
bool FEnhancedInputWorldProcessor::HandleMouseButtonUpEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 84–98

```
86 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( MouseEvent.GetEffectingButton(), IE_Released, 0.0f, 0, MouseEvent.GetInputDeviceId(), MouseEvent.IsTouchEvent());
94 Записывает в Params.DeltaTime значение SlateApp.GetDeltaTime()
96 Вызывает InputKeyToSubsystem(Params)
97 Возвращает IInputProcessor::HandleMouseButtonUpEvent(SlateApp, MouseEvent)
```

<a id="sym-185757"></a>

## FEnhancedInputWorldProcessor::HandleMouseButtonDoubleClickEvent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputWorldProcessor.cpp, строка 100 · function

```
bool FEnhancedInputWorldProcessor::HandleMouseButtonDoubleClickEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 100–114

```
102 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( MouseEvent.GetEffectingButton(), IE_DoubleClick, 1.0f, 0, MouseEvent.GetInputDeviceId(), MouseEvent.IsTouchEvent());
110 Записывает в Params.DeltaTime значение SlateApp.GetDeltaTime()
112 Вызывает InputKeyToSubsystem(Params)
113 Возвращает IInputProcessor::HandleMouseButtonDoubleClickEvent(SlateApp, MouseEvent)
```

<a id="sym-185758"></a>

## FEnhancedInputWorldProcessor::HandleMouseWheelOrGestureEvent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputWorldProcessor.cpp, строка 116 · function

```
bool FEnhancedInputWorldProcessor::HandleMouseWheelOrGestureEvent(FSlateApplication & SlateApp,const FPointerEvent & InWheelEvent,const FPointerEvent * InGestureEvent)
```

AST · строки 116–155

```
118 Объявляет — const FKey MouseWheelKey = InWheelEvent.GetWheelDelta() < 0 ? EKeys::MouseScrollDown : EKeys::MouseScrollUp;
123 Объявляет — FInputKeyEventArgs PressedParams = FInputKeyEventArgs::CreateSimulated( MouseWheelKey, IE_Pressed, 1.0f, 0, InWheelEvent.GetInputDeviceId(), InWheelEvent.IsTouchEvent());
131 Записывает в PressedParams.DeltaTime значение SlateApp.GetDeltaTime()
133 Объявляет — FInputKeyEventArgs ReleasedParams = PressedParams;
134 Записывает в ReleasedParams.Event значение IE_Released
136 Вызывает InputKeyToSubsystem(PressedParams)
137 Вызывает InputKeyToSubsystem(ReleasedParams)
141 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( EKeys::MouseWheelAxis, IE_Axis, InWheelEvent.GetWheelDelta(), 1, InWheelEvent.GetInputDeviceId(), InWheelEvent.IsTouchEvent());
149 Записывает в Params.DeltaTime значение SlateApp.GetDeltaTime()
151 Вызывает InputKeyToSubsystem(Params)
154 Возвращает IInputProcessor::HandleMouseWheelOrGestureEvent(SlateApp, InWheelEvent, InGestureEvent)
```

<a id="sym-185759"></a>

## FEnhancedInputWorldProcessor::UpdateCachedPointerPosition

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputWorldProcessor.cpp, строка 157 · function

```
void FEnhancedInputWorldProcessor::UpdateCachedPointerPosition(const FPointerEvent & MouseEvent)
```

AST · строки 157–163

```
159 Записывает в CachedCursorDelta значение MouseEvent.GetCursorDelta()
161 Операция — ++NumCursorSamplesThisFrame.X
162 Операция — ++NumCursorSamplesThisFrame.Y
```

<a id="sym-185760"></a>

## FEnhancedInputWorldProcessor::ProcessAccumulatedPointerInput

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputWorldProcessor.cpp, строка 165 · function

```
void FEnhancedInputWorldProcessor::ProcessAccumulatedPointerInput(float DeltaTime)
```

AST · строки 165–197

```
169 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( EKeys::MouseX, IE_Axis, CachedCursorDelta.X, NumCursorSamplesThisFrame.X, IPlatformInputDeviceMapper::Get().GetDefaultInputDevice());
176 Записывает в Params.DeltaTime значение DeltaTime
178 Вызывает InputKeyToSubsystem(Params)
183 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( EKeys::MouseY, IE_Axis, CachedCursorDelta.Y, NumCursorSamplesThisFrame.Y, IPlatformInputDeviceMapper::Get().GetDefaultInputDevice());
190 Записывает в Params.DeltaTime значение DeltaTime
192 Вызывает InputKeyToSubsystem(Params)
195 Записывает в NumCursorSamplesThisFrame значение FIntPoint::ZeroValue
196 Записывает в CachedCursorDelta значение FVector2D::ZeroVector
```

<a id="sym-185761"></a>

## FEnhancedInputWorldProcessor::InputKeyToSubsystem

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedInputWorldProcessor.cpp, строка 200 · function

```
bool FEnhancedInputWorldProcessor::InputKeyToSubsystem(const FInputKeyEventArgs & Params)
```

AST · строки 200–214

```
202 Объявляет — bool bRes = false;
204 Если (GetDefault<UEnhancedInputDeveloperSettings>()->bEnableWorldSubsystem)
207   Цикл — for (TObjectIterator<UEnhancedInputWorldSubsystem> It; It; ++It)
209     Обновляет bRes операцией |= с (*It)->InputKey(Params)
213 Возвращает bRes
```

<a id="sym-185762"></a>

## UE::Input::IsKeyValidForAnyKey

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 53 · function

```
bool UE::Input::IsKeyValidForAnyKey(const FKey & Key)
```

AST · строки 53–56

```
55 Возвращает !Key.IsAnalog() && (Key.IsDigital() || Key.IsButtonAxis())
```

<a id="sym-185763"></a>

## UE::Input::IsAnyKeyStateConsideredPressed

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 58 · function

```
bool UE::Input::IsAnyKeyStateConsideredPressed(const FKey & Key,const FKeyState & State)
```

AST · строки 58–69

```
60 Если (!IsKeyValidForAnyKey(Key))
62   Возвращает false
65 Объявляет — const bool bHasAnyPressedEvents = State.EventCounts[IE_Pressed].Num() > 0 || State.EventAccumulator[IE_Pressed].Num() > 0;
68 Возвращает bHasAnyPressedEvents || (Key.IsButtonAxis() && State.RawValue.Size() > 0.0)
```

<a id="sym-185764"></a>

## UE::Input::IsAnyKeyStateConsideredReleased

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 71 · function

```
bool UE::Input::IsAnyKeyStateConsideredReleased(const FKey & Key,const FKeyState & State)
```

AST · строки 71–82

```
73 Если (!IsKeyValidForAnyKey(Key))
75   Возвращает false
78 Объявляет — const bool bHasAnyReleasedEvents = State.EventCounts[IE_Released].Num() > 0 || State.EventAccumulator[IE_Released].Num() > 0;
81 Возвращает bHasAnyReleasedEvents || (Key.IsButtonAxis() && State.RawValue.IsNearlyZero())
```

<a id="sym-185765"></a>

## UEnhancedPlayerInput::UEnhancedPlayerInput

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 90 · function

```
UEnhancedPlayerInput::UEnhancedPlayerInput()
```

AST · строки 90–106

```
91 Инициализирует — : Super() , bIsFlushingInputThisFrame(false) , CurrentlyInUseAnyKeySubstitute(NAME_None)
97 Если (HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
99   Завершает вызов без значения
102 Объявляет — const UEnhancedInputDeveloperSettings* Settings = GetDefault<UEnhancedInputDeveloperSettings>();
103 Вызывает check(Settings)
105 Записывает в CurrentInputMode значение Settings->DefaultInputMode
```

<a id="sym-185766"></a>

## UEnhancedPlayerInput::GetTriggerStateChangeEvent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 120 · function

```
ETriggerEventInternal UEnhancedPlayerInput::GetTriggerStateChangeEvent(ETriggerState LastTriggerState,ETriggerState NewTriggerState) const
```

AST · строки 120–176

```
133 Выбор ветви — switch (LastTriggerState)
135   Ветка ETriggerState::None
136     Если (NewTriggerState == ETriggerState::Ongoing)
138       Возвращает ETriggerEventInternal::Started
140     Иначе
140       Если (NewTriggerState == ETriggerState::Triggered)
142         Возвращает ETriggerEventInternal::StartedAndTriggered
144     Выходит из ближайшего цикла или switch — break;
145   Ветка ETriggerState::Ongoing
146     Если (NewTriggerState == ETriggerState::None)
148       Возвращает ETriggerEventInternal::Canceled
150     Иначе
150       Если (NewTriggerState == ETriggerState::Ongoing)
152         Возвращает ETriggerEventInternal::Ongoing
154       Иначе
154         Если (NewTriggerState == ETriggerState::Triggered)
156           Возвращает ETriggerEventInternal::Triggered
158     Выходит из ближайшего цикла или switch — break;
159   Ветка ETriggerState::Triggered
160     Если (NewTriggerState == ETriggerState::Triggered)
162       Возвращает ETriggerEventInternal::Triggered
164     Иначе
164       Если (NewTriggerState == ETriggerState::Ongoing)
166         Возвращает ETriggerEventInternal::Ongoing
168       Иначе
168         Если (NewTriggerState == ETriggerState::None)
170           Возвращает ETriggerEventInternal::Completed
172     Выходит из ближайшего цикла или switch — break;
175 Возвращает ETriggerEventInternal::None
```

<a id="sym-185767"></a>

## UEnhancedPlayerInput::ConvertInternalTriggerEvent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 178 · function

```
ETriggerEvent UEnhancedPlayerInput::ConvertInternalTriggerEvent(ETriggerEventInternal InternalEvent) const
```

AST · строки 178–197

```
180 Выбор ветви — switch (InternalEvent)
182   Ветка ETriggerEventInternal::None
183     Возвращает ETriggerEvent::None
184   Ветка ETriggerEventInternal::Started
185     Возвращает ETriggerEvent::Started
186   Ветка ETriggerEventInternal::Ongoing
187     Возвращает ETriggerEvent::Ongoing
188   Ветка ETriggerEventInternal::Canceled
189     Возвращает ETriggerEvent::Canceled
190   Ветка ETriggerEventInternal::StartedAndTriggered
191   Ветка ETriggerEventInternal::Triggered
192     Возвращает ETriggerEvent::Triggered
193   Ветка ETriggerEventInternal::Completed
194     Возвращает ETriggerEvent::Completed
196 Возвращает ETriggerEvent::None
```

<a id="sym-185768"></a>

## UEnhancedPlayerInput::ProcessActionMappingEvent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 206 · function

```
void UEnhancedPlayerInput::ProcessActionMappingEvent(TObjectPtr<const UInputAction> Action,float DeltaTime,bool bGamePaused,FInputActionValue RawKeyValue,EKeyEvent KeyEvent,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers,const bool bHasAlwaysTickTrigger)
```

AST · строки 206–282

```
216 Объявляет — FInputActionInstance& ActionData = FindOrAddActionEventData(Action);
219 Объявляет — FTriggerStateTracker TriggerStateTracker;
222 Объявляет — bool bResetActionData = !ActionsWithEventsThisTick.Contains(Action);
225 Если (KeyEvent != EKeyEvent::None || bHasAlwaysTickTrigger)
227   Если (bResetActionData)
229     Вызывает ActionsWithEventsThisTick.Add(Action)
230     Вызывает ActionData.Value.Reset()
234   Объявляет — EInputActionValueType ValueType = ActionData.Value.GetValueType();
235   Объявляет — FInputActionValue ModifiedValue = ApplyModifiers(Modifiers, FInputActionValue(ValueType, RawKeyValue.Get<FVector>()), DeltaTime);
239   Объявляет — ETriggerState CalcedState = TriggerStateTracker.EvaluateTriggers(this, Triggers, ModifiedValue, DeltaTime);
241   Вызывает TriggerStateTracker.SetStateForNoTriggers(ModifiedValue.IsNonZero() ? ETriggerState::Triggered : ETriggerState::None)
242   Вызывает TriggerStateTracker.SetMappingTriggerApplied(Triggers.Num() > 0)
244   Объявляет — const EInputActionAccumulationBehavior AccumulationBehavior = ActionData.GetSourceAction()->AccumulationBehavior;
247   Если (ModifiedValue.GetMagnitudeSq())
249     Объявляет — const int32 NumComponents = FMath::Max(1, int32(ValueType));
250     Объявляет — FVector Modified = ModifiedValue.Get<FVector>();
251     Объявляет — FVector Merged = ActionData.Value.Get<FVector>();
252     Цикл — for (int32 Component = 0; Component < NumComponents; ++Component)
254       Выбор ветви — switch (AccumulationBehavior)
258         Ветка EInputActionAccumulationBehavior::Cumulative
260           Обновляет Merged[Component] операцией += с Modified[Component]
262           Выходит из ближайшего цикла или switch — break;
265         Ветка EInputActionAccumulationBehavior::TakeHighestAbsoluteValue
266         Ветка default
268           Если (FMath::Abs(Modified[Component]) >= FMath::Abs(Merged[Component]))
270             Записывает в Merged[Component] значение Modified[Component]
273           Выходит из ближайшего цикла или switch — break;
276     Записывает в ActionData.Value значение FInputActionValue(ValueType, Merged)
281 Записывает в ActionData.TriggerStateTracker значение FMath::Max(ActionData.TriggerStateTracker, TriggerStateTracker)
```

<a id="sym-185769"></a>

## UEnhancedPlayerInput::InjectInputForAction

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 284 · function

```
void UEnhancedPlayerInput::InjectInputForAction(TObjectPtr<const UInputAction> Action,FInputActionValue RawValue,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

AST · строки 284–292

```
286 Объявляет — FInjectedInput Input;
287 Записывает в Input.RawValue значение RawValue
288 Записывает в Input.Modifiers значение Modifiers
289 Записывает в Input.Triggers значение Triggers
291 Вызывает InputsInjectedThisTick.FindOrAdd(Action).Injected.Emplace(MoveTemp(Input))
```

<a id="sym-185770"></a>

## UEnhancedPlayerInput::InputKey

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 294 · function

```
bool UEnhancedPlayerInput::InputKey(const FInputKeyEventArgs & Params)
```

AST · строки 294–328

```
296 Объявляет — const bool bResult = Super::InputKey(Params);
298 Если (Params.Event == IE_Pressed)
300   Если (Params.Key.IsButtonAxis())
302     Вызывает KeysPressedThisTick.FindOrAdd(Params.Key, FVector(Params.AmountDepressed, 0.0, 0.0))
304   Иначе
304     Если (UE::Input::bDetectSubTickTapsForNonAxisInputs && Params.Key.IsDigital())
306       Вызывает KeysPressedThisTick.FindOrAdd(Params.Key, FVector(1.0f, 0.0, 0.0))
309 Иначе
309   Если (Params.Event == IE_Released && UE::Input::bIgnoreHeldDigitalActionKeysOnFlush)
317     Перебор — for (FEnhancedActionKeyMapping& Mapping : EnhancedActionMappings)
319       Если (Mapping.bShouldBeIgnored && Mapping.Key == Params.Key)
321         Записывает в Mapping.bShouldBeIgnored значение false
322         Вызывает UE_LOGF(LogEnhancedInput, Verbose, "Key %ls is no longer ignored", *Mapping.Key.ToString())
327 Возвращает bResult
```

<a id="sym-185771"></a>

## UEnhancedPlayerInput::GetEffectiveTimeDilation

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 330 · function

```
float UEnhancedPlayerInput::GetEffectiveTimeDilation() const
```

AST · строки 330–344

```
332 Если (const APlayerController* PC = GetOuterAPlayerController())
334   Возвращает PC->GetActorTimeDilation()
336 Иначе
336   Если (const UWorld* World = GetWorld())
338     Если (const AWorldSettings* WorldSettings = World->GetWorldSettings())
340       Возвращает WorldSettings->GetEffectiveTimeDilation()
343 Возвращает 1.0f
```

<a id="sym-185772"></a>

## UEnhancedPlayerInput::GetCurrentInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 346 · function

```
FGameplayTagContainer & UEnhancedPlayerInput::GetCurrentInputMode()
```

Границы Ctags · строки 346–349

```
348 Возвращает CurrentInputMode
```

<a id="sym-185773"></a>

## UEnhancedPlayerInput::GetCurrentInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 351 · function

```
const FGameplayTagContainer & UEnhancedPlayerInput::GetCurrentInputMode() const
```

Границы Ctags · строки 351–354

```
353 Возвращает CurrentInputMode
```

<a id="sym-185774"></a>

## UEnhancedPlayerInput::GetUserSettingsSaveFileName

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 356 · function

```
FString UEnhancedPlayerInput::GetUserSettingsSaveFileName() const
```

AST · строки 356–363

```
362 Возвращает GetDefault<UEnhancedInputDeveloperSettings>()->InputSettingsSaveSlotName
```

<a id="sym-185775"></a>

## UEnhancedPlayerInput::GetEnhancedActionMappingsView

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 365 · function

```
TConstArrayView<const FEnhancedActionKeyMapping> UEnhancedPlayerInput::GetEnhancedActionMappingsView() const
```

AST · строки 365–368

```
367 Возвращает { EnhancedActionMappings }
```

<a id="sym-185776"></a>

## UEnhancedPlayerInput::SetCurrentInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 370 · function

```
void UEnhancedPlayerInput::SetCurrentInputMode(const FGameplayTagContainer & NewMode)
```

Выполняет присваивание CurrentInputMode из NewMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 370–373

```
372 Записывает в CurrentInputMode значение NewMode
```

<a id="sym-185777"></a>

## UEnhancedPlayerInput::EvaluateKeyMapState

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 375 · function

```
void UEnhancedPlayerInput::EvaluateKeyMapState(const float DeltaTime,const bool bGamePaused,OUT TArray<TPair<FKey,FKeyState * >> & KeysWithEvents)
```

AST · строки 375–420

```
377 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EnhPIS_KeyDownPrev)
379 Объявляет — const UEnhancedInputDeveloperSettings* Settings = GetDefault<UEnhancedInputDeveloperSettings>();
380 Объявляет — bool bWasAnyKeyDownLastFrame = false;
382 Вызывает KeyDownPrevious.Reset()
383 Вызывает KeyDownPrevious.Reserve(GetKeyStateMap().Num())
384 Перебор — for (TPair<FKey, FKeyState>& KeyPair : GetKeyStateMap())
386   Объявляет — const FKeyState& KeyState = KeyPair.Value;
388   Объявляет — bool bWasDown = KeyState.bDownPrevious || KeyState.EventCounts[IE_Pressed].Num() || KeyState.EventCounts[IE_Repeat].Num();
390   Обновляет bWasDown операцией |= с (KeyPair.Key.IsAnalog() || KeyPair.Key.IsButtonAxis()) && KeyState.RawValue.SizeSquared() != 0
397   Объявляет — const bool bKeyWasJustFlushed = bIsFlushingInputThisFrame && Settings->bSendTriggeredEventsWhenInputIsFlushed && !KeyState.Value.IsZero() && KeyState.RawValue.IsZero() && !KeyState.bDown;
404   Обновляет bWasDown операцией |= с bKeyWasJustFlushed
408   Если (UE::Input::IsAnyKeyStateConsideredPressed(KeyPair.Key, KeyState))
410     Обновляет bWasAnyKeyDownLastFrame операцией |= с bWasDown
413   Вызывает KeyDownPrevious.Emplace(KeyPair.Key, bWasDown)
416 Вызывает KeyDownPrevious.Emplace(EKeys::AnyKey, bWasAnyKeyDownLastFrame)
419 Вызывает Super::EvaluateKeyMapState(DeltaTime, bGamePaused, KeysWithEvents)
```

<a id="sym-185778"></a>

## UEnhancedPlayerInput::EvaluateInputDelegates

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 422 · function

```
void UEnhancedPlayerInput::EvaluateInputDelegates(const TArray<UInputComponent * > & InputComponentStack,const float DeltaTime,const bool bGamePaused,const TArray<TPair<FKey,FKeyState * >> & KeysWithEvents)
```

AST · строки 422–470

```
424 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EnhPIS_Main)
426 Вызывает Super::EvaluateInputDelegates(InputComponentStack, DeltaTime, bGamePaused, KeysWithEvents)
430 Объявляет — const UWorld* World = GetWorld();
433 Объявляет — float CurrentTime = World ? World->GetRealTimeSeconds() : LastFrameTime + (1.0f / 60.0f);
436 Перебор — for (TPair<TObjectPtr<const UInputAction>, FInputActionInstance>& ActionPair : ActionInstanceData)
438   Объявляет — FInputActionInstance& ActionData = ActionPair.Value;
439   Выбор ветви — switch (ActionData.TriggerEvent)
441     Ветка ETriggerEvent::None
442     Ветка ETriggerEvent::Canceled
443     Ветка ETriggerEvent::Completed
444       Записывает в ActionData.ElapsedProcessedTime значение 0.f
445       Выходит из ближайшего цикла или switch — break;
447   Если (ActionData.TriggerEvent != ETriggerEvent::Triggered)
449     Записывает в ActionData.ElapsedTriggeredTime значение 0.f
453   Записывает в ActionData.TriggerStateTracker значение FTriggerStateTracker()
458 Перебор — for (const UInputAction* IA : ActionsThatHaveBeenRemovedFromMappings)
460   Вызывает ActionInstanceData.Remove(IA)
464 Вызывает ActionsThatHaveBeenRemovedFromMappings.Reset()
466 Записывает в LastFrameTime значение CurrentTime
467 Вызывает KeysPressedThisTick.Reset()
468 Записывает в bIsFlushingInputThisFrame значение false
469 Вызывает ConsumedInputActions.Reset()
```

<a id="sym-185779"></a>

## UEnhancedPlayerInput::PrepareInputDelegatesForEvaluation

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 472 · function

```
void UEnhancedPlayerInput::PrepareInputDelegatesForEvaluation(const TArray<UInputComponent * > & InputComponentStack,const float DeltaTime,const bool bGamePaused,const TArray<TPair<FKey,FKeyState * >> & KeysWithEvents)
```

AST · строки 472–718

```
474 Вызывает Super::PrepareInputDelegatesForEvaluation(InputComponentStack, DeltaTime, bGamePaused, KeysWithEvents)
477 Вызывает ActionsWithEventsThisTick.Reset()
481 Объявляет — const UWorld* World = GetWorld();
484 Объявляет — float CurrentTime = World ? World->GetRealTimeSeconds() : LastFrameTime + (1.0f / 60.0f);
485 Записывает в RealTimeDeltaSeconds значение CurrentTime - LastFrameTime
488 Объявляет — const float Dilation = GetEffectiveTimeDilation();
489 Объявляет — const float NonDilatedDeltaTime = Dilation != 0.0f ? DeltaTime / Dilation : RealTimeDeltaSeconds;
492 Перебор — for (FEnhancedActionKeyMapping& Mapping : EnhancedActionMappings)
494   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EnhPIS_Devices)
496   Если (!Mapping.Action)
498     Переходит к следующей итерации — continue;
501   Объявляет — FKeyState* KeyState = nullptr;
504   Если (Mapping.Key == EKeys::AnyKey)
507     Перебор — for (TPair<FKey, FKeyState>& KeyStatePair : KeyStateMap)
510       Если (!UE::Input::IsKeyValidForAnyKey(KeyStatePair.Key))
512         Переходит к следующей итерации — continue;
516       Если (CurrentlyInUseAnyKeySubstitute == NAME_None && UE::Input::IsAnyKeyStateConsideredPressed(KeyStatePair.Key, KeyStatePair.Value))
518         Записывает в KeyState значение &KeyStatePair.Value
519         Записывает в CurrentlyInUseAnyKeySubstitute значение KeyStatePair.Key.GetFName()
520         Выходит из ближайшего цикла или switch — break;
524       Иначе
524         Если (KeyStatePair.Key.GetFName() == CurrentlyInUseAnyKeySubstitute)
528           Если (UE::Input::IsAnyKeyStateConsideredReleased(KeyStatePair.Key, KeyStatePair.Value))
530             Записывает в CurrentlyInUseAnyKeySubstitute значение NAME_None
533           Записывает в KeyState значение &KeyStatePair.Value
534           Выходит из ближайшего цикла или switch — break;
540   Иначе
540     Если (Mapping.Key.IsVirtual())
542       Записывает в KeyState значение GetKeyState(Mapping.Key.GetVirtualKey())
544     Иначе
546       Записывает в KeyState значение GetKeyState(Mapping.Key)
549   Объявляет — FVector RawKeyValue = KeyState ? KeyState->RawValue : FVector::ZeroVector;
559   Если (UE::Input::bCorrectTouchBoolActionKeys && KeyState && Mapping.Key.IsTouch())
563     Если (Mapping.Action->ValueType == EInputActionValueType::Boolean)
565       Записывает в RawKeyValue.X значение KeyState->bDown
566       Записывает в RawKeyValue.Y значение 0.0f
568     Иначе
568       Если (!KeyState->bDown)
570         Записывает в RawKeyValue значение FVector::ZeroVector
578   Если (Mapping.bShouldBeIgnored && KeyState)
580     Если (KeyState->bDown || KeyState->bWasJustFlushed)
582       Переходит к следующей итерации — continue;
584     Иначе
586       Записывает в Mapping.bShouldBeIgnored значение false
587       Вызывает UE_LOGF(LogEnhancedInput, Verbose, "Key %ls is no longer ignored", *Mapping.Key.ToString())
592   Объявляет — bool bDownLastTick = KeyDownPrevious.FindRef(Mapping.Key.GetVirtualKey());
594   Объявляет — bool bKeyIsDown = KeyState && (KeyState->bDown || KeyState->EventCounts[IE_Pressed].Num() || KeyState->EventCounts[IE_Repeat].Num());
596   Обновляет bKeyIsDown операцией |= с (Mapping.Key.IsAnalog() || Mapping.Key.IsButtonAxis()) && RawKeyValue.SizeSquared() > 0
598   Объявляет — const bool bKeyIsReleased = !bKeyIsDown && bDownLastTick;
599   Объявляет — const bool bKeyIsHeld = bKeyIsDown && bDownLastTick;
601   Объявляет — const EKeyEvent KeyEvent = bKeyIsHeld ? EKeyEvent::Held : ((bKeyIsDown || bKeyIsReleased) ? EKeyEvent::Actuated : EKeyEvent::None);
603   Объявляет — const FVector* PressedThisTickValue = (Mapping.Key == EKeys::AnyKey) ? KeysPressedThisTick.Find(FKey(CurrentlyInUseAnyKeySubstitute)) : KeysPressedThisTick.Find(Mapping.Key);
609   Если (PressedThisTickValue && bKeyIsDown && KeyState->EventCounts[IE_Pressed].Num() && KeyState->EventCounts[IE_Released].Num() && RawKeyValue.IsZero())
611     Записывает в RawKeyValue значение *PressedThisTickValue
615   Вызывает ProcessActionMappingEvent(Mapping.Action, NonDilatedDeltaTime, bGamePaused, RawKeyValue, KeyEvent, Mapping.Modifiers, Mapping.Triggers, Mapping.bHasAlwaysTickTrigger)
620 Цикл — for (auto It = LastInjectedActions.CreateIterator(); It; ++It)
622   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EnhPIS_InjectedStrip)
623   Объявляет — TObjectPtr<const UInputAction> InjectedAction = *It;
625   Если (!InjectedAction)
627     Вызывает It.RemoveCurrent()
629   Иначе
629     Если (!InputsInjectedThisTick.Contains(InjectedAction))
632       Вызывает ProcessActionMappingEvent( InjectedAction, NonDilatedDeltaTime, bGamePaused, FInputActionValue(), EKeyEvent::Actuated, {}, {}, /* bHasAlwaysTickTrigger= */ false)
642       Вызывает It.RemoveCurrent()
647 Перебор — for (TPair<TObjectPtr<const UInputAction>, FInjectedInputArray>& InjectedPair : InputsInjectedThisTick)
649   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EnhPIS_Injected)
650   Объявляет — TObjectPtr<const UInputAction> InjectedAction = InjectedPair.Key;
651   Если (!InjectedAction)
653     Переходит к следующей итерации — continue;
657   Объявляет — bool bDownLastTick = false;
658   Вызывает LastInjectedActions.Emplace(InjectedAction, &bDownLastTick)
660   Объявляет — EKeyEvent KeyEvent = bDownLastTick ? EKeyEvent::Held : EKeyEvent::Actuated;
661   Перебор — for (FInjectedInput& InjectedInput : InjectedPair.Value.Injected)
664     Вызывает ProcessActionMappingEvent(InjectedAction, NonDilatedDeltaTime, bGamePaused, InjectedInput.RawValue, KeyEvent, InjectedInput.Modifiers, InjectedInput.Triggers)
667 Вызывает InputsInjectedThisTick.Reset()
671 Перебор — for (TPair<TObjectPtr<const UInputAction>, FInputActionInstance>& ActionPair : ActionInstanceData)
673   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EnhPIS_PostTick)
675   Объявляет — TObjectPtr<const UInputAction> Action = ActionPair.Key;
676   Объявляет — FInputActionInstance& ActionData = ActionPair.Value;
677   Объявляет — ETriggerState TriggerState = ETriggerState::None;
679   Если (ActionsWithEventsThisTick.Contains(Action))
682     Объявляет — FInputActionValue RawValue = ActionData.Value;
683     Записывает в ActionData.Value значение ApplyModifiers(ActionData.Modifiers, ActionData.Value, NonDilatedDeltaTime)
687     Если (ActionData.Value.Get<FVector>() != RawValue.Get<FVector>())
689       Вызывает ActionData.TriggerStateTracker.SetStateForNoTriggers(ActionData.Value.IsNonZero() ? ETriggerState::Triggered : ETriggerState::None)
692     Объявляет — ETriggerState PrevState = ActionData.TriggerStateTracker.GetState();
694     Записывает в TriggerState значение ActionData.TriggerStateTracker.EvaluateTriggers(this, ActionData.Triggers, ActionData.Value, NonDilatedDeltaTime)
695     Записывает в TriggerState значение ActionData.TriggerStateTracker.GetMappingTriggerApplied() ? FMath::Min(TriggerState, PrevState) : TriggerState
699     Если (bGamePaused && !Action->bTriggerWhenPaused)
701       Записывает в TriggerState значение ETriggerState::None
706   Записывает в ActionData.TriggerEventInternal значение GetTriggerStateChangeEvent(ActionData.LastTriggerState, TriggerState)
707   Записывает в ActionData.TriggerEvent значение ConvertInternalTriggerEvent(ActionData.TriggerEventInternal)
708   Записывает в ActionData.LastTriggerState значение TriggerState
710   Обновляет ActionData.ElapsedProcessedTime операцией += с TriggerState != ETriggerState::None ? NonDilatedDeltaTime : 0.f
711   Обновляет ActionData.ElapsedTriggeredTime операцией += с (ActionData.TriggerEvent == ETriggerEvent::Triggered) ? NonDilatedDeltaTime : 0.f
713   Если (TriggerState == ETriggerState::Triggered)
715     Записывает в ActionData.LastTriggeredWorldTime значение CurrentTime
```

<a id="sym-185780"></a>

## UEnhancedPlayerInput::EvaluateInputComponentDelegates

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 720 · function

```
bool UEnhancedPlayerInput::EvaluateInputComponentDelegates(UInputComponent * const InputComponent,const TArray<TPair<FKey,FKeyState * >> & KeysWithEvents,const float DeltaTime,const bool bGamePaused)
```

AST · строки 720–1006

```
722 Объявляет — bool bBlocksInput = false;
723 Объявляет — const bool bCheckConsumedKeys = IEnhancedInputSubsystemInterface::TrackingKeysForAllActionMappings();
725 Объявляет — static TArray<FKey> KeysToConsume;
726 Объявляет — static TArray<FKey> KeysToConsumeBeforeLegacy;
728 Ветка препроцессора — #if DEV_ONLY_KEY_BINDINGS_AVAILABLE
730   Объявляет — const bool bAlt = IsAltPressed(), bCtrl = IsCtrlPressed(), bShift = IsShiftPressed(), bCmd = IsCmdPressed();
734 Если (UEnhancedInputComponent* const IC = Cast<UEnhancedInputComponent>(InputComponent))
737   Объявляет — static TArray<TUniquePtr<FEnhancedInputActionEventBinding>> TriggeredDelegates;
738   Объявляет — const bool bShouldCheckForLegacyKeyConsumption = IC->ShouldCheckForLegacyKeyConsumption();
739   Перебор — for (const TUniquePtr<FEnhancedInputActionEventBinding>& Binding : IC->GetActionEventBindings())
742     Если (const FInputActionInstance* ActionData = FindActionInstanceData(Binding->GetAction()))
744       Объявляет — const FKeyConsumptionOptions* const ConsumptionData = KeyConsumptionData.Find(ActionData->GetSourceAction());
746       Если (bCheckConsumedKeys && bShouldCheckForLegacyKeyConsumption && (ActionData->LastTriggerState != ETriggerState::None || ActionData->TriggerEvent != ETriggerEvent::None))
749         Если (ConsumptionData)
751           Объявляет — bool bHasActiveConsumedKey = false;
752           Объявляет — bool bHasActiveUnconsumedKey = false;
754           Перебор — for (const FKey& KeyToConsume : ConsumptionData->KeysToConsume)
756             Вызывает KeysToConsume.AddUnique(KeyToConsume)
758             Если (FKeyState* KeyState = KeyStateMap.Find(KeyToConsume))
760               Если (KeyState->bDown || KeyState->bDownPrevious || KeyState->EventCounts[IE_Pressed].Num())
762                 Если (KeyState->bConsumed)
764                   Записывает в bHasActiveConsumedKey значение true
766                 Иначе
768                   Записывает в bHasActiveUnconsumedKey значение true
778           Если (bHasActiveConsumedKey && !bHasActiveUnconsumedKey)
780             Если (UE::Input::bEnableListenerConsumption)
782               Вызывает ConsumedInputActions.Add(Binding->GetAction())
784             Иначе
786               Переходит к следующей итерации — continue;
792       Объявляет — const ETriggerEvent BoundTriggerEvent = Binding->GetTriggerEvent();
794       Если (ActionData->TriggerEvent == BoundTriggerEvent || (BoundTriggerEvent == ETriggerEvent::Started && ActionData->TriggerEventInternal == ETriggerEventInternal::StartedAndTriggered))
799         Если (BoundTriggerEvent == ETriggerEvent::Started)
801           Вызывает TriggeredDelegates.EmplaceAt(0, Binding->Clone())
803         Иначе
805           Вызывает TriggeredDelegates.Emplace(Binding->Clone())
809         Если (BoundTriggerEvent == ETriggerEvent::Triggered)
811           Вызывает TriggeredActionsThisTick.Add(ActionData->GetSourceAction())
816       Если (ConsumptionData)
818         Если (static_cast<uint8>(ConsumptionData->EventsToCauseConsumption & ActionData->TriggerEvent) != 0)
821           Перебор — for (const FKey& KeyToConsume : ConsumptionData->KeysToConsume)
823             Если (FKeyState* KeyState = KeyStateMap.Find(KeyToConsume))
825               Вызывает KeysToConsumeBeforeLegacy.AddUnique(KeyToConsume)
834   Перебор — for (TUniquePtr<FEnhancedInputActionEventBinding>& Delegate : TriggeredDelegates)
836     Объявляет — TObjectPtr<const UInputAction> DelegateAction = Delegate->GetAction();
837     Объявляет — bool bCanTrigger = true;
840     Если (UE::Input::bEnableListenerConsumption && ConsumedInputActions.Contains(DelegateAction))
842       Вызывает UE_LOGF(LogEnhancedInput, Verbose, "Input action '%ls' was consumed by a higher priority input component listener. It will no longer fire", *DelegateAction->GetName())
843       Переходит к следующей итерации — continue;
846     Если (UE::Input::ShouldOnlyTriggerLastActionInChord)
850       Перебор — for (const UEnhancedPlayerInput::FDependentChordTracker& DepAction : DependentChordActions)
852         Если (DepAction.DependantAction && DepAction.DependantAction == DelegateAction)
854           Обновляет bCanTrigger операцией &= с !TriggeredActionsThisTick.Contains(DepAction.SourceAction)
855           Если (!bCanTrigger)
857             Вызывает UE_LOGF(LogEnhancedInput, Verbose, "'%ls' action was cancelled, its dependant on '%ls'", *DelegateAction->GetName(), *DepAction.SourceAction->GetName())
863     Если (bCanTrigger)
866       Если (FInputActionInstance* ActionData = const_cast<FInputActionInstance*>(FindActionInstanceData(DelegateAction)))
874         Если (ActionData->TriggerEventInternal == ETriggerEventInternal::StartedAndTriggered)
876           Объявляет — const ETriggerEvent OriginalEvent = ActionData->TriggerEvent;
877           Записывает в ActionData->TriggerEvent значение Delegate->GetTriggerEvent()
879           Вызывает Delegate->Execute(*ActionData)
881           Записывает в ActionData->TriggerEvent значение OriginalEvent
883         Иначе
885           Вызывает Delegate->Execute(*ActionData)
888         Ветка препроцессора — #if UE_PLAYER_INPUT_INCLUDE_DEBUG
889           Вызывает UE::Input::FPlayerInputDebugging::BroadcastPlayerInputDelegateExecuted( this, { .InputComponent = InputComponent, .ListeningObject = Delegate->GetUObject(), .ActionName = GetPathNameSafe(ActionData->GetSourceAction()), .InputValue = ActionData->GetValue().Get<FVector>(), })
902       Если (UE::Input::bEnableListenerConsumption && Delegate->ShouldConsume())
904         Вызывает ConsumedInputActions.Add(DelegateAction)
908   Вызывает TriggeredDelegates.Reset()
909   Вызывает TriggeredActionsThisTick.Reset()
912   Перебор — for (const FEnhancedInputActionValueBinding& Binding : IC->GetActionValueBindings())
914     Если (const UInputAction* Action = Binding.GetAction())
917       Если (const FInputActionInstance* ActionData = FindActionInstanceData(Action))
919         Записывает в Binding.CurrentValue значение ActionData->GetValue()
923       Иначе
925         Записывает в Binding.CurrentValue значение FInputActionValue(Action->ValueType, FVector::ZeroVector)
931   Ветка препроцессора — #if DEV_ONLY_KEY_BINDINGS_AVAILABLE
936     Объявляет — static TArray<TUniquePtr<FInputDebugKeyBinding>> TriggeredDebugDelegates;
937     Перебор — for (const TUniquePtr<FInputDebugKeyBinding>& KeyBinding : IC->GetDebugKeyBindings())
939       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EnhPIS_DebugKeys)
941       Вызывает ensureMsgf(KeyBinding->Chord.Key != EKeys::AnyKey, TEXT("Debug key bindings don't support 'any key'!"))
945       Если (KeyBinding->Chord.bAlt == bAlt && KeyBinding->Chord.bCtrl == bCtrl && KeyBinding->Chord.bShift == bShift && KeyBinding->Chord.bCmd == bCmd)
951         Если (!bGamePaused || KeyBinding->bExecuteWhenPaused)
953           Объявляет — FKeyState* KeyState = KeyStateMap.Find(KeyBinding->Chord.Key);
955           Если ((KeyState && KeyState->EventCounts[KeyBinding->KeyEvent].Num() > 0) || KeyBinding->Chord.Key.IsAnalog())
958             Вызывает TriggeredDebugDelegates.Add(KeyBinding->Clone())
965     Перебор — for (TUniquePtr<FInputDebugKeyBinding>& Delegate : TriggeredDebugDelegates)
967       Объявляет — const FKeyState* KeyState = GetKeyState(Delegate->Chord.Key);
969       Объявляет — FInputActionValue ActionValue(KeyState ? KeyState->RawValue : FVector::ZeroVector);
971       Вызывает Delegate->Execute(ActionValue)
973     Вызывает TriggeredDebugDelegates.Reset()
976   Записывает в bBlocksInput значение IC->bBlockInput
980 Цикл — for (int32 KeyIndex = 0; KeyIndex < KeysToConsumeBeforeLegacy.Num(); ++KeyIndex)
982   Если (FKeyState* KeyState = KeyStateMap.Find(KeysToConsumeBeforeLegacy[KeyIndex]))
984     Записывает в KeyState->bConsumed значение true
988 Объявляет — const bool bLegacyBlocksInput = Super::EvaluateInputComponentDelegates(InputComponent, KeysWithEvents, DeltaTime, bGamePaused);
990 Если (bCheckConsumedKeys && !bBlocksInput)
993   Цикл — for (int32 KeyIndex = 0; KeyIndex < KeysToConsume.Num(); ++KeyIndex)
995     Если (FKeyState* KeyState = KeyStateMap.Find(KeysToConsume[KeyIndex]))
997       Записывает в KeyState->bConsumed значение true
1002 Вызывает KeysToConsume.Reset()
1003 Вызывает KeysToConsumeBeforeLegacy.Reset()
1005 Возвращает bBlocksInput || bLegacyBlocksInput
```

<a id="sym-185781"></a>

## UEnhancedPlayerInput::EvaluateBlockedInputComponent

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 1008 · function

```
void UEnhancedPlayerInput::EvaluateBlockedInputComponent(UInputComponent * InputComponent)
```

AST · строки 1008–1019

```
1010 Вызывает Super::EvaluateBlockedInputComponent(InputComponent)
1012 Если (UEnhancedInputComponent* IC = Cast<UEnhancedInputComponent>(InputComponent))
1014   Перебор — for (const FEnhancedInputActionValueBinding& Binding : IC->GetActionValueBindings())
1016     Вызывает Binding.CurrentValue.Reset()
```

<a id="sym-185782"></a>

## UEnhancedPlayerInput::FlushPressedKeys

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 1021 · function

```
void UEnhancedPlayerInput::FlushPressedKeys()
```

AST · строки 1021–1066

```
1027 Если (UE::Input::bIgnoreHeldDigitalActionKeysOnFlush)
1029   Перебор — for (FEnhancedActionKeyMapping& Mapping : EnhancedActionMappings)
1035     Если (Mapping.Action && Mapping.Key.IsDigital())
1038       Объявляет — const FKeyState* KeyState = GetKeyState(Mapping.Key);
1039       Если (KeyState && (KeyState->bDown || KeyState->RawValue.SizeSquared() > 0))
1047         Объявляет — const bool bReleaseQueuedThisTick = !KeyState->EventCounts[IE_Released].IsEmpty() || !KeyState->EventAccumulator[IE_Released].IsEmpty();
1051         Если (bReleaseQueuedThisTick)
1053           Переходит к следующей итерации — continue;
1056         Записывает в Mapping.bShouldBeIgnored значение true
1057         Вызывает UE_LOGF(LogEnhancedInput, Verbose, "Key %ls mapped to Input Action %ls will be ignored until released", *Mapping.Key.ToString(), *GetNameSafe(Mapping.Action))
1063 Вызывает Super::FlushPressedKeys()
1065 Записывает в bIsFlushingInputThisFrame значение true
```

<a id="sym-185783"></a>

## UEnhancedPlayerInput::GetActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 1068 · function

```
FInputActionValue UEnhancedPlayerInput::GetActionValue(TObjectPtr<const UInputAction> ForAction) const
```

AST · строки 1068–1078

```
1070 Если (!ForAction)
1072   Вызывает UE_LOGF(LogEnhancedInput, Error, "[%hs] Attempting to get the value of an invalid Input action!", __func__)
1073   Возвращает FInputActionValue()
1076 Объявляет — const FInputActionInstance* ActionData = FindActionInstanceData(ForAction);
1077 Возвращает ActionData ? ActionData->GetValue() : FInputActionValue(ForAction->ValueType, FInputActionValue::Axis3D::ZeroVector)
```

<a id="sym-185784"></a>

## UEnhancedPlayerInput::AddMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 1080 · function

```
int32 UEnhancedPlayerInput::AddMapping(const FEnhancedActionKeyMapping & Mapping)
```

AST · строки 1080–1102

```
1083 Операция — ++EnhancedKeyBinds.FindOrAdd(Mapping.Key)
1086 Записывает в bKeyMapsBuilt значение false
1092 Цикл — for (int32 Index = 0; Index < EnhancedActionMappings.Num(); ++Index)
1094   Объявляет — const FEnhancedActionKeyMapping& ExistingMapping = EnhancedActionMappings[Index];
1095   Если (ExistingMapping.Equals(Mapping))
1097     Возвращает Index
1101 Возвращает EnhancedActionMappings.Add(Mapping)
```

<a id="sym-185785"></a>

## UEnhancedPlayerInput::ClearAllMappings

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 1104 · function

```
void UEnhancedPlayerInput::ClearAllMappings()
```

AST · строки 1104–1110

```
1106 Вызывает EnhancedActionMappings.Reset()
1107 Вызывает EnhancedKeyBinds.Reset()
1109 Записывает в bKeyMapsBuilt значение false
```

<a id="sym-185786"></a>

## UEnhancedPlayerInput::GatherActionEventDataForActionMap

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 1113 · function

```
void UEnhancedPlayerInput::GatherActionEventDataForActionMap(const T & ActionMap,TMap<TObjectPtr<const UInputAction>,FInputActionInstance> & FoundActionEventData) const
```

AST · строки 1113–1123

```
1115 Перебор — for (const typename T::ElementType& Pair : ActionMap)
1117   Объявляет — TObjectPtr<const UInputAction> Action = Pair.Key;
1118   Если (FInputActionInstance* ActionData = ActionInstanceData.Find(Action))
1120     Вызывает FoundActionEventData.Add(Action, *ActionData)
```

<a id="sym-185787"></a>

## UEnhancedPlayerInput::ConditionalBuildKeyMappings_Internal

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 1125 · function

```
void UEnhancedPlayerInput::ConditionalBuildKeyMappings_Internal() const
```

AST · строки 1125–1147

```
1127 Вызывает Super::ConditionalBuildKeyMappings_Internal()
1130 Цикл — for (auto Itr = ActionInstanceData.CreateIterator(); Itr; ++Itr)
1132   Объявляет — TObjectPtr<const UInputAction> Action = Itr.Key();
1134   Объявляет — auto HasActionMapping = [&Action](const FEnhancedActionKeyMapping& Mapping) { return Mapping.Action == Action; };
1136   Если (!LastInjectedActions.Contains(Action) && !InputsInjectedThisTick.Contains(Action) && // This will be empty for most calls, but could potentially contain data. //EngineDefinedActionMappings.ContainsByPredicate(HasActionMapping) && // TODO: EngineDefinedActionMappings are non-rebindable action/key pairings but we have our own systems to handle this... !EnhancedActionMappings.ContainsByPredicate(HasActionMapping) && !ActionsThatHaveBeenRemovedFromMappings.Contains(Action))
1142     Вызывает Itr.RemoveCurrent()
1146 Записывает в bKeyMapsBuilt значение true
```

<a id="sym-185788"></a>

## UEnhancedPlayerInput::ConditionalBuildKeyMappings_Internal::__anon5017460e0102

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 1134 · function

```
UEnhancedPlayerInput::ConditionalBuildKeyMappings_Internal::__anon5017460e0102(const FEnhancedActionKeyMapping& Mapping)
```

Лямбда AST · строки 1134–1134

```
1134 Захват лямбды — [&Action]
1134 Возвращает Mapping.Action == Action
```

<a id="sym-185789"></a>

## UEnhancedPlayerInput::ApplyModifiers

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 1149 · function

```
FInputActionValue UEnhancedPlayerInput::ApplyModifiers(const TArray<UInputModifier * > & Modifiers,FInputActionValue RawValue,float DeltaTime) const
```

AST · строки 1149–1163

```
1151 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EnhPIS_Modifiers)
1153 Объявляет — FInputActionValue ModifiedValue = RawValue;
1154 Перебор — for (UInputModifier* Modifier : Modifiers)
1156   Если (Modifier)
1159     Записывает в ModifiedValue значение FInputActionValue(RawValue.GetValueType(), Modifier->ModifyRaw(this, ModifiedValue, DeltaTime).Get<FInputActionValue::Axis3D>())
1162 Возвращает ModifiedValue
```

<a id="sym-185790"></a>

## UEnhancedPlayerInput::IsKeyHandledByAction

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 1165 · function

```
bool UEnhancedPlayerInput::IsKeyHandledByAction(FKey Key) const
```

AST · строки 1165–1169

```
1168 Возвращает EnhancedKeyBinds.Contains(Key) || Super::IsKeyHandledByAction(Key)
```

<a id="sym-185791"></a>

## UEnhancedPlayerInput::NotifyInputActionsUnmapped

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 1171 · function

```
void UEnhancedPlayerInput::NotifyInputActionsUnmapped(const TSet<const UInputAction * > & RemovedInputActions)
```

AST · строки 1171–1200

```
1173 Если (UE::Input::ReconcileRemovedMappingDelegates)
1180   Перебор — for (const UInputAction* Action : RemovedInputActions)
1182     Если (FInputActionInstance* ActionData = ActionInstanceData.Find(Action))
1184       Вызывает ActionData->Value.Reset()
1188   Записывает в ActionsThatHaveBeenRemovedFromMappings значение RemovedInputActions
1191 Иначе
1193   Перебор — for (const UInputAction* Action : RemovedInputActions)
1195     Вызывает ActionInstanceData.Remove(Action)
1198   Вызывает UE_LOGF(LogEnhancedInput, VeryVerbose, "[%hs] EnhancedInput.ReconcileRemovedMappingDelegates is false! Using the legacy behavior to remove action instance data. Canceled events will not be fired.", __func__)
```

<a id="sym-185792"></a>

## UEnhancedPlayerInput::FindOrAddActionEventData

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 1202 · function

```
FInputActionInstance & UEnhancedPlayerInput::FindOrAddActionEventData(TObjectPtr<const UInputAction> Action) const
```

Границы Ctags · строки 1202–1210

```
1204 Объявляет — FInputActionInstance* Instance = ActionInstanceData.Find(Action);
1205 Если (!Instance)
1207   Записывает в Instance значение &ActionInstanceData.Emplace(Action, FInputActionInstance(Action))
1209 Возвращает *Instance
```

<a id="sym-185793"></a>

## UEnhancedPlayerInput::InitializeMappingActionModifiers

Plugins/EnhancedInput/Source/EnhancedInput/Private/EnhancedPlayerInput.cpp, строка 1212 · function

```
void UEnhancedPlayerInput::InitializeMappingActionModifiers(const FEnhancedActionKeyMapping & Mapping)
```

AST · строки 1212–1220

```
1214 Если (Mapping.Action)
1217   Объявляет — FInputActionInstance& EventData = FindOrAddActionEventData(Mapping.Action);
1218   Записывает в EventData.Value значение ApplyModifiers(Mapping.Modifiers, EventData.Value, 0.f)
```

<a id="sym-185794"></a>

## FInputActionInstance::FInputActionInstance

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputAction.cpp, строка 24 · function

```
FInputActionInstance::FInputActionInstance(const UInputAction * InSourceAction)
```

AST · строки 24–49

```
25 Инициализирует — : SourceAction(InSourceAction)
27 Если (ensureMsgf(SourceAction != nullptr, TEXT("Trying to create an FInputActionInstance without a source action")))
29   Записывает в Value значение FInputActionValue(SourceAction->ValueType, FVector::ZeroVector)
31   Вызывает Triggers.Reserve(SourceAction->Triggers.Num())
32   Перебор — for (UInputTrigger* ToDuplicate : SourceAction->Triggers)
34     Если (ToDuplicate)
36       Вызывает Triggers.Add(DuplicateObject<UInputTrigger>(ToDuplicate, nullptr))
40   Перебор — for (UInputModifier* ToDuplicate : SourceAction->Modifiers)
42     Если (ToDuplicate)
44       Вызывает Modifiers.Add(DuplicateObject<UInputModifier>(ToDuplicate, nullptr))
```

<a id="sym-185795"></a>

## FInputActionInstance::GetValue

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputAction.cpp, строка 51 · function

```
FInputActionValue FInputActionInstance::GetValue() const
```

AST · строки 51–65

```
53 Если (UE::EnhancedInput::bAlwaysGetRealValueFromActionInstanceData)
55   Возвращает Value
61 Возвращает TriggerEvent == ETriggerEvent::Triggered ? Value : FInputActionValue(Value.GetValueType(), FInputActionValue::Axis3D::ZeroVector)
```

<a id="sym-185796"></a>

## FInputActionInstance::GetEvaluatedActionTriggerState

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputAction.cpp, строка 67 · function

```
ETriggerState FInputActionInstance::GetEvaluatedActionTriggerState() const
```

Возвращает результат TriggerStateTracker.GetState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает TriggerStateTracker.GetState()
```

<a id="sym-185797"></a>

## FTriggerStateTracker::EvaluateTriggers

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputAction.cpp, строка 73 · function

```
ETriggerState FTriggerStateTracker::EvaluateTriggers(const UEnhancedPlayerInput * PlayerInput,const TArray<UInputTrigger * > & Triggers,FInputActionValue ModifiedValue,float DeltaTime)
```

AST · строки 73–113

```
75 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EnhPIS_Triggers)
79 Перебор — for (UInputTrigger* Trigger : Triggers)
81   Если (!Trigger)
83     Переходит к следующей итерации — continue;
86   Записывает в bEvaluatedTriggers значение true
88   Объявляет — ETriggerState CurrentState = Trigger->UpdateState(PlayerInput, ModifiedValue, DeltaTime);
91   Записывает в Trigger->LastValue значение ModifiedValue
93   Выбор ветви — switch (Trigger->GetTriggerType())
95     Ветка ETriggerType::Explicit
96       Записывает в bFoundExplicit значение true
97       Обновляет bAnyExplictTriggered операцией |= с (CurrentState == ETriggerState::Triggered)
98       Обновляет bFoundActiveTrigger операцией |= с (CurrentState != ETriggerState::None)
99       Выходит из ближайшего цикла или switch — break;
100     Ветка ETriggerType::Implicit
101       Обновляет bAllImplicitsTriggered операцией &= с (CurrentState == ETriggerState::Triggered)
102       Обновляет bFoundActiveTrigger операцией |= с (CurrentState != ETriggerState::None)
103       Выходит из ближайшего цикла или switch — break;
104     Ветка ETriggerType::Blocker
106       Выходит из ближайшего цикла или switch — break;
109   Обновляет bBlocking операцией |= с Trigger->IsBlocking(CurrentState)
112 Возвращает GetState()
```

<a id="sym-185798"></a>

## FTriggerStateTracker::GetState

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputAction.cpp, строка 115 · function

```
ETriggerState FTriggerStateTracker::GetState() const
```

AST · строки 115–129

```
117 Если (!bEvaluatedTriggers)
119   Возвращает NoTriggerState
122 Если (bBlocking)
124   Возвращает ETriggerState::None
127 Объявляет — bool bTriggered = ((!bFoundExplicit || bAnyExplictTriggered) && bAllImplicitsTriggered);
128 Возвращает bTriggered ? ETriggerState::Triggered : (bFoundActiveTrigger ? ETriggerState::Ongoing : ETriggerState::None)
```

<a id="sym-185799"></a>

## FTriggerStateTracker::SetStateForNoTriggers

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputAction.cpp, строка 132 · function

```
void FTriggerStateTracker::SetStateForNoTriggers(ETriggerState State)
```

Выполняет присваивание NoTriggerState из State. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в NoTriggerState значение State
```

<a id="sym-185800"></a>

## UInputAction::PostEditChangeProperty

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputAction.cpp, строка 143 · function

```
void UInputAction::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 143–164

```
146 Если (!PropertyChangedEvent.MemberProperty || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UInputAction, Modifiers))
148   Вызывает OnModifiersChanged.Broadcast()
150 Если (!PropertyChangedEvent.MemberProperty || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UInputAction, Triggers))
152   Вызывает OnTriggersChanged.Broadcast()
156 Если (!PropertyChangedEvent.MemberProperty || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UInputAction, ValueType))
158   Вызывает ActionsWithModifiedValueTypes.Add(this)
160 Если (!PropertyChangedEvent.MemberProperty || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UInputAction, Triggers))
162   Вызывает ActionsWithModifiedTriggers.Add(this)
```

<a id="sym-185801"></a>

## UInputAction::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputAction.cpp, строка 166 · function

```
EDataValidationResult UInputAction::IsDataValid(FDataValidationContext & Context) const
```

AST с фрагментами · строки 166–216

```
168 Объявляет — EDataValidationResult Result = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
171 Объявляет — bool bContainsComboTrigger = false;
172 Объявляет — bool bContainsNonComboTrigger = false;
173 Перебор — for (const UInputTrigger* Trigger : Triggers)
175   Если (Trigger)
177     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // check if it the trigger is a combo or not Trigger->IsA(UInputTriggerCombo::StaticClass()) ? bContainsComboTrigger = true : bContainsNonComboTrigger = true;
180     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Result = CombineDataValidationResults(Result, Trigger->IsDataValid(Context));
183   Иначе
185     Записывает в Result значение EDataValidationResult::Invalid
186     Вызывает Context.AddError(LOCTEXT("NullInputTrigger", "There cannot be a null Input Trigger on an Input Action!"))
189 Если (bContainsComboTrigger && bContainsNonComboTrigger)
191   Записывает в Result значение EDataValidationResult::Invalid
192   Вызывает Context.AddError(LOCTEXT("ComboAndNonComboInputTrigger", "Combo triggers are not intended to interact with other input triggers. Consider adding the combo and other triggers later in a context or creating a seperate action for the combo."))
196 Перебор — for (const UInputModifier* Modifier : Modifiers)
198   Если (Modifier)
200     Записывает в Result значение CombineDataValidationResults(Result, Modifier->IsDataValid(Context))
202   Иначе
204     Записывает в Result значение EDataValidationResult::Invalid
205     Вызывает Context.AddError(LOCTEXT("NullInputModifier", "There cannot be a null Input Modifier on an Input Action!"))
210 Если (PlayerMappableKeySettings != nullptr)
212   Записывает в Result значение CombineDataValidationResults(Result, PlayerMappableKeySettings->IsDataValid(Context))
215 Возвращает Result
```

<a id="sym-185802"></a>

## UInputAction::GetSupportedTriggerEvents

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputAction.cpp, строка 218 · function

```
ETriggerEventsSupported UInputAction::GetSupportedTriggerEvents() const
```

AST · строки 218–243

```
220 Объявляет — ETriggerEventsSupported SupportedTriggers = ETriggerEventsSupported::None;
222 Объявляет — bool bTriggersAdded = false;
224 Если (!Triggers.IsEmpty())
226   Перебор — for(const UInputTrigger* Trigger : Triggers)
228     Если (Trigger)
230       Вызывает EnumAddFlags(SupportedTriggers, Trigger->GetSupportedTriggerEvents())
231       Записывает в bTriggersAdded значение true
237 Если (!bTriggersAdded)
239   Вызывает EnumAddFlags(SupportedTriggers, ETriggerEventsSupported::Instant | ETriggerEventsSupported::Uninterruptible)
242 Возвращает SupportedTriggers
```

<a id="sym-185803"></a>

## UInputDebugKeyDelegateBinding::BindToInputComponent

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputDebugKeyDelegateBinding.cpp, строка 8 · function

```
void UInputDebugKeyDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

AST · строки 8–22

```
10 Ветка препроцессора — #if DEV_ONLY_KEY_BINDINGS_AVAILABLE
11   Объявляет — UEnhancedInputComponent* Component = Cast<UEnhancedInputComponent>(InputComponent);
12   Если (!Component)
14     Завершает вызов без значения
17   Перебор — for(const FBlueprintInputDebugKeyDelegateBinding& Binding : InputDebugKeyDelegateBindings)
19     Вызывает Component->BindDebugKey(Binding.InputChord, Binding.InputKeyEvent, ObjectToBindTo, Binding.FunctionNameToBind, Binding.bExecuteWhenPaused)
```

<a id="sym-185804"></a>

## UInputMappingContext::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 17 · function

```
EDataValidationResult UInputMappingContext::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 17–30

```
19 Объявляет — EDataValidationResult Result = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
21 Объявляет — auto ValidateMapping = [&Result, &Context](const FEnhancedActionKeyMapping& Mapping) { Result = CombineDataValidationResults(Result, Mapping.IsDataValid(Context)); };
27 Вызывает ForEachKeyMapping(ValidateMapping)
29 Возвращает Result
```

<a id="sym-185805"></a>

## UInputMappingContext::IsDataValid::__anon85ed49dc0102

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 22 · function

```
UInputMappingContext::IsDataValid::__anon85ed49dc0102(const FEnhancedActionKeyMapping& Mapping)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — [&Result, &Context]
23 Записывает в Result значение CombineDataValidationResults(Result, Mapping.IsDataValid(Context))
```

<a id="sym-185806"></a>

## UInputMappingContext::Serialize

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 33 · function

```
void UInputMappingContext::Serialize(FArchive & Ar)
```

AST · строки 33–38

```
35 Вызывает Super::Serialize(Ar)
37 Вызывает Ar.UsingCustomVersion(FFortniteSeasonBranchObjectVersion::GUID)
```

<a id="sym-185807"></a>

## UInputMappingContext::PostLoad

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 40 · function

```
void UInputMappingContext::PostLoad()
```

AST с фрагментами · строки 40–51

```
42 Вызывает Super::PostLoad()
44 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (GetLinkerCustomVersion(FFortniteSeasonBranchObjectVersion::GUID) < FFortniteSeasonBranchObjectVersion::EnhancedInputMappingContextProfileMappingsUpdate)
48 Записывает в DefaultKeyMappings.Mappings значение MoveTemp(Mappings)
50 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-185808"></a>

## UInputMappingContext::ForEachKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 53 · function

```
void UInputMappingContext::ForEachKeyMapping(TFunctionRef<void (const FEnhancedActionKeyMapping &)> && Func) const
```

AST · строки 53–67

```
55 Перебор — for (const FEnhancedActionKeyMapping& Mapping : DefaultKeyMappings.Mappings)
57   Вызывает Func(Mapping)
60 Перебор — for (const TPair<FString, FInputMappingContextMappingData>& ProfileMapping : MappingProfileOverrides)
62   Перебор — for (const FEnhancedActionKeyMapping& Mapping : ProfileMapping.Value.Mappings)
64     Вызывает Func(Mapping)
```

<a id="sym-185809"></a>

## UInputMappingContext::ShouldFilterMappingByInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 69 · function

```
bool UInputMappingContext::ShouldFilterMappingByInputMode() const
```

Результат определяет оператор != для левого операнда InputModeFilterOptions и правого операнда EMappingContextInputModeFilterOptions::DoNotFilter.

AST · строки 69–72

```
71 Возвращает InputModeFilterOptions != EMappingContextInputModeFilterOptions::DoNotFilter
```

<a id="sym-185810"></a>

## UInputMappingContext::GetInputModeQuery

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 74 · function

```
FGameplayTagQuery UInputMappingContext::GetInputModeQuery() const
```

AST · строки 74–93

```
76 Выбор ветви — switch (InputModeFilterOptions)
78   Ветка EMappingContextInputModeFilterOptions::UseProjectDefaultQuery
80     Возвращает GetDefault<UEnhancedInputDeveloperSettings>()->DefaultMappingContextInputModeQuery
82   Ветка EMappingContextInputModeFilterOptions::UseCustomQuery
84     Возвращает InputModeQueryOverride
86   Ветка EMappingContextInputModeFilterOptions::DoNotFilter
87   Ветка default
89     Вызывает ensureMsgf(false, TEXT("Unexpected filter options %u, returning default"), (uint8)InputModeFilterOptions)
90     Возвращает FGameplayTagQuery{}
```

<a id="sym-185811"></a>

## UInputMappingContext::ShouldShowInputModeQuery

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 95 · function

```
bool UInputMappingContext::ShouldShowInputModeQuery()
```

AST · строки 95–98

```
97 Возвращает GetDefault<UEnhancedInputDeveloperSettings>()->bEnableInputModeFiltering
```

<a id="sym-185812"></a>

## UInputMappingContext::HasMappingsForProfile

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 100 · function

```
bool UInputMappingContext::HasMappingsForProfile(const FString & ProfileId) const
```

AST · строки 100–103

```
102 Возвращает MappingProfileOverrides.Find(ProfileId) != nullptr
```

<a id="sym-185813"></a>

## UInputMappingContext::GetProfilesWithOverridenMappings

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 105 · function

```
TArray<FString> UInputMappingContext::GetProfilesWithOverridenMappings() const
```

AST · строки 105–111

```
107 Объявляет — TArray<FString> Profiles;
108 Вызывает MappingProfileOverrides.GetKeys(Profiles)
110 Возвращает Profiles
```

<a id="sym-185814"></a>

## UInputMappingContext::GetMappingsForProfile

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 113 · function

```
const TArray<FEnhancedActionKeyMapping> & UInputMappingContext::GetMappingsForProfile(const FString & ProfileId) const
```

Границы Ctags · строки 113–121

```
115 Если (const FInputMappingContextMappingData* OverrideMappings = MappingProfileOverrides.Find(ProfileId))
117   Возвращает OverrideMappings->Mappings
120 Возвращает DefaultKeyMappings.Mappings
```

<a id="sym-185815"></a>

## UInputMappingContext::HasMappingForInputAction

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 123 · function

```
bool UInputMappingContext::HasMappingForInputAction(const UInputAction * Action) const
```

AST с фрагментами · строки 123–156

```
125 Если (!Action)
127   Возвращает false
130 Объявляет — auto HasReferencesToMapping = [Action](const FEnhancedActionKeyMapping& Mapping) -> bool { return Mapping.Action == Action; };
135 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Mappings.ContainsByPredicate(HasReferencesToMapping))
138 Возвращает true
140 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (DefaultKeyMappings.Mappings.ContainsByPredicate(HasReferencesToMapping))
144 Возвращает true
147 Перебор — for (const TPair<FString, FInputMappingContextMappingData>& OverrideMappings : MappingProfileOverrides)
149   Если (OverrideMappings.Value.Mappings.ContainsByPredicate(HasReferencesToMapping))
151     Возвращает true
155 Возвращает false
```

<a id="sym-185816"></a>

## UInputMappingContext::HasMappingForInputAction::__anon85ed49dc0202

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 131 · function

```
bool UInputMappingContext::HasMappingForInputAction::__anon85ed49dc0202(const FEnhancedActionKeyMapping& Mapping)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [Action]
132 Возвращает Mapping.Action == Action
```

<a id="sym-185817"></a>

## UInputMappingContext::MapKey

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 158 · function

```
FEnhancedActionKeyMapping & UInputMappingContext::MapKey(const UInputAction * Action,FKey ToKey)
```

Границы Ctags · строки 158–162

```
160 Вызывает IEnhancedInputModule::Get().GetLibrary()->RequestRebuildControlMappingsUsingContext(this)
161 Возвращает DefaultKeyMappings.Mappings.Add_GetRef(FEnhancedActionKeyMapping(Action, ToKey))
```

<a id="sym-185818"></a>

## UInputMappingContext::UnmapKey

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 164 · function

```
void UInputMappingContext::UnmapKey(const UInputAction * Action,FKey Key)
```

AST · строки 164–172

```
166 Объявляет — int32 MappingIdx = DefaultKeyMappings.Mappings.IndexOfByPredicate([&Action, &Key](const FEnhancedActionKeyMapping& Other) { return Other.Action == Action && Other.Key == Key; });
167 Если (MappingIdx != INDEX_NONE)
169   Вызывает DefaultKeyMappings.Mappings.RemoveAtSwap(MappingIdx)
170   Вызывает IEnhancedInputModule::Get().GetLibrary()->RequestRebuildControlMappingsUsingContext(this)
```

<a id="sym-185819"></a>

## UInputMappingContext::UnmapKey::__anon85ed49dc0302

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 166 · function

```
UInputMappingContext::UnmapKey::__anon85ed49dc0302(const FEnhancedActionKeyMapping& Other)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — [&Action, &Key]
166 Возвращает Other.Action == Action && Other.Key == Key
```

<a id="sym-185820"></a>

## UInputMappingContext::UnmapAllKeysFromAction

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 174 · function

```
void UInputMappingContext::UnmapAllKeysFromAction(const UInputAction * Action)
```

AST · строки 174–181

```
176 Объявляет — int32 Found = DefaultKeyMappings.Mappings.RemoveAllSwap([&Action](const FEnhancedActionKeyMapping& Mapping) { return Mapping.Action == Action; });
177 Если (Found > 0)
179   Вызывает IEnhancedInputModule::Get().GetLibrary()->RequestRebuildControlMappingsUsingContext(this)
```

<a id="sym-185821"></a>

## UInputMappingContext::UnmapAllKeysFromAction::__anon85ed49dc0402

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 176 · function

```
UInputMappingContext::UnmapAllKeysFromAction::__anon85ed49dc0402(const FEnhancedActionKeyMapping& Mapping)
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [&Action]
176 Возвращает Mapping.Action == Action
```

<a id="sym-185822"></a>

## UInputMappingContext::UnmapAll

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputMappingContext.cpp, строка 183 · function

```
void UInputMappingContext::UnmapAll()
```

AST · строки 183–190

```
185 Если (DefaultKeyMappings.Mappings.Num())
187   Вызывает DefaultKeyMappings.Mappings.Empty()
188   Вызывает IEnhancedInputModule::Get().GetLibrary()->RequestRebuildControlMappingsUsingContext(this)
```

<a id="sym-185823"></a>

## UInputModifier::OnModifierReinstanced

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 16 · function

```
void UInputModifier::OnModifierReinstanced(const UInputModifier * OldModifier)
```

AST · строки 16–26

```
18 Если (!OldModifier)
20   Завершает вызов без значения
23 Вызывает check(OldModifier->GetClass() == GetClass())
25 Вызывает ReceiveModifierReinstanced(OldModifier)
```

<a id="sym-185824"></a>

## UInputModifierSmoothDelta::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 32 · function

```
FInputActionValue UInputModifierSmoothDelta::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

AST · строки 32–65

```
35 Если (!ensureMsgf(CurrentValue.GetValueType() != EInputActionValueType::Boolean, TEXT("The 'Smooth Delta Modifier' doesn't support boolean values.")))
37   Возвращает CurrentValue
40 Объявляет — FVector NewValue = CurrentValue.Get<FVector>();
41 Объявляет — FVector TargetDelta = (NewValue - OldValue).GetSafeNormal();
42 Записывает в OldValue значение NewValue
44 Выбор ветви — switch (SmoothingMethod)
46   Ветка ENormalizeInputSmoothingType::Lerp
46     Записывает в Delta значение FMath::LerpStable(Delta, TargetDelta, Speed)
46     Выходит из ближайшего цикла или switch — break;
47   Ветка ENormalizeInputSmoothingType::Interp_To
47     Записывает в Delta значение FMath::VInterpTo(Delta, TargetDelta, DeltaTime, Speed)
47     Выходит из ближайшего цикла или switch — break;
48   Ветка ENormalizeInputSmoothingType::Interp_Constant_To
48     Записывает в Delta значение FMath::VInterpConstantTo(Delta, TargetDelta, DeltaTime, Speed)
48     Выходит из ближайшего цикла или switch — break;
49   Ветка ENormalizeInputSmoothingType::Interp_Circular_In
49     Записывает в Delta значение FMath::InterpCircularIn(Delta, TargetDelta, Speed)
49     Выходит из ближайшего цикла или switch — break;
50   Ветка ENormalizeInputSmoothingType::Interp_Circular_Out
50     Записывает в Delta значение FMath::InterpCircularOut(Delta, TargetDelta, Speed)
50     Выходит из ближайшего цикла или switch — break;
51   Ветка ENormalizeInputSmoothingType::Interp_Circular_In_Out
51     Записывает в Delta значение FMath::InterpCircularInOut(Delta, TargetDelta, Speed)
51     Выходит из ближайшего цикла или switch — break;
52   Ветка ENormalizeInputSmoothingType::Interp_Ease_In
52     Записывает в Delta значение FMath::InterpEaseIn(Delta, TargetDelta, Speed, EasingExponent)
52     Выходит из ближайшего цикла или switch — break;
53   Ветка ENormalizeInputSmoothingType::Interp_Ease_Out
53     Записывает в Delta значение FMath::InterpEaseOut(Delta, TargetDelta, Speed, EasingExponent)
53     Выходит из ближайшего цикла или switch — break;
54   Ветка ENormalizeInputSmoothingType::Interp_Ease_In_Out
54     Записывает в Delta значение FMath::InterpEaseInOut(Delta, TargetDelta, Speed, EasingExponent)
54     Выходит из ближайшего цикла или switch — break;
55   Ветка ENormalizeInputSmoothingType::Interp_Expo_In
55     Записывает в Delta значение FMath::InterpExpoIn(Delta, TargetDelta, Speed)
55     Выходит из ближайшего цикла или switch — break;
56   Ветка ENormalizeInputSmoothingType::Interp_Expo_Out
56     Записывает в Delta значение FMath::InterpExpoOut(Delta, TargetDelta, Speed)
56     Выходит из ближайшего цикла или switch — break;
57   Ветка ENormalizeInputSmoothingType::Interp_Expo_In_Out
57     Записывает в Delta значение FMath::InterpExpoInOut(Delta, TargetDelta, Speed)
57     Выходит из ближайшего цикла или switch — break;
58   Ветка ENormalizeInputSmoothingType::Interp_Sin_In
58     Записывает в Delta значение FMath::InterpSinIn(Delta, TargetDelta, Speed)
58     Выходит из ближайшего цикла или switch — break;
59   Ветка ENormalizeInputSmoothingType::Interp_Sin_Out
59     Записывает в Delta значение FMath::InterpSinOut(Delta, TargetDelta, Speed)
59     Выходит из ближайшего цикла или switch — break;
60   Ветка ENormalizeInputSmoothingType::Interp_Sin_In_Out
60     Записывает в Delta значение FMath::InterpSinInOut(Delta, TargetDelta, Speed)
60     Выходит из ближайшего цикла или switch — break;
61   Ветка default
61     Записывает в Delta значение TargetDelta
64 Возвращает Delta
```

<a id="sym-185825"></a>

## UInputModifierSmoothDelta::ReceiveModifierReinstanced_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 67 · function

```
void UInputModifierSmoothDelta::ReceiveModifierReinstanced_Implementation(const UInputModifier * OldModifier)
```

AST · строки 67–74

```
69 Если (const UInputModifierSmoothDelta* OldSmooth = CastChecked<UInputModifierSmoothDelta>(OldModifier))
71   Записывает в OldValue значение OldSmooth->OldValue
72   Записывает в Delta значение OldSmooth->Delta
```

<a id="sym-185826"></a>

## UInputModifierScalar::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 82 · function

```
EDataValidationResult UInputModifierScalar::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 82–97

```
84 Объявляет — EDataValidationResult Result = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
87 Если (UInputAction* IA = Cast<UInputAction>(GetOuter()))
89   Если (IA->ValueType == EInputActionValueType::Boolean)
91     Записывает в Result значение EDataValidationResult::Invalid
92     Вызывает Context.AddError(LOCTEXT("InputScalarInvalidActionType", "A Scalar modifier cannot be used on a 'Boolean' input action"))
96 Возвращает Result
```

<a id="sym-185827"></a>

## UInputModifierScalar::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 100 · function

```
FInputActionValue UInputModifierScalar::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

AST · строки 100–108

```
103 Если (ensureMsgf(CurrentValue.GetValueType() != EInputActionValueType::Boolean, TEXT("Scale modifier doesn't support boolean values.")))
105   Возвращает CurrentValue.Get<FVector>() * Scalar
107 Возвращает CurrentValue
```

<a id="sym-185828"></a>

## UInputModifierScaleByDeltaTime::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 114 · function

```
FInputActionValue UInputModifierScaleByDeltaTime::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

AST · строки 114–122

```
117 Если (ensureMsgf(CurrentValue.GetValueType() != EInputActionValueType::Boolean, TEXT("Scale By Delta Time modifier doesn't support boolean values.")))
119   Возвращает CurrentValue.Get<FVector>() * DeltaTime
121 Возвращает CurrentValue
```

<a id="sym-185829"></a>

## UInputModifierNegate::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 129 · function

```
FInputActionValue UInputModifierNegate::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

AST · строки 129–132

```
131 Возвращает CurrentValue.Get<FVector>() * FVector(bX ? -1.f : 1.f, bY ? -1.f : 1.f, bZ ? -1.f : 1.f)
```

<a id="sym-185830"></a>

## UInputModifierNegate::GetVisualizationColor_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 135 · function

```
FLinearColor UInputModifierNegate::GetVisualizationColor_Implementation(FInputActionValue SampleValue,FInputActionValue FinalValue) const
```

AST · строки 135–140

```
137 Объявляет — FVector Sample = SampleValue.Get<FVector>();
138 Объявляет — FVector Final = FinalValue.Get<FVector>();
139 Возвращает FLinearColor(Sample.X != Final.X ? 1.f : 0.f, Sample.Y != Final.Y ? 1.f : 0.f, Sample.Z != Final.Z ? 1.f : 0.f)
```

<a id="sym-185831"></a>

## UInputModifierDeadZone::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 148 · function

```
EDataValidationResult UInputModifierDeadZone::IsDataValid(class FDataValidationContext & Context) const
```

AST · строки 148–160

```
150 Объявляет — EDataValidationResult Result = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
153 Если (LowerThreshold >= UpperThreshold)
155   Записывает в Result значение EDataValidationResult::Invalid
156   Вызывает Context.AddError(LOCTEXT("InputModifierDeadZone", "The 'Lower Threshold' cannot be greater than or equal to the 'Upper Threshold' of a deadzone."))
159 Возвращает Result
```

<a id="sym-185832"></a>

## UInputModifierDeadZone::PostEditChangeProperty

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 162 · function

```
void UInputModifierDeadZone::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 162–176

```
164 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
166 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.GetMemberPropertyName();
167 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UInputModifierDeadZone, LowerThreshold) || MemberPropertyName == GET_MEMBER_NAME_CHECKED(UInputModifierDeadZone, UpperThreshold))
171   Если (LowerThreshold > UpperThreshold)
173     Записывает в LowerThreshold значение UpperThreshold - 0.001f
```

<a id="sym-185833"></a>

## UInputModifierDeadZone::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 179 · function

```
FInputActionValue UInputModifierDeadZone::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

AST · строки 179–244

```
182 Объявляет — EInputActionValueType ValueType = CurrentValue.GetValueType();
183 Если (ValueType == EInputActionValueType::Boolean)
185   Возвращает CurrentValue
188 Объявляет — auto DeadZoneLambda = [this](const float AxisVal) -> float { // We need to translate and scale the input to the +/- 1 range after removing the dead zone. return FMath::Min(1.f, (FMath::Max(0.f, FMath::Abs(AxisVal) - LowerThreshold) / (UpperThreshold - LowerThreshold))) * FMath::Sign(AxisVal); };
194 Объявляет — auto UnscaledDeadZoneLambda = [this](const float AxisVal)-> float { // If the value is less then our lower threshold, return zero // otherwise, clamp the value to the upper threshold. const float AbsValue = FMath::Abs(AxisVal); return AbsValue < LowerThreshold ? 0.0f : FMath::Min(AbsValue, UpperThreshold) * FMath::Sign(AxisVal); };
205 Объявляет — FVector NewValue = CurrentValue.Get<FVector>();
206 Выбор ветви — switch (Type)
208   Ветка EDeadZoneType::Axial
209     Записывает в NewValue.X значение DeadZoneLambda(NewValue.X)
210     Записывает в NewValue.Y значение DeadZoneLambda(NewValue.Y)
211     Записывает в NewValue.Z значение DeadZoneLambda(NewValue.Z)
212     Выходит из ближайшего цикла или switch — break;
213   Ветка EDeadZoneType::Radial
214     Если (ValueType == EInputActionValueType::Axis3D)
216       Записывает в NewValue значение NewValue.GetSafeNormal() * DeadZoneLambda(NewValue.Size())
218     Иначе
218       Если (ValueType == EInputActionValueType::Axis2D)
220         Записывает в NewValue значение NewValue.GetSafeNormal2D() * DeadZoneLambda(NewValue.Size2D())
222       Иначе
224         Записывает в NewValue.X значение DeadZoneLambda(NewValue.X)
226     Выходит из ближайшего цикла или switch — break;
227   Ветка EDeadZoneType::UnscaledRadial
228     Если (ValueType == EInputActionValueType::Axis3D)
230       Записывает в NewValue значение NewValue.GetSafeNormal() * UnscaledDeadZoneLambda(NewValue.Size())
232     Иначе
232       Если (ValueType == EInputActionValueType::Axis2D)
234         Записывает в NewValue значение NewValue.GetSafeNormal2D() * UnscaledDeadZoneLambda(NewValue.Size2D())
236       Иначе
238         Записывает в NewValue.X значение UnscaledDeadZoneLambda(NewValue.X)
240     Выходит из ближайшего цикла или switch — break;
243 Возвращает NewValue
```

<a id="sym-185834"></a>

## UInputModifierDeadZone::ModifyRaw_Implementation::__anon698a936d0102

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 189 · function

```
float UInputModifierDeadZone::ModifyRaw_Implementation::__anon698a936d0102(const float AxisVal)
```

Лямбда AST · строки 189–192

```
188 Захват лямбды — [this]
191 Возвращает FMath::Min(1.f, (FMath::Max(0.f, FMath::Abs(AxisVal) - LowerThreshold) / (UpperThreshold - LowerThreshold))) * FMath::Sign(AxisVal)
```

<a id="sym-185835"></a>

## UInputModifierDeadZone::ModifyRaw_Implementation::__anon698a936d0202

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 195 · function

```
float UInputModifierDeadZone::ModifyRaw_Implementation::__anon698a936d0202(const float AxisVal)
```

Лямбда AST · строки 195–203

```
194 Захват лямбды — [this]
198 Объявляет — const float AbsValue = FMath::Abs(AxisVal);
199 Возвращает AbsValue < LowerThreshold ? 0.0f : FMath::Min(AbsValue, UpperThreshold) * FMath::Sign(AxisVal)
```

<a id="sym-185836"></a>

## UInputModifierDeadZone::GetVisualizationColor_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 246 · function

```
FLinearColor UInputModifierDeadZone::GetVisualizationColor_Implementation(FInputActionValue SampleValue,FInputActionValue FinalValue) const
```

AST · строки 246–255

```
250 Если (FinalValue.GetValueType() == EInputActionValueType::Boolean || FinalValue.GetValueType() == EInputActionValueType::Axis1D)
252   Возвращает FLinearColor(FinalValue.Get<float>() == 0.f ? 1.f : 0.f, 0.f, 0.f)
254 Возвращает FLinearColor((FinalValue.Get<FVector2D>().X == 0.f ? 0.5f : 0.f) + (FinalValue.Get<FVector2D>().Y == 0.f ? 0.5f : 0.f), 0.f, 0.f)
```

<a id="sym-185837"></a>

## UInputModifierSmooth::ClearSmoothedAxis

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 262 · function

```
void UInputModifierSmooth::ClearSmoothedAxis()
```

AST · строки 262–268

```
264 Записывает в ZeroTime значение 0.f
265 Вызывает AverageValue.Reset()
266 Записывает в Samples значение 0
267 Записывает в TotalSampleTime значение SMOOTH_TOTAL_SAMPLE_TIME_DEFAULT
```

<a id="sym-185838"></a>

## UInputModifierSmooth::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 270 · function

```
FInputActionValue UInputModifierSmooth::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

AST · строки 270–333

```
272 Объявляет — uint8 SampleCount = 1;
276 Если (AverageValue.GetMagnitudeSq() != 0.f)
278   Обновляет TotalSampleTime операцией += с DeltaTime
279   Обновляет Samples операцией += с SampleCount
282 Если (DeltaTime < 0.25f)
284   Если (Samples > 0 && TotalSampleTime > 0.0f)
287     Объявляет — const float AxisSamplingTime = TotalSampleTime / Samples;
288     Вызывает check(AxisSamplingTime > 0.0f)
290     Если (CurrentValue.GetMagnitudeSq() && SampleCount > 0)
292       Записывает в ZeroTime значение 0.0f
293       Если (AverageValue.GetMagnitudeSq())
296         Если (DeltaTime < AxisSamplingTime * (SampleCount + 1))
299           Обновляет CurrentValue операцией *= с DeltaTime / (AxisSamplingTime * SampleCount)
300           Записывает в SampleCount значение 1
304       Записывает в AverageValue значение CurrentValue * (1.f / SampleCount)
306     Иначе
309       Если (ZeroTime < AxisSamplingTime)
312         Записывает в CurrentValue значение AverageValue.ConvertToType(CurrentValue) * (DeltaTime / AxisSamplingTime)
314       Иначе
316         Вызывает ClearSmoothedAxis()
319       Обновляет ZeroTime операцией += с DeltaTime
323 Иначе
326   Вызывает ClearSmoothedAxis()
332 Возвращает CurrentValue
```

<a id="sym-185839"></a>

## UInputModifierSmooth::ReceiveModifierReinstanced_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 335 · function

```
void UInputModifierSmooth::ReceiveModifierReinstanced_Implementation(const UInputModifier * OldModifier)
```

AST · строки 335–344

```
337 Если (const UInputModifierSmooth* OldSmooth = CastChecked<UInputModifierSmooth>(OldModifier))
339   Записывает в ZeroTime значение OldSmooth->ZeroTime
340   Записывает в AverageValue значение OldSmooth->AverageValue
341   Записывает в Samples значение OldSmooth->Samples
342   Записывает в TotalSampleTime значение OldSmooth->TotalSampleTime
```

<a id="sym-185840"></a>

## UInputModifierResponseCurveExponential::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 350 · function

```
FInputActionValue UInputModifierResponseCurveExponential::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

AST · строки 350–366

```
352 Объявляет — FVector ResponseValue = CurrentValue.Get<FVector>();
353 Выбор ветви — switch (CurrentValue.GetValueType())
355   Ветка EInputActionValueType::Axis3D
356     Записывает в ResponseValue.Z значение CurveExponent.Z != 1.f ? FMath::Sign(ResponseValue.Z) * FMath::Pow(FMath::Abs(ResponseValue.Z), CurveExponent.Z) : ResponseValue.Z
358   Ветка EInputActionValueType::Axis2D
359     Записывает в ResponseValue.Y значение CurveExponent.Y != 1.f ? FMath::Sign(ResponseValue.Y) * FMath::Pow(FMath::Abs(ResponseValue.Y), CurveExponent.Y) : ResponseValue.Y
361   Ветка EInputActionValueType::Axis1D
362     Записывает в ResponseValue.X значение CurveExponent.X != 1.f ? FMath::Sign(ResponseValue.X) * FMath::Pow(FMath::Abs(ResponseValue.X), CurveExponent.X) : ResponseValue.X
363     Выходит из ближайшего цикла или switch — break;
365 Возвращает ResponseValue
```

<a id="sym-185841"></a>

## UInputModifierResponseCurveUser::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 368 · function

```
FInputActionValue UInputModifierResponseCurveUser::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

AST · строки 368–385

```
370 Объявляет — FVector ResponseValue = CurrentValue.Get<FVector>();
371 Выбор ветви — switch (CurrentValue.GetValueType())
373   Ветка EInputActionValueType::Axis3D
374     Записывает в ResponseValue.Z значение ResponseZ ? ResponseZ->GetFloatValue(ResponseValue.Z) : 0.0f
376   Ветка EInputActionValueType::Axis2D
377     Записывает в ResponseValue.Y значение ResponseY ? ResponseY->GetFloatValue(ResponseValue.Y) : 0.0f
379   Ветка EInputActionValueType::Axis1D
380   Ветка EInputActionValueType::Boolean
381     Записывает в ResponseValue.X значение ResponseX ? ResponseX->GetFloatValue(ResponseValue.X) : 0.0f
382     Выходит из ближайшего цикла или switch — break;
384 Возвращает ResponseValue
```

<a id="sym-185842"></a>

## UInputModifierFOVScaling::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 391 · function

```
FInputActionValue UInputModifierFOVScaling::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

AST · строки 391–429

```
393 Объявляет — const APlayerController* PC = PlayerInput->GetOuterAPlayerController();
395 Если (!PC)
397   Возвращает CurrentValue
400 Объявляет — const float FOVAngle = PC->PlayerCameraManager ? PC->PlayerCameraManager->GetFOVAngle() : 1.f;
401 Объявляет — float Scale = FOVScale;
403 Выбор ветви — switch(FOVScalingType)
405   Ветка EFOVScalingType::Standard
407     Если (PC->PlayerCameraManager)
410       Объявляет — const float kPlayerInput_BaseFOV = 80.0f;
411       Объявляет — const float BaseHalfFOV = kPlayerInput_BaseFOV * 0.5f;
412       Объявляет — const float HalfFOV = FOVAngle * 0.5f;
413       Объявляет — const float BaseTanHalfFOV = FMath::Tan(FMath::DegreesToRadians(BaseHalfFOV));
414       Объявляет — const float TanHalfFOV = FMath::Tan(FMath::DegreesToRadians(HalfFOV));
416       Вызывает check(BaseTanHalfFOV > 0.0f)
417       Обновляет Scale операцией *= с (TanHalfFOV / BaseTanHalfFOV)
419     Выходит из ближайшего цикла или switch — break;
420   Ветка EFOVScalingType::UE4_BackCompat
421     Обновляет Scale операцией *= с FOVAngle
422     Выходит из ближайшего цикла или switch — break;
423   Ветка default
424     Вызывает checkf(false, TEXT("Unsupported FOV scaling type '%s'"), *UEnum::GetValueAsString(TEXT("EnhancedInput.EFovScalingType"), FOVScalingType))
425     Выходит из ближайшего цикла или switch — break;
428 Возвращает CurrentValue * Scale
```

<a id="sym-185843"></a>

## UInputModifierToWorldSpace::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 435 · function

```
FInputActionValue UInputModifierToWorldSpace::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

AST · строки 435–454

```
437 Объявляет — FVector Converted = CurrentValue.Get<FVector>();
438 Выбор ветви — switch (CurrentValue.GetValueType())
440   Ветка EInputActionValueType::Axis3D
442     Записывает в Converted значение FVector(Converted.Z, Converted.X, Converted.Y)
443     Выходит из ближайшего цикла или switch — break;
444   Ветка EInputActionValueType::Axis2D
446     Вызывает Swap(Converted.X, Converted.Y)
447     Выходит из ближайшего цикла или switch — break;
448   Ветка EInputActionValueType::Axis1D
449   Ветка EInputActionValueType::Boolean
451     Выходит из ближайшего цикла или switch — break;
453 Возвращает FInputActionValue(CurrentValue.GetValueType(), Converted)
```

<a id="sym-185844"></a>

## UInputModifierToWorldSpace::GetVisualizationColor_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 456 · function

```
FLinearColor UInputModifierToWorldSpace::GetVisualizationColor_Implementation(FInputActionValue SampleValue,FInputActionValue FinalValue) const
```

AST · строки 456–467

```
459 Объявляет — const float CrossSize = 0.1f;
460 Объявляет — FVector Sample = SampleValue.Get<FVector>();
462 Объявляет — const float ArrowStart = 0.8f;
463 Объявляет — const float ArrowOffset = 1.f - (1.f - ArrowStart) * 0.5f;
464 Объявляет — const float ArrowX = Sample.Y <= -ArrowStart ? ArrowOffset + Sample.Y : (Sample.Y >= 0.95f ? -CrossSize : 0.f);
465 Объявляет — const float ArrowY = Sample.X >= ArrowStart ? ArrowOffset - Sample.X : (Sample.X <= -0.95f ? -CrossSize : 0.f);
466 Возвращает FLinearColor(FMath::Abs(Sample.X) <= CrossSize + ArrowX ? 1.f : 0.f, FMath::Abs(Sample.Y) <= CrossSize + ArrowY ? 1.f : 0.f, 0.f)
```

<a id="sym-185845"></a>

## UInputModifierSwizzleAxis::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 473 · function

```
FInputActionValue UInputModifierSwizzleAxis::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

AST · строки 473–495

```
475 Объявляет — FVector Value = CurrentValue.Get<FVector>();
476 Выбор ветви — switch (Order)
478   Ветка EInputAxisSwizzle::YXZ
479     Вызывает Swap(Value.X, Value.Y)
480     Выходит из ближайшего цикла или switch — break;
481   Ветка EInputAxisSwizzle::ZYX
482     Вызывает Swap(Value.X, Value.Z)
483     Выходит из ближайшего цикла или switch — break;
484   Ветка EInputAxisSwizzle::XZY
485     Вызывает Swap(Value.Y, Value.Z)
486     Выходит из ближайшего цикла или switch — break;
487   Ветка EInputAxisSwizzle::YZX
488     Записывает в Value значение FVector(Value.Y, Value.Z, Value.X)
489     Выходит из ближайшего цикла или switch — break;
490   Ветка EInputAxisSwizzle::ZXY
491     Записывает в Value значение FVector(Value.Z, Value.X, Value.Y)
492     Выходит из ближайшего цикла или switch — break;
494 Возвращает FInputActionValue(CurrentValue.GetValueType(), Value)
```

<a id="sym-185846"></a>

## UInputModifierSwizzleAxis::GetVisualizationColor_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputModifiers.cpp, строка 497 · function

```
FLinearColor UInputModifierSwizzleAxis::GetVisualizationColor_Implementation(FInputActionValue SampleValue,FInputActionValue FinalValue) const
```

AST · строки 497–503

```
501 Объявляет — float SampleX = (FMath::Abs(SampleValue.Get<float>()) + 1.f) * 0.5f;
502 Возвращает FLinearColor(SampleX, 1.f - SampleX, 0.f)
```

<a id="sym-185847"></a>

## UE::Input::LexToString

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 28 · function

```
FString UE::Input::LexToString(const ETriggerEvent TriggerEvent)
```

AST · строки 28–46

```
30 Если (TriggerEvent == ETriggerEvent::None)
32   Возвращает TEXT("None")
35 Объявляет — FString Result = TEXT("");
36 Операция — #define TRIGGER_STATE(StatusFlag, DisplayName) if( EnumHasAllFlags(TriggerEvent, StatusFlag) ) Result += (FString(DisplayName) + TEXT("|"));
37 Вызывает TRIGGER_STATE(ETriggerEvent::Triggered, TEXT("Triggered"))
38 Вызывает TRIGGER_STATE(ETriggerEvent::Started, TEXT("Started"))
39 Вызывает TRIGGER_STATE(ETriggerEvent::Ongoing, TEXT("Ongoing"))
40 Вызывает TRIGGER_STATE(ETriggerEvent::Canceled, TEXT("Canceled"))
41 Вызывает TRIGGER_STATE(ETriggerEvent::Completed, TEXT("Completed"))
42 Операция — #undef TRIGGER_STATE
44 Вызывает Result.RemoveFromEnd(TEXT("|"))
45 Возвращает Result
```

<a id="sym-185848"></a>

## UE::Input::LexToString

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 48 · function

```
FString UE::Input::LexToString(const ETriggerState State)
```

AST · строки 48–58

```
50 Выбор ветви — switch (State)
52   Ветка ETriggerState::Triggered
52     Возвращает TEXT("Triggered")
53   Ветка ETriggerState::Ongoing
53     Возвращает TEXT("Ongoing")
54   Ветка ETriggerState::None
54     Возвращает TEXT("None")
57 Возвращает TEXT("Invalid")
```

<a id="sym-185849"></a>

## UInputTrigger::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 63 · function

```
ETriggerState UInputTrigger::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

AST · строки 63–66

```
65 Возвращает IsActuated(ModifiedValue) ? ETriggerState::Triggered : ETriggerState::None
```

<a id="sym-185850"></a>

## UInputTrigger::OnTriggerReinstanced

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 68 · function

```
void UInputTrigger::OnTriggerReinstanced(const UInputTrigger * OldTrigger)
```

AST · строки 68–80

```
70 Если (!OldTrigger)
72   Завершает вызов без значения
76 Вызывает check(OldTrigger->GetClass() == GetClass())
78 Записывает в LastValue значение OldTrigger->LastValue
79 Вызывает ReceiveTriggerReinstanced(OldTrigger)
```

<a id="sym-185851"></a>

## UInputTrigger::IsSupportedTriggerEvent

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 82 · function

```
bool UInputTrigger::IsSupportedTriggerEvent(const ETriggerEventsSupported SupportedEvents,const ETriggerEvent Event)
```

AST · строки 82–112

```
84 Если (SupportedEvents == ETriggerEventsSupported::All)
86   Возвращает true
88 Иначе
88   Если (SupportedEvents == ETriggerEventsSupported::None)
90     Возвращает false
94 Выбор ветви — switch (Event)
96   Ветка ETriggerEvent::Started
97     Возвращает EnumHasAnyFlags(SupportedEvents, ETriggerEventsSupported::Uninterruptible | ETriggerEventsSupported::Ongoing)
98   Ветка ETriggerEvent::Ongoing
99     Возвращает EnumHasAnyFlags(SupportedEvents, ETriggerEventsSupported::Uninterruptible | ETriggerEventsSupported::Ongoing)
100   Ветка ETriggerEvent::Canceled
101     Возвращает EnumHasAnyFlags(SupportedEvents, ETriggerEventsSupported::Ongoing)
103   Ветка ETriggerEvent::Triggered
104     Возвращает EnumHasAnyFlags(SupportedEvents, (ETriggerEventsSupported::Instant | ETriggerEventsSupported::Uninterruptible | ETriggerEventsSupported::Ongoing))
106   Ветка ETriggerEvent::Completed
107     Возвращает EnumHasAnyFlags(SupportedEvents, ETriggerEventsSupported::All)
108   Ветка ETriggerEvent::None
109   Ветка default
110     Возвращает false
```

<a id="sym-185852"></a>

## UInputTriggerTimedBase::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 114 · function

```
ETriggerState UInputTriggerTimedBase::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

AST · строки 114–131

```
116 Объявляет — ETriggerState State = ETriggerState::None;
119 Если (IsActuated(ModifiedValue))
121   Записывает в State значение ETriggerState::Ongoing
122   Записывает в HeldDuration значение CalculateHeldDuration(PlayerInput, DeltaTime)
124 Иначе
127   Записывает в HeldDuration значение 0.0f
130 Возвращает State
```

<a id="sym-185853"></a>

## UInputTriggerTimedBase::ReceiveTriggerReinstanced_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 133 · function

```
void UInputTriggerTimedBase::ReceiveTriggerReinstanced_Implementation(const UInputTrigger * OldTrigger)
```

AST · строки 133–139

```
135 Если (const UInputTriggerTimedBase* OldTimed = CastChecked<UInputTriggerTimedBase>(OldTrigger))
137   Записывает в HeldDuration значение OldTimed->HeldDuration
```

<a id="sym-185854"></a>

## UInputTriggerTimedBase::CalculateHeldDuration

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 141 · function

```
float UInputTriggerTimedBase::CalculateHeldDuration(const UEnhancedPlayerInput * const PlayerInput,const float DeltaTime) const
```

AST · строки 141–149

```
145 Объявляет — const float TimeDilation = PlayerInput ? PlayerInput->GetEffectiveTimeDilation() : 1.0f;
148 Возвращает HeldDuration + (!bAffectedByTimeDilation ? DeltaTime : DeltaTime * TimeDilation)
```

<a id="sym-185855"></a>

## UInputTriggerDown::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 154 · function

```
ETriggerState UInputTriggerDown::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

AST · строки 154–158

```
157 Возвращает IsActuated(ModifiedValue) ? ETriggerState::Triggered : ETriggerState::None
```

<a id="sym-185856"></a>

## UInputTriggerPressed::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 160 · function

```
ETriggerState UInputTriggerPressed::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

AST · строки 160–164

```
163 Возвращает IsActuated(ModifiedValue) && !IsActuated(LastValue) ? ETriggerState::Triggered : ETriggerState::None
```

<a id="sym-185857"></a>

## UInputTriggerReleased::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 166 · function

```
ETriggerState UInputTriggerReleased::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

AST · строки 166–181

```
169 Если (IsActuated(ModifiedValue))
171   Возвращает ETriggerState::Ongoing
175 Если (IsActuated(LastValue))
177   Возвращает ETriggerState::Triggered
180 Возвращает ETriggerState::None
```

<a id="sym-185858"></a>

## UInputTriggerHold::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 183 · function

```
ETriggerState UInputTriggerHold::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

AST · строки 183–197

```
186 Объявляет — ETriggerState State = Super::UpdateState_Implementation(PlayerInput, ModifiedValue, DeltaTime);
189 Объявляет — bool bIsFirstTrigger = !bTriggered;
190 Записывает в bTriggered значение HeldDuration >= HoldTimeThreshold
191 Если (bTriggered)
193   Возвращает (bIsFirstTrigger || !bIsOneShot) ? ETriggerState::Triggered : ETriggerState::None
196 Возвращает State
```

<a id="sym-185859"></a>

## UInputTriggerHold::ReceiveTriggerReinstanced_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 199 · function

```
void UInputTriggerHold::ReceiveTriggerReinstanced_Implementation(const UInputTrigger * OldTrigger)
```

AST · строки 199–207

```
201 Вызывает Super::ReceiveTriggerReinstanced_Implementation(OldTrigger)
203 Если (const UInputTriggerHold* OldHold = CastChecked<UInputTriggerHold>(OldTrigger))
205   Записывает в bTriggered значение OldHold->bTriggered
```

<a id="sym-185860"></a>

## UInputTriggerHoldAndRelease::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 209 · function

```
ETriggerState UInputTriggerHoldAndRelease::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

AST · строки 209–225

```
213 Объявляет — const float TickHeldDuration = CalculateHeldDuration(PlayerInput, DeltaTime);
216 Объявляет — ETriggerState State = Super::UpdateState_Implementation(PlayerInput, ModifiedValue, DeltaTime);
219 Если (TickHeldDuration >= HoldTimeThreshold && State == ETriggerState::None)
221   Записывает в State значение ETriggerState::Triggered
224 Возвращает State
```

<a id="sym-185861"></a>

## UInputTriggerTap::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 227 · function

```
ETriggerState UInputTriggerTap::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

AST · строки 227–246

```
229 Объявляет — float LastHeldDuration = HeldDuration;
232 Объявляет — ETriggerState State = Super::UpdateState_Implementation(PlayerInput, ModifiedValue, DeltaTime);
235 Если (IsActuated(LastValue) && State == ETriggerState::None && LastHeldDuration < TapReleaseTimeThreshold)
237   Записывает в State значение ETriggerState::Triggered
239 Иначе
239   Если (HeldDuration >= TapReleaseTimeThreshold)
242     Записывает в State значение ETriggerState::None
245 Возвращает State
```

<a id="sym-185862"></a>

## UInputTriggerRepeatedTap::UInputTriggerRepeatedTap

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 248 · function

```
UInputTriggerRepeatedTap::UInputTriggerRepeatedTap()
```

Выполняет присваивание bShouldAlwaysTick из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 248–255

```
254 Записывает в bShouldAlwaysTick значение true
```

<a id="sym-185863"></a>

## UInputTriggerRepeatedTap::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 257 · function

```
ETriggerState UInputTriggerRepeatedTap::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

AST · строки 257–329

```
259 Объявляет — const float LastHeldDuration = HeldDuration;
263 Объявляет — ETriggerState State = Super::UpdateState_Implementation(PlayerInput, ModifiedValue, DeltaTime);
265 Объявляет — const bool bHasSingleTap = IsActuated(LastValue) && // If the key was actuated last frame... State == ETriggerState::None && // and it now is not... LastHeldDuration < TapReleaseTimeThreshold;
270 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
273 Объявляет — const bool bIsWithinValidRepeatTimeRange = CurrentTime <= RepeatTime;
281 Записывает в State значение (NumberOfTapsSinceLastTrigger > 0 || bAwaitingRepeatTap || (bHasSingleTap && IsActuated(LastValue))) ? ETriggerState::Ongoing : State
285 Если (!bIsWithinValidRepeatTimeRange && (NumberOfTapsSinceLastTrigger > 0 || bAwaitingRepeatTap))
287   Записывает в State значение ETriggerState::None
290 Иначе
290   Если (HeldDuration >= TapReleaseTimeThreshold)
292     Записывает в State значение ETriggerState::None
296   Иначе
296     Если (bHasSingleTap && bIsWithinValidRepeatTimeRange)
298       Операция — ++NumberOfTapsSinceLastTrigger
299       Объявляет — const bool bHasReachedRepeatThreshold = NumberOfTapsSinceLastTrigger >= (NumberOfTapsWhichTriggerRepeat - 1);
301       Если (bHasReachedRepeatThreshold)
303         Записывает в State значение ETriggerState::Triggered
305       Иначе
307         Записывает в State значение ETriggerState::Ongoing
313 Если (bHasSingleTap)
315   Записывает в RepeatTime значение CurrentTime + RepeatDelay
316   Записывает в bAwaitingRepeatTap значение true
320 Если (State == ETriggerState::None || State == ETriggerState::Triggered)
322   Записывает в NumberOfTapsSinceLastTrigger значение 0
323   Записывает в bAwaitingRepeatTap значение false
326 Вызывает UE_LOGF(LogEnhancedInput, Verbose, "Repeated Tap InputState:  %d / %d taps :: %ls", NumberOfTapsSinceLastTrigger, NumberOfTapsWhichTriggerRepeat, *UE::Input::LexToString(State))
328 Возвращает State
```

<a id="sym-185864"></a>

## UInputTriggerRepeatedTap::GetDebugState

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 331 · function

```
FString UInputTriggerRepeatedTap::GetDebugState() const
```

AST · строки 331–334

```
333 Возвращает FString::Printf(TEXT("Repeated Taps:%d/%d"), NumberOfTapsSinceLastTrigger, NumberOfTapsWhichTriggerRepeat)
```

<a id="sym-185865"></a>

## UInputTriggerPulse::ReceiveTriggerReinstanced_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 336 · function

```
void UInputTriggerPulse::ReceiveTriggerReinstanced_Implementation(const UInputTrigger * OldTrigger)
```

AST · строки 336–344

```
338 Вызывает Super::ReceiveTriggerReinstanced_Implementation(OldTrigger)
340 Если (const UInputTriggerPulse* OldPulse = CastChecked<UInputTriggerPulse>(OldTrigger))
342   Записывает в TriggerCount значение OldPulse->TriggerCount
```

<a id="sym-185866"></a>

## UInputTriggerPulse::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 346 · function

```
ETriggerState UInputTriggerPulse::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

AST · строки 346–375

```
349 Объявляет — ETriggerState State = Super::UpdateState_Implementation(PlayerInput, ModifiedValue, DeltaTime);
351 Если (State == ETriggerState::Ongoing)
354   Если (TriggerLimit == 0 || TriggerCount < TriggerLimit)
357     Если (HeldDuration > (Interval * (bTriggerOnStart ? TriggerCount : TriggerCount + 1)))
359       Операция — ++TriggerCount
360       Записывает в State значение ETriggerState::Triggered
363   Иначе
365     Записывает в State значение ETriggerState::None
368 Иначе
371   Записывает в TriggerCount значение 0
374 Возвращает State
```

<a id="sym-185867"></a>

## UInputTriggerChordAction::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 378 · function

```
EDataValidationResult UInputTriggerChordAction::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 378–390

```
380 Объявляет — EDataValidationResult Result = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
383 Если (!ChordAction)
385   Записывает в Result значение EDataValidationResult::Invalid
386   Вызывает Context.AddError(LOCTEXT("NullChordedAction", "A valid action is required for the Chorded Action input trigger!"))
389 Возвращает Result
```

<a id="sym-185868"></a>

## UInputTriggerChordAction::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 393 · function

```
ETriggerState UInputTriggerChordAction::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

AST · строки 393–398

```
396 Объявляет — const FInputActionInstance* EventData = PlayerInput->FindActionInstanceData(ChordAction);
397 Возвращает EventData ? EventData->GetEvaluatedActionTriggerState() : ETriggerState::None
```

<a id="sym-185869"></a>

## UInputTriggerCombo::UInputTriggerCombo

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 402 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UInputTriggerCombo::UInputTriggerCombo()
```

Выполняет присваивание bShouldAlwaysTick из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 402–405

```
404 Записывает в bShouldAlwaysTick значение true
```

<a id="sym-185870"></a>

## UInputTriggerCombo::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 407 · function

```
ETriggerState UInputTriggerCombo::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

AST · строки 407–494

```
409 Если (ComboActions.IsEmpty())
411   Вызывает UE_LOGF(LogEnhancedInput, Warning, "A Combo Trigger has no combo actions and will not work properly!")
412   Возвращает ETriggerState::None
415 Если (const UInputAction* CurrentAction = ComboActions[CurrentComboStepIndex].ComboStepAction)
418   Перебор — for (FInputCancelAction InputCancelActionData : InputCancelActions)
420     Объявляет — const UInputAction* CancelAction = InputCancelActionData.CancelAction;
421     Если (CancelAction && CancelAction != CurrentAction)
423       Объявляет — const FInputActionInstance* CancelState = PlayerInput->FindActionInstanceData(CancelAction);
425       Если (CancelState && (InputCancelActionData.CancellationStates & static_cast<uint8>(CancelState->GetTriggerEvent())))
428         Записывает в CurrentComboStepIndex значение 0
429         Записывает в CurrentAction значение ComboActions[CurrentComboStepIndex].ComboStepAction
430         Выходит из ближайшего цикла или switch — break;
435   Перебор — for (FInputComboStepData ComboStep : ComboActions)
437     Если (ComboStep.ComboStepAction && ComboStep.ComboStepAction != CurrentAction)
439       Объявляет — const FInputActionInstance* CancelState = PlayerInput->FindActionInstanceData(ComboStep.ComboStepAction);
441       Если (CancelState && (ComboStep.ComboStepCompletionStates & static_cast<uint8>(CancelState->GetTriggerEvent())))
444         Записывает в CurrentComboStepIndex значение 0
445         Записывает в CurrentAction значение ComboActions[CurrentComboStepIndex].ComboStepAction
446         Выходит из ближайшего цикла или switch — break;
452   Если (CurrentComboStepIndex > 0)
454     Обновляет CurrentTimeBetweenComboSteps операцией += с DeltaTime
455     Если (CurrentTimeBetweenComboSteps >= ComboActions[CurrentComboStepIndex].TimeToPressKey)
457       Записывает в CurrentComboStepIndex значение 0
458       Записывает в CurrentAction значение ComboActions[CurrentComboStepIndex].ComboStepAction
462   Объявляет — const FInputActionInstance* CurrentState = PlayerInput->FindActionInstanceData(CurrentAction);
464   Если (CurrentState && (ComboActions[CurrentComboStepIndex].ComboStepCompletionStates & static_cast<uint8>(CurrentState->GetTriggerEvent())))
466     Операция — CurrentComboStepIndex++
467     Записывает в CurrentTimeBetweenComboSteps значение 0
469     Если (CurrentComboStepIndex >= ComboActions.Num())
471       Записывает в CurrentComboStepIndex значение 0
472       Возвращает ETriggerState::Triggered
476   Если (CurrentComboStepIndex > 0)
478     Возвращает ETriggerState::Ongoing
481   Если (UE::EnhancedInput::CVarCheckInitialStateForComboTrigger.GetValueOnAnyThread())
484     Объявляет — const FInputActionInstance* InitialState = PlayerInput->FindActionInstanceData(ComboActions[0].ComboStepAction);
485     Если (InitialState && InitialState->GetTriggerEvent() > ETriggerEvent::None)
487       Возвращает ETriggerState::Ongoing
491   Записывает в CurrentTimeBetweenComboSteps значение 0
493 Возвращает ETriggerState::None
```

<a id="sym-185871"></a>

## UInputTriggerCombo::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Private/InputTriggers.cpp, строка 497 · function

```
EDataValidationResult UInputTriggerCombo::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 497–531

```
499 Объявляет — EDataValidationResult Result = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
501 Вызывает Context.AddWarning(LOCTEXT("ComboTriggerDeprecated", "The input combo trigger is deprecated and will be removed in a future release"))
504 Если (ComboActions.IsEmpty())
506   Записывает в Result значение EDataValidationResult::Invalid
507   Вызывает Context.AddError(LOCTEXT("NoComboSteps", "There must be at least one combo step in the Combo Trigger!"))
511 Перебор — for (const FInputComboStepData& ComboStep : ComboActions)
513   Если (ComboStep.ComboStepCompletionStates == 0)
515     Записывает в Result значение EDataValidationResult::Invalid
516     Вызывает Context.AddError(FText::Format(LOCTEXT("NoCompletionStates", "There must be at least one completion state in ComboStep Completion States in the {0} combo step in order to progress the combo!"), FText::FromString(ComboStep.ComboStepAction.GetName())))
521 Перебор — for (const FInputCancelAction& CancelAction : InputCancelActions)
523   Если (CancelAction.CancellationStates == 0)
525     Записывает в Result значение EDataValidationResult::Invalid
526     Вызывает Context.AddError(FText::Format(LOCTEXT("NoCancellationStates", "There must be at least one cancellation state in Cancellation States in the {0} cancel action in order to cancel the combo!"), FText::FromString(CancelAction.CancelAction.GetName())))
530 Возвращает Result
```

<a id="sym-185872"></a>

## UPlayerMappableInputConfig::UPlayerMappableInputConfig

Plugins/EnhancedInput/Source/EnhancedInput/Private/PlayerMappableInputConfig.cpp, строка 16 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UPlayerMappableInputConfig::UPlayerMappableInputConfig(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–22

```
17 Инициализирует — : Super(ObjectInitializer) , ConfigName(GetFName()) , ConfigDisplayName()
21 Вызывает ResetToDefault()
```

<a id="sym-185873"></a>

## UPlayerMappableInputConfig::ResetToDefault

Plugins/EnhancedInput/Source/EnhancedInput/Private/PlayerMappableInputConfig.cpp, строка 24 · function

```
void UPlayerMappableInputConfig::ResetToDefault()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-185874"></a>

## UPlayerMappableInputConfig::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Private/PlayerMappableInputConfig.cpp, строка 30 · function

```
EDataValidationResult UPlayerMappableInputConfig::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 30–71

```
32 Объявляет — EDataValidationResult Result = Super::IsDataValid(Context);
34 Если (ConfigName == NAME_None)
36   Объявляет — FFormatNamedArguments Args;
37   Вызывает Args.Add(TEXT("AssetPath"), FText::FromString(GetPathName()))
38   Объявляет — const FText NoNameError = FText::Format(LOCTEXT("NoNameError", "'{AssetPath}' does not have a valid ConfigName!"), Args);
39   Вызывает Context.AddError(NoNameError)
41   Записывает в Result значение CombineDataValidationResults(Result, EDataValidationResult::Invalid)
45 Перебор — for (const TPair<TObjectPtr<UInputMappingContext>, int32>& ContextPair : Contexts)
47   Если (UInputMappingContext* IMC = ContextPair.Key.Get())
49     Записывает в Result значение CombineDataValidationResults(Result, IMC->IsDataValid(Context))
50     Если (Result == EDataValidationResult::Invalid)
52       Объявляет — FFormatNamedArguments Args;
53       Вызывает Args.Add(TEXT("AssetPath"), FText::FromString(IMC->GetPathName()))
54       Объявляет — const FText NoMappingError = FText::Format(LOCTEXT("NoNamePlayerMappingError", "'{AssetPath}' has an invalid mapping."), Args);
55       Вызывает Context.AddError(NoMappingError)
58   Иначе
60     Записывает в Result значение CombineDataValidationResults(Result, EDataValidationResult::Invalid)
62     Объявляет — FFormatNamedArguments Args;
63     Вызывает Args.Add(TEXT("AssetPath"), FText::FromString(GetPathName()))
65     Объявляет — const FText NullContextError = FText::Format(LOCTEXT("NullContextError", "There is a null mapping context in '{AssetPath}'"), Args);
66     Вызывает Context.AddError(NullContextError)
70 Возвращает CombineDataValidationResults(Result, EDataValidationResult::Valid)
```

<a id="sym-185875"></a>

## UPlayerMappableInputConfig::ForEachDefaultPlayerMappableKey

Plugins/EnhancedInput/Source/EnhancedInput/Private/PlayerMappableInputConfig.cpp, строка 75 · function

```
void UPlayerMappableInputConfig::ForEachDefaultPlayerMappableKey(TFunctionRef<void (const FEnhancedActionKeyMapping &)> Operation) const
```

AST · строки 75–90

```
77 Перебор — for (const TPair<TObjectPtr<UInputMappingContext>, int32>& ContextPair: Contexts)
79   Если (const UInputMappingContext* IMC = ContextPair.Key.Get())
81     Перебор — for(const FEnhancedActionKeyMapping& Mapping : IMC->GetMappings())
83       Если (Mapping.IsPlayerMappable())
85         Вызывает Operation(Mapping)
```

<a id="sym-185876"></a>

## UPlayerMappableInputConfig::GetPlayerMappableKeys

Plugins/EnhancedInput/Source/EnhancedInput/Private/PlayerMappableInputConfig.cpp, строка 92 · function

```
TArray<FEnhancedActionKeyMapping> UPlayerMappableInputConfig::GetPlayerMappableKeys() const
```

AST · строки 92–103

```
94 Объявляет — TArray<FEnhancedActionKeyMapping> OutMappings;
95 Объявляет — auto GatherMappings = [&OutMappings](const FEnhancedActionKeyMapping& Options) { OutMappings.Add(Options); };
100 Вызывает ForEachDefaultPlayerMappableKey(GatherMappings)
102 Возвращает OutMappings
```

<a id="sym-185877"></a>

## UPlayerMappableInputConfig::GetPlayerMappableKeys::__anonae9182f00102

Plugins/EnhancedInput/Source/EnhancedInput/Private/PlayerMappableInputConfig.cpp, строка 96 · function

```
UPlayerMappableInputConfig::GetPlayerMappableKeys::__anonae9182f00102(const FEnhancedActionKeyMapping& Options)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [&OutMappings]
97 Вызывает OutMappings.Add(Options)
```

<a id="sym-185878"></a>

## UPlayerMappableInputConfig::GetMappingByName

Plugins/EnhancedInput/Source/EnhancedInput/Private/PlayerMappableInputConfig.cpp, строка 105 · function

```
FEnhancedActionKeyMapping UPlayerMappableInputConfig::GetMappingByName(const FName MappingName) const
```

AST · строки 105–117

```
107 Объявляет — FEnhancedActionKeyMapping OutMapping;
109 Объявляет — TArray<FEnhancedActionKeyMapping> MappableKeys = GetPlayerMappableKeys();
110 Объявляет — FEnhancedActionKeyMapping* ExistingMapping = MappableKeys.FindByPredicate([MappingName](const FEnhancedActionKeyMapping& Mapping) { return Mapping.GetMappingName() == MappingName; });
112 Если (ExistingMapping)
114   Записывает в OutMapping значение *ExistingMapping
116 Возвращает OutMapping
```

<a id="sym-185879"></a>

## UPlayerMappableInputConfig::GetMappingByName::__anonae9182f00202

Plugins/EnhancedInput/Source/EnhancedInput/Private/PlayerMappableInputConfig.cpp, строка 110 · function

```
UPlayerMappableInputConfig::GetMappingByName::__anonae9182f00202(const FEnhancedActionKeyMapping& Mapping)
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — [MappingName]
110 Возвращает Mapping.GetMappingName() == MappingName
```

<a id="sym-185880"></a>

## UPlayerMappableInputConfig::GetKeysBoundToAction

Plugins/EnhancedInput/Source/EnhancedInput/Private/PlayerMappableInputConfig.cpp, строка 119 · function

```
TArray<FEnhancedActionKeyMapping> UPlayerMappableInputConfig::GetKeysBoundToAction(const UInputAction * InAction) const
```

AST · строки 119–133

```
121 Объявляет — TArray<FEnhancedActionKeyMapping> OutMappings;
122 Объявляет — auto GatherMappings = [&OutMappings, InAction](const FEnhancedActionKeyMapping& Options) { if(Options.Action == InAction) { OutMappings.Add(Options); } };
130 Вызывает ForEachDefaultPlayerMappableKey(GatherMappings)
132 Возвращает OutMappings
```

<a id="sym-185881"></a>

## UPlayerMappableInputConfig::GetKeysBoundToAction::__anonae9182f00302

Plugins/EnhancedInput/Source/EnhancedInput/Private/PlayerMappableInputConfig.cpp, строка 123 · function

```
UPlayerMappableInputConfig::GetKeysBoundToAction::__anonae9182f00302(const FEnhancedActionKeyMapping& Options)
```

Лямбда AST · строки 123–128

```
122 Захват лямбды — [&OutMappings, InAction]
124 Если (Options.Action == InAction)
126   Вызывает OutMappings.Add(Options)
```

<a id="sym-185882"></a>

## UPlayerMappableKeySettings::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Private/PlayerMappableKeySettings.cpp, строка 14 · function

```
EDataValidationResult UPlayerMappableKeySettings::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 14–23

```
16 Объявляет — EDataValidationResult Result = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
17 Если (Name == NAME_None)
19   Записывает в Result значение EDataValidationResult::Invalid
20   Вызывает Context.AddError(LOCTEXT("InvalidPlayerMappableKeySettingsName", "A Player Mappable Key Settings must have a valid 'Name'"))
22 Возвращает Result
```

<a id="sym-185883"></a>

## UPlayerMappableKeySettings::PostLoad

Plugins/EnhancedInput/Source/EnhancedInput/Private/PlayerMappableKeySettings.cpp, строка 26 · function

```
void UPlayerMappableKeySettings::PostLoad()
```

AST с фрагментами · строки 26–43

```
28 Вызывает UObject::PostLoad()
31 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!SupportedKeyProfiles.IsEmpty())
34 Перебор — for (const FGameplayTag& Tag : SupportedKeyProfiles)
36   Вызывает SupportedKeyProfileIds.Add(Tag.ToString())
40 Записывает в SupportedKeyProfiles значение FGameplayTagContainer::EmptyContainer
42 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-185884"></a>

## UPlayerMappableKeySettings::GetKnownMappingNames

Plugins/EnhancedInput/Source/EnhancedInput/Private/PlayerMappableKeySettings.cpp, строка 46 · function

```
const TArray<FName> & UPlayerMappableKeySettings::GetKnownMappingNames()
```

Границы Ctags · строки 46–60

```
48 Объявляет — static TArray<FName> OutNames;
49 Вызывает OutNames.Reset()
51 Цикл — for (TObjectIterator<UPlayerMappableKeySettings> Itr; Itr; ++Itr)
53   Если (IsValid(*Itr))
55     Вызывает OutNames.Add(Itr->Name)
59 Возвращает OutNames
```

<a id="sym-185885"></a>

## UE::EnhancedInput::DumpAllKeyProfilesToLog

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 47 · function

```
void UE::EnhancedInput::DumpAllKeyProfilesToLog(const TArray<FString> & Args)
```

AST · строки 47–60

```
50 Вызывает UEnhancedInputLibrary::ForEachSubsystem([Args](IEnhancedInputSubsystemInterface* Subsystem) { if (const UEnhancedInputUserSettings* Settings = Subsystem->GetUserSettings()) { if (const UEnhancedPlayerMappableKeyProfile* Profile = Settings->GetActiveKeyProfile()) { Profile->DumpProfileToLog(); } } })
```

<a id="sym-185886"></a>

## UE::EnhancedInput::DumpAllKeyProfilesToLog::__anona11f10300102

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 51 · function

```
UE::EnhancedInput::DumpAllKeyProfilesToLog::__anona11f10300102(IEnhancedInputSubsystemInterface* Subsystem)
```

Лямбда AST · строки 51–59

```
50 Захват лямбды — [Args]
52 Если (const UEnhancedInputUserSettings* Settings = Subsystem->GetUserSettings())
54   Если (const UEnhancedPlayerMappableKeyProfile* Profile = Settings->GetActiveKeyProfile())
56     Вызывает Profile->DumpProfileToLog()
```

<a id="sym-185887"></a>

## UE::EnhancedInput::SaveAllKeyProfilesToSlot

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 62 · function

```
void UE::EnhancedInput::SaveAllKeyProfilesToSlot(const TArray<FString> & Args)
```

AST · строки 62–71

```
64 Вызывает UEnhancedInputLibrary::ForEachSubsystem([Args](IEnhancedInputSubsystemInterface* Subsystem) { if (UEnhancedInputUserSettings* Settings = Subsystem->GetUserSettings()) { Settings->AsyncSaveSettings(); } })
```

<a id="sym-185888"></a>

## UE::EnhancedInput::SaveAllKeyProfilesToSlot::__anona11f10300202

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 65 · function

```
UE::EnhancedInput::SaveAllKeyProfilesToSlot::__anona11f10300202(IEnhancedInputSubsystemInterface* Subsystem)
```

Лямбда AST · строки 65–70

```
64 Захват лямбды — [Args]
66 Если (UEnhancedInputUserSettings* Settings = Subsystem->GetUserSettings())
68   Вызывает Settings->AsyncSaveSettings()
```

<a id="sym-185889"></a>

## UE::EnhancedInput::SetActiveKeyProfile

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 73 · function

```
void UE::EnhancedInput::SetActiveKeyProfile(const TArray<FString> & Args)
```

AST · строки 73–90

```
75 Если (!Args.IsValidIndex(0))
77   Вызывает UE_LOGF(LogEnhancedInput, Error, "EnhancedInput.SetActiveKeyProfile command failed - you must provide a desired key profile name! Example usage:\n\t EnhancedInput.SetActiveKeyProfile PresetA")
78   Завершает вызов без значения
81 Объявляет — const FString& DesiredKeyProfile = Args[0];
83 Вызывает UEnhancedInputLibrary::ForEachSubsystem([DesiredKeyProfile](IEnhancedInputSubsystemInterface* Subsystem) { if (UEnhancedInputUserSettings* Settings = Subsystem->GetUserSettings()) { Settings->SetActiveKeyProfile(DesiredKeyProfile); } })
```

<a id="sym-185890"></a>

## UE::EnhancedInput::SetActiveKeyProfile::__anona11f10300302

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 84 · function

```
UE::EnhancedInput::SetActiveKeyProfile::__anona11f10300302(IEnhancedInputSubsystemInterface* Subsystem)
```

Лямбда AST · строки 84–89

```
83 Захват лямбды — [DesiredKeyProfile]
85 Если (UEnhancedInputUserSettings* Settings = Subsystem->GetUserSettings())
87   Вызывает Settings->SetActiveKeyProfile(DesiredKeyProfile)
```

<a id="sym-185891"></a>

## FMapPlayerKeyArgs::FMapPlayerKeyArgs

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 112 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMapPlayerKeyArgs::FMapPlayerKeyArgs()
```

AST · строки 112–120

```
113 Инициализирует — : MappingName(NAME_None) , Slot(EPlayerMappableKeySlot::Unspecified) , NewKey(EKeys::Invalid) , HardwareDeviceId(NAME_None) , bCreateMatchingSlotIfNeeded(true) , bDeferOnSettingsChangedBroadcast (false)
119 Пустое тело функции.
```

<a id="sym-185892"></a>

## FPlayerKeyMapping::FPlayerKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 126 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FPlayerKeyMapping::FPlayerKeyMapping()
```

AST · строки 126–140

```
127 Инициализирует — : MappingName(NAME_None) , DisplayName(FText::GetEmpty()) , DisplayCategory(FText::GetEmpty()) , Slot(EPlayerMappableKeySlot::Unspecified) , bIsDirty(false) , DefaultKey(EKeys::Invalid) , CurrentKey(EKeys::Invalid) , HardwareDeviceId(FHardwareDeviceIdentifier::Invalid) PRAGMA_DISABLE_DEPRECATION_WARNINGS , AssociatedInputAction(nullptr) PRAGMA_ENABLE_DEPRECATION_WARNINGS , AssociatedInputActionSoft(nullptr)
139 Пустое тело функции.
```

<a id="sym-185893"></a>

## FPlayerKeyMapping::FPlayerKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 142 · function

```
FPlayerKeyMapping::FPlayerKeyMapping(const FEnhancedActionKeyMapping & OriginalMapping,EPlayerMappableKeySlot InSlot,const FHardwareDeviceIdentifier & InHardwareDevice)
```

AST · строки 142–159

```
146 Инициализирует — : MappingName(OriginalMapping.GetMappingName()) , DisplayName(OriginalMapping.GetDisplayName()) , DisplayCategory(OriginalMapping.GetDisplayCategory()) , Slot(InSlot) , bIsDirty(false) , DefaultKey(OriginalMapping.Key) , CurrentKey(OriginalMapping.Key) , HardwareDeviceId(InHardwareDevice) PRAGMA_DISABLE_DEPRECATION_WARNINGS , AssociatedInputAction(nullptr) PRAGMA_ENABLE_DEPRECATION_WARNINGS , AssociatedInputActionSoft(OriginalMapping.Action)
158 Пустое тело функции.
```

<a id="sym-185894"></a>

## FPlayerKeyMapping::FPlayerKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 161 · function

```
FPlayerKeyMapping::FPlayerKeyMapping(const FPlayerKeyMapping & Other)
```

AST · строки 161–172

```
163 Записывает в MappingName значение Other.MappingName
164 Записывает в DisplayName значение Other.DisplayName
165 Записывает в DisplayCategory значение Other.DisplayCategory
166 Записывает в Slot значение Other.Slot
167 Записывает в bIsDirty значение Other.bIsDirty
168 Записывает в DefaultKey значение Other.DefaultKey
169 Записывает в CurrentKey значение Other.CurrentKey
170 Записывает в HardwareDeviceId значение Other.HardwareDeviceId
171 Записывает в AssociatedInputActionSoft значение Other.AssociatedInputActionSoft
```

<a id="sym-185895"></a>

## FPlayerKeyMapping::IsCustomized

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 178 · function

```
bool FPlayerKeyMapping::IsCustomized() const
```

AST · строки 178–181

```
180 Возвращает (CurrentKey != DefaultKey)
```

<a id="sym-185896"></a>

## FPlayerKeyMapping::IsValid

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 183 · function

```
bool FPlayerKeyMapping::IsValid() const
```

AST · строки 183–186

```
185 Возвращает MappingName.IsValid() && CurrentKey.IsValid()
```

<a id="sym-185897"></a>

## FPlayerKeyMapping::GetCurrentKey

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 188 · function

```
const FKey & FPlayerKeyMapping::GetCurrentKey() const
```

Границы Ctags · строки 188–191

```
190 Возвращает IsCustomized() ? CurrentKey : DefaultKey
```

<a id="sym-185898"></a>

## FPlayerKeyMapping::GetDefaultKey

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 193 · function

```
const FKey & FPlayerKeyMapping::GetDefaultKey() const
```

Границы Ctags · строки 193–196

```
195 Возвращает DefaultKey
```

<a id="sym-185899"></a>

## FPlayerKeyMapping::ToString

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 198 · function

```
FString FPlayerKeyMapping::ToString() const
```

AST · строки 198–210

```
200 Объявляет — const UEnum* PlayerMappableEnumClass = StaticEnum<EPlayerMappableKeySlot>();
201 Вызывает check(PlayerMappableEnumClass)
202 Возвращает FString::Printf(TEXT("Mapping Name: '%s'  Slot: '%s'  Default Key: '%s'  Player Mapped Key: '%s'  HardwareDevice:  '%s'   AssociatedInputAction: '%s'"), *MappingName.ToString(), *PlayerMappableEnumClass->GetNameStringByValue(static_cast<int64>(Slot)), *DefaultKey.ToString(), *CurrentKey.ToString(), *HardwareDeviceId.ToString(), AssociatedInputActionSoft.IsValid() ? *AssociatedInputActionSoft.Get()->GetFName().ToString() : TEXT("NULL INPUT ACTION"))
```

<a id="sym-185900"></a>

## FPlayerKeyMapping::GetMappingName

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 212 · function

```
const FName FPlayerKeyMapping::GetMappingName() const
```

AST · строки 212–215

```
214 Возвращает MappingName
```

<a id="sym-185901"></a>

## FPlayerKeyMapping::GetDisplayName

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 217 · function

```
const FText & FPlayerKeyMapping::GetDisplayName() const
```

Границы Ctags · строки 217–220

```
219 Возвращает DisplayName
```

<a id="sym-185902"></a>

## FPlayerKeyMapping::GetDisplayCategory

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 222 · function

```
const FText & FPlayerKeyMapping::GetDisplayCategory() const
```

Границы Ctags · строки 222–225

```
224 Возвращает DisplayCategory
```

<a id="sym-185903"></a>

## FPlayerKeyMapping::GetSlot

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 227 · function

```
EPlayerMappableKeySlot FPlayerKeyMapping::GetSlot() const
```

AST · строки 227–230

```
229 Возвращает Slot
```

<a id="sym-185904"></a>

## FPlayerKeyMapping::GetHardwareDeviceId

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 232 · function

```
const FHardwareDeviceIdentifier & FPlayerKeyMapping::GetHardwareDeviceId() const
```

Границы Ctags · строки 232–235

```
234 Возвращает HardwareDeviceId
```

<a id="sym-185905"></a>

## FPlayerKeyMapping::GetPrimaryDeviceType

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 237 · function

```
EHardwareDevicePrimaryType FPlayerKeyMapping::GetPrimaryDeviceType() const
```

AST · строки 237–240

```
239 Возвращает HardwareDeviceId.PrimaryDeviceType
```

<a id="sym-185906"></a>

## FPlayerKeyMapping::GetHardwareDeviceSupportedFeatures

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 242 · function

```
EHardwareDeviceSupportedFeatures::Type FPlayerKeyMapping::GetHardwareDeviceSupportedFeatures() const
```

AST · строки 242–245

```
244 Возвращает static_cast<EHardwareDeviceSupportedFeatures::Type>(HardwareDeviceId.SupportedFeaturesMask)
```

<a id="sym-185907"></a>

## FPlayerKeyMapping::GetAssociatedInputAction

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 247 · function

```
const UInputAction * FPlayerKeyMapping::GetAssociatedInputAction() const
```

Возвращает результат AssociatedInputActionSoft.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает AssociatedInputActionSoft.Get()
```

<a id="sym-185908"></a>

## GetTypeHash

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 252 · function

```
uint32 GetTypeHash(const FPlayerKeyMapping & InMapping)
```

AST · строки 252–260

```
254 Объявляет — uint32 Hash = 0;
255 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InMapping.MappingName))
256 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InMapping.Slot))
257 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InMapping.CurrentKey))
258 Записывает в Hash значение HashCombine(Hash, GetTypeHash(InMapping.HardwareDeviceId))
259 Возвращает Hash
```

<a id="sym-185909"></a>

## FPlayerKeyMapping::ResetToDefault

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 262 · function

```
void FPlayerKeyMapping::ResetToDefault()
```

AST · строки 262–272

```
266 Если (IsCustomized())
268   Записывает в bIsDirty значение true
271 Записывает в CurrentKey значение DefaultKey
```

<a id="sym-185910"></a>

## FPlayerKeyMapping::SetCurrentKey

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 274 · function

```
void FPlayerKeyMapping::SetCurrentKey(const FKey & NewKey)
```

AST · строки 274–282

```
276 Если (NewKey != CurrentKey)
278   Записывает в bIsDirty значение true
281 Записывает в CurrentKey значение NewKey
```

<a id="sym-185911"></a>

## FPlayerKeyMapping::SetHardwareDeviceId

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 284 · function

```
void FPlayerKeyMapping::SetHardwareDeviceId(const FHardwareDeviceIdentifier & InDeviceId)
```

Выполняет присваивание HardwareDeviceId из InDeviceId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 284–287

```
286 Записывает в HardwareDeviceId значение InDeviceId
```

<a id="sym-185912"></a>

## FPlayerKeyMapping::UpdateMetadataFromActionKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 289 · function

```
void FPlayerKeyMapping::UpdateMetadataFromActionKeyMapping(const FEnhancedActionKeyMapping & OriginalMapping)
```

AST · строки 289–296

```
291 Вызывает ensure(OriginalMapping.IsPlayerMappable() && OriginalMapping.GetMappingName() == MappingName)
293 Записывает в DisplayCategory значение OriginalMapping.GetDisplayCategory()
294 Записывает в DisplayName значение OriginalMapping.GetDisplayName()
295 Записывает в AssociatedInputActionSoft значение OriginalMapping.Action
```

<a id="sym-185913"></a>

## FPlayerKeyMapping::UpdateDefaultKeyFromActionKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 298 · function

```
void FPlayerKeyMapping::UpdateDefaultKeyFromActionKeyMapping(const FEnhancedActionKeyMapping & OriginalMapping)
```

AST · строки 298–310

```
300 Вызывает ensure(OriginalMapping.IsPlayerMappable() && OriginalMapping.GetMappingName() == MappingName)
302 Записывает в DefaultKey значение OriginalMapping.Key
306 Если (!IsCustomized())
308   Записывает в bIsDirty значение false
```

<a id="sym-185914"></a>

## FPlayerKeyMapping::operator ==

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 312 · function

```
bool FPlayerKeyMapping::operator ==(const FPlayerKeyMapping & Other) const
```

AST · строки 312–320

```
314 Возвращает MappingName == Other.MappingName && Slot == Other.Slot && HardwareDeviceId == Other.HardwareDeviceId && CurrentKey == Other.CurrentKey && DefaultKey == Other.DefaultKey
```

<a id="sym-185915"></a>

## FPlayerKeyMapping::operator !=

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 322 · function

```
bool FPlayerKeyMapping::operator !=(const FPlayerKeyMapping & Other) const
```

AST · строки 322–325

```
324 Возвращает !FPlayerKeyMapping::operator==(Other)
```

<a id="sym-185916"></a>

## FPlayerKeyMapping::operator =

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 327 · function

```
FPlayerKeyMapping & FPlayerKeyMapping::operator =(FPlayerKeyMapping & Other)
```

Границы Ctags · строки 327–340

```
329 Записывает в MappingName значение Other.MappingName
330 Записывает в DisplayName значение Other.DisplayName
331 Записывает в DisplayCategory значение Other.DisplayCategory
332 Записывает в Slot значение Other.Slot
333 Записывает в bIsDirty значение Other.bIsDirty
334 Записывает в DefaultKey значение Other.DefaultKey
335 Записывает в CurrentKey значение Other.CurrentKey
336 Записывает в HardwareDeviceId значение Other.HardwareDeviceId
337 Записывает в AssociatedInputActionSoft значение Other.AssociatedInputActionSoft
339 Возвращает *this
```

<a id="sym-185917"></a>

## FPlayerKeyMapping::operator =

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 342 · function

```
FPlayerKeyMapping & FPlayerKeyMapping::operator =(const FPlayerKeyMapping & Other)
```

Границы Ctags · строки 342–355

```
344 Записывает в MappingName значение Other.MappingName
345 Записывает в DisplayName значение Other.DisplayName
346 Записывает в DisplayCategory значение Other.DisplayCategory
347 Записывает в Slot значение Other.Slot
348 Записывает в bIsDirty значение Other.bIsDirty
349 Записывает в DefaultKey значение Other.DefaultKey
350 Записывает в CurrentKey значение Other.CurrentKey
351 Записывает в HardwareDeviceId значение Other.HardwareDeviceId
352 Записывает в AssociatedInputActionSoft значение Other.AssociatedInputActionSoft
354 Возвращает *this
```

<a id="sym-185918"></a>

## FPlayerKeyMapping::IsDirty

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 357 · function

```
const bool FPlayerKeyMapping::IsDirty() const
```

AST · строки 357–360

```
359 Возвращает bIsDirty
```

<a id="sym-185919"></a>

## UEnhancedPlayerMappableKeyProfile::ResetToDefault

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 365 · function

```
void UEnhancedPlayerMappableKeyProfile::ResetToDefault()
```

AST · строки 365–377

```
368 Перебор — for (TPair<FName, FKeyMappingRow>& Pair : PlayerMappedKeys)
370   Перебор — for (FPlayerKeyMapping& Mapping : Pair.Value.Mappings)
372     Вызывает Mapping.ResetToDefault()
376 Вызывает UE_LOGF(LogEnhancedInput, Verbose, "Reset Player Mappable Key Profile '%ls' to default values", *ProfileIdentifierString)
```

<a id="sym-185920"></a>

## UEnhancedPlayerMappableKeyProfile::EquipProfile

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 379 · function

```
void UEnhancedPlayerMappableKeyProfile::EquipProfile()
```

Передаёт управление UE_LOGF с аргументами LogEnhancedInput, Verbose, "Equipping Player Mappable Key Profile '%ls'", *ProfileIdentifierString. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает UE_LOGF(LogEnhancedInput, Verbose, "Equipping Player Mappable Key Profile '%ls'", *ProfileIdentifierString)
```

<a id="sym-185921"></a>

## UEnhancedPlayerMappableKeyProfile::UnEquipProfile

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 384 · function

```
void UEnhancedPlayerMappableKeyProfile::UnEquipProfile()
```

Передаёт управление UE_LOGF с аргументами LogEnhancedInput, Verbose, "Unequipping Player Mappable Key Profile '%ls'", *ProfileIdentifierString. Сам вызов записан как отдельная инструкция.

AST · строки 384–387

```
386 Вызывает UE_LOGF(LogEnhancedInput, Verbose, "Unequipping Player Mappable Key Profile '%ls'", *ProfileIdentifierString)
```

<a id="sym-185922"></a>

## UEnhancedPlayerMappableKeyProfile::SetDisplayName

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 389 · function

```
void UEnhancedPlayerMappableKeyProfile::SetDisplayName(const FText & NewDisplayName)
```

Выполняет присваивание DisplayName из NewDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 389–392

```
391 Записывает в DisplayName значение NewDisplayName
```

<a id="sym-185923"></a>

## UEnhancedPlayerMappableKeyProfile::GetProfileIdentifer

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 395 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FGameplayTag & UEnhancedPlayerMappableKeyProfile::GetProfileIdentifer() const
```

Границы Ctags · строки 395–398

```
397 Возвращает ProfileIdentifier
```

<a id="sym-185924"></a>

## UEnhancedPlayerMappableKeyProfile::GetProfileIdString

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 401 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FString & UEnhancedPlayerMappableKeyProfile::GetProfileIdString() const
```

Границы Ctags · строки 401–404

```
403 Возвращает ProfileIdentifierString
```

<a id="sym-185925"></a>

## UEnhancedPlayerMappableKeyProfile::GetProfileDisplayName

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 406 · function

```
const FText & UEnhancedPlayerMappableKeyProfile::GetProfileDisplayName() const
```

Границы Ctags · строки 406–409

```
408 Возвращает DisplayName
```

<a id="sym-185926"></a>

## UEnhancedPlayerMappableKeyProfile::GetPlayerMappingRows

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 411 · function

```
const TMap<FName,FKeyMappingRow> & UEnhancedPlayerMappableKeyProfile::GetPlayerMappingRows() const
```

Границы Ctags · строки 411–414

```
413 Возвращает PlayerMappedKeys
```

<a id="sym-185927"></a>

## UEnhancedPlayerMappableKeyProfile::ResetMappingToDefault

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 416 · function

```
void UEnhancedPlayerMappableKeyProfile::ResetMappingToDefault(const FName InMappingName)
```

AST · строки 416–425

```
418 Если (FKeyMappingRow* MappingRow = FindKeyMappingRowMutable(InMappingName))
420   Перебор — for (FPlayerKeyMapping& Mapping : MappingRow->Mappings)
422     Вызывает Mapping.ResetToDefault()
```

<a id="sym-185928"></a>

## UEnhancedPlayerMappableKeyProfile::FindKeyMappingRowMutable

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 427 · function

```
FKeyMappingRow * UEnhancedPlayerMappableKeyProfile::FindKeyMappingRowMutable(const FName InMappingName)
```

AST · строки 427–430

```
429 Возвращает const_cast<FKeyMappingRow*>(FindKeyMappingRow(InMappingName))
```

<a id="sym-185929"></a>

## UEnhancedPlayerMappableKeyProfile::FindKeyMappingRow

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 432 · function

```
const FKeyMappingRow * UEnhancedPlayerMappableKeyProfile::FindKeyMappingRow(const FName InMappingName) const
```

Возвращает результат PlayerMappedKeys.Find с аргументами InMappingName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает PlayerMappedKeys.Find(InMappingName)
```

<a id="sym-185930"></a>

## UEnhancedPlayerMappableKeyProfile::DumpProfileToLog

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 437 · function

```
void UEnhancedPlayerMappableKeyProfile::DumpProfileToLog() const
```

AST · строки 437–440

```
439 Вызывает UE_LOGF(LogEnhancedInput, Log, "%ls", *ToString())
```

<a id="sym-185931"></a>

## UEnhancedPlayerMappableKeyProfile::ToString

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 442 · function

```
FString UEnhancedPlayerMappableKeyProfile::ToString() const
```

AST · строки 442–459

```
444 Объявляет — TStringBuilder<1024> Builder;
445 Вызывает Builder.Appendf(TEXT("Key Profile '%s' has %d key mappings\n"), *ProfileIdentifierString, PlayerMappedKeys.Num())
447 Перебор — for (const TPair<FName, FKeyMappingRow>& Pair : PlayerMappedKeys)
449   Вызывает Builder.Append(Pair.Key.ToString())
451   Перебор — for (const FPlayerKeyMapping& Mapping : Pair.Value.Mappings)
453     Вызывает Builder.Append(Mapping.ToString())
454     Вызывает Builder.Append("\n\t")
458 Возвращает Builder.ToString()
```

<a id="sym-185932"></a>

## UEnhancedPlayerMappableKeyProfile::GetMappedKeysInRow

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 461 · function

```
int32 UEnhancedPlayerMappableKeyProfile::GetMappedKeysInRow(const FName MappingName,TArray<FKey> & OutKeys) const
```

AST · строки 461–477

```
463 Вызывает OutKeys.Reset()
465 Если (const FKeyMappingRow* MappingRow = FindKeyMappingRow(MappingName))
467   Перебор — for (const FPlayerKeyMapping& Mapping : MappingRow->Mappings)
469     Вызывает OutKeys.Add(Mapping.GetCurrentKey())
472 Иначе
474   Вызывает UE_LOGF(LogEnhancedInput, Verbose, "Player Mappable Key Profile '%ls' doesn't have any mappings for '%ls'", *ProfileIdentifierString, *MappingName.ToString())
476 Возвращает OutKeys.Num()
```

<a id="sym-185933"></a>

## UEnhancedPlayerMappableKeyProfile::GetPlayerMappedKeysForRebuildControlMappings

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 479 · function

```
int32 UEnhancedPlayerMappableKeyProfile::GetPlayerMappedKeysForRebuildControlMappings(const FEnhancedActionKeyMapping & DefaultMapping,TArray<FKey> & OutKeys) const
```

AST · строки 479–504

```
482 Если (!DefaultMapping.IsPlayerMappable())
484   Возвращает 0
487 Объявляет — FPlayerMappableKeyQueryOptions QueryOptions = {};
489 Записывает в QueryOptions.MappingName значение DefaultMapping.GetMappingName()
490 Записывает в QueryOptions.KeyToMatch значение DefaultMapping.Key
491 Записывает в QueryOptions.bMatchBasicKeyTypes значение true
492 Записывает в QueryOptions.bMatchKeyAxisType значение false
503 Возвращает QueryPlayerMappedKeys(QueryOptions, OutKeys)
```

<a id="sym-185934"></a>

## UEnhancedPlayerMappableKeyProfile::QueryPlayerMappedKeys

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 506 · function

```
int32 UEnhancedPlayerMappableKeyProfile::QueryPlayerMappedKeys(const FPlayerMappableKeyQueryOptions & Options,TArray<FKey> & OutKeys) const
```

AST · строки 506–526

```
508 Вызывает OutKeys.Reset()
510 Если (const FKeyMappingRow* MappingRow = FindKeyMappingRow(Options.MappingName))
512   Перебор — for (const FPlayerKeyMapping& PlayerMapping : MappingRow->Mappings)
514     Если (DoesMappingPassQueryOptions(PlayerMapping, Options))
516       Вызывает OutKeys.Add(PlayerMapping.GetCurrentKey())
520 Иначе
522   Вызывает UE_LOGF(LogEnhancedInput, Verbose, "Player Mappable Key Profile '%ls' doesn't have any mappings for '%ls'", *ProfileIdentifierString, *Options.MappingName.ToString())
525 Возвращает OutKeys.Num()
```

<a id="sym-185935"></a>

## UEnhancedPlayerMappableKeyProfile::DoesMappingPassQueryOptions

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 528 · function

```
bool UEnhancedPlayerMappableKeyProfile::DoesMappingPassQueryOptions(const FPlayerKeyMapping & PlayerMapping,const FPlayerMappableKeyQueryOptions & Options) const
```

AST · строки 528–589

```
530 Если (Options.KeyToMatch.IsValid())
532   Объявляет — const FKey& A = Options.KeyToMatch;
533   Объявляет — const FKey& B = PlayerMapping.GetCurrentKey();
536   Если (Options.bMatchBasicKeyTypes)
538     Объявляет — const bool bKeyTypesMatch = A.IsGamepadKey() == B.IsGamepadKey() && A.IsTouch() == B.IsTouch() && A.IsGesture() == B.IsGesture();
543     Если (!bKeyTypesMatch)
545       Возвращает false
549   Если (Options.bMatchKeyAxisType)
551     Объявляет — const bool bKeyAxisMatch = A.IsAxis1D() == B.IsAxis1D() && A.IsAxis2D() == B.IsAxis2D() && A.IsAxis3D() == B.IsAxis3D();
556     Если (!bKeyAxisMatch)
558       Возвращает false
565 Если (Options.SlotToMatch != EPlayerMappableKeySlot::Unspecified && Options.SlotToMatch != PlayerMapping.GetSlot())
568   Возвращает false
572 Объявляет — const FHardwareDeviceIdentifier& PlayerMappingDevice = PlayerMapping.GetHardwareDeviceId();
575 Если (Options.RequiredDeviceType != EHardwareDevicePrimaryType::Unspecified && Options.RequiredDeviceType != PlayerMappingDevice.PrimaryDeviceType)
578   Возвращает false
582 Если (Options.RequiredDeviceFlags != EHardwareDeviceSupportedFeatures::Type::Unspecified && !PlayerMappingDevice.HasAllSupportedFeatures(static_cast<EHardwareDeviceSupportedFeatures::Type>(Options.RequiredDeviceFlags)))
585   Возвращает false
588 Возвращает true
```

<a id="sym-185936"></a>

## UEnhancedPlayerMappableKeyProfile::GetMappingNamesForKey

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 591 · function

```
int32 UEnhancedPlayerMappableKeyProfile::GetMappingNamesForKey(const FKey & InKey,TArray<FName> & OutMappingNames) const
```

AST · строки 591–610

```
593 Вызывает OutMappingNames.Reset()
595 Перебор — for (const TPair<FName, FKeyMappingRow>& Pair : PlayerMappedKeys)
597   Перебор — for (const FPlayerKeyMapping& Mapping : Pair.Value.Mappings)
599     Если (Mapping.GetCurrentKey() == InKey)
603       Вызывает OutMappingNames.Add(Pair.Key)
604       Выходит из ближайшего цикла или switch — break;
609 Возвращает OutMappingNames.Num()
```

<a id="sym-185937"></a>

## FKeyMappingRow::HasAnyMappings

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 612 · function

```
bool FKeyMappingRow::HasAnyMappings() const
```

AST · строки 612–615

```
614 Возвращает !Mappings.IsEmpty()
```

<a id="sym-185938"></a>

## UEnhancedPlayerMappableKeyProfile::Serialize

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 617 · function

```
void UEnhancedPlayerMappableKeyProfile::Serialize(FArchive & Ar)
```

Передаёт управление Super::Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 617–621

```
620 Вызывает Super::Serialize(Ar)
```

<a id="sym-185939"></a>

## UEnhancedPlayerMappableKeyProfile::FindKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 623 · function

```
FPlayerKeyMapping * UEnhancedPlayerMappableKeyProfile::FindKeyMapping(const FMapPlayerKeyArgs & InArgs) const
```

AST · строки 623–637

```
626 Если (const FKeyMappingRow* MappingRow = PlayerMappedKeys.Find(InArgs.MappingName))
630   Объявляет — const FPlayerKeyMapping* Mapping = Algo::FindByPredicate(MappingRow->Mappings, [&InArgs](const FPlayerKeyMapping& Mapping) { return Mapping.GetSlot() == InArgs.Slot && Mapping.GetHardwareDeviceId().HardwareDeviceIdentifier == InArgs.HardwareDeviceId; });
634   Возвращает const_cast<FPlayerKeyMapping*>(Mapping)
636 Возвращает nullptr
```

<a id="sym-185940"></a>

## UEnhancedPlayerMappableKeyProfile::FindKeyMapping::__anona11f10300402

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 631 · function

```
UEnhancedPlayerMappableKeyProfile::FindKeyMapping::__anona11f10300402(const FPlayerKeyMapping& Mapping)
```

Лямбда AST · строки 631–633

```
630 Захват лямбды — [&InArgs]
632 Возвращает Mapping.GetSlot() == InArgs.Slot && Mapping.GetHardwareDeviceId().HardwareDeviceIdentifier == InArgs.HardwareDeviceId
```

<a id="sym-185941"></a>

## UEnhancedPlayerMappableKeyProfile::K2_FindKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 639 · function

```
void UEnhancedPlayerMappableKeyProfile::K2_FindKeyMapping(FPlayerKeyMapping & OutKeyMapping,const FMapPlayerKeyArgs & InArgs) const
```

AST · строки 639–649

```
641 Если (FPlayerKeyMapping* FoundMapping = FindKeyMapping(InArgs))
643   Записывает в OutKeyMapping значение *FoundMapping
645 Иначе
647   Записывает в OutKeyMapping значение FPlayerKeyMapping::InvalidMapping
```

<a id="sym-185942"></a>

## UEnhancedInputUserSettings::LoadOrCreateSettings

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 654 · function

```
UEnhancedInputUserSettings * UEnhancedInputUserSettings::LoadOrCreateSettings(ULocalPlayer * LocalPlayer)
```

AST · строки 654–717

```
656 Объявляет — UEnhancedInputUserSettings* Settings = nullptr;
658 Если (!LocalPlayer)
660   Вызывает UE_LOGF(LogEnhancedInput, Log, "Unable to determine an owning Local Player for the given Enhanced Player Input object")
661   Возвращает nullptr
664 Объявляет — const FString& SaveFileName = GetSaveFilename(LocalPlayer);
667 Если (UGameplayStatics::DoesSaveGameExist(SaveFileName, LocalPlayer->GetLocalPlayerIndex()))
669   Объявляет — USaveGame* Slot = UGameplayStatics::LoadGameFromSlot(SaveFileName, LocalPlayer->GetLocalPlayerIndex());
670   Записывает в Settings значение Cast<UEnhancedInputUserSettings>(Slot)
675 Объявляет — const UEnhancedInputDeveloperSettings* DevSettings = GetDefault<UEnhancedInputDeveloperSettings>();
676 Объявляет — UClass* SettingsClass = DevSettings->UserSettingsClass ? DevSettings->UserSettingsClass.Get() : UEnhancedInputUserSettings::StaticClass();
679 Если (!ensureMsgf(SettingsClass, TEXT("Invalid Enhanced Input User settings class!")))
681   Возвращает nullptr
685 Если (Settings == nullptr)
687   Записывает в Settings значение Cast<UEnhancedInputUserSettings>(UGameplayStatics::CreateSaveGameObject(SettingsClass))
692 Иначе
692   Если (Settings->GetClass() != SettingsClass)
694     Вызывает UE_LOGF( LogEnhancedInput, Log, "[%hs] Enhanced Input User Settings class has been changed from '%ls' to '%ls'. A new settings save object will be created (your saved settings will be reset). Override HandleSettingsClassChangedOnLoad_Impl to retain data.", __func__, *GetNameSafe(Settings->GetClass()), *GetNameSafe(SettingsClass))
701     Объявляет — UEnhancedInputUserSettings* NewSettingsObject = Cast<UEnhancedInputUserSettings>(UGameplayStatics::CreateSaveGameObject(SettingsClass));
704     Вызывает NewSettingsObject->HandleSettingsClassChangedOnLoad(Settings)
707     Записывает в Settings значение NewSettingsObject
710 Если (ensure(Settings))
712   Вызывает Settings->Initialize(LocalPlayer)
713   Вызывает Settings->ApplySettings()
716 Возвращает Settings
```

<a id="sym-185943"></a>

## UEnhancedInputUserSettings::Initialize

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 719 · function

```
void UEnhancedInputUserSettings::Initialize(ULocalPlayer * InLocalPlayer)
```

AST с фрагментами · строки 719–747

```
723 Если (InLocalPlayer == GetLocalPlayer())
725   Завершает вызов без значения
728 Записывает в OwningLocalPlayer значение InLocalPlayer
729 Вызывает ensureMsgf(OwningLocalPlayer.IsValid(), TEXT("UEnhancedInputUserSettings is missing an owning local player!"))
732 Если (!GetActiveKeyProfile())
734   Объявляет — const ULocalPlayer* LP = GetLocalPlayer();
736   Объявляет — FPlayerMappableKeyProfileCreationArgs Args = {};
737   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Args.ProfileIdentifier = UE::EnhancedInput::TAG_DefaultProfileIdentifier;
739   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Args.ProfileStringIdentifier = UE::EnhancedInput::DefaultProfileIdentifierString;
741   Записывает в Args.UserId значение LP ? LP->GetPlatformUserId() : PLATFORMUSERID_NONE
742   Записывает в Args.DisplayName значение UE::EnhancedInput::DefaultProfileDisplayName
743   Записывает в Args.bSetAsCurrentProfile значение true
745   Вызывает CreateNewKeyProfile(Args)
```

<a id="sym-185944"></a>

## UEnhancedInputUserSettings::ApplySettings

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 749 · function

```
void UEnhancedInputUserSettings::ApplySettings()
```

AST · строки 749–754

```
751 Вызывает UE_LOGF(LogEnhancedInput, Verbose, "Enhanced Input User Settings applied!")
753 Вызывает OnSettingsApplied.Broadcast()
```

<a id="sym-185945"></a>

## UEnhancedInputUserSettings::SaveSettings

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 756 · function

```
void UEnhancedInputUserSettings::SaveSettings()
```

AST · строки 756–767

```
758 Если (ULocalPlayer* OwningPlayer = GetLocalPlayer())
760   Вызывает UGameplayStatics::SaveGameToSlot(this, GetSaveFilename(OwningPlayer), OwningPlayer->GetLocalPlayerIndex())
761   Вызывает UE_LOGF(LogEnhancedInput, Verbose, "Enhanced Input User Settings saved!")
763 Иначе
765   Вызывает UE_LOGF(LogEnhancedInput, Warning, "Attempting to save Enhanced Input User settings without an owning local player!")
```

<a id="sym-185946"></a>

## UEnhancedInputUserSettings::AsyncSaveSettings

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 769 · function

```
void UEnhancedInputUserSettings::AsyncSaveSettings()
```

AST · строки 769–782

```
771 Если (const ULocalPlayer* OwningPlayer = GetLocalPlayer())
773   Объявляет — FAsyncSaveGameToSlotDelegate SavedDelegate;
774   Вызывает SavedDelegate.BindUObject(this, &UEnhancedInputUserSettings::OnAsyncSaveComplete)
776   Вызывает UGameplayStatics::AsyncSaveGameToSlot(this, GetSaveFilename(OwningPlayer), OwningPlayer->GetLocalPlayerIndex(), SavedDelegate)
778 Иначе
780   Вызывает UE_LOGF(LogEnhancedInput, Error, "[UEnhancedInputUserSettings::AsyncSaveSettings] Failed async save, there is no owning local player!")
```

<a id="sym-185947"></a>

## UEnhancedInputUserSettings::HandleSettingsClassChangedOnLoad

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 784 · function

```
void UEnhancedInputUserSettings::HandleSettingsClassChangedOnLoad(UEnhancedInputUserSettings * OldSettingsObject)
```

AST · строки 784–794

```
787 Вызывает check(OldSettingsObject)
790 Вызывает check(OldSettingsObject->GetClass() != GetClass())
793 Вызывает HandleSettingsClassChangedOnLoad_Impl(OldSettingsObject)
```

<a id="sym-185948"></a>

## UEnhancedInputUserSettings::HandleSettingsClassChangedOnLoad_Impl

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 796 · function

```
void UEnhancedInputUserSettings::HandleSettingsClassChangedOnLoad_Impl(UEnhancedInputUserSettings * OldSettingsObject)
```

AST · строки 796–812

```
801 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CurrentProfileIdentifier = OldSettingsObject->CurrentProfileIdentifier;
803 Записывает в SavedKeyProfiles значение OldSettingsObject->SavedKeyProfiles
804 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CurrentProfileIdentifierString = OldSettingsObject->CurrentProfileIdentifierString;
807 Записывает в SavedKeyProfilesMap значение OldSettingsObject->SavedKeyProfilesMap
```

<a id="sym-185949"></a>

## UEnhancedInputUserSettings::GetSaveFilename

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 814 · function

```
FString UEnhancedInputUserSettings::GetSaveFilename(const ULocalPlayer * LP)
```

AST · строки 814–822

```
816 Вызывает check(LP)
818 Объявляет — UEnhancedPlayerInput* PlayerInput = LP->GetSubsystem<UEnhancedInputLocalPlayerSubsystem>()->GetPlayerInput();
819 Вызывает check(PlayerInput)
821 Возвращает PlayerInput->GetUserSettingsSaveFileName()
```

<a id="sym-185950"></a>

## UEnhancedInputUserSettings::OnAsyncSaveComplete

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 824 · function

```
void UEnhancedInputUserSettings::OnAsyncSaveComplete(const FString & SlotName,const int32 UserIndex,bool bSuccess)
```

AST · строки 824–834

```
826 Если (bSuccess)
828   Вызывает UE_LOGF(LogEnhancedInput, Log, "UEnhancedInputUserSettings::OnAsyncSaveComplete] Async save of slot '%ls' for user index '%d' completed successfully!", *SlotName, UserIndex)
830 Иначе
832   Вызывает UE_LOGF(LogEnhancedInput, Error, "[UEnhancedInputUserSettings::OnAsyncSaveComplete] Failed async save of slot '%ls' for user index '%d'", *SlotName, UserIndex)
```

<a id="sym-185951"></a>

## UE::EnhancedInput::operator <<

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 866 · function

```
FArchive & UE::EnhancedInput::operator <<(FArchive & Ar,FKeyMappingSaveData & Data)
```

Границы Ctags · строки 866–873

```
868 Операция — Ar << Data.ActionName
869 Операция — Ar << Data.CurrentKeyName
870 Операция — Ar << Data.HardwareDeviceId
871 Операция — Ar << Data.Slot
872 Возвращает Ar
```

<a id="sym-185952"></a>

## UE::EnhancedInput::operator <<

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 900 · function

```
FArchive & UE::EnhancedInput::operator <<(FArchive & Ar,FMappableKeysHeader & Header)
```

Границы Ctags · строки 900–918

```
904 Вызывает check(Ar.IsLoading())
907 Объявляет — FGameplayTag ProfileIdentifier;
908 Операция — Ar << ProfileIdentifier
909 Операция — Ar << Header.ClassPath
910 Операция — Ar << Header.ObjectPath
911 Операция — Ar << Header.DirtyMappings
915 Записывает в Header.ProfileIdentifierString значение ProfileIdentifier.ToString()
917 Возвращает Ar
```

<a id="sym-185953"></a>

## UE::EnhancedInput::FMappableKeysHeader::Serialize

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 923 · function

```
FArchive & UE::EnhancedInput::FMappableKeysHeader::Serialize(FArchive & Ar,FMappableKeysHeader & Header,const int32 Version)
```

Границы Ctags · строки 923–939

```
925 Операция — Ar << Header.ClassPath
926 Операция — Ar << Header.ObjectPath
927 Операция — Ar << Header.DirtyMappings
928 Операция — Ar << Header.ProfileIdentifierString
938 Возвращает Ar
```

<a id="sym-185954"></a>

## UEnhancedInputUserSettings::Serialize

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 948 · function

```
void UEnhancedInputUserSettings::Serialize(FArchive & Ar)
```

AST · строки 948–1126

```
953 Вызывает Super::Serialize(Ar)
955 Если (IsTemplate() || Ar.IsCountingMemory())
957   Завершает вызов без значения
960 Объявляет — int32 SaveVersion = UE::EnhancedInput::FPlayerMappableSaveVersion::Current;
961 Операция — Ar << SaveVersion
966 Вызывает ensure(SaveVersion <= UE::EnhancedInput::FPlayerMappableSaveVersion::Current)
968 Объявляет — TArray<UE::EnhancedInput::FMappableKeysHeader> Headers;
969 Если (Ar.IsSaving())
971   Объявляет — UObject* Outer = this;
973   Перебор — for (TPair<FString, UEnhancedPlayerMappableKeyProfile*> ProfilePair : SavedKeyProfilesMap)
975     Объявляет — UE::EnhancedInput::FMappableKeysHeader Header = { .ProfileIdentifierString = ProfilePair.Key, .ClassPath = ProfilePair.Value->GetClass()->GetPathName(), .ObjectPath = ProfilePair.Value->GetPathName(Outer), .DirtyMappings = {} };
984     Перебор — for (TPair<FName, FKeyMappingRow>& MappingRow : ProfilePair.Value->PlayerMappedKeys)
986       Перебор — for (FPlayerKeyMapping& Mapping : MappingRow.Value.Mappings)
989         Если (Mapping.IsDirty() || Mapping.IsCustomized())
991           Вызывает Header.DirtyMappings.Push( { .ActionName = Mapping.MappingName, .CurrentKeyName = Mapping.CurrentKey.GetFName(), .HardwareDeviceId = Mapping.HardwareDeviceId, .Slot = Mapping.Slot })
1001           Записывает в Mapping.bIsDirty значение false
1006     Вызывает Headers.Push(Header)
1011 Если (Ar.IsLoading() && SaveVersion < UE::EnhancedInput::FPlayerMappableSaveVersion::ConvertProfileIdFromTagToString)
1013   Операция — Ar << (Headers)
1015 Иначе
1018   Объявляет — int32 NumberHeaders = Headers.Num();
1019   Операция — Ar << NumberHeaders
1022   Если (Ar.IsLoading())
1024     Вызывает Headers.AddZeroed(NumberHeaders)
1027   Цикл — for (int32 i = 0; i < NumberHeaders; ++i)
1029     Вызывает UE::EnhancedInput::FMappableKeysHeader::Serialize(Ar, Headers[i], SaveVersion)
1034 Если (Ar.IsLoading())
1042   Вызывает SavedKeyProfilesMap.Empty()
1044   Перебор — for (const UE::EnhancedInput::FMappableKeysHeader& Header : Headers)
1046     Если (const UClass* FoundClass = FindObject<UClass>(nullptr, *Header.ClassPath))
1048       Объявляет — UEnhancedPlayerMappableKeyProfile* NewProfile = NewObject<UEnhancedPlayerMappableKeyProfile>(/* outer */ this, /* class */ FoundClass);
1049       Записывает в NewProfile->ProfileIdentifierString значение Header.ProfileIdentifierString
1052       Вызывает SavedKeyProfilesMap.Add(Header.ProfileIdentifierString, NewProfile)
1055       Перебор — for (const UE::EnhancedInput::FKeyMappingSaveData& SavedKeyData : Header.DirtyMappings)
1057         Объявляет — FKeyMappingRow& MappingRow = NewProfile->PlayerMappedKeys.FindOrAdd(SavedKeyData.ActionName);
1059         Объявляет — FPlayerKeyMapping PlayerMapping = {};
1060         Записывает в PlayerMapping.MappingName значение SavedKeyData.ActionName
1061         Записывает в PlayerMapping.CurrentKey значение FKey(SavedKeyData.CurrentKeyName)
1062         Записывает в PlayerMapping.Slot значение SavedKeyData.Slot
1063         Записывает в PlayerMapping.HardwareDeviceId значение SavedKeyData.HardwareDeviceId
1065         Вызывает MappingRow.Mappings.Add(PlayerMapping)
1073       Если (const ULocalPlayer* LP = GetLocalPlayer())
1075         Записывает в NewProfile->OwningUserId значение LP->GetPlatformUserId()
1083 Объявляет — FString SavedObjectTerminator = TEXT("ObjectEnd");
1085 Перебор — for (const TPair<FString, TObjectPtr<UEnhancedPlayerMappableKeyProfile>>& ProfilePair : SavedKeyProfilesMap)
1089   Вызывает ProfilePair.Value->Serialize(Ar)
1092   Операция — Ar << SavedObjectTerminator
1104   Ветка препроцессора — #if WITH_EDITOR
1105     Вызывает UE_CLOGF(SavedObjectTerminator != TEXT("ObjectEnd"), LogEnhancedInput, Error, "Serialization size mismatch! Possible over-read or over-write of this buffer.")
1106     Ветка препроцессора — #else
1107       Если (!ensure(SavedObjectTerminator == TEXT("ObjectEnd")))
1109         Вызывает UE_LOGF(LogEnhancedInput, Error, "Serialization size mismatch! Possible over-read or over-write of this buffer.")
1110         Выходит из ближайшего цикла или switch — break;
1117 Если (Ar.IsLoading())
1121   Перебор — for (const TObjectPtr<const UInputMappingContext>& IMC : RegisteredMappingContexts)
1123     Вызывает RegisterInputMappingContextInternal(IMC)
```

<a id="sym-185955"></a>

## UEnhancedInputUserSettings::GetLocalPlayer

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1128 · function

```
ULocalPlayer * UEnhancedInputUserSettings::GetLocalPlayer() const
```

Возвращает результат OwningLocalPlayer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1128–1131

```
1130 Возвращает OwningLocalPlayer.Get()
```

<a id="sym-185956"></a>

## UEnhancedInputUserSettings::MapPlayerKey

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1133 · function

```
void UEnhancedInputUserSettings::MapPlayerKey(const FMapPlayerKeyArgs & InArgs,FGameplayTagContainer & FailureReason)
```

AST · строки 1133–1250

```
1135 Если (!InArgs.MappingName.IsValid())
1137   Вызывает FailureReason.AddTag(UE::EnhancedInput::TAG_InvalidMappingName)
1138   Завершает вызов без значения
1142 Объявляет — UEnhancedPlayerMappableKeyProfile* KeyProfile = !InArgs.ProfileIdString.IsEmpty() ? GetKeyProfileWithId(InArgs.ProfileIdString) : GetActiveKeyProfile();
1143 Если (!KeyProfile)
1145   Вызывает FailureReason.AddTag(UE::EnhancedInput::TAG_NoKeyProfile)
1146   Завершает вызов без значения
1150 Если (FPlayerKeyMapping* FoundMapping = KeyProfile->FindKeyMapping(InArgs))
1153   Вызывает FoundMapping->SetCurrentKey(InArgs.NewKey)
1154   Вызывает OnKeyMappingUpdated(FoundMapping, InArgs, false)
1156   Если (InArgs.bDeferOnSettingsChangedBroadcast && !DeferredSettingsChangedTimerHandle.IsValid())
1158     Если (UWorld* World = GetWorld())
1160       Объявляет — TWeakObjectPtr<UEnhancedInputUserSettings> WeakThis = this;
1161       Записывает в DeferredSettingsChangedTimerHandle значение World->GetTimerManager().SetTimerForNextTick(FTimerDelegate::CreateWeakLambda(this, [WeakThis] { if(WeakThis.IsValid()) { WeakThis->OnSettingsChanged.Broadcast(WeakThis.Get()); WeakThis->DeferredSettingsChangedTimerHandle.Invalidate(); } }))
1172   Иначе
1174     Вызывает OnSettingsChanged.Broadcast(this)
1178 Иначе
1178   Если (FKeyMappingRow* MappingRow = KeyProfile->FindKeyMappingRowMutable(InArgs.MappingName))
1184     Объявляет — const int32 NumMappings = MappingRow->Mappings.Num();
1185     Если (InArgs.bCreateMatchingSlotIfNeeded && NumMappings > 0)
1187       Объявляет — const FPlayerKeyMapping* ExistingMapping = MappingRow->Mappings.FindArbitraryElement();
1190       Объявляет — FPlayerKeyMapping PlayerMappingData = {};
1191       Записывает в PlayerMappingData.MappingName значение InArgs.MappingName
1192       Записывает в PlayerMappingData.Slot значение InArgs.Slot
1194       Записывает в PlayerMappingData.bIsDirty значение true
1197       Если (!InArgs.HardwareDeviceId.IsNone())
1199         Если (const UInputPlatformSettings* PlatformSettings = UInputPlatformSettings::Get())
1201           Если (const FHardwareDeviceIdentifier* Hardware = PlatformSettings->GetHardwareDeviceForClassName(InArgs.HardwareDeviceId))
1203             Записывает в PlayerMappingData.HardwareDeviceId значение *Hardware
1205           Иначе
1207             Вызывает UE_LOGF(LogEnhancedInput, Log, "[UEnhancedInputUserSettings::MapPlayerKey] Unable to find a matching Hardware Device Identifier with the HardwareDeviceId of '%ls'", *InArgs.HardwareDeviceId.ToString())
1214       Вызывает PlayerMappingData.SetCurrentKey(InArgs.NewKey)
1215       Записывает в PlayerMappingData.DisplayName значение ExistingMapping->DisplayName
1216       Записывает в PlayerMappingData.DisplayCategory значение ExistingMapping->DisplayCategory
1217       Записывает в PlayerMappingData.AssociatedInputActionSoft значение ExistingMapping->AssociatedInputActionSoft
1219       Объявляет — const FSetElementId SetElem = MappingRow->Mappings.Add(PlayerMappingData);
1220       Вызывает OnKeyMappingUpdated(&MappingRow->Mappings.Get(SetElem), InArgs, false)
1222       Если (InArgs.bDeferOnSettingsChangedBroadcast && !DeferredSettingsChangedTimerHandle.IsValid())
1224         Если (UWorld* World = GetWorld())
1226           Объявляет — TWeakObjectPtr<UEnhancedInputUserSettings> WeakThis = this;
1227           Записывает в DeferredSettingsChangedTimerHandle значение World->GetTimerManager().SetTimerForNextTick(FTimerDelegate::CreateWeakLambda(this, [WeakThis] { if(WeakThis.IsValid()) { WeakThis->OnSettingsChanged.Broadcast(WeakThis.Get()); WeakThis->DeferredSettingsChangedTimerHandle.Invalidate(); } }))
1238       Иначе
1240         Вызывает OnSettingsChanged.Broadcast(this)
1244   Иначе
1247     Вызывает FailureReason.AddTag(UE::EnhancedInput::TAG_NoMappingRowFound)
1248     Вызывает UE_LOGF(LogEnhancedInput, Warning, "[UEnhancedInputUserSettings::MapPlayerKey] Failed to map a player key for '%ls'", *InArgs.MappingName.ToString())
```

<a id="sym-185957"></a>

## UEnhancedInputUserSettings::MapPlayerKey::__anona11f10300502

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1163 · function

```
UEnhancedInputUserSettings::MapPlayerKey::__anona11f10300502
```

Лямбда AST · строки 1163–1169

```
1162 Захват лямбды — [WeakThis]
1164 Если (WeakThis.IsValid())
1166   Вызывает WeakThis->OnSettingsChanged.Broadcast(WeakThis.Get())
1167   Вызывает WeakThis->DeferredSettingsChangedTimerHandle.Invalidate()
```

<a id="sym-185958"></a>

## UEnhancedInputUserSettings::MapPlayerKey::__anona11f10300602

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1229 · function

```
UEnhancedInputUserSettings::MapPlayerKey::__anona11f10300602
```

Лямбда AST · строки 1229–1235

```
1228 Захват лямбды — [WeakThis]
1230 Если (WeakThis.IsValid())
1232   Вызывает WeakThis->OnSettingsChanged.Broadcast(WeakThis.Get())
1233   Вызывает WeakThis->DeferredSettingsChangedTimerHandle.Invalidate()
```

<a id="sym-185959"></a>

## UEnhancedInputUserSettings::UnMapPlayerKey

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1252 · function

```
void UEnhancedInputUserSettings::UnMapPlayerKey(const FMapPlayerKeyArgs & InArgs,FGameplayTagContainer & FailureReason)
```

AST · строки 1252–1307

```
1254 Если (!InArgs.MappingName.IsValid())
1256   Вызывает FailureReason.AddTag(UE::EnhancedInput::TAG_InvalidMappingName)
1257   Завершает вызов без значения
1261 Объявляет — UEnhancedPlayerMappableKeyProfile* KeyProfile = !InArgs.ProfileIdString.IsEmpty() ? GetKeyProfileWithId(InArgs.ProfileIdString) : GetActiveKeyProfile();
1262 Если (!KeyProfile)
1264   Вызывает FailureReason.AddTag(UE::EnhancedInput::TAG_NoKeyProfile)
1265   Завершает вызов без значения
1268 Если (FPlayerKeyMapping* FoundMapping = KeyProfile->FindKeyMapping(InArgs))
1271   Вызывает FoundMapping->ResetToDefault()
1274   Если (FoundMapping->IsDirty())
1276     Вызывает OnKeyMappingUpdated(FoundMapping, InArgs, true)
1278     Если (InArgs.bDeferOnSettingsChangedBroadcast && !DeferredSettingsChangedTimerHandle.IsValid())
1280       Если (UWorld* World = GetWorld())
1282         Объявляет — TWeakObjectPtr<UEnhancedInputUserSettings> WeakThis = this;
1283         Записывает в DeferredSettingsChangedTimerHandle значение World->GetTimerManager().SetTimerForNextTick(FTimerDelegate::CreateWeakLambda(this, [WeakThis] { if (WeakThis.IsValid()) { WeakThis->OnSettingsChanged.Broadcast(WeakThis.Get()); WeakThis->DeferredSettingsChangedTimerHandle.Invalidate(); } }))
1294     Иначе
1296       Вызывает OnSettingsChanged.Broadcast(this)
1300   Вызывает UE_LOGF(LogEnhancedInput, Verbose, "[UEnhancedInputUserSettings::MapPlayerKey] Reset keymapping to default: '%ls'", *FoundMapping->ToString())
1303 Иначе
1305   Вызывает FailureReason.AddTag(UE::EnhancedInput::TAG_NoMatchingMappings)
```

<a id="sym-185960"></a>

## UEnhancedInputUserSettings::UnMapPlayerKey::__anona11f10300702

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1285 · function

```
UEnhancedInputUserSettings::UnMapPlayerKey::__anona11f10300702
```

Лямбда AST · строки 1285–1291

```
1284 Захват лямбды — [WeakThis]
1286 Если (WeakThis.IsValid())
1288   Вызывает WeakThis->OnSettingsChanged.Broadcast(WeakThis.Get())
1289   Вызывает WeakThis->DeferredSettingsChangedTimerHandle.Invalidate()
```

<a id="sym-185961"></a>

## UEnhancedInputUserSettings::ResetAllPlayerKeysInRow

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1309 · function

```
void UEnhancedInputUserSettings::ResetAllPlayerKeysInRow(const FMapPlayerKeyArgs & InArgs,FGameplayTagContainer & FailureReason)
```

AST · строки 1309–1345

```
1311 Если (!InArgs.MappingName.IsValid())
1313   Вызывает FailureReason.AddTag(UE::EnhancedInput::TAG_InvalidMappingName)
1314   Завершает вызов без значения
1318 Объявляет — UEnhancedPlayerMappableKeyProfile* KeyProfile = !InArgs.ProfileIdString.IsEmpty() ? GetKeyProfileWithId(InArgs.ProfileIdString) : GetActiveKeyProfile();
1319 Если (!KeyProfile)
1321   Вызывает FailureReason.AddTag(UE::EnhancedInput::TAG_NoKeyProfile)
1322   Завершает вызов без значения
1325 Если (FKeyMappingRow* ExistingMappings = KeyProfile->PlayerMappedKeys.Find(InArgs.MappingName))
1327   Перебор — for (FPlayerKeyMapping& Mapping : ExistingMappings->Mappings)
1330     Вызывает Mapping.ResetToDefault()
1333     Если (Mapping.IsDirty())
1335       Вызывает OnKeyMappingUpdated(&Mapping, InArgs, true)
1336       Вызывает OnSettingsChanged.Broadcast(this)
1338     Вызывает UE_LOGF(LogEnhancedInput, Verbose, "[UEnhancedInputUserSettings::MapPlayerKey] Reset keymapping to default: '%ls'", *Mapping.ToString())
1341 Иначе
1343   Вызывает FailureReason.AddTag(UE::EnhancedInput::TAG_NoMatchingMappings)
```

<a id="sym-185962"></a>

## UEnhancedInputUserSettings::ResetKeyProfileToDefault

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1348 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UEnhancedInputUserSettings::ResetKeyProfileToDefault(const FGameplayTag & ProfileId,FGameplayTagContainer & FailureReason)
```

AST · строки 1348–1351

```
1350 Возвращает ResetKeyProfileIdToDefault(ProfileId.ToString(), FailureReason)
```

<a id="sym-185963"></a>

## UEnhancedInputUserSettings::ResetKeyProfileIdToDefault

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1354 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UEnhancedInputUserSettings::ResetKeyProfileIdToDefault(const FString & ProfileId,FGameplayTagContainer & FailureReason)
```

AST · строки 1354–1365

```
1356 Если (UEnhancedPlayerMappableKeyProfile* KeyProfile = GetKeyProfileWithId(ProfileId))
1358   Вызывает KeyProfile->ResetToDefault()
1359   Вызывает OnSettingsChanged.Broadcast(this)
1361 Иначе
1363   Вызывает FailureReason.AddTag(UE::EnhancedInput::TAG_NoKeyProfile)
```

<a id="sym-185964"></a>

## UEnhancedInputUserSettings::OnKeyMappingUpdated

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1367 · function

```
void UEnhancedInputUserSettings::OnKeyMappingUpdated(FPlayerKeyMapping * ChangedMapping,const FMapPlayerKeyArgs & InArgs,const bool bIsBeingUnmapped)
```

AST · строки 1367–1370

```
1368 Пустое тело функции.
```

<a id="sym-185965"></a>

## UEnhancedInputUserSettings::FindMappingsInRow

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1372 · function

```
const TSet<FPlayerKeyMapping> & UEnhancedInputUserSettings::FindMappingsInRow(const FName MappingName) const
```

Границы Ctags · строки 1372–1384

```
1374 Если (UEnhancedPlayerMappableKeyProfile* KeyProfile = GetActiveKeyProfile())
1376   Объявляет — FKeyMappingRow& ExistingMappings = KeyProfile->PlayerMappedKeys.FindOrAdd(MappingName);
1377   Возвращает ExistingMappings.Mappings
1380 Вызывает UE_LOGF(LogEnhancedInput, Error, "There is no current mappable key profile! No mappings will be returned.")
1382 Объявляет — static TSet<FPlayerKeyMapping> EmptyMappings;
1383 Возвращает EmptyMappings
```

<a id="sym-185966"></a>

## UEnhancedInputUserSettings::FindCurrentMappingForSlot

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1386 · function

```
const FPlayerKeyMapping * UEnhancedInputUserSettings::FindCurrentMappingForSlot(const FName ActionName,const EPlayerMappableKeySlot InSlot) const
```

AST · строки 1386–1399

```
1388 Объявляет — const TSet<FPlayerKeyMapping>& AllMappings = FindMappingsInRow(ActionName);
1389 Перебор — for (const FPlayerKeyMapping& Mapping : AllMappings)
1391   Если (Mapping.Slot == InSlot)
1393     Возвращает &Mapping
1397 Вызывает UE_LOGF(LogEnhancedInput, Warning, "No mappings could be found for action '%ls'", *ActionName.ToString())
1398 Возвращает nullptr
```

<a id="sym-185967"></a>

## UEnhancedInputUserSettings::FindInputActionForMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1401 · function

```
const UInputAction * UEnhancedInputUserSettings::FindInputActionForMapping(const FName MappingName) const
```

AST · строки 1401–1414

```
1403 Объявляет — const TSet<FPlayerKeyMapping>& AllMappings = FindMappingsInRow(MappingName);
1406 Перебор — for (const FPlayerKeyMapping& Mapping : AllMappings)
1408   Если (const UInputAction* Action = Mapping.GetAssociatedInputAction())
1410     Возвращает Action
1413 Возвращает nullptr
```

<a id="sym-185968"></a>

## UEnhancedInputUserSettings::SetKeyProfile

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1417 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UEnhancedInputUserSettings::SetKeyProfile(const FGameplayTag & InProfileId)
```

AST · строки 1417–1420

```
1419 Возвращает SetActiveKeyProfile(InProfileId.ToString())
```

<a id="sym-185969"></a>

## UEnhancedInputUserSettings::SetActiveKeyProfile

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1423 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UEnhancedInputUserSettings::SetActiveKeyProfile(const FString & InProfileId)
```

AST · строки 1423–1463

```
1425 Объявляет — const FString OriginalProfileId = GetActiveKeyProfileId();
1426 Объявляет — UEnhancedPlayerMappableKeyProfile* OriginalProfile = GetActiveKeyProfile();
1429 Если (InProfileId.Equals(OriginalProfileId))
1431   Вызывает UE_LOGF(LogEnhancedInput, Log, "Key profile '%ls' is already currently equipped. Nothing will happen.", *InProfileId)
1432   Возвращает false
1435 Если (const TObjectPtr<UEnhancedPlayerMappableKeyProfile>* NewProfile = SavedKeyProfilesMap.Find(InProfileId))
1438   Если (OriginalProfile)
1440     Вызывает OriginalProfile->UnEquipProfile()
1444   Вызывает NewProfile->Get()->EquipProfile()
1447   Записывает в CurrentProfileIdentifierString значение InProfileId
1453   Вызывает OnKeyProfileChanged.Broadcast(NewProfile->Get())
1455 Иначе
1457   Вызывает UE_LOGF(LogEnhancedInput, Error, "No profile with name '%ls' exists! Did you call CreateNewKeyProfile at any point?", *InProfileId)
1458   Возвращает false
1461 Вызывает UE_LOGF(LogEnhancedInput, Verbose, "Successfully changed Key Profile from '%ls' to '%ls'", *OriginalProfileId, *CurrentProfileIdentifierString)
1462 Возвращает true
```

<a id="sym-185970"></a>

## UEnhancedInputUserSettings::SetKeyProfileToDefault

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1465 · function

```
bool UEnhancedInputUserSettings::SetKeyProfileToDefault()
```

AST · строки 1465–1475

```
1467 Если (const UEnhancedPlayerMappableKeyProfile* DefaultProfile = GetDefaultKeyProfile())
1469   Возвращает SetActiveKeyProfile(DefaultProfile->GetProfileIdString())
1471 Иначе
1473   Возвращает false
```

<a id="sym-185971"></a>

## UEnhancedInputUserSettings::GetCurrentKeyProfileIdentifier

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1478 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FGameplayTag & UEnhancedInputUserSettings::GetCurrentKeyProfileIdentifier() const
```

Границы Ctags · строки 1478–1481

```
1480 Возвращает CurrentProfileIdentifier
```

<a id="sym-185972"></a>

## UEnhancedInputUserSettings::GetActiveKeyProfileId

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1484 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FString & UEnhancedInputUserSettings::GetActiveKeyProfileId() const
```

Границы Ctags · строки 1484–1487

```
1486 Возвращает CurrentProfileIdentifierString
```

<a id="sym-185973"></a>

## UEnhancedInputUserSettings::GetCurrentKeyProfile

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1490 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UEnhancedPlayerMappableKeyProfile * UEnhancedInputUserSettings::GetCurrentKeyProfile() const
```

Возвращает результат GetActiveKeyProfile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1490–1493

```
1492 Возвращает GetActiveKeyProfile()
```

<a id="sym-185974"></a>

## UEnhancedInputUserSettings::GetActiveKeyProfile

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1496 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UEnhancedPlayerMappableKeyProfile * UEnhancedInputUserSettings::GetActiveKeyProfile() const
```

AST · строки 1496–1499

```
1498 Возвращает GetKeyProfileWithId(GetActiveKeyProfileId())
```

<a id="sym-185975"></a>

## FPlayerMappableKeyProfileCreationArgs::FPlayerMappableKeyProfileCreationArgs

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1502 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FPlayerMappableKeyProfileCreationArgs::FPlayerMappableKeyProfileCreationArgs()
```

AST · строки 1502–1510

```
1503 Инициализирует — : ProfileType(GetDefault<UEnhancedInputDeveloperSettings>()->DefaultPlayerMappableKeyProfileClass.Get()) , ProfileIdentifier(FGameplayTag::EmptyTag) , ProfileStringIdentifier() , UserId(PLATFORMUSERID_NONE) , DisplayName(FText::GetEmpty()) , bSetAsCurrentProfile(true)
1509 Пустое тело функции.
```

<a id="sym-185976"></a>

## UEnhancedInputUserSettings::GetAllSavedKeyProfiles

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1514 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS const TMap<FGameplayTag,TObjectPtr<UEnhancedPlayerMappableKeyProfile>> & UEnhancedInputUserSettings::GetAllSavedKeyProfiles() const
```

Границы Ctags · строки 1514–1517

```
1516 Возвращает SavedKeyProfiles
```

<a id="sym-185977"></a>

## UEnhancedInputUserSettings::GetAllAvailableKeyProfiles

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1520 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const TMap<FString,TObjectPtr<UEnhancedPlayerMappableKeyProfile>> & UEnhancedInputUserSettings::GetAllAvailableKeyProfiles() const
```

Границы Ctags · строки 1520–1523

```
1522 Возвращает SavedKeyProfilesMap
```

<a id="sym-185978"></a>

## UEnhancedInputUserSettings::IsKeyProfileAvailable

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1525 · function

```
bool UEnhancedInputUserSettings::IsKeyProfileAvailable(const FString & ProfileId) const
```

Возвращает результат SavedKeyProfilesMap.Contains с аргументами ProfileId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1525–1528

```
1527 Возвращает SavedKeyProfilesMap.Contains(ProfileId)
```

<a id="sym-185979"></a>

## UEnhancedInputUserSettings::GetDefaultKeyProfile

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1530 · function

```
UEnhancedPlayerMappableKeyProfile * UEnhancedInputUserSettings::GetDefaultKeyProfile() const
```

AST · строки 1530–1537

```
1532 Если (const TObjectPtr<UEnhancedPlayerMappableKeyProfile>* Found = SavedKeyProfilesMap.Find(UE::EnhancedInput::DefaultProfileIdentifierString))
1534   Возвращает Found->Get()
1536 Возвращает nullptr
```

<a id="sym-185980"></a>

## UEnhancedInputUserSettings::CreateNewKeyProfile

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1539 · function

```
UEnhancedPlayerMappableKeyProfile * UEnhancedInputUserSettings::CreateNewKeyProfile(const FPlayerMappableKeyProfileCreationArgs & InArgs)
```

AST · строки 1539–1580

```
1541 Если (!InArgs.ProfileType)
1543   Вызывает UE_LOGF(LogEnhancedInput, Error, "Invalid ProfileType given CreateNewKeyProfile!")
1544   Возвращает nullptr
1547 Объявляет — UEnhancedPlayerMappableKeyProfile* OutProfile = GetKeyProfileWithId(InArgs.ProfileStringIdentifier);
1550 Если (OutProfile)
1552   Вызывает UE_LOGF(LogEnhancedInput, Warning, "A key profile with the name '%ls' already exists! Use a different name.", *InArgs.ProfileStringIdentifier)
1554 Иначе
1557   Записывает в OutProfile значение NewObject<UEnhancedPlayerMappableKeyProfile>(/* outer */ this, /* class */ InArgs.ProfileType)
1558   Записывает в OutProfile->ProfileIdentifierString значение InArgs.ProfileStringIdentifier
1559   Записывает в OutProfile->DisplayName значение InArgs.DisplayName
1560   Записывает в OutProfile->OwningUserId значение InArgs.UserId
1562   Вызывает SavedKeyProfilesMap.Add(InArgs.ProfileStringIdentifier, OutProfile)
1565   Перебор — for (const TObjectPtr<const UInputMappingContext>& IMC : RegisteredMappingContexts)
1567     Вызывает RegisterKeyMappingsToProfile(*OutProfile, IMC)
1572 Если (InArgs.bSetAsCurrentProfile)
1574   Вызывает SetActiveKeyProfile(InArgs.ProfileStringIdentifier)
1577 Вызывает UE_LOGF(LogEnhancedInput, Verbose, "Completed creation of key mapping profile '%ls'", *OutProfile->ProfileIdentifierString)
1579 Возвращает OutProfile
```

<a id="sym-185981"></a>

## UEnhancedInputUserSettings::GetKeyProfileWithIdentifier

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1583 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UEnhancedPlayerMappableKeyProfile * UEnhancedInputUserSettings::GetKeyProfileWithIdentifier(const FGameplayTag & ProfileId) const
```

AST · строки 1583–1586

```
1585 Возвращает GetKeyProfileWithId(ProfileId.ToString())
```

<a id="sym-185982"></a>

## UEnhancedInputUserSettings::GetKeyProfileWithId

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1589 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UEnhancedPlayerMappableKeyProfile * UEnhancedInputUserSettings::GetKeyProfileWithId(const FString & ProfileId) const
```

AST · строки 1589–1596

```
1591 Если (const TObjectPtr<UEnhancedPlayerMappableKeyProfile>* ExistingProfile = SavedKeyProfilesMap.Find(ProfileId))
1593   Возвращает ExistingProfile->Get()
1595 Возвращает nullptr
```

<a id="sym-185983"></a>

## UEnhancedInputUserSettings::RegisterInputMappingContexts

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1598 · function

```
bool UEnhancedInputUserSettings::RegisterInputMappingContexts(const TSet<UInputMappingContext * > & MappingContexts)
```

AST · строки 1598–1608

```
1600 Объявляет — bool bResult = false;
1602 Перебор — for (UInputMappingContext* IMC : MappingContexts)
1604   Обновляет bResult операцией &= с RegisterInputMappingContext(IMC)
1607 Возвращает bResult
```

<a id="sym-185984"></a>

## UEnhancedInputUserSettings::RegisterInputMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1610 · function

```
bool UEnhancedInputUserSettings::RegisterInputMappingContext(const UInputMappingContext * IMC)
```

AST · строки 1610–1629

```
1612 Если (!IMC)
1614   Вызывает UE_LOGF(LogEnhancedInput, Error, "Attempting to register a null mapping context with the user settings!")
1615   Вызывает ensure(false)
1616   Возвращает false
1620 Если (RegisteredMappingContexts.Contains(IMC))
1622   Возвращает false
1626 Вызывает RegisteredMappingContexts.Add(IMC)
1628 Возвращает RegisterInputMappingContextInternal(IMC)
```

<a id="sym-185985"></a>

## UEnhancedInputUserSettings::RegisterInputMappingContextInternal

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1631 · function

```
bool UEnhancedInputUserSettings::RegisterInputMappingContextInternal(const UInputMappingContext * IMC)
```

AST · строки 1631–1674

```
1633 Если (!IMC)
1635   Вызывает UE_LOGF(LogEnhancedInput, Error, "Attempting to register a null mapping context with the user settings!")
1636   Вызывает ensure(false)
1637   Возвращает false
1640 Объявляет — bool bResult = true;
1642 Объявляет — const ULocalPlayer* LP = GetLocalPlayer();
1645 Объявляет — const TArray<FString> ProfilesSpecifiedInMappingContext = IMC->GetProfilesWithOverridenMappings();
1646 Перебор — for (const FString& ProfileId : ProfilesSpecifiedInMappingContext)
1648   Если (SavedKeyProfilesMap.Contains(ProfileId))
1650     Переходит к следующей итерации — continue;
1653   Объявляет — FPlayerMappableKeyProfileCreationArgs Args = {};
1654   Записывает в Args.ProfileStringIdentifier значение ProfileId
1655   Записывает в Args.UserId значение LP ? LP->GetPlatformUserId() : PLATFORMUSERID_NONE
1656   Записывает в Args.DisplayName значение UE::EnhancedInput::DefaultProfileDisplayName
1657   Записывает в Args.bSetAsCurrentProfile значение false
1659   Вызывает CreateNewKeyProfile(Args)
1663 Перебор — for (TPair<FString, TObjectPtr<UEnhancedPlayerMappableKeyProfile>>& Pair : SavedKeyProfilesMap)
1665   Обновляет bResult операцией &= с RegisterKeyMappingsToProfile(*Pair.Value, IMC)
1668 Если (bResult)
1670   Вызывает OnMappingContextRegistered.Broadcast(IMC)
1673 Возвращает bResult
```

<a id="sym-185986"></a>

## UEnhancedInputUserSettings::RegisterKeyMappingsToProfile

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1676 · function

```
bool UEnhancedInputUserSettings::RegisterKeyMappingsToProfile(UEnhancedPlayerMappableKeyProfile & Profile,const UInputMappingContext * IMC)
```

AST · строки 1676–1779

```
1678 Если (!IMC)
1680   Вызывает UE_LOGF(LogEnhancedInput, Error, "Attempting to register a null mapping context with the user settings!")
1681   Вызывает ensure(false)
1682   Возвращает false
1685 Операция — typedef TMap<FName, EPlayerMappableKeySlot> FSlotCountToMappingNames;
1686 Объявляет — static TMap<FHardwareDeviceIdentifier, FSlotCountToMappingNames> MappingsPerDeviceTypes;
1687 Вызывает MappingsPerDeviceTypes.Reset()
1689 Перебор — for (const FEnhancedActionKeyMapping& KeyMapping : IMC->GetMappingsForProfile(Profile.GetProfileIdString()))
1692   Если (!KeyMapping.IsPlayerMappable())
1694     Переходит к следующей итерации — continue;
1698   Объявляет — const UPlayerMappableKeySettings* KeySettings = KeyMapping.GetPlayerMappableKeySettings();
1701   Если (KeySettings && !KeySettings->SupportedKeyProfileIds.IsEmpty() && !KeySettings->SupportedKeyProfileIds.Contains(Profile.GetProfileIdString()))
1703     Переходит к следующей итерации — continue;
1709   Объявляет — const FName MappingName = KeyMapping.GetMappingName();
1712   Объявляет — FKeyMappingRow& MappingRow = Profile.PlayerMappedKeys.FindOrAdd(MappingName);
1715   Объявляет — const FHardwareDeviceIdentifier MappingDeviceType = DetermineHardwareDeviceForActionMapping(KeyMapping, IMC);
1717   Объявляет — FSlotCountToMappingNames& MappingNameToSlotCount = MappingsPerDeviceTypes.FindOrAdd(MappingDeviceType);
1720   Объявляет — EPlayerMappableKeySlot& MappingSlot = MappingNameToSlotCount.FindOrAdd(MappingName);
1722   Объявляет — bool bUpdatedExistingMapping = false;
1724   Объявляет — static TArray<FSetElementId> MappingsRegistered;
1725   Вызывает MappingsRegistered.Reset()
1729   Цикл — for (auto It = MappingRow.Mappings.CreateIterator(); It; ++It)
1731     Объявляет — FPlayerKeyMapping& ExistingMapping = *It;
1740     Если (ExistingMapping.GetSlot() == MappingSlot && ExistingMapping.HardwareDeviceId.PrimaryDeviceType == MappingDeviceType.PrimaryDeviceType)
1742       Вызывает ExistingMapping.UpdateDefaultKeyFromActionKeyMapping(KeyMapping)
1743       Записывает в bUpdatedExistingMapping значение true
1748     Вызывает ExistingMapping.UpdateMetadataFromActionKeyMapping(KeyMapping)
1751     Вызывает MappingsRegistered.Emplace(It.GetId())
1756   Если (!bUpdatedExistingMapping)
1759     Объявляет — FSetElementId ElemId = MappingRow.Mappings.Add({ KeyMapping, MappingSlot, MappingDeviceType });
1762     Вызывает MappingsRegistered.Emplace(ElemId)
1765   Перебор — for (const FSetElementId& RegisteredMappingId : MappingsRegistered)
1767     Если (RegisteredMappingId.IsValidId())
1769       Вызывает OnKeyMappingRegisteredToProfile(&Profile, MappingRow.Mappings.Get(RegisteredMappingId), KeyMapping)
1774   Записывает в MappingSlot значение static_cast<EPlayerMappableKeySlot>(FMath::Min<uint8>(static_cast<uint8>(MappingSlot) + 1, static_cast<uint8>(EPlayerMappableKeySlot::Max)))
1777 Вызывает UE_LOGF(LogEnhancedInput, Verbose, "Registered IMC with UEnhancedInputUserSettings: %ls", *IMC->GetFName().ToString())
1778 Возвращает true
```

<a id="sym-185987"></a>

## UEnhancedInputUserSettings::OnKeyMappingRegistered

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1782 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UEnhancedInputUserSettings::OnKeyMappingRegistered(FPlayerKeyMapping & RegisteredMapping,const FEnhancedActionKeyMapping & SourceMapping)
```

AST · строки 1782–1785

```
1783 Пустое тело функции.
```

<a id="sym-185988"></a>

## UEnhancedInputUserSettings::OnKeyMappingRegisteredToProfile

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1788 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UEnhancedInputUserSettings::OnKeyMappingRegisteredToProfile(UEnhancedPlayerMappableKeyProfile * Profile,FPlayerKeyMapping & RegisteredMapping,const FEnhancedActionKeyMapping & SourceMapping)
```

AST с фрагментами · строки 1788–1796

```
1791 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnKeyMappingRegistered(RegisteredMapping, SourceMapping);
1793 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-185989"></a>

## UEnhancedInputUserSettings::DetermineHardwareDeviceForActionMapping

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1798 · function

```
FHardwareDeviceIdentifier UEnhancedInputUserSettings::DetermineHardwareDeviceForActionMapping(const FEnhancedActionKeyMapping & ActionMapping,const UInputMappingContext * IMC) const
```

AST · строки 1798–1801

```
1800 Возвращает FHardwareDeviceIdentifier::Invalid
```

<a id="sym-185990"></a>

## UEnhancedInputUserSettings::UnregisterInputMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1803 · function

```
bool UEnhancedInputUserSettings::UnregisterInputMappingContext(const UInputMappingContext * IMC)
```

AST · строки 1803–1806

```
1805 Возвращает RegisteredMappingContexts.Remove(IMC) != INDEX_NONE
```

<a id="sym-185991"></a>

## UEnhancedInputUserSettings::UnregisterInputMappingContexts

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1808 · function

```
bool UEnhancedInputUserSettings::UnregisterInputMappingContexts(const TSet<UInputMappingContext * > & MappingContexts)
```

AST · строки 1808–1818

```
1810 Объявляет — bool bResult = false;
1812 Перебор — for (UInputMappingContext* IMC : MappingContexts)
1814   Обновляет bResult операцией |= с UnregisterInputMappingContext(IMC)
1817 Возвращает bResult
```

<a id="sym-185992"></a>

## UEnhancedInputUserSettings::GetRegisteredInputMappingContexts

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1820 · function

```
const TSet<TObjectPtr<const UInputMappingContext>> & UEnhancedInputUserSettings::GetRegisteredInputMappingContexts() const
```

Границы Ctags · строки 1820–1823

```
1822 Возвращает RegisteredMappingContexts
```

<a id="sym-185993"></a>

## UEnhancedInputUserSettings::IsMappingContextRegistered

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1825 · function

```
bool UEnhancedInputUserSettings::IsMappingContextRegistered(const UInputMappingContext * IMC) const
```

Возвращает результат RegisteredMappingContexts.Contains с аргументами IMC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1825–1828

```
1827 Возвращает RegisteredMappingContexts.Contains(IMC)
```

<a id="sym-185994"></a>

## UEnhancedInputUserSettings::ShowDebugInfo

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1844 · function

```
void UEnhancedInputUserSettings::ShowDebugInfo(UCanvas * Canvas) const
```

AST · строки 1844–1891

```
1846 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1848   Если (!Canvas)
1850     Завершает вызов без значения
1853   Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
1855   Объявляет — const ULocalPlayer* LP = GetLocalPlayer();
1859   Вызывает DisplayDebugManager.SetFont(GEngine->GetLargeFont())
1860   Вызывает DisplayDebugManager.SetDrawColor(UE::EnhancedInput::DebugColors::HeaderColor)
1861   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("\n\nInput User Settings (%s)\n------------------------------"), *GetNameSafe(GetClass())))
1866   Вызывает DisplayDebugManager.SetDrawColor(UE::EnhancedInput::DebugColors::TitleColor)
1867   Вызывает DisplayDebugManager.DrawString(TEXT("\t Local Player:"))
1869   Если (!LP)
1871     Вызывает DisplayDebugManager.SetDrawColor(UE::EnhancedInput::DebugColors::ErrorColor)
1872     Вызывает DisplayDebugManager.DrawString(TEXT("Invalid Local Player on the Input User Settings!"))
1873     Завершает вызов без значения
1875   Иначе
1877     Вызывает DisplayDebugManager.SetDrawColor(UE::EnhancedInput::DebugColors::NormalColor)
1878     Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("\t \t %s \n \t PlatformUserId: %d"), *LP->GetFName().ToString(), LP->GetPlatformUserId().GetInternalId()))
1882   Вызывает ShowDebugInfoInternal(Canvas)
1886   Вызывает DisplayDebugManager.SetDrawColor(UE::EnhancedInput::DebugColors::HeaderColor)
1887   Вызывает DisplayDebugManager.DrawString(TEXT("----------------------------\n(end of Input User Settings)\n------------------------------\n"))
```

<a id="sym-185995"></a>

## UEnhancedInputUserSettings::ShowDebugInfoInternal

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1893 · function

```
void UEnhancedInputUserSettings::ShowDebugInfoInternal(UCanvas * Canvas) const
```

AST · строки 1893–1968

```
1895 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1896   Вызывает check(Canvas)
1898   Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
1900   Вызывает DisplayDebugManager.SetDrawColor(UE::EnhancedInput::DebugColors::TitleColor)
1901   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Player Key Profiles")))
1902   Вызывает DisplayDebugManager.SetDrawColor(UE::EnhancedInput::DebugColors::NormalColor)
1905   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("\t There are '%d' saved key profiles"), SavedKeyProfilesMap.Num()))
1908   Если (UEnhancedPlayerMappableKeyProfile* CurrentProfile = GetActiveKeyProfile())
1910     Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("\t Currently Active Profile: %s (%s)"), *CurrentProfile->GetProfileIdString(), *GetNameSafe(CurrentProfile->GetClass())))
1912   Иначе
1914     Вызывает DisplayDebugManager.SetDrawColor(UE::EnhancedInput::DebugColors::ErrorColor)
1915     Вызывает DisplayDebugManager.DrawString(TEXT("There is no currently active profile!"))
1919   Перебор — for (const TPair<FString, TObjectPtr<UEnhancedPlayerMappableKeyProfile>>& ProfilePair : SavedKeyProfilesMap)
1921     Объявляет — UEnhancedPlayerMappableKeyProfile* Profile = ProfilePair.Value;
1922     Если (!Profile)
1924       Переходит к следующей итерации — continue;
1927     Объявляет — const UEnum* const SlotEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/EnhancedInput.EPlayerMappableKeySlot"));
1928     Объявляет — const auto& GetSlotString = [&SlotEnum](const EPlayerMappableKeySlot Value) -> FString { if (!SlotEnum) { return TEXT("Unknown Slot Enum State!"); } return SlotEnum->GetNameStringByValue(static_cast<int64>(Value)); };
1938     Вызывает DisplayDebugManager.SetDrawColor(UE::EnhancedInput::DebugColors::TitleColor)
1939     Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Profile: %s (%s)\n"), *Profile->GetProfileIdString(), *GetNameSafe(Profile->GetClass())))
1941     Вызывает DisplayDebugManager.SetDrawColor(UE::EnhancedInput::DebugColors::NormalColor)
1942     Вызывает DisplayDebugManager.DrawString(TEXT("\t -------------------- "))
1944     Вызывает DisplayDebugManager.SetDrawColor(UE::EnhancedInput::DebugColors::TitleColor)
1945     Вызывает DisplayDebugManager.DrawString(TEXT("\t Player Key Mappings:\n"))
1947     Перебор — for (const TPair<FName, FKeyMappingRow>& Pair : Profile->PlayerMappedKeys)
1949       Вызывает DisplayDebugManager.SetDrawColor(UE::EnhancedInput::DebugColors::KeyMappingRow)
1950       Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Mapping Row: '%s' \t \t has '%d' Mappings"), *Pair.Key.ToString(), Pair.Value.Mappings.Num()))
1952       Перебор — for (const FPlayerKeyMapping& Mapping : Pair.Value.Mappings)
1954         Объявляет — TStringBuilder<1024> Builder;
1955         Вызывает Builder.Appendf(TEXT("\t| Slot: %s   \t"), *GetSlotString(Mapping.GetSlot()))
1956         Вызывает Builder.Appendf(TEXT("\t| Current: %s   \t"), *Mapping.GetCurrentKey().GetDisplayName().ToString())
1957         Вызывает Builder.Appendf(TEXT("\t| Default: %s   \t"), *Mapping.GetDefaultKey().GetDisplayName().ToString())
1958         Вызывает Builder.Appendf(TEXT("\t| Dirty: %s   "), Mapping.IsDirty() ? TEXT("true") : TEXT("false"))
1961         Вызывает DisplayDebugManager.SetDrawColor(UE::EnhancedInput::DebugColors::KeyMappingColor)
1962         Вызывает DisplayDebugManager.DrawString(Builder.ToString())
```

<a id="sym-185996"></a>

## UEnhancedInputUserSettings::ShowDebugInfoInternal::__anona11f10300802

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1929 · function

```
FString UEnhancedInputUserSettings::ShowDebugInfoInternal::__anona11f10300802(const EPlayerMappableKeySlot Value)
```

Лямбда AST · строки 1929–1936

```
1928 Захват лямбды — [&SlotEnum]
1930 Если (!SlotEnum)
1932   Возвращает TEXT("Unknown Slot Enum State!")
1935 Возвращает SlotEnum->GetNameStringByValue(static_cast<int64>(Value))
```

<a id="sym-185997"></a>

## FPlayerMappableKeyQueryOptions::FPlayerMappableKeyQueryOptions

Plugins/EnhancedInput/Source/EnhancedInput/Private/UserSettings/EnhancedInputUserSettings.cpp, строка 1970 · function

```
FPlayerMappableKeyQueryOptions::FPlayerMappableKeyQueryOptions()
```

AST · строки 1970–1978

```
1971 Инициализирует — : MappingName(NAME_None) , KeyToMatch(EKeys::Invalid) , SlotToMatch(EPlayerMappableKeySlot::Unspecified) , bMatchBasicKeyTypes(true) , bMatchKeyAxisType(false) , RequiredDeviceType(EHardwareDevicePrimaryType::Unspecified) , RequiredDeviceFlags(EHardwareDeviceSupportedFeatures::Type::Unspecified)
1978 Пустое тело функции.
```

<a id="sym-185998"></a>

## FEnhancedActionKeyMapping::FEnhancedActionKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedActionKeyMapping.h, строка 44 · prototype

```
UE_API FEnhancedActionKeyMapping::FEnhancedActionKeyMapping(const UInputAction * InAction=nullptr,const FKey InKey=EKeys::Invalid)
```

[Разбор связанной реализации](symbols-0186.md#sym-185577)

<a id="sym-185999"></a>

## FEnhancedActionKeyMapping::GetPlayerMappableKeySettings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedActionKeyMapping.h, строка 49 · prototype

```
UE_API UPlayerMappableKeySettings * FEnhancedActionKeyMapping::GetPlayerMappableKeySettings() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185576)

Комментарий исходника

```
Returns the Player Mappable Key Settings owned by the Action Key Mapping or by the referenced Input Action, or nothing based of the Setting Behavior.
```

<a id="sym-186000"></a>

## FEnhancedActionKeyMapping::GetMappingName

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedActionKeyMapping.h, строка 54 · prototype

```
UE_API FName FEnhancedActionKeyMapping::GetMappingName() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185578)

Комментарий исходника

```
Returns the name of the mapping based on setting behavior used. If no name is found in the Mappable Key Settings it will return the name set in Player Mappable Options if bIsPlayerMappable is true.
```

