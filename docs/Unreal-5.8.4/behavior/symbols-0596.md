# Записи 595001–596000

[По модулям](README.md) · [Предыдущий том](symbols-0595.md) · [Следующий том](symbols-0597.md)

<a id="sym-595001"></a>

## Audio::FLKFSNRTResult::GetChannelLoudnessArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 164 · function

```
TArrayView<const FLKFSNRTResults> Audio::FLKFSNRTResult::GetChannelLoudnessArray(int32 ChannelIdx) const
```

AST · строки 164–171

```
166 Если (const FLKFSNRTChannelData* ChannelDatum = Data.ChannelData.Find(ChannelIdx))
168   Возвращает ChannelDatum->LoudnessArray
170 Возвращает {}
```

<a id="sym-595002"></a>

## Audio::FLKFSNRTResult::Serialize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 173 · function

```
void Audio::FLKFSNRTResult::Serialize(FArchive & Archive)
```

AST · строки 173–176

```
175 Вызывает FLKFSNRTWaveData::StaticStruct()->SerializeItem(Archive, &Data, nullptr)
```

<a id="sym-595003"></a>

## Audio::FLKFSNRTResult::GetMutableChannelLoudnessArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 178 · function

```
TArrayView<FLKFSNRTResults> Audio::FLKFSNRTResult::GetMutableChannelLoudnessArray(int32 ChannelIdx)
```

AST · строки 178–185

```
180 Если (FLKFSNRTChannelData* ChannelDatum = Data.ChannelData.Find(ChannelIdx))
182   Возвращает ChannelDatum->LoudnessArray
184 Возвращает {}
```

<a id="sym-595004"></a>

## Audio::FLKFSNRTResult::GetLoudnessArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 187 · function

```
TArrayView<const FLKFSNRTResults> Audio::FLKFSNRTResult::GetLoudnessArray() const
```

Возвращает результат GetChannelLoudnessArray с аргументами ChannelIndexOverall. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает GetChannelLoudnessArray(ChannelIndexOverall)
```

<a id="sym-595005"></a>

## Audio::FLKFSNRTResult::FindAggregateLoudnessStats

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 192 · function

```
const FLKFSNRTAggregateStats * Audio::FLKFSNRTResult::FindAggregateLoudnessStats(int32 InChannelIdx) const
```

AST · строки 192–199

```
194 Если (const FLKFSNRTChannelData* ChannelDatum = Data.ChannelData.Find(InChannelIdx))
196   Возвращает &ChannelDatum->AggregateStats
198 Возвращает nullptr
```

<a id="sym-595006"></a>

## Audio::FLKFSNRTResult::SetAggregateLoudnessStats

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 201 · function

```
void Audio::FLKFSNRTResult::SetAggregateLoudnessStats(int32 InChannelIdx,FLKFSNRTAggregateStats InStats)
```

AST · строки 201–204

```
203 Записывает в Data.ChannelData.FindOrAdd(InChannelIdx).AggregateStats значение InStats
```

<a id="sym-595007"></a>

## Audio::FLKFSNRTResult::GetChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 206 · function

```
void Audio::FLKFSNRTResult::GetChannels(TArray<int32> & OutChannels) const
```

Передаёт управление Data.ChannelData.GetKeys с аргументами OutChannels. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает Data.ChannelData.GetKeys(OutChannels)
```

<a id="sym-595008"></a>

## Audio::FLKFSNRTResult::GetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 211 · function

```
float Audio::FLKFSNRTResult::GetDurationInSeconds() const
```

AST · строки 211–214

```
213 Возвращает Data.DurationInSeconds
```

<a id="sym-595009"></a>

## Audio::FLKFSNRTResult::SetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 216 · function

```
void Audio::FLKFSNRTResult::SetDurationInSeconds(float InDuration)
```

Выполняет присваивание Data.DurationInSeconds из InDuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в Data.DurationInSeconds значение InDuration
```

<a id="sym-595010"></a>

## Audio::FLKFSNRTResult::IsSortedChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 221 · function

```
bool Audio::FLKFSNRTResult::IsSortedChronologically() const
```

AST · строки 221–224

```
223 Возвращает Data.bIsSortedChronologically
```

<a id="sym-595011"></a>

## Audio::FLKFSNRTResult::SortChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 226 · function

```
void Audio::FLKFSNRTResult::SortChronologically()
```

AST · строки 226–234

```
228 Перебор — for (auto& KeyValue : Data.ChannelData)
230   Вызывает KeyValue.Value.LoudnessArray.Sort([](const FLKFSNRTResults& A, const FLKFSNRTResults& B) { return A.Timestamp < B.Timestamp; })
233 Записывает в Data.bIsSortedChronologically значение true
```

<a id="sym-595012"></a>

## Audio::FLKFSNRTResult::SortChronologically::__anon561710ab0202

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 230 · function

```
Audio::FLKFSNRTResult::SortChronologically::__anon561710ab0202(const FLKFSNRTResults& A, const FLKFSNRTResults& B)
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — []
230 Возвращает A.Timestamp < B.Timestamp
```

<a id="sym-595013"></a>

## Audio::FLKFSNRTWorker::FLKFSNRTWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 240 · function

```
Audio::FLKFSNRTWorker::FLKFSNRTWorker(const FAnalyzerNRTParameters & InParams,const FLKFSNRTSettings & InAnalyzerSettings)
```

AST · строки 240–274

```
241 Инициализирует — : NumChannels(InParams.NumChannels) , SampleRate(InParams.SampleRate) , ShortTermLoudnessDuration(InAnalyzerSettings.ShortTermLoudnessDuration)
245 Вызывает check(NumChannels > 0)
246 Вызывает check(SampleRate > 0.f)
247 Вызывает check(ShortTermLoudnessDuration > 0.f)
249 Записывает в Analyzer значение MakeUnique<FMultichannelLoudnessAnalyzer>(InParams.SampleRate, InAnalyzerSettings.LoudnessAnalyzerSettings)
251 Объявляет — int32 NumSlidingWindowFrames = Analyzer->GetSettings().WindowSize;
253 Объявляет — int32 NumAnalysisFrames = FMath::CeilToInt(InAnalyzerSettings.AnalysisWindowDuration * InParams.SampleRate);
254 Объявляет — int32 NumAnalysisHopFrames = FMath::CeilToInt(InAnalyzerSettings.AnalysisPeriod * InParams.SampleRate);
260 Вызывает LKFSUtils::TuneSlidingWindowHopSize(NumAnalysisHopFrames, NumSlidingWindowFrames, NumSlidingWindowHopFrames, NumAnalysisHopWindows)
263 Записывает в NumAnalysisWindows значение FMath::Max(1, ((NumAnalysisFrames - (NumSlidingWindowFrames / 2)) / NumSlidingWindowHopFrames) + 1)
267 Объявляет — int32 NumSlidingWindowSamples = NumSlidingWindowFrames * NumChannels;
268 Объявляет — int32 NumSlidingWindowHopSamples = NumSlidingWindowHopFrames * NumChannels;
270 Записывает в InternalBuffer значение MakeUnique<TSlidingBuffer<float>>(NumSlidingWindowSamples, NumSlidingWindowHopSamples)
271 Вызывает InternalWindow.AddUninitialized(NumSlidingWindowSamples)
272 Вызывает ChannelPerceptualEnergy.AddZeroed(NumChannels * NumAnalysisWindows)
273 Вызывает OverallPerceptualEnergy.AddZeroed(NumAnalysisWindows)
```

<a id="sym-595014"></a>

## Audio::FLKFSNRTWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 276 · function

```
void Audio::FLKFSNRTWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerNRTResult * OutResult)
```

AST · строки 276–288

```
278 Обновляет NumFrames операцией += с InAudio.Num() / NumChannels
281 Объявляет — FLKFSNRTResult* LoudnessResult = static_cast<FLKFSNRTResult*>(OutResult);
283 Вызывает check(nullptr != LoudnessResult)
285 Объявляет — TAutoSlidingWindow<float> SlidingWindow(*InternalBuffer, InAudio, InternalWindow);
287 Вызывает AnalyzeSlidingWindow(SlidingWindow, *LoudnessResult)
```

<a id="sym-595015"></a>

## Audio::FLKFSNRTWorker::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 291 · function

```
void Audio::FLKFSNRTWorker::Finalize(IAnalyzerNRTResult * OutResult)
```

AST · строки 291–320

```
293 Объявляет — FLKFSNRTResult* LoudnessResult = static_cast<FLKFSNRTResult*>(OutResult);
295 Вызывает check(nullptr != LoudnessResult)
297 Объявляет — TArray<float> EmptyArray;
298 Объявляет — constexpr bool bFlushAudioWithZeroes = false;
299 Объявляет — TAutoSlidingWindow<float> SlidingWindow(*InternalBuffer, EmptyArray, InternalWindow, bFlushAudioWithZeroes);
301 Вызывает AnalyzeSlidingWindow(SlidingWindow, *LoudnessResult)
304 Вызывает FinalizeChannels(*LoudnessResult)
307 Вызывает LoudnessResult->SortChronologically()
309 Вызывает LoudnessResult->SetDurationInSeconds(static_cast<float>(NumFrames) / SampleRate)
312 Вызывает CalculateAggregateLoudnessStats(*LoudnessResult)
315 Записывает в NumAnalyzedBuffers значение 0
316 Записывает в NumFrames значение 0
319 Вызывает InternalBuffer->Reset()
```

<a id="sym-595016"></a>

## Audio::FLKFSNRTWorker::FinalizeChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 322 · function

```
void Audio::FLKFSNRTWorker::FinalizeChannels(FLKFSNRTResult & OutResult)
```

AST · строки 322–336

```
324 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ChannelIdx++)
326   Если (!OutResult.ContainsChannel(ChannelIdx))
328     Вызывает OutResult.AddChannel(ChannelIdx)
332 Если (!OutResult.ContainsChannel(FLKFSNRTResult::ChannelIndexOverall))
334   Вызывает OutResult.AddChannel(FLKFSNRTResult::ChannelIndexOverall)
```

<a id="sym-595017"></a>

## Audio::FLKFSNRTWorker::AnalyzeSlidingWindow

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 338 · function

```
void Audio::FLKFSNRTWorker::AnalyzeSlidingWindow(TAutoSlidingWindow<float> & InSlidingWindow,FLKFSNRTResult & OutResult)
```

AST · строки 338–352

```
340 Вызывает check(NumAnalysisWindows > 0)
341 Вызывает check(NumAnalysisHopWindows > 0)
343 Перебор — for (const TArray<float>& Window : InSlidingWindow)
345   Вызывает AnalyzeWindow(Window, OutResult)
347   Если ((NumAnalyzedBuffers >= NumAnalysisWindows) && ((NumAnalyzedBuffers - NumAnalysisWindows) % NumAnalysisHopWindows) == 0)
349     Вызывает AddCurrentLoudnessDataToResult(OutResult)
```

<a id="sym-595018"></a>

## Audio::FLKFSNRTWorker::AnalyzeWindow

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 354 · function

```
void Audio::FLKFSNRTWorker::AnalyzeWindow(TArrayView<const float> InWindow,FLKFSNRTResult & OutResult)
```

AST · строки 354–364

```
356 Объявляет — const int32 WrappedWindowIdx = (NumAnalyzedBuffers % NumAnalysisWindows);
357 Объявляет — const int32 ChannelPerceptualEnergyWritePos = WrappedWindowIdx * NumChannels;
360 Записывает в OverallPerceptualEnergy[WrappedWindowIdx] значение Analyzer->CalculatePerceptualEnergy(InWindow, NumChannels, MakeArrayView<float>(ChannelPerceptualEnergy.GetData() + ChannelPerceptualEnergyWritePos, NumChannels))
363 Операция — NumAnalyzedBuffers++
```

<a id="sym-595019"></a>

## Audio::FLKFSNRTWorker::AddCurrentLoudnessDataToResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 366 · function

```
void Audio::FLKFSNRTWorker::AddCurrentLoudnessDataToResult(FLKFSNRTResult & OutResult)
```

AST · строки 366–401

```
370 Объявляет — const int32 CenterFramePos = ((2 * NumAnalyzedBuffers - NumAnalysisWindows) * NumSlidingWindowHopFrames + Analyzer->GetSettings().WindowSize) / 2;
371 Объявляет — const float Timestamp = CenterFramePos / SampleRate;
374 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ChannelIdx++)
377   Объявляет — float PerceptualEnergy = 0.f;
378   Цикл — for (int32 Pos = ChannelIdx; Pos < ChannelPerceptualEnergy.Num(); Pos += NumChannels)
380     Обновляет PerceptualEnergy операцией += с ChannelPerceptualEnergy[Pos]
382   Обновляет PerceptualEnergy операцией /= с (float)NumAnalysisWindows
385   Объявляет — const float PerceptualLoudness = FLoudnessAnalyzer::ConvertPerceptualEnergyToLKFS(PerceptualEnergy);
386   Вызывает OutResult.Add(FLKFSNRTResults{.Channel=ChannelIdx, .Timestamp=Timestamp, .Energy=PerceptualEnergy, .Loudness=PerceptualLoudness})
391 Объявляет — float PerceptualEnergy = 0.f;
392 Цикл — for (int32 Pos = 0; Pos < OverallPerceptualEnergy.Num(); Pos++)
394   Обновляет PerceptualEnergy операцией += с OverallPerceptualEnergy[Pos]
396 Обновляет PerceptualEnergy операцией /= с (float)NumAnalysisWindows
398 Объявляет — const float PerceptualLoudness = FLoudnessAnalyzer::ConvertPerceptualEnergyToLKFS(PerceptualEnergy);
399 Вызывает OutResult.Add(FLKFSNRTResults{.Channel=FLKFSNRTResult::ChannelIndexOverall, .Timestamp=Timestamp, .Energy=PerceptualEnergy, .Loudness=PerceptualLoudness})
```

<a id="sym-595020"></a>

## Audio::FLKFSNRTWorker::CalculateAggregateLoudnessStats

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 403 · function

```
void Audio::FLKFSNRTWorker::CalculateAggregateLoudnessStats(FLKFSNRTResult & InOutResult) const
```

AST · строки 403–418

```
405 Вызывает checkf(InOutResult.IsSortedChronologically(), TEXT("Results should be presorted in chronological order"))
407 Объявляет — TArray<int32> Channels;
408 Вызывает InOutResult.GetChannels(Channels)
410 Перебор — for (int32 ChannelIndex : Channels)
412   Объявляет — FLKFSNRTAggregateStats AggregateStats;
414   Вызывает LKFSNRTFactoryPrivate::CalculateAggregateLoudnessStats(ShortTermLoudnessDuration, InOutResult.GetMutableChannelLoudnessArray(ChannelIndex), AggregateStats)
416   Вызывает InOutResult.SetAggregateLoudnessStats(ChannelIndex, AggregateStats)
```

<a id="sym-595021"></a>

## Audio::FLKFSNRTFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 426 · function

```
FName Audio::FLKFSNRTFactory::GetName() const
```

AST · строки 426–430

```
428 Объявляет — static FName FactoryName(TEXT("LKFSNRTFactory"));
429 Возвращает FactoryName
```

<a id="sym-595022"></a>

## Audio::FLKFSNRTFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 433 · function

```
FString Audio::FLKFSNRTFactory::GetTitle() const
```

Возвращает результат TEXT с аргументами "LKFS Analyzer Non-Real-Time". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает TEXT("LKFS Analyzer Non-Real-Time")
```

<a id="sym-595023"></a>

## Audio::FLKFSNRTFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 438 · function

```
TUniquePtr<IAnalyzerNRTResult> Audio::FLKFSNRTFactory::NewResult() const
```

AST · строки 438–442

```
440 Объявляет — TUniquePtr<FLKFSNRTResult> Result = MakeUnique<FLKFSNRTResult>();
441 Возвращает Result
```

<a id="sym-595024"></a>

## Audio::FLKFSNRTFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LKFSNRTFactory.cpp, строка 444 · function

```
TUniquePtr<IAnalyzerNRTWorker> Audio::FLKFSNRTFactory::NewWorker(const FAnalyzerNRTParameters & InParams,const IAnalyzerNRTSettings * InSettings) const
```

AST · строки 444–451

```
446 Объявляет — const FLKFSNRTSettings* LoudnessSettings = static_cast<const FLKFSNRTSettings*>(InSettings);
448 Вызывает check(nullptr != LoudnessSettings)
450 Возвращает MakeUnique<FLKFSNRTWorker>(InParams, *LoudnessSettings)
```

<a id="sym-595025"></a>

## Audio::FLoudnessResult::Add

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessFactory.cpp, строка 11 · function

```
void Audio::FLoudnessResult::Add(const FLoudnessEntry & InDatum)
```

AST · строки 11–16

```
14 Объявляет — TArray<FLoudnessEntry>& LoudnessArray = ChannelLoudnessArrays.FindOrAdd(InDatum.Channel);
15 Вызывает LoudnessArray.Add(InDatum)
```

<a id="sym-595026"></a>

## Audio::FLoudnessResult::GetChannelLoudnessArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessFactory.cpp, строка 18 · function

```
const TArray<FLoudnessEntry> & Audio::FLoudnessResult::GetChannelLoudnessArray(int32 ChannelIdx) const
```

Возвращает результат индексирования ChannelLoudnessArrays значением ChannelIdx. Проверка допустимости индекса внутри оператора [] зависит от типа ChannelLoudnessArrays.

Границы Ctags · строки 18–21

```
20 Возвращает ChannelLoudnessArrays[ChannelIdx]
```

<a id="sym-595027"></a>

## Audio::FLoudnessResult::GetLoudnessArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessFactory.cpp, строка 23 · function

```
const TArray<FLoudnessEntry> & Audio::FLoudnessResult::GetLoudnessArray() const
```

Возвращает результат индексирования ChannelLoudnessArrays значением ChannelIndexOverall. Проверка допустимости индекса внутри оператора [] зависит от типа ChannelLoudnessArrays.

Границы Ctags · строки 23–26

```
25 Возвращает ChannelLoudnessArrays[ChannelIndexOverall]
```

<a id="sym-595028"></a>

## Audio::FLoudnessResult::GetNumChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessFactory.cpp, строка 28 · function

```
int32 Audio::FLoudnessResult::GetNumChannels() const
```

AST · строки 28–36

```
30 Если (ChannelLoudnessArrays.Num() > 0)
33   Возвращает ChannelLoudnessArrays.Num() - 1
35 Возвращает 0
```

<a id="sym-595029"></a>

## Audio::FLoudnessWorker::FLoudnessWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessFactory.cpp, строка 38 · function

```
Audio::FLoudnessWorker::FLoudnessWorker(const FAnalyzerParameters & InParams,const FLoudnessSettings & InAnalyzerSettings)
```

AST · строки 38–59

```
39 Инициализирует — : NumChannels(InParams.NumChannels) , NumAnalyzedBuffers(0) , NumHopFrames(0) , SampleRate(InParams.SampleRate)
44 Вызывает check(NumChannels > 0)
45 Вызывает check(SampleRate > 0)
49 Объявляет — int32 NumWindowSamples = InAnalyzerSettings.FFTSize * NumChannels;
51 Записывает в NumHopFrames значение FMath::CeilToInt(InAnalyzerSettings.AnalysisPeriod * InParams.SampleRate)
52 Записывает в NumHopFrames значение FMath::Max(1, NumHopFrames)
54 Объявляет — int32 NumHopSamples = NumHopFrames * NumChannels;
56 Записывает в InternalBuffer значение MakeUnique<TSlidingBuffer<float>>(NumWindowSamples, NumHopSamples)
58 Записывает в Analyzer значение MakeUnique<FMultichannelLoudnessAnalyzer>(InParams.SampleRate, InAnalyzerSettings)
```

<a id="sym-595030"></a>

## Audio::FLoudnessWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessFactory.cpp, строка 61 · function

```
void Audio::FLoudnessWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerResult * OutResult)
```

AST · строки 61–73

```
63 Объявляет — FLoudnessResult* LoudnessResult = static_cast<FLoudnessResult*>(OutResult);
64 Вызывает check(nullptr != LoudnessResult)
66 Объявляет — TAutoSlidingWindow<float> SlidingWindow(*InternalBuffer, InAudio, InternalWindow);
69 Перебор — for (const TArray<float>& Window : SlidingWindow)
71   Вызывает AnalyzeWindow(Window, *LoudnessResult)
```

<a id="sym-595031"></a>

## Audio::FLoudnessWorker::AnalyzeWindow

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessFactory.cpp, строка 75 · function

```
void Audio::FLoudnessWorker::AnalyzeWindow(TArrayView<const float> InWindow,FLoudnessResult & OutResult)
```

AST · строки 75–111

```
77 Объявляет — TArray<float> ChannelPerceptualEnergy;
78 Вызывает ChannelPerceptualEnergy.AddZeroed(NumChannels)
79 Объявляет — float OverallPerceptualEnergy = 0.0f;
82 Записывает в OverallPerceptualEnergy значение Analyzer->CalculatePerceptualEnergy(InWindow, NumChannels, TArrayView<float>(ChannelPerceptualEnergy))
85 Объявляет — TArray<float> ChannelLoudness;
86 Объявляет — float OverallLoudness = 0.f;
88 Записывает в OverallLoudness значение FLoudnessAnalyzer::ConvertPerceptualEnergyToLoudness(OverallPerceptualEnergy)
90 Перебор — for (float PerceptualEnergy : ChannelPerceptualEnergy)
92   Вызывает ChannelLoudness.Add(FLoudnessAnalyzer::ConvertPerceptualEnergyToLoudness(PerceptualEnergy))
96 Объявляет — float Timestamp = ((NumAnalyzedBuffers * NumHopFrames) + (0.5f * Analyzer->GetSettings().FFTSize)) / SampleRate;
99 Объявляет — const FLoudnessEntry OverallLoudnessEntry = { FLoudnessResult::ChannelIndexOverall, Timestamp, OverallPerceptualEnergy, OverallLoudness };
100 Вызывает OutResult.Add(OverallLoudnessEntry)
103 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ChannelIdx++)
105   Объявляет — const FLoudnessEntry ChannelEntry = { ChannelIdx, Timestamp, ChannelPerceptualEnergy[ChannelIdx], ChannelLoudness[ChannelIdx] };
107   Вызывает OutResult.Add(ChannelEntry)
110 Операция — NumAnalyzedBuffers++
```

<a id="sym-595032"></a>

## Audio::FLoudnessFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessFactory.cpp, строка 113 · function

```
FName Audio::FLoudnessFactory::GetName() const
```

AST · строки 113–117

```
115 Объявляет — static FName FactoryName(TEXT("LoudnessFactory"));
116 Возвращает FactoryName
```

<a id="sym-595033"></a>

## Audio::FLoudnessFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessFactory.cpp, строка 119 · function

```
FString Audio::FLoudnessFactory::GetTitle() const
```

Возвращает результат TEXT с аргументами "Real-Time Loudness Analyzer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает TEXT("Real-Time Loudness Analyzer")
```

<a id="sym-595034"></a>

## Audio::FLoudnessFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessFactory.cpp, строка 124 · function

```
TUniquePtr<IAnalyzerResult> Audio::FLoudnessFactory::NewResult() const
```

AST · строки 124–128

```
126 Объявляет — TUniquePtr<FLoudnessResult> Result = MakeUnique<FLoudnessResult>();
127 Возвращает Result
```

<a id="sym-595035"></a>

## Audio::FLoudnessFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessFactory.cpp, строка 130 · function

```
TUniquePtr<IAnalyzerWorker> Audio::FLoudnessFactory::NewWorker(const FAnalyzerParameters & InParams,const IAnalyzerSettings * InSettings) const
```

AST · строки 130–137

```
132 Объявляет — const FLoudnessSettings* LoudnessSettings = static_cast<const FLoudnessSettings*>(InSettings);
134 Вызывает check(nullptr != LoudnessSettings)
136 Возвращает MakeUnique<FLoudnessWorker>(InParams, *LoudnessSettings)
```

<a id="sym-595036"></a>

## Audio::operator <<

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 15 · function

```
FArchive & Audio::operator <<(FArchive & Ar,FLoudnessDatum & Datum)
```

Границы Ctags · строки 15–25

```
17 Вызывает Ar.UsingCustomVersion(FAudioSynesthesiaCustomVersion::GUID)
19 Операция — Ar << Datum.Channel
20 Операция — Ar << Datum.Timestamp
21 Операция — Ar << Datum.Energy
22 Операция — Ar << Datum.Loudness
24 Возвращает Ar
```

<a id="sym-595037"></a>

## Audio::FLoudnessNRTResult::FLoudnessNRTResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 31 · function

```
Audio::FLoudnessNRTResult::FLoudnessNRTResult()
```

AST · строки 31–35

```
32 Инициализирует — : DurationInSeconds(0.f) , bIsSortedChronologically(false)
34 Пустое тело функции.
```

<a id="sym-595038"></a>

## Audio::FLoudnessNRTResult::Serialize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 37 · function

```
void Audio::FLoudnessNRTResult::Serialize(FArchive & Archive)
```

AST · строки 37–45

```
39 Вызывает Archive.UsingCustomVersion(FAudioSynesthesiaCustomVersion::GUID)
41 Операция — Archive << DurationInSeconds
42 Операция — Archive << bIsSortedChronologically
43 Операция — Archive << ChannelLoudnessArrays
44 Операция — Archive << ChannelLoudnessIntervals
```

<a id="sym-595039"></a>

## Audio::FLoudnessNRTResult::Add

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 47 · function

```
void Audio::FLoudnessNRTResult::Add(const FLoudnessDatum & InDatum)
```

AST · строки 47–59

```
50 Объявляет — TArray<FLoudnessDatum>& LoudnessArray = ChannelLoudnessArrays.FindOrAdd(InDatum.Channel);
51 Вызывает LoudnessArray.Add(InDatum)
54 Объявляет — FFloatInterval& Interval = ChannelLoudnessIntervals.FindOrAdd(InDatum.Channel);
55 Вызывает Interval.Include(InDatum.Loudness)
58 Записывает в bIsSortedChronologically значение false
```

<a id="sym-595040"></a>

## Audio::FLoudnessNRTResult::ContainsChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 61 · function

```
bool Audio::FLoudnessNRTResult::ContainsChannel(int32 InChannelIndex) const
```

Возвращает результат ChannelLoudnessArrays.Contains с аргументами InChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает ChannelLoudnessArrays.Contains(InChannelIndex)
```

<a id="sym-595041"></a>

## Audio::FLoudnessNRTResult::GetChannelLoudnessArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 66 · function

```
const TArray<FLoudnessDatum> & Audio::FLoudnessNRTResult::GetChannelLoudnessArray(int32 ChannelIdx) const
```

Возвращает результат индексирования ChannelLoudnessArrays значением ChannelIdx. Проверка допустимости индекса внутри оператора [] зависит от типа ChannelLoudnessArrays.

Границы Ctags · строки 66–69

```
68 Возвращает ChannelLoudnessArrays[ChannelIdx]
```

<a id="sym-595042"></a>

## Audio::FLoudnessNRTResult::GetLoudnessArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 71 · function

```
const TArray<FLoudnessDatum> & Audio::FLoudnessNRTResult::GetLoudnessArray() const
```

Возвращает результат индексирования ChannelLoudnessArrays значением ChannelIndexOverall. Проверка допустимости индекса внутри оператора [] зависит от типа ChannelLoudnessArrays.

Границы Ctags · строки 71–74

```
73 Возвращает ChannelLoudnessArrays[ChannelIndexOverall]
```

<a id="sym-595043"></a>

## Audio::FLoudnessNRTResult::GetLoudnessRange

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 76 · function

```
float Audio::FLoudnessNRTResult::GetLoudnessRange(float InNoiseFloor) const
```

Возвращает результат GetChannelLoudnessRange с аргументами ChannelIndexOverall, InNoiseFloor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает GetChannelLoudnessRange(ChannelIndexOverall, InNoiseFloor)
```

<a id="sym-595044"></a>

## Audio::FLoudnessNRTResult::GetChannelLoudnessRange

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 81 · function

```
float Audio::FLoudnessNRTResult::GetChannelLoudnessRange(int32 InChannelIdx,float InNoiseFloor) const
```

AST · строки 81–97

```
83 Объявляет — const FFloatInterval& Interval = ChannelLoudnessIntervals.FindRef(InChannelIdx);
85 Если (Interval.Contains(InNoiseFloor))
88   Возвращает Interval.Max - InNoiseFloor
90 Иначе
90   Если (InNoiseFloor > Interval.Max)
92     Возвращает 0.f
96 Возвращает Interval.Size()
```

<a id="sym-595045"></a>

## Audio::FLoudnessNRTResult::GetChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 99 · function

```
void Audio::FLoudnessNRTResult::GetChannels(TArray<int32> & OutChannels) const
```

Передаёт управление ChannelLoudnessArrays.GetKeys с аргументами OutChannels. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает ChannelLoudnessArrays.GetKeys(OutChannels)
```

<a id="sym-595046"></a>

## Audio::FLoudnessNRTResult::GetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 104 · function

```
float Audio::FLoudnessNRTResult::GetDurationInSeconds() const
```

AST · строки 104–107

```
106 Возвращает DurationInSeconds
```

<a id="sym-595047"></a>

## Audio::FLoudnessNRTResult::SetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 109 · function

```
void Audio::FLoudnessNRTResult::SetDurationInSeconds(float InDuration)
```

Выполняет присваивание DurationInSeconds из InDuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в DurationInSeconds значение InDuration
```

<a id="sym-595048"></a>

## Audio::FLoudnessNRTResult::IsSortedChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 114 · function

```
bool Audio::FLoudnessNRTResult::IsSortedChronologically() const
```

AST · строки 114–117

```
116 Возвращает bIsSortedChronologically
```

<a id="sym-595049"></a>

## Audio::FLoudnessNRTResult::SortChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 119 · function

```
void Audio::FLoudnessNRTResult::SortChronologically()
```

AST · строки 119–127

```
121 Перебор — for (auto& KeyValue : ChannelLoudnessArrays)
123   Вызывает KeyValue.Value.Sort([](const FLoudnessDatum& A, const FLoudnessDatum& B) { return A.Timestamp < B.Timestamp; })
126 Записывает в bIsSortedChronologically значение true
```

<a id="sym-595050"></a>

## Audio::FLoudnessNRTResult::SortChronologically::__anonfc0e16480102

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 123 · function

```
Audio::FLoudnessNRTResult::SortChronologically::__anonfc0e16480102(const FLoudnessDatum& A, const FLoudnessDatum& B)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — []
123 Возвращает A.Timestamp < B.Timestamp
```

<a id="sym-595051"></a>

## Audio::FLoudnessNRTWorker::FLoudnessNRTWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 133 · function

```
Audio::FLoudnessNRTWorker::FLoudnessNRTWorker(const FAnalyzerNRTParameters & InParams,const FLoudnessNRTSettings & InAnalyzerSettings)
```

AST · строки 133–156

```
134 Инициализирует — : NumChannels(InParams.NumChannels) , NumAnalyzedBuffers(0) , NumHopFrames(0) , NumFrames(0) , SampleRate(InParams.SampleRate)
140 Вызывает check(NumChannels > 0)
141 Вызывает check(SampleRate > 0.f)
145 Объявляет — int32 NumWindowSamples = InAnalyzerSettings.FFTSize * NumChannels;
147 Записывает в NumHopFrames значение FMath::CeilToInt(InAnalyzerSettings.AnalysisPeriod * InParams.SampleRate)
149 Записывает в NumHopFrames значение FMath::Max(1, NumHopFrames)
151 Объявляет — int32 NumHopSamples = NumHopFrames * NumChannels;
153 Записывает в InternalBuffer значение MakeUnique<TSlidingBuffer<float>>(NumWindowSamples, NumHopSamples)
155 Записывает в Analyzer значение MakeUnique<FMultichannelLoudnessAnalyzer>(InParams.SampleRate, InAnalyzerSettings)
```

<a id="sym-595052"></a>

## Audio::FLoudnessNRTWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 158 · function

```
void Audio::FLoudnessNRTWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerNRTResult * OutResult)
```

AST · строки 158–174

```
160 Обновляет NumFrames операцией += с InAudio.Num() / NumChannels
163 Объявляет — FLoudnessNRTResult* LoudnessResult = static_cast<FLoudnessNRTResult*>(OutResult);
165 Вызывает check(nullptr != LoudnessResult)
167 Объявляет — TAutoSlidingWindow<float> SlidingWindow(*InternalBuffer, InAudio, InternalWindow);
170 Перебор — for (const TArray<float>& Window : SlidingWindow)
172   Вызывает AnalyzeWindow(Window, *LoudnessResult)
```

<a id="sym-595053"></a>

## Audio::FLoudnessNRTWorker::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 177 · function

```
void Audio::FLoudnessNRTWorker::Finalize(IAnalyzerNRTResult * OutResult)
```

AST · строки 177–204

```
179 Объявляет — FLoudnessNRTResult* LoudnessResult = static_cast<FLoudnessNRTResult*>(OutResult);
181 Вызывает check(nullptr != LoudnessResult)
183 Объявляет — TArray<float> EmptyArray;
184 Объявляет — bool bDoFlush = true;
185 Объявляет — TAutoSlidingWindow<float> SlidingWindow(*InternalBuffer, EmptyArray, InternalWindow, bDoFlush);
188 Перебор — for (const TArray<float>& Window : SlidingWindow)
190   Вызывает AnalyzeWindow(Window, *LoudnessResult)
194 Вызывает LoudnessResult->SortChronologically()
196 Вызывает LoudnessResult->SetDurationInSeconds(static_cast<float>(NumFrames) / SampleRate)
199 Записывает в NumAnalyzedBuffers значение 0
200 Записывает в NumFrames значение 0
203 Вызывает InternalBuffer->Reset()
```

<a id="sym-595054"></a>

## Audio::FLoudnessNRTWorker::AnalyzeWindow

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 206 · function

```
void Audio::FLoudnessNRTWorker::AnalyzeWindow(TArrayView<const float> InWindow,FLoudnessNRTResult & OutResult)
```

AST · строки 206–243

```
208 Объявляет — TArray<float> ChannelPerceptualEnergy;
209 Вызывает ChannelPerceptualEnergy.AddUninitialized(NumChannels)
210 Объявляет — float OverallPerceptualEnergy = 0.0f;
213 Записывает в OverallPerceptualEnergy значение Analyzer->CalculatePerceptualEnergy(InWindow, NumChannels, TArrayView<float>(ChannelPerceptualEnergy))
216 Объявляет — TArray<float> ChannelLoudness;
217 Объявляет — float OverallLoudness = 0.f;
219 Записывает в OverallLoudness значение FLoudnessAnalyzer::ConvertPerceptualEnergyToLoudness(OverallPerceptualEnergy)
221 Перебор — for (float PerceptualEnergy : ChannelPerceptualEnergy)
223   Вызывает ChannelLoudness.Add(FLoudnessAnalyzer::ConvertPerceptualEnergyToLoudness(PerceptualEnergy))
227 Объявляет — float Timestamp = ((NumAnalyzedBuffers * NumHopFrames) + (0.5f * Analyzer->GetSettings().FFTSize)) / SampleRate;
230 Объявляет — const FLoudnessDatum OverallDatum = {FLoudnessNRTResult::ChannelIndexOverall, Timestamp, OverallPerceptualEnergy, OverallLoudness};
231 Вызывает OutResult.Add(OverallDatum)
234 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < NumChannels; ChannelIdx++)
236   Объявляет — const FLoudnessDatum ChannelDatum = {ChannelIdx, Timestamp, ChannelPerceptualEnergy[ChannelIdx], ChannelLoudness[ChannelIdx]};
238   Вызывает OutResult.Add(ChannelDatum)
242 Операция — NumAnalyzedBuffers++
```

<a id="sym-595055"></a>

## Audio::FLoudnessNRTFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 251 · function

```
FName Audio::FLoudnessNRTFactory::GetName() const
```

AST · строки 251–255

```
253 Объявляет — static FName FactoryName(TEXT("LoudnessNRTFactory"));
254 Возвращает FactoryName
```

<a id="sym-595056"></a>

## Audio::FLoudnessNRTFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 258 · function

```
FString Audio::FLoudnessNRTFactory::GetTitle() const
```

Возвращает результат TEXT с аргументами "Loudness Analyzer Non-Real-Time". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает TEXT("Loudness Analyzer Non-Real-Time")
```

<a id="sym-595057"></a>

## Audio::FLoudnessNRTFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 263 · function

```
TUniquePtr<IAnalyzerNRTResult> Audio::FLoudnessNRTFactory::NewResult() const
```

AST · строки 263–267

```
265 Объявляет — TUniquePtr<FLoudnessNRTResult> Result = MakeUnique<FLoudnessNRTResult>();
266 Возвращает Result
```

<a id="sym-595058"></a>

## Audio::FLoudnessNRTFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/LoudnessNRTFactory.cpp, строка 269 · function

```
TUniquePtr<IAnalyzerNRTWorker> Audio::FLoudnessNRTFactory::NewWorker(const FAnalyzerNRTParameters & InParams,const IAnalyzerNRTSettings * InSettings) const
```

AST · строки 269–276

```
271 Объявляет — const FLoudnessNRTSettings* LoudnessSettings = static_cast<const FLoudnessNRTSettings*>(InSettings);
273 Вызывает check(nullptr != LoudnessSettings)
275 Возвращает MakeUnique<FLoudnessNRTWorker>(InParams, *LoudnessSettings)
```

<a id="sym-595059"></a>

## Audio::MaxStrengthPitchTrackIntrinsics::GroupBy

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MaxStrengthPitchTracker.cpp, строка 15 · function

```
void Audio::MaxStrengthPitchTrackIntrinsics::GroupBy(TArrayView<const T> InData,const PROJECTION_CLASS & Proj,const ON_GROUP_CLASS & OnGroup)
```

AST · строки 15–40

```
17 Объявляет — const int32 Num = InData.Num();
19 Если (Num > 0)
21   Объявляет — const T* Data = InData.GetData();
23   Объявляет — int32 GroupStartIndex = 0;
24   Объявляет — auto Key = Proj(Data[0]);
26   Цикл — for (int32 i = 1; i < Num; i++)
28     Объявляет — auto NewKey = Proj(Data[i]);
29     Если (Key != NewKey)
31       Вызывает OnGroup(Key, InData.Slice(GroupStartIndex, i - GroupStartIndex))
33       Записывает в Key значение NewKey
34       Записывает в GroupStartIndex значение i
38   Вызывает OnGroup(Key, InData.Slice(GroupStartIndex, Num - GroupStartIndex))
```

<a id="sym-595060"></a>

## Audio::FMaxStrengthPitchTracker::FMaxStrengthPitchTracker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MaxStrengthPitchTracker.cpp, строка 43 · function

```
Audio::FMaxStrengthPitchTracker::FMaxStrengthPitchTracker(const FMaxStrengthPitchTrackerSettings & InSettings,TUniquePtr<IPitchDetector> InDetector)
```

AST · строки 43–48

```
44 Инициализирует — : Settings(InSettings) , PitchDetector(MoveTemp(InDetector))
47 Вызывает UE_CLOGF(!PitchDetector.IsValid(), LogAudioSynesthesiaCore, Warning, "Invalid pointer to pitch detector. MaxStrengthPitchDetector will not return valid results.")
```

<a id="sym-595061"></a>

## Audio::FMaxStrengthPitchTracker::~FMaxStrengthPitchTracker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MaxStrengthPitchTracker.cpp, строка 50 · function

```
Audio::FMaxStrengthPitchTracker::~FMaxStrengthPitchTracker()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-595062"></a>

## Audio::FMaxStrengthPitchTracker::TrackPitches

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MaxStrengthPitchTracker.cpp, строка 54 · function

```
void Audio::FMaxStrengthPitchTracker::TrackPitches(const FAlignedFloatBuffer & InMonoAudio,TArray<FPitchTrackInfo> & OutPitchTracks)
```

AST · строки 54–64

```
56 Если (PitchDetector.IsValid())
58   Объявляет — TArray<FPitchInfo> NewObservations;
60   Вызывает PitchDetector->DetectPitches(InMonoAudio, NewObservations)
62   Вызывает Observations.Append(MoveTemp(NewObservations))
```

<a id="sym-595063"></a>

## Audio::FMaxStrengthPitchTracker::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MaxStrengthPitchTracker.cpp, строка 66 · function

```
void Audio::FMaxStrengthPitchTracker::Finalize(TArray<FPitchTrackInfo> & OutPitchTracks)
```

AST · строки 66–148

```
68 Объявляет — using namespace MaxStrengthPitchTrackIntrinsics;
70 Если (PitchDetector.IsValid())
72   Вызывает PitchDetector->Finalize(Observations)
76 Вызывает Observations.Sort([](const FPitchInfo& A, const FPitchInfo& B) { return A.Timestamp < B.Timestamp; })
78 Объявляет — TArray<FPitchInfo> MaxObservations;
80 Объявляет — TArrayView<const FPitchInfo> ObservationsView(Observations);
83 Вызывает GroupBy(ObservationsView, [](const FPitchInfo& Info) { return Info.Timestamp; }, [&](float Timestamp, TArrayView<const FPitchInfo> PitchInfos) { // Get maximum strength element within all elements with equal timestamps const FPitchInfo* MaxInfo = Algo::MaxElementBy(PitchInfos, [](const FPitchInfo& Info) { return Info.Strength; }); if (nullptr != MaxInfo) { MaxObservations.Add(*MaxInfo); } } )
96 Объявляет — FPitchTrackInfo TrackInfo;
98 Перебор — for (const FPitchInfo& PitchInfo : MaxObservations)
100   Объявляет — bool bEndPreviousTrack = false;
102   Объявляет — bool bAddToTrack = PitchInfo.Strength >= Settings.MinimumStrength;
104   Если (TrackInfo.Observations.Num() > 0)
106     Если (!bAddToTrack)
109       Записывает в bEndPreviousTrack значение true
111     Иначе
113       Объявляет — const FPitchInfo& Last = TrackInfo.Observations.Last(0);
114       Если (Last.Frequency == 0.f)
117         Записывает в bEndPreviousTrack значение true
119       Иначе
122         Объявляет — float FrequencyRatioDeviation = FMath::Abs(1.f - PitchInfo.Frequency / Last.Frequency);
123         Обновляет bEndPreviousTrack операцией |= с (FrequencyRatioDeviation > Settings.MaximumFrequencyRatioDeviation)
128   Если (bEndPreviousTrack)
130     Вызывает OutPitchTracks.Add(MoveTemp(TrackInfo))
132     Вызывает TrackInfo.Observations.Reset()
135   Если (bAddToTrack)
137     Вызывает TrackInfo.Observations.Add(PitchInfo)
141 Если (TrackInfo.Observations.Num() > 0)
143   Вызывает OutPitchTracks.Add(MoveTemp(TrackInfo))
147 Вызывает Observations.Reset()
```

<a id="sym-595064"></a>

## Audio::FMaxStrengthPitchTracker::Finalize::__anonb7497a880102

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MaxStrengthPitchTracker.cpp, строка 76 · function

```
Audio::FMaxStrengthPitchTracker::Finalize::__anonb7497a880102(const FPitchInfo& A, const FPitchInfo& B)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — []
76 Возвращает A.Timestamp < B.Timestamp
```

<a id="sym-595065"></a>

## Audio::FMaxStrengthPitchTracker::Finalize::__anonb7497a880202

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MaxStrengthPitchTracker.cpp, строка 83 · function

```
Audio::FMaxStrengthPitchTracker::Finalize::__anonb7497a880202(const FPitchInfo& Info)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — []
83 Возвращает Info.Timestamp
```

<a id="sym-595066"></a>

## Audio::FMaxStrengthPitchTracker::Finalize::__anonb7497a880302

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MaxStrengthPitchTracker.cpp, строка 84 · function

```
Audio::FMaxStrengthPitchTracker::Finalize::__anonb7497a880302(float Timestamp, TArrayView<const FPitchInfo> PitchInfos)
```

Лямбда AST · строки 84–92

```
83 Захват лямбды — [&]
86 Объявляет — const FPitchInfo* MaxInfo = Algo::MaxElementBy(PitchInfos, [](const FPitchInfo& Info) { return Info.Strength; });
88 Если (nullptr != MaxInfo)
90   Вызывает MaxObservations.Add(*MaxInfo)
```

<a id="sym-595067"></a>

## Audio::FMaxStrengthPitchTracker::Finalize::__anonb7497a880302::__anonb7497a880402

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MaxStrengthPitchTracker.cpp, строка 86 · function

```
Audio::FMaxStrengthPitchTracker::Finalize::__anonb7497a880302::__anonb7497a880402(const FPitchInfo& Info)
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — []
86 Возвращает Info.Strength
```

<a id="sym-595068"></a>

## Audio::FMeterAnalyzer::FMeterAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MeterAnalyzer.cpp, строка 9 · function

```
Audio::FMeterAnalyzer::FMeterAnalyzer(float InSampleRate,int32 InNumChannels,const FMeterAnalyzerSettings & InSettings)
```

AST · строки 9–27

```
10 Инициализирует — : EnvelopeFollower(FEnvelopeFollowerInitParams{InSampleRate, InNumChannels, static_cast<float>(InSettings.MeterAttackTime), static_cast<float>(InSettings.MeterReleaseTime), InSettings.MeterPeakMode, InSettings.bIsAnalog }) , Settings(InSettings) , SampleRate(InSampleRate) , NumChannels(InNumChannels)
15 Если (!ensure(NumChannels > 0))
17   Записывает в NumChannels значение 1
19 Если (!ensure(SampleRate > 0.f))
21   Записывает в SampleRate значение 48000.f
24 Вызывает EnvelopeDataPerChannel.AddDefaulted(NumChannels)
25 Вызывает ClippingDataPerChannel.AddDefaulted(NumChannels)
26 Записывает в PeakHoldFrames значение FMath::Max(1, FMath::RoundToInt(static_cast<float>(InSettings.PeakHoldTime) * SampleRate / 1000.f))
```

<a id="sym-595069"></a>

## Audio::FMeterAnalyzer::ProcessAudio

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MeterAnalyzer.cpp, строка 29 · function

```
FMeterAnalyzerResults Audio::FMeterAnalyzer::ProcessAudio(TArrayView<const float> InSampleView)
```

AST · строки 29–140

```
32 Объявляет — const float* InData = InSampleView.GetData();
33 Объявляет — const int32 NumSamples = InSampleView.Num();
34 Объявляет — const int32 NumFrames = NumSamples / NumChannels;
36 Вызывает check((NumSamples % NumChannels) == 0)
39 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
41   Записывает в ClippingDataPerChannel[ChannelIndex].ClippingValue значение 0.0f
42   Записывает в ClippingDataPerChannel[ChannelIndex].NumSamplesClipping значение 0
45 Цикл — for (int32 i = 0; i < NumSamples; i++)
47   Если (FMath::Abs(InData[i]) > Settings.ClippingThreshold)
49     Объявляет — const int32 ChannelIndex = i % NumChannels;
50     Объявляет — FClippingData& ClippingData = ClippingDataPerChannel[ChannelIndex];
53     Операция — ClippingData.NumSamplesClipping++
56     Записывает в ClippingData.ClippingValue значение FMath::Max(ClippingData.ClippingValue, InData[i])
60 Вызывает EnvelopeBuffer.Reset(NumSamples)
61 Вызывает EnvelopeBuffer.AddUninitialized(NumSamples)
62 Вызывает EnvelopeFollower.ProcessAudio(InData, NumFrames, EnvelopeBuffer.GetData())
65 Объявляет — const float* Envelope = EnvelopeBuffer.GetData();
66 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
68   Объявляет — FEnvelopeData& EnvelopeData = EnvelopeDataPerChannel[ChannelIndex];
70   Записывает в EnvelopeData.MaxEnvelopeValue значение 0.f
71   Если (EnvelopeData.FramesUntilPeakReset < 1)
73     Записывает в EnvelopeData.PeakValue значение 0
77   Объявляет — float PriorValue = EnvelopeData.PriorEnvelopeValue;
78   Объявляет — bool bPriorSlopeIsPositive = EnvelopeData.bPriorEnvelopeSlopeIsPositive;
80   Цикл — for (int32 SampleIndex = ChannelIndex; SampleIndex < NumSamples; SampleIndex += NumChannels)
83     Записывает в EnvelopeData.MaxEnvelopeValue значение FMath::Max(Envelope[SampleIndex], EnvelopeData.MaxEnvelopeValue)
86     Объявляет — bool bNewSlopeIsNegative = (Envelope[SampleIndex] - PriorValue) >= 0.0f;
87     Объявляет — bool bIsPeak = bNewSlopeIsNegative && bPriorSlopeIsPositive;
90     Если (bIsPeak)
92       Объявляет — const int32 FrameIndex = SampleIndex / NumChannels;
95       Если ((EnvelopeData.PeakValue < Envelope[SampleIndex]) || (FrameIndex > EnvelopeData.FramesUntilPeakReset))
97         Записывает в EnvelopeData.PeakValue значение Envelope[SampleIndex]
98         Записывает в EnvelopeData.FramesUntilPeakReset значение FrameIndex + PeakHoldFrames
103     Записывает в PriorValue значение Envelope[SampleIndex]
104     Записывает в bPriorSlopeIsPositive значение !bNewSlopeIsNegative
108   Записывает в EnvelopeData.PriorEnvelopeValue значение PriorValue
109   Записывает в EnvelopeData.bPriorEnvelopeSlopeIsPositive значение bPriorSlopeIsPositive
111   Если (EnvelopeData.FramesUntilPeakReset > 0)
114     Обновляет EnvelopeData.FramesUntilPeakReset операцией -= с NumFrames
119 Объявляет — FMeterAnalyzerResults Results;
121 Обновляет FrameCounter операцией += с NumFrames
122 Записывает в Results.TimeSec значение static_cast<float>(FrameCounter) / SampleRate
124 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
127   Объявляет — FClippingData& ClippingData = ClippingDataPerChannel[ChannelIndex];
129   Вызывает Results.ClippingValues.Add(ClippingData.ClippingValue)
130   Вызывает Results.NumSamplesClipping.Add(ClippingData.NumSamplesClipping)
133   Объявляет — const FEnvelopeData& EnvData = EnvelopeDataPerChannel[ChannelIndex];
135   Вызывает Results.MeterValues.Add(EnvData.MaxEnvelopeValue)
136   Вызывает Results.PeakValues.Add(EnvData.PeakValue)
139 Возвращает Results
```

<a id="sym-595070"></a>

## Audio::FMeterAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MeterAnalyzer.cpp, строка 142 · function

```
const FMeterAnalyzerSettings & Audio::FMeterAnalyzer::GetSettings() const
```

Границы Ctags · строки 142–145

```
144 Возвращает Settings
```

<a id="sym-595071"></a>

## Audio::FMeterResult::Add

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MeterFactory.cpp, строка 11 · function

```
void Audio::FMeterResult::Add(const FMeterEntry & InEntry)
```

AST · строки 11–16

```
14 Объявляет — TArray<FMeterEntry>& MeterArray = ChannelMeterArrays.FindOrAdd(InEntry.Channel);
15 Вызывает MeterArray.Add(InEntry)
```

<a id="sym-595072"></a>

## Audio::FMeterResult::GetChannelMeterArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MeterFactory.cpp, строка 18 · function

```
const TArray<FMeterEntry> & Audio::FMeterResult::GetChannelMeterArray(int32 ChannelIdx) const
```

Возвращает результат индексирования ChannelMeterArrays значением ChannelIdx. Проверка допустимости индекса внутри оператора [] зависит от типа ChannelMeterArrays.

Границы Ctags · строки 18–21

```
20 Возвращает ChannelMeterArrays[ChannelIdx]
```

<a id="sym-595073"></a>

## Audio::FMeterResult::GetMeterArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MeterFactory.cpp, строка 23 · function

```
const TArray<FMeterEntry> & Audio::FMeterResult::GetMeterArray() const
```

Возвращает результат индексирования ChannelMeterArrays значением ChannelIndexOverall. Проверка допустимости индекса внутри оператора [] зависит от типа ChannelMeterArrays.

Границы Ctags · строки 23–26

```
25 Возвращает ChannelMeterArrays[ChannelIndexOverall]
```

<a id="sym-595074"></a>

## Audio::FMeterResult::GetNumChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MeterFactory.cpp, строка 28 · function

```
int32 Audio::FMeterResult::GetNumChannels() const
```

AST · строки 28–36

```
30 Если (ChannelMeterArrays.Num() > 0)
33   Возвращает ChannelMeterArrays.Num() - 1
35 Возвращает 0
```

<a id="sym-595075"></a>

## Audio::FMeterWorker::FMeterWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MeterFactory.cpp, строка 38 · function

```
Audio::FMeterWorker::FMeterWorker(const FAnalyzerParameters & InParams,const FMeterSettings & InAnalyzerSettings)
```

AST · строки 38–55

```
39 Инициализирует — : NumChannels(InParams.NumChannels) , NumAnalyzedBuffers(0) , SampleRate(InParams.SampleRate)
43 Вызывает check(NumChannels > 0)
44 Вызывает check(SampleRate > 0)
46 Записывает в NumHopFrames значение FMath::CeilToInt(InAnalyzerSettings.AnalysisPeriod * (float)InParams.SampleRate)
47 Записывает в NumHopFrames значение FMath::Max(1, NumHopFrames)
49 Объявляет — float NumAnalysisFrames = InAnalyzerSettings.AnalysisPeriod * (float)SampleRate;
50 Объявляет — int32 NumWindowSamples = NumAnalysisFrames * NumChannels;
51 Объявляет — int32 NumHopSamples = NumHopFrames * NumChannels;
53 Записывает в InternalBuffer значение MakeUnique<TSlidingBuffer<float>>(NumWindowSamples, NumHopSamples)
54 Записывает в MeterAnalyzer значение MakeUnique<FMeterAnalyzer>(InParams.SampleRate, NumChannels, InAnalyzerSettings)
```

<a id="sym-595076"></a>

## Audio::FMeterWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MeterFactory.cpp, строка 57 · function

```
void Audio::FMeterWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerResult * OutResult)
```

AST · строки 57–117

```
59 Объявляет — FMeterResult* MeterResult = static_cast<FMeterResult*>(OutResult);
60 Вызывает check(MeterResult != nullptr)
62 Объявляет — TAutoSlidingWindow<float> SlidingWindow(*InternalBuffer, InAudio, InternalWindow);
65 Перебор — for (const TArray<float>& Window : SlidingWindow)
67   Объявляет — const FMeterAnalyzerResults& Results = MeterAnalyzer->ProcessAudio(Window);
69   Объявляет — float OverallMeter = 0.0f;
70   Объявляет — float OverallPeak = 0.0f;
71   Объявляет — float Timestamp = 0.0f;
72   Объявляет — int32 MaxClippingSamples = 0;
73   Объявляет — float MaxClippingValue = 0.0f;
76   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
78     Объявляет — FMeterEntry NewEntry = { ChannelIndex, Results.TimeSec, Results.MeterValues[ChannelIndex], Results.PeakValues[ChannelIndex], Results.ClippingValues[ChannelIndex], Results.NumSamplesClipping[ChannelIndex] };
88     Записывает в Timestamp значение Results.TimeSec
91     Обновляет OverallMeter операцией += с NewEntry.MeterValue
92     Обновляет OverallPeak операцией += с NewEntry.PeakValue
95     Записывает в MaxClippingSamples значение FMath::Max(MaxClippingSamples, NewEntry.NumSamplesClipping)
96     Записывает в MaxClippingValue значение FMath::Max(MaxClippingValue, NewEntry.ClippingValue)
98     Вызывает MeterResult->Add(NewEntry)
102   Обновляет OverallMeter операцией /= с NumChannels
103   Обновляет OverallPeak операцией /= с NumChannels
106   Объявляет — FMeterEntry OverallEntry = { FMeterResult::ChannelIndexOverall, Timestamp, OverallMeter, OverallPeak, MaxClippingValue, MaxClippingSamples };
115   Вызывает MeterResult->Add(OverallEntry)
```

<a id="sym-595077"></a>

## Audio::FMeterFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MeterFactory.cpp, строка 119 · function

```
FName Audio::FMeterFactory::GetName() const
```

AST · строки 119–123

```
121 Объявляет — static FName FactoryName(TEXT("MeterFactory"));
122 Возвращает FactoryName
```

<a id="sym-595078"></a>

## Audio::FMeterFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MeterFactory.cpp, строка 125 · function

```
FString Audio::FMeterFactory::GetTitle() const
```

Возвращает результат TEXT с аргументами "Real-Time Meter Analyzer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает TEXT("Real-Time Meter Analyzer")
```

<a id="sym-595079"></a>

## Audio::FMeterFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MeterFactory.cpp, строка 130 · function

```
TUniquePtr<IAnalyzerResult> Audio::FMeterFactory::NewResult() const
```

AST · строки 130–134

```
132 Объявляет — TUniquePtr<FMeterResult> Result = MakeUnique<FMeterResult>();
133 Возвращает Result
```

<a id="sym-595080"></a>

## Audio::FMeterFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/MeterFactory.cpp, строка 136 · function

```
TUniquePtr<IAnalyzerWorker> Audio::FMeterFactory::NewWorker(const FAnalyzerParameters & InParams,const IAnalyzerSettings * InSettings) const
```

AST · строки 136–143

```
138 Объявляет — const FMeterSettings* MeterSettings = static_cast<const FMeterSettings*>(InSettings);
140 Вызывает check(nullptr != MeterSettings)
142 Возвращает MakeUnique<FMeterWorker>(InParams, *MeterSettings)
```

<a id="sym-595081"></a>

## Audio::FOnsetStrengthAnalyzer::FOnsetStrengthAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetAnalyzer.cpp, строка 9 · function

```
Audio::FOnsetStrengthAnalyzer::FOnsetStrengthAnalyzer(const FOnsetStrengthSettings & InSettings,float InSampleRate)
```

AST · строки 9–58

```
10 Инициализирует — : Settings(InSettings) , LagSpectraIndex(0) , SlidingBuffer(InSettings.NumWindowFrames, InSettings.NumHopFrames) , Window(Settings.WindowType, Settings.NumWindowFrames, 1, false)
16 Вызывает check(InSampleRate > 0.f)
17 Вызывает check(Settings.FFTSize > 0)
18 Вызывает check(Settings.NumHopFrames > 0)
19 Вызывает check(Settings.NumWindowFrames > 0)
20 Вызывает check(Settings.ComparisonLag > 0)
21 Вызывает check(Settings.MelSettings.NumBands > 0)
22 Вызывает check(Settings.NumWindowFrames <= Settings.FFTSize)
24 Объявляет — FFFTSettings FFTSettings;
25 Записывает в FFTSettings.Log2Size значение CeilLog2(Settings.FFTSize)
26 Записывает в FFTSettings.bArrays128BitAligned значение true
27 Записывает в FFTSettings.bEnableHardwareAcceleration значение true
29 Записывает в ActualFFTSize значение 1 << FFTSettings.Log2Size
31 Вызывает checkf(FFFTFactory::AreFFTSettingsSupported(FFTSettings), TEXT("No fft algorithm supports fft settings."))
32 Записывает в FFT значение FFFTFactory::NewFFTAlgorithm(FFTSettings)
34 Если (FFT.IsValid())
37   Вызывает WorkingBuffer.AddUninitialized(Settings.NumWindowFrames)
40   Вызывает WindowedSamples.AddZeroed(FFT->NumInputFloats())
41   Вызывает ComplexSpectrum.AddUninitialized(FFT->NumOutputFloats())
42   Вызывает RealSpectrum.AddUninitialized(FFT->NumOutputFloats() / 2)
45   Вызывает PreviousMelSpectra.AddDefaulted(Settings.ComparisonLag)
46   Перебор — for (FAlignedFloatBuffer& Spectrum : PreviousMelSpectra)
48     Вызывает Spectrum.Reset()
49     Вызывает Spectrum.AddZeroed(Settings.MelSettings.NumBands)
52   Вызывает MelSpectrum.AddUninitialized(Settings.MelSettings.NumBands)
53   Вызывает MelSpectrumDifference.AddUninitialized(Settings.MelSettings.NumBands)
56   Записывает в MelTransform значение NewMelSpectrumKernelTransform(Settings.MelSettings, Settings.FFTSize, InSampleRate)
```

<a id="sym-595082"></a>

## Audio::FOnsetStrengthAnalyzer::CalculateOnsetStrengths

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetAnalyzer.cpp, строка 60 · function

```
void Audio::FOnsetStrengthAnalyzer::CalculateOnsetStrengths(TArrayView<const float> InSamples,TArray<float> & OutEnvelopeStrengths)
```

AST · строки 60–64

```
62 Объявляет — const bool bDoFlush = false;
63 Вызывает AnalyzeAudio(InSamples, OutEnvelopeStrengths, bDoFlush)
```

<a id="sym-595083"></a>

## Audio::FOnsetStrengthAnalyzer::FlushAudio

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetAnalyzer.cpp, строка 66 · function

```
void Audio::FOnsetStrengthAnalyzer::FlushAudio(TArray<float> & OutEnvelopeStrengths)
```

AST · строки 66–74

```
68 Объявляет — TArray<float> EmptyArray;
71 Объявляет — const bool bDoFlush = true;
73 Вызывает AnalyzeAudio(EmptyArray, OutEnvelopeStrengths, bDoFlush)
```

<a id="sym-595084"></a>

## Audio::FOnsetStrengthAnalyzer::Reset

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetAnalyzer.cpp, строка 77 · function

```
void Audio::FOnsetStrengthAnalyzer::Reset()
```

AST · строки 77–86

```
80 Перебор — for (FAlignedFloatBuffer& Spectrum : PreviousMelSpectra)
82   Вызывает Spectrum.Reset()
83   Вызывает Spectrum.AddZeroed(Settings.MelSettings.NumBands)
85 Вызывает SlidingBuffer.Reset()
```

<a id="sym-595085"></a>

## Audio::FOnsetStrengthAnalyzer::GetTimestampForIndex

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetAnalyzer.cpp, строка 88 · function

```
float Audio::FOnsetStrengthAnalyzer::GetTimestampForIndex(const FOnsetStrengthSettings & InSettings,float InSampleRate,int32 InIndex)
```

AST · строки 88–110

```
90 Вызывает check(InSampleRate > 0.f)
99 Объявляет — const int32 WindowOffset = InSettings.NumWindowFrames / 2;
101 Объявляет — const int32 LoudFrameIndex = (InIndex * InSettings.NumHopFrames) + WindowOffset;
104 Объявляет — const int32 QuietIndex = InIndex - InSettings.ComparisonLag;
105 Объявляет — const int32 QuietFrameIndex = (QuietIndex * InSettings.NumHopFrames) + InSettings.NumWindowFrames;
107 Объявляет — const int32 EstimatedOnsetFrameIndex = (LoudFrameIndex + QuietFrameIndex) / 2;
109 Возвращает static_cast<float>(EstimatedOnsetFrameIndex) / InSampleRate
```

<a id="sym-595086"></a>

## Audio::FOnsetStrengthAnalyzer::AnalyzeAudio

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetAnalyzer.cpp, строка 112 · function

```
void Audio::FOnsetStrengthAnalyzer::AnalyzeAudio(TArrayView<const float> InSamples,TArray<float> & OutEnvelopeStrengths,bool bDoFlush)
```

AST · строки 112–128

```
114 Операция — typedef TAutoSlidingWindow<float, FAudioBufferAlignedAllocator> FSlidingWindow;
117 Вызывает OutEnvelopeStrengths.Reset()
120 Объявляет — FSlidingWindow SlidingWindow(SlidingBuffer, InSamples, WorkingBuffer, bDoFlush);
121 Перебор — for (const FAlignedFloatBuffer& WindowBuffer : SlidingWindow)
124   Объявляет — float OnsetStrength = GetNextOnsetStrength(WindowBuffer);
126   Вызывает OutEnvelopeStrengths.Add(OnsetStrength)
```

<a id="sym-595087"></a>

## Audio::FOnsetStrengthAnalyzer::GetNextOnsetStrength

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetAnalyzer.cpp, строка 130 · function

```
float Audio::FOnsetStrengthAnalyzer::GetNextOnsetStrength(TArrayView<const float> InSamples)
```

AST · строки 130–174

```
132 Объявляет — float OnsetStrength = 0.f;
134 Если (FFT.IsValid() && MelTransform.IsValid())
137   Вызывает FMemory::Memcpy(WindowedSamples.GetData(), InSamples.GetData(), sizeof(float) * Settings.NumWindowFrames)
138   Вызывает Window.ApplyToBuffer(WindowedSamples.GetData())
140   Вызывает FFT->ForwardRealToComplex(WindowedSamples.GetData(), ComplexSpectrum.GetData())
141   Вызывает ArrayComplexToPower(ComplexSpectrum, RealSpectrum)
143   Вызывает ScalePowerSpectrumInPlace(ActualFFTSize, FFT->ForwardScaling(), EFFTScaling::None, RealSpectrum)
146   Вызывает MelTransform->TransformArray(RealSpectrum, MelSpectrum)
149   Вызывает ArrayPowerToDecibelInPlace(MelSpectrum, -90.f)
152   Вызывает ArrayClampMinInPlace(MelSpectrum, Settings.NoiseFloorDb)
155   Объявляет — FAlignedFloatBuffer& PreviousSpectrum = PreviousMelSpectra[LagSpectraIndex];
156   Если (PreviousSpectrum.Num() > 0)
158     Вызывает ArraySubtract(MelSpectrum, PreviousSpectrum, MelSpectrumDifference)
161     Вызывает ArrayClampMinInPlace(MelSpectrumDifference, 0.f)
163     Вызывает ArrayMean(MelSpectrumDifference, OnsetStrength)
167   Вызывает FMemory::Memcpy(PreviousSpectrum.GetData(), MelSpectrum.GetData(), sizeof(float) * Settings.MelSettings.NumBands)
170   Записывает в LagSpectraIndex значение (LagSpectraIndex + 1) % Settings.ComparisonLag
173 Возвращает OnsetStrength
```

<a id="sym-595088"></a>

## Audio::OnsetExtractIndices

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetAnalyzer.cpp, строка 181 · function

```
void Audio::OnsetExtractIndices(const FPeakPickerSettings & InSettings,TArrayView<const float> InOnsetEnvelope,TArray<int32> & OutOnsetIndices)
```

AST · строки 181–198

```
183 Объявляет — const int32 Num = InOnsetEnvelope.Num();
184 Вызывает OutOnsetIndices.Reset()
186 Если (Num < 1)
188   Завершает вызов без значения
191 Объявляет — TArray<float> NormOnsets;
194 Вызывает ArrayMinMaxNormalize(InOnsetEnvelope, NormOnsets)
196 Объявляет — FPeakPicker PeakPicker(InSettings);
197 Вызывает PeakPicker.PickPeaks(NormOnsets, OutOnsetIndices)
```

<a id="sym-595089"></a>

## Audio::OnsetBacktrackIndices

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetAnalyzer.cpp, строка 204 · function

```
void Audio::OnsetBacktrackIndices(TArrayView<const float> InOnsetStrength,TArrayView<const int32> InOnsetIndices,TArray<int32> & OutBacktrackedOnsetIndices)
```

AST · строки 204–249

```
206 Объявляет — const int32 NumOnsets = InOnsetIndices.Num();
207 Объявляет — const int32 NumOnsetStrength = InOnsetStrength.Num();
209 Вызывает OutBacktrackedOnsetIndices.Reset()
211 Если (NumOnsets < 1)
213   Завершает вызов без значения
216 Вызывает OutBacktrackedOnsetIndices.AddUninitialized(NumOnsets)
218 Объявляет — const int32* InOnsetIndicesData = InOnsetIndices.GetData();
219 Объявляет — int32* OutOnsetIndicesData = OutBacktrackedOnsetIndices.GetData();
220 Объявляет — const float* InOnsetStrengthData = InOnsetStrength.GetData();
222 Цикл — for (int32 i = 0; i < NumOnsets; i++)
225   Объявляет — int32 OnsetStartIndex = InOnsetIndicesData[i];
226   Вызывает check(OnsetStartIndex < NumOnsetStrength)
228   Цикл с условием — while (OnsetStartIndex > 0)
230     Если (InOnsetStrengthData[OnsetStartIndex] <= 0.f)
233       Выходит из ближайшего цикла или switch — break;
235     Иначе
235       Если (InOnsetStrengthData[OnsetStartIndex - 1] <= InOnsetStrengthData[OnsetStartIndex])
238         Операция — OnsetStartIndex--
240       Иначе
243         Выходит из ближайшего цикла или switch — break;
247   Записывает в OutOnsetIndicesData[i] значение OnsetStartIndex
```

<a id="sym-595090"></a>

## Audio::operator <<

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 14 · function

```
FArchive & Audio::operator <<(FArchive & Ar,FOnset & Frame)
```

Границы Ctags · строки 14–23

```
16 Вызывает Ar.UsingCustomVersion(FAudioSynesthesiaCustomVersion::GUID)
18 Операция — Ar << Frame.Channel
19 Операция — Ar << Frame.Timestamp
20 Операция — Ar << Frame.Strength
22 Возвращает Ar
```

<a id="sym-595091"></a>

## Audio::FOnsetNRTResult::FOnsetNRTResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 25 · function

```
Audio::FOnsetNRTResult::FOnsetNRTResult()
```

AST · строки 25–28

```
26 Инициализирует — : DurationInSeconds(0.f) , bIsSortedChronologically(false)
28 Пустое тело функции.
```

<a id="sym-595092"></a>

## Audio::FOnsetNRTResult::Serialize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 30 · function

```
void Audio::FOnsetNRTResult::Serialize(FArchive & Archive)
```

AST · строки 30–38

```
32 Вызывает Archive.UsingCustomVersion(FAudioSynesthesiaCustomVersion::GUID)
34 Операция — Archive << DurationInSeconds
35 Операция — Archive << bIsSortedChronologically
36 Операция — Archive << ChannelOnsets
37 Операция — Archive << ChannelOnsetStrengthIntervals
```

<a id="sym-595093"></a>

## Audio::FOnsetNRTResult::AddOnset

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 40 · function

```
void Audio::FOnsetNRTResult::AddOnset(int32 InChannelIndex,float InTimestamp,float InStrength)
```

AST · строки 40–51

```
43 Объявляет — TArray<FOnset>& OnsetArray = ChannelOnsets.FindOrAdd(InChannelIndex);
44 Вызывает OnsetArray.Emplace(InChannelIndex, InTimestamp, InStrength)
47 Объявляет — FFloatInterval& Interval = ChannelOnsetStrengthIntervals.FindOrAdd(InChannelIndex);
48 Вызывает Interval.Include(InStrength)
50 Записывает в bIsSortedChronologically значение false
```

<a id="sym-595094"></a>

## Audio::FOnsetNRTResult::AddChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 53 · function

```
void Audio::FOnsetNRTResult::AddChannel(int32 InChannelIndex)
```

AST · строки 53–58

```
56 Вызывает ChannelOnsets.FindOrAdd(InChannelIndex)
57 Вызывает ChannelOnsetStrengthIntervals.FindOrAdd(InChannelIndex)
```

<a id="sym-595095"></a>

## Audio::FOnsetNRTResult::ContainsChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 60 · function

```
bool Audio::FOnsetNRTResult::ContainsChannel(int32 InChannelIndex) const
```

Возвращает результат ChannelOnsets.Contains с аргументами InChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает ChannelOnsets.Contains(InChannelIndex)
```

<a id="sym-595096"></a>

## Audio::FOnsetNRTResult::GetOnsetsForChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 65 · function

```
const TArray<FOnset> & Audio::FOnsetNRTResult::GetOnsetsForChannel(int32 InChannelIndex) const
```

Границы Ctags · строки 65–70

```
67 Вызывает check(ChannelOnsets.Contains(InChannelIndex))
69 Возвращает ChannelOnsets[InChannelIndex]
```

<a id="sym-595097"></a>

## Audio::FOnsetNRTResult::GetChannelOnsetInterval

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 72 · function

```
FFloatInterval Audio::FOnsetNRTResult::GetChannelOnsetInterval(int32 InChannelIndex) const
```

AST · строки 72–77

```
74 Вызывает check(ChannelOnsets.Contains(InChannelIndex))
76 Возвращает ChannelOnsetStrengthIntervals[InChannelIndex]
```

<a id="sym-595098"></a>

## Audio::FOnsetNRTResult::GetChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 79 · function

```
void Audio::FOnsetNRTResult::GetChannels(TArray<int32> & OutChannels) const
```

Передаёт управление ChannelOnsets.GetKeys с аргументами OutChannels. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает ChannelOnsets.GetKeys(OutChannels)
```

<a id="sym-595099"></a>

## Audio::FOnsetNRTResult::GetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 84 · function

```
float Audio::FOnsetNRTResult::GetDurationInSeconds() const
```

AST · строки 84–87

```
86 Возвращает DurationInSeconds
```

<a id="sym-595100"></a>

## Audio::FOnsetNRTResult::SetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 89 · function

```
void Audio::FOnsetNRTResult::SetDurationInSeconds(float InDuration)
```

Выполняет присваивание DurationInSeconds из InDuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–92

```
91 Записывает в DurationInSeconds значение InDuration
```

<a id="sym-595101"></a>

## Audio::FOnsetNRTResult::IsSortedChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 96 · function

```
bool Audio::FOnsetNRTResult::IsSortedChronologically() const
```

AST · строки 96–99

```
98 Возвращает bIsSortedChronologically
```

<a id="sym-595102"></a>

## Audio::FOnsetNRTResult::SortChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 104 · function

```
void Audio::FOnsetNRTResult::SortChronologically()
```

AST · строки 104–112

```
106 Перебор — for (auto& KeyValue : ChannelOnsets)
108   Вызывает KeyValue.Value.Sort([](const FOnset& A, const FOnset& B) { return A.Timestamp < B.Timestamp; })
111 Записывает в bIsSortedChronologically значение true
```

<a id="sym-595103"></a>

## Audio::FOnsetNRTResult::SortChronologically::__anon98d94f240102

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 108 · function

```
Audio::FOnsetNRTResult::SortChronologically::__anon98d94f240102(const FOnset& A, const FOnset& B)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — []
108 Возвращает A.Timestamp < B.Timestamp
```

<a id="sym-595104"></a>

## Audio::FOnsetNRTWorker::FOnsetNRTWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 118 · function

```
Audio::FOnsetNRTWorker::FOnsetNRTWorker(const FAnalyzerNRTParameters & InParams,const FOnsetNRTSettings & InAnalyzerSettings)
```

AST · строки 118–159

```
119 Инициализирует — : Settings(InAnalyzerSettings) , NumFrames(0) , NumChannels(InParams.NumChannels) , SampleRate(InParams.SampleRate) , NumWindowFrames(4096) , NumWindowSamples(0) , MonoScaling(1.f)
127 Вызывает check(NumChannels > 0)
128 Вызывает check(SampleRate > 0.f)
130 Если (Settings.bDownmixToMono)
132   Вызывает MonoBuffer.Reset(NumWindowFrames)
133   Вызывает MonoBuffer.AddUninitialized(NumWindowFrames)
135   Записывает в MonoScaling значение 1.f / FMath::Sqrt(static_cast<float>(NumChannels))
138   Объявляет — TUniquePtr<FOnsetStrengthAnalyzer> Analyzer = MakeUnique<FOnsetStrengthAnalyzer>(InAnalyzerSettings.OnsetStrengthSettings, SampleRate);
139   Вызывает OnsetStrengthAnalyzers.Emplace(MoveTemp(Analyzer))
142   Вызывает OnsetStrengths.AddDefaulted(1)
144 Иначе
147   Цикл — for (int32 i = 0; i < NumChannels; i++)
149     Объявляет — TUniquePtr<FOnsetStrengthAnalyzer> Analyzer = MakeUnique<FOnsetStrengthAnalyzer>(InAnalyzerSettings.OnsetStrengthSettings, SampleRate);
150     Вызывает OnsetStrengthAnalyzers.Emplace(MoveTemp(Analyzer))
152   Вызывает OnsetStrengths.AddDefaulted(NumChannels)
155 Записывает в NumWindowSamples значение NumChannels * NumWindowFrames
158 Записывает в SlidingBuffer значение MakeUnique<TSlidingBuffer<float> >(NumWindowSamples, NumWindowSamples)
```

<a id="sym-595105"></a>

## Audio::FOnsetNRTWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 162 · function

```
void Audio::FOnsetNRTWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerNRTResult * OutResult)
```

AST · строки 162–167

```
164 Объявляет — bool bDoFlush = false;
166 Вызывает AnalyzeMultichannel(InAudio, OutResult, bDoFlush)
```

<a id="sym-595106"></a>

## Audio::FOnsetNRTWorker::AnalyzeMultichannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 169 · function

```
void Audio::FOnsetNRTWorker::AnalyzeMultichannel(TArrayView<const float> InAudio,IAnalyzerNRTResult * OutResult,bool bDoFlush)
```

AST · строки 169–211

```
171 Обновляет NumFrames операцией += с InAudio.Num() / NumChannels
174 Объявляет — FOnsetNRTResult* OnsetResult = static_cast<FOnsetNRTResult*>(OutResult);
176 Вызывает check(nullptr != OnsetResult)
178 Объявляет — TAutoSlidingWindow<float, FAudioBufferAlignedAllocator> SlidingWindow(*SlidingBuffer, InAudio, HopBuffer, bDoFlush);
180 Если (Settings.bDownmixToMono)
182   Перебор — for (const FAlignedFloatBuffer& Window : SlidingWindow)
184     Вызывает FMemory::Memset(MonoBuffer.GetData(), 0, sizeof(float) * NumWindowFrames)
187     Объявляет — TAutoDeinterleaveView<float, FAudioBufferAlignedAllocator> DeinterleaveView(Window, ChannelBuffer, NumChannels);
188     Перебор — for(auto Channel : DeinterleaveView)
190       Вызывает ArrayMixIn(Channel.Values, MonoBuffer)
194     Вызывает ArrayMultiplyByConstantInPlace(MonoBuffer, 1.f / FMath::Sqrt(static_cast<float>(NumChannels)))
196     Вызывает AnalyzeWindow(MonoBuffer, 0, *OnsetResult)
199 Иначе
202   Перебор — for (const FAlignedFloatBuffer& Window : SlidingWindow)
205     Перебор — for(const TDeinterleaveView<float>::TChannel<FAudioBufferAlignedAllocator> Channel : TAutoDeinterleaveView<float, FAudioBufferAlignedAllocator>(Window, ChannelBuffer, NumChannels))
207       Вызывает AnalyzeWindow(Channel.Values, Channel.ChannelIndex, *OnsetResult)
```

<a id="sym-595107"></a>

## Audio::FOnsetNRTWorker::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 214 · function

```
void Audio::FOnsetNRTWorker::Finalize(IAnalyzerNRTResult * OutResult)
```

AST · строки 214–248

```
217 Объявляет — FAlignedFloatBuffer EmptyArray;
218 Объявляет — bool bDoFlush = true;
220 Вызывает AnalyzeMultichannel(EmptyArray, OutResult, bDoFlush)
223 Цикл — for (int32 i = 0; i < OnsetStrengthAnalyzers.Num(); i++)
225   Объявляет — TArray<float> Strengths;
226   Вызывает OnsetStrengthAnalyzers[i]->FlushAudio(Strengths)
227   Вызывает OnsetStrengths[i].Append(Strengths)
231 Объявляет — FOnsetNRTResult* OnsetResult = static_cast<FOnsetNRTResult*>(OutResult);
233 Вызывает check(nullptr != OnsetResult)
235 Если (nullptr != OnsetResult)
237   Вызывает ExtractOnsetsFromOnsetStrengths(*OnsetResult)
239   Объявляет — float DurationInSeconds = static_cast<float>(NumFrames) / SampleRate;
241   Вызывает OnsetResult->SetDurationInSeconds(DurationInSeconds)
243   Вызывает OnsetResult->SortChronologically()
247 Вызывает Reset()
```

<a id="sym-595108"></a>

## Audio::FOnsetNRTWorker::AnalyzeWindow

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 250 · function

```
void Audio::FOnsetNRTWorker::AnalyzeWindow(const FAlignedFloatBuffer & InWindow,int32 InChannelIndex,FOnsetNRTResult & OutResult)
```

AST · строки 250–256

```
252 Объявляет — TArray<float> Strengths;
253 Вызывает OnsetStrengthAnalyzers[InChannelIndex]->CalculateOnsetStrengths(InWindow, Strengths)
255 Вызывает OnsetStrengths[InChannelIndex].Append(Strengths)
```

<a id="sym-595109"></a>

## Audio::FOnsetNRTWorker::ExtractOnsetsFromOnsetStrengths

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 258 · function

```
void Audio::FOnsetNRTWorker::ExtractOnsetsFromOnsetStrengths(FOnsetNRTResult & OutResult)
```

AST · строки 258–278

```
260 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < OnsetStrengths.Num(); ChannelIndex++)
262   Объявляет — TArray<int32> OnsetIndices;
263   Объявляет — TArray<float>& ChannelStrengths = OnsetStrengths[ChannelIndex];
265   Вызывает OnsetExtractIndices(Settings.PeakPickerSettings, ChannelStrengths, OnsetIndices)
270   Вызывает OutResult.AddChannel(ChannelIndex)
272   Перебор — for (int32 OnsetIndex : OnsetIndices)
274     Объявляет — float Timestamp = FOnsetStrengthAnalyzer::GetTimestampForIndex(Settings.OnsetStrengthSettings, SampleRate, OnsetIndex);
275     Вызывает OutResult.AddOnset(ChannelIndex, Timestamp, OnsetStrengths[ChannelIndex][OnsetIndex])
```

<a id="sym-595110"></a>

## Audio::FOnsetNRTWorker::Reset

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 280 · function

```
void Audio::FOnsetNRTWorker::Reset()
```

AST · строки 280–294

```
283 Записывает в NumFrames значение 0
284 Вызывает SlidingBuffer.Reset()
286 Цикл — for (int32 i = 0; i < OnsetStrengthAnalyzers.Num(); i++)
288   Вызывает OnsetStrengthAnalyzers[i]->Reset()
290 Цикл — for (int32 i = 0; i < OnsetStrengths.Num(); i++)
292   Вызывает OnsetStrengths[i].Reset()
```

<a id="sym-595111"></a>

## Audio::FOnsetNRTFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 297 · function

```
FName Audio::FOnsetNRTFactory::GetName() const
```

AST · строки 297–301

```
299 Объявляет — static FName FactoryName(TEXT("OnsetNRTFactory"));
300 Возвращает FactoryName
```

<a id="sym-595112"></a>

## Audio::FOnsetNRTFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 304 · function

```
FString Audio::FOnsetNRTFactory::GetTitle() const
```

Возвращает результат TEXT с аргументами "Constant Q Analyzer Non-Real-Time". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает TEXT("Constant Q Analyzer Non-Real-Time")
```

<a id="sym-595113"></a>

## Audio::FOnsetNRTFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 310 · function

```
TUniquePtr<IAnalyzerNRTResult> Audio::FOnsetNRTFactory::NewResult() const
```

AST · строки 310–313

```
312 Возвращает MakeUnique<FOnsetNRTResult>()
```

<a id="sym-595114"></a>

## Audio::FOnsetNRTFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/OnsetNRTFactory.cpp, строка 316 · function

```
TUniquePtr<IAnalyzerNRTWorker> Audio::FOnsetNRTFactory::NewWorker(const FAnalyzerNRTParameters & InParams,const IAnalyzerNRTSettings * InSettings) const
```

AST · строки 316–323

```
318 Объявляет — const FOnsetNRTSettings* OnsetSettings = static_cast<const FOnsetNRTSettings*>(InSettings);
320 Вызывает check(nullptr != OnsetSettings)
322 Возвращает MakeUnique<FOnsetNRTWorker>(InParams, *OnsetSettings)
```

<a id="sym-595115"></a>

## Audio::FPeakPicker::FPeakPicker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/PeakPicker.cpp, строка 8 · function

```
Audio::FPeakPicker::FPeakPicker(const FPeakPickerSettings & InSettings)
```

AST · строки 8–18

```
9 Инициализирует — : Settings(InSettings)
12 Записывает в Settings.NumPreMax значение FMath::Max(1, Settings.NumPreMax)
13 Записывает в Settings.NumPostMax значение FMath::Max(1, Settings.NumPostMax)
14 Записывает в Settings.NumPreMean значение FMath::Max(1, Settings.NumPreMean)
15 Записывает в Settings.NumPostMean значение FMath::Max(1, Settings.NumPostMean)
16 Записывает в Settings.NumWait значение FMath::Max(1, Settings.NumWait)
17 Записывает в Settings.MeanDelta значение FMath::Clamp(Settings.MeanDelta, 1e-6f, std::numeric_limits<float>::infinity())
```

<a id="sym-595116"></a>

## Audio::FPeakPicker::PickPeaks

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/PeakPicker.cpp, строка 20 · function

```
void Audio::FPeakPicker::PickPeaks(TArrayView<const float> InData,TArray<int32> & OutPeakIndices)
```

AST · строки 20–63

```
22 Вызывает OutPeakIndices.Empty()
23 Если (InData.Num() < 1)
25   Завершает вызов без значения
29 Объявляет — TArray<float> MaxFilteredData;
30 Объявляет — int32 MaxFilterWindowSize = Settings.NumPreMax + Settings.NumPostMax + 1;
31 Объявляет — int32 MaxFilterWindowOrigin = Settings.NumPreMax;
33 Вызывает ArrayMaxFilter(InData, MaxFilterWindowSize, MaxFilterWindowOrigin, MaxFilteredData)
37 Объявляет — TArray<float> MeanFilteredData;
38 Объявляет — int32 MeanFilterWindowSize = Settings.NumPreMean + Settings.NumPostMean + 1;
39 Объявляет — int32 MeanFilterWindowOrigin = Settings.NumPreMean;
41 Вызывает ArrayMeanFilter(InData, MeanFilterWindowSize, MeanFilterWindowOrigin, MeanFilteredData)
44 Объявляет — const float* InDataPtr = InData.GetData();
45 Объявляет — const float* MaxDataPtr = MaxFilteredData.GetData();
46 Объявляет — const float* MeanDataPtr = MeanFilteredData.GetData();
48 Объявляет — const int32 Num = InData.Num();
49 Объявляет — int32 PossiblePeakIndex = 0;
50 Цикл с условием — while (PossiblePeakIndex < Num)
52   Если (InDataPtr[PossiblePeakIndex] >= MaxDataPtr[PossiblePeakIndex])
54     Если (InDataPtr[PossiblePeakIndex] >= (MeanDataPtr[PossiblePeakIndex] + Settings.MeanDelta))
56       Вызывает OutPeakIndices.Add(PossiblePeakIndex)
57       Обновляет PossiblePeakIndex операцией += с Settings.NumWait
58       Переходит к следующей итерации — continue;
61   Операция — PossiblePeakIndex++
```

<a id="sym-595117"></a>

## Audio::FSynesthesiaSpectrumResult::Add

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/SynesthesiaSpectrumAnalysisFactory.cpp, строка 10 · function

```
void Audio::FSynesthesiaSpectrumResult::Add(FSynesthesiaSpectrumEntry && InEntry)
```

AST · строки 10–15

```
13 Объявляет — TArray<FSynesthesiaSpectrumEntry>& SpectrumArray = ChannelSpectrumArrays.FindOrAdd(InEntry.Channel);
14 Вызывает SpectrumArray.Add(MoveTemp(InEntry))
```

<a id="sym-595118"></a>

## Audio::FSynesthesiaSpectrumResult::GetChannelSpectrumArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/SynesthesiaSpectrumAnalysisFactory.cpp, строка 17 · function

```
const TArray<FSynesthesiaSpectrumEntry> & Audio::FSynesthesiaSpectrumResult::GetChannelSpectrumArray(int32 ChannelIdx) const
```

Возвращает результат индексирования ChannelSpectrumArrays значением ChannelIdx. Проверка допустимости индекса внутри оператора [] зависит от типа ChannelSpectrumArrays.

Границы Ctags · строки 17–20

```
19 Возвращает ChannelSpectrumArrays[ChannelIdx]
```

<a id="sym-595119"></a>

## Audio::FSynesthesiaSpectrumResult::GetNumChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/SynesthesiaSpectrumAnalysisFactory.cpp, строка 22 · function

```
int32 Audio::FSynesthesiaSpectrumResult::GetNumChannels() const
```

Возвращает результат ChannelSpectrumArrays.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает ChannelSpectrumArrays.Num()
```

<a id="sym-595120"></a>

## Audio::FSynesthesiaSpectrumAnalysisWorker::FSynesthesiaSpectrumAnalysisWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/SynesthesiaSpectrumAnalysisFactory.cpp, строка 27 · function

```
Audio::FSynesthesiaSpectrumAnalysisWorker::FSynesthesiaSpectrumAnalysisWorker(const FAnalyzerParameters & InParams,const FSynesthesiaSpectrumAnalysisSettings & InAnalyzerSettings)
```

AST · строки 27–54

```
28 Инициализирует — : NumChannels(InParams.NumChannels) , SampleRate(InParams.SampleRate)
31 Вызывает check(NumChannels > 0)
32 Вызывает check(SampleRate > 0)
33 Вызывает check(FMath::IsPowerOfTwo(InAnalyzerSettings.FFTSize))
36 Записывает в NumOutputFrames значение InAnalyzerSettings.FFTSize / 2 + 1
37 Записывает в NumWindowFrames значение InAnalyzerSettings.FFTSize
38 Записывает в NumWindowSamples значение InAnalyzerSettings.FFTSize * InParams.NumChannels
40 Записывает в NumHopFrames значение FMath::CeilToInt(InAnalyzerSettings.AnalysisPeriod * (float)InParams.SampleRate)
41 Записывает в NumHopFrames значение FMath::Max(1, NumHopFrames)
43 Объявляет — int32 NumHopSamples = NumHopFrames * NumChannels;
45 Записывает в bDownmixToMono значение InAnalyzerSettings.bDownmixToMono
46 Если (bDownmixToMono)
48   Вызывает MonoBuffer.Reset(NumWindowFrames)
49   Вызывает MonoBuffer.AddUninitialized(NumWindowFrames)
52 Записывает в InternalBuffer значение MakeUnique<TSlidingBuffer<float>>(NumWindowSamples, NumHopSamples)
53 Записывает в SpectrumAnalyzer значение MakeUnique<FSynesthesiaSpectrumAnalyzer>(InParams.SampleRate, InAnalyzerSettings)
```

<a id="sym-595121"></a>

## Audio::FSynesthesiaSpectrumAnalysisWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/SynesthesiaSpectrumAnalysisFactory.cpp, строка 56 · function

```
void Audio::FSynesthesiaSpectrumAnalysisWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerResult * OutResult)
```

AST · строки 56–134

```
58 Объявляет — FSynesthesiaSpectrumResult* SpectrumResult = static_cast<FSynesthesiaSpectrumResult*>(OutResult);
59 Вызывает check(SpectrumResult != nullptr)
61 Объявляет — TAutoSlidingWindow<float> SlidingWindow(*InternalBuffer, InAudio, InternalWindow);
64 Если (NumChannels == 1)
66   Перебор — for (const TArray<float>& Window : SlidingWindow)
68     Объявляет — FSynesthesiaSpectrumEntry NewEntry;
69     Записывает в NewEntry.Channel значение 0
70     Записывает в NewEntry.Timestamp значение static_cast<float>(FrameCounter) / SampleRate
71     Вызывает NewEntry.SpectrumValues.AddZeroed(NumOutputFrames)
73     Вызывает SpectrumAnalyzer->ProcessAudio(Window, NewEntry.SpectrumValues)
75     Вызывает SpectrumResult->Add(MoveTemp(NewEntry))
76     Обновляет FrameCounter операцией += с NumHopFrames
78   Завершает вызов без значения
82 Если (bDownmixToMono)
84   Перебор — for (const TArray<float>& Window : SlidingWindow)
86     Вызывает FMemory::Memset(MonoBuffer.GetData(), 0, sizeof(float) * NumWindowFrames)
89     Цикл — for (int32 FrameIndex = 0; FrameIndex < MonoBuffer.Num(); ++FrameIndex)
91       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
93         Обновляет MonoBuffer[FrameIndex] операцией += с Window[FrameIndex * NumChannels + ChannelIndex]
98     Вызывает ArrayMultiplyByConstantInPlace(MonoBuffer, 1.f / FMath::Sqrt(static_cast<float>(NumChannels)))
101     Объявляет — FSynesthesiaSpectrumEntry NewEntry;
102     Записывает в NewEntry.Channel значение 0
103     Записывает в NewEntry.Timestamp значение static_cast<float>(FrameCounter) / SampleRate
104     Вызывает NewEntry.SpectrumValues.AddZeroed(NumOutputFrames)
106     Вызывает SpectrumAnalyzer->ProcessAudio(MonoBuffer, NewEntry.SpectrumValues)
108     Вызывает SpectrumResult->Add(MoveTemp(NewEntry))
109     Обновляет FrameCounter операцией += с NumHopFrames
112 Иначе
114   Перебор — for (const TArray<float>& Window : SlidingWindow)
116     Объявляет — int32 ChannelIndex = 0;
117     Объявляет — TAutoDeinterleaveView<float, FAudioBufferAlignedAllocator> DeinterleaveView(Window, ChannelBuffer, NumChannels);
118     Перебор — for (auto Channel : DeinterleaveView)
121       Объявляет — FSynesthesiaSpectrumEntry NewEntry;
122       Записывает в NewEntry.Channel значение ChannelIndex
123       Записывает в NewEntry.Timestamp значение static_cast<float>(FrameCounter) / SampleRate
124       Вызывает NewEntry.SpectrumValues.AddZeroed(NumOutputFrames)
126       Вызывает SpectrumAnalyzer->ProcessAudio(Channel.Values, NewEntry.SpectrumValues)
128       Вызывает SpectrumResult->Add(MoveTemp(NewEntry))
129       Операция — ChannelIndex++
131     Обновляет FrameCounter операцией += с NumHopFrames
```

<a id="sym-595122"></a>

## Audio::FSynesthesiaSpectrumAnalysisFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/SynesthesiaSpectrumAnalysisFactory.cpp, строка 136 · function

```
FName Audio::FSynesthesiaSpectrumAnalysisFactory::GetName() const
```

AST · строки 136–140

```
138 Объявляет — static FName FactoryName(TEXT("SpectrumAnalysisFactory"));
139 Возвращает FactoryName
```

<a id="sym-595123"></a>

## Audio::FSynesthesiaSpectrumAnalysisFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/SynesthesiaSpectrumAnalysisFactory.cpp, строка 142 · function

```
FString Audio::FSynesthesiaSpectrumAnalysisFactory::GetTitle() const
```

Возвращает результат TEXT с аргументами "Real-Time Spectrum Analyzer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает TEXT("Real-Time Spectrum Analyzer")
```

<a id="sym-595124"></a>

## Audio::FSynesthesiaSpectrumAnalysisFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/SynesthesiaSpectrumAnalysisFactory.cpp, строка 147 · function

```
TUniquePtr<IAnalyzerResult> Audio::FSynesthesiaSpectrumAnalysisFactory::NewResult() const
```

AST · строки 147–151

```
149 Объявляет — TUniquePtr<FSynesthesiaSpectrumResult> Result = MakeUnique<FSynesthesiaSpectrumResult>();
150 Возвращает Result
```

<a id="sym-595125"></a>

## Audio::FSynesthesiaSpectrumAnalysisFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/SynesthesiaSpectrumAnalysisFactory.cpp, строка 153 · function

```
TUniquePtr<IAnalyzerWorker> Audio::FSynesthesiaSpectrumAnalysisFactory::NewWorker(const FAnalyzerParameters & InParams,const IAnalyzerSettings * InSettings) const
```

AST · строки 153–160

```
155 Объявляет — const FSynesthesiaSpectrumAnalysisSettings* SpectrumSettings = static_cast<const FSynesthesiaSpectrumAnalysisSettings*>(InSettings);
157 Вызывает check(nullptr != SpectrumSettings)
159 Возвращает MakeUnique<FSynesthesiaSpectrumAnalysisWorker>(InParams, *SpectrumSettings)
```

<a id="sym-595126"></a>

## Audio::FSynesthesiaSpectrumAnalyzer::FSynesthesiaSpectrumAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/SynesthesiaSpectrumAnalyzer.cpp, строка 8 · function

```
Audio::FSynesthesiaSpectrumAnalyzer::FSynesthesiaSpectrumAnalyzer(float InSampleRate,const FSynesthesiaSpectrumAnalyzerSettings & InSettings)
```

AST · строки 8–65

```
9 Инициализирует — : Settings(InSettings) , SampleRate(InSampleRate) , Window(InSettings.WindowType, InSettings.FFTSize, /*NumChannels=*/1, /*bIsPeriodic=*/false)
13 Если (!ensure(SampleRate > 0.f))
15   Записывает в SampleRate значение 48000.f
19 Объявляет — static const int32 MinLog2FFTSize = 6;
20 Объявляет — static const int32 MaxLog2FFTSize = 16;
23 Объявляет — FFFTSettings FFTSettings;
25 Объявляет — int32 Log2FFTSize = MinLog2FFTSize;
26 Цикл с условием — while ((Settings.FFTSize > (1 << Log2FFTSize)) && (Log2FFTSize < MaxLog2FFTSize))
28   Операция — Log2FFTSize++
31 Записывает в FFTSettings.Log2Size значение Log2FFTSize
32 Записывает в FFTSettings.bArrays128BitAligned значение true
33 Записывает в FFTSettings.bEnableHardwareAcceleration значение true
35 Записывает в FFT значение FFFTFactory::NewFFTAlgorithm(FFTSettings)
36 Вызывает check(FFT.IsValid())
39 Выбор ветви — switch (FFT->ForwardScaling())
41   Ветка EFFTScaling::MultipliedByFFTSize
42     Записывает в FFTScaling значение 1.f / (Settings.FFTSize * Settings.FFTSize)
43     Выходит из ближайшего цикла или switch — break;
45   Ветка EFFTScaling::MultipliedBySqrtFFTSize
46     Записывает в FFTScaling значение 1.f / Settings.FFTSize
47     Выходит из ближайшего цикла или switch — break;
49   Ветка EFFTScaling::DividedByFFTSize
50     Записывает в FFTScaling значение Settings.FFTSize * Settings.FFTSize
51     Выходит из ближайшего цикла или switch — break;
53   Ветка EFFTScaling::DividedBySqrtFFTSize
54     Записывает в FFTScaling значение Settings.FFTSize
55     Выходит из ближайшего цикла или switch — break;
57   Ветка EFFTScaling::None
58   Ветка default
59     Записывает в FFTScaling значение 1.f
60     Выходит из ближайшего цикла или switch — break;
63 Вызывает WindowedBuffer.SetNumUninitialized(FFT->NumInputFloats())
64 Вызывает FFTOutput.SetNumUninitialized(FFT->NumOutputFloats())
```

<a id="sym-595127"></a>

## Audio::FSynesthesiaSpectrumAnalyzer::ProcessAudio

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/SynesthesiaSpectrumAnalyzer.cpp, строка 67 · function

```
void Audio::FSynesthesiaSpectrumAnalyzer::ProcessAudio(TArrayView<const float> InSampleView,TArrayView<float> OutSpectrum)
```

AST · строки 67–100

```
69 Если (!ensure(InSampleView.Num() == FFT->NumInputFloats()) || !ensure(OutSpectrum.Num() == FFT->NumOutputFloats() / 2))
71   Завершает вызов без значения
75 Вызывает FMemory::Memcpy(WindowedBuffer.GetData(), InSampleView.GetData(), sizeof(float) * Settings.FFTSize)
76 Вызывает Window.ApplyToBuffer(WindowedBuffer.GetData())
79 Вызывает FFT->ForwardRealToComplex(WindowedBuffer.GetData(), FFTOutput.GetData())
80 Вызывает ArrayComplexToPower(FFTOutput, OutSpectrum)
81 Вызывает ArrayMultiplyByConstantInPlace(OutSpectrum, FFTScaling)
83 Выбор ветви — switch (Settings.SpectrumType)
85   Ветка ESynesthesiaSpectrumType::MagnitudeSpectrum
86     Вызывает ArraySqrtInPlace(OutSpectrum)
87     Выходит из ближайшего цикла или switch — break;
90   Ветка ESynesthesiaSpectrumType::PowerSpectrum
91     Выходит из ближайшего цикла или switch — break;
93   Ветка ESynesthesiaSpectrumType::Decibel
94     Вызывает ArrayPowerToDecibelInPlace(OutSpectrum, -90.f)
95     Выходит из ближайшего цикла или switch — break;
97   Ветка default
98     Вызывает checkf(false, TEXT("Unhandled ESynesthesiaSpectrumType"))
```

<a id="sym-595128"></a>

## Audio::FSynesthesiaSpectrumAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/SynesthesiaSpectrumAnalyzer.cpp, строка 102 · function

```
const FSynesthesiaSpectrumAnalyzerSettings & Audio::FSynesthesiaSpectrumAnalyzer::GetSettings() const
```

Границы Ctags · строки 102–105

```
104 Возвращает Settings
```

<a id="sym-595129"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/YINPitchDetector.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogYINPitchDetector,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-595130"></a>

## Audio::FYINPitchDetector::FYINPitchDetector

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/YINPitchDetector.cpp, строка 20 · function

```
Audio::FYINPitchDetector::FYINPitchDetector(const FYINPitchDetectorSettings & InSettings,float InSampleRate)
```

AST · строки 20–105

```
21 Инициализирует — : Settings(InSettings) , SampleRate(InSampleRate) , WindowNumSamples(0) , HalfWindowNumSamples(0) , MinLagBin(1) , MaxLagBin(1) , WindowCounter(0) , SlidingBuffer(1, 1)
30 Объявляет — using namespace YINPitchDetectorPrivate;
32 Если (!ensure(SampleRate > 0.f))
34   Записывает в SampleRate значение 1.f
37 Записывает в Settings.MinimumFrequency значение FMath::Max(Settings.MinimumFrequency, 1.f)
38 Записывает в Settings.MaximumFrequency значение FMath::Max(Settings.MaximumFrequency, Settings.MinimumFrequency)
39 Записывает в Settings.Threshold значение FMath::Clamp(Settings.Threshold, 0.f, 1.f)
43 Объявляет — const int32 MinFreqNumSamples = FMath::RoundToInt(2.f * SampleRate / Settings.MinimumFrequency);
45 Объявляет — int32 Log2WindowSize = 1;
46 Цикл с условием — while ((1 << Log2WindowSize) < FMath::Max(MinFreqNumSamples, MinimumWindowSize))
48   Операция — Log2WindowSize++
51 Записывает в WindowNumSamples значение 1 << Log2WindowSize
53 Если (WindowNumSamples > MaximumWindowSize)
55   Вызывает UE_LOGF(LogYINPitchDetector, Warning, "YIN: Pitches at minimum frequency (%.1f Hz) may not be detected reliably due to internal window size limit (%d samples)", Settings.MinimumFrequency, MaximumWindowSize)
58   Записывает в WindowNumSamples значение MaximumWindowSize
59   Записывает в Log2WindowSize значение FMath::FloorLog2(static_cast<uint32>(WindowNumSamples))
62 Записывает в HalfWindowNumSamples значение WindowNumSamples / 2
66 Записывает в MinLagBin значение FMath::Max(1, FMath::FloorToInt(SampleRate / Settings.MaximumFrequency))
67 Записывает в MaxLagBin значение FMath::Min(HalfWindowNumSamples - 1, FMath::CeilToInt(SampleRate / Settings.MinimumFrequency))
69 Если (MinLagBin >= MaxLagBin)
71   Вызывает UE_LOGF(LogYINPitchDetector, Warning, "YIN: Frequency range [%.1f, %.1f] Hz maps to a degenerate lag range [%d, %d]. Check settings.", Settings.MinimumFrequency, Settings.MaximumFrequency, MinLagBin, MaxLagBin)
76 Объявляет — const int32 HopNumSamples = FMath::Max(1, FMath::RoundToInt(SampleRate * Settings.AnalysisHopSeconds));
78 Записывает в SlidingBuffer значение TSlidingBuffer<float>(WindowNumSamples, HopNumSamples)
79 Вызывает WindowBuffer.AddUninitialized(WindowNumSamples)
82 Вызывает DiffBuffer.SetNumUninitialized(HalfWindowNumSamples + 1)
91 Объявляет — FBlockCorrelatorSettings CorrelatorSettings;
92 Записывает в CorrelatorSettings.Log2NumValuesInBlock значение Log2WindowSize
93 Записывает в CorrelatorSettings.WindowType значение EWindowType::None
94 Записывает в CorrelatorSettings.bDoNormalize значение false
96 Записывает в Correlator значение MakeUnique<FBlockCorrelator>(CorrelatorSettings)
98 Если (Correlator.IsValid())
100   Вызывает AutoCorrBuffer.AddUninitialized(Correlator->GetNumOutputValues())
104 Вызывает FirstHalfBuffer.AddZeroed(WindowNumSamples)
```

<a id="sym-595131"></a>

## Audio::FYINPitchDetector::~FYINPitchDetector

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/YINPitchDetector.cpp, строка 107 · function

```
Audio::FYINPitchDetector::~FYINPitchDetector()
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-595132"></a>

## Audio::FYINPitchDetector::ComputeDifferenceFunction

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/YINPitchDetector.cpp, строка 128 · function

```
void Audio::FYINPitchDetector::ComputeDifferenceFunction(const FAlignedFloatBuffer & InWindow)
```

AST с фрагментами · строки 128–170

```
130 Если (!ensure(Correlator.IsValid()))
132   Завершает вызов без значения
135 Объявляет — const float* RESTRICT Data = InWindow.GetData();
139 Вызывает FMemory::Memcpy(FirstHalfBuffer.GetData(), Data, HalfWindowNumSamples * sizeof(float))
145 Вызывает Correlator->CrossCorrelate(InWindow, FirstHalfBuffer, AutoCorrBuffer)
147 Объявляет — const float* RESTRICT AutoCorr = AutoCorrBuffer.GetData();
150 Объявляет — const float M1 = AutoCorr[0];
153 Записывает в DiffBuffer[0] значение 0.f
156 Объявляет — float M2 = M1;
158 Цикл — for (int32 Tau = 1; Tau <= HalfWindowNumSamples; ++Tau)
163   Обновляет M2 операцией += с Data[Tau + HalfWindowNumSamples - 1] * Data[Tau + HalfWindowNumSamples - 1] - Data[Tau - 1] * Data[Tau - 1]
168   Записывает в DiffBuffer[Tau] значение FMath::Max(0.f, M1 + M2 - 2.f * AutoCorr[Tau])
```

<a id="sym-595133"></a>

## Audio::FYINPitchDetector::NormalizeDifferenceFunction

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/YINPitchDetector.cpp, строка 181 · function

```
void Audio::FYINPitchDetector::NormalizeDifferenceFunction()
```

AST · строки 181–198

```
183 Записывает в DiffBuffer[0] значение 1.f
185 Объявляет — float RunningSum = 0.f;
186 Цикл — for (int32 Tau = 1; Tau <= HalfWindowNumSamples; ++Tau)
188   Обновляет RunningSum операцией += с DiffBuffer[Tau]
189   Если (RunningSum > 0.f)
191     Обновляет DiffBuffer[Tau] операцией *= с static_cast<float>(Tau) / RunningSum
193   Иначе
195     Записывает в DiffBuffer[Tau] значение 1.f
```

<a id="sym-595134"></a>

## Audio::FYINPitchDetector::FindFundamentalLag

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/YINPitchDetector.cpp, строка 207 · function

```
bool Audio::FYINPitchDetector::FindFundamentalLag(float & OutLag,float & OutStrength) const
```

AST · строки 207–286

```
212 Если (MinLagBin >= DiffBuffer.Num() || MaxLagBin >= DiffBuffer.Num() || MinLagBin > MaxLagBin)
214   Возвращает false
217 Объявляет — const float* DiffData = DiffBuffer.GetData();
220 Объявляет — int32 BestBin = INDEX_NONE;
221 Цикл — for (int32 Tau = MinLagBin; Tau <= MaxLagBin; ++Tau)
223   Если (DiffData[Tau] < Settings.Threshold)
227     Цикл с условием — while (Tau + 1 <= MaxLagBin && DiffData[Tau + 1] < DiffData[Tau])
229       Операция — ++Tau
231     Записывает в BestBin значение Tau
232     Выходит из ближайшего цикла или switch — break;
237 Если (BestBin == INDEX_NONE)
239   Записывает в BestBin значение MinLagBin
240   Цикл — for (int32 Tau = MinLagBin + 1; Tau <= MaxLagBin; ++Tau)
242     Если (DiffData[Tau] < DiffData[BestBin])
244       Записывает в BestBin значение Tau
249   Если (DiffData[BestBin] >= Settings.Threshold)
251     Возвращает false
258 Объявляет — float PeakOffset = 0.f;
259 Объявляет — float PeakValue = 0.f;
262 Если (BestBin > 0 && BestBin < HalfWindowNumSamples)
265   Объявляет — const float Neighbours[3] = { -DiffData[BestBin - 1], -DiffData[BestBin], -DiffData[BestBin + 1] };
271   Если (QuadraticPeakInterpolation(Neighbours, PeakOffset, PeakValue))
274     Объявляет — const float InterpolatedCMND = -PeakValue;
275     Записывает в OutLag значение static_cast<float>(BestBin) + PeakOffset
277     Записывает в OutStrength значение FMath::Clamp(1.f - InterpolatedCMND, 0.f, 1.f)
278     Возвращает OutLag >= 1.f
283 Записывает в OutLag значение static_cast<float>(BestBin)
284 Записывает в OutStrength значение FMath::Clamp(1.f - DiffData[BestBin], 0.f, 1.f)
285 Возвращает OutLag >= 1.f
```

<a id="sym-595135"></a>

## Audio::FYINPitchDetector::DetectPitches

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/YINPitchDetector.cpp, строка 291 · function

```
void Audio::FYINPitchDetector::DetectPitches(const FAlignedFloatBuffer & InMonoAudio,TArray<FPitchInfo> & OutPitches)
```

AST · строки 291–319

```
293 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FYINPitchDetector::DetectPitches)
294 Объявляет — TAutoSlidingWindow<float, FAudioBufferAlignedAllocator> SlidingWindow(SlidingBuffer, InMonoAudio, WindowBuffer);
296 Перебор — for (FAlignedFloatBuffer& AnalysisBuffer : SlidingWindow)
298   Объявляет — const int64 SampleCounter = (WindowCounter * static_cast<int64>(SlidingBuffer.GetNumHopSamples())) + SlidingBuffer.GetNumWindowSamples() / 2;
299   Объявляет — const double Timestamp = static_cast<double>(SampleCounter) / static_cast<double>(SampleRate);
301   Обновляет WindowCounter операцией += с 1
303   Вызывает ComputeDifferenceFunction(AnalysisBuffer)
304   Вызывает NormalizeDifferenceFunction()
306   Объявляет — float FundamentalLag = 0.f;
307   Объявляет — float Strength = 0.f;
309   Если (FindFundamentalLag(FundamentalLag, Strength))
311     Объявляет — FPitchInfo Info;
312     Записывает в Info.Frequency значение SampleRate / FundamentalLag
313     Записывает в Info.Strength значение Strength
314     Записывает в Info.Timestamp значение Timestamp
316     Вызывает OutPitches.Add(MoveTemp(Info))
```

<a id="sym-595136"></a>

## Audio::FYINPitchDetector::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Private/YINPitchDetector.cpp, строка 321 · function

```
void Audio::FYINPitchDetector::Finalize(TArray<FPitchInfo> & OutPitches)
```

AST · строки 321–325

```
323 Вызывает SlidingBuffer.Reset()
324 Записывает в WindowCounter значение 0
```

<a id="sym-595137"></a>

## Audio::FAutoCorrelationPitchDetector::FAutoCorrelationPitchDetector

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/AutoCorrelationPitchDetector.h, строка 42 · prototype

```
UE_API Audio::FAutoCorrelationPitchDetector::FAutoCorrelationPitchDetector(const FAutoCorrelationPitchDetectorSettings & InSettings,float InSampleRate)
```

[Разбор связанной реализации](symbols-0595.md#sym-594935)

Комментарий исходника

```
Create an auto correlation pitch detector with settings and a sample rate.
```

<a id="sym-595138"></a>

## Audio::FAutoCorrelationPitchDetector::~FAutoCorrelationPitchDetector

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/AutoCorrelationPitchDetector.h, строка 44 · prototype

```
UE_API Audio::FAutoCorrelationPitchDetector::~FAutoCorrelationPitchDetector()
```

[Разбор связанной реализации](symbols-0595.md#sym-594936)

<a id="sym-595139"></a>

## Audio::FAutoCorrelationPitchDetector::DetectPitches

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/AutoCorrelationPitchDetector.h, строка 51 · prototype

```
UE_API void Audio::FAutoCorrelationPitchDetector::DetectPitches(const FAlignedFloatBuffer & InMonoAudio,TArray<FPitchInfo> & OutPitches)
```

[Разбор связанной реализации](symbols-0595.md#sym-594937)

Комментарий исходника

```
Detect pitches in the audio. This can be called repeatedly with new audio.

@param InMonoAudio - A mono audio buffer of any length.
@param OutPitches - This array is filled with pitch observations.
```

<a id="sym-595140"></a>

## Audio::FAutoCorrelationPitchDetector::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/AutoCorrelationPitchDetector.h, строка 54 · prototype

```
UE_API void Audio::FAutoCorrelationPitchDetector::Finalize(TArray<FPitchInfo> & OutPitches)
```

[Разбор связанной реализации](symbols-0595.md#sym-594938)

Комментарий исходника

```
Resets internal audio buffers. This pitch detector does not produce any more pitches on Finalize.
```

<a id="sym-595141"></a>

## Audio::FConstantQAnalyzerSettings::FConstantQAnalyzerSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQAnalyzer.h, строка 42 · function

```
Audio::FConstantQAnalyzerSettings::FConstantQAnalyzerSettings()
```

AST · строки 42–47

```
43 Инициализирует — : FFTSize(1024) , WindowType(EWindowType::Blackman) , SpectrumType(ESpectrumType::PowerSpectrum) , Scaling(EConstantQScaling::Decibel)
47 Пустое тело функции.
```

<a id="sym-595142"></a>

## Audio::FConstantQAnalyzer::FConstantQAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQAnalyzer.h, строка 66 · prototype

```
UE_API Audio::FConstantQAnalyzer::FConstantQAnalyzer(const FConstantQAnalyzerSettings & InSettings,const float InSampleRate)
```

[Разбор связанной реализации](symbols-0595.md#sym-594939)

Комментарий исходника

```
Construct a FConstantQAnalyzer

	InSettings contains the parameters used to configure the analyzer.
	InSampleRate is the sample rate of the input audio.
```

<a id="sym-595143"></a>

## Audio::FConstantQAnalyzer::CalculateCQT

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQAnalyzer.h, строка 73 · prototype

```
UE_API void Audio::FConstantQAnalyzer::CalculateCQT(const float * InSamples,TArray<float> & OutCQT)
```

[Разбор связанной реализации](symbols-0595.md#sym-594940)

Комментарий исходника

```
Calcualte Constant Q Transform of input audio.

InSamples is an array of input audio. It must be of length GetSettings().FFTSize.
OutCQT will be populated with the constants q transform values. It will have GetSettings().NumBands values.
```

<a id="sym-595144"></a>

## Audio::FConstantQAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQAnalyzer.h, строка 76 · prototype

```
UE_API const FConstantQAnalyzerSettings & Audio::FConstantQAnalyzer::GetSettings() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594941)

Комментарий исходника

```
Returns a reference to the settings used in this analyzer
```

<a id="sym-595145"></a>

## Audio::FConstantQResult::FConstantQResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQFactory.h, строка 38 · function

```
Audio::FConstantQResult::FConstantQResult()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-595146"></a>

## Audio::FConstantQResult::AddFrame

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQFactory.h, строка 41 · prototype

```
void Audio::FConstantQResult::AddFrame(const int32 InChannelIndex,const float InTimestamp,TArrayView<const float> InSpectrum)
```

[Разбор связанной реализации](symbols-0595.md#sym-594942)

Комментарий исходника

```
Add a single frame of CQT data
```

<a id="sym-595147"></a>

## Audio::FConstantQResult::GetFramesForChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQFactory.h, строка 44 · prototype

```
const TArray<FConstantQFrame> & Audio::FConstantQResult::GetFramesForChannel(const int32 ChannelIdx) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594943)

Комментарий исходника

```
Returns const reference to FLoudnessDatum array for individual channel.
```

<a id="sym-595148"></a>

## Audio::FConstantQResult::GetNumChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQFactory.h, строка 47 · prototype

```
int32 Audio::FConstantQResult::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594944)

Комментарий исходника

```
Returns the number of channels.
```

<a id="sym-595149"></a>

## Audio::FConstantQWorker::FConstantQWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQFactory.h, строка 66 · prototype

```
Audio::FConstantQWorker::FConstantQWorker(const FAnalyzerParameters & InParams,const FConstantQSettings & InAnalyzerSettings)
```

[Разбор связанной реализации](symbols-0595.md#sym-594945)

Комментарий исходника

```
Constructor

InParams are the parameters which describe characteristics of the input audio.
InAnalyzerSettings are the settings which control various aspects of the algorithm.
```

<a id="sym-595150"></a>

## Audio::FConstantQWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQFactory.h, строка 74 · prototype

```
void Audio::FConstantQWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerResult * OutResult)
```

[Разбор связанной реализации](symbols-0595.md#sym-594946)

Комментарий исходника

```
Analyze audio and put results into results pointer.

 InAudio is an array view of audio.
 OutResult is a pointer to a valid FConstantQResult
```

<a id="sym-595151"></a>

## Audio::FConstantQWorker::AnalyzeMultichannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQFactory.h, строка 78 · prototype

```
void Audio::FConstantQWorker::AnalyzeMultichannel(TArrayView<const float> InAudio,IAnalyzerResult * OutResult,const bool bDoFlush)
```

[Разбор связанной реализации](symbols-0595.md#sym-594947)

Комментарий исходника

```
Analyze audio with multiple channels interleaved.
```

<a id="sym-595152"></a>

## Audio::FConstantQWorker::AnalyzeWindow

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQFactory.h, строка 81 · prototype

```
void Audio::FConstantQWorker::AnalyzeWindow(const FAlignedFloatBuffer & InWindow,const int32 InChannelIndex,FConstantQResult & OutResult)
```

[Разбор связанной реализации](symbols-0595.md#sym-594948)

Комментарий исходника

```
Analyze a single window of audio from a single channel
```

<a id="sym-595153"></a>

## Audio::FConstantQFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQFactory.h, строка 114 · prototype

```
FName Audio::FConstantQFactory::GetName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594949)

Комментарий исходника

```
Name of this analyzer type.
```

<a id="sym-595154"></a>

## Audio::FConstantQFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQFactory.h, строка 117 · prototype

```
FString Audio::FConstantQFactory::GetTitle() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594950)

Комментарий исходника

```
Human readable name of this analyzer.
```

<a id="sym-595155"></a>

## Audio::FConstantQFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQFactory.h, строка 120 · prototype

```
TUniquePtr<IAnalyzerResult> Audio::FConstantQFactory::NewResult() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594951)

Комментарий исходника

```
Create a new FConstantQResult.
```

<a id="sym-595156"></a>

## Audio::FConstantQFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQFactory.h, строка 126 · prototype

```
TUniquePtr<IAnalyzerWorker> Audio::FConstantQFactory::NewWorker(const FAnalyzerParameters & InParams,const IAnalyzerSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594952)

Комментарий исходника

```
Create a new FConstantQWorker 

 InSettings must be a pointer to FConstantQSetting
```

<a id="sym-595157"></a>

## Audio::FConstantQNRTSettings::FConstantQNRTSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 30 · function

```
Audio::FConstantQNRTSettings::FConstantQNRTSettings()
```

AST · строки 30–33

```
31 Инициализирует — : AnalysisPeriod(0.01f) , bDownmixToMono(false)
33 Пустое тело функции.
```

<a id="sym-595158"></a>

## Audio::FConstantQFrame::FConstantQFrame

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 52 · function

```
Audio::FConstantQFrame::FConstantQFrame()
```

AST · строки 52–55

```
53 Инициализирует — : Channel(0) , Timestamp(0.f)
55 Пустое тело функции.
```

<a id="sym-595159"></a>

## Audio::FConstantQFrame::FConstantQFrame

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 57 · function

```
Audio::FConstantQFrame::FConstantQFrame(int32 InChannelIndex,float InTimestamp,TArrayView<const float> InSpectrum)
```

AST · строки 57–61

```
58 Инициализирует — : Channel(InChannelIndex) , Timestamp(InTimestamp) , Spectrum(InSpectrum.GetData(), InSpectrum.Num())
61 Пустое тело функции.
```

<a id="sym-595160"></a>

## Audio::operator <<

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 65 · prototype

```
FArchive & Audio::operator <<(FArchive & Ar,FConstantQFrame & Frame)
```

[Разбор связанной реализации](symbols-0595.md#sym-594953)

Комментарий исходника

```
Serialize FConstantQFrame
```

<a id="sym-595161"></a>

## Audio::FConstantQNRTResult::FConstantQNRTResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 75 · prototype

```
Audio::FConstantQNRTResult::FConstantQNRTResult()
```

[Разбор связанной реализации](symbols-0595.md#sym-594954)

<a id="sym-595162"></a>

## Audio::FConstantQNRTResult::Serialize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 78 · prototype

```
void Audio::FConstantQNRTResult::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0595.md#sym-594955)

Комментарий исходника

```
Serialize or unserialize object
```

<a id="sym-595163"></a>

## Audio::FConstantQNRTResult::AddFrame

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 81 · prototype

```
void Audio::FConstantQNRTResult::AddFrame(int32 InChannelIndex,float InTimestamp,TArrayView<const float> InSpectrum)
```

[Разбор связанной реализации](symbols-0595.md#sym-594956)

Комментарий исходника

```
Add a single frame of CQT data
```

<a id="sym-595164"></a>

## Audio::FConstantQNRTResult::ContainsChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 84 · prototype

```
bool Audio::FConstantQNRTResult::ContainsChannel(int32 InChannelIndex) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594957)

Комментарий исходника

```
Returns true if this result contains data for the given channel index.
```

<a id="sym-595165"></a>

## Audio::FConstantQNRTResult::GetFramesForChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 87 · prototype

```
const TArray<FConstantQFrame> & Audio::FConstantQNRTResult::GetFramesForChannel(int32 InChannelIndex) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594958)

Комментарий исходника

```
Retrieve the array of frames for a single channel of audio.
```

<a id="sym-595166"></a>

## Audio::FConstantQNRTResult::GetChannelConstantQInterval

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 90 · prototype

```
FFloatInterval Audio::FConstantQNRTResult::GetChannelConstantQInterval(int32 InChannelIdx) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594959)

Комментарий исходника

```
Retrieve the difference between the maximum and minimum value in the spectrum.
```

<a id="sym-595167"></a>

## Audio::FConstantQNRTResult::GetChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 93 · prototype

```
void Audio::FConstantQNRTResult::GetChannels(TArray<int32> & OutChannels) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594960)

Комментарий исходника

```
Retrieve an array of channel indices which exist in this result.
```

<a id="sym-595168"></a>

## Audio::FConstantQNRTResult::GetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 96 · prototype

```
float Audio::FConstantQNRTResult::GetDurationInSeconds() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594961)

Комментарий исходника

```
Returns the duration of the analyzed audio in seconds
```

<a id="sym-595169"></a>

## Audio::FConstantQNRTResult::SetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 99 · prototype

```
void Audio::FConstantQNRTResult::SetDurationInSeconds(float InDuration)
```

[Разбор связанной реализации](symbols-0595.md#sym-594962)

Комментарий исходника

```
Sets the duration of the analyzed audio in seconds
```

<a id="sym-595170"></a>

## Audio::FConstantQNRTResult::IsSortedChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 102 · prototype

```
bool Audio::FConstantQNRTResult::IsSortedChronologically() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594963)

Комментарий исходника

```
Returns true if FConstantQFrame arrays are sorted in chronologically ascending order via their timestamp.
```

<a id="sym-595171"></a>

## Audio::FConstantQNRTResult::SortChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 105 · prototype

```
void Audio::FConstantQNRTResult::SortChronologically()
```

[Разбор связанной реализации](symbols-0595.md#sym-594964)

Комментарий исходника

```
Sorts FConstantQFrame arrays in chronologically ascnding order via their timestamp.
```

<a id="sym-595172"></a>

## Audio::FConstantQNRTWorker::FConstantQNRTWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 132 · prototype

```
Audio::FConstantQNRTWorker::FConstantQNRTWorker(const FAnalyzerNRTParameters & InParams,const FConstantQNRTSettings & InAnalyzerSettings)
```

[Разбор связанной реализации](symbols-0595.md#sym-594966)

Комментарий исходника

```
Constructor

InParams are the parameters which describe characteristics of the input audio.
InAnalyzerSettings are the settings which control various aspects of the algorithm.
```

<a id="sym-595173"></a>

## Audio::FConstantQNRTWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 140 · prototype

```
void Audio::FConstantQNRTWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerNRTResult * OutResult)
```

[Разбор связанной реализации](symbols-0595.md#sym-594967)

Комментарий исходника

```
Analyze audio and put results into results pointer.

 InAudio is an array view of audio.
 OutResult is a pointer to a valid FConstantQNRTResult
```

<a id="sym-595174"></a>

## Audio::FConstantQNRTWorker::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 147 · prototype

```
void Audio::FConstantQNRTWorker::Finalize(IAnalyzerNRTResult * OutResult)
```

[Разбор связанной реализации](symbols-0595.md#sym-594969)

Комментарий исходника

```
Call when analysis of audio asset is complete. 

 OutResult must be a pointer to a valid FConstantQNRTResult.
```

<a id="sym-595175"></a>

## Audio::FConstantQNRTWorker::AnalyzeMultichannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 152 · prototype

```
void Audio::FConstantQNRTWorker::AnalyzeMultichannel(TArrayView<const float> InAudio,IAnalyzerNRTResult * OutResult,bool bDoFlush)
```

[Разбор связанной реализации](symbols-0595.md#sym-594968)

Комментарий исходника

```
Analyze audio with multiple channels interleaved.
```

<a id="sym-595176"></a>

## Audio::FConstantQNRTWorker::AnalyzeWindow

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 155 · prototype

```
void Audio::FConstantQNRTWorker::AnalyzeWindow(const FAlignedFloatBuffer & InWindow,int32 InChannelIndex,FConstantQNRTResult & OutResult)
```

[Разбор связанной реализации](symbols-0595.md#sym-594970)

Комментарий исходника

```
Analyze a single window of audio from a single channel
```

<a id="sym-595177"></a>

## Audio::FConstantQNRTFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 189 · prototype

```
FName Audio::FConstantQNRTFactory::GetName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594971)

Комментарий исходника

```
Name of this analyzer type.
```

<a id="sym-595178"></a>

## Audio::FConstantQNRTFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 192 · prototype

```
FString Audio::FConstantQNRTFactory::GetTitle() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594972)

Комментарий исходника

```
Human readable name of this analyzer.
```

<a id="sym-595179"></a>

## Audio::FConstantQNRTFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 195 · prototype

```
TUniquePtr<IAnalyzerNRTResult> Audio::FConstantQNRTFactory::NewResult() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594973)

Комментарий исходника

```
Create a new FConstantQNRTResult.
```

<a id="sym-595180"></a>

## Audio::FConstantQNRTFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/ConstantQNRTFactory.h, строка 201 · prototype

```
TUniquePtr<IAnalyzerNRTWorker> Audio::FConstantQNRTFactory::NewWorker(const FAnalyzerNRTParameters & InParams,const IAnalyzerNRTSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594974)

Комментарий исходника

```
Create a new FConstantQNRTWorker 

 InSettings must be a pointer to FConstantQNRTSetting
```

<a id="sym-595181"></a>

## Audio::FFFTPeakPitchDetector::FFFTPeakPitchDetector

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/FFTPeakPitchDetector.h, строка 47 · prototype

```
UE_API Audio::FFFTPeakPitchDetector::FFFTPeakPitchDetector(const FFFTPeakPitchDetectorSettings & InSettings,float InSampleRate)
```

[Разбор связанной реализации](symbols-0595.md#sym-594976)

Комментарий исходника

```
Create an fft pitch detector with settings and a sample rate.
```

<a id="sym-595182"></a>

## Audio::FFFTPeakPitchDetector::~FFFTPeakPitchDetector

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/FFTPeakPitchDetector.h, строка 49 · prototype

```
UE_API Audio::FFFTPeakPitchDetector::~FFFTPeakPitchDetector()
```

[Разбор связанной реализации](symbols-0595.md#sym-594977)

<a id="sym-595183"></a>

## Audio::FFFTPeakPitchDetector::DetectPitches

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/FFTPeakPitchDetector.h, строка 56 · prototype

```
UE_API void Audio::FFFTPeakPitchDetector::DetectPitches(const FAlignedFloatBuffer & InMonoAudio,TArray<FPitchInfo> & OutPitches)
```

[Разбор связанной реализации](symbols-0595.md#sym-594978)

Комментарий исходника

```
Detect pitches in the audio. This can be called repeatedly with new audio.

@param InMonoAudio - A mono audio buffer of any length.
@param OutPitches - This array is filled with pitch observations.
```

<a id="sym-595184"></a>

## Audio::FFFTPeakPitchDetector::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/FFTPeakPitchDetector.h, строка 59 · prototype

```
UE_API void Audio::FFFTPeakPitchDetector::Finalize(TArray<FPitchInfo> & OutPitches)
```

[Разбор связанной реализации](symbols-0595.md#sym-594980)

Комментарий исходника

```
Resets internal audio buffers. This pitch detector does not produce any more pitches on Finalize.
```

<a id="sym-595185"></a>

## Audio::FindNearestByTimestamp

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/FindNearestByTimestamp.h, строка 21 · function

```
ElementType * Audio::FindNearestByTimestamp(TArrayView<ElementType> InArray,float InTimestamp)
```

AST · строки 21–48

```
23 Если (0 == InArray.Num())
25   Возвращает nullptr
29 Объявляет — int32 UpperIndex = Algo::UpperBoundBy(InArray, InTimestamp, [](const ElementType& Datum) { return Datum.Timestamp; });
30 Объявляет — int32 LowerIndex = UpperIndex - 1;
33 Объявляет — const int32 MaxIdx = InArray.Num() - 1;
34 Записывает в LowerIndex значение FMath::Clamp(LowerIndex, 0, MaxIdx)
35 Записывает в UpperIndex значение FMath::Clamp(UpperIndex, 0, MaxIdx)
37 Объявляет — ElementType& LowerDatum = InArray[LowerIndex];
38 Объявляет — ElementType& UpperDatum = InArray[UpperIndex];
40 Если (FMath::Abs(UpperDatum.Timestamp - InTimestamp) < FMath::Abs(LowerDatum.Timestamp - InTimestamp))
42   Возвращает &UpperDatum
44 Иначе
46   Возвращает &LowerDatum
```

<a id="sym-595186"></a>

## Audio::FindNearestByTimestamp::__anon0ba18b1a0102

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/FindNearestByTimestamp.h, строка 29 · function

```
Audio::FindNearestByTimestamp::__anon0ba18b1a0102(const ElementType& Datum)
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — []
29 Возвращает Datum.Timestamp
```

<a id="sym-595187"></a>

## Audio::GetInterpolationParametersAtTimestamp

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/InterpolateSorted.h, строка 22 · function

```
void Audio::GetInterpolationParametersAtTimestamp(TArrayView<const ElementType> InArray,float InTimestamp,int32 & OutLowerIndex,int32 & OutUpperIndex,float & OutAlpha)
```

AST · строки 22–48

```
24 Если (0 == InArray.Num())
26   Записывает в OutLowerIndex значение INDEX_NONE
27   Записывает в OutUpperIndex значение INDEX_NONE
28   Записывает в OutAlpha значение 1.f
29   Завершает вызов без значения
33 Записывает в OutUpperIndex значение Algo::UpperBoundBy(InArray, InTimestamp, [](const ElementType& Datum) { return Datum.Timestamp; })
34 Записывает в OutLowerIndex значение OutUpperIndex - 1
37 Объявляет — int32 MaxIdx = InArray.Num() - 1;
38 Записывает в OutLowerIndex значение FMath::Clamp(OutLowerIndex, 0, MaxIdx)
39 Записывает в OutUpperIndex значение FMath::Clamp(OutUpperIndex, 0, MaxIdx)
41 Объявляет — const ElementType& LowerDatum = InArray[OutLowerIndex];
42 Объявляет — const ElementType& UpperDatum = InArray[OutUpperIndex];
45 Объявляет — const float TimeDelta = FMath::Max(UpperDatum.Timestamp - LowerDatum.Timestamp, SMALL_NUMBER);
46 Записывает в OutAlpha значение (InTimestamp - LowerDatum.Timestamp) / TimeDelta
47 Записывает в OutAlpha значение FMath::Clamp(OutAlpha, 0.0f, 1.0f)
```

<a id="sym-595188"></a>

## Audio::GetInterpolationParametersAtTimestamp::__anona22df8300102

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/InterpolateSorted.h, строка 33 · function

```
Audio::GetInterpolationParametersAtTimestamp::__anona22df8300102(const ElementType& Datum)
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — []
33 Возвращает Datum.Timestamp
```

<a id="sym-595189"></a>

## Audio::FLKFSAnalyzerResult::FLKFSAnalyzerResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSFactory.h, строка 72 · prototype

```
Audio::FLKFSAnalyzerResult::FLKFSAnalyzerResult()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-595190"></a>

## Audio::FLKFSAnalyzerResult::GetNumChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSFactory.h, строка 75 · prototype

```
int32 Audio::FLKFSAnalyzerResult::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594982)

Комментарий исходника

```
The number of individual channels available in the result.
```

<a id="sym-595191"></a>

## Audio::FLKFSAnalyzerResult::Add

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSFactory.h, строка 78 · prototype

```
void Audio::FLKFSAnalyzerResult::Add(FLKFSResults InResults)
```

[Разбор связанной реализации](symbols-0595.md#sym-594983)

Комментарий исходника

```
Add to the result.
```

<a id="sym-595192"></a>

## Audio::FLKFSAnalyzerResult::GetChannelLoudnessResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSFactory.h, строка 81 · prototype

```
const TArray<FLKFSResults> & Audio::FLKFSAnalyzerResult::GetChannelLoudnessResults(int32 ChannelIdx) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594984)

Комментарий исходника

```
Returns const reference to FLKFSResults array for individual channel.
```

<a id="sym-595193"></a>

## Audio::FLKFSAnalyzerResult::GetLoudnessResults

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSFactory.h, строка 84 · prototype

```
const TArray<FLKFSResults> & Audio::FLKFSAnalyzerResult::GetLoudnessResults() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594985)

Комментарий исходника

```
Returns const reference to FLKFSResults array associated with overall loudness.
```

<a id="sym-595194"></a>

## Audio::FLKFSWorker::FLKFSWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSFactory.h, строка 97 · prototype

```
Audio::FLKFSWorker::FLKFSWorker(const FAnalyzerParameters & InParams,const FLKFSSettings & InAnalyzerSettings)
```

[Разбор связанной реализации](symbols-0595.md#sym-594986)

Комментарий исходника

```
Construct a worker
```

<a id="sym-595195"></a>

## Audio::FLKFSWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSFactory.h, строка 102 · prototype

```
void Audio::FLKFSWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerResult * OutResult)
```

[Разбор связанной реализации](symbols-0595.md#sym-594987)

Комментарий исходника

```
Analyzes input sample buffer and updates result.
```

<a id="sym-595196"></a>

## Audio::FLKFSFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSFactory.h, строка 117 · prototype

```
FName Audio::FLKFSFactory::GetName() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594988)

Комментарий исходника

```
Name of specific analyzer type.
```

<a id="sym-595197"></a>

## Audio::FLKFSFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSFactory.h, строка 120 · prototype

```
FString Audio::FLKFSFactory::GetTitle() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594989)

Комментарий исходника

```
Human readable name of analyzer.
```

<a id="sym-595198"></a>

## Audio::FLKFSFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSFactory.h, строка 123 · prototype

```
TUniquePtr<IAnalyzerResult> Audio::FLKFSFactory::NewResult() const
```

[Разбор связанной реализации](symbols-0595.md#sym-594990)

Комментарий исходника

```
Creates a new FLKFSAnalyzerResult
```

<a id="sym-595199"></a>

## Audio::FLKFSFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSFactory.h, строка 126 · prototype

```
TUniquePtr<IAnalyzerWorker> Audio::FLKFSFactory::NewWorker(const FAnalyzerParameters & InParams,const IAnalyzerSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0595.md#sym-594991)

Комментарий исходника

```
Creates a new FLKFSWorker. This expects IAnalyzerSettings to be a valid pointer to a FLKFSSettings object.
```

<a id="sym-595200"></a>

## Audio::FLKFSNRTResult::FLKFSNRTResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 127 · prototype

```
Audio::FLKFSNRTResult::FLKFSNRTResult()
```

[Разбор связанной реализации](symbols-0595.md#sym-594997)

<a id="sym-595201"></a>

## Audio::FLKFSNRTResult::Serialize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 130 · prototype

```
void Audio::FLKFSNRTResult::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0596.md#sym-595002)

Комментарий исходника

```
Defines how to serialize result.
```

<a id="sym-595202"></a>

## Audio::FLKFSNRTResult::AddChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 133 · prototype

```
void Audio::FLKFSNRTResult::AddChannel(int32 InChannelIndex)
```

[Разбор связанной реализации](symbols-0595.md#sym-594998)

Комментарий исходника

```
Initialize a channel if it does not already exist.
```

<a id="sym-595203"></a>

## Audio::FLKFSNRTResult::Add

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 136 · prototype

```
void Audio::FLKFSNRTResult::Add(const FLKFSNRTResults & InDatum)
```

[Разбор связанной реализации](symbols-0595.md#sym-594999)

Комментарий исходника

```
Appends an FLKFSNRTResults to the container.
```

<a id="sym-595204"></a>

## Audio::FLKFSNRTResult::ContainsChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 139 · prototype

```
bool Audio::FLKFSNRTResult::ContainsChannel(int32 InChannelIndex) const
```

[Разбор связанной реализации](symbols-0595.md#sym-595000)

Комментарий исходника

```
Returns true if this object data for the given channel index
```

<a id="sym-595205"></a>

## Audio::FLKFSNRTResult::GetChannelLoudnessArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 142 · prototype

```
TArrayView<const FLKFSNRTResults> Audio::FLKFSNRTResult::GetChannelLoudnessArray(int32 ChannelIdx) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595001)

Комментарий исходника

```
Returns const reference to FLKFSNRTResults array for individual channel.
```

<a id="sym-595206"></a>

## Audio::FLKFSNRTResult::GetMutableChannelLoudnessArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 148 · prototype

```
TArrayView<FLKFSNRTResults> Audio::FLKFSNRTResult::GetMutableChannelLoudnessArray(int32 ChannelIdx)
```

[Разбор связанной реализации](symbols-0596.md#sym-595003)

Комментарий исходника

```
Returns array view to FLKFSNRTResults array for individual channel. If
a caller modifies the timestamps of data, they may need to resort the
data by calling SortChronologically().
```

<a id="sym-595207"></a>

## Audio::FLKFSNRTResult::GetLoudnessArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 151 · prototype

```
TArrayView<const FLKFSNRTResults> Audio::FLKFSNRTResult::GetLoudnessArray() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595004)

Комментарий исходника

```
Returns const reference to FLKFSNRTResults array associated with overall loudness.
```

<a id="sym-595208"></a>

## Audio::FLKFSNRTResult::FindAggregateLoudnessStats

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 154 · prototype

```
const FLKFSNRTAggregateStats * Audio::FLKFSNRTResult::FindAggregateLoudnessStats(int32 InChannelIdx) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595005)

Комментарий исходника

```
Return the aggregate stats associated with a specific channel
```

<a id="sym-595209"></a>

## Audio::FLKFSNRTResult::SetAggregateLoudnessStats

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 157 · prototype

```
void Audio::FLKFSNRTResult::SetAggregateLoudnessStats(int32 InChannelIdx,FLKFSNRTAggregateStats InStats)
```

[Разбор связанной реализации](symbols-0596.md#sym-595006)

Комментарий исходника

```
Sets the aggregated loudness stats for a given channel
```

<a id="sym-595210"></a>

## Audio::FLKFSNRTResult::GetChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 160 · prototype

```
void Audio::FLKFSNRTResult::GetChannels(TArray<int32> & OutChannels) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595007)

Комментарий исходника

```
Returns the channel indices available in result.
```

<a id="sym-595211"></a>

## Audio::FLKFSNRTResult::GetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 163 · prototype

```
float Audio::FLKFSNRTResult::GetDurationInSeconds() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595008)

Комментарий исходника

```
Gets the duration of the analyzed audio.
```

<a id="sym-595212"></a>

## Audio::FLKFSNRTResult::SetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 166 · prototype

```
void Audio::FLKFSNRTResult::SetDurationInSeconds(float InDuration)
```

[Разбор связанной реализации](symbols-0596.md#sym-595009)

Комментарий исходника

```
Sets the duration of the analyzed audio.
```

<a id="sym-595213"></a>

## Audio::FLKFSNRTResult::IsSortedChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 169 · prototype

```
bool Audio::FLKFSNRTResult::IsSortedChronologically() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595010)

Комментарий исходника

```
Returns true if FLKFSNRTResults arrays are sorted in chronologically ascending order via their timestamp.
```

<a id="sym-595214"></a>

## Audio::FLKFSNRTResult::SortChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 172 · prototype

```
void Audio::FLKFSNRTResult::SortChronologically()
```

[Разбор связанной реализации](symbols-0596.md#sym-595011)

Комментарий исходника

```
Sorts FLKFSNRTResults arrays in chronologically ascending order via their timestamp.
```

<a id="sym-595215"></a>

## Audio::FLKFSNRTWorker::FLKFSNRTWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 185 · prototype

```
Audio::FLKFSNRTWorker::FLKFSNRTWorker(const FAnalyzerNRTParameters & InParams,const FLKFSNRTSettings & InAnalyzerSettings)
```

[Разбор связанной реализации](symbols-0596.md#sym-595013)

Комментарий исходника

```
Construct a worker
```

<a id="sym-595216"></a>

## Audio::FLKFSNRTWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 190 · prototype

```
void Audio::FLKFSNRTWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerNRTResult * OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595014)

Комментарий исходника

```
Analyzes input sample buffer and updates result.
```

<a id="sym-595217"></a>

## Audio::FLKFSNRTWorker::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 195 · prototype

```
void Audio::FLKFSNRTWorker::Finalize(IAnalyzerNRTResult * OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595015)

Комментарий исходника

```
Call when all audio data has been analyzed.
```

<a id="sym-595218"></a>

## Audio::FLKFSNRTWorker::AnalyzeSlidingWindow

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 200 · prototype

```
void Audio::FLKFSNRTWorker::AnalyzeSlidingWindow(TAutoSlidingWindow<float> & InSlidingWindow,FLKFSNRTResult & OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595017)

<a id="sym-595219"></a>

## Audio::FLKFSNRTWorker::AnalyzeWindow

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 201 · prototype

```
void Audio::FLKFSNRTWorker::AnalyzeWindow(TArrayView<const float> InWindow,FLKFSNRTResult & OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595018)

<a id="sym-595220"></a>

## Audio::FLKFSNRTWorker::AddCurrentLoudnessDataToResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 203 · prototype

```
void Audio::FLKFSNRTWorker::AddCurrentLoudnessDataToResult(FLKFSNRTResult & OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595019)

<a id="sym-595221"></a>

## Audio::FLKFSNRTWorker::CalculateAggregateLoudnessStats

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 204 · prototype

```
void Audio::FLKFSNRTWorker::CalculateAggregateLoudnessStats(FLKFSNRTResult & InOutResult) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595020)

<a id="sym-595222"></a>

## Audio::FLKFSNRTWorker::FinalizeChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 205 · prototype

```
void Audio::FLKFSNRTWorker::FinalizeChannels(FLKFSNRTResult & OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595016)

<a id="sym-595223"></a>

## Audio::FLKFSNRTFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 230 · prototype

```
FName Audio::FLKFSNRTFactory::GetName() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595021)

Комментарий исходника

```
Name of specific analyzer type.
```

<a id="sym-595224"></a>

## Audio::FLKFSNRTFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 233 · prototype

```
FString Audio::FLKFSNRTFactory::GetTitle() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595022)

Комментарий исходника

```
Human readable name of analyzer.
```

<a id="sym-595225"></a>

## Audio::FLKFSNRTFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 236 · prototype

```
TUniquePtr<IAnalyzerNRTResult> Audio::FLKFSNRTFactory::NewResult() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595023)

Комментарий исходника

```
Creates a new FLKFSNRTResult
```

<a id="sym-595226"></a>

## Audio::FLKFSNRTFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LKFSNRTFactory.h, строка 239 · prototype

```
TUniquePtr<IAnalyzerNRTWorker> Audio::FLKFSNRTFactory::NewWorker(const FAnalyzerNRTParameters & InParams,const IAnalyzerNRTSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595024)

Комментарий исходника

```
Creates a new FLKFSNRTWorker. This expects IAnalyzerNRTSettings to be a valid pointer to a FLKFSNRTSettings object.
```

<a id="sym-595227"></a>

## Audio::FLoudnessResult::FLoudnessResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessFactory.h, строка 44 · function

```
Audio::FLoudnessResult::FLoudnessResult()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-595228"></a>

## Audio::FLoudnessResult::Add

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessFactory.h, строка 47 · prototype

```
void Audio::FLoudnessResult::Add(const FLoudnessEntry & InDatum)
```

[Разбор связанной реализации](symbols-0596.md#sym-595025)

Комментарий исходника

```
Appends an FLoudnessDatum to the container.
```

<a id="sym-595229"></a>

## Audio::FLoudnessResult::GetChannelLoudnessArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessFactory.h, строка 50 · prototype

```
const TArray<FLoudnessEntry> & Audio::FLoudnessResult::GetChannelLoudnessArray(int32 ChannelIdx) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595026)

Комментарий исходника

```
Returns const reference to FLoudnessDatum array for individual channel.
```

<a id="sym-595230"></a>

## Audio::FLoudnessResult::GetLoudnessArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessFactory.h, строка 53 · prototype

```
const TArray<FLoudnessEntry> & Audio::FLoudnessResult::GetLoudnessArray() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595027)

Комментарий исходника

```
Returns const reference to FLoudnessDatum array associated with overall loudness.
```

<a id="sym-595231"></a>

## Audio::FLoudnessResult::GetNumChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessFactory.h, строка 56 · prototype

```
int32 Audio::FLoudnessResult::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595028)

Комментарий исходника

```
Returns the number of channels.
```

<a id="sym-595232"></a>

## Audio::FLoudnessWorker::FLoudnessWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessFactory.h, строка 69 · prototype

```
Audio::FLoudnessWorker::FLoudnessWorker(const FAnalyzerParameters & InParams,const FLoudnessSettings & InAnalyzerSettings)
```

[Разбор связанной реализации](symbols-0596.md#sym-595029)

Комментарий исходника

```
Construct a worker
```

<a id="sym-595233"></a>

## Audio::FLoudnessWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessFactory.h, строка 72 · prototype

```
void Audio::FLoudnessWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerResult * OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595030)

Комментарий исходника

```
Analyzes input sample buffer and updates result.
```

<a id="sym-595234"></a>

## Audio::FLoudnessWorker::AnalyzeWindow

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessFactory.h, строка 77 · prototype

```
void Audio::FLoudnessWorker::AnalyzeWindow(TArrayView<const float> InWindow,FLoudnessResult & OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595031)

Комментарий исходника

```
Analyze a single window.
```

<a id="sym-595235"></a>

## Audio::FLoudnessFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessFactory.h, строка 96 · prototype

```
FName Audio::FLoudnessFactory::GetName() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595032)

Комментарий исходника

```
Name of specific analyzer type.
```

<a id="sym-595236"></a>

## Audio::FLoudnessFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessFactory.h, строка 99 · prototype

```
FString Audio::FLoudnessFactory::GetTitle() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595033)

Комментарий исходника

```
Human readable name of analyzer.
```

<a id="sym-595237"></a>

## Audio::FLoudnessFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessFactory.h, строка 102 · prototype

```
TUniquePtr<IAnalyzerResult> Audio::FLoudnessFactory::NewResult() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595034)

Комментарий исходника

```
Creates a new FLoudnessNRTResult
```

<a id="sym-595238"></a>

## Audio::FLoudnessFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessFactory.h, строка 105 · prototype

```
TUniquePtr<IAnalyzerWorker> Audio::FLoudnessFactory::NewWorker(const FAnalyzerParameters & InParams,const IAnalyzerSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595035)

Комментарий исходника

```
Creates a new FLoudnessWorker. This expects IAnalyzerNRTSettings to be a valid pointer to a FLoudnessSettings object.
```

<a id="sym-595239"></a>

## Audio::FLoudnessNRTSettings::FLoudnessNRTSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 21 · function

```
Audio::FLoudnessNRTSettings::FLoudnessNRTSettings()
```

AST · строки 21–23

```
22 Инициализирует — : AnalysisPeriod(0.01f)
23 Пустое тело функции.
```

<a id="sym-595240"></a>

## Audio::operator <<

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 39 · prototype

```
FArchive & Audio::operator <<(FArchive & Ar,FLoudnessDatum & Datum)
```

[Разбор связанной реализации](symbols-0596.md#sym-595036)

Комментарий исходника

```
De/Serialize single loudness datum into archive.
```

<a id="sym-595241"></a>

## Audio::FLoudnessNRTResult::FLoudnessNRTResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 48 · prototype

```
Audio::FLoudnessNRTResult::FLoudnessNRTResult()
```

[Разбор связанной реализации](symbols-0596.md#sym-595037)

<a id="sym-595242"></a>

## Audio::FLoudnessNRTResult::Serialize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 51 · prototype

```
void Audio::FLoudnessNRTResult::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0596.md#sym-595038)

Комментарий исходника

```
Defines how to serialize result.
```

<a id="sym-595243"></a>

## Audio::FLoudnessNRTResult::Add

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 54 · prototype

```
void Audio::FLoudnessNRTResult::Add(const FLoudnessDatum & InDatum)
```

[Разбор связанной реализации](symbols-0596.md#sym-595039)

Комментарий исходника

```
Appends an FLoudnessDatum to the container.
```

<a id="sym-595244"></a>

## Audio::FLoudnessNRTResult::ContainsChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 57 · prototype

```
bool Audio::FLoudnessNRTResult::ContainsChannel(int32 InChannelIndex) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595040)

Комментарий исходника

```
Returns true if this object data for the given channel index
```

<a id="sym-595245"></a>

## Audio::FLoudnessNRTResult::GetChannelLoudnessArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 60 · prototype

```
const TArray<FLoudnessDatum> & Audio::FLoudnessNRTResult::GetChannelLoudnessArray(int32 ChannelIdx) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595041)

Комментарий исходника

```
Returns const reference to FLoudnessDatum array for individual channel.
```

<a id="sym-595246"></a>

## Audio::FLoudnessNRTResult::GetLoudnessArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 63 · prototype

```
const TArray<FLoudnessDatum> & Audio::FLoudnessNRTResult::GetLoudnessArray() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595042)

Комментарий исходника

```
Returns const reference to FLoudnessDatum array associated with overall loudness.
```

<a id="sym-595247"></a>

## Audio::FLoudnessNRTResult::GetLoudnessRange

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 66 · prototype

```
float Audio::FLoudnessNRTResult::GetLoudnessRange(float InNoiseFloor) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595043)

Комментарий исходника

```
Returns range in dB of overall loudness result given the noise floor.
```

<a id="sym-595248"></a>

## Audio::FLoudnessNRTResult::GetChannelLoudnessRange

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 69 · prototype

```
float Audio::FLoudnessNRTResult::GetChannelLoudnessRange(int32 InChannelIdx,float InNoiseFloor) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595044)

Комментарий исходника

```
Returns range in dB of loudness result given the noise floor.
```

<a id="sym-595249"></a>

## Audio::FLoudnessNRTResult::GetChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 72 · prototype

```
void Audio::FLoudnessNRTResult::GetChannels(TArray<int32> & OutChannels) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595045)

Комментарий исходника

```
Returns the channel indices available in result.
```

<a id="sym-595250"></a>

## Audio::FLoudnessNRTResult::GetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 75 · prototype

```
float Audio::FLoudnessNRTResult::GetDurationInSeconds() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595046)

Комментарий исходника

```
Gets the duration of the analyzed audio.
```

<a id="sym-595251"></a>

## Audio::FLoudnessNRTResult::SetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 78 · prototype

```
void Audio::FLoudnessNRTResult::SetDurationInSeconds(float InDuration)
```

[Разбор связанной реализации](symbols-0596.md#sym-595047)

Комментарий исходника

```
Sets the duration of the analyzed audio.
```

<a id="sym-595252"></a>

## Audio::FLoudnessNRTResult::IsSortedChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 81 · prototype

```
bool Audio::FLoudnessNRTResult::IsSortedChronologically() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595048)

Комментарий исходника

```
Returns true if FLoudnessDatum arrays are sorted in chronologically ascending order via their timestamp.
```

<a id="sym-595253"></a>

## Audio::FLoudnessNRTResult::SortChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 84 · prototype

```
void Audio::FLoudnessNRTResult::SortChronologically()
```

[Разбор связанной реализации](symbols-0596.md#sym-595049)

Комментарий исходника

```
Sorts FLoudnessDatum arrays in chronologically ascending order via their timestamp.
```

<a id="sym-595254"></a>

## Audio::FLoudnessNRTWorker::FLoudnessNRTWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 100 · prototype

```
Audio::FLoudnessNRTWorker::FLoudnessNRTWorker(const FAnalyzerNRTParameters & InParams,const FLoudnessNRTSettings & InAnalyzerSettings)
```

[Разбор связанной реализации](symbols-0596.md#sym-595051)

Комментарий исходника

```
Construct a worker
```

<a id="sym-595255"></a>

## Audio::FLoudnessNRTWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 105 · prototype

```
void Audio::FLoudnessNRTWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerNRTResult * OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595052)

Комментарий исходника

```
Analyzes input sample buffer and updates result.
```

<a id="sym-595256"></a>

## Audio::FLoudnessNRTWorker::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 110 · prototype

```
void Audio::FLoudnessNRTWorker::Finalize(IAnalyzerNRTResult * OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595053)

Комментарий исходника

```
Call when all audio data has been analyzed.
```

<a id="sym-595257"></a>

## Audio::FLoudnessNRTWorker::AnalyzeWindow

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 115 · prototype

```
void Audio::FLoudnessNRTWorker::AnalyzeWindow(TArrayView<const float> InWindow,FLoudnessNRTResult & OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595054)

Комментарий исходника

```
Analyze a single window
```

<a id="sym-595258"></a>

## Audio::FLoudnessNRTFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 135 · prototype

```
FName Audio::FLoudnessNRTFactory::GetName() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595055)

Комментарий исходника

```
Name of specific analyzer type.
```

<a id="sym-595259"></a>

## Audio::FLoudnessNRTFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 138 · prototype

```
FString Audio::FLoudnessNRTFactory::GetTitle() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595056)

Комментарий исходника

```
Human readable name of analyzer.
```

<a id="sym-595260"></a>

## Audio::FLoudnessNRTFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 141 · prototype

```
TUniquePtr<IAnalyzerNRTResult> Audio::FLoudnessNRTFactory::NewResult() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595057)

Комментарий исходника

```
Creates a new FLoudnessNRTResult
```

<a id="sym-595261"></a>

## Audio::FLoudnessNRTFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/LoudnessNRTFactory.h, строка 144 · prototype

```
TUniquePtr<IAnalyzerNRTWorker> Audio::FLoudnessNRTFactory::NewWorker(const FAnalyzerNRTParameters & InParams,const IAnalyzerNRTSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595058)

Комментарий исходника

```
Creates a new FLoudnessNRTWorker. This expects IAnalyzerNRTSettings to be a valid pointer to a FLoudnessNRTSettings object.
```

<a id="sym-595262"></a>

## Audio::FMaxStrengthPitchTracker::FMaxStrengthPitchTracker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MaxStrengthPitchTracker.h, строка 27 · prototype

```
UE_API Audio::FMaxStrengthPitchTracker::FMaxStrengthPitchTracker(const FMaxStrengthPitchTrackerSettings & InSettings,TUniquePtr<IPitchDetector> InDetector)
```

[Разбор связанной реализации](symbols-0596.md#sym-595060)

Комментарий исходника

```
Constructor accepts settings and a unique pointer to the pitch detector.
```

<a id="sym-595263"></a>

## Audio::FMaxStrengthPitchTracker::~FMaxStrengthPitchTracker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MaxStrengthPitchTracker.h, строка 29 · prototype

```
UE_API Audio::FMaxStrengthPitchTracker::~FMaxStrengthPitchTracker()
```

[Разбор связанной реализации](symbols-0596.md#sym-595061)

<a id="sym-595264"></a>

## Audio::FMaxStrengthPitchTracker::TrackPitches

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MaxStrengthPitchTracker.h, строка 32 · prototype

```
UE_API void Audio::FMaxStrengthPitchTracker::TrackPitches(const FAlignedFloatBuffer & InMonoAudio,TArray<FPitchTrackInfo> & OutPitchTracks)
```

[Разбор связанной реализации](symbols-0596.md#sym-595062)

Комментарий исходника

```
Append pitch tracks to processed audio.
```

<a id="sym-595265"></a>

## Audio::FMaxStrengthPitchTracker::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MaxStrengthPitchTracker.h, строка 35 · prototype

```
UE_API void Audio::FMaxStrengthPitchTracker::Finalize(TArray<FPitchTrackInfo> & OutPitchTracks)
```

[Разбор связанной реализации](symbols-0596.md#sym-595063)

Комментарий исходника

```
Call when all audio has been processed. Appends pitch tracks to OutPitchTracks.
```

<a id="sym-595266"></a>

## Audio::FMeterAnalyzer::FMeterAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MeterAnalyzer.h, строка 46 · prototype

```
UE_API Audio::FMeterAnalyzer::FMeterAnalyzer(float InSampleRate,int32 NumChannels,const FMeterAnalyzerSettings & InSettings)
```

[Разбор связанной реализации](symbols-0596.md#sym-595068)

Комментарий исходника

```
Construct analyzer
```

<a id="sym-595267"></a>

## Audio::FMeterAnalyzer::ProcessAudio

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MeterAnalyzer.h, строка 51 · prototype

```
UE_API FMeterAnalyzerResults Audio::FMeterAnalyzer::ProcessAudio(TArrayView<const float> InSampleView)
```

[Разбор связанной реализации](symbols-0596.md#sym-595069)

Комментарий исходника

```
Calculate the meter results for the input samples.  Will return the current meter and the current peak value of the analyzer.
```

<a id="sym-595268"></a>

## Audio::FMeterAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MeterAnalyzer.h, строка 56 · prototype

```
UE_API const FMeterAnalyzerSettings & Audio::FMeterAnalyzer::GetSettings() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595070)

Комментарий исходника

```
Return const reference to settings used inside this analyzer.
```

<a id="sym-595269"></a>

## Audio::FMeterResult::FMeterResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MeterFactory.h, строка 46 · function

```
Audio::FMeterResult::FMeterResult()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-595270"></a>

## Audio::FMeterResult::Add

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MeterFactory.h, строка 49 · prototype

```
void Audio::FMeterResult::Add(const FMeterEntry & InEntry)
```

[Разбор связанной реализации](symbols-0596.md#sym-595071)

Комментарий исходника

```
Appends an FMeterEntry to the container.
```

<a id="sym-595271"></a>

## Audio::FMeterResult::GetChannelMeterArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MeterFactory.h, строка 52 · prototype

```
const TArray<FMeterEntry> & Audio::FMeterResult::GetChannelMeterArray(int32 ChannelIdx) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595072)

Комментарий исходника

```
Returns const reference to FMeterEntry array for individual channel.
```

<a id="sym-595272"></a>

## Audio::FMeterResult::GetMeterArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MeterFactory.h, строка 55 · prototype

```
const TArray<FMeterEntry> & Audio::FMeterResult::GetMeterArray() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595073)

Комментарий исходника

```
Returns const reference to FMeterEntry array associated with overall loudness.
```

<a id="sym-595273"></a>

## Audio::FMeterResult::GetNumChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MeterFactory.h, строка 58 · prototype

```
int32 Audio::FMeterResult::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595074)

Комментарий исходника

```
Returns the number of channels.
```

<a id="sym-595274"></a>

## Audio::FMeterWorker::FMeterWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MeterFactory.h, строка 72 · prototype

```
Audio::FMeterWorker::FMeterWorker(const FAnalyzerParameters & InParams,const FMeterSettings & InAnalyzerSettings)
```

[Разбор связанной реализации](symbols-0596.md#sym-595075)

Комментарий исходника

```
Construct a worker
```

<a id="sym-595275"></a>

## Audio::FMeterWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MeterFactory.h, строка 75 · prototype

```
void Audio::FMeterWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerResult * OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595076)

Комментарий исходника

```
Analyzes input sample buffer and updates result.
```

<a id="sym-595276"></a>

## Audio::FMeterFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MeterFactory.h, строка 95 · prototype

```
FName Audio::FMeterFactory::GetName() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595077)

Комментарий исходника

```
Name of specific analyzer type.
```

<a id="sym-595277"></a>

## Audio::FMeterFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MeterFactory.h, строка 98 · prototype

```
FString Audio::FMeterFactory::GetTitle() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595078)

Комментарий исходника

```
Human readable name of analyzer.
```

<a id="sym-595278"></a>

## Audio::FMeterFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MeterFactory.h, строка 101 · prototype

```
TUniquePtr<IAnalyzerResult> Audio::FMeterFactory::NewResult() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595079)

Комментарий исходника

```
Creates a new FLoudnessNRTResult
```

<a id="sym-595279"></a>

## Audio::FMeterFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/MeterFactory.h, строка 104 · prototype

```
TUniquePtr<IAnalyzerWorker> Audio::FMeterFactory::NewWorker(const FAnalyzerParameters & InParams,const IAnalyzerSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595080)

Комментарий исходника

```
Creates a new FLoudnessWorker. This expects IAnalyzerNRTSettings to be a valid pointer to a FLoudnessSettings object.
```

<a id="sym-595280"></a>

## Audio::FOnsetStrengthAnalyzer::FOnsetStrengthAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetAnalyzer.h, строка 55 · prototype

```
UE_API Audio::FOnsetStrengthAnalyzer::FOnsetStrengthAnalyzer(const FOnsetStrengthSettings & InSettings,float InSampleRate)
```

[Разбор связанной реализации](symbols-0596.md#sym-595081)

<a id="sym-595281"></a>

## Audio::FOnsetStrengthAnalyzer::CalculateOnsetStrengths

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetAnalyzer.h, строка 58 · prototype

```
UE_API void Audio::FOnsetStrengthAnalyzer::CalculateOnsetStrengths(TArrayView<const float> InSamples,TArray<float> & OutOnsetStrengths)
```

[Разбор связанной реализации](symbols-0596.md#sym-595082)

Комментарий исходника

```
Calculates onset strengths from audio and fills OutOnsetStrengths with generated onset strengths
```

<a id="sym-595282"></a>

## Audio::FOnsetStrengthAnalyzer::FlushAudio

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetAnalyzer.h, строка 61 · prototype

```
UE_API void Audio::FOnsetStrengthAnalyzer::FlushAudio(TArray<float> & OutEnvelopeStrengths)
```

[Разбор связанной реализации](symbols-0596.md#sym-595083)

Комментарий исходника

```
Call when done processing audio for an audio analyzer
```

<a id="sym-595283"></a>

## Audio::FOnsetStrengthAnalyzer::Reset

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetAnalyzer.h, строка 64 · prototype

```
UE_API void Audio::FOnsetStrengthAnalyzer::Reset()
```

[Разбор связанной реализации](symbols-0596.md#sym-595084)

Комментарий исходника

```
Call to reset internal counters and lag spectra.
```

<a id="sym-595284"></a>

## Audio::FOnsetStrengthAnalyzer::GetTimestampForIndex

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetAnalyzer.h, строка 67 · prototype

```
UE_API float Audio::FOnsetStrengthAnalyzer::GetTimestampForIndex(const FOnsetStrengthSettings & InSettings,float InSampleRate,int32 InIndex)
```

[Разбор связанной реализации](symbols-0596.md#sym-595085)

Комментарий исходника

```
Converts an onset strength index into a timestamp.
```

<a id="sym-595285"></a>

## Audio::FOnsetStrengthAnalyzer::AnalyzeAudio

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetAnalyzer.h, строка 71 · prototype

```
void Audio::FOnsetStrengthAnalyzer::AnalyzeAudio(TArrayView<const float> InSamples,TArray<float> & OutEnvelopeStrengths,bool bDoFlush=false)
```

[Разбор связанной реализации](symbols-0596.md#sym-595086)

<a id="sym-595286"></a>

## Audio::FOnsetStrengthAnalyzer::GetNextOnsetStrength

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetAnalyzer.h, строка 74 · prototype

```
float Audio::FOnsetStrengthAnalyzer::GetNextOnsetStrength(TArrayView<const float> InSamples)
```

[Разбор связанной реализации](symbols-0596.md#sym-595087)

Комментарий исходника

```
Processes single audio window
```

<a id="sym-595287"></a>

## Audio::OnsetExtractIndices

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetAnalyzer.h, строка 104 · prototype

```
void Audio::OnsetExtractIndices(const FPeakPickerSettings & InSettings,TArrayView<const float> InOnsetEnvelope,TArray<int32> & OutOnsetIndices)
```

[Разбор связанной реализации](symbols-0596.md#sym-595088)

Комментарий исходника

```
Extract onset indicies from an onset strength envelope.

InSettings is the peak picker settings used to pick onset peaks from an onset strength envelope.
InOnsetEnvelop is an onset strength envelope generated using the FOnsetStrengthAnalyzer.
OutOnsetIndices contains the indices where onsets occur.
```

<a id="sym-595288"></a>

## Audio::OnsetBacktrackIndices

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetAnalyzer.h, строка 110 · prototype

```
void Audio::OnsetBacktrackIndices(TArrayView<const float> InOnsetEnvelope,TArrayView<const int32> InOnsetIndices,TArray<int32> & OutBacktrackedOnsetIndices)
```

[Разбор связанной реализации](symbols-0596.md#sym-595089)

Комментарий исходника

```
Backtracks onset indices to the beginning of the onset attack. This is useful when generating 
splice points which retain the onset attack.
```

<a id="sym-595289"></a>

## Audio::FOnsetNRTSettings::FOnsetNRTSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 34 · function

```
Audio::FOnsetNRTSettings::FOnsetNRTSettings()
```

AST · строки 34–36

```
35 Инициализирует — : bDownmixToMono(false)
36 Пустое тело функции.
```

<a id="sym-595290"></a>

## Audio::FOnset::FOnset

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 54 · function

```
Audio::FOnset::FOnset()
```

AST · строки 54–58

```
55 Инициализирует — : Channel(0) , Timestamp(0.f) , Strength(0.f)
58 Пустое тело функции.
```

<a id="sym-595291"></a>

## Audio::FOnset::FOnset

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 60 · function

```
Audio::FOnset::FOnset(int32 InChannelIndex,float InTimestamp,float InStrength)
```

AST · строки 60–64

```
61 Инициализирует — : Channel(InChannelIndex) , Timestamp(InTimestamp) , Strength(InStrength)
64 Пустое тело функции.
```

<a id="sym-595292"></a>

## Audio::operator <<

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 68 · prototype

```
FArchive & Audio::operator <<(FArchive & Ar,FOnset & Frame)
```

[Разбор связанной реализации](symbols-0596.md#sym-595090)

Комментарий исходника

```
Serialize FOnset
```

<a id="sym-595293"></a>

## Audio::FOnsetNRTResult::FOnsetNRTResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 78 · prototype

```
UE_API Audio::FOnsetNRTResult::FOnsetNRTResult()
```

[Разбор связанной реализации](symbols-0596.md#sym-595091)

<a id="sym-595294"></a>

## Audio::FOnsetNRTResult::Serialize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 81 · prototype

```
UE_API void Audio::FOnsetNRTResult::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0596.md#sym-595092)

Комментарий исходника

```
Serialize or unserialize object
```

<a id="sym-595295"></a>

## Audio::FOnsetNRTResult::AddOnset

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 84 · prototype

```
UE_API void Audio::FOnsetNRTResult::AddOnset(int32 InChannelIndex,float InTimestamp,float InStrength)
```

[Разбор связанной реализации](symbols-0596.md#sym-595093)

Комментарий исходника

```
Add a single frame of CQT data
```

<a id="sym-595296"></a>

## Audio::FOnsetNRTResult::AddChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 87 · prototype

```
UE_API void Audio::FOnsetNRTResult::AddChannel(int32 InChannelIndex)
```

[Разбор связанной реализации](symbols-0596.md#sym-595094)

Комментарий исходника

```
Adds an empty channel. Useful if a channel exists without any onsets.
```

<a id="sym-595297"></a>

## Audio::FOnsetNRTResult::ContainsChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 90 · prototype

```
UE_API bool Audio::FOnsetNRTResult::ContainsChannel(int32 InChannelIndex) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595095)

Комментарий исходника

```
Returns true if this result contains the channel index.
```

<a id="sym-595298"></a>

## Audio::FOnsetNRTResult::GetOnsetsForChannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 93 · prototype

```
UE_API const TArray<FOnset> & Audio::FOnsetNRTResult::GetOnsetsForChannel(int32 InChannelIndex) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595096)

Комментарий исходника

```
Retrieve the array of frames for a single channel of audio.
```

<a id="sym-595299"></a>

## Audio::FOnsetNRTResult::GetChannelOnsetInterval

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 96 · prototype

```
UE_API FFloatInterval Audio::FOnsetNRTResult::GetChannelOnsetInterval(int32 InChannelIdx) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595097)

Комментарий исходника

```
Retrieve the interval of the maximum and minimum strengths of all onsets in channel.
```

<a id="sym-595300"></a>

## Audio::FOnsetNRTResult::GetChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 99 · prototype

```
UE_API void Audio::FOnsetNRTResult::GetChannels(TArray<int32> & OutChannels) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595098)

Комментарий исходника

```
Retrieve the channels available in the result.
```

<a id="sym-595301"></a>

## Audio::FOnsetNRTResult::GetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 102 · prototype

```
UE_API float Audio::FOnsetNRTResult::GetDurationInSeconds() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595099)

Комментарий исходника

```
Returns the duration of the analyzed audio in seconds
```

<a id="sym-595302"></a>

## Audio::FOnsetNRTResult::SetDurationInSeconds

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 105 · prototype

```
UE_API void Audio::FOnsetNRTResult::SetDurationInSeconds(float InDuration)
```

[Разбор связанной реализации](symbols-0596.md#sym-595100)

Комментарий исходника

```
Sets the duration of the analyzed audio in seconds
```

<a id="sym-595303"></a>

## Audio::FOnsetNRTResult::IsSortedChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 108 · prototype

```
UE_API bool Audio::FOnsetNRTResult::IsSortedChronologically() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595101)

Комментарий исходника

```
Returns true if FOnset arrays are sorted in chronologically ascending order via their timestamp.
```

<a id="sym-595304"></a>

## Audio::FOnsetNRTResult::SortChronologically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 111 · prototype

```
UE_API void Audio::FOnsetNRTResult::SortChronologically()
```

[Разбор связанной реализации](symbols-0596.md#sym-595102)

Комментарий исходника

```
Sorts FOnset arrays in chronologically ascnding order via their timestamp.
```

<a id="sym-595305"></a>

## Audio::FOnsetNRTWorker::FOnsetNRTWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 137 · prototype

```
UE_API Audio::FOnsetNRTWorker::FOnsetNRTWorker(const FAnalyzerNRTParameters & InParams,const FOnsetNRTSettings & InAnalyzerSettings)
```

[Разбор связанной реализации](symbols-0596.md#sym-595104)

Комментарий исходника

```
Constructor

InParams are the parameters which describe characteristics of the input audio.
InAnalyzerSettings are the settings which control various aspects of the algorithm.
```

<a id="sym-595306"></a>

## Audio::FOnsetNRTWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 145 · prototype

```
UE_API void Audio::FOnsetNRTWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerNRTResult * OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595105)

Комментарий исходника

```
Analyze audio and put results into results pointer.

 InAudio is an array view of audio.
 OutResult is a pointer to a valid FOnsetNRTResult
```

<a id="sym-595307"></a>

## Audio::FOnsetNRTWorker::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 152 · prototype

```
UE_API void Audio::FOnsetNRTWorker::Finalize(IAnalyzerNRTResult * OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595107)

Комментарий исходника

```
Call when analysis of audio asset is complete. 

 OutResult must be a pointer to a valid FOnsetNRTResult.
```

<a id="sym-595308"></a>

## Audio::FOnsetNRTWorker::AnalyzeMultichannel

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 157 · prototype

```
void Audio::FOnsetNRTWorker::AnalyzeMultichannel(TArrayView<const float> InAudio,IAnalyzerNRTResult * OutResult,bool bDoFlush)
```

[Разбор связанной реализации](symbols-0596.md#sym-595106)

Комментарий исходника

```
Analyze audio with multiple channels interleaved.
```

<a id="sym-595309"></a>

## Audio::FOnsetNRTWorker::AnalyzeWindow

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 159 · prototype

```
void Audio::FOnsetNRTWorker::AnalyzeWindow(const FAlignedFloatBuffer & InWindow,int32 InChannelIndex,FOnsetNRTResult & OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595108)

<a id="sym-595310"></a>

## Audio::FOnsetNRTWorker::ExtractOnsetsFromOnsetStrengths

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 161 · prototype

```
void Audio::FOnsetNRTWorker::ExtractOnsetsFromOnsetStrengths(FOnsetNRTResult & OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595109)

<a id="sym-595311"></a>

## Audio::FOnsetNRTWorker::Reset

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 163 · prototype

```
void Audio::FOnsetNRTWorker::Reset()
```

[Разбор связанной реализации](symbols-0596.md#sym-595110)

<a id="sym-595312"></a>

## Audio::FOnsetNRTFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 195 · prototype

```
UE_API FName Audio::FOnsetNRTFactory::GetName() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595111)

Комментарий исходника

```
Name of this analyzer type.
```

<a id="sym-595313"></a>

## Audio::FOnsetNRTFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 198 · prototype

```
UE_API FString Audio::FOnsetNRTFactory::GetTitle() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595112)

Комментарий исходника

```
Human readable name of this analyzer.
```

<a id="sym-595314"></a>

## Audio::FOnsetNRTFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 201 · prototype

```
UE_API TUniquePtr<IAnalyzerNRTResult> Audio::FOnsetNRTFactory::NewResult() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595113)

Комментарий исходника

```
Create a new FOnsetNRTResult.
```

<a id="sym-595315"></a>

## Audio::FOnsetNRTFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/OnsetNRTFactory.h, строка 207 · prototype

```
UE_API TUniquePtr<IAnalyzerNRTWorker> Audio::FOnsetNRTFactory::NewWorker(const FAnalyzerNRTParameters & InParams,const IAnalyzerNRTSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595114)

Комментарий исходника

```
Create a new FOnsetNRTWorker 

 InSettings must be a pointer to FOnsetNRTSetting
```

<a id="sym-595316"></a>

## Audio::FPeakPicker::FPeakPicker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/PeakPicker.h, строка 24 · prototype

```
UE_API Audio::FPeakPicker::FPeakPicker(const FPeakPickerSettings & InSettings)
```

[Разбор связанной реализации](symbols-0596.md#sym-595115)

<a id="sym-595317"></a>

## Audio::FPeakPicker::PickPeaks

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/PeakPicker.h, строка 26 · prototype

```
UE_API void Audio::FPeakPicker::PickPeaks(TArrayView<const float> InView,TArray<int32> & OutPeakIndices)
```

[Разбор связанной реализации](symbols-0596.md#sym-595116)

<a id="sym-595318"></a>

## Audio::IPitchDetector::~IPitchDetector

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/PitchTracker.h, строка 31 · prototype

```
Audio::IPitchDetector::~IPitchDetector()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-595319"></a>

## Audio::IPitchDetector::DetectPitches

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/PitchTracker.h, строка 38 · prototype

```
void Audio::IPitchDetector::DetectPitches(const FAlignedFloatBuffer & InMonoAudio,TArray<FPitchInfo> & OutPitches)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-595320"></a>

## Audio::IPitchDetector::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/PitchTracker.h, строка 48 · prototype

```
void Audio::IPitchDetector::Finalize(TArray<FPitchInfo> & OutPitches)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-595321"></a>

## Audio::IPitchTracker::~IPitchTracker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/PitchTracker.h, строка 66 · prototype

```
Audio::IPitchTracker::~IPitchTracker()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-595322"></a>

## Audio::IPitchTracker::TrackPitches

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/PitchTracker.h, строка 73 · prototype

```
void Audio::IPitchTracker::TrackPitches(const FAlignedFloatBuffer & InMonoAudio,TArray<FPitchTrackInfo> & OutPitchTracks)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-595323"></a>

## Audio::IPitchTracker::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/PitchTracker.h, строка 82 · prototype

```
void Audio::IPitchTracker::Finalize(TArray<FPitchTrackInfo> & OutPitchTracks)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-595324"></a>

## Audio::FSynesthesiaSpectrumResult::FSynesthesiaSpectrumResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/SynesthesiaSpectrumAnalysisFactory.h, строка 38 · function

```
Audio::FSynesthesiaSpectrumResult::FSynesthesiaSpectrumResult()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-595325"></a>

## Audio::FSynesthesiaSpectrumResult::Add

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/SynesthesiaSpectrumAnalysisFactory.h, строка 41 · prototype

```
void Audio::FSynesthesiaSpectrumResult::Add(FSynesthesiaSpectrumEntry && InEntry)
```

[Разбор связанной реализации](symbols-0596.md#sym-595117)

Комментарий исходника

```
Appends an FSynesthesiaSpectrumEntry to the container.
```

<a id="sym-595326"></a>

## Audio::FSynesthesiaSpectrumResult::GetChannelSpectrumArray

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/SynesthesiaSpectrumAnalysisFactory.h, строка 44 · prototype

```
const TArray<FSynesthesiaSpectrumEntry> & Audio::FSynesthesiaSpectrumResult::GetChannelSpectrumArray(int32 ChannelIdx) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595118)

Комментарий исходника

```
Returns const reference to FSynesthesiaSpectrumEntry array for individual channel.
```

<a id="sym-595327"></a>

## Audio::FSynesthesiaSpectrumResult::GetNumChannels

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/SynesthesiaSpectrumAnalysisFactory.h, строка 47 · prototype

```
int32 Audio::FSynesthesiaSpectrumResult::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595119)

Комментарий исходника

```
Returns the number of channels.
```

<a id="sym-595328"></a>

## Audio::FSynesthesiaSpectrumAnalysisWorker::FSynesthesiaSpectrumAnalysisWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/SynesthesiaSpectrumAnalysisFactory.h, строка 61 · prototype

```
Audio::FSynesthesiaSpectrumAnalysisWorker::FSynesthesiaSpectrumAnalysisWorker(const FAnalyzerParameters & InParams,const FSynesthesiaSpectrumAnalysisSettings & InAnalyzerSettings)
```

[Разбор связанной реализации](symbols-0596.md#sym-595120)

Комментарий исходника

```
Construct a worker
```

<a id="sym-595329"></a>

## Audio::FSynesthesiaSpectrumAnalysisWorker::Analyze

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/SynesthesiaSpectrumAnalysisFactory.h, строка 64 · prototype

```
void Audio::FSynesthesiaSpectrumAnalysisWorker::Analyze(TArrayView<const float> InAudio,IAnalyzerResult * OutResult)
```

[Разбор связанной реализации](symbols-0596.md#sym-595121)

Комментарий исходника

```
Analyzes input sample buffer and updates result.
```

<a id="sym-595330"></a>

## Audio::FSynesthesiaSpectrumAnalysisFactory::GetName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/SynesthesiaSpectrumAnalysisFactory.h, строка 93 · prototype

```
FName Audio::FSynesthesiaSpectrumAnalysisFactory::GetName() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595122)

Комментарий исходника

```
Name of specific analyzer type.
```

<a id="sym-595331"></a>

## Audio::FSynesthesiaSpectrumAnalysisFactory::GetTitle

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/SynesthesiaSpectrumAnalysisFactory.h, строка 96 · prototype

```
FString Audio::FSynesthesiaSpectrumAnalysisFactory::GetTitle() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595123)

Комментарий исходника

```
Human readable name of analyzer.
```

<a id="sym-595332"></a>

## Audio::FSynesthesiaSpectrumAnalysisFactory::NewResult

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/SynesthesiaSpectrumAnalysisFactory.h, строка 99 · prototype

```
TUniquePtr<IAnalyzerResult> Audio::FSynesthesiaSpectrumAnalysisFactory::NewResult() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595124)

Комментарий исходника

```
Creates a new FSynesthesiaSpectrumResult
```

<a id="sym-595333"></a>

## Audio::FSynesthesiaSpectrumAnalysisFactory::NewWorker

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/SynesthesiaSpectrumAnalysisFactory.h, строка 102 · prototype

```
TUniquePtr<IAnalyzerWorker> Audio::FSynesthesiaSpectrumAnalysisFactory::NewWorker(const FAnalyzerParameters & InParams,const IAnalyzerSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595125)

Комментарий исходника

```
Creates a new FSynesthesiaSpectrumAnalysisWorker. This expects IAnalyzerNRTSettings to be a valid pointer to a FSynesthesiaSpectrumAnalysisSettings object.
```

<a id="sym-595334"></a>

## Audio::FSynesthesiaSpectrumAnalyzer::FSynesthesiaSpectrumAnalyzer

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/SynesthesiaSpectrumAnalyzer.h, строка 41 · prototype

```
UE_API Audio::FSynesthesiaSpectrumAnalyzer::FSynesthesiaSpectrumAnalyzer(float InSampleRate,const FSynesthesiaSpectrumAnalyzerSettings & InSettings)
```

[Разбор связанной реализации](symbols-0596.md#sym-595126)

Комментарий исходника

```
Construct analyzer
```

<a id="sym-595335"></a>

## Audio::FSynesthesiaSpectrumAnalyzer::ProcessAudio

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/SynesthesiaSpectrumAnalyzer.h, строка 46 · prototype

```
UE_API void Audio::FSynesthesiaSpectrumAnalyzer::ProcessAudio(TArrayView<const float> InSampleView,TArrayView<float> OutSpectrum)
```

[Разбор связанной реализации](symbols-0596.md#sym-595127)

Комментарий исходника

```
Calculate the spectrum values for the input samples. OutSpectrum should have (num input samples / 2) + 1 values.
```

<a id="sym-595336"></a>

## Audio::FSynesthesiaSpectrumAnalyzer::GetSettings

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/SynesthesiaSpectrumAnalyzer.h, строка 51 · prototype

```
UE_API const FSynesthesiaSpectrumAnalyzerSettings & Audio::FSynesthesiaSpectrumAnalyzer::GetSettings() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595128)

Комментарий исходника

```
Return const reference to settings used inside this analyzer.
```

<a id="sym-595337"></a>

## Audio::FYINPitchDetector::FYINPitchDetector

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/YINPitchDetector.h, строка 49 · prototype

```
UE_API Audio::FYINPitchDetector::FYINPitchDetector(const FYINPitchDetectorSettings & InSettings,float InSampleRate)
```

[Разбор связанной реализации](symbols-0596.md#sym-595130)

Комментарий исходника

```
Create a YIN pitch detector with the given settings and sample rate.
```

<a id="sym-595338"></a>

## Audio::FYINPitchDetector::~FYINPitchDetector

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/YINPitchDetector.h, строка 51 · prototype

```
UE_API Audio::FYINPitchDetector::~FYINPitchDetector()
```

[Разбор связанной реализации](symbols-0596.md#sym-595131)

<a id="sym-595339"></a>

## Audio::FYINPitchDetector::DetectPitches

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/YINPitchDetector.h, строка 59 · prototype

```
UE_API void Audio::FYINPitchDetector::DetectPitches(const FAlignedFloatBuffer & InMonoAudio,TArray<FPitchInfo> & OutPitches)
```

[Разбор связанной реализации](symbols-0596.md#sym-595135)

Комментарий исходника

```
Detect pitches in the audio. May be called repeatedly with consecutive buffers.

@param InMonoAudio - A mono audio buffer of any length.
@param OutPitches  - Detected pitch observations are appended to this array.
                     At most one entry is appended per analysis window.
```

<a id="sym-595340"></a>

## Audio::FYINPitchDetector::Finalize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/YINPitchDetector.h, строка 62 · prototype

```
UE_API void Audio::FYINPitchDetector::Finalize(TArray<FPitchInfo> & OutPitches)
```

[Разбор связанной реализации](symbols-0596.md#sym-595136)

Комментарий исходника

```
Resets internal buffers. No additional pitches are emitted on Finalize.
```

<a id="sym-595341"></a>

## Audio::FYINPitchDetector::ComputeDifferenceFunction

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/YINPitchDetector.h, строка 69 · prototype

```
void Audio::FYINPitchDetector::ComputeDifferenceFunction(const FAlignedFloatBuffer & InWindow)
```

[Разбор связанной реализации](symbols-0596.md#sym-595132)

Комментарий исходника

```
Compute the difference function d(τ) = m₁ + m₂(τ) - 2r(τ) via FFT-based cross-correlation.
 r(τ) = Σ_{t=0}^{W/2-1} x[t]·x[t+τ]  is computed with FBlockCorrelator (O(N log N)).
 m₁ = r(0), and m₂(τ) is updated with a O(1) sliding sum of squares per lag.
```

<a id="sym-595342"></a>

## Audio::FYINPitchDetector::NormalizeDifferenceFunction

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/YINPitchDetector.h, строка 72 · prototype

```
void Audio::FYINPitchDetector::NormalizeDifferenceFunction()
```

[Разбор связанной реализации](symbols-0596.md#sym-595133)

Комментарий исходника

```
Normalize d(τ) in-place to the cumulative mean normalized difference d'(τ).
```

<a id="sym-595343"></a>

## Audio::FYINPitchDetector::FindFundamentalLag

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaCore/Public/YINPitchDetector.h, строка 76 · prototype

```
bool Audio::FYINPitchDetector::FindFundamentalLag(float & OutLag,float & OutStrength) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595134)

Комментарий исходника

```
Find the best lag via threshold + parabolic refinement.
@return true if a voiced lag was found, writing its sub-sample value to OutLag.
```

<a id="sym-595344"></a>

## UAudioSynesthesiaNRTFactory::ConfigureProperties

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Classes/AudioSynesthesiaNRTFactory.h, строка 24 · prototype

```
bool UAudioSynesthesiaNRTFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0596.md#sym-595383)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-595345"></a>

## UAudioSynesthesiaNRTFactory::FactoryCreateNew

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Classes/AudioSynesthesiaNRTFactory.h, строка 25 · prototype

```
UObject * UAudioSynesthesiaNRTFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0596.md#sym-595384)

<a id="sym-595346"></a>

## UAudioSynesthesiaNRTSettingsFactory::ConfigureProperties

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Classes/AudioSynesthesiaNRTSettingsFactory.h, строка 24 · prototype

```
bool UAudioSynesthesiaNRTSettingsFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0596.md#sym-595386)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-595347"></a>

## UAudioSynesthesiaNRTSettingsFactory::FactoryCreateNew

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Classes/AudioSynesthesiaNRTSettingsFactory.h, строка 25 · prototype

```
UObject * UAudioSynesthesiaNRTSettingsFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0596.md#sym-595387)

<a id="sym-595348"></a>

## UAudioSynesthesiaSettingsFactory::ConfigureProperties

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Classes/AudioSynesthesiaSettingsFactory.h, строка 24 · prototype

```
bool UAudioSynesthesiaSettingsFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0596.md#sym-595389)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-595349"></a>

## UAudioSynesthesiaSettingsFactory::FactoryCreateNew

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Classes/AudioSynesthesiaSettingsFactory.h, строка 25 · prototype

```
UObject * UAudioSynesthesiaSettingsFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0596.md#sym-595390)

<a id="sym-595350"></a>

## UAssetDefinition_AudioSynesthesiaDynamic::GetAssetDisplayName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaDynamic.cpp, строка 7 · function

```
FText UAssetDefinition_AudioSynesthesiaDynamic::GetAssetDisplayName() const
```

AST · строки 7–14

```
9 Если (SynesthesiaCDO)
11   Возвращает SynesthesiaCDO->GetAssetActionName()
13 Возвращает FText::FromString(TEXT("Audio Analyzer Asset Base"))
```

<a id="sym-595351"></a>

## UAssetDefinition_AudioSynesthesiaDynamic::GetAssetColor

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaDynamic.cpp, строка 16 · function

```
FLinearColor UAssetDefinition_AudioSynesthesiaDynamic::GetAssetColor() const
```

AST · строки 16–23

```
18 Если (SynesthesiaCDO)
20   Возвращает SynesthesiaCDO->GetTypeColor()
22 Возвращает FColor::White
```

<a id="sym-595352"></a>

## UAssetDefinition_AudioSynesthesiaDynamic::GetAssetClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaDynamic.cpp, строка 25 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AudioSynesthesiaDynamic::GetAssetClass() const
```

AST · строки 25–38

```
27 Если (SynesthesiaCDO)
29   Если (UClass* SupportedClass = SynesthesiaCDO->GetSupportedClass())
31     Возвращает SupportedClass
34   Возвращает SynesthesiaCDO->GetClass()
37 Возвращает UAudioAnalyzerAssetBase::StaticClass()
```

<a id="sym-595353"></a>

## UAssetDefinition_AudioSynesthesiaDynamic::Initialize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaDynamic.cpp, строка 40 · function

```
void UAssetDefinition_AudioSynesthesiaDynamic::Initialize(TSubclassOf<UAudioAnalyzerAssetBase> InClass)
```

AST · строки 40–43

```
42 Записывает в SynesthesiaCDO значение TStrongObjectPtr(InClass->GetDefaultObject<UAudioAnalyzerAssetBase>())
```

<a id="sym-595354"></a>

## UAssetDefinition_AudioSynesthesiaDynamic::GetAssetDisplayName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaDynamic.h, строка 15 · prototype

```
FText UAssetDefinition_AudioSynesthesiaDynamic::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595350)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-595355"></a>

## UAssetDefinition_AudioSynesthesiaDynamic::GetAssetColor

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaDynamic.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_AudioSynesthesiaDynamic::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595351)

<a id="sym-595356"></a>

## UAssetDefinition_AudioSynesthesiaDynamic::GetAssetClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaDynamic.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_AudioSynesthesiaDynamic::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0596.md#sym-595352)

<a id="sym-595357"></a>

## UAssetDefinition_AudioSynesthesiaDynamic::CanRegisterStatically

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaDynamic.h, строка 18 · function

```
bool UAssetDefinition_AudioSynesthesiaDynamic::CanRegisterStatically() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-595358"></a>

## UAssetDefinition_AudioSynesthesiaDynamic::Initialize

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaDynamic.h, строка 21 · prototype

```
void UAssetDefinition_AudioSynesthesiaDynamic::Initialize(TSubclassOf<UAudioAnalyzerAssetBase> InClass)
```

[Разбор связанной реализации](symbols-0596.md#sym-595353)

<a id="sym-595359"></a>

## UAssetDefinition_AudioSynesthesiaNRT::GetAssetDisplayName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaNRT.h, строка 15 · function

```
FText UAssetDefinition_AudioSynesthesiaNRT::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_AudioSynesthesiaNRT", "Synesthesia NRT". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_AudioSynesthesiaNRT", "Synesthesia NRT")
```

<a id="sym-595360"></a>

## UAssetDefinition_AudioSynesthesiaNRT::GetAssetColor

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaNRT.h, строка 16 · function

```
FLinearColor UAssetDefinition_AudioSynesthesiaNRT::GetAssetColor() const
```

Возвращает результат FColor с аргументами 200.0f, 150.0f, 200.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FColor(200.0f, 150.0f, 200.0f)
```

<a id="sym-595361"></a>

## UAssetDefinition_AudioSynesthesiaNRT::GetAssetClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaNRT.h, строка 17 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AudioSynesthesiaNRT::GetAssetClass() const
```

Возвращает результат UAudioSynesthesiaNRT::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает UAudioSynesthesiaNRT::StaticClass()
```

<a id="sym-595362"></a>

## UAssetDefinition_AudioSynesthesiaNRT::GetAssetCategories

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaNRT.h, строка 18 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AudioSynesthesiaNRT::GetAssetCategories() const
```

AST · строки 18–27

```
20 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_AudioSynesthesiaNRTSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_AudioSynesthesiaNRTSubMenuSection", "Analysis"), ECategoryMenuType::Section)) };
26 Возвращает Categories
```

<a id="sym-595363"></a>

## UAssetDefinition_AudioSynesthesiaNRTSettings::GetAssetDisplayName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaNRTSettings.h, строка 14 · function

```
FText UAssetDefinition_AudioSynesthesiaNRTSettings::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_AudioSynesthesiaNRTSettings", "Synesthesia NRT Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_AudioSynesthesiaNRTSettings", "Synesthesia NRT Settings")
```

<a id="sym-595364"></a>

## UAssetDefinition_AudioSynesthesiaNRTSettings::GetAssetColor

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaNRTSettings.h, строка 15 · function

```
FLinearColor UAssetDefinition_AudioSynesthesiaNRTSettings::GetAssetColor() const
```

Возвращает результат FColor с аргументами 100.0f, 100.0f, 100.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(100.0f, 100.0f, 100.0f)
```

<a id="sym-595365"></a>

## UAssetDefinition_AudioSynesthesiaNRTSettings::GetAssetClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaNRTSettings.h, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AudioSynesthesiaNRTSettings::GetAssetClass() const
```

Возвращает результат UAudioSynesthesiaNRTSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает UAudioSynesthesiaNRTSettings::StaticClass()
```

<a id="sym-595366"></a>

## UAssetDefinition_AudioSynesthesiaNRTSettings::GetAssetCategories

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaNRTSettings.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AudioSynesthesiaNRTSettings::GetAssetCategories() const
```

AST · строки 17–26

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_AudioSynesthesiaNRTSettingsSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_AudioSynesthesiaNRTSettingsSubMenuSection", "Analysis"), ECategoryMenuType::Section)) };
25 Возвращает Categories
```

<a id="sym-595367"></a>

## UAssetDefinition_AudioSynesthesiaSettings::GetAssetDisplayName

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaSettings.h, строка 14 · function

```
FText UAssetDefinition_AudioSynesthesiaSettings::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_AudioSynesthesiaSettings", "Synesthesia Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_AudioSynesthesiaSettings", "Synesthesia Settings")
```

<a id="sym-595368"></a>

## UAssetDefinition_AudioSynesthesiaSettings::GetAssetColor

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaSettings.h, строка 15 · function

```
FLinearColor UAssetDefinition_AudioSynesthesiaSettings::GetAssetColor() const
```

Возвращает результат FColor с аргументами 100.0f, 50.0f, 100.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(100.0f, 50.0f, 100.0f)
```

<a id="sym-595369"></a>

## UAssetDefinition_AudioSynesthesiaSettings::GetAssetClass

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaSettings.h, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AudioSynesthesiaSettings::GetAssetClass() const
```

Возвращает результат UAudioSynesthesiaSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает UAudioSynesthesiaSettings::StaticClass()
```

<a id="sym-595370"></a>

## UAssetDefinition_AudioSynesthesiaSettings::GetAssetCategories

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AssetDefinition_AudioSynesthesiaSettings.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AudioSynesthesiaSettings::GetAssetCategories() const
```

AST · строки 17–26

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Audio, NSLOCTEXT("AssetDefinition", "AssetDefinition_AudioSynesthesiaSettingsSubMenu", "Advanced"), FCategoryPath(NSLOCTEXT("AssetDefinition", "AssetDefinition_AudioSynesthesiaSettingsSubMenuSection", "Analysis"), ECategoryMenuType::Section)) };
25 Возвращает Categories
```

<a id="sym-595371"></a>

## Audio::FAssetClassParentFilter::IsClassAllowed

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaClassFilter.cpp, строка 8 · function

```
bool Audio::FAssetClassParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 8–12

```
10 Возвращает !InClass->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-595372"></a>

## Audio::FAssetClassParentFilter::IsUnloadedClassAllowed

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaClassFilter.cpp, строка 14 · function

```
bool Audio::FAssetClassParentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 14–18

```
16 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-595373"></a>

## Audio::FAssetClassParentFilter::IsClassAllowed

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaClassFilter.h, строка 19 · prototype

```
bool Audio::FAssetClassParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

[Разбор связанной реализации](symbols-0596.md#sym-595371)

<a id="sym-595374"></a>

## Audio::FAssetClassParentFilter::IsUnloadedClassAllowed

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaClassFilter.h, строка 21 · prototype

```
bool Audio::FAssetClassParentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

[Разбор связанной реализации](symbols-0596.md#sym-595372)

<a id="sym-595375"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaEditorModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioSynesthesiaEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-595376"></a>

## FAudioSynesthesiaEditorModule::FAudioSynesthesiaEditorModule

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaEditorModule.cpp, строка 18 · function

```
FAudioSynesthesiaEditorModule::FAudioSynesthesiaEditorModule()
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-595377"></a>

## FAudioSynesthesiaEditorModule::StartupModule

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaEditorModule.cpp, строка 21 · function

```
void FAudioSynesthesiaEditorModule::StartupModule()
```

AST · строки 21–25

```
23 Объявляет — AUDIO_ANALYSIS_LLM_SCOPE RegisterAssetActions();
```

<a id="sym-595378"></a>

## FAudioSynesthesiaEditorModule::ShutdownModule

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaEditorModule.cpp, строка 27 · function

```
void FAudioSynesthesiaEditorModule::ShutdownModule()
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-595379"></a>

## FAudioSynesthesiaEditorModule::RegisterAssetActions

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaEditorModule.cpp, строка 31 · function

```
void FAudioSynesthesiaEditorModule::RegisterAssetActions()
```

AST · строки 31–36

```
33 Вызывает RegisterAudioSynesthesiaChildAssetDefinitionFor<UAudioSynesthesiaNRT>()
34 Вызывает RegisterAudioSynesthesiaChildAssetDefinitionFor<UAudioSynesthesiaNRTSettings>()
35 Вызывает RegisterAudioSynesthesiaChildAssetDefinitionFor<UAudioSynesthesiaSettings>()
```

<a id="sym-595380"></a>

## FAudioSynesthesiaEditorModule::RegisterAudioSynesthesiaChildAssetDefinitionFor

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaEditorModule.cpp, строка 41 · function

```
void FAudioSynesthesiaEditorModule::RegisterAudioSynesthesiaChildAssetDefinitionFor()
```

AST · строки 41–71

```
44 Цикл — for (TObjectIterator<UClass> It; It; ++It)
46   Объявляет — UClass* ChildClass = *It;
47   Если (ChildClass->HasAnyClassFlags(CLASS_Abstract))
49     Переходит к следующей итерации — continue;
53   Объявляет — UClass* ParentClass = ChildClass->GetSuperClass();
54   Если (ParentClass && ParentClass->IsChildOf(SynesthesiaAssetType::StaticClass()))
56     Объявляет — SynesthesiaAssetType* Synesthesia = ChildClass->GetDefaultObject<SynesthesiaAssetType>();
57     Вызывает check(Synesthesia)
59     Если (!RegisteredActions.Contains(Synesthesia) && Synesthesia->HasAssetActions())
61       Вызывает RegisteredActions.Add(Synesthesia)
62       Объявляет — UAssetDefinition_AudioSynesthesiaDynamic* Definition = NewObject<UAssetDefinition_AudioSynesthesiaDynamic>( GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UAssetDefinition_AudioSynesthesiaDynamic::StaticClass()) );
66       Вызывает Definition->Initialize(TSubclassOf<UAudioAnalyzerAssetBase>(ChildClass))
67       Вызывает UAssetDefinitionRegistry::Get()->RegisterAssetDefinition(Definition)
```

<a id="sym-595381"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaEditorModule.cpp, строка 75 · prototype

```
IMPLEMENT_MODULE(FAudioSynesthesiaEditorModule,AudioSynesthesiaEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-595382"></a>

## UAudioSynesthesiaNRTFactory::UAudioSynesthesiaNRTFactory

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaNRTFactory.cpp, строка 14 · function

```
UAudioSynesthesiaNRTFactory::UAudioSynesthesiaNRTFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–23

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в SupportedClass значение UAudioSynesthesiaNRT::StaticClass()
19 Записывает в bCreateNew значение true
20 Записывает в bEditorImport значение false
21 Записывает в bEditAfterNew значение true
22 Записывает в AudioSynesthesiaNRTClass значение nullptr
```

<a id="sym-595383"></a>

## UAudioSynesthesiaNRTFactory::ConfigureProperties

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaNRTFactory.cpp, строка 25 · function

```
bool UAudioSynesthesiaNRTFactory::ConfigureProperties()
```

AST · строки 25–51

```
27 Записывает в AudioSynesthesiaNRTClass значение nullptr
30 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
32 Объявляет — FClassViewerInitializationOptions Options;
33 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
35 Объявляет — TSharedPtr<Audio::FAssetClassParentFilter> Filter = MakeShareable(new Audio::FAssetClassParentFilter);
36 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
38 Записывает в Filter->DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists
39 Вызывает Filter->AllowedChildrenOfClasses.Add(UAudioSynesthesiaNRT::StaticClass())
41 Объявляет — const FText TitleText = LOCTEXT("CreateAudioSynesthesiaNRTOptions", "Pick Synesthesia Class");
42 Объявляет — UClass* ChosenClass = nullptr;
43 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, UAudioSynesthesiaNRT::StaticClass());
45 Если (bPressedOk)
47   Записывает в AudioSynesthesiaNRTClass значение ChosenClass
50 Возвращает bPressedOk
```

<a id="sym-595384"></a>

## UAudioSynesthesiaNRTFactory::FactoryCreateNew

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaNRTFactory.cpp, строка 53 · function

```
UObject * UAudioSynesthesiaNRTFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 53–63

```
55 Объявляет — UAudioSynesthesiaNRT* NewAudioSynesthesiaNRT = nullptr;
56 Если (AudioSynesthesiaNRTClass != nullptr)
58   Записывает в NewAudioSynesthesiaNRT значение NewObject<UAudioSynesthesiaNRT>(InParent, AudioSynesthesiaNRTClass, InName, Flags)
60   Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("AudioSynesthesia.NRTCreated"))
62 Возвращает NewAudioSynesthesiaNRT
```

<a id="sym-595385"></a>

## UAudioSynesthesiaNRTSettingsFactory::UAudioSynesthesiaNRTSettingsFactory

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaNRTSettingsFactory.cpp, строка 12 · function

```
UAudioSynesthesiaNRTSettingsFactory::UAudioSynesthesiaNRTSettingsFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–21

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в SupportedClass значение UAudioSynesthesiaNRTSettings::StaticClass()
17 Записывает в bCreateNew значение true
18 Записывает в bEditorImport значение false
19 Записывает в bEditAfterNew значение true
20 Записывает в AudioSynesthesiaNRTSettingsClass значение nullptr
```

<a id="sym-595386"></a>

## UAudioSynesthesiaNRTSettingsFactory::ConfigureProperties

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaNRTSettingsFactory.cpp, строка 24 · function

```
bool UAudioSynesthesiaNRTSettingsFactory::ConfigureProperties()
```

AST · строки 24–50

```
26 Записывает в AudioSynesthesiaNRTSettingsClass значение nullptr
29 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
31 Объявляет — FClassViewerInitializationOptions Options;
32 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
34 Объявляет — TSharedPtr<Audio::FAssetClassParentFilter> Filter = MakeShareable(new Audio::FAssetClassParentFilter);
35 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
37 Записывает в Filter->DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists
38 Вызывает Filter->AllowedChildrenOfClasses.Add(UAudioSynesthesiaNRTSettings::StaticClass())
40 Объявляет — const FText TitleText = LOCTEXT("CreateAudioSynesthesiaNRTSettingOptions", "Pick Synesthesia Settings Class");
41 Объявляет — UClass* ChosenClass = nullptr;
42 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, UAudioSynesthesiaNRTSettings::StaticClass());
44 Если (bPressedOk)
46   Записывает в AudioSynesthesiaNRTSettingsClass значение ChosenClass
49 Возвращает bPressedOk
```

<a id="sym-595387"></a>

## UAudioSynesthesiaNRTSettingsFactory::FactoryCreateNew

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaNRTSettingsFactory.cpp, строка 52 · function

```
UObject * UAudioSynesthesiaNRTSettingsFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 52–61

```
54 Объявляет — UAudioSynesthesiaNRTSettings* NewAudioSynesthesiaNRTSettings = nullptr;
55 Если (AudioSynesthesiaNRTSettingsClass != nullptr)
57   Записывает в NewAudioSynesthesiaNRTSettings значение NewObject<UAudioSynesthesiaNRTSettings>(InParent, AudioSynesthesiaNRTSettingsClass, InName, Flags)
58   Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("AudioSynesthesia.NRTSettingsCreated"))
60 Возвращает NewAudioSynesthesiaNRTSettings
```

<a id="sym-595388"></a>

## UAudioSynesthesiaSettingsFactory::UAudioSynesthesiaSettingsFactory

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaSettingsFactory.cpp, строка 12 · function

```
UAudioSynesthesiaSettingsFactory::UAudioSynesthesiaSettingsFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–21

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в SupportedClass значение UAudioSynesthesiaSettings::StaticClass()
17 Записывает в bCreateNew значение true
18 Записывает в bEditorImport значение false
19 Записывает в bEditAfterNew значение true
20 Записывает в AudioSynesthesiaSettingsClass значение nullptr
```

<a id="sym-595389"></a>

## UAudioSynesthesiaSettingsFactory::ConfigureProperties

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaSettingsFactory.cpp, строка 24 · function

```
bool UAudioSynesthesiaSettingsFactory::ConfigureProperties()
```

AST · строки 24–50

```
26 Записывает в AudioSynesthesiaSettingsClass значение nullptr
29 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
31 Объявляет — FClassViewerInitializationOptions Options;
32 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
34 Объявляет — TSharedPtr<Audio::FAssetClassParentFilter> Filter = MakeShareable(new Audio::FAssetClassParentFilter);
35 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
37 Записывает в Filter->DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists
38 Вызывает Filter->AllowedChildrenOfClasses.Add(UAudioSynesthesiaSettings::StaticClass())
40 Объявляет — const FText TitleText = LOCTEXT("CreateAudioSynesthesiaSettingOptions", "Pick Synesthesia Settings Class");
41 Объявляет — UClass* ChosenClass = nullptr;
42 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, UAudioSynesthesiaSettings::StaticClass());
44 Если (bPressedOk)
46   Записывает в AudioSynesthesiaSettingsClass значение ChosenClass
49 Возвращает bPressedOk
```

<a id="sym-595390"></a>

## UAudioSynesthesiaSettingsFactory::FactoryCreateNew

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Private/AudioSynesthesiaSettingsFactory.cpp, строка 52 · function

```
UObject * UAudioSynesthesiaSettingsFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 52–62

```
54 Объявляет — UAudioSynesthesiaSettings* NewAudioSynesthesiaSettings = nullptr;
55 Если (AudioSynesthesiaSettingsClass != nullptr)
57   Записывает в NewAudioSynesthesiaSettings значение NewObject<UAudioSynesthesiaSettings>(InParent, AudioSynesthesiaSettingsClass, InName, Flags)
59   Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("AudioSynesthesia.SettingsCreated"))
61 Возвращает NewAudioSynesthesiaSettings
```

<a id="sym-595391"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Public/AudioSynesthesiaEditorModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioSynesthesiaEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-595392"></a>

## IAudioSynesthesiaEditorModule::RegisterAssetActions

Plugins/Runtime/AudioSynesthesia/Source/AudioSynesthesiaEditor/Public/AudioSynesthesiaEditorModule.h, строка 17 · prototype

```
void IAudioSynesthesiaEditorModule::RegisterAssetActions()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-595393"></a>

## AudioWidgets::FAudioAnalyzerRack::FAudioAnalyzerRack

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 19 · function

```
AudioWidgets::FAudioAnalyzerRack::FAudioAnalyzerRack(const FRackConstructParams & Params)
```

AST · строки 19–47

```
20 Инициализирует — : TabManagerLayoutName(Params.TabManagerLayoutName)
22 Если (TabManagerLayoutName.IsNone())
24   Записывает в TabManagerLayoutName значение TEXT("AudioWidgets_FAudioAnalyzerRack_v0")
30 Объявляет — TStringBuilder<256> StringBuilder;
31 Вызывает StringBuilder.Append(TabManagerLayoutName.ToString())
33 Объявляет — TArray<FName> RackUnitTypeNames;
34 Вызывает FAudioAnalyzerRackUnitRegistry::Get().GetRegisteredRackUnitTypeNames(RackUnitTypeNames)
35 Вызывает RackUnitTypeNames.Sort([](const FName& A, const FName& B) { return A.Compare(B) < 0; })
36 Перебор — for (FName RackUnitTypeName : RackUnitTypeNames)
38   Операция — StringBuilder << '_' << RackUnitTypeName
41 Записывает в TabManagerLayoutName значение FName(StringBuilder)
44 Записывает в ExcludedRackUnitTypes значение Params.ExcludedRackUnitTypes
45 Записывает в RackUnitConstructParams.StyleSet значение (Params.StyleSet != nullptr) ? Params.StyleSet : &FAudioWidgetsStyle::Get()
46 Записывает в RackUnitConstructParams.EditorSettingsClass значение Params.EditorSettingsClass
```

<a id="sym-595394"></a>

## AudioWidgets::FAudioAnalyzerRack::FAudioAnalyzerRack::__anon3c763acd0102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 35 · function

```
AudioWidgets::FAudioAnalyzerRack::FAudioAnalyzerRack::__anon3c763acd0102(const FName& A, const FName& B)
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — []
35 Возвращает A.Compare(B) < 0
```

<a id="sym-595395"></a>

## AudioWidgets::FAudioAnalyzerRack::~FAudioAnalyzerRack

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 49 · function

```
AudioWidgets::FAudioAnalyzerRack::~FAudioAnalyzerRack()
```

AST · строки 49–57

```
51 Если (TabManager.IsValid())
53   Вызывает TabManager->UnregisterAllTabSpawners()
54   Вызывает TabManager->SetOnPersistLayout(nullptr)
55   Вызывает TabManager->CloseAllAreas()
```

<a id="sym-595396"></a>

## AudioWidgets::FAudioAnalyzerRack::Init

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 59 · function

```
void AudioWidgets::FAudioAnalyzerRack::Init(int32 InNumChannels,Audio::FDeviceId InAudioDeviceId)
```

AST · строки 59–77

```
61 Объявляет — const EAudioBusChannels AudioBusChannels = AudioBusUtils::ConvertIntToEAudioBusChannels(InNumChannels);
62 Если (RackUnitConstructParams.AudioBusInfo.AudioDeviceId != InAudioDeviceId || !AudioBus.IsValid() || AudioBus->AudioBusChannels != AudioBusChannels)
65   Записывает в AudioBus значение TStrongObjectPtr(NewObject<UAudioBus>())
66   Записывает в AudioBus->AudioBusChannels значение AudioBusChannels
69   Записывает в RackUnitConstructParams.AudioBusInfo значение { .AudioDeviceId = InAudioDeviceId, .AudioBus = AudioBus.Get() }
72   Перебор — for (auto&& KVPair : RackUnits)
74     Вызывает KVPair.Value->SetAudioBusInfo(RackUnitConstructParams.AudioBusInfo)
```

<a id="sym-595397"></a>

## AudioWidgets::FAudioAnalyzerRack::DestroyAnalyzers

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 79 · function

```
void AudioWidgets::FAudioAnalyzerRack::DestroyAnalyzers()
```

Передаёт управление RackUnits.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает RackUnits.Reset()
```

<a id="sym-595398"></a>

## AudioWidgets::FAudioAnalyzerRack::CreateWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 84 · function

```
TSharedRef<SWidget> AudioWidgets::FAudioAnalyzerRack::CreateWidget(TSharedRef<SDockTab> DockTab,const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 84–188

```
86 Если (TabManager.IsValid())
88   Вызывает TabManager->UnregisterAllTabSpawners()
89   Вызывает TabManager->SetOnPersistLayout(nullptr)
90   Вызывает TabManager->CloseAllAreas()
94 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(DockTab)
95 Вызывает TabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateStatic(&FAudioAnalyzerRack::SaveTabLayout))
98 Объявляет — const TSharedRef<FWorkspaceItem> AppMenuGroup = TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("AnalyzerRackGroupName", "Analyzers"));
100 Объявляет — TArray<const FAudioAnalyzerRackUnitTypeInfo*> RackUnitTypes;
101 Вызывает FAudioAnalyzerRackUnitRegistry::Get().GetRegisteredRackUnitTypes(RackUnitTypes)
103 Если (!ExcludedRackUnitTypes.IsEmpty())
105   Вызывает RackUnitTypes.RemoveAll([this](const FAudioAnalyzerRackUnitTypeInfo* Type) { return ExcludedRackUnitTypes.Contains(Type->TypeName); })
108 Перебор — for (const FAudioAnalyzerRackUnitTypeInfo* RackUnitType : RackUnitTypes)
110   Вызывает TabManager->RegisterTabSpawner(RackUnitType->TypeName, FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs& Args) { const FName RackUnitTypeName = Args.GetTabId().TabType; if (TSharedRef<IAudioAnalyzerRackUnit>* ExistingRackUnit = RackUnits.Find(RackUnitTypeName)) { return (*ExistingRackUnit)->SpawnTab(Args); } else { const TSharedRef<IAudioAnalyzerRackUnit> RackUnit = RackUnits.Add(RackUnitTypeName, MakeRackUnit(RackUnitTypeName)); return RackUnit->SpawnTab(Args); } })) .SetGroup(AppMenuGroup) .SetDisplayName(RackUnitType->DisplayName) .SetIcon(RackUnitType->Icon) .SetCanSidebarTab(false)
130 Объявляет — const TSharedRef<FUICommandList> CommandList = MakeShared<FUICommandList>();
131 Объявляет — constexpr bool bForceSmallIcons = true;
132 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(CommandList, FMultiBoxCustomization::None, nullptr, bForceSmallIcons);
134 Объявляет — const TSharedRef<FWorkspaceItem> LocalWorkspaceMenuRoot = TabManager->GetLocalWorkspaceMenuRoot();
135 Перебор — for (const TSharedRef<FWorkspaceItem>& WorkspaceGroup : LocalWorkspaceMenuRoot->GetChildItems())
137   Вызывает ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateStatic(&FAudioAnalyzerRack::MakeVisibleAnalyzersMenu, CommandList, WorkspaceGroup.ToWeakPtr(), TabManager.ToWeakPtr()), WorkspaceGroup->GetDisplayName(), WorkspaceGroup->GetTooltipText(), WorkspaceGroup->GetIcon(), bForceSmallIcons)
147 Объявляет — const TSharedRef<FTabManager::FLayout> TabLayout = LoadTabLayout();
150 Объявляет — const FLinearColor BackgroundColor = RackUnitConstructParams.StyleSet->GetColor("AudioAnalyzerRack.BackgroundColor");
151 Объявляет — const TSharedRef<SWidget> Widget = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Right) [ ToolBarBuilder.MakeWidget() ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SColorBlock) .Color(BackgroundColor) ] + SOverlay::Slot() [ TabManager->RestoreFrom(TabLayout, SpawnTabArgs.GetOwnerWindow()).ToSharedRef() ] ];
178 Вызывает DockTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateLambda([AnalyzerRackTabManager = TabManager.ToWeakPtr()](TSharedRef<SDockTab> AnalyzerRackDockTab) { if (TSharedPtr<FTabManager> PinnedTabManager = AnalyzerRackTabManager.Pin()) { PinnedTabManager->SetOnPersistLayout(nullptr); PinnedTabManager->CloseAllAreas(); } }))
187 Возвращает Widget
```

<a id="sym-595399"></a>

## AudioWidgets::FAudioAnalyzerRack::CreateWidget::__anon3c763acd0202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 105 · function

```
AudioWidgets::FAudioAnalyzerRack::CreateWidget::__anon3c763acd0202(const FAudioAnalyzerRackUnitTypeInfo* Type)
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [this]
105 Возвращает ExcludedRackUnitTypes.Contains(Type->TypeName)
```

<a id="sym-595400"></a>

## AudioWidgets::FAudioAnalyzerRack::CreateWidget::__anon3c763acd0302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 111 · function

```
AudioWidgets::FAudioAnalyzerRack::CreateWidget::__anon3c763acd0302(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 111–122

```
110 Захват лямбды — [this]
112 Объявляет — const FName RackUnitTypeName = Args.GetTabId().TabType;
113 Если (TSharedRef<IAudioAnalyzerRackUnit>* ExistingRackUnit = RackUnits.Find(RackUnitTypeName))
115   Возвращает (*ExistingRackUnit)->SpawnTab(Args)
117 Иначе
119   Объявляет — const TSharedRef<IAudioAnalyzerRackUnit> RackUnit = RackUnits.Add(RackUnitTypeName, MakeRackUnit(RackUnitTypeName));
120   Возвращает RackUnit->SpawnTab(Args)
```

<a id="sym-595401"></a>

## AudioWidgets::FAudioAnalyzerRack::CreateWidget::__anon3c763acd0402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 179 · function

```
AudioWidgets::FAudioAnalyzerRack::CreateWidget::__anon3c763acd0402(TSharedRef<SDockTab> AnalyzerRackDockTab)
```

Лямбда AST · строки 179–185

```
178 Захват лямбды — [AnalyzerRackTabManager = TabManager.ToWeakPtr()]
180 Если (TSharedPtr<FTabManager> PinnedTabManager = AnalyzerRackTabManager.Pin())
182   Вызывает PinnedTabManager->SetOnPersistLayout(nullptr)
183   Вызывает PinnedTabManager->CloseAllAreas()
```

<a id="sym-595402"></a>

## AudioWidgets::FAudioAnalyzerRack::GetAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 190 · function

```
UAudioBus * AudioWidgets::FAudioAnalyzerRack::GetAudioBus() const
```

Возвращает результат AudioBus.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает AudioBus.Get()
```

<a id="sym-595403"></a>

## AudioWidgets::FAudioAnalyzerRack::StartProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 195 · function

```
void AudioWidgets::FAudioAnalyzerRack::StartProcessing()
```

AST · строки 195–203

```
197 Перебор — for (auto&& KVPair : RackUnits)
199   Вызывает KVPair.Value->StartProcessing()
202 Записывает в bIsProcessingStarted значение true
```

<a id="sym-595404"></a>

## AudioWidgets::FAudioAnalyzerRack::StopProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 205 · function

```
void AudioWidgets::FAudioAnalyzerRack::StopProcessing()
```

AST · строки 205–213

```
207 Перебор — for (auto&& KVPair : RackUnits)
209   Вызывает KVPair.Value->StopProcessing()
212 Записывает в bIsProcessingStarted значение false
```

<a id="sym-595405"></a>

## AudioWidgets::FAudioAnalyzerRack::MakeVisibleAnalyzersMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 215 · function

```
TSharedRef<SWidget> AudioWidgets::FAudioAnalyzerRack::MakeVisibleAnalyzersMenu(TSharedRef<FUICommandList> InCommandList,TWeakPtr<FWorkspaceItem> InWorkspaceGroup,TWeakPtr<FTabManager> InTabManager)
```

AST · строки 215–270

```
218 Объявляет — FMenuBuilder MenuBuilder(true, InCommandList);
220 Если (TSharedPtr<FWorkspaceItem> WorkspaceGroup = InWorkspaceGroup.Pin())
223   Перебор — for (const TSharedRef<FWorkspaceItem>& ChildItem : WorkspaceGroup->GetChildItems())
225     Если (TSharedPtr<FTabSpawnerEntry> TabSpawnerEntry = ChildItem->AsSpawnerEntry())
227       Если (TabSpawnerEntry->IsHidden())
229         Переходит к следующей итерации — continue;
232       Объявляет — const FName TabId = TabSpawnerEntry->GetFName();
234       Вызывает MenuBuilder.AddMenuEntry( TabSpawnerEntry->GetDisplayName(), TabSpawnerEntry->GetTooltipText(), TabSpawnerEntry->GetIcon(), FUIAction( FExecuteAction::CreateLambda([InTabManager, TabId]() { if (TSharedPtr<FTabManager> PinnedTabManager = InTabManager.Pin()) { TSharedPtr<SDockTab> LiveTab = PinnedTabManager->FindExistingLiveTab(TabId); if (!LiveTab.IsValid()) { PinnedTabManager->TryInvokeTab(TabId); } else { LiveTab->RequestCloseTab(); } PinnedTabManager->SavePersistentLayout(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([InTabManager, TabId]() { TSharedPtr<FTabManager> PinnedTabManager = InTabManager.Pin(); return PinnedTabManager.IsValid() && PinnedTabManager->FindExistingLiveTab(TabId).IsValid(); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
269 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-595406"></a>

## AudioWidgets::FAudioAnalyzerRack::MakeVisibleAnalyzersMenu::__anon3c763acd0502

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 240 · function

```
AudioWidgets::FAudioAnalyzerRack::MakeVisibleAnalyzersMenu::__anon3c763acd0502()
```

Лямбда AST · строки 240–254

```
239 Захват лямбды — [InTabManager, TabId]
241 Если (TSharedPtr<FTabManager> PinnedTabManager = InTabManager.Pin())
243   Объявляет — TSharedPtr<SDockTab> LiveTab = PinnedTabManager->FindExistingLiveTab(TabId);
244   Если (!LiveTab.IsValid())
246     Вызывает PinnedTabManager->TryInvokeTab(TabId)
248   Иначе
250     Вызывает LiveTab->RequestCloseTab()
252   Вызывает PinnedTabManager->SavePersistentLayout()
```

<a id="sym-595407"></a>

## AudioWidgets::FAudioAnalyzerRack::MakeVisibleAnalyzersMenu::__anon3c763acd0602

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 257 · function

```
AudioWidgets::FAudioAnalyzerRack::MakeVisibleAnalyzersMenu::__anon3c763acd0602()
```

Лямбда AST · строки 257–260

```
256 Захват лямбды — [InTabManager, TabId]
258 Объявляет — TSharedPtr<FTabManager> PinnedTabManager = InTabManager.Pin();
259 Возвращает PinnedTabManager.IsValid() && PinnedTabManager->FindExistingLiveTab(TabId).IsValid()
```

<a id="sym-595408"></a>

## AudioWidgets::FAudioAnalyzerRack::SaveTabLayout

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 272 · function

```
void AudioWidgets::FAudioAnalyzerRack::SaveTabLayout(const TSharedRef<FTabManager::FLayout> & InLayout)
```

Передаёт управление FLayoutSaveRestore::SaveToConfig с аргументами GEditorLayoutIni, InLayout. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, InLayout)
```

<a id="sym-595409"></a>

## AudioWidgets::FAudioAnalyzerRack::LoadTabLayout

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 277 · function

```
TSharedRef<FTabManager::FLayout> AudioWidgets::FAudioAnalyzerRack::LoadTabLayout()
```

AST · строки 277–280

```
279 Возвращает FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, GetDefaultTabLayout())
```

<a id="sym-595410"></a>

## AudioWidgets::FAudioAnalyzerRack::GetDefaultTabLayout

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 282 · function

```
TSharedRef<FTabManager::FLayout> AudioWidgets::FAudioAnalyzerRack::GetDefaultTabLayout()
```

AST · строки 282–290

```
284 Объявляет — TArray<const FAudioAnalyzerRackUnitTypeInfo*> RackUnitTypes;
285 Вызывает FAudioAnalyzerRackUnitRegistry::Get().GetRegisteredRackUnitTypes(RackUnitTypes)
288 Объявляет — TSharedRef<FTabManager::FArea> PrimaryArea = CreatePrimaryArea(RackUnitTypes);
289 Возвращает FTabManager::NewLayout(TabManagerLayoutName)->AddArea(PrimaryArea)
```

<a id="sym-595411"></a>

## AudioWidgets::FAudioAnalyzerRack::CreatePrimaryArea

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 292 · function

```
TSharedRef<FTabManager::FArea> AudioWidgets::FAudioAnalyzerRack::CreatePrimaryArea(const TArray<const FAudioAnalyzerRackUnitTypeInfo * > & RackUnitTypes)
```

AST · строки 292–318

```
294 Объявляет — TSharedRef<FTabManager::FArea> PrimaryArea = FTabManager::NewPrimaryArea() ->SetOrientation(EOrientation::Orient_Vertical);
298 Перебор — for (const FAudioAnalyzerRackUnitTypeInfo* RackUnitType : RackUnitTypes)
301   Объявляет — const bool bOpenTab = RackUnitType->TypeName == FAudioMeter::RackUnitTypeInfo.TypeName || RackUnitType->TypeName == FAudioOscilloscope::RackUnitTypeInfo.TypeName || RackUnitType->TypeName == FAudioSpectrumAnalyzer::RackUnitTypeInfo.TypeName;
306   Объявляет — const ETabState::Type TabState = (bOpenTab) ? ETabState::OpenedTab : ETabState::ClosedTab;
308   Вызывает PrimaryArea->Split ( FTabManager::NewStack() ->SetSizeCoefficient(RackUnitType->VerticalSizeCoefficient) ->SetHideTabWell(true) ->AddTab(RackUnitType->TypeName, TabState) )
317 Возвращает PrimaryArea
```

<a id="sym-595412"></a>

## AudioWidgets::FAudioAnalyzerRack::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRack.cpp, строка 320 · function

```
TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioAnalyzerRack::MakeRackUnit(FName RackUnitTypeName)
```

AST · строки 320–330

```
322 Объявляет — TSharedRef<IAudioAnalyzerRackUnit> RackUnit = FAudioAnalyzerRackUnitRegistry::Get().MakeRackUnit(RackUnitTypeName, RackUnitConstructParams);
324 Если (bIsProcessingStarted)
326   Вызывает RackUnit->StartProcessing()
329 Возвращает RackUnit
```

<a id="sym-595413"></a>

## AudioWidgets::FAudioAnalyzerRackUnitRegistry::Get

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRackUnitRegistry.cpp, строка 9 · function

```
FAudioAnalyzerRackUnitRegistry & AudioWidgets::FAudioAnalyzerRackUnitRegistry::Get()
```

Границы Ctags · строки 9–12

```
11 Возвращает TLazySingleton<FAudioAnalyzerRackUnitRegistry>::Get()
```

<a id="sym-595414"></a>

## AudioWidgets::FAudioAnalyzerRackUnitRegistry::TearDown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRackUnitRegistry.cpp, строка 14 · function

```
void AudioWidgets::FAudioAnalyzerRackUnitRegistry::TearDown()
```

AST · строки 14–17

```
16 Вызывает TLazySingleton<FAudioAnalyzerRackUnitRegistry>::TearDown()
```

<a id="sym-595415"></a>

## AudioWidgets::FAudioAnalyzerRackUnitRegistry::RegisterRackUnitType

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRackUnitRegistry.cpp, строка 19 · function

```
void AudioWidgets::FAudioAnalyzerRackUnitRegistry::RegisterRackUnitType(const FAudioAnalyzerRackUnitTypeInfo * RackUnitTypeInfo)
```

Передаёт управление RegisteredRackUnitTypes.Add с аргументами RackUnitTypeInfo->TypeName, RackUnitTypeInfo. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает RegisteredRackUnitTypes.Add(RackUnitTypeInfo->TypeName, RackUnitTypeInfo)
```

<a id="sym-595416"></a>

## AudioWidgets::FAudioAnalyzerRackUnitRegistry::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRackUnitRegistry.cpp, строка 24 · function

```
TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioAnalyzerRackUnitRegistry::MakeRackUnit(FName RackUnitTypeName,const FAudioAnalyzerRackUnitConstructParams & Params)
```

AST · строки 24–28

```
26 Объявляет — const FAudioAnalyzerRackUnitTypeInfo* RegisteredRackUnitTypeInfo = RegisteredRackUnitTypes.FindChecked(RackUnitTypeName);
27 Возвращает RegisteredRackUnitTypeInfo->OnMakeAudioAnalyzerRackUnit.Execute(Params)
```

<a id="sym-595417"></a>

## AudioWidgets::FAudioAnalyzerRackUnitRegistry::GetRegisteredRackUnitTypes

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRackUnitRegistry.cpp, строка 30 · function

```
void AudioWidgets::FAudioAnalyzerRackUnitRegistry::GetRegisteredRackUnitTypes(TArray<const FAudioAnalyzerRackUnitTypeInfo * > & OutArray) const
```

Передаёт управление RegisteredRackUnitTypes.GenerateValueArray с аргументами OutArray. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает RegisteredRackUnitTypes.GenerateValueArray(OutArray)
```

<a id="sym-595418"></a>

## AudioWidgets::FAudioAnalyzerRackUnitRegistry::GetRegisteredRackUnitTypeNames

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRackUnitRegistry.cpp, строка 35 · function

```
void AudioWidgets::FAudioAnalyzerRackUnitRegistry::GetRegisteredRackUnitTypeNames(TArray<FName> & OutArray) const
```

Передаёт управление RegisteredRackUnitTypes.GenerateKeyArray с аргументами OutArray. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает RegisteredRackUnitTypes.GenerateKeyArray(OutArray)
```

<a id="sym-595419"></a>

## AudioWidgets::FAudioAnalyzerRackUnitRegistry::Get

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRackUnitRegistry.h, строка 11 · prototype

```
FAudioAnalyzerRackUnitRegistry & AudioWidgets::FAudioAnalyzerRackUnitRegistry::Get()
```

[Разбор связанной реализации](symbols-0596.md#sym-595413)

<a id="sym-595420"></a>

## AudioWidgets::FAudioAnalyzerRackUnitRegistry::TearDown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRackUnitRegistry.h, строка 12 · prototype

```
void AudioWidgets::FAudioAnalyzerRackUnitRegistry::TearDown()
```

[Разбор связанной реализации](symbols-0596.md#sym-595414)

<a id="sym-595421"></a>

## AudioWidgets::FAudioAnalyzerRackUnitRegistry::RegisterRackUnitType

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRackUnitRegistry.h, строка 14 · prototype

```
void AudioWidgets::FAudioAnalyzerRackUnitRegistry::RegisterRackUnitType(const FAudioAnalyzerRackUnitTypeInfo * RackUnitTypeInfo)
```

[Разбор связанной реализации](symbols-0596.md#sym-595415)

<a id="sym-595422"></a>

## AudioWidgets::FAudioAnalyzerRackUnitRegistry::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRackUnitRegistry.h, строка 16 · prototype

```
TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioAnalyzerRackUnitRegistry::MakeRackUnit(FName RackUnitTypeName,const FAudioAnalyzerRackUnitConstructParams & Params)
```

[Разбор связанной реализации](symbols-0596.md#sym-595416)

<a id="sym-595423"></a>

## AudioWidgets::FAudioAnalyzerRackUnitRegistry::GetRegisteredRackUnitTypes

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRackUnitRegistry.h, строка 18 · prototype

```
void AudioWidgets::FAudioAnalyzerRackUnitRegistry::GetRegisteredRackUnitTypes(TArray<const FAudioAnalyzerRackUnitTypeInfo * > & OutArray) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595417)

<a id="sym-595424"></a>

## AudioWidgets::FAudioAnalyzerRackUnitRegistry::GetRegisteredRackUnitTypeNames

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioAnalyzerRackUnitRegistry.h, строка 19 · prototype

```
void AudioWidgets::FAudioAnalyzerRackUnitRegistry::GetRegisteredRackUnitTypeNames(TArray<FName> & OutArray) const
```

[Разбор связанной реализации](symbols-0596.md#sym-595418)

<a id="sym-595425"></a>

## FAudioColorMapper::GetColorFromValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioColorMapper.cpp, строка 7 · function

```
FColor FAudioColorMapper::GetColorFromValue(const float Value) const
```

AST · строки 7–19

```
9 Объявляет — const float ScaledValue = ValueScaling * (Value - MinValue);
10 Объявляет — const float ScaledClampedValue = FMath::Clamp(ScaledValue, 0.0f, 1.0f);
11 Выбор ветви — switch (ColorMap)
13   Ветка default
14   Ветка EAudioColorGradient::BlackToWhite
15     Возвращает ColorMapBlackToWhite(ScaledClampedValue)
16   Ветка EAudioColorGradient::WhiteToBlack
17     Возвращает ColorMapWhiteToBlack(ScaledClampedValue)
```

<a id="sym-595426"></a>

## FAudioColorMapper::ColorMapBlackToWhite

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioColorMapper.cpp, строка 21 · function

```
FColor FAudioColorMapper::ColorMapBlackToWhite(const float T)
```

AST · строки 21–25

```
23 Объявляет — const uint8 Quantized = FColor::QuantizeUNormFloatTo8(T);
24 Возвращает FColor(Quantized, Quantized, Quantized)
```

<a id="sym-595427"></a>

## FAudioColorMapper::ColorMapWhiteToBlack

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioColorMapper.cpp, строка 27 · function

```
FColor FAudioColorMapper::ColorMapWhiteToBlack(const float T)
```

AST · строки 27–31

```
29 Объявляет — const uint8 Quantized = FColor::QuantizeUNormFloatTo8(1.0f - T);
30 Возвращает FColor(Quantized, Quantized, Quantized)
```

<a id="sym-595428"></a>

## AudioWidgets::TRackUnitSettingsHelper::TRackUnitSettingsHelper

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 20 · function

```
AudioWidgets::TRackUnitSettingsHelper::TRackUnitSettingsHelper(const FProperty & InSettingsProperty)
```

AST · строки 20–23

```
21 Инициализирует — : SettingsProperty(InSettingsProperty)
22 Пустое тело функции.
```

<a id="sym-595429"></a>

## AudioWidgets::TRackUnitSettingsHelper::GetRackUnitSettings

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 25 · function

```
SettingsT & AudioWidgets::TRackUnitSettingsHelper::GetRackUnitSettings() const
```

Границы Ctags · строки 25–29

```
27 Объявляет — UObject* EditorSettingsObject = GetEditorSettingsObject();
28 Возвращает *(SettingsProperty.ContainerPtrToValuePtr<SettingsT>(EditorSettingsObject))
```

<a id="sym-595430"></a>

## AudioWidgets::TRackUnitSettingsHelper::SaveConfig

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 31 · function

```
void AudioWidgets::TRackUnitSettingsHelper::SaveConfig() const
```

AST · строки 31–34

```
33 Вызывает GetEditorSettingsObject()->SaveConfig()
```

<a id="sym-595431"></a>

## AudioWidgets::TRackUnitSettingsHelper::GetEditorSettingsObject

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 37 · function

```
UObject * AudioWidgets::TRackUnitSettingsHelper::GetEditorSettingsObject() const
```

AST · строки 37–40

```
39 Возвращает SettingsProperty.GetOwnerClass()->GetDefaultObject()
```

<a id="sym-595432"></a>

## AudioWidgets::FAudioLoudnessMeter::FAudioLoudnessMeter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 53 · function

```
AudioWidgets::FAudioLoudnessMeter::FAudioLoudnessMeter(const FAudioLoudnessMeterParams & Params)
```

Передаёт управление Init с аргументами Params.NumChannels, Params.AudioDeviceId, Params.ExternalAudioBus. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает Init(Params.NumChannels, Params.AudioDeviceId, Params.ExternalAudioBus)
```

<a id="sym-595433"></a>

## AudioWidgets::FAudioLoudnessMeter::~FAudioLoudnessMeter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 58 · function

```
AudioWidgets::FAudioLoudnessMeter::~FAudioLoudnessMeter()
```

AST · строки 58–67

```
60 Если (WidgetRefreshTicker.IsValid())
62   Вызывает FTSTicker::RemoveTicker(WidgetRefreshTicker)
63   Вызывает WidgetRefreshTicker.Reset()
66 Вызывает Teardown()
```

<a id="sym-595434"></a>

## AudioWidgets::FAudioLoudnessMeter::SetAudioBusInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 69 · function

```
void AudioWidgets::FAudioLoudnessMeter::SetAudioBusInfo(const FAudioBusInfo & AudioBusInfo)
```

AST · строки 69–72

```
71 Вызывает Init(AudioBusInfo.AudioBus->GetNumChannels(), AudioBusInfo.AudioDeviceId, AudioBusInfo.AudioBus)
```

<a id="sym-595435"></a>

## AudioWidgets::FAudioLoudnessMeter::SpawnTab

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 74 · function

```
TSharedRef<SDockTab> AudioWidgets::FAudioLoudnessMeter::SpawnTab(const FSpawnTabArgs & Args) const
```

AST · строки 74–82

```
76 Возвращает SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) .Label(RackUnitTypeInfo.DisplayName) [ LoudnessMeterWidgetView.MakeWidget() ]
```

<a id="sym-595436"></a>

## AudioWidgets::FAudioLoudnessMeter::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 84 · function

```
TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioLoudnessMeter::MakeRackUnit(const FAudioAnalyzerRackUnitConstructParams & Params)
```

AST · строки 84–97

```
86 Объявляет — const FAudioLoudnessMeterParams AnalyzerParams { .NumChannels = Params.AudioBusInfo.GetNumChannels(), .AudioDeviceId = Params.AudioBusInfo.AudioDeviceId, .ExternalAudioBus = Params.AudioBusInfo.AudioBus, };
93 Объявляет — TSharedRef<FAudioLoudnessMeter> AudioLoudnessMeter = MakeShared<FAudioLoudnessMeter>(AnalyzerParams);
94 Вызывает AudioLoudnessMeter->InitLoudnessMeterWidgetView(Params)
96 Возвращает AudioLoudnessMeter
```

<a id="sym-595437"></a>

## AudioWidgets::FAudioLoudnessMeter::Init

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 99 · function

```
void AudioWidgets::FAudioLoudnessMeter::Init(const int32 InNumChannels,const Audio::FDeviceId InAudioDeviceId,const TObjectPtr<UAudioBus> InExternalAudioBus)
```

AST · строки 99–130

```
101 Вызывает Teardown()
103 Записывает в LKFSSettings значение TStrongObjectPtr(NewObject<ULKFSSettings>())
104 Записывает в LKFSSettings->IntegratedLoudnessDuration значение 1800.0f
105 Записывает в LKFSSettings->bCalculateOverallLoudnessRange значение true
107 Записывает в TruePeakSettings значение TStrongObjectPtr(NewObject<UMeterSettings>())
108 Записывает в TruePeakSettings->PeakMode значение EMeterPeakType::TruePeak
109 Записывает в TruePeakSettings->bIsAnalog значение false
110 Записывает в TruePeakSettings->MeterAttackTime значение 0
111 Записывает в TruePeakSettings->MeterReleaseTime значение 0
113 Записывает в AudioDeviceId значение InAudioDeviceId
116 Если (InAudioDeviceId != FAudioBusInfo::InvalidAudioDeviceId)
118   Вызывает check(InNumChannels > 0)
120   Записывает в bUseExternalAudioBus значение (InExternalAudioBus != nullptr)
121   Записывает в AudioBus значение (bUseExternalAudioBus) ? TStrongObjectPtr(InExternalAudioBus.Get()) : TStrongObjectPtr(NewObject<UAudioBus>())
122   Записывает в AudioBus->AudioBusChannels значение EAudioBusChannels(InNumChannels - 1)
124   Вызывает CreateLKFSAnalyzer()
125   Вызывает CreateTruePeakAnalyzer()
127   Вызывает LKFSAnalyzer->StartAnalyzing(InAudioDeviceId, AudioBus.Get())
128   Вызывает TruePeakAnalyzer->StartAnalyzing(InAudioDeviceId, AudioBus.Get())
```

<a id="sym-595438"></a>

## AudioWidgets::FAudioLoudnessMeter::Teardown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 132 · function

```
void AudioWidgets::FAudioLoudnessMeter::Teardown()
```

AST · строки 132–159

```
134 Если (UObjectInitialized())
136   Если (TruePeakAnalyzer.IsValid() && TruePeakAnalyzer->IsValidLowLevel())
138     Вызывает TruePeakAnalyzer->StopAnalyzing()
139     Вызывает ReleaseTruePeakAnalyzer()
142   Если (LKFSAnalyzer.IsValid() && LKFSAnalyzer->IsValidLowLevel())
144     Вызывает LKFSAnalyzer->StopAnalyzing()
145     Вызывает ReleaseLKFSAnalyzer()
149 Вызывает PerChannelMeterResultsNativeDelegateHandle.Reset()
150 Вызывает TruePeakAnalyzer.Reset()
152 Вызывает LatestOverallLKFSResultsDelegateHandle.Reset()
153 Вызывает LKFSAnalyzer.Reset()
155 Вызывает AudioBus.Reset()
156 Вызывает TruePeakSettings.Reset()
157 Вызывает LKFSSettings.Reset()
158 Записывает в bUseExternalAudioBus значение false
```

<a id="sym-595439"></a>

## AudioWidgets::FAudioLoudnessMeter::CreateLKFSAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 161 · function

```
void AudioWidgets::FAudioLoudnessMeter::CreateLKFSAnalyzer()
```

AST · строки 161–169

```
163 Вызывает ensure(!LKFSAnalyzer.IsValid())
164 Вызывает ensure(!LatestOverallLKFSResultsDelegateHandle.IsValid())
166 Записывает в LKFSAnalyzer значение TStrongObjectPtr(NewObject<ULKFSAnalyzer>())
167 Записывает в LKFSAnalyzer->Settings значение LKFSSettings.Get()
168 Записывает в LatestOverallLKFSResultsDelegateHandle значение LKFSAnalyzer->OnLatestOverallLKFSResultsNative.AddRaw(this, &FAudioLoudnessMeter::OnLoudnessOutput)
```

<a id="sym-595440"></a>

## AudioWidgets::FAudioLoudnessMeter::ReleaseLKFSAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 171 · function

```
void AudioWidgets::FAudioLoudnessMeter::ReleaseLKFSAnalyzer()
```

AST · строки 171–180

```
173 Если (ensure(LKFSAnalyzer.IsValid() && LatestOverallLKFSResultsDelegateHandle.IsValid()))
175   Вызывает LKFSAnalyzer->OnLatestOverallLKFSResultsNative.Remove(LatestOverallLKFSResultsDelegateHandle)
178 Вызывает LatestOverallLKFSResultsDelegateHandle.Reset()
179 Вызывает LKFSAnalyzer.Reset()
```

<a id="sym-595441"></a>

## AudioWidgets::FAudioLoudnessMeter::ResetLKFSAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 182 · function

```
void AudioWidgets::FAudioLoudnessMeter::ResetLKFSAnalyzer()
```

AST · строки 182–202

```
185 Если (LKFSAnalyzer.IsValid())
187   Вызывает LKFSAnalyzer->StopAnalyzing()
188   Вызывает ReleaseLKFSAnalyzer()
191 Вызывает LatestLoudnessResults.Reset()
193 Записывает в LoudnessMeterMaxResults.ShortTermLoudness значение MIN_VOLUME_DECIBELS
194 Записывает в LoudnessMeterMaxResults.MomentaryLoudness значение MIN_VOLUME_DECIBELS
197 Если (AudioDeviceId != FAudioBusInfo::InvalidAudioDeviceId)
199   Вызывает CreateLKFSAnalyzer()
200   Вызывает LKFSAnalyzer->StartAnalyzing(AudioDeviceId, AudioBus.Get())
```

<a id="sym-595442"></a>

## AudioWidgets::FAudioLoudnessMeter::CreateTruePeakAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 204 · function

```
void AudioWidgets::FAudioLoudnessMeter::CreateTruePeakAnalyzer()
```

AST · строки 204–212

```
206 Вызывает ensure(!TruePeakAnalyzer.IsValid())
207 Вызывает ensure(!PerChannelMeterResultsNativeDelegateHandle.IsValid())
209 Записывает в TruePeakAnalyzer значение TStrongObjectPtr(NewObject<UMeterAnalyzer>())
210 Записывает в TruePeakAnalyzer->Settings значение TruePeakSettings.Get()
211 Записывает в PerChannelMeterResultsNativeDelegateHandle значение TruePeakAnalyzer->OnPerChannelMeterResultsNative.AddRaw(this, &FAudioLoudnessMeter::OnTruePeakOutput)
```

<a id="sym-595443"></a>

## AudioWidgets::FAudioLoudnessMeter::ReleaseTruePeakAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 214 · function

```
void AudioWidgets::FAudioLoudnessMeter::ReleaseTruePeakAnalyzer()
```

AST · строки 214–223

```
216 Если (ensure(TruePeakAnalyzer.IsValid() && PerChannelMeterResultsNativeDelegateHandle.IsValid()))
218   Вызывает TruePeakAnalyzer->OnPerChannelMeterResultsNative.Remove(PerChannelMeterResultsNativeDelegateHandle)
221 Вызывает PerChannelMeterResultsNativeDelegateHandle.Reset()
222 Вызывает TruePeakAnalyzer.Reset()
```

<a id="sym-595444"></a>

## AudioWidgets::FAudioLoudnessMeter::ResetTruePeakAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 225 · function

```
void AudioWidgets::FAudioLoudnessMeter::ResetTruePeakAnalyzer()
```

AST · строки 225–244

```
228 Если (TruePeakAnalyzer.IsValid())
230   Вызывает TruePeakAnalyzer->StopAnalyzing()
231   Вызывает ReleaseTruePeakAnalyzer()
234 Вызывает LatestTruePeakResults.Reset()
236 Записывает в LoudnessMeterMaxResults.TruePeakDb значение MIN_VOLUME_DECIBELS
239 Если (AudioDeviceId != FAudioBusInfo::InvalidAudioDeviceId)
241   Вызывает CreateTruePeakAnalyzer()
242   Вызывает TruePeakAnalyzer->StartAnalyzing(AudioDeviceId, AudioBus.Get())
```

<a id="sym-595445"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 246 · function

```
void AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView(const FAudioAnalyzerRackUnitConstructParams & Params)
```

AST · строки 246–541

```
248 Объявляет — using namespace AudioWidgetsCore;
252 Объявляет — FLoudnessMeterWidgetView::FTimerPanelParams TimerPanelParams { .AnalysisTime = TAttribute<FTimespan>::CreateSP(this, &FAudioLoudnessMeter::GetAnalysisTime), .OnResetButtonClicked = FOnClicked::CreateSP(this, &FAudioLoudnessMeter::HandleResetButtonClicked), .bIsVisible = true };
259 Объявляет — FLoudnessMeterWidgetView::FLoudnessScaleParams LoudnessScaleParams;
260 Объявляет — FLoudnessMeterWidgetView::FDisplayOrderParams ValuesDisplayOrderParams;
261 Объявляет — FLoudnessMeterWidgetView::FDisplayOrderParams MetersDisplayOrderParams;
263 Объявляет — FLoudnessMeterWidgetView::FLoudnessMetric LoudnessMetrics[] = { { .Name = GET_MEMBER_NAME_CHECKED(FLoudnessMeterRackUnitSettings, LongTermLoudness), .DisplayName = LOCTEXT("IntegratedLoudnessDisplayName", "Integrated"), .MeterMetric = EAudioMeterMetric::Loudness, .Value = TAttribute<TOptional<float>>::CreateSPLambda(this, [this]() { return (LatestLoudnessResults.IsSet()) ? TOptional<float>(LatestLoudnessResults->GatedLoudness) : NullOpt; }), .bShowValue = true, .bShowMeter = false, }, { .Name = GET_MEMBER_NAME_CHECKED(FLoudnessMeterRackUnitSettings, ShortTermLoudness), .DisplayName = LOCTEXT("ShortTermLoudnessDisplayName", "Short Term"), .MeterMetric = EAudioMeterMetric::Loudness, .Value = TAttribute<TOptional<float>>::CreateSPLambda(this, [this]() { return (LatestLoudnessResults.IsSet()) ? TOptional<float>(LatestLoudnessResults->ShortTermLoudness) : NullOpt; }), .MaxValue = TAttribute<TOptional<float>>::CreateSPLambda(this, [this]() { return LoudnessMeterMaxResults.ShortTermLoudness; }), .bShowValue = false, .bShowMeter = true, .bHoldMaxForValue = false, .bHoldMaxForMeter = false, .OnClicked = FSimpleDelegate::CreateSPLambda(this, [this]() { LoudnessMeterMaxResults.ShortTermLoudness = MIN_VOLUME_DECIBELS; }), }, { .Name = GET_MEMBER_NAME_CHECKED(FLoudnessMeterRackUnitSettings, MomentaryLoudness), .DisplayName = LOCTEXT("MomentaryLoudnessDisplayName", "Momentary"), .MeterMetric = EAudioMeterMetric::Loudness, .Value = TAttribute<TOptional<float>>::CreateSPLambda(this, [this]() { return (LatestLoudnessResults.IsSet()) ? TOptional<float>(LatestLoudnessResults->Loudness) : NullOpt; }), .MaxValue = TAttribute<TOptional<float>>::CreateSPLambda(this, [this]() { return LoudnessMeterMaxResults.MomentaryLoudness; }), .bShowValue = false, .bShowMeter = true, .bHoldMaxForValue = false, .bHoldMaxForMeter = false, .OnClicked = FSimpleDelegate::CreateSPLambda(this, [this]() { LoudnessMeterMaxResults.MomentaryLoudness = MIN_VOLUME_DECIBELS; }), }, { .Name = GET_MEMBER_NAME_CHECKED(FLoudnessMeterRackUnitSettings, LoudnessRange), .DisplayName = LOCTEXT("LoudnessRangeDisplayName", "Range"), .MeterMetric = EAudioMeterMetric::Loudness, .Range = TAttribute<TOptional<FFloatInterval>>::CreateSPLambda(this, [this]() { return (LatestLoudnessResults.IsSet()) ? LatestLoudnessResults->LoudnessRange : NullOpt; }), .bShowValue = true, .bShowMeter = false, }, { .Name = GET_MEMBER_NAME_CHECKED(FLoudnessMeterRackUnitSettings, TruePeak), .DisplayName = LOCTEXT("TruePeakDisplayName", "True Peak"), .MeterMetric = EAudioMeterMetric::Decibels, .Value = TAttribute<TOptional<float>>::CreateSPLambda(this, [this]() { return (LatestTruePeakResults.IsSet()) ? TOptional<float>(LatestTruePeakResults->MeterValue) : NullOpt; }), .MaxValue = TAttribute<TOptional<float>>::CreateSPLambda(this, [this]() { return LoudnessMeterMaxResults.TruePeakDb; }), .bShowValue = true, .bShowMeter = false, .bHoldMaxForValue = true, .bHoldMaxForMeter = true, .OnClicked = FSimpleDelegate::CreateSPLambda(this, [this]() { LoudnessMeterMaxResults.TruePeakDb = MIN_VOLUME_DECIBELS; }) } };
319 Если (Params.EditorSettingsClass != nullptr)
322   Если (const FProperty* LoudnessMeterSettingsProperty = Params.EditorSettingsClass->FindPropertyByName("LoudnessMeterSettings"))
324     Объявляет — const TRackUnitSettingsHelper<FLoudnessMeterRackUnitSettings> SettingsHelper(*LoudnessMeterSettingsProperty);
328     Объявляет — FLoudnessMeterRackUnitSettings& RackSettings = SettingsHelper.GetRackUnitSettings();
330     Если (RackSettings.ConfigVersion < 1)
332       Записывает в RackSettings.LoudnessRange.Color значение FLoudnessMeterSettings::DefaultLoudnessRangeColor
333       Записывает в RackSettings.TruePeak.Color значение FLoudnessMeterSettings::DefaultTruePeakColor
334       Записывает в RackSettings.ConfigVersion значение 1
335       Вызывает SettingsHelper.SaveConfig()
339     Вызывает TimerPanelParams.bIsVisible.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings().bDisplayAnalysisTimer; })
340     Вызывает TimerPanelParams.OnVisibilityToggleRequested.BindLambda([=]() { FLoudnessMeterRackUnitSettings& LoudnessMeterSettings = SettingsHelper.GetRackUnitSettings(); LoudnessMeterSettings.bDisplayAnalysisTimer = !LoudnessMeterSettings.bDisplayAnalysisTimer; SettingsHelper.SaveConfig(); })
347     Вызывает LoudnessScaleParams.Range.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings().LoudnessScaleRange; })
348     Вызывает LoudnessScaleParams.OnRangeValueChanged.BindLambda([=](int32 Value) { SettingsHelper.GetRackUnitSettings().LoudnessScaleRange = Value; })
349     Вызывает LoudnessScaleParams.OnRangeValueCommitted.BindLambda([=](int32 Value, ETextCommit::Type CommitType) { SettingsHelper.GetRackUnitSettings().LoudnessScaleRange = Value; SettingsHelper.SaveConfig(); })
355     Вызывает LoudnessScaleParams.Offset.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings().LoudnessScaleOffset; })
356     Вызывает LoudnessScaleParams.OnOffsetValueChanged.BindLambda([=](int32 Value) { SettingsHelper.GetRackUnitSettings().LoudnessScaleOffset = Value; })
357     Вызывает LoudnessScaleParams.OnOffsetValueCommitted.BindLambda([=](int32 Value, ETextCommit::Type CommitType) { SettingsHelper.GetRackUnitSettings().LoudnessScaleOffset = Value; SettingsHelper.SaveConfig(); })
363     Вызывает LoudnessScaleParams.Target.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings().LoudnessScaleTarget; })
364     Вызывает LoudnessScaleParams.OnTargetValueChanged.BindLambda([=](int32 Value) { SettingsHelper.GetRackUnitSettings().LoudnessScaleTarget = Value; })
365     Вызывает LoudnessScaleParams.OnTargetValueCommitted.BindLambda([=](int32 Value, ETextCommit::Type CommitType) { SettingsHelper.GetRackUnitSettings().LoudnessScaleTarget = Value; SettingsHelper.SaveConfig(); })
371     Вызывает LoudnessScaleParams.TruePeakLimit.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings().TruePeakLimit; })
372     Вызывает LoudnessScaleParams.OnTruePeakLimitValueChanged.BindLambda([=](float Value) { SettingsHelper.GetRackUnitSettings().TruePeakLimit = Value; })
373     Вызывает LoudnessScaleParams.OnTruePeakLimitValueCommitted.BindLambda([=](float Value, ETextCommit::Type CommitType) { SettingsHelper.GetRackUnitSettings().TruePeakLimit = Value; SettingsHelper.SaveConfig(); })
379     Вызывает LoudnessScaleParams.TargetColor.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings().TargetColor; })
380     Вызывает LoudnessScaleParams.OnTargetColorChanged.BindLambda([=](FLinearColor NewColor) { SettingsHelper.GetRackUnitSettings().TargetColor = NewColor; SettingsHelper.SaveConfig(); })
385     Вызывает LoudnessScaleParams.OnTargetColorPickerWindowClosed.BindLambda([=](const TSharedRef<SWindow>& Window) { SettingsHelper.SaveConfig(); })
386     Вызывает LoudnessScaleParams.OnResetTargetColorRequested.BindLambda([=]() { SettingsHelper.GetRackUnitSettings().TargetColor = FLoudnessMeterWidgetView::GetDefaultTargetColor(); SettingsHelper.SaveConfig(); })
392     Вызывает LoudnessScaleParams.bRelativeScale.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings().bUseRelativeLoudnessScale; })
393     Вызывает LoudnessScaleParams.OnRelativeScaleToggleRequested.BindLambda([=]() { FLoudnessMeterRackUnitSettings& LoudnessMeterSettings = SettingsHelper.GetRackUnitSettings(); LoudnessMeterSettings.bUseRelativeLoudnessScale = !LoudnessMeterSettings.bUseRelativeLoudnessScale; SettingsHelper.SaveConfig(); })
400     Вызывает ValuesDisplayOrderParams.PermutationIndex.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings().ValuesOrderingPermutation; })
401     Вызывает ValuesDisplayOrderParams.OnPermutationChanged.BindLambda([=](int32 NewPermutationIndex) { SettingsHelper.GetRackUnitSettings().ValuesOrderingPermutation = NewPermutationIndex; SettingsHelper.SaveConfig(); })
407     Вызывает MetersDisplayOrderParams.PermutationIndex.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings().MetersOrderingPermutation; })
408     Вызывает MetersDisplayOrderParams.OnPermutationChanged.BindLambda([=](int32 NewPermutationIndex) { SettingsHelper.GetRackUnitSettings().MetersOrderingPermutation = NewPermutationIndex; SettingsHelper.SaveConfig(); })
414     Перебор — for (FLoudnessMeterWidgetView::FLoudnessMetric& LoudnessMetric : LoudnessMetrics)
416       Если (const FProperty* DisplayOptionsProperty = FLoudnessMeterRackUnitSettings::StaticStruct()->FindPropertyByName(LoudnessMetric.Name))
418         Объявляет — const auto GetLoudnessMetricDisplayOptions = [DisplayOptionsProperty](FLoudnessMeterRackUnitSettings& RackUnitSettings) { return DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMetricDisplayOptions>(&RackUnitSettings); };
423         Вызывает LoudnessMetric.bShowValue.BindLambda([=]() { const FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings()); return DisplayOptions->bShowValue; })
429         Вызывает LoudnessMetric.bShowMeter.BindLambda([=]() { const FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings()); return DisplayOptions->bShowMeter; })
435         Вызывает LoudnessMetric.bHoldMaxForValue.BindLambda([=]() { const FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings()); return DisplayOptions->bHoldMaxForValue; })
441         Вызывает LoudnessMetric.bHoldMaxForMeter.BindLambda([=]() { const FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings()); return DisplayOptions->bHoldMaxForMeter; })
447         Вызывает LoudnessMetric.OnShowValueToggleRequested.BindLambda([=]() { FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings()); DisplayOptions->bShowValue = !DisplayOptions->bShowValue; SettingsHelper.SaveConfig(); })
454         Вызывает LoudnessMetric.OnShowMeterToggleRequested.BindLambda([=]() { FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings()); DisplayOptions->bShowMeter = !DisplayOptions->bShowMeter; SettingsHelper.SaveConfig(); })
461         Вызывает LoudnessMetric.OnShowValueToggleFromDragDropRequested.BindLambda([=]() { FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings()); DisplayOptions->bShowValue = !DisplayOptions->bShowValue; if (DisplayOptions->bShowValue) { DisplayOptions->bHoldMaxForValue = DisplayOptions->bHoldMaxForMeter; } SettingsHelper.SaveConfig(); })
474         Вызывает LoudnessMetric.OnShowMeterToggleFromDragDropRequested.BindLambda([=]() { FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings()); DisplayOptions->bShowMeter = !DisplayOptions->bShowMeter; if (DisplayOptions->bShowMeter) { DisplayOptions->bHoldMaxForMeter = DisplayOptions->bHoldMaxForValue; } SettingsHelper.SaveConfig(); })
487         Вызывает LoudnessMetric.OnHoldMaxForValueToggleRequested.BindLambda([=, this]() { FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings()); DisplayOptions->bHoldMaxForValue = !DisplayOptions->bHoldMaxForValue; SettingsHelper.SaveConfig(); })
494         Вызывает LoudnessMetric.OnHoldMaxForMeterToggleRequested.BindLambda([=, this]() { FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings()); DisplayOptions->bHoldMaxForMeter = !DisplayOptions->bHoldMaxForMeter; SettingsHelper.SaveConfig(); })
501         Вызывает LoudnessMetric.Color.BindLambda([=]() { const FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings()); return DisplayOptions->Color; })
507         Вызывает LoudnessMetric.OnColorChanged.BindLambda([=](FLinearColor NewColor) { FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings()); DisplayOptions->Color = NewColor; })
513         Вызывает LoudnessMetric.OnColorPickerWindowClosed.BindLambda([=](const TSharedRef<SWindow>& Window) { SettingsHelper.SaveConfig(); })
515         Вызывает LoudnessMetric.OnResetColorRequested.BindLambda([=, MetricName = LoudnessMetric.Name]() { FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings()); DisplayOptions->Color = FLoudnessMeterWidgetView::GetDefaultMeterColor(MetricName); SettingsHelper.SaveConfig(); })
525     Записывает в WidgetRefreshTicker значение FTSTicker::GetCoreTicker().AddTicker(TEXT("FAudioLoudnessMeter::WidgetRefreshTicker"), 0.0f, [this](float DeltaTime) { LoudnessMeterWidgetView.RefreshVisibleLoudnessMetrics(); return true; })
533 Вызывает LoudnessMeterWidgetView.InitTimerPanel(TimerPanelParams)
534 Вызывает LoudnessMeterWidgetView.InitLoudnessScale(LoudnessScaleParams)
535 Вызывает LoudnessMeterWidgetView.InitValuesDisplayOrder(ValuesDisplayOrderParams)
536 Вызывает LoudnessMeterWidgetView.InitMetersDisplayOrder(MetersDisplayOrderParams)
537 Перебор — for (const FLoudnessMeterWidgetView::FLoudnessMetric& LoudnessMetric : LoudnessMetrics)
539   Вызывает LoudnessMeterWidgetView.AddLoudnessMetric(LoudnessMetric)
```

<a id="sym-595446"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 269 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700102()
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — [this]
269 Возвращает (LatestLoudnessResults.IsSet()) ? TOptional<float>(LatestLoudnessResults->GatedLoudness) : NullOpt
```

<a id="sym-595447"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 277 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700202()
```

Лямбда AST · строки 277–277

```
277 Захват лямбды — [this]
277 Возвращает (LatestLoudnessResults.IsSet()) ? TOptional<float>(LatestLoudnessResults->ShortTermLoudness) : NullOpt
```

<a id="sym-595448"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 278 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700302()
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [this]
278 Возвращает LoudnessMeterMaxResults.ShortTermLoudness
```

<a id="sym-595449"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 283 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700402()
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — [this]
283 Записывает в LoudnessMeterMaxResults.ShortTermLoudness значение MIN_VOLUME_DECIBELS
```

<a id="sym-595450"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700502

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 289 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700502()
```

Лямбда AST · строки 289–289

```
289 Захват лямбды — [this]
289 Возвращает (LatestLoudnessResults.IsSet()) ? TOptional<float>(LatestLoudnessResults->Loudness) : NullOpt
```

<a id="sym-595451"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700602

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 290 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700602()
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — [this]
290 Возвращает LoudnessMeterMaxResults.MomentaryLoudness
```

<a id="sym-595452"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700702

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 295 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700702()
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — [this]
295 Записывает в LoudnessMeterMaxResults.MomentaryLoudness значение MIN_VOLUME_DECIBELS
```

<a id="sym-595453"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700802

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 301 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700802()
```

Лямбда AST · строки 301–301

```
301 Захват лямбды — [this]
301 Возвращает (LatestLoudnessResults.IsSet()) ? LatestLoudnessResults->LoudnessRange : NullOpt
```

<a id="sym-595454"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700902

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 309 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700902()
```

Лямбда AST · строки 309–309

```
309 Захват лямбды — [this]
309 Возвращает (LatestTruePeakResults.IsSet()) ? TOptional<float>(LatestTruePeakResults->MeterValue) : NullOpt
```

<a id="sym-595455"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700a02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 310 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700a02()
```

Лямбда AST · строки 310–310

```
310 Захват лямбды — [this]
310 Возвращает LoudnessMeterMaxResults.TruePeakDb
```

<a id="sym-595456"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700b02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 315 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700b02()
```

Лямбда AST · строки 315–315

```
315 Захват лямбды — [this]
315 Записывает в LoudnessMeterMaxResults.TruePeakDb значение MIN_VOLUME_DECIBELS
```

<a id="sym-595457"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700c02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 339 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700c02()
```

Лямбда AST · строки 339–339

```
339 Захват лямбды — [=]
339 Возвращает SettingsHelper.GetRackUnitSettings().bDisplayAnalysisTimer
```

<a id="sym-595458"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700d02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 341 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700d02()
```

Лямбда AST · строки 341–345

```
340 Захват лямбды — [=]
342 Объявляет — FLoudnessMeterRackUnitSettings& LoudnessMeterSettings = SettingsHelper.GetRackUnitSettings();
343 Записывает в LoudnessMeterSettings.bDisplayAnalysisTimer значение !LoudnessMeterSettings.bDisplayAnalysisTimer
344 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595459"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700e02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 347 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700e02()
```

Лямбда AST · строки 347–347

```
347 Захват лямбды — [=]
347 Возвращает SettingsHelper.GetRackUnitSettings().LoudnessScaleRange
```

<a id="sym-595460"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700f02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 348 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e700f02(int32 Value)
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — [=]
348 Записывает в SettingsHelper.GetRackUnitSettings().LoudnessScaleRange значение Value
```

<a id="sym-595461"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701002

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 350 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701002(int32 Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 350–353

```
349 Захват лямбды — [=]
351 Записывает в SettingsHelper.GetRackUnitSettings().LoudnessScaleRange значение Value
352 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595462"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 355 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701102()
```

Лямбда AST · строки 355–355

```
355 Захват лямбды — [=]
355 Возвращает SettingsHelper.GetRackUnitSettings().LoudnessScaleOffset
```

<a id="sym-595463"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 356 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701202(int32 Value)
```

Лямбда AST · строки 356–356

```
356 Захват лямбды — [=]
356 Записывает в SettingsHelper.GetRackUnitSettings().LoudnessScaleOffset значение Value
```

<a id="sym-595464"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 358 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701302(int32 Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 358–361

```
357 Захват лямбды — [=]
359 Записывает в SettingsHelper.GetRackUnitSettings().LoudnessScaleOffset значение Value
360 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595465"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 363 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701402()
```

Лямбда AST · строки 363–363

```
363 Захват лямбды — [=]
363 Возвращает SettingsHelper.GetRackUnitSettings().LoudnessScaleTarget
```

<a id="sym-595466"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701502

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 364 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701502(int32 Value)
```

Лямбда AST · строки 364–364

```
364 Захват лямбды — [=]
364 Записывает в SettingsHelper.GetRackUnitSettings().LoudnessScaleTarget значение Value
```

<a id="sym-595467"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701602

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 366 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701602(int32 Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 366–369

```
365 Захват лямбды — [=]
367 Записывает в SettingsHelper.GetRackUnitSettings().LoudnessScaleTarget значение Value
368 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595468"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701702

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 371 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701702()
```

Лямбда AST · строки 371–371

```
371 Захват лямбды — [=]
371 Возвращает SettingsHelper.GetRackUnitSettings().TruePeakLimit
```

<a id="sym-595469"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701802

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 372 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701802(float Value)
```

Лямбда AST · строки 372–372

```
372 Захват лямбды — [=]
372 Записывает в SettingsHelper.GetRackUnitSettings().TruePeakLimit значение Value
```

<a id="sym-595470"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701902

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 374 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701902(float Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 374–377

```
373 Захват лямбды — [=]
375 Записывает в SettingsHelper.GetRackUnitSettings().TruePeakLimit значение Value
376 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595471"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701a02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 379 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701a02()
```

Лямбда AST · строки 379–379

```
379 Захват лямбды — [=]
379 Возвращает SettingsHelper.GetRackUnitSettings().TargetColor
```

<a id="sym-595472"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701b02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 381 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701b02(FLinearColor NewColor)
```

Лямбда AST · строки 381–384

```
380 Захват лямбды — [=]
382 Записывает в SettingsHelper.GetRackUnitSettings().TargetColor значение NewColor
383 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595473"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701c02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 385 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701c02(const TSharedRef<SWindow>& Window)
```

Лямбда AST · строки 385–385

```
385 Захват лямбды — [=]
385 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595474"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701d02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 387 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701d02()
```

Лямбда AST · строки 387–390

```
386 Захват лямбды — [=]
388 Записывает в SettingsHelper.GetRackUnitSettings().TargetColor значение FLoudnessMeterWidgetView::GetDefaultTargetColor()
389 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595475"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701e02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 392 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701e02()
```

Лямбда AST · строки 392–392

```
392 Захват лямбды — [=]
392 Возвращает SettingsHelper.GetRackUnitSettings().bUseRelativeLoudnessScale
```

<a id="sym-595476"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701f02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 394 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e701f02()
```

Лямбда AST · строки 394–398

```
393 Захват лямбды — [=]
395 Объявляет — FLoudnessMeterRackUnitSettings& LoudnessMeterSettings = SettingsHelper.GetRackUnitSettings();
396 Записывает в LoudnessMeterSettings.bUseRelativeLoudnessScale значение !LoudnessMeterSettings.bUseRelativeLoudnessScale
397 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595477"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702002

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 400 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702002()
```

Лямбда AST · строки 400–400

```
400 Захват лямбды — [=]
400 Возвращает SettingsHelper.GetRackUnitSettings().ValuesOrderingPermutation
```

<a id="sym-595478"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 402 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702102(int32 NewPermutationIndex)
```

Лямбда AST · строки 402–405

```
401 Захват лямбды — [=]
403 Записывает в SettingsHelper.GetRackUnitSettings().ValuesOrderingPermutation значение NewPermutationIndex
404 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595479"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 407 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702202()
```

Лямбда AST · строки 407–407

```
407 Захват лямбды — [=]
407 Возвращает SettingsHelper.GetRackUnitSettings().MetersOrderingPermutation
```

<a id="sym-595480"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 409 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702302(int32 NewPermutationIndex)
```

Лямбда AST · строки 409–412

```
408 Захват лямбды — [=]
410 Записывает в SettingsHelper.GetRackUnitSettings().MetersOrderingPermutation значение NewPermutationIndex
411 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595481"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 419 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702402(FLoudnessMeterRackUnitSettings& RackUnitSettings)
```

Лямбда AST · строки 419–421

```
418 Захват лямбды — [DisplayOptionsProperty]
420 Возвращает DisplayOptionsProperty->ContainerPtrToValuePtr<FLoudnessMetricDisplayOptions>(&RackUnitSettings)
```

<a id="sym-595482"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702502

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 424 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702502()
```

Лямбда AST · строки 424–427

```
423 Захват лямбды — [=]
425 Объявляет — const FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings());
426 Возвращает DisplayOptions->bShowValue
```

<a id="sym-595483"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702602

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 430 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702602()
```

Лямбда AST · строки 430–433

```
429 Захват лямбды — [=]
431 Объявляет — const FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings());
432 Возвращает DisplayOptions->bShowMeter
```

<a id="sym-595484"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702702

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 436 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702702()
```

Лямбда AST · строки 436–439

```
435 Захват лямбды — [=]
437 Объявляет — const FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings());
438 Возвращает DisplayOptions->bHoldMaxForValue
```

<a id="sym-595485"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702802

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 442 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702802()
```

Лямбда AST · строки 442–445

```
441 Захват лямбды — [=]
443 Объявляет — const FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings());
444 Возвращает DisplayOptions->bHoldMaxForMeter
```

<a id="sym-595486"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702902

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 448 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702902()
```

Лямбда AST · строки 448–452

```
447 Захват лямбды — [=]
449 Объявляет — FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings());
450 Записывает в DisplayOptions->bShowValue значение !DisplayOptions->bShowValue
451 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595487"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702a02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 455 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702a02()
```

Лямбда AST · строки 455–459

```
454 Захват лямбды — [=]
456 Объявляет — FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings());
457 Записывает в DisplayOptions->bShowMeter значение !DisplayOptions->bShowMeter
458 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595488"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702b02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 462 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702b02()
```

Лямбда AST · строки 462–472

```
461 Захват лямбды — [=]
463 Объявляет — FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings());
464 Записывает в DisplayOptions->bShowValue значение !DisplayOptions->bShowValue
466 Если (DisplayOptions->bShowValue)
468   Записывает в DisplayOptions->bHoldMaxForValue значение DisplayOptions->bHoldMaxForMeter
471 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595489"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702c02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 475 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702c02()
```

Лямбда AST · строки 475–485

```
474 Захват лямбды — [=]
476 Объявляет — FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings());
477 Записывает в DisplayOptions->bShowMeter значение !DisplayOptions->bShowMeter
479 Если (DisplayOptions->bShowMeter)
481   Записывает в DisplayOptions->bHoldMaxForMeter значение DisplayOptions->bHoldMaxForValue
484 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595490"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702d02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 488 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702d02()
```

Лямбда AST · строки 488–492

```
487 Захват лямбды — [=, this]
489 Объявляет — FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings());
490 Записывает в DisplayOptions->bHoldMaxForValue значение !DisplayOptions->bHoldMaxForValue
491 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595491"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702e02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 495 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702e02()
```

Лямбда AST · строки 495–499

```
494 Захват лямбды — [=, this]
496 Объявляет — FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings());
497 Записывает в DisplayOptions->bHoldMaxForMeter значение !DisplayOptions->bHoldMaxForMeter
498 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595492"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702f02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 502 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e702f02()
```

Лямбда AST · строки 502–505

```
501 Захват лямбды — [=]
503 Объявляет — const FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings());
504 Возвращает DisplayOptions->Color
```

<a id="sym-595493"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e703002

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 508 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e703002(FLinearColor NewColor)
```

Лямбда AST · строки 508–511

```
507 Захват лямбды — [=]
509 Объявляет — FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings());
510 Записывает в DisplayOptions->Color значение NewColor
```

<a id="sym-595494"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e703102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 513 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e703102(const TSharedRef<SWindow>& Window)
```

Лямбда AST · строки 513–513

```
513 Захват лямбды — [=]
513 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595495"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e703202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 516 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e703202()
```

Лямбда AST · строки 516–520

```
515 Захват лямбды — [=, MetricName = LoudnessMetric.Name]
517 Объявляет — FLoudnessMetricDisplayOptions* DisplayOptions = GetLoudnessMetricDisplayOptions(SettingsHelper.GetRackUnitSettings());
518 Записывает в DisplayOptions->Color значение FLoudnessMeterWidgetView::GetDefaultMeterColor(MetricName)
519 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595496"></a>

## AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e703302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 526 · function

```
AudioWidgets::FAudioLoudnessMeter::InitLoudnessMeterWidgetView::__anon6e5c0e703302(float DeltaTime)
```

Лямбда AST · строки 526–529

```
525 Захват лямбды — [this]
527 Вызывает LoudnessMeterWidgetView.RefreshVisibleLoudnessMetrics()
528 Возвращает true
```

<a id="sym-595497"></a>

## AudioWidgets::FAudioLoudnessMeter::OnLoudnessOutput

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 543 · function

```
void AudioWidgets::FAudioLoudnessMeter::OnLoudnessOutput(ULKFSAnalyzer * InLKFSAnalyzer,const FLKFSResults & InLoudnessResults)
```

AST · строки 543–552

```
545 Если (InLKFSAnalyzer == LKFSAnalyzer.Get())
547   Записывает в LatestLoudnessResults значение InLoudnessResults
549   Записывает в LoudnessMeterMaxResults.ShortTermLoudness значение FMath::Max<float>(LoudnessMeterMaxResults.ShortTermLoudness, InLoudnessResults.ShortTermLoudness)
550   Записывает в LoudnessMeterMaxResults.MomentaryLoudness значение FMath::Max<float>(LoudnessMeterMaxResults.MomentaryLoudness, InLoudnessResults.Loudness)
```

<a id="sym-595498"></a>

## AudioWidgets::FAudioLoudnessMeter::OnTruePeakOutput

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 554 · function

```
void AudioWidgets::FAudioLoudnessMeter::OnTruePeakOutput(UMeterAnalyzer * InMeterAnalyzer,int32 InChannelIndex,const TArray<FMeterResults> & InMeterResultsArray)
```

AST · строки 554–577

```
556 Если (InMeterAnalyzer != TruePeakAnalyzer.Get())
558   Завершает вызов без значения
561 Объявляет — const FMeterResults* MaxResult = Algo::MaxElementBy(InMeterResultsArray, &FMeterResults::MeterValue);
562 Если (!MaxResult)
564   Завершает вызов без значения
567 Если (InChannelIndex == 0)
569   Записывает в LatestTruePeakResults значение *MaxResult
571 Иначе
571   Если (MaxResult->MeterValue > LatestTruePeakResults->MeterValue)
573     Записывает в LatestTruePeakResults значение *MaxResult
576 Записывает в LoudnessMeterMaxResults.TruePeakDb значение FMath::Max(LoudnessMeterMaxResults.TruePeakDb, MaxResult->MeterValue)
```

<a id="sym-595499"></a>

## AudioWidgets::FAudioLoudnessMeter::GetAnalysisTime

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 579 · function

```
FTimespan AudioWidgets::FAudioLoudnessMeter::GetAnalysisTime() const
```

AST · строки 579–588

```
581 Если (LatestLoudnessResults.IsSet() && LKFSSettings.IsValid())
583   Объявляет — const float AnalysisTime = FMath::Min(LatestLoudnessResults->Timestamp, LKFSSettings->IntegratedLoudnessDuration);
584   Возвращает FTimespan::FromSeconds(AnalysisTime)
587 Возвращает FTimespan::Zero()
```

<a id="sym-595500"></a>

## AudioWidgets::FAudioLoudnessMeter::HandleResetButtonClicked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioLoudnessMeter.cpp, строка 590 · function

```
FReply AudioWidgets::FAudioLoudnessMeter::HandleResetButtonClicked()
```

AST · строки 590–596

```
592 Вызывает ResetLKFSAnalyzer()
593 Вызывает ResetTruePeakAnalyzer()
595 Возвращает FReply::Handled()
```

<a id="sym-595501"></a>

## UAudioMaterialButton::UAudioMaterialButton

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialButton.cpp, строка 13 · function

```
UAudioMaterialButton::UAudioMaterialButton()
```

AST · строки 13–17

```
16 Записывает в WidgetStyle значение FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioMaterialButtonStyle>("AudioMaterialButton.Style")
```

<a id="sym-595502"></a>

## UAudioMaterialButton::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialButton.cpp, строка 20 · function

```
const FText UAudioMaterialButton::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "PaletteCategory", "AudioMaterial". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("PaletteCategory", "AudioMaterial")
```

<a id="sym-595503"></a>

## UAudioMaterialButton::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialButton.cpp, строка 26 · function

```
void UAudioMaterialButton::SynchronizeProperties()
```

AST · строки 26–37

```
28 Вызывает Super::SynchronizeProperties()
30 Если (!Button.IsValid())
32   Завершает вызов без значения
35 Вызывает Button->SetPressedState(bIsPressed)
36 Вызывает Button->ApplyNewMaterial()
```

<a id="sym-595504"></a>

## UAudioMaterialButton::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialButton.cpp, строка 39 · function

```
void UAudioMaterialButton::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 39–43

```
41 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
42 Вызывает Button.Reset()
```

<a id="sym-595505"></a>

## UAudioMaterialButton::GetIsPressed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialButton.cpp, строка 45 · function

```
bool UAudioMaterialButton::GetIsPressed() const
```

AST · строки 45–48

```
47 Возвращает bIsPressed
```

<a id="sym-595506"></a>

## UAudioMaterialButton::SetIsPressed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialButton.cpp, строка 50 · function

```
void UAudioMaterialButton::SetIsPressed(bool InPressed)
```

AST · строки 50–62

```
52 Если (!Button.IsValid())
54   Завершает вызов без значения
57 Если (bIsPressed != InPressed)
59   Записывает в bIsPressed значение InPressed
60   Вызывает OnButtonPressedChangedEvent.Broadcast(InPressed)
```

<a id="sym-595507"></a>

## UAudioMaterialButton::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialButton.cpp, строка 64 · function

```
TSharedRef<SWidget> UAudioMaterialButton::RebuildWidget()
```

AST · строки 64–75

```
66 Записывает в Button значение SNew(SAudioMaterialButton) .Owner(this) .AudioMaterialButtonStyle(&WidgetStyle) .bIsPressedAttribute(bIsPressed) .OnBooleanValueChanged(BIND_UOBJECT_DELEGATE(FOnBooleanValueChanged, HandleOnPressedValueChanged)) .OnMouseCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureBegin)) .OnMouseCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureEnd))
74 Возвращает Button.ToSharedRef()
```

<a id="sym-595508"></a>

## UAudioMaterialButton::HandleOnPressedValueChanged

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialButton.cpp, строка 77 · function

```
void UAudioMaterialButton::HandleOnPressedValueChanged(bool InPressedSate)
```

AST · строки 77–81

```
79 Записывает в bIsPressed значение InPressedSate
80 Вызывает OnButtonPressedChangedEvent.Broadcast(InPressedSate)
```

<a id="sym-595509"></a>

## UAudioMaterialButton::HandleOnMouseCaptureBegin

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialButton.cpp, строка 83 · function

```
void UAudioMaterialButton::HandleOnMouseCaptureBegin()
```

Передаёт управление OnMouseCaptureBegin.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает OnMouseCaptureBegin.Broadcast()
```

<a id="sym-595510"></a>

## UAudioMaterialButton::HandleOnMouseCaptureEnd

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialButton.cpp, строка 88 · function

```
void UAudioMaterialButton::HandleOnMouseCaptureEnd()
```

Передаёт управление OnMouseCaptureEnd.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает OnMouseCaptureEnd.Broadcast()
```

<a id="sym-595511"></a>

## UAudioMaterialEnvelope::UAudioMaterialEnvelope

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialEnvelope.cpp, строка 15 · function

```
UAudioMaterialEnvelope::UAudioMaterialEnvelope()
```

AST · строки 15–19

```
18 Записывает в WidgetStyle значение FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioMaterialEnvelopeStyle>("AudioMaterialEnvelope.Style")
```

<a id="sym-595512"></a>

## UAudioMaterialEnvelope::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialEnvelope.cpp, строка 22 · function

```
const FText UAudioMaterialEnvelope::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "PaletteCategory", "AudioMaterial". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("PaletteCategory", "AudioMaterial")
```

<a id="sym-595513"></a>

## UAudioMaterialEnvelope::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialEnvelope.cpp, строка 28 · function

```
void UAudioMaterialEnvelope::SynchronizeProperties()
```

AST · строки 28–38

```
30 Вызывает Super::SynchronizeProperties()
32 Если (!EnvelopeCurve.IsValid())
34   Завершает вызов без значения
37 Вызывает EnvelopeCurve->ApplyNewMaterial()
```

<a id="sym-595514"></a>

## UAudioMaterialEnvelope::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialEnvelope.cpp, строка 40 · function

```
void UAudioMaterialEnvelope::ReleaseSlateResources(bool bReleaseChildren)
```

Передаёт управление EnvelopeCurve.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает EnvelopeCurve.Reset()
```

<a id="sym-595515"></a>

## UAudioMaterialEnvelope::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialEnvelope.cpp, строка 45 · function

```
TSharedRef<SWidget> UAudioMaterialEnvelope::RebuildWidget()
```

AST · строки 45–53

```
47 Записывает в EnvelopeCurve значение SNew(SAudioMaterialEnvelope) .Owner(this) .AudioMaterialEnvelopeStyle(&WidgetStyle) .EnvelopeSettings(&EnvelopeSettings)
52 Возвращает EnvelopeCurve.ToSharedRef()
```

<a id="sym-595516"></a>

## UAudioMaterialKnob::UAudioMaterialKnob

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 13 · function

```
UAudioMaterialKnob::UAudioMaterialKnob(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–23

```
14 Инициализирует — : Super(ObjectInitializer) , TuneSpeed(0.2f) , FineTuneSpeed(0.05f) , bLocked(false) , bMouseUsesStep(false) , StepSize(0.01f)
22 Записывает в WidgetStyle значение FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioMaterialKnobStyle>("AudioMaterialKnob.Style")
```

<a id="sym-595517"></a>

## UAudioMaterialKnob::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 26 · function

```
const FText UAudioMaterialKnob::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "PaletteCategory", "AudioMaterial". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("PaletteCategory", "AudioMaterial")
```

<a id="sym-595518"></a>

## UAudioMaterialKnob::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 32 · function

```
void UAudioMaterialKnob::SynchronizeProperties()
```

AST · строки 32–43

```
34 Вызывает Super::SynchronizeProperties()
36 Если (!Knob.IsValid())
38   Завершает вызов без значения
41 Вызывает Knob->SetValue(Value)
42 Вызывает Knob->ApplyNewMaterial()
```

<a id="sym-595519"></a>

## UAudioMaterialKnob::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 45 · function

```
void UAudioMaterialKnob::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 45–49

```
47 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
48 Вызывает Knob.Reset()
```

<a id="sym-595520"></a>

## UAudioMaterialKnob::GetValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 51 · function

```
float UAudioMaterialKnob::GetValue()
```

AST · строки 51–54

```
53 Возвращает Value
```

<a id="sym-595521"></a>

## UAudioMaterialKnob::SetValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 56 · function

```
void UAudioMaterialKnob::SetValue(float InValue)
```

AST · строки 56–65

```
58 Записывает в InValue значение FMath::Clamp(InValue, 0.f, 1.f)
60 Если (Knob.IsValid())
62   Вызывает Knob->SetValue(InValue)
63   Вызывает HandleOnKnobValueChanged(InValue)
```

<a id="sym-595522"></a>

## UAudioMaterialKnob::SetTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 67 · function

```
void UAudioMaterialKnob::SetTuneSpeed(float InValue)
```

AST · строки 67–75

```
69 Записывает в TuneSpeed значение FMath::Clamp(InValue, 0.f, 1.0f)
71 Если (Knob.IsValid())
73   Вызывает Knob->SetTuneSpeed(TuneSpeed)
```

<a id="sym-595523"></a>

## UAudioMaterialKnob::GetTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 77 · function

```
float UAudioMaterialKnob::GetTuneSpeed() const
```

AST · строки 77–80

```
79 Возвращает TuneSpeed
```

<a id="sym-595524"></a>

## UAudioMaterialKnob::SetFineTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 82 · function

```
void UAudioMaterialKnob::SetFineTuneSpeed(float InValue)
```

AST · строки 82–90

```
84 Записывает в FineTuneSpeed значение FMath::Clamp(InValue, 0.f, 1.0f)
86 Если (Knob.IsValid())
88   Вызывает Knob->SetFineTuneSpeed(FineTuneSpeed)
```

<a id="sym-595525"></a>

## UAudioMaterialKnob::GetFineTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 92 · function

```
float UAudioMaterialKnob::GetFineTuneSpeed() const
```

AST · строки 92–95

```
94 Возвращает FineTuneSpeed
```

<a id="sym-595526"></a>

## UAudioMaterialKnob::SetLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 97 · function

```
void UAudioMaterialKnob::SetLocked(bool InLocked)
```

AST · строки 97–105

```
99 Записывает в bLocked значение InLocked
101 Если (Knob.IsValid())
103   Вызывает Knob->SetLocked(InLocked)
```

<a id="sym-595527"></a>

## UAudioMaterialKnob::GetIsLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 107 · function

```
bool UAudioMaterialKnob::GetIsLocked() const
```

AST · строки 107–110

```
109 Возвращает bLocked
```

<a id="sym-595528"></a>

## UAudioMaterialKnob::SetMouseUsesStep

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 112 · function

```
void UAudioMaterialKnob::SetMouseUsesStep(bool InUsesStep)
```

AST · строки 112–120

```
114 Записывает в bMouseUsesStep значение InUsesStep
116 Если (Knob.IsValid())
118   Вызывает Knob->SetMouseUsesStep(InUsesStep)
```

<a id="sym-595529"></a>

## UAudioMaterialKnob::GetMouseUsesStep

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 122 · function

```
bool UAudioMaterialKnob::GetMouseUsesStep() const
```

AST · строки 122–125

```
124 Возвращает bMouseUsesStep
```

<a id="sym-595530"></a>

## UAudioMaterialKnob::SetStepSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 127 · function

```
void UAudioMaterialKnob::SetStepSize(float InValue)
```

AST · строки 127–135

```
129 Записывает в StepSize значение InValue
131 Если (Knob.IsValid())
133   Вызывает Knob->SetStepSize(InValue)
```

<a id="sym-595531"></a>

## UAudioMaterialKnob::GetStepSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 137 · function

```
float UAudioMaterialKnob::GetStepSize() const
```

AST · строки 137–140

```
139 Возвращает StepSize
```

<a id="sym-595532"></a>

## UAudioMaterialKnob::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 142 · function

```
TSharedRef<SWidget> UAudioMaterialKnob::RebuildWidget()
```

AST · строки 142–158

```
144 Записывает в Knob значение SNew(SAudioMaterialKnob) .Owner(this) .AudioMaterialKnobStyle(&WidgetStyle) .Value(Value) .TuneSpeed(TuneSpeed) .Locked(bLocked) .FineTuneSpeed(FineTuneSpeed) .MouseUsesStep(bMouseUsesStep) .StepSize(StepSize) .OnFloatValueChanged(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnKnobValueChanged)) .OnMouseCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnKnobCaptureBegin)) .OnMouseCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnKnobCaptureEnd))
157 Возвращает Knob.ToSharedRef()
```

<a id="sym-595533"></a>

## UAudioMaterialKnob::HandleOnKnobCaptureBegin

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 160 · function

```
void UAudioMaterialKnob::HandleOnKnobCaptureBegin()
```

Передаёт управление OnMouseCaptureBegin.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает OnMouseCaptureBegin.Broadcast()
```

<a id="sym-595534"></a>

## UAudioMaterialKnob::HandleOnKnobCaptureEnd

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 165 · function

```
void UAudioMaterialKnob::HandleOnKnobCaptureEnd()
```

Передаёт управление OnMouseCaptureEnd.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает OnMouseCaptureEnd.Broadcast()
```

<a id="sym-595535"></a>

## UAudioMaterialKnob::HandleOnKnobValueChanged

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialKnob.cpp, строка 170 · function

```
void UAudioMaterialKnob::HandleOnKnobValueChanged(float InValue)
```

AST · строки 170–177

```
172 Если (Value != InValue)
174   Записывает в Value значение InValue
175   Вызывает OnKnobValueChanged.Broadcast(InValue)
```

<a id="sym-595536"></a>

## UAudioMaterialMeter::UAudioMaterialMeter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialMeter.cpp, строка 19 · function

```
UAudioMaterialMeter::UAudioMaterialMeter()
```

AST · строки 19–31

```
21 Записывает в Orientation значение EOrientation::Orient_Vertical
24 Записывает в WidgetStyle значение FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioMaterialMeterStyle>("AudioMaterialMeter.Style")
27 Объявляет — FMeterChannelInfo DefaultInfo;
28 Записывает в DefaultInfo.MeterValue значение -6.0f
29 Записывает в DefaultInfo.PeakValue значение -3.0f
30 Вызывает MeterChannelInfo.Add(DefaultInfo)
```

<a id="sym-595537"></a>

## UAudioMaterialMeter::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialMeter.cpp, строка 34 · function

```
const FText UAudioMaterialMeter::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "PaletteCategory", "AudioMaterial". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LOCTEXT("PaletteCategory", "AudioMaterial")
```

<a id="sym-595538"></a>

## UAudioMaterialMeter::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialMeter.cpp, строка 40 · function

```
void UAudioMaterialMeter::SynchronizeProperties()
```

AST · строки 40–54

```
42 Вызывает Super::SynchronizeProperties()
44 Если (!Meter.IsValid())
46   Завершает вызов без значения
49 Вызывает Meter->ApplyNewMaterial()
50 Вызывает Meter->SetOrientation(Orientation)
52 Объявляет — TAttribute<TArray<FMeterChannelInfo>> MeterChannelInfoBinding = PROPERTY_BINDING(TArray<FMeterChannelInfo>, MeterChannelInfo);
53 Вызывает Meter->SetMeterChannelInfo(MeterChannelInfoBinding)
```

<a id="sym-595539"></a>

## UAudioMaterialMeter::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialMeter.cpp, строка 56 · function

```
void UAudioMaterialMeter::ReleaseSlateResources(bool bReleaseChildren)
```

Передаёт управление Meter.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Meter.Reset()
```

<a id="sym-595540"></a>

## UAudioMaterialMeter::GetMeterChannelInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialMeter.cpp, строка 61 · function

```
TArray<FMeterChannelInfo> UAudioMaterialMeter::GetMeterChannelInfo() const
```

AST · строки 61–68

```
63 Если (Meter.IsValid())
65   Возвращает Meter->GetMeterChannelInfo()
67 Возвращает TArray<FMeterChannelInfo>()
```

<a id="sym-595541"></a>

## UAudioMaterialMeter::SetMeterChannelInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialMeter.cpp, строка 70 · function

```
void UAudioMaterialMeter::SetMeterChannelInfo(const TArray<FMeterChannelInfo> & InMeterChannelInfo)
```

AST · строки 70–76

```
72 Если (Meter.IsValid())
74   Вызывает Meter->SetMeterChannelInfo(InMeterChannelInfo)
```

<a id="sym-595542"></a>

## UAudioMaterialMeter::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialMeter.cpp, строка 78 · function

```
TSharedRef<SWidget> UAudioMaterialMeter::RebuildWidget()
```

AST · строки 78–85

```
80 Записывает в Meter значение SNew(SAudioMaterialMeter) .Owner(this) .AudioMaterialMeterStyle(&WidgetStyle)
84 Возвращает Meter.ToSharedRef()
```

<a id="sym-595543"></a>

## AudioWidgets::SlateTypesPrivate::bShowMeterScale

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 60 · prototype

```
const bool AudioWidgets::SlateTypesPrivate::bShowMeterScale(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-595544"></a>

## AudioWidgets::SlateTypesPrivate::bScaleMeterSide

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 61 · prototype

```
const bool AudioWidgets::SlateTypesPrivate::bScaleMeterSide(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-595545"></a>

## FAudioMaterialWidgetStyle::FAudioMaterialWidgetStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 72 · function

```
FAudioMaterialWidgetStyle::FAudioMaterialWidgetStyle()
```

AST · строки 72–75

```
73 Инициализирует — :DesiredSize(32.f, 32.f)
74 Пустое тело функции.
```

<a id="sym-595546"></a>

## FAudioMaterialWidgetStyle::CreateDynamicMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 77 · function

```
UMaterialInstanceDynamic * FAudioMaterialWidgetStyle::CreateDynamicMaterial(UObject * InOuter) const
```

Возвращает результат UMaterialInstanceDynamic::Create с аргументами Material, InOuter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает UMaterialInstanceDynamic::Create(Material, InOuter)
```

<a id="sym-595547"></a>

## FAudioMaterialButtonStyle::FAudioMaterialButtonStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 82 · function

```
FAudioMaterialButtonStyle::FAudioMaterialButtonStyle()
```

AST · строки 82–92

```
83 Инициализирует — : ButtonMainColor(SlateTypesPrivate::ButtonMainColor) , ButtonMainColorTint_1(SlateTypesPrivate::ButtonMainColorTint1) , ButtonMainColorTint_2(SlateTypesPrivate::ButtonMainColorTint2) , ButtonAccentColor(SlateTypesPrivate::ButtonAccentColor) , ButtonShadowColor(SlateTypesPrivate::ButtonShadowColor) , ButtonUnpressedOutlineColor(SlateTypesPrivate::ButtonUnpressedOutlineColor) , ButtonPressedOutlineColor(SlateTypesPrivate::ButtonPressedOutlineColor)
91 Записывает в DesiredSize значение FVector2f(128.f, 128.f)
```

<a id="sym-595548"></a>

## FAudioMaterialButtonStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 96 · function

```
void FAudioMaterialButtonStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-595549"></a>

## FAudioMaterialButtonStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 100 · function

```
const FAudioMaterialButtonStyle & FAudioMaterialButtonStyle::GetDefault()
```

Границы Ctags · строки 100–104

```
102 Объявляет — static FAudioMaterialButtonStyle Default;
103 Возвращает Default
```

<a id="sym-595550"></a>

## FAudioMaterialButtonStyle::CreateDynamicMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 106 · function

```
UMaterialInstanceDynamic * FAudioMaterialButtonStyle::CreateDynamicMaterial(UObject * InOuter) const
```

AST · строки 106–115

```
109 Если (!Material)
111   Объявляет — const FString Path = PLUGIN_BASE_DIR + "MI_AudioMaterialToggleButton.MI_AudioMaterialToggleButton";
112   Возвращает UMaterialInstanceDynamic::Create(LoadObject<UMaterialInterface>(nullptr, *Path), InOuter)
114 Возвращает Super::CreateDynamicMaterial(InOuter)
```

<a id="sym-595551"></a>

## FAudioMaterialSliderStyle::FAudioMaterialSliderStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 117 · function

```
FAudioMaterialSliderStyle::FAudioMaterialSliderStyle()
```

AST · строки 117–126

```
118 Инициализирует — : SliderBackgroundColor(SlateTypesPrivate::SliderBackgroundColor) , SliderBackgroundAccentColor(SlateTypesPrivate::SliderBackgroundAccentColor) , SliderValueMainColor(SlateTypesPrivate::SliderValueMainColor) , SliderHandleMainColor(SlateTypesPrivate::SliderHandleMainColor) , SliderHandleOutlineColor(SlateTypesPrivate::SliderHandleOutlineColor) , TextBoxStyle(FAudioTextBoxStyle::GetDefault())
125 Записывает в DesiredSize значение FVector2f(25.f, 250.f)
```

<a id="sym-595552"></a>

## FAudioMaterialSliderStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 130 · function

```
void FAudioMaterialSliderStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 130–133

```
131 Пустое тело функции.
```

<a id="sym-595553"></a>

## FAudioMaterialSliderStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 135 · function

```
const FAudioMaterialSliderStyle & FAudioMaterialSliderStyle::GetDefault()
```

Границы Ctags · строки 135–139

```
137 Объявляет — static FAudioMaterialSliderStyle Default;
138 Возвращает Default
```

<a id="sym-595554"></a>

## FAudioMaterialSliderStyle::CreateDynamicMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 141 · function

```
UMaterialInstanceDynamic * FAudioMaterialSliderStyle::CreateDynamicMaterial(UObject * InOuter) const
```

AST · строки 141–150

```
144 Если (!Material)
146   Объявляет — const FString Path = PLUGIN_BASE_DIR + "MI_AudioMaterialRoundedSlider.MI_AudioMaterialRoundedSlider";
147   Возвращает UMaterialInstanceDynamic::Create(LoadObject<UMaterialInterface>(nullptr, *Path), InOuter)
149 Возвращает Super::CreateDynamicMaterial(InOuter)
```

<a id="sym-595555"></a>

## FAudioMaterialKnobStyle::FAudioMaterialKnobStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 152 · function

```
FAudioMaterialKnobStyle::FAudioMaterialKnobStyle()
```

AST · строки 152–167

```
153 Инициализирует — : KnobMainColor(SlateTypesPrivate::KnobMainColor) , KnobAccentColor(SlateTypesPrivate::KnobAccentColor) , KnobShadowColor(SlateTypesPrivate::KnobShadowColor) , KnobSmoothBevelColor(SlateTypesPrivate::KnobSmoothBevelColor) , KnobIndicatorDotColor(SlateTypesPrivate::KnobIndicatorDotColor) , KnobEdgeFillColor(SlateTypesPrivate::KnobEdgeFillColor) , KnobBarColor(SlateTypesPrivate::KnobBarColor) , KnobBarShadowColor(SlateTypesPrivate::KnobBarShadowColor) , KnobBarFillMinColor(SlateTypesPrivate::KnobBarFillMinColor) , KnobBarFillMidColor(SlateTypesPrivate::KnobBarFillMidColor) , KnobBarFillMaxColor(SlateTypesPrivate::KnobBarFillMaxColor) , KnobBarFillTintColor(SlateTypesPrivate::KnobBarFillTintColor)
166 Записывает в DesiredSize значение FVector2f(128.f,128.f)
```

<a id="sym-595556"></a>

## FAudioMaterialKnobStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 171 · function

```
const FAudioMaterialKnobStyle & FAudioMaterialKnobStyle::GetDefault()
```

Границы Ctags · строки 171–175

```
173 Объявляет — static FAudioMaterialKnobStyle Default;
174 Возвращает Default
```

<a id="sym-595557"></a>

## FAudioMaterialKnobStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 177 · function

```
void FAudioMaterialKnobStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 177–180

```
178 Пустое тело функции.
```

<a id="sym-595558"></a>

## FAudioMaterialKnobStyle::CreateDynamicMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 182 · function

```
UMaterialInstanceDynamic * FAudioMaterialKnobStyle::CreateDynamicMaterial(UObject * InOuter) const
```

AST · строки 182–191

```
185 Если (!Material)
187   Объявляет — const FString Path = PLUGIN_BASE_DIR + "MI_AudioMaterialKnob.MI_AudioMaterialKnob";
188   Возвращает UMaterialInstanceDynamic::Create(LoadObject<UMaterialInterface>(nullptr, *Path), InOuter)
190 Возвращает Super::CreateDynamicMaterial(InOuter)
```

<a id="sym-595559"></a>

## FAudioMaterialMeterStyle::FAudioMaterialMeterStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 193 · function

```
FAudioMaterialMeterStyle::FAudioMaterialMeterStyle()
```

AST · строки 193–209

```
194 Инициализирует — : MeterFillMinColor(SlateTypesPrivate::MeterFillMinColor) , MeterFillMidColor(SlateTypesPrivate::MeterFillMidColor) , MeterFillMaxColor(SlateTypesPrivate::MeterFillMinColor) , MeterFillBackgroundColor(SlateTypesPrivate::MeterFillBackgroundColor) , MeterPadding(SlateTypesPrivate::MeterPadding) , ValueRangeDb(SlateTypesPrivate::MeterValueRangeDb) , bShowScale(SlateTypesPrivate::bShowMeterScale) , bScaleSide(SlateTypesPrivate::bScaleMeterSide) , ScaleHashOffset(SlateTypesPrivate::MeterScaleHashOffset) , ScaleHashWidth(SlateTypesPrivate::MeterScaleHashWidth) , ScaleHashHeight(SlateTypesPrivate::MeterScaleHashHeight) , DecibelsPerHash(SlateTypesPrivate::MeterDecibelsPerHash) , Font(FStyleDefaults::GetFontInfo(5))
208 Записывает в DesiredSize значение FVector2f(25.f, 512.f)
```

<a id="sym-595560"></a>

## FAudioMaterialMeterStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 213 · function

```
const FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::GetDefault()
```

Границы Ctags · строки 213–217

```
215 Объявляет — static FAudioMaterialMeterStyle Default;
216 Возвращает Default
```

<a id="sym-595561"></a>

## FAudioMaterialMeterStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 219 · function

```
void FAudioMaterialMeterStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 219–222

```
220 Пустое тело функции.
```

<a id="sym-595562"></a>

## FAudioMaterialMeterStyle::CreateDynamicMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 224 · function

```
UMaterialInstanceDynamic * FAudioMaterialMeterStyle::CreateDynamicMaterial(UObject * InOuter) const
```

AST · строки 224–233

```
227 Если (!Material)
229   Объявляет — const FString Path = PLUGIN_BASE_DIR + "MI_AudioMaterialMeter.MI_AudioMaterialMeter";
230   Возвращает UMaterialInstanceDynamic::Create(LoadObject<UMaterialInterface>(nullptr, *Path), InOuter)
232 Возвращает Super::CreateDynamicMaterial(InOuter)
```

<a id="sym-595563"></a>

## FAudioMaterialMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 236 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFont(const FName & InFontName,uint16 InSize)
```

Границы Ctags · строки 236–236

```
236 Записывает в Font значение FSlateFontInfo(InFontName, InSize)
236 Возвращает *this
```

<a id="sym-595564"></a>

## FAudioMaterialMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 237 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFont(const FString & InFontName,uint16 InSize)
```

Границы Ctags · строки 237–237

```
237 Записывает в Font значение FSlateFontInfo(*InFontName, InSize)
237 Возвращает *this
```

<a id="sym-595565"></a>

## FAudioMaterialMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 238 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFont(const WIDECHAR * InFontName,uint16 InSize)
```

Границы Ctags · строки 238–238

```
238 Записывает в Font значение FSlateFontInfo(InFontName, InSize)
238 Возвращает *this
```

<a id="sym-595566"></a>

## FAudioMaterialMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 239 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFont(const ANSICHAR * InFontName,uint16 InSize)
```

Границы Ctags · строки 239–239

```
239 Записывает в Font значение FSlateFontInfo(InFontName, InSize)
239 Возвращает *this
```

<a id="sym-595567"></a>

## FAudioMaterialMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 240 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFontName(const FName & InFontName)
```

Границы Ctags · строки 240–240

```
240 Записывает в Font значение FSlateFontInfo(InFontName, Font.Size)
240 Возвращает *this
```

<a id="sym-595568"></a>

## FAudioMaterialMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 241 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFontName(const FString & InFontName)
```

Границы Ctags · строки 241–241

```
241 Записывает в Font значение FSlateFontInfo(InFontName, Font.Size)
241 Возвращает *this
```

<a id="sym-595569"></a>

## FAudioMaterialMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 242 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFontName(const WIDECHAR * InFontName)
```

Границы Ctags · строки 242–242

```
242 Записывает в Font значение FSlateFontInfo(InFontName, Font.Size)
242 Возвращает *this
```

<a id="sym-595570"></a>

## FAudioMaterialMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 243 · function

```
FAudioMaterialMeterStyle & FAudioMaterialMeterStyle::SetFontName(const ANSICHAR * InFontName)
```

Границы Ctags · строки 243–243

```
243 Записывает в Font значение FSlateFontInfo(InFontName, Font.Size)
243 Возвращает *this
```

<a id="sym-595571"></a>

## FAudioMaterialEnvelopeStyle::FAudioMaterialEnvelopeStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 246 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FAudioMaterialEnvelopeStyle::FAudioMaterialEnvelopeStyle()
```

AST · строки 246–252

```
247 Инициализирует — : CurveColor(FLinearColor::White) , BackgroundColor(FLinearColor::Black) , OutlineColor(FLinearColor::Gray)
251 Записывает в DesiredSize значение FVector2f(256.f, 256.f)
```

<a id="sym-595572"></a>

## FAudioMaterialEnvelopeStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 256 · function

```
const FAudioMaterialEnvelopeStyle & FAudioMaterialEnvelopeStyle::GetDefault()
```

Границы Ctags · строки 256–260

```
258 Объявляет — static FAudioMaterialEnvelopeStyle Default;
259 Возвращает Default
```

<a id="sym-595573"></a>

## FAudioMaterialEnvelopeStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 262 · function

```
void FAudioMaterialEnvelopeStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 262–265

```
263 Пустое тело функции.
```

<a id="sym-595574"></a>

## FAudioMaterialEnvelopeStyle::CreateDynamicMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlateTypes.cpp, строка 267 · function

```
UMaterialInstanceDynamic * FAudioMaterialEnvelopeStyle::CreateDynamicMaterial(UObject * InOuter) const
```

AST · строки 267–276

```
270 Если (!Material)
272   Объявляет — const FString Path = PLUGIN_BASE_DIR + "MI_AudioMaterialEnvelope_ADSR.MI_AudioMaterialEnvelope_ADSR";
273   Возвращает UMaterialInstanceDynamic::Create(LoadObject<UMaterialInterface>(nullptr, *Path), InOuter)
275 Возвращает Super::CreateDynamicMaterial(InOuter)
```

<a id="sym-595575"></a>

## UAudioMaterialSlider::UAudioMaterialSlider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 14 · function

```
UAudioMaterialSlider::UAudioMaterialSlider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–24

```
15 Инициализирует — : Super(ObjectInitializer) , TuneSpeed(0.2f) , FineTuneSpeed(0.05f) , bLocked(false) , bMouseUsesStep(false) , StepSize(0.01f)
23 Записывает в WidgetStyle значение FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioMaterialSliderStyle>("AudioMaterialSlider.Style")
```

<a id="sym-595576"></a>

## UAudioMaterialSlider::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 27 · function

```
const FText UAudioMaterialSlider::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "PaletteCategory", "AudioMaterial". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("PaletteCategory", "AudioMaterial")
```

<a id="sym-595577"></a>

## UAudioMaterialSlider::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 33 · function

```
void UAudioMaterialSlider::SynchronizeProperties()
```

AST · строки 33–45

```
35 Вызывает Super::SynchronizeProperties()
37 Если (!Slider.IsValid())
39   Завершает вызов без значения
42 Вызывает Slider->SetValue(Value)
43 Вызывает Slider->SetOrientation(Orientation)
44 Вызывает Slider->ApplyNewMaterial()
```

<a id="sym-595578"></a>

## UAudioMaterialSlider::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 47 · function

```
void UAudioMaterialSlider::ReleaseSlateResources(bool bReleaseChildren)
```

Передаёт управление Slider.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Slider.Reset()
```

<a id="sym-595579"></a>

## UAudioMaterialSlider::GetValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 52 · function

```
float UAudioMaterialSlider::GetValue() const
```

AST · строки 52–55

```
54 Возвращает Value
```

<a id="sym-595580"></a>

## UAudioMaterialSlider::SetValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 57 · function

```
void UAudioMaterialSlider::SetValue(float InValue)
```

AST · строки 57–66

```
59 Записывает в InValue значение FMath::Clamp(InValue, 0.f, 1.f)
61 Если (Slider.IsValid())
63   Вызывает Slider->SetValue(InValue)
64   Вызывает HandleOnValueChanged(InValue)
```

<a id="sym-595581"></a>

## UAudioMaterialSlider::SetTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 68 · function

```
void UAudioMaterialSlider::SetTuneSpeed(const float InValue)
```

AST · строки 68–76

```
70 Записывает в TuneSpeed значение FMath::Clamp(InValue, 0.f, 1.f)
72 Если (Slider.IsValid())
74   Вызывает Slider.Get()->SetTuneSpeed(TuneSpeed)
```

<a id="sym-595582"></a>

## UAudioMaterialSlider::GetTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 78 · function

```
float UAudioMaterialSlider::GetTuneSpeed() const
```

AST · строки 78–81

```
80 Возвращает TuneSpeed
```

<a id="sym-595583"></a>

## UAudioMaterialSlider::SetFineTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 83 · function

```
void UAudioMaterialSlider::SetFineTuneSpeed(const float InValue)
```

AST · строки 83–91

```
85 Записывает в FineTuneSpeed значение FMath::Clamp(InValue, 0.f, 1.0f)
87 Если (Slider.IsValid())
89   Вызывает Slider.Get()->SetFineTuneSpeed(FineTuneSpeed)
```

<a id="sym-595584"></a>

## UAudioMaterialSlider::GetFineTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 93 · function

```
float UAudioMaterialSlider::GetFineTuneSpeed() const
```

AST · строки 93–96

```
95 Возвращает FineTuneSpeed
```

<a id="sym-595585"></a>

## UAudioMaterialSlider::SetLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 98 · function

```
void UAudioMaterialSlider::SetLocked(bool bInLocked)
```

AST · строки 98–106

```
100 Записывает в bLocked значение bInLocked
102 Если (Slider.IsValid())
104   Вызывает Slider->SetLocked(bInLocked)
```

<a id="sym-595586"></a>

## UAudioMaterialSlider::GetIsLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 108 · function

```
bool UAudioMaterialSlider::GetIsLocked() const
```

AST · строки 108–111

```
110 Возвращает bLocked
```

<a id="sym-595587"></a>

## UAudioMaterialSlider::SetMouseUsesStep

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 113 · function

```
void UAudioMaterialSlider::SetMouseUsesStep(bool bInUsesStep)
```

AST · строки 113–121

```
115 Записывает в bMouseUsesStep значение bInUsesStep
117 Если (Slider.IsValid())
119   Вызывает Slider->SetMouseUsesStep(bInUsesStep)
```

<a id="sym-595588"></a>

## UAudioMaterialSlider::GetMouseUsesStep

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 123 · function

```
bool UAudioMaterialSlider::GetMouseUsesStep() const
```

AST · строки 123–126

```
125 Возвращает bMouseUsesStep
```

<a id="sym-595589"></a>

## UAudioMaterialSlider::SetStepSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 128 · function

```
void UAudioMaterialSlider::SetStepSize(float InValue)
```

AST · строки 128–136

```
130 Записывает в StepSize значение InValue
132 Если (Slider.IsValid())
134   Вызывает Slider->SetStepSize(InValue)
```

<a id="sym-595590"></a>

## UAudioMaterialSlider::GetStepSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 138 · function

```
float UAudioMaterialSlider::GetStepSize() const
```

AST · строки 138–141

```
140 Возвращает StepSize
```

<a id="sym-595591"></a>

## UAudioMaterialSlider::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 143 · function

```
TSharedRef<SWidget> UAudioMaterialSlider::RebuildWidget()
```

AST · строки 143–159

```
145 Записывает в Slider значение SNew(SAudioMaterialSlider) .Owner(this) .Orientation(Orientation) .TuneSpeed(TuneSpeed) .FineTuneSpeed(FineTuneSpeed) .Locked(bLocked) .MouseUsesStep(bMouseUsesStep) .StepSize(StepSize) .AudioMaterialSliderStyle(&WidgetStyle) .OnValueChanged(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnValueChanged)) .OnMouseCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureBegin)) .OnMouseCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureEnd))
158 Возвращает Slider.ToSharedRef()
```

<a id="sym-595592"></a>

## UAudioMaterialSlider::HandleOnValueChanged

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 161 · function

```
void UAudioMaterialSlider::HandleOnValueChanged(float InValue)
```

AST · строки 161–168

```
163 Если (Value != InValue)
165   Записывает в Value значение InValue
166   Вызывает OnValueChanged.Broadcast(InValue)
```

<a id="sym-595593"></a>

## UAudioMaterialSlider::HandleOnMouseCaptureBegin

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 170 · function

```
void UAudioMaterialSlider::HandleOnMouseCaptureBegin()
```

Передаёт управление OnMouseCaptureBegin.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает OnMouseCaptureBegin.Broadcast()
```

<a id="sym-595594"></a>

## UAudioMaterialSlider::HandleOnMouseCaptureEnd

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/AudioMaterialSlider.cpp, строка 175 · function

```
void UAudioMaterialSlider::HandleOnMouseCaptureEnd()
```

Передаёт управление OnMouseCaptureEnd.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает OnMouseCaptureEnd.Broadcast()
```

<a id="sym-595595"></a>

## SAudioMaterialButton::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialButton.cpp, строка 10 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SAudioMaterialButton::Construct(const FArguments & InArgs)
```

AST · строки 10–21

```
12 Записывает в Owner значение InArgs._Owner
13 Записывает в AudioMaterialButtonStyle значение InArgs._AudioMaterialButtonStyle
14 Записывает в bIsPressedAttribute значение InArgs._bIsPressedAttribute
15 Записывает в OnBooleanValueChanged значение InArgs._OnBooleanValueChanged
16 Записывает в OnMouseCaptureBegin значение InArgs._OnMouseCaptureBegin
17 Записывает в OnMouseCaptureEnd значение InArgs._OnMouseCaptureEnd
19 Вызывает ApplyNewMaterial()
```

<a id="sym-595596"></a>

## SAudioMaterialButton::SetPressedState

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialButton.cpp, строка 24 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SAudioMaterialButton::SetPressedState(bool InPressedState)
```

Передаёт управление CommitNewState с аргументами InPressedState. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает CommitNewState(InPressedState)
```

<a id="sym-595597"></a>

## SAudioMaterialButton::ApplyNewMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialButton.cpp, строка 29 · function

```
UMaterialInstanceDynamic * SAudioMaterialButton::ApplyNewMaterial()
```

AST · строки 29–36

```
31 Если (AudioMaterialButtonStyle)
33   Записывает в DynamicMaterial значение AudioMaterialButtonStyle->CreateDynamicMaterial(Owner.Get())
35 Возвращает DynamicMaterial.Get()
```

<a id="sym-595598"></a>

## SAudioMaterialButton::SetDesiredSizeOverride

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialButton.cpp, строка 38 · function

```
void SAudioMaterialButton::SetDesiredSizeOverride(const FVector2D InSize)
```

AST · строки 38–41

```
40 Вызывает SetAttribute(DesiredSizeOverride, TAttribute<TOptional<FVector2D>>(InSize),EInvalidateWidgetReason::Layout)
```

<a id="sym-595599"></a>

## SAudioMaterialButton::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialButton.cpp, строка 43 · function

```
int32 SAudioMaterialButton::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 43–87

```
45 Если (AudioMaterialButtonStyle)
47   Если (DynamicMaterial.IsValid())
49     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("MainColor"), AudioMaterialButtonStyle->ButtonMainColor)
50     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("ShadowColor"), AudioMaterialButtonStyle->ButtonShadowColor)
51     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("SmoothBevelColor"), AudioMaterialButtonStyle->ButtonAccentColor)
52     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("Color_1"), AudioMaterialButtonStyle->ButtonMainColorTint_1)
53     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("Color_2"), AudioMaterialButtonStyle->ButtonMainColorTint_2)
54     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("LedColor"), AudioMaterialButtonStyle->ButtonPressedOutlineColor)
55     Вызывает DynamicMaterial.Get()->SetScalarParameterValue(FName("Click"), bIsPressedAttribute.Get())
56     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("BarColor"), AudioMaterialButtonStyle->ButtonUnpressedOutlineColor)
58     Вызывает DynamicMaterial.Get()->SetScalarParameterValue(FName("LocalWidth"), AllottedGeometry.GetLocalSize().X)
59     Вызывает DynamicMaterial.Get()->SetScalarParameterValue(FName("LocalHeigth"), AllottedGeometry.GetLocalSize().Y)
61     Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
62     Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
64     Объявляет — const FLinearColor FinalColorAndOpacity(InWidgetStyle.GetColorAndOpacityTint());
66     Объявляет — const float AllotedWidth = AllottedGeometry.GetLocalSize().X;
67     Объявляет — const float AllotedHeight = AllottedGeometry.GetLocalSize().Y;
69     Объявляет — const float ButtonRadius = FMath::Min(AllotedWidth, AllotedHeight) * 0.5f;
70     Объявляет — const FVector2D ButtonMidPoint(AllottedGeometry.GetLocalSize() * 0.5f);
71     Объявляет — const FVector2D ButtonDiameter(ButtonRadius * 2);
73     Объявляет — FSlateBrush Brush;
74     Вызывает Brush.SetResourceObject(DynamicMaterial.Get())
75     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(ButtonDiameter , FSlateLayoutTransform(ButtonMidPoint-ButtonRadius)),&Brush, DrawEffects, FinalColorAndOpacity)
77   Иначе
79     Если (AudioMaterialButtonStyle)
81       Записывает в DynamicMaterial значение AudioMaterialButtonStyle->CreateDynamicMaterial(Owner.Get())
86 Возвращает LayerId
```

<a id="sym-595600"></a>

## SAudioMaterialButton::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialButton.cpp, строка 89 · function

```
FVector2D SAudioMaterialButton::ComputeDesiredSize(float) const
```

AST · строки 89–102

```
91 Если (DesiredSizeOverride.Get().IsSet())
93   Возвращает DesiredSizeOverride.Get().GetValue()
96 Если (AudioMaterialButtonStyle)
98   Возвращает FVector2D(AudioMaterialButtonStyle->DesiredSize)
101 Возвращает FVector2D::ZeroVector
```

<a id="sym-595601"></a>

## SAudioMaterialButton::OnMouseButtonDown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialButton.cpp, строка 104 · function

```
FReply SAudioMaterialButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 104–115

```
106 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton))
108   Вызывает OnMouseCaptureBegin.ExecuteIfBound()
109   Вызывает CommitNewState(!bIsPressedAttribute.Get())
110   Объявляет — FReply Reply = FReply::Handled().CaptureMouse(SharedThis(this));
111   Возвращает Reply
114 Возвращает FReply::Unhandled()
```

<a id="sym-595602"></a>

## SAudioMaterialButton::OnMouseButtonUp

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialButton.cpp, строка 117 · function

```
FReply SAudioMaterialButton::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 117–125

```
119 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && this->HasMouseCapture())
121   Возвращает FReply::Handled().ReleaseMouseCapture()
124 Возвращает FReply::Unhandled()
```

<a id="sym-595603"></a>

## SAudioMaterialButton::OnMouseCaptureLost

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialButton.cpp, строка 127 · function

```
void SAudioMaterialButton::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 127–131

```
129 Вызывает OnMouseCaptureEnd.ExecuteIfBound()
130 Вызывает SLeafWidget::OnMouseCaptureLost(CaptureLostEvent)
```

<a id="sym-595604"></a>

## SAudioMaterialButton::CommitNewState

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialButton.cpp, строка 133 · function

```
void SAudioMaterialButton::CommitNewState(bool InPressedState)
```

AST · строки 133–144

```
135 Если (bIsPressedAttribute.Get() != InPressedState)
137   Если (!bIsPressedAttribute.IsBound())
139     Вызывает bIsPressedAttribute.Set(InPressedState)
141   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
142   Вызывает OnBooleanValueChanged.ExecuteIfBound(InPressedState)
```

<a id="sym-595605"></a>

## SAudioMaterialEnvelope::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialEnvelope.cpp, строка 13 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SAudioMaterialEnvelope::Construct(const FArguments & InArgs)
```

AST · строки 13–20

```
15 Записывает в Owner значение InArgs._Owner
16 Записывает в EnvelopeSettings значение InArgs._EnvelopeSettings
17 Записывает в AudioMaterialEnvelopeStyle значение InArgs._AudioMaterialEnvelopeStyle
19 Вызывает ApplyNewMaterial()
```

<a id="sym-595606"></a>

## SAudioMaterialEnvelope::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialEnvelope.cpp, строка 24 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION int32 SAudioMaterialEnvelope::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 24–71

```
26 Если (AudioMaterialEnvelopeStyle && EnvelopeSettings)
28   Если (DynamicMaterial.IsValid())
30     Вызывает DynamicMaterial->SetScalarParameterValue(FName("A_Curve"), EnvelopeSettings->AttackCurve)
31     Вызывает DynamicMaterial->SetScalarParameterValue(FName("A_Int"), EnvelopeSettings->AttackValue)
32     Вызывает DynamicMaterial->SetScalarParameterValue(FName("A_Time"), EnvelopeSettings->AttackTime)
34     Вызывает DynamicMaterial->SetScalarParameterValue(FName("D_Curve"), EnvelopeSettings->DecayCurve)
35     Вызывает DynamicMaterial->SetScalarParameterValue(FName("D_Time"), EnvelopeSettings->DecayTime)
37     Если (EnvelopeSettings->EnvelopeType == EAudioMaterialEnvelopeType::ADSR)
39       Вызывает DynamicMaterial->SetScalarParameterValue(FName("R_Curve"), EnvelopeSettings->ReleaseCurve)
40       Вызывает DynamicMaterial->SetScalarParameterValue(FName("R_Time"), EnvelopeSettings->ReleaseTime)
42       Вызывает DynamicMaterial->SetScalarParameterValue(FName("S_Int"), EnvelopeSettings->SustainValue)
45     Вызывает DynamicMaterial->SetVectorParameterValue(FName("MainColor"), AudioMaterialEnvelopeStyle->CurveColor)
46     Вызывает DynamicMaterial->SetVectorParameterValue(FName("BoxBG"), AudioMaterialEnvelopeStyle->BackgroundColor)
47     Вызывает DynamicMaterial->SetVectorParameterValue(FName("BoxOutline"), AudioMaterialEnvelopeStyle->OutlineColor)
49     Вызывает DynamicMaterial->SetScalarParameterValue(FName("LocalWidth"), AllottedGeometry.GetLocalSize().X)
50     Вызывает DynamicMaterial->SetScalarParameterValue(FName("LocalHeigth"), AllottedGeometry.GetLocalSize().Y)
52     Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
53     Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
55     Объявляет — const FLinearColor FinalColorAndOpacity(InWidgetStyle.GetColorAndOpacityTint());
57     Объявляет — FSlateBrush Brush;
58     Вызывает Brush.SetResourceObject(DynamicMaterial.Get())
59     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), &Brush, DrawEffects, FinalColorAndOpacity)
61   Иначе
63     Если (AudioMaterialEnvelopeStyle)
65       Записывает в DynamicMaterial значение AudioMaterialEnvelopeStyle->CreateDynamicMaterial(Owner.Get())
70 Возвращает LayerId
```

<a id="sym-595607"></a>

## SAudioMaterialEnvelope::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialEnvelope.cpp, строка 73 · function

```
FVector2D SAudioMaterialEnvelope::ComputeDesiredSize(float) const
```

AST · строки 73–81

```
75 Если (AudioMaterialEnvelopeStyle)
77   Возвращает FVector2D(AudioMaterialEnvelopeStyle->DesiredSize)
80 Возвращает FVector2D::ZeroVector
```

<a id="sym-595608"></a>

## SAudioMaterialEnvelope::ApplyNewMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialEnvelope.cpp, строка 83 · function

```
UMaterialInstanceDynamic * SAudioMaterialEnvelope::ApplyNewMaterial()
```

AST · строки 83–91

```
85 Если (AudioMaterialEnvelopeStyle)
87   Записывает в DynamicMaterial значение AudioMaterialEnvelopeStyle->CreateDynamicMaterial(Owner.Get())
90 Возвращает DynamicMaterial.Get()
```

<a id="sym-595609"></a>

## SAudioMaterialKnob::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 11 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SAudioMaterialKnob::Construct(const FArguments & InArgs)
```

AST · строки 11–35

```
13 Записывает в Owner значение InArgs._Owner
15 Записывает в TuneSpeed значение InArgs._TuneSpeed
16 Записывает в FineTuneSpeed значение InArgs._FineTuneSpeed
17 Записывает в bIsFocusable значение InArgs._IsFocusable
18 Записывает в bLocked значение InArgs._Locked
19 Записывает в bMouseUsesStep значение InArgs._MouseUsesStep
20 Записывает в StepSize значение InArgs._StepSize
22 Записывает в AudioMaterialKnobStyle значение InArgs._AudioMaterialKnobStyle
24 Записывает в OnValueChanged значение InArgs._OnFloatValueChanged
25 Записывает в OnValueCommitted значение InArgs._OnValueCommitted
26 Записывает в OnMouseCaptureBegin значение InArgs._OnMouseCaptureBegin
27 Записывает в OnMouseCaptureEnd значение InArgs._OnMouseCaptureEnd
29 Вызывает ApplyNewMaterial()
31 Если (InArgs._Value.IsSet())
33   Вызывает CommitValue(InArgs._Value.Get())
```

<a id="sym-595610"></a>

## SAudioMaterialKnob::SetValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 38 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SAudioMaterialKnob::SetValue(const TAttribute<float> & InValueAttribute)
```

Передаёт управление SetAttribute с аргументами ValueAttribute, InValueAttribute, EInvalidateWidgetReason::Paint. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает SetAttribute(ValueAttribute, InValueAttribute, EInvalidateWidgetReason::Paint)
```

<a id="sym-595611"></a>

## SAudioMaterialKnob::SetTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 43 · function

```
void SAudioMaterialKnob::SetTuneSpeed(const float InTurnSpeed)
```

Передаёт управление TuneSpeed.Set с аргументами InTurnSpeed. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает TuneSpeed.Set(InTurnSpeed)
```

<a id="sym-595612"></a>

## SAudioMaterialKnob::SetFineTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 48 · function

```
void SAudioMaterialKnob::SetFineTuneSpeed(const float InFineTuneTurnSpeed)
```

Передаёт управление FineTuneSpeed.Set с аргументами InFineTuneTurnSpeed. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает FineTuneSpeed.Set(InFineTuneTurnSpeed)
```

<a id="sym-595613"></a>

## SAudioMaterialKnob::SetLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 53 · function

```
void SAudioMaterialKnob::SetLocked(const bool InLocked)
```

Передаёт управление bLocked.Set с аргументами InLocked. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает bLocked.Set(InLocked)
```

<a id="sym-595614"></a>

## SAudioMaterialKnob::SetMouseUsesStep

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 58 · function

```
void SAudioMaterialKnob::SetMouseUsesStep(const bool InUsesStep)
```

Передаёт управление bMouseUsesStep.Set с аргументами InUsesStep. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает bMouseUsesStep.Set(InUsesStep)
```

<a id="sym-595615"></a>

## SAudioMaterialKnob::SetStepSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 63 · function

```
void SAudioMaterialKnob::SetStepSize(const float InStepSize)
```

Передаёт управление StepSize.Set с аргументами InStepSize. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает StepSize.Set(InStepSize)
```

<a id="sym-595616"></a>

## SAudioMaterialKnob::IsLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 68 · function

```
bool SAudioMaterialKnob::IsLocked() const
```

Возвращает результат bLocked.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает bLocked.Get()
```

<a id="sym-595617"></a>

## SAudioMaterialKnob::ApplyNewMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 73 · function

```
UMaterialInstanceDynamic * SAudioMaterialKnob::ApplyNewMaterial()
```

AST · строки 73–81

```
75 Если (AudioMaterialKnobStyle)
77   Записывает в DynamicMaterial значение AudioMaterialKnobStyle->CreateDynamicMaterial(Owner.Get())
80 Возвращает DynamicMaterial.Get()
```

<a id="sym-595618"></a>

## SAudioMaterialKnob::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 82 · function

```
const float SAudioMaterialKnob::GetOutputValue(const float InSliderValue)
```

Возвращает результат FMath::GetMappedRangeValueClamped с аргументами NormalizedLinearSliderRange, OutputRange, InSliderValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает FMath::GetMappedRangeValueClamped(NormalizedLinearSliderRange, OutputRange, InSliderValue)
```

<a id="sym-595619"></a>

## SAudioMaterialKnob::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 87 · function

```
const float SAudioMaterialKnob::GetSliderValue(const float OutputValue)
```

Возвращает результат FMath::GetMappedRangeValueClamped с аргументами OutputRange, NormalizedLinearSliderRange, OutputValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает FMath::GetMappedRangeValueClamped(OutputRange, NormalizedLinearSliderRange, OutputValue)
```

<a id="sym-595620"></a>

## SAudioMaterialKnob::SetOutputRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 92 · function

```
void SAudioMaterialKnob::SetOutputRange(const FVector2D Range)
```

AST · строки 92–102

```
94 Записывает в OutputRange значение Range
96 Записывает в OutputRange.X значение FMath::Min(Range.X, Range.Y)
98 Объявляет — const float OutputValue = GetOutputValue(ValueAttribute.Get());
99 Объявляет — const float ClampedOutputValue = FMath::Clamp(OutputValue, OutputRange.X, OutputRange.Y);
100 Объявляет — const float ClampedSliderValue = GetSliderValue(ClampedOutputValue);
101 Вызывает ValueAttribute.Set(ClampedSliderValue)
```

<a id="sym-595621"></a>

## SAudioMaterialKnob::SetDesiredSizeOverride

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 104 · function

```
void SAudioMaterialKnob::SetDesiredSizeOverride(const FVector2D Size)
```

AST · строки 104–107

```
106 Вызывает SetAttribute(DesiredSizeOverride, TAttribute<TOptional<FVector2D>>(Size), EInvalidateWidgetReason::Layout)
```

<a id="sym-595622"></a>

## SAudioMaterialKnob::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 109 · function

```
int32 SAudioMaterialKnob::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 109–162

```
111 Если (AudioMaterialKnobStyle)
113   Если (DynamicMaterial.IsValid())
115     Объявляет — const float KnobPercent = ValueAttribute.Get();
117     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("Color_2"), AudioMaterialKnobStyle->KnobAccentColor)
118     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("Color_1"), AudioMaterialKnobStyle->KnobMainColor)
120     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("BarColor"), AudioMaterialKnobStyle->KnobBarColor)
121     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("BarShadowColor"), AudioMaterialKnobStyle->KnobBarShadowColor)
122     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("Led_Max"), AudioMaterialKnobStyle->KnobBarFillMaxColor)
123     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("Led_Med"), AudioMaterialKnobStyle->KnobBarFillMidColor)
124     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("LED_Min"), AudioMaterialKnobStyle->KnobBarFillMinColor)
125     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("DotColor"), AudioMaterialKnobStyle->KnobIndicatorDotColor)
126     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("LedTint"), AudioMaterialKnobStyle->KnobBarFillTintColor)
127     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("EdgeFillColor"), AudioMaterialKnobStyle->KnobEdgeFillColor)
128     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("ShadowColor"), AudioMaterialKnobStyle->KnobShadowColor)
129     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("SmoothBevelColor"), AudioMaterialKnobStyle->KnobSmoothBevelColor)
131     Вызывает DynamicMaterial.Get()->SetScalarParameterValue(FName("VALUE"), FMath::Clamp(KnobPercent, 0.f, 1.f))
133     Вызывает DynamicMaterial.Get()->SetScalarParameterValue(FName("LocalWidth"), AllottedGeometry.GetLocalSize().X)
134     Вызывает DynamicMaterial.Get()->SetScalarParameterValue(FName("LocalHeigth"), AllottedGeometry.GetLocalSize().Y)
136     Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
137     Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
139     Объявляет — const FLinearColor FinalColorAndOpacity(InWidgetStyle.GetColorAndOpacityTint());
141     Объявляет — const float AllottedWidth = AllottedGeometry.GetLocalSize().X;
142     Объявляет — const float AllottedHeight = AllottedGeometry.GetLocalSize().Y;
144     Объявляет — const float SliderRadius = FMath::Min(AllottedWidth, AllottedHeight) * 0.5f;
145     Объявляет — const FVector2D SliderMidPoint(AllottedGeometry.GetLocalSize() * 0.5f);
146     Объявляет — const FVector2D SliderDiameter(SliderRadius * 2);
148     Объявляет — FSlateBrush Brush;
149     Вызывает Brush.SetResourceObject(DynamicMaterial.Get())
150     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(SliderDiameter, FSlateLayoutTransform(SliderMidPoint-SliderRadius)), &Brush, DrawEffects, FinalColorAndOpacity)
152   Иначе
154     Если (AudioMaterialKnobStyle)
156       Записывает в DynamicMaterial значение AudioMaterialKnobStyle->CreateDynamicMaterial(Owner.Get())
161 Возвращает LayerId
```

<a id="sym-595623"></a>

## SAudioMaterialKnob::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 164 · function

```
FVector2D SAudioMaterialKnob::ComputeDesiredSize(float) const
```

AST · строки 164–177

```
166 Если (DesiredSizeOverride.Get().IsSet())
168   Возвращает DesiredSizeOverride.Get().GetValue()
171 Если (AudioMaterialKnobStyle)
173   Возвращает FVector2D(AudioMaterialKnobStyle->DesiredSize)
176 Возвращает FVector2D::ZeroVector
```

<a id="sym-595624"></a>

## SAudioMaterialKnob::OnMouseMove

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 179 · function

```
FReply SAudioMaterialKnob::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 179–203

```
181 Если (this->HasMouseCapture() && !IsLocked())
183   Вызывает SetCursor(EMouseCursor::GrabHandClosed)
185   Объявляет — int32 CurrentYValue = MouseEvent.GetLastScreenSpacePosition().Y;
186   Объявляет — const float Speed = bIsFineTune ? FineTuneSpeed.Get() : TuneSpeed.Get();
188   Объявляет — float ValueDelta = (float)(MouseDownPosition.Y - CurrentYValue) / PixelDelta * Speed;
189   Объявляет — float NewValue = FMath::Clamp(MouseDownValue + ValueDelta, 0.0f, 1.0f);
191   Если (bMouseUsesStep.Get())
193     Объявляет — const float SteppedValue = FMath::RoundToInt(NewValue / StepSize.Get()) * StepSize.Get();
194     Записывает в NewValue значение SteppedValue
197   Вызывает CommitValue(NewValue)
199   Возвращает FReply::Handled()
202 Возвращает FReply::Unhandled()
```

<a id="sym-595625"></a>

## SAudioMaterialKnob::OnMouseButtonDown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 205 · function

```
FReply SAudioMaterialKnob::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 205–220

```
207 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && !IsLocked())
209   Записывает в CachedCursor значение GetCursor().Get(EMouseCursor::Default)
211   Записывает в MouseDownPosition значение MouseEvent.GetScreenSpacePosition()
212   Записывает в MouseDownValue значение ValueAttribute.Get()
213   Вызывает OnMouseCaptureBegin.ExecuteIfBound()
215   Объявляет — FReply Reply = FReply::Handled().CaptureMouse(SharedThis(this));
216   Возвращает Reply
219 Возвращает FReply::Unhandled()
```

<a id="sym-595626"></a>

## SAudioMaterialKnob::OnMouseButtonUp

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 222 · function

```
FReply SAudioMaterialKnob::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 222–230

```
224 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && this->HasMouseCapture())
226   Возвращает FReply::Handled().ReleaseMouseCapture()
229 Возвращает FReply::Unhandled()
```

<a id="sym-595627"></a>

## SAudioMaterialKnob::OnMouseCaptureLost

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 232 · function

```
void SAudioMaterialKnob::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 232–238

```
234 Вызывает SetCursor(CachedCursor)
235 Вызывает OnValueCommitted.ExecuteIfBound(ValueAttribute.Get())
236 Вызывает OnMouseCaptureEnd.ExecuteIfBound()
237 Вызывает SLeafWidget::OnMouseCaptureLost(CaptureLostEvent)
```

<a id="sym-595628"></a>

## SAudioMaterialKnob::OnKeyDown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 240 · function

```
FReply SAudioMaterialKnob::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 240–250

```
242 Если (InKeyEvent.GetKey() == EKeys::LeftShift)
244   Записывает в MouseDownPosition значение FSlateApplication::Get().GetCursorPos()
245   Записывает в MouseDownValue значение ValueAttribute.Get()
246   Записывает в bIsFineTune значение true
249 Возвращает FReply::Unhandled()
```

<a id="sym-595629"></a>

## SAudioMaterialKnob::OnKeyUp

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 252 · function

```
FReply SAudioMaterialKnob::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 252–259

```
254 Записывает в bIsFineTune значение false
255 Записывает в MouseDownPosition значение FSlateApplication::Get().GetCursorPos()
256 Записывает в MouseDownValue значение ValueAttribute.Get()
258 Возвращает FReply::Unhandled()
```

<a id="sym-595630"></a>

## SAudioMaterialKnob::SupportsKeyboardFocus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 261 · function

```
bool SAudioMaterialKnob::SupportsKeyboardFocus() const
```

Возвращает результат bIsFocusable.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–264

```
263 Возвращает bIsFocusable.Get()
```

<a id="sym-595631"></a>

## SAudioMaterialKnob::IsInteractable

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 266 · function

```
bool SAudioMaterialKnob::IsInteractable() const
```

AST · строки 266–269

```
268 Возвращает IsEnabled() && !IsLocked() && SupportsKeyboardFocus()
268 Операция — ;
```

<a id="sym-595632"></a>

## SAudioMaterialKnob::CommitValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialKnob.cpp, строка 271 · function

```
void SAudioMaterialKnob::CommitValue(float NewValue)
```

AST · строки 271–286

```
273 Объявляет — const float OldValue = ValueAttribute.Get();
274 Объявляет — float Val = FMath::Clamp(NewValue, 0.f, 1.f);
276 Если (NewValue != OldValue)
278   Если (!ValueAttribute.IsBound())
280     Вызывает ValueAttribute.Set(Val)
283   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
284   Вызывает OnValueChanged.ExecuteIfBound(Val)
```

<a id="sym-595633"></a>

## SAudioMaterialLabeledKnob::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 12 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SAudioMaterialLabeledKnob::Construct(const FArguments & InArgs)
```

AST · строки 12–107

```
14 Записывает в Style значение InArgs._Style
16 Записывает в Owner значение InArgs._Owner
17 Записывает в AudioUnitsValueType значение InArgs._AudioUnitsValueType
19 Записывает в OnValueChanged значение InArgs._OnValueChanged
20 Записывает в OnMouseCaptureEnd значение InArgs._OnMouseCaptureEnd
21 Записывает в OnMouseCaptureBegin значение InArgs._OnMouseCaptureBegin
23 Если (InArgs._Value.IsSet())
25   Записывает в ValueAttribute значение InArgs._Value
29 Вызывает SAssignNew(Label, SAudioTextBox) .Style(&Style->TextBoxStyle) .OnValueTextCommitted_Lambda([this](const FText& Text, ETextCommit::Type CommitType) { const float OutputValue = FCString::Atof(*Text.ToString()); const float NewSliderValue = GetSliderValueForText(OutputValue); if (!FMath::IsNearlyEqual(NewSliderValue, ValueAttribute.Get())) { ValueAttribute.Set(NewSliderValue); Knob->SetValue(NewSliderValue); OnValueChanged.ExecuteIfBound(NewSliderValue); OnMouseCaptureEnd.ExecuteIfBound(); OnValueTextCommitted.ExecuteIfBound(NewSliderValue); } })
46 Вызывает SAssignNew(Knob, SAudioMaterialKnob) .Value(ValueAttribute) .Owner(InArgs._Owner) .AudioMaterialKnobStyle(Style) .OnFloatValueChanged_Lambda([this](float Value) { ValueAttribute.Set(Value); OnValueChanged.ExecuteIfBound(Value); const float OutputValue = GetOutputValueForText(Value); Label->SetValueText(OutputValue); }) .OnMouseCaptureBegin(OnMouseCaptureBegin) .OnMouseCaptureEnd(OnMouseCaptureEnd)
61 Операция — SAssignNew(VerticalLayotWidget, SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ Knob.ToSharedRef() ] + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Top) .AutoHeight() [ Label.ToSharedRef() ]
77 Выбор ветви — switch (AudioUnitsValueType.Get())
79   Ветка EAudioUnitsValueType::Linear
80     Если (Label.IsValid())
82       Записывает в AudioUnitProcessor значение MakeShared<FAudioUnitProcessor>()
83       Вызывает Label.Get()->SetShowUnitsText(false)
85     Выходит из ближайшего цикла или switch — break;
86   Ветка EAudioUnitsValueType::Frequency
87     Записывает в AudioUnitProcessor значение MakeShared<FFrequencyProcessor>()
88     Выходит из ближайшего цикла или switch — break;
89   Ветка EAudioUnitsValueType::Volume
90     Записывает в AudioUnitProcessor значение MakeShared<FVolumeProcessor>(InArgs._bUseLinearOutput)
91     Выходит из ближайшего цикла или switch — break;
94 Если (AudioUnitProcessor.IsValid())
96   Вызывает SetOutputRange(AudioUnitProcessor->GetDefaultOutputRange())
97   Если (Label.IsValid())
99     Вызывает Label.Get()->SetUnitsText(AudioUnitProcessor->GetUnitsText())
103 Операция — ChildSlot [ VerticalLayotWidget.ToSharedRef() ]
```

<a id="sym-595634"></a>

## SAudioMaterialLabeledKnob::Construct::__anon879307040102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 32 · function

```
SAudioMaterialLabeledKnob::Construct::__anon879307040102(const FText& Text, ETextCommit::Type CommitType)
```

Лямбда AST · строки 32–43

```
31 Захват лямбды — [this]
33 Объявляет — const float OutputValue = FCString::Atof(*Text.ToString());
34 Объявляет — const float NewSliderValue = GetSliderValueForText(OutputValue);
35 Если (!FMath::IsNearlyEqual(NewSliderValue, ValueAttribute.Get()))
37   Вызывает ValueAttribute.Set(NewSliderValue)
38   Вызывает Knob->SetValue(NewSliderValue)
39   Вызывает OnValueChanged.ExecuteIfBound(NewSliderValue)
40   Вызывает OnMouseCaptureEnd.ExecuteIfBound()
41   Вызывает OnValueTextCommitted.ExecuteIfBound(NewSliderValue)
```

<a id="sym-595635"></a>

## SAudioMaterialLabeledKnob::Construct::__anon879307040202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 51 · function

```
SAudioMaterialLabeledKnob::Construct::__anon879307040202(float Value)
```

Лямбда AST · строки 51–56

```
50 Захват лямбды — [this]
52 Вызывает ValueAttribute.Set(Value)
53 Вызывает OnValueChanged.ExecuteIfBound(Value)
54 Объявляет — const float OutputValue = GetOutputValueForText(Value);
55 Вызывает Label->SetValueText(OutputValue)
```

<a id="sym-595636"></a>

## SAudioMaterialLabeledKnob::SetValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 110 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SAudioMaterialLabeledKnob::SetValue(float InValue)
```

AST · строки 110–116

```
112 Вызывает ValueAttribute.Set(InValue)
113 Объявляет — const float OutputValueForText = GetOutputValueForText(InValue);
114 Вызывает Label->SetValueText(OutputValueForText)
115 Вызывает Knob->SetValue(InValue)
```

<a id="sym-595637"></a>

## SAudioMaterialLabeledKnob::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 118 · function

```
const float SAudioMaterialLabeledKnob::GetOutputValue(const float InSliderValue)
```

AST · строки 118–121

```
120 Возвращает AudioUnitProcessor.IsValid() ? AudioUnitProcessor->GetOutputValue(OutputRange, InSliderValue) : 0.0f
```

<a id="sym-595638"></a>

## SAudioMaterialLabeledKnob::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 123 · function

```
const float SAudioMaterialLabeledKnob::GetSliderValue(const float OutputValue)
```

AST · строки 123–126

```
125 Возвращает AudioUnitProcessor.IsValid() ? AudioUnitProcessor->GetSliderValue(OutputRange, OutputValue) : 0.0f
```

<a id="sym-595639"></a>

## SAudioMaterialLabeledKnob::GetOutputValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 128 · function

```
const float SAudioMaterialLabeledKnob::GetOutputValueForText(const float InSliderValue)
```

AST · строки 128–131

```
130 Возвращает AudioUnitProcessor.IsValid() ? AudioUnitProcessor->GetOutputValueForText(OutputRange, InSliderValue) : 0.0f
```

<a id="sym-595640"></a>

## SAudioMaterialLabeledKnob::GetSliderValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 133 · function

```
const float SAudioMaterialLabeledKnob::GetSliderValueForText(const float OutputValue)
```

AST · строки 133–136

```
135 Возвращает AudioUnitProcessor.IsValid() ? AudioUnitProcessor->GetSliderValueForText(OutputRange, OutputValue) : 0.0f
```

<a id="sym-595641"></a>

## SAudioMaterialLabeledKnob::SetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 138 · function

```
void SAudioMaterialLabeledKnob::SetSliderValue(float InSliderValue)
```

Передаёт управление SetValue с аргументами InSliderValue. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает SetValue(InSliderValue)
```

<a id="sym-595642"></a>

## SAudioMaterialLabeledKnob::SetOutputRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 143 · function

```
void SAudioMaterialLabeledKnob::SetOutputRange(const FVector2D InRange)
```

AST · строки 143–158

```
146 Объявляет — FVector2D Range = AudioUnitProcessor.IsValid() ? AudioUnitProcessor->GetOutputRange(InRange) : InRange;
147 Записывает в OutputRange значение Range
150 Записывает в OutputRange.X значение FMath::Min(Range.X, Range.Y)
152 Объявляет — const float OutputValue = GetOutputValue(ValueAttribute.Get());
153 Объявляет — const float ClampedOutputValue = FMath::Clamp(OutputValue, OutputRange.X, OutputRange.Y);
154 Объявляет — const float ClampedSliderValue = GetSliderValue(ClampedOutputValue);
155 Вызывает SetSliderValue(ClampedSliderValue)
157 Вызывает Label->UpdateValueTextWidth(OutputRange)
```

<a id="sym-595643"></a>

## SAudioMaterialLabeledKnob::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 160 · function

```
FVector2D SAudioMaterialLabeledKnob::ComputeDesiredSize(float) const
```

AST · строки 160–173

```
162 Если (DesiredSizeOverride.Get().IsSet())
164   Возвращает DesiredSizeOverride.Get().GetValue()
167 Если (Style)
169   Возвращает FVector2D(Style->DesiredSize)
172 Возвращает FVector2D::ZeroVector
```

<a id="sym-595644"></a>

## SAudioMaterialLabeledKnob::SetDesiredSizeOverride

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 175 · function

```
void SAudioMaterialLabeledKnob::SetDesiredSizeOverride(const FVector2D Size)
```

AST · строки 175–178

```
177 Вызывает SetAttribute(DesiredSizeOverride, TAttribute<TOptional<FVector2D>>(Size), EInvalidateWidgetReason::Layout)
```

<a id="sym-595645"></a>

## SAudioMaterialLabeledKnob::SetLabelBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 180 · function

```
void SAudioMaterialLabeledKnob::SetLabelBackgroundColor(FSlateColor InColor)
```

Передаёт управление Label->SetLabelBackgroundColor с аргументами InColor. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает Label->SetLabelBackgroundColor(InColor)
```

<a id="sym-595646"></a>

## SAudioMaterialLabeledKnob::SetUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 185 · function

```
void SAudioMaterialLabeledKnob::SetUnitsText(const FText Units)
```

Передаёт управление Label->SetUnitsText с аргументами Units. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает Label->SetUnitsText(Units)
```

<a id="sym-595647"></a>

## SAudioMaterialLabeledKnob::SetUnitsTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 190 · function

```
void SAudioMaterialLabeledKnob::SetUnitsTextReadOnly(const bool bIsReadOnly)
```

Передаёт управление Label->SetUnitsTextReadOnly с аргументами bIsReadOnly. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает Label->SetUnitsTextReadOnly(bIsReadOnly)
```

<a id="sym-595648"></a>

## SAudioMaterialLabeledKnob::SetShowUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledKnob.cpp, строка 195 · function

```
void SAudioMaterialLabeledKnob::SetShowUnitsText(const bool bShowUnitsText)
```

Передаёт управление Label->SetShowUnitsText с аргументами bShowUnitsText. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает Label->SetShowUnitsText(bShowUnitsText)
```

<a id="sym-595649"></a>

## SAudioMaterialLabeledSlider::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 9 · function

```
void SAudioMaterialLabeledSlider::Construct(const SAudioMaterialLabeledSlider::FArguments & InArgs)
```

AST · строки 9–88

```
11 Записывает в Style значение InArgs._Style
12 Записывает в OnValueChanged значение InArgs._OnValueChanged
13 Записывает в OnValueCommitted значение InArgs._OnValueCommitted
14 Записывает в Orientation значение InArgs._Orientation
15 Записывает в AudioUnitsValueType значение InArgs._AudioUnitsValueType
16 Записывает в DesiredSizeOverride значение InArgs._DesiredSizeOverride
18 Если (InArgs._SliderValue.IsSet())
20   Записывает в SliderValueAttribute значение InArgs._SliderValue
24 Вызывает SAssignNew(Label, SAudioTextBox) .Style(&Style->TextBoxStyle) .OnValueTextCommitted_Lambda([this](const FText& Text, ETextCommit::Type CommitType) { const float OutputValue = FCString::Atof(*Text.ToString()); const float NewSliderValue = GetSliderValueForText(OutputValue); if (!FMath::IsNearlyEqual(NewSliderValue, SliderValueAttribute.Get())) { SliderValueAttribute.Set(NewSliderValue); Slider->SetValue(NewSliderValue); OnValueChanged.ExecuteIfBound(NewSliderValue); OnValueCommitted.ExecuteIfBound(NewSliderValue); } })
40 Вызывает SAssignNew(Slider, SAudioMaterialSlider) .ValueAttribute(SliderValueAttribute.Get()) .Owner(InArgs._Owner) .AudioMaterialSliderStyle(Style) .Orientation(Orientation.Get()) .OnValueChanged_Lambda([this](float Value) { SliderValueAttribute.Set(Value); OnValueChanged.ExecuteIfBound(Value); const float OutputValue = GetOutputValueForText(Value); Label->SetValueText(OutputValue); }) .OnValueCommitted_Lambda([this](float Value) { OnValueCommitted.ExecuteIfBound(SliderValueAttribute.Get()); })
58 Выбор ветви — switch (AudioUnitsValueType.Get())
60   Ветка EAudioUnitsValueType::Linear
61     Если (Label.IsValid())
63       Записывает в AudioUnitProcessor значение MakeShared<FAudioUnitProcessor>()
64       Вызывает Label.Get()->SetShowUnitsText(false)
66     Выходит из ближайшего цикла или switch — break;
67   Ветка EAudioUnitsValueType::Frequency
68     Записывает в AudioUnitProcessor значение MakeShared<FFrequencyProcessor>()
69     Выходит из ближайшего цикла или switch — break;
70   Ветка EAudioUnitsValueType::Volume
71     Записывает в AudioUnitProcessor значение MakeShared<FVolumeProcessor>(InArgs._bUseLinearOutput)
72     Выходит из ближайшего цикла или switch — break;
75 Если (AudioUnitProcessor.IsValid())
77   Вызывает SetOutputRange(AudioUnitProcessor->GetDefaultOutputRange())
78   Если (Label.IsValid())
80     Вызывает Label.Get()->SetUnitsText(AudioUnitProcessor->GetUnitsText())
84 Операция — ChildSlot [ CreateWidgetLayout() ]
```

<a id="sym-595650"></a>

## SAudioMaterialLabeledSlider::Construct::__anon816ccbfd0102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 27 · function

```
SAudioMaterialLabeledSlider::Construct::__anon816ccbfd0102(const FText& Text, ETextCommit::Type CommitType)
```

Лямбда AST · строки 27–37

```
26 Захват лямбды — [this]
28 Объявляет — const float OutputValue = FCString::Atof(*Text.ToString());
29 Объявляет — const float NewSliderValue = GetSliderValueForText(OutputValue);
30 Если (!FMath::IsNearlyEqual(NewSliderValue, SliderValueAttribute.Get()))
32   Вызывает SliderValueAttribute.Set(NewSliderValue)
33   Вызывает Slider->SetValue(NewSliderValue)
34   Вызывает OnValueChanged.ExecuteIfBound(NewSliderValue)
35   Вызывает OnValueCommitted.ExecuteIfBound(NewSliderValue)
```

<a id="sym-595651"></a>

## SAudioMaterialLabeledSlider::Construct::__anon816ccbfd0202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 46 · function

```
SAudioMaterialLabeledSlider::Construct::__anon816ccbfd0202(float Value)
```

Лямбда AST · строки 46–51

```
45 Захват лямбды — [this]
47 Вызывает SliderValueAttribute.Set(Value)
48 Вызывает OnValueChanged.ExecuteIfBound(Value)
49 Объявляет — const float OutputValue = GetOutputValueForText(Value);
50 Вызывает Label->SetValueText(OutputValue)
```

<a id="sym-595652"></a>

## SAudioMaterialLabeledSlider::Construct::__anon816ccbfd0302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 53 · function

```
SAudioMaterialLabeledSlider::Construct::__anon816ccbfd0302(float Value)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [this]
54 Вызывает OnValueCommitted.ExecuteIfBound(SliderValueAttribute.Get())
```

<a id="sym-595653"></a>

## SAudioMaterialLabeledSlider::SetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 90 · function

```
void SAudioMaterialLabeledSlider::SetSliderValue(float InSliderValue)
```

AST · строки 90–96

```
92 Вызывает SliderValueAttribute.Set(InSliderValue)
93 Объявляет — const float OutputValueForText = GetOutputValueForText(InSliderValue);
94 Вызывает Label->SetValueText(OutputValueForText)
95 Вызывает Slider->SetValue(InSliderValue)
```

<a id="sym-595654"></a>

## SAudioMaterialLabeledSlider::SetOrientation

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 98 · function

```
void SAudioMaterialLabeledSlider::SetOrientation(EOrientation InOrientation)
```

AST · строки 98–103

```
100 Вызывает SetAttribute(Orientation, TAttribute<EOrientation>(InOrientation), EInvalidateWidgetReason::Layout)
101 Вызывает Slider->SetOrientation(InOrientation)
102 Вызывает LayoutWidgetSwitcher->SetActiveWidgetIndex(Orientation.Get())
```

<a id="sym-595655"></a>

## SAudioMaterialLabeledSlider::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 105 · function

```
FVector2D SAudioMaterialLabeledSlider::ComputeDesiredSize(float) const
```

AST · строки 105–120

```
107 Если (DesiredSizeOverride.Get().IsSet())
109   Возвращает DesiredSizeOverride.Get().GetValue()
112 Если (Style && Label.IsValid())
114   Объявляет — const float Width = Orientation.Get() == Orient_Vertical ? Label.Get()->GetDesiredSize().X + 6.f : Style->DesiredSize.Y + Label.Get()->GetDesiredSize().X;
115   Объявляет — const float Heigth = Orientation.Get() == Orient_Vertical ? Style->DesiredSize.Y + Label.Get()->GetDesiredSize().Y + 3.f: Style->DesiredSize.X;
116   Возвращает FVector2D(Width, Heigth)
119 Возвращает FVector2D::ZeroVector
```

<a id="sym-595656"></a>

## SAudioMaterialLabeledSlider::SetDesiredSizeOverride

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 122 · function

```
void SAudioMaterialLabeledSlider::SetDesiredSizeOverride(const FVector2D Size)
```

AST · строки 122–125

```
124 Вызывает SetAttribute(DesiredSizeOverride, TAttribute<TOptional<FVector2D>>(Size), EInvalidateWidgetReason::Layout)
```

<a id="sym-595657"></a>

## SAudioMaterialLabeledSlider::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 127 · function

```
const float SAudioMaterialLabeledSlider::GetOutputValue(const float InSliderValue)
```

AST · строки 127–130

```
129 Возвращает AudioUnitProcessor.IsValid() == true ? AudioUnitProcessor->GetOutputValue(OutputRange, InSliderValue) : 0.0f
```

<a id="sym-595658"></a>

## SAudioMaterialLabeledSlider::GetOutputValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 132 · function

```
const float SAudioMaterialLabeledSlider::GetOutputValueForText(const float InSliderValue)
```

AST · строки 132–135

```
134 Возвращает AudioUnitProcessor.IsValid() == true ? AudioUnitProcessor->GetOutputValueForText(OutputRange, InSliderValue) : 0.0f
```

<a id="sym-595659"></a>

## SAudioMaterialLabeledSlider::GetSliderValueForText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 137 · function

```
const float SAudioMaterialLabeledSlider::GetSliderValueForText(const float OutputValue)
```

AST · строки 137–140

```
139 Возвращает AudioUnitProcessor.IsValid() == true ? AudioUnitProcessor->GetSliderValueForText(OutputRange, OutputValue) : 0.0f
```

<a id="sym-595660"></a>

## SAudioMaterialLabeledSlider::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 142 · function

```
const float SAudioMaterialLabeledSlider::GetSliderValue(const float OutputValue)
```

AST · строки 142–145

```
144 Возвращает AudioUnitProcessor.IsValid() == true ? AudioUnitProcessor->GetSliderValue(OutputRange, OutputValue) : 0.0f
```

<a id="sym-595661"></a>

## SAudioMaterialLabeledSlider::SetOutputRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 147 · function

```
void SAudioMaterialLabeledSlider::SetOutputRange(const FVector2D InRange)
```

AST · строки 147–162

```
150 Объявляет — FVector2D Range = AudioUnitProcessor.IsValid() == true ? AudioUnitProcessor->GetOutputRange(InRange) : InRange;
151 Записывает в OutputRange значение Range
154 Записывает в OutputRange.X значение FMath::Min(Range.X, Range.Y)
156 Объявляет — const float OutputValue = GetOutputValue(SliderValueAttribute.Get());
157 Объявляет — const float ClampedOutputValue = FMath::Clamp(OutputValue, OutputRange.X, OutputRange.Y);
158 Объявляет — const float ClampedSliderValue = GetSliderValue(ClampedOutputValue);
159 Вызывает SetSliderValue(ClampedSliderValue)
161 Вызывает Label->UpdateValueTextWidth(OutputRange)
```

<a id="sym-595662"></a>

## SAudioMaterialLabeledSlider::SetLabelBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 164 · function

```
void SAudioMaterialLabeledSlider::SetLabelBackgroundColor(FSlateColor InColor)
```

AST · строки 164–167

```
166 Вызывает Label->SetLabelBackgroundColor(InColor.GetSpecifiedColor())
```

<a id="sym-595663"></a>

## SAudioMaterialLabeledSlider::SetUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 169 · function

```
void SAudioMaterialLabeledSlider::SetUnitsText(const FText Units)
```

Передаёт управление Label->SetUnitsText с аргументами Units. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает Label->SetUnitsText(Units)
```

<a id="sym-595664"></a>

## SAudioMaterialLabeledSlider::SetUnitsTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 174 · function

```
void SAudioMaterialLabeledSlider::SetUnitsTextReadOnly(const bool bIsReadOnly)
```

Передаёт управление Label->SetUnitsTextReadOnly с аргументами bIsReadOnly. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает Label->SetUnitsTextReadOnly(bIsReadOnly)
```

<a id="sym-595665"></a>

## SAudioMaterialLabeledSlider::SetValueTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 179 · function

```
void SAudioMaterialLabeledSlider::SetValueTextReadOnly(const bool bIsReadOnly)
```

Передаёт управление Label->SetValueTextReadOnly с аргументами bIsReadOnly. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает Label->SetValueTextReadOnly(bIsReadOnly)
```

<a id="sym-595666"></a>

## SAudioMaterialLabeledSlider::SetShowLabelOnlyOnHover

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 184 · function

```
void SAudioMaterialLabeledSlider::SetShowLabelOnlyOnHover(const bool bShowLabelOnlyOnHover)
```

Передаёт управление Label->SetShowLabelOnlyOnHover с аргументами bShowLabelOnlyOnHover. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает Label->SetShowLabelOnlyOnHover(bShowLabelOnlyOnHover)
```

<a id="sym-595667"></a>

## SAudioMaterialLabeledSlider::SetShowUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 189 · function

```
void SAudioMaterialLabeledSlider::SetShowUnitsText(const bool bShowUnitsText)
```

Передаёт управление Label->SetShowUnitsText с аргументами bShowUnitsText. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает Label->SetShowUnitsText(bShowUnitsText)
```

<a id="sym-595668"></a>

## SAudioMaterialLabeledSlider::CreateWidgetLayout

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialLabeledSlider.cpp, строка 194 · function

```
TSharedRef<SWidgetSwitcher> SAudioMaterialLabeledSlider::CreateWidgetLayout()
```

AST · строки 194–270

```
196 Вызывает SAssignNew(LayoutWidgetSwitcher, SWidgetSwitcher)
199 Операция — LayoutWidgetSwitcher->AddSlot(EOrientation::Orient_Horizontal) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SOverlay) + SOverlay::Slot() // SSlider .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(3.0f, 0.0f) [ Slider.ToSharedRef() ] ] // Text Label + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(3.0f, 0.0f, 0.0f, 0.0f) [ Label.ToSharedRef() ] ] ]
233 Операция — LayoutWidgetSwitcher->AddSlot(EOrientation::Orient_Vertical) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) // Text Label + SVerticalBox::Slot() .Padding(0.0f, 0.0f, 0.0f, 3.0f) .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ Label.ToSharedRef() ] + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() // Actual SSlider .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .Padding(0.0f, 3.0f) [ Slider.ToSharedRef() ] ] ] ]
266 Вызывает LayoutWidgetSwitcher->SetActiveWidgetIndex(Orientation.Get())
267 Вызывает SetOrientation(Orientation.Get())
269 Возвращает LayoutWidgetSwitcher.ToSharedRef()
```

<a id="sym-595669"></a>

## SAudioMaterialMeter::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialMeter.cpp, строка 16 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SAudioMaterialMeter::Construct(const FArguments & InArgs)
```

AST · строки 16–25

```
18 Записывает в Owner значение InArgs._Owner
19 Записывает в Orientation значение InArgs._Orientation
21 Записывает в Style значение InArgs._AudioMaterialMeterStyle
22 Записывает в MeterChannelInfoAttribute значение InArgs._MeterChannelInfo
24 Вызывает ApplyNewMaterial()
```

<a id="sym-595670"></a>

## SAudioMaterialMeter::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialMeter.cpp, строка 29 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION int32 SAudioMaterialMeter::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 29–258

```
31 Если (Style && !DynamicMaterials.IsEmpty())
33   Объявляет — const float AllottedWidth = Orientation == Orient_Vertical ? AllottedGeometry.GetLocalSize().X : AllottedGeometry.GetLocalSize().Y;
34   Объявляет — const float AllottedHeight = Orientation == Orient_Vertical ? AllottedGeometry.GetLocalSize().Y : AllottedGeometry.GetLocalSize().X;
36   Объявляет — FGeometry MeterGeometry = AllottedGeometry;
39   Объявляет — float ScaleOffset = 0.0f;
40   Если (Style->bShowScale && Style->bScaleSide)
42     Записывает в ScaleOffset значение GetScaleWidth()
45   Объявляет — TArray<FMeterChannelInfo> ChannelInfos = MeterChannelInfoAttribute.Get();
46   Объявляет — int32 NumChannels = ChannelInfos.Num();
48   Объявляет — const FLinearColor FinalColorAndOpacity(InWidgetStyle.GetColorAndOpacityTint());
51   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
53     Объявляет — TWeakObjectPtr<UMaterialInstanceDynamic> DynamicMaterial = DynamicMaterials[ChannelIndex];
55     Если (DynamicMaterial.IsValid())
57       Вызывает DynamicMaterial->SetVectorParameterValue(FName("A (V3)"), Style->MeterFillMinColor)
58       Вызывает DynamicMaterial->SetVectorParameterValue(FName("B (V3)"), Style->MeterFillMidColor)
59       Вызывает DynamicMaterial->SetVectorParameterValue(FName("C (V3)"), Style->MeterFillMaxColor)
60       Вызывает DynamicMaterial->SetVectorParameterValue(FName("OffColor"), Style->MeterFillBackgroundColor)
61       Вызывает DynamicMaterial->SetVectorParameterValue(FName("DotsOffColor"), Style->MeterFillBackgroundColor)
63       Объявляет — float ChannelMeterValueDb = FMath::GetMappedRangeValueClamped(Style->ValueRangeDb,FVector2D(0.f,1.f), ChannelInfos[ChannelIndex].MeterValue);
64       Вызывает DynamicMaterial->SetScalarParameterValue(FName("VALUE"), ChannelMeterValueDb)
66       Вызывает DynamicMaterial->SetScalarParameterValue(FName("LocalWidth"), AllottedGeometry.GetLocalSize().X)
67       Вызывает DynamicMaterial->SetScalarParameterValue(FName("LocalHeigth"), AllottedGeometry.GetLocalSize().Y)
69       Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
70       Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
72       Объявляет — FSlateBrush Brush;
73       Вызывает Brush.SetResourceObject(DynamicMaterial.Get())
76       Если (Orientation == Orient_Horizontal)
79         Объявляет — FSlateRenderTransform SlateRenderTransform = TransformCast<FSlateRenderTransform>(Concatenate(Inverse(FVector2D(0, AllottedHeight)), FQuat2D(FMath::DegreesToRadians(90.0f))));
81         Записывает в MeterGeometry значение AllottedGeometry.MakeChild( FVector2D(AllottedWidth, AllottedHeight), FSlateLayoutTransform(), SlateRenderTransform, FVector2D::ZeroVector)
87       Объявляет — FVector2D MeterTopLeft = FVector2D(Style->MeterPadding.X + ScaleOffset + ChannelIndex * (Style->DesiredSize.X + Style->MeterPadding.X), Style->MeterPadding.Y);
88       Объявляет — FVector2D MeterSize = FVector2D(Style->DesiredSize.X, AllottedHeight - Style->MeterPadding.Y);
90       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, MeterGeometry.ToPaintGeometry(MeterSize, FSlateLayoutTransform(MeterTopLeft)), &Brush, DrawEffects, FinalColorAndOpacity)
98     Иначе
100       Если (Style)
102         Записывает в DynamicMaterials[ChannelIndex] значение Style->CreateDynamicMaterial(Owner.Get())
108   Если (Style->bShowScale)
111     Объявляет — int32 DecibelsPerHash = Style->DecibelsPerHash;
112     Объявляет — int32 MinValueDb = FMath::Min((int32)Style->ValueRangeDb.X, (int32)Style->ValueRangeDb.Y);
113     Объявляет — int32 MaxValueDb = FMath::Max((int32)Style->ValueRangeDb.Y, (int32)Style->ValueRangeDb.Y);
116     Обновляет MaxValueDb операцией -= с MaxValueDb % DecibelsPerHash
117     Обновляет MinValueDb операцией -= с MinValueDb % DecibelsPerHash
119     Объявляет — float ScaleHashHalfHeight = 0.5f * Style->ScaleHashHeight;
120     Объявляет — FVector2D HashSize = FVector2D(Style->ScaleHashWidth, Style->ScaleHashHeight);
122     Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
125     Объявляет — FVector2D MinValueLabelSize = FontMeasureService->Measure(FString::FromInt(MinValueDb), Style->Font);
128     Объявляет — FVector2D NegativeSignSize = FVector2D::ZeroVector;
129     Если (Orientation == Orient_Horizontal)
131       Записывает в NegativeSignSize значение FontMeasureService->Measure(TEXT("-"), Style->Font)
134     Объявляет — int32 ValueDelta = MinValueDb - MaxValueDb;
135     Объявляет — int32 CurrentHashValue = MaxValueDb;
136     Цикл с условием — while (CurrentHashValue >= MinValueDb)
139       Объявляет — const float CurrentHashMeterValuePercent = FMath::Clamp(((float)CurrentHashValue - (float)MaxValueDb) / ValueDelta, 0.0f, 1.0f);
142       Объявляет — float HashPixelCenter = CurrentHashMeterValuePercent * (AllottedHeight - 2.0f * Style->MeterPadding.Y);
144       Объявляет — FVector2D HashTopLeft;
145       Записывает в HashTopLeft.Y значение Style->MeterPadding.Y + HashPixelCenter - ScaleHashHalfHeight
146       Если (Style->bScaleSide)
148         Записывает в HashTopLeft.X значение Style->MeterPadding.X + ScaleOffset - Style->ScaleHashOffset - Style->ScaleHashWidth
150       Иначе
152         Записывает в HashTopLeft.X значение (Style->DesiredSize.X + Style->MeterPadding.X) * NumChannels + Style->ScaleHashOffset
156       Объявляет — FSlateBrush HashBrush;
157       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, MeterGeometry.ToPaintGeometry(HashSize, FSlateLayoutTransform(HashTopLeft)), &HashBrush, ESlateDrawEffect::None, FinalColorAndOpacity)
165       Объявляет — FString LabelString = FString::FromInt(CurrentHashValue);
167       Объявляет — bool bIsNegative = (CurrentHashValue < 0);
169       Объявляет — FVector2D LabelSize;
171       Если (Orientation == Orient_Horizontal && bIsNegative)
174         Объявляет — FString LabelStringPositive = FString::FromInt(FMath::Abs(CurrentHashValue));
175         Записывает в LabelSize значение FontMeasureService->Measure(LabelStringPositive, Style->Font)
177       Иначе
179         Записывает в LabelSize значение FontMeasureService->Measure(LabelString, Style->Font)
182       Объявляет — FText LabelText = FText::FromString(LabelString);
184       Объявляет — FGeometry TextGeometry = MeterGeometry;
185       Объявляет — FVector2D LabelTopLeft;
187       Если (Orientation == Orient_Horizontal)
190         Записывает в LabelTopLeft.Y значение Style->MeterPadding.Y + HashPixelCenter + 0.5f * LabelSize.X
192         Если (bIsNegative)
194           Обновляет LabelTopLeft.Y операцией += с NegativeSignSize.X
197         Если (Style->bScaleSide)
199           Записывает в LabelTopLeft.X значение Style->MeterPadding.X - 2.0f + (MinValueLabelSize.Y - LabelSize.Y)
201         Иначе
203           Записывает в LabelTopLeft.X значение (Style->DesiredSize.X + Style->MeterPadding.X) * NumChannels + Style->ScaleHashOffset + Style->ScaleHashWidth + 2.0f
207         Объявляет — FSlateRenderTransform RotationTransform = FSlateRenderTransform(FQuat2D(FMath::DegreesToRadians(-90.0f)));
209         Объявляет — FSlateLayoutTransform ChildLayoutTransform(1.0f, TransformPoint(1.0f, LabelTopLeft));
211         Записывает в TextGeometry значение MeterGeometry.MakeChild( LabelSize, ChildLayoutTransform, RotationTransform, FVector2D(0.0f, 0.0f))
217       Иначе
220         Записывает в LabelTopLeft.Y значение Style->MeterPadding.Y + HashPixelCenter - 0.5f * LabelSize.Y
222         Если (Style->bScaleSide)
224           Записывает в LabelTopLeft.X значение Style->MeterPadding.X + ScaleOffset - 2.0f - LabelSize.X - Style->ScaleHashOffset - Style->ScaleHashWidth
226         Иначе
228           Записывает в LabelTopLeft.X значение (Style->DesiredSize.X + Style->MeterPadding.X) * NumChannels + Style->ScaleHashOffset + Style->ScaleHashWidth + 2.0f
231         Объявляет — FSlateRenderTransform RotationTransform = FSlateRenderTransform(FQuat2D(FMath::DegreesToRadians(0.0f)));
233         Объявляет — FSlateLayoutTransform ChildLayoutTransform(1.0f, TransformPoint(1.0f, LabelTopLeft));
235         Записывает в TextGeometry значение MeterGeometry.MakeChild( LabelSize, ChildLayoutTransform, RotationTransform, FVector2D(0.0f, 0.0f))
243       Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, TextGeometry.ToPaintGeometry(), LabelText, Style->Font, ESlateDrawEffect::None, FinalColorAndOpacity)
252       Обновляет CurrentHashValue операцией -= с Style->DecibelsPerHash
257 Возвращает LayerId
```

<a id="sym-595671"></a>

## SAudioMaterialMeter::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialMeter.cpp, строка 260 · function

```
FVector2D SAudioMaterialMeter::ComputeDesiredSize(float) const
```

AST · строки 260–290

```
262 Объявляет — static const FVector2D DefaultMeterDesiredSize(50.0f, 50.0f);
264 Если (Style == nullptr)
266   Возвращает DefaultMeterDesiredSize
269 Объявляет — TArray<FMeterChannelInfo> ChannelInfo = MeterChannelInfoAttribute.Get();
270 Объявляет — int32 NumChannels = FMath::Max(ChannelInfo.Num(), 1);
272 Объявляет — FVector2D Size = FVector2D((Style->DesiredSize.X + Style->MeterPadding.X) * NumChannels, Style->DesiredSize.Y+ Style->MeterPadding.Y);
275 Обновляет Size.X операцией += с Style->MeterPadding.X
276 Обновляет Size.Y операцией += с Style->MeterPadding.Y
279 Если (Style->bShowScale)
281   Обновляет Size.X операцией += с GetScaleWidth()
284 Если (Orientation == Orient_Horizontal)
286   Возвращает FVector2D(Size.Y, Size.X)
289 Возвращает Size
```

<a id="sym-595672"></a>

## SAudioMaterialMeter::SetOrientation

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialMeter.cpp, строка 292 · function

```
void SAudioMaterialMeter::SetOrientation(EOrientation InOrientation)
```

AST · строки 292–299

```
294 Если (Orientation != InOrientation)
296   Записывает в Orientation значение InOrientation
297   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-595673"></a>

## SAudioMaterialMeter::ApplyNewMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialMeter.cpp, строка 301 · function

```
TArray<TWeakObjectPtr<UMaterialInstanceDynamic>> SAudioMaterialMeter::ApplyNewMaterial()
```

AST · строки 301–318

```
303 Объявляет — int32 NumChannels = MeterChannelInfoAttribute.Get().Num();
305 Вызывает DynamicMaterials.SetNum(NumChannels)
306 Вызывает DynamicMaterials.Empty()
308 Если (Style)
310   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
312     Объявляет — UMaterialInstanceDynamic* MaterialInstance = Style->CreateDynamicMaterial(Owner.Get());
313     Вызывает DynamicMaterials.Add(MaterialInstance)
317 Возвращает DynamicMaterials
```

<a id="sym-595674"></a>

## SAudioMaterialMeter::SetMeterChannelInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialMeter.cpp, строка 320 · function

```
void SAudioMaterialMeter::SetMeterChannelInfo(const TAttribute<TArray<FMeterChannelInfo>> & InMeterChannelInfo)
```

AST · строки 320–324

```
322 Вызывает SetAttribute(MeterChannelInfoAttribute, InMeterChannelInfo, EInvalidateWidgetReason::Paint)
323 Вызывает ApplyNewMaterial()
```

<a id="sym-595675"></a>

## SAudioMaterialMeter::GetMeterChannelInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialMeter.cpp, строка 326 · function

```
TArray<FMeterChannelInfo> SAudioMaterialMeter::GetMeterChannelInfo() const
```

Возвращает результат MeterChannelInfoAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает MeterChannelInfoAttribute.Get()
```

<a id="sym-595676"></a>

## SAudioMaterialMeter::GetScaleWidth

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialMeter.cpp, строка 331 · function

```
float SAudioMaterialMeter::GetScaleWidth() const
```

AST · строки 331–342

```
333 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
334 Объявляет — FVector2D LabelSize = FontMeasureService->Measure(FString::FromInt(-60), Style->Font);
336 Объявляет — float ScaleWidth = Style->ScaleHashWidth + Style->ScaleHashOffset;
337 Если (Orientation == Orient_Horizontal)
339   Возвращает ScaleWidth + LabelSize.Y
341 Возвращает ScaleWidth + LabelSize.X
```

<a id="sym-595677"></a>

## SAudioMaterialSlider::Construct

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 13 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SAudioMaterialSlider::Construct(const FArguments & InArgs)
```

AST · строки 13–38

```
15 Записывает в Owner значение InArgs._Owner
17 Записывает в TuneSpeed значение InArgs._TuneSpeed
18 Записывает в FineTuneSpeed значение InArgs._FineTuneSpeed
19 Записывает в bIsFocusable значение InArgs._IsFocusable
20 Записывает в Orientation значение InArgs._Orientation
21 Записывает в bMouseUsesStep значение InArgs._MouseUsesStep
22 Записывает в bLocked значение InArgs._Locked
23 Записывает в StepSize значение InArgs._StepSize
25 Записывает в AudioMaterialSliderStyle значение InArgs._AudioMaterialSliderStyle
27 Записывает в OnValueChanged значение InArgs._OnValueChanged
28 Записывает в OnValueCommitted значение InArgs._OnValueCommitted
29 Записывает в OnMouseCaptureBegin значение InArgs._OnMouseCaptureBegin
30 Записывает в OnMouseCaptureEnd значение InArgs._OnMouseCaptureEnd
32 Вызывает ApplyNewMaterial()
34 Если (InArgs._ValueAttribute.IsSet())
36   Вызывает CommitValue(InArgs._ValueAttribute.Get())
```

<a id="sym-595678"></a>

## SAudioMaterialSlider::OnPaint

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 42 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION int32 SAudioMaterialSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 42–97

```
44 Если (AudioMaterialSliderStyle)
46   Если (DynamicMaterial.IsValid())
48     Объявляет — const float Value = ValueAttribute.Get();
49     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("BarColor"), AudioMaterialSliderStyle->SliderBackgroundColor)
50     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("LedColor"), AudioMaterialSliderStyle->SliderValueMainColor)
51     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("BarInnerShadow"), AudioMaterialSliderStyle->SliderBackgroundAccentColor)
52     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("ValueColor"), AudioMaterialSliderStyle->SliderHandleMainColor)
53     Вызывает DynamicMaterial.Get()->SetVectorParameterValue(FName("ValueColorEdge"), AudioMaterialSliderStyle->SliderHandleOutlineColor)
54     Вызывает DynamicMaterial.Get()->SetScalarParameterValue(FName("VALUE"), FMath::Clamp(Value, 0.f, 1.f))
55     Вызывает DynamicMaterial.Get()->SetScalarParameterValue(FName("LedInt"), FMath::GetMappedRangeValueClamped(FVector2D(0.f,1.f),FVector2D(0.7f,4.f), Value))
57     Вызывает DynamicMaterial.Get()->SetScalarParameterValue(FName("LocalWidth"), AllottedGeometry.GetLocalSize().X)
58     Вызывает DynamicMaterial.Get()->SetScalarParameterValue(FName("LocalHeigth"), AllottedGeometry.GetLocalSize().Y)
61     Объявляет — FGeometry SliderGeometry = AllottedGeometry;
62     Объявляет — const float AllottedWidth = Orientation == Orient_Vertical ? AllottedGeometry.GetLocalSize().X : AllottedGeometry.GetLocalSize().Y;
63     Объявляет — const float AllottedHeight = Orientation == Orient_Vertical ? AllottedGeometry.GetLocalSize().Y : AllottedGeometry.GetLocalSize().X;
66     Если (Orientation == Orient_Horizontal)
69       Объявляет — FSlateRenderTransform SlateRenderTransform = TransformCast<FSlateRenderTransform>(Concatenate(Inverse(FVector2f(0, AllottedHeight)), FQuat2D(FMath::DegreesToRadians(90.0f))));
71       Записывает в SliderGeometry значение AllottedGeometry.MakeChild( FVector2f(AllottedWidth, AllottedHeight), FSlateLayoutTransform(), SlateRenderTransform, FVector2f::ZeroVector)
77     Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
78     Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
80     Объявляет — const FLinearColor FinalColorAndOpacity(InWidgetStyle.GetColorAndOpacityTint());
82     Объявляет — FSlateBrush Brush;
83     Вызывает Brush.SetResourceObject(DynamicMaterial.Get())
84     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, SliderGeometry.ToPaintGeometry(FVector2D(AllottedWidth, AllottedHeight), FSlateLayoutTransform()), &Brush, DrawEffects, FinalColorAndOpacity)
87   Иначе
89     Если (AudioMaterialSliderStyle)
91       Записывает в DynamicMaterial значение AudioMaterialSliderStyle->CreateDynamicMaterial(Owner.Get())
96 Возвращает LayerId
```

<a id="sym-595679"></a>

## SAudioMaterialSlider::ComputeDesiredSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 99 · function

```
FVector2D SAudioMaterialSlider::ComputeDesiredSize(float) const
```

AST · строки 99–114

```
101 Если (DesiredSizeOverride.Get().IsSet())
103   Возвращает DesiredSizeOverride.Get().GetValue()
106 Если (AudioMaterialSliderStyle)
108   Объявляет — const float Width = Orientation == Orient_Vertical ? AudioMaterialSliderStyle->DesiredSize.X : AudioMaterialSliderStyle->DesiredSize.Y;
109   Объявляет — const float Heigth = Orientation == Orient_Vertical ? AudioMaterialSliderStyle->DesiredSize.Y : AudioMaterialSliderStyle->DesiredSize.X;
110   Возвращает FVector2D(Width, Heigth)
113 Возвращает FVector2D::ZeroVector
```

<a id="sym-595680"></a>

## SAudioMaterialSlider::SetValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 116 · function

```
void SAudioMaterialSlider::SetValue(TAttribute<float> InValueAttribute)
```

Выполняет присваивание ValueAttribute из InValueAttribute. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–119

```
118 Записывает в ValueAttribute значение InValueAttribute
```

<a id="sym-595681"></a>

## SAudioMaterialSlider::SetTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 121 · function

```
void SAudioMaterialSlider::SetTuneSpeed(const float InMouseTuneSpeed)
```

Передаёт управление TuneSpeed.Set с аргументами InMouseTuneSpeed. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает TuneSpeed.Set(InMouseTuneSpeed)
```

<a id="sym-595682"></a>

## SAudioMaterialSlider::SetFineTuneSpeed

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 126 · function

```
void SAudioMaterialSlider::SetFineTuneSpeed(const float InMouseFineTuneSpeed)
```

Передаёт управление FineTuneSpeed.Set с аргументами InMouseFineTuneSpeed. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает FineTuneSpeed.Set(InMouseFineTuneSpeed)
```

<a id="sym-595683"></a>

## SAudioMaterialSlider::SetMouseUsesStep

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 131 · function

```
void SAudioMaterialSlider::SetMouseUsesStep(const bool InUsesStep)
```

Передаёт управление bMouseUsesStep.Set с аргументами InUsesStep. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает bMouseUsesStep.Set(InUsesStep)
```

<a id="sym-595684"></a>

## SAudioMaterialSlider::SetStepSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 136 · function

```
void SAudioMaterialSlider::SetStepSize(const float InStepSize)
```

Передаёт управление StepSize.Set с аргументами InStepSize. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает StepSize.Set(InStepSize)
```

<a id="sym-595685"></a>

## SAudioMaterialSlider::SetLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 141 · function

```
void SAudioMaterialSlider::SetLocked(const bool bInLocked)
```

Передаёт управление bLocked.Set с аргументами bInLocked. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает bLocked.Set(bInLocked)
```

<a id="sym-595686"></a>

## SAudioMaterialSlider::IsLocked

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 146 · function

```
bool SAudioMaterialSlider::IsLocked() const
```

Возвращает результат bLocked.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает bLocked.Get()
```

<a id="sym-595687"></a>

## SAudioMaterialSlider::ApplyNewMaterial

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 151 · function

```
void SAudioMaterialSlider::ApplyNewMaterial()
```

AST · строки 151–157

```
153 Если (AudioMaterialSliderStyle)
155   Записывает в DynamicMaterial значение AudioMaterialSliderStyle->CreateDynamicMaterial(Owner.Get())
```

<a id="sym-595688"></a>

## SAudioMaterialSlider::SetOrientation

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 159 · function

```
void SAudioMaterialSlider::SetOrientation(EOrientation InOrientation)
```

AST · строки 159–166

```
161 Если (Orientation != InOrientation)
163   Записывает в Orientation значение InOrientation
164   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-595689"></a>

## SAudioMaterialSlider::OnMouseButtonDown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 168 · function

```
FReply SAudioMaterialSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 168–181

```
170 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && !IsLocked())
172   Записывает в CachedCursor значение GetCursor().Get(EMouseCursor::Default)
174   Записывает в MouseDownStartPosition значение MouseEvent.GetScreenSpacePosition()
175   Записывает в MouseDownValue значение ValueAttribute.Get()
176   Вызывает OnMouseCaptureBegin.ExecuteIfBound()
177   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
180 Возвращает FReply::Unhandled()
```

<a id="sym-595690"></a>

## SAudioMaterialSlider::OnMouseButtonUp

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 183 · function

```
FReply SAudioMaterialSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 183–191

```
185 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && HasMouseCapture())
187   Возвращает FReply::Handled().ReleaseMouseCapture()
190 Возвращает FReply::Unhandled()
```

<a id="sym-595691"></a>

## SAudioMaterialSlider::OnMouseMove

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 193 · function

```
FReply SAudioMaterialSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 193–219

```
195 Если (this->HasMouseCapture() && !IsLocked())
197   Вызывает SetCursor(EMouseCursor::GrabHandClosed)
199   Объявляет — int32 MouseCurrentPosition = Orientation == Orient_Horizontal ? MouseEvent.GetLastScreenSpacePosition().X : MouseEvent.GetLastScreenSpacePosition().Y;
200   Объявляет — float MouseDownPosition = Orientation == Orient_Horizontal ? MouseDownStartPosition.X : MouseDownStartPosition.Y;
201   Объявляет — const float Speed = bIsFineTune ? FineTuneSpeed.Get() : TuneSpeed.Get();
203   Объявляет — float ValueDelta = (float)(MouseDownPosition - MouseCurrentPosition) / PixelDelta * Speed;
205   Объявляет — float NewValue = Orientation == Orient_Horizontal ? FMath::Clamp(MouseDownValue - ValueDelta, 0.0f, 1.0f) : FMath::Clamp(MouseDownValue + ValueDelta, 0.0f, 1.0f);
207   Если (bMouseUsesStep.Get())
209     Объявляет — const float SteppedValue = FMath::RoundToInt(NewValue / StepSize.Get()) * StepSize.Get();
210     Записывает в NewValue значение SteppedValue
213   Вызывает CommitValue(NewValue)
215   Возвращает FReply::Handled()
218 Возвращает FReply::Unhandled()
```

<a id="sym-595692"></a>

## SAudioMaterialSlider::OnMouseCaptureLost

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 221 · function

```
void SAudioMaterialSlider::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 221–227

```
223 Вызывает SetCursor(CachedCursor)
224 Вызывает OnValueCommitted.ExecuteIfBound(ValueAttribute.Get())
225 Вызывает OnMouseCaptureEnd.ExecuteIfBound()
226 Вызывает SLeafWidget::OnMouseCaptureLost(CaptureLostEvent)
```

<a id="sym-595693"></a>

## SAudioMaterialSlider::OnKeyDown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 229 · function

```
FReply SAudioMaterialSlider::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 229–239

```
231 Если (InKeyEvent.GetKey() == EKeys::LeftShift)
233   Записывает в MouseDownStartPosition значение FSlateApplication::Get().GetCursorPos()
234   Записывает в MouseDownValue значение ValueAttribute.Get()
235   Записывает в bIsFineTune значение true
238 Возвращает FReply::Unhandled()
```

<a id="sym-595694"></a>

## SAudioMaterialSlider::OnKeyUp

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 241 · function

```
FReply SAudioMaterialSlider::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 241–248

```
243 Записывает в bIsFineTune значение false
244 Записывает в MouseDownStartPosition значение FSlateApplication::Get().GetCursorPos()
245 Записывает в MouseDownValue значение ValueAttribute.Get()
247 Возвращает FReply::Unhandled()
```

<a id="sym-595695"></a>

## SAudioMaterialSlider::SupportsKeyboardFocus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 250 · function

```
bool SAudioMaterialSlider::SupportsKeyboardFocus() const
```

Возвращает результат bIsFocusable.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает bIsFocusable.Get()
```

<a id="sym-595696"></a>

## SAudioMaterialSlider::IsInteractable

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 255 · function

```
bool SAudioMaterialSlider::IsInteractable() const
```

AST · строки 255–258

```
257 Возвращает IsEnabled() && !IsLocked() && SupportsKeyboardFocus()
```

<a id="sym-595697"></a>

## SAudioMaterialSlider::CommitValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMaterialSlate/SAudioMaterialSlider.cpp, строка 260 · function

```
void SAudioMaterialSlider::CommitValue(float NewValue)
```

AST · строки 260–275

```
262 Объявляет — const float OldValue = ValueAttribute.Get();
263 Объявляет — float Val = FMath::Clamp(NewValue, 0.f , 1.f);
265 Если (NewValue != OldValue)
267   Если (!ValueAttribute.IsBound())
269     Вызывает ValueAttribute.Set(Val)
272   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
273   Вызывает OnValueChanged.ExecuteIfBound(Val)
```

<a id="sym-595698"></a>

## UAudioMeter::UAudioMeter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 17 · function

```
UAudioMeter::UAudioMeter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–43

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в Orientation значение EOrientation::Orient_Vertical
23 Записывает в BackgroundColor значение FLinearColor(0.0075f, 0.0075f, 0.0075f, 1.0f)
24 Записывает в MeterBackgroundColor значение FLinearColor(0.031f, 0.031f, 0.031f, 1.0f)
25 Записывает в MeterValueColor значение FLinearColor(0.025719f, 0.208333f, 0.069907f, 1.0f)
26 Записывает в MeterPeakColor значение FLinearColor(0.24349f, 0.708333f, 0.357002f, 1.0f)
27 Записывает в MeterClippingColor значение FLinearColor::Transparent
28 Записывает в MeterScaleColor значение FLinearColor(0.017642f, 0.017642f, 0.017642f, 1.0f)
29 Записывает в MeterScaleLabelColor значение FLinearColor(0.442708f, 0.442708f, 0.442708f, 1.0f)
32 Объявляет — FMeterChannelInfo DefaultInfo;
33 Записывает в DefaultInfo.MeterValue значение -6.0f
34 Записывает в DefaultInfo.PeakValue значение -3.0f
35 Вызывает MeterChannelInfo.Add(DefaultInfo)
37 Записывает в WidgetStyle значение FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioMeterStyle>("AudioMeter.Style")
39 Ветка препроцессора — #if WITH_EDITORONLY_DATA
40   Записывает в AccessibleBehavior значение ESlateAccessibleBehavior::NotAccessible
41   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-595699"></a>

## UAudioMeter::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 45 · function

```
TSharedRef<SWidget> UAudioMeter::RebuildWidget()
```

AST · строки 45–51

```
47 Записывает в MyAudioMeter значение SNew(SAudioMeter) .Style(&WidgetStyle)
50 Возвращает MyAudioMeter.ToSharedRef()
```

<a id="sym-595700"></a>

## UAudioMeter::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 53 · function

```
void UAudioMeter::SynchronizeProperties()
```

AST · строки 53–69

```
55 Вызывает Super::SynchronizeProperties()
57 Вызывает MyAudioMeter->SetOrientation(Orientation)
59 Вызывает MyAudioMeter->SetBackgroundColor(BackgroundColor)
60 Вызывает MyAudioMeter->SetMeterBackgroundColor(MeterBackgroundColor)
61 Вызывает MyAudioMeter->SetMeterValueColor(MeterValueColor)
62 Вызывает MyAudioMeter->SetMeterPeakColor(MeterPeakColor)
63 Вызывает MyAudioMeter->SetMeterClippingColor(MeterClippingColor)
64 Вызывает MyAudioMeter->SetMeterScaleColor(MeterScaleColor)
65 Вызывает MyAudioMeter->SetMeterScaleLabelColor(MeterScaleLabelColor)
67 Объявляет — TAttribute<TArray<FMeterChannelInfo>> MeterChannelInfoBinding = PROPERTY_BINDING(TArray<FMeterChannelInfo>, MeterChannelInfo);
68 Вызывает MyAudioMeter->SetMeterChannelInfo(MeterChannelInfoBinding)
```

<a id="sym-595701"></a>

## UAudioMeter::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 71 · function

```
void UAudioMeter::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 71–76

```
73 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
75 Вызывает MyAudioMeter.Reset()
```

<a id="sym-595702"></a>

## UAudioMeter::GetMeterChannelInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 78 · function

```
TArray<FMeterChannelInfo> UAudioMeter::GetMeterChannelInfo() const
```

AST · строки 78–85

```
80 Если (MyAudioMeter.IsValid())
82   Возвращает MyAudioMeter->GetMeterChannelInfo()
84 Возвращает TArray<FMeterChannelInfo>()
```

<a id="sym-595703"></a>

## UAudioMeter::SetMeterChannelInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 87 · function

```
void UAudioMeter::SetMeterChannelInfo(const TArray<FMeterChannelInfo> & InMeterChannelInfo)
```

AST · строки 87–93

```
89 Если (MyAudioMeter.IsValid())
91   Вызывает MyAudioMeter->SetMeterChannelInfo(InMeterChannelInfo)
```

<a id="sym-595704"></a>

## UAudioMeter::SetBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 95 · function

```
void UAudioMeter::SetBackgroundColor(FLinearColor InValue)
```

AST · строки 95–102

```
97 Записывает в BackgroundColor значение InValue
98 Если (MyAudioMeter.IsValid())
100   Вызывает MyAudioMeter->SetBackgroundColor(InValue)
```

<a id="sym-595705"></a>

## UAudioMeter::SetMeterBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 104 · function

```
void UAudioMeter::SetMeterBackgroundColor(FLinearColor InValue)
```

AST · строки 104–111

```
106 Записывает в MeterBackgroundColor значение InValue
107 Если (MyAudioMeter.IsValid())
109   Вызывает MyAudioMeter->SetMeterBackgroundColor(InValue)
```

<a id="sym-595706"></a>

## UAudioMeter::SetMeterValueColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 113 · function

```
void UAudioMeter::SetMeterValueColor(FLinearColor InValue)
```

AST · строки 113–120

```
115 Записывает в MeterValueColor значение InValue
116 Если (MyAudioMeter.IsValid())
118   Вызывает MyAudioMeter->SetMeterValueColor(InValue)
```

<a id="sym-595707"></a>

## UAudioMeter::SetMeterPeakColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 122 · function

```
void UAudioMeter::SetMeterPeakColor(FLinearColor InValue)
```

AST · строки 122–129

```
124 Записывает в MeterPeakColor значение InValue
125 Если (MyAudioMeter.IsValid())
127   Вызывает MyAudioMeter->SetMeterPeakColor(InValue)
```

<a id="sym-595708"></a>

## UAudioMeter::SetMeterClippingColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 131 · function

```
void UAudioMeter::SetMeterClippingColor(FLinearColor InValue)
```

AST · строки 131–138

```
133 Записывает в MeterClippingColor значение InValue
134 Если (MyAudioMeter.IsValid())
136   Вызывает MyAudioMeter->SetMeterClippingColor(InValue)
```

<a id="sym-595709"></a>

## UAudioMeter::SetMeterScaleColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 140 · function

```
void UAudioMeter::SetMeterScaleColor(FLinearColor InValue)
```

AST · строки 140–147

```
142 Записывает в MeterScaleColor значение InValue
143 Если (MyAudioMeter.IsValid())
145   Вызывает MyAudioMeter->SetMeterScaleColor(InValue)
```

<a id="sym-595710"></a>

## UAudioMeter::SetMeterScaleLabelColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 149 · function

```
void UAudioMeter::SetMeterScaleLabelColor(FLinearColor InValue)
```

AST · строки 149–156

```
151 Записывает в MeterScaleLabelColor значение InValue
152 Если (MyAudioMeter.IsValid())
154   Вызывает MyAudioMeter->SetMeterScaleLabelColor(InValue)
```

<a id="sym-595711"></a>

## UAudioMeter::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 159 · function

```
const FText UAudioMeter::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Audio", "Audio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает LOCTEXT("Audio", "Audio")
```

<a id="sym-595712"></a>

## FAudioMeterDefaultColorStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 165 · function

```
const FAudioMeterDefaultColorStyle & FAudioMeterDefaultColorStyle::GetDefault()
```

Границы Ctags · строки 165–169

```
167 Объявляет — static FAudioMeterDefaultColorStyle Style;
168 Возвращает Style
```

<a id="sym-595713"></a>

## AudioWidgets::FAudioMeter::FAudioMeter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 181 · function

```
AudioWidgets::FAudioMeter::FAudioMeter(int32 InNumChannels,UWorld & InWorld,TObjectPtr<UAudioBus> InExternalAudioBus)
```

AST · строки 181–184

```
182 Инициализирует — : FAudioMeter(InNumChannels, InWorld.GetAudioDevice().GetDeviceID(), InExternalAudioBus)
183 Пустое тело функции.
```

<a id="sym-595714"></a>

## AudioWidgets::FAudioMeter::FAudioMeter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 186 · function

```
AudioWidgets::FAudioMeter::FAudioMeter(const int32 InNumChannels,const Audio::FDeviceId InAudioDeviceId,const TObjectPtr<UAudioBus> InExternalAudioBus,const FAudioMeterDefaultColorStyle * AudioMeterWidgetStyle)
```

AST · строки 186–200

```
188 Объявляет — const FAudioMeterDefaultColorStyle* WidgetStyle = AudioMeterWidgetStyle ? AudioMeterWidgetStyle : &FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioMeterDefaultColorStyle>("AudioMeter.DefaultColorStyle");
189 Записывает в Widget значение SNew(SAudioMeter) .Orientation(EOrientation::Orient_Vertical) .BackgroundColor(FLinearColor::Transparent) .MeterBackgroundColor(WidgetStyle->MeterBackgroundColor) .MeterValueColor(WidgetStyle->MeterValueColor) .MeterPeakColor(WidgetStyle->MeterPeakColor) .MeterClippingColor(WidgetStyle->MeterClippingColor) .MeterScaleColor(WidgetStyle->MeterScaleColor) .MeterScaleLabelColor(WidgetStyle->MeterScaleLabelColor)
199 Вызывает Init(InNumChannels, InAudioDeviceId, InExternalAudioBus)
```

<a id="sym-595715"></a>

## AudioWidgets::FAudioMeter::FAudioMeter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 202 · function

```
AudioWidgets::FAudioMeter::FAudioMeter(const int32 InNumChannels,const Audio::FDeviceId InAudioDeviceId,const FAudioMaterialMeterStyle & AudioMaterialMeterStyle,TObjectPtr<UAudioBus> InExternalAudioBus)
```

AST · строки 202–208

```
204 Записывает в Widget значение SNew(SAudioMaterialMeter) .AudioMaterialMeterStyle(&AudioMaterialMeterStyle)
207 Вызывает Init(InNumChannels, InAudioDeviceId, InExternalAudioBus)
```

<a id="sym-595716"></a>

## AudioWidgets::FAudioMeter::~FAudioMeter

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 210 · function

```
AudioWidgets::FAudioMeter::~FAudioMeter()
```

Передаёт управление Teardown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает Teardown()
```

<a id="sym-595717"></a>

## AudioWidgets::FAudioMeter::GetAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 215 · function

```
UAudioBus * AudioWidgets::FAudioMeter::GetAudioBus() const
```

Возвращает результат AudioBus.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает AudioBus.Get()
```

<a id="sym-595718"></a>

## AudioWidgets::FAudioMeter::GetWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 220 · function

```
TSharedRef<SAudioMeter> AudioWidgets::FAudioMeter::GetWidget() const
```

AST · строки 220–223

```
222 Возвращает StaticCastSharedRef<SAudioMeter>(Widget->AsShared())
```

<a id="sym-595719"></a>

## AudioWidgets::FAudioMeter::Init

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 225 · function

```
void AudioWidgets::FAudioMeter::Init(int32 InNumChannels,UWorld & InWorld,TObjectPtr<UAudioBus> InExternalAudioBus)
```

AST · строки 225–234

```
227 Объявляет — const FAudioDeviceHandle AudioDevice = InWorld.GetAudioDevice();
228 Если (!AudioDevice.IsValid())
230   Завершает вызов без значения
233 Вызывает Init(InNumChannels, AudioDevice.GetDeviceID(), InExternalAudioBus)
```

<a id="sym-595720"></a>

## AudioWidgets::FAudioMeter::Init

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 236 · function

```
void AudioWidgets::FAudioMeter::Init(const int32 InNumChannels,const Audio::FDeviceId InAudioDeviceId,const TObjectPtr<UAudioBus> InExternalAudioBus)
```

AST · строки 236–269

```
238 Вызывает Teardown()
240 Записывает в Settings значение TStrongObjectPtr(NewObject<UMeterSettings>())
241 Записывает в Settings->PeakHoldTime значение 4000.0f
244 Если (InAudioDeviceId != FAudioBusInfo::InvalidAudioDeviceId)
246   Вызывает check(InNumChannels > 0)
248   Записывает в Analyzer значение TStrongObjectPtr(NewObject<UMeterAnalyzer>())
249   Записывает в Analyzer->Settings значение Settings.Get()
251   Записывает в bUseExternalAudioBus значение InExternalAudioBus != nullptr
253   Записывает в AudioBus значение bUseExternalAudioBus ? TStrongObjectPtr(InExternalAudioBus.Get()) : TStrongObjectPtr(NewObject<UAudioBus>())
254   Записывает в AudioBus->AudioBusChannels значение EAudioBusChannels(InNumChannels - 1)
256   Записывает в ResultsDelegateHandle значение Analyzer->OnLatestPerChannelMeterResultsNative.AddRaw(this, &FAudioMeter::OnMeterOutput)
258   Вызывает Analyzer->StartAnalyzing(InAudioDeviceId, AudioBus.Get())
261 Объявляет — constexpr float DefaultMeterValue = MIN_VOLUME_DECIBELS;
262 Объявляет — constexpr float DefaultPeakValue = MIN_VOLUME_DECIBELS;
263 Вызывает ChannelInfo.Init(FMeterChannelInfo{ DefaultMeterValue, DefaultPeakValue }, InNumChannels)
265 Если (Widget.IsValid())
267   Вызывает Widget->SetMeterChannelInfo(ChannelInfo)
```

<a id="sym-595721"></a>

## AudioWidgets::FAudioMeter::OnMeterOutput

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 271 · function

```
void AudioWidgets::FAudioMeter::OnMeterOutput(UMeterAnalyzer * InMeterAnalyzer,int32 ChannelIndex,const FMeterResults & InMeterResults)
```

AST · строки 271–293

```
273 Если (InMeterAnalyzer == Analyzer.Get())
275   Объявляет — FMeterChannelInfo NewChannelInfo;
276   Записывает в NewChannelInfo.MeterValue значение InMeterResults.MeterValue
277   Записывает в NewChannelInfo.PeakValue значение InMeterResults.PeakValue
279   Если (ChannelIndex < ChannelInfo.Num())
281     Записывает в ChannelInfo[ChannelIndex] значение MoveTemp(NewChannelInfo)
285   Если (ChannelIndex == ChannelInfo.Num() - 1)
287     Если (Widget.IsValid())
289       Вызывает Widget->SetMeterChannelInfo(ChannelInfo)
```

<a id="sym-595722"></a>

## AudioWidgets::FAudioMeter::Teardown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 295 · function

```
void AudioWidgets::FAudioMeter::Teardown()
```

AST · строки 295–313

```
297 Если (UObjectInitialized() && Analyzer.IsValid() && Analyzer->IsValidLowLevel())
299   Вызывает Analyzer->StopAnalyzing()
300   Если (ResultsDelegateHandle.IsValid())
302     Вызывает Analyzer->OnLatestPerChannelMeterResultsNative.Remove(ResultsDelegateHandle)
306 Вызывает Analyzer.Reset()
307 Вызывает ResultsDelegateHandle.Reset()
308 Вызывает AudioBus.Reset()
309 Вызывает ChannelInfo.Reset()
310 Вызывает Settings.Reset()
312 Записывает в bUseExternalAudioBus значение false
```

<a id="sym-595723"></a>

## AudioWidgets::FAudioMeter::SpawnTab

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 315 · function

```
TSharedRef<SDockTab> AudioWidgets::FAudioMeter::SpawnTab(const FSpawnTabArgs & Args) const
```

AST · строки 315–329

```
317 Возвращает SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) .Label(RackUnitTypeInfo.DisplayName) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ GetWidget() ] ]
```

<a id="sym-595724"></a>

## AudioWidgets::FAudioMeter::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeter.cpp, строка 331 · function

```
TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioMeter::MakeRackUnit(const FAudioAnalyzerRackUnitConstructParams & Params)
```

AST · строки 331–345

```
334 Объявляет — const FName MaterialMeterStyleName("AudioMaterialMeter.Style");
335 Если (Params.StyleSet->HasWidgetStyle<FAudioMaterialMeterStyle>(MaterialMeterStyleName))
337   Объявляет — const FAudioMaterialMeterStyle& AudioMaterialMeterStyle = Params.StyleSet->GetWidgetStyle<FAudioMaterialMeterStyle>(MaterialMeterStyleName);
338   Возвращает MakeShared<FAudioMeter>(Params.AudioBusInfo.GetNumChannels(), Params.AudioBusInfo.AudioDeviceId, AudioMaterialMeterStyle, Params.AudioBusInfo.AudioBus)
340 Иначе
342   Объявляет — const FAudioMeterDefaultColorStyle& MeterDefaultColorStyle = Params.StyleSet->GetWidgetStyle<FAudioMeterDefaultColorStyle>("AudioMeter.DefaultColorStyle");
343   Возвращает MakeShared<FAudioMeter>(Params.AudioBusInfo.GetNumChannels(), Params.AudioBusInfo.AudioDeviceId, Params.AudioBusInfo.AudioBus, &MeterDefaultColorStyle)
```

<a id="sym-595725"></a>

## FAudioMeterStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeterStyle.cpp, строка 7 · function

```
const FAudioMeterStyle & FAudioMeterStyle::GetDefault()
```

Границы Ctags · строки 7–11

```
9 Объявляет — static FAudioMeterStyle Default;
10 Возвращает Default
```

<a id="sym-595726"></a>

## FAudioMeterStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeterStyle.cpp, строка 13 · function

```
void FAudioMeterStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

Передаёт управление FAudioMeterWidgetStyle::GetResources с аргументами OutBrushes. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает FAudioMeterWidgetStyle::GetResources(OutBrushes)
```

<a id="sym-595727"></a>

## FAudioMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeterStyle.cpp, строка 19 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAudioMeterStyle & FAudioMeterStyle::SetFont(const FName & InFontName,uint16 InSize)
```

Границы Ctags · строки 19–19

```
19 Записывает в Font значение FSlateFontInfo(InFontName, InSize)
19 Возвращает *this
```

<a id="sym-595728"></a>

## FAudioMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeterStyle.cpp, строка 20 · function

```
FAudioMeterStyle & FAudioMeterStyle::SetFont(const FString & InFontName,uint16 InSize)
```

Границы Ctags · строки 20–20

```
20 Записывает в Font значение FSlateFontInfo(*InFontName, InSize)
20 Возвращает *this
```

<a id="sym-595729"></a>

## FAudioMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeterStyle.cpp, строка 21 · function

```
FAudioMeterStyle & FAudioMeterStyle::SetFont(const WIDECHAR * InFontName,uint16 InSize)
```

Границы Ctags · строки 21–21

```
21 Записывает в Font значение FSlateFontInfo(InFontName, InSize)
21 Возвращает *this
```

<a id="sym-595730"></a>

## FAudioMeterStyle::SetFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeterStyle.cpp, строка 22 · function

```
FAudioMeterStyle & FAudioMeterStyle::SetFont(const ANSICHAR * InFontName,uint16 InSize)
```

Границы Ctags · строки 22–22

```
22 Записывает в Font значение FSlateFontInfo(InFontName, InSize)
22 Возвращает *this
```

<a id="sym-595731"></a>

## FAudioMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeterStyle.cpp, строка 23 · function

```
FAudioMeterStyle & FAudioMeterStyle::SetFontName(const FName & InFontName)
```

Границы Ctags · строки 23–23

```
23 Записывает в Font значение FSlateFontInfo(InFontName, Font.Size)
23 Возвращает *this
```

<a id="sym-595732"></a>

## FAudioMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeterStyle.cpp, строка 24 · function

```
FAudioMeterStyle & FAudioMeterStyle::SetFontName(const FString & InFontName)
```

Границы Ctags · строки 24–24

```
24 Записывает в Font значение FSlateFontInfo(InFontName, Font.Size)
24 Возвращает *this
```

<a id="sym-595733"></a>

## FAudioMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeterStyle.cpp, строка 25 · function

```
FAudioMeterStyle & FAudioMeterStyle::SetFontName(const WIDECHAR * InFontName)
```

Границы Ctags · строки 25–25

```
25 Записывает в Font значение FSlateFontInfo(InFontName, Font.Size)
25 Возвращает *this
```

<a id="sym-595734"></a>

## FAudioMeterStyle::SetFontName

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioMeterStyle.cpp, строка 26 · function

```
FAudioMeterStyle & FAudioMeterStyle::SetFontName(const ANSICHAR * InFontName)
```

Границы Ctags · строки 26–26

```
26 Записывает в Font значение FSlateFontInfo(InFontName, Font.Size)
26 Возвращает *this
```

<a id="sym-595735"></a>

## AudioWidgets::FAudioOscilloscope::FAudioOscilloscope

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscope.cpp, строка 19 · function

```
AudioWidgets::FAudioOscilloscope::FAudioOscilloscope(Audio::FDeviceId InAudioDeviceId,const uint32 InNumChannels,const float InTimeWindowMs,const float InMaxTimeWindowMs,const float InAnalysisPeriodMs,const EAudioPanelLayoutType InPanelLayoutType,const FAudioOscilloscopePanelStyle * InOscilloscopePanelStyle,TObjectPtr<UAudioBus> InExternalAudioBus)
```

AST · строки 19–42

```
28 Записывает в OscilloscopePanelStyle значение InOscilloscopePanelStyle ? *InOscilloscopePanelStyle : FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioOscilloscopePanelStyle>("AudioOscilloscope.PanelStyle")
30 Если (InExternalAudioBus != nullptr)
32   Вызывает ensure(InExternalAudioBus->GetNumChannels() == InNumChannels)
33   Записывает в AudioBus значение TStrongObjectPtr(InExternalAudioBus.Get())
35 Иначе
35   Если (InNumChannels > 0)
37     Вызывает CreateAudioBus(InNumChannels)
40 Вызывает CreateDataProvider(InAudioDeviceId, InTimeWindowMs, InMaxTimeWindowMs, InAnalysisPeriodMs, InPanelLayoutType)
41 Вызывает CreateOscilloscopeWidget(InNumChannels, InPanelLayoutType)
```

<a id="sym-595736"></a>

## AudioWidgets::FAudioOscilloscope::CreateAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscope.cpp, строка 44 · function

```
void AudioWidgets::FAudioOscilloscope::CreateAudioBus(const uint32 InNumChannels)
```

AST · строки 44–48

```
46 Записывает в AudioBus значение TStrongObjectPtr(NewObject<UAudioBus>())
47 Записывает в AudioBus->AudioBusChannels значение AudioBusUtils::ConvertIntToEAudioBusChannels(InNumChannels)
```

<a id="sym-595737"></a>

## AudioWidgets::FAudioOscilloscope::CreateDataProvider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscope.cpp, строка 50 · function

```
void AudioWidgets::FAudioOscilloscope::CreateDataProvider(Audio::FDeviceId InAudioDeviceId,const float InTimeWindowMs,const float InMaxTimeWindowMs,const float InAnalysisPeriodMs,const EAudioPanelLayoutType InPanelLayoutType)
```

AST · строки 50–67

```
56 Если (InAudioDeviceId == FAudioBusInfo::InvalidAudioDeviceId)
59   Вызывает AudioSamplesDataProvider.Reset()
60   Завершает вызов без значения
63 Вызывает check(AudioBus)
65 Объявляет — const uint32 NumChannelsToProvide = (InPanelLayoutType == EAudioPanelLayoutType::Advanced) ? 1 : AudioBus->GetNumChannels();
66 Записывает в AudioSamplesDataProvider значение MakeShared<FWaveformAudioSamplesDataProvider>(InAudioDeviceId, AudioBus.Get(), NumChannelsToProvide, InTimeWindowMs, InMaxTimeWindowMs, InAnalysisPeriodMs)
```

<a id="sym-595738"></a>

## AudioWidgets::FAudioOscilloscope::CreateOscilloscopeWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscope.cpp, строка 69 · function

```
void AudioWidgets::FAudioOscilloscope::CreateOscilloscopeWidget(const uint32 InNumChannels,const EAudioPanelLayoutType InPanelLayoutType,const FAudioOscilloscopePanelStyle * InOscilloscopePanelStyle)
```

AST · строки 69–109

```
71 Объявляет — FFixedSampledSequenceView SequenceView{ .NumDimensions = FMath::Max(InNumChannels, 1U), .SampleRate = 48000};
73 Если (AudioSamplesDataProvider.IsValid())
76   Записывает в SequenceView значение AudioSamplesDataProvider->GetDataView()
79 Если (InOscilloscopePanelStyle)
81   Записывает в OscilloscopePanelStyle значение *InOscilloscopePanelStyle
84 Если (!OscilloscopePanelWidget.IsValid())
86   Записывает в OscilloscopePanelWidget значение SNew(SAudioOscilloscopePanelWidget, SequenceView, InNumChannels) .PanelLayoutType(InPanelLayoutType) .PanelStyle(&OscilloscopePanelStyle)
90 Иначе
92   Вызывает OscilloscopePanelWidget->BuildWidget(SequenceView, InNumChannels, InPanelLayoutType)
95 Если (AudioSamplesDataProvider.IsValid())
98   Вызывает AudioSamplesDataProvider->OnDataViewGenerated.AddSP(OscilloscopePanelWidget.Get(), &SAudioOscilloscopePanelWidget::ReceiveSequenceView)
100   Если (InPanelLayoutType == EAudioPanelLayoutType::Advanced)
102     Вызывает OscilloscopePanelWidget->OnSelectedChannelChanged.AddSP(AudioSamplesDataProvider.Get(), &FWaveformAudioSamplesDataProvider::SetChannelToAnalyze)
103     Вызывает OscilloscopePanelWidget->OnTriggerModeChanged.AddSP(AudioSamplesDataProvider.Get(), &FWaveformAudioSamplesDataProvider::SetTriggerMode)
104     Вызывает OscilloscopePanelWidget->OnTriggerThresholdChanged.AddSP(AudioSamplesDataProvider.Get(), &FWaveformAudioSamplesDataProvider::SetTriggerThreshold)
105     Вызывает OscilloscopePanelWidget->OnTimeWindowValueChanged.AddSP(AudioSamplesDataProvider.Get(), &FWaveformAudioSamplesDataProvider::SetTimeWindow)
106     Вызывает OscilloscopePanelWidget->OnAnalysisPeriodChanged.AddSP(AudioSamplesDataProvider.Get(), &FWaveformAudioSamplesDataProvider::SetAnalysisPeriod)
```

<a id="sym-595739"></a>

## AudioWidgets::FAudioOscilloscope::StartProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscope.cpp, строка 111 · function

```
void AudioWidgets::FAudioOscilloscope::StartProcessing()
```

AST · строки 111–117

```
113 Если (AudioSamplesDataProvider.IsValid())
115   Вызывает AudioSamplesDataProvider->StartProcessing()
```

<a id="sym-595740"></a>

## AudioWidgets::FAudioOscilloscope::StopProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscope.cpp, строка 119 · function

```
void AudioWidgets::FAudioOscilloscope::StopProcessing()
```

AST · строки 119–125

```
121 Если (AudioSamplesDataProvider.IsValid())
123   Вызывает AudioSamplesDataProvider->StopProcessing()
```

<a id="sym-595741"></a>

## AudioWidgets::FAudioOscilloscope::GetAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscope.cpp, строка 127 · function

```
UAudioBus * AudioWidgets::FAudioOscilloscope::GetAudioBus() const
```

Возвращает результат AudioBus.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает AudioBus.Get()
```

<a id="sym-595742"></a>

## AudioWidgets::FAudioOscilloscope::GetPanelWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscope.cpp, строка 132 · function

```
TSharedRef<SWidget> AudioWidgets::FAudioOscilloscope::GetPanelWidget() const
```

Возвращает результат OscilloscopePanelWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает OscilloscopePanelWidget.ToSharedRef()
```

<a id="sym-595743"></a>

## AudioWidgets::FAudioOscilloscope::SetAudioBusInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscope.cpp, строка 137 · function

```
void AudioWidgets::FAudioOscilloscope::SetAudioBusInfo(const FAudioBusInfo & AudioBusInfo)
```

AST · строки 137–142

```
139 Записывает в AudioBus значение TStrongObjectPtr(AudioBusInfo.AudioBus.Get())
140 Вызывает CreateDataProvider(AudioBusInfo.AudioDeviceId, RackUnitTimeWindowMs, RackUnitMaxTimeWindowMs, RackUnitAnalysisPeriodMs, RackUnitPanelLayoutType)
141 Вызывает CreateOscilloscopeWidget(AudioBusInfo.AudioBus->GetNumChannels(), RackUnitPanelLayoutType)
```

<a id="sym-595744"></a>

## AudioWidgets::FAudioOscilloscope::SpawnTab

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscope.cpp, строка 144 · function

```
TSharedRef<SDockTab> AudioWidgets::FAudioOscilloscope::SpawnTab(const FSpawnTabArgs & Args) const
```

AST · строки 144–152

```
146 Возвращает SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) .Label(RackUnitTypeInfo.DisplayName) [ GetPanelWidget() ]
```

<a id="sym-595745"></a>

## AudioWidgets::FAudioOscilloscope::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscope.cpp, строка 154 · function

```
TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioOscilloscope::MakeRackUnit(const FAudioAnalyzerRackUnitConstructParams & Params)
```

AST · строки 154–165

```
156 Возвращает MakeShared<FAudioOscilloscope>( Params.AudioBusInfo.AudioDeviceId, Params.AudioBusInfo.GetNumChannels(), RackUnitTimeWindowMs, RackUnitMaxTimeWindowMs, RackUnitAnalysisPeriodMs, RackUnitPanelLayoutType, &Params.StyleSet->GetWidgetStyle<FAudioOscilloscopePanelStyle>("AudioOscilloscope.PanelStyle"), Params.AudioBusInfo.AudioBus)
```

<a id="sym-595746"></a>

## UAudioOscilloscope::UAudioOscilloscope

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscopeUMG.cpp, строка 14 · function

```
UAudioOscilloscope::UAudioOscilloscope(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–30

```
15 Инициализирует — : Super(ObjectInitializer) , OscilloscopeStyle(FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioOscilloscopePanelStyle>("AudioOscilloscope.PanelStyle"))
18 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19   Записывает в AccessibleBehavior значение ESlateAccessibleBehavior::NotAccessible
20   Записывает в bCanChildrenBeAccessible значение false
23 Ветка препроцессора — #if !UE_SERVER
24   Если (!HasAnyFlags(RF_ClassDefaultObject))
26     Вызывает DummyAudioSamples.Init(0.0f, DummyMaxNumSamples)
27     Записывает в DummyDataView значение FFixedSampledSequenceView{ MakeArrayView(DummyAudioSamples.GetData(), DummyAudioSamples.Num()), DummyNumChannels, DummySampleRate }
```

<a id="sym-595747"></a>

## UAudioOscilloscope::CreateDummyOscilloscopeWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscopeUMG.cpp, строка 32 · function

```
void UAudioOscilloscope::CreateDummyOscilloscopeWidget()
```

AST · строки 32–37

```
34 Записывает в OscilloscopePanelWidget значение SNew(SAudioOscilloscopePanelWidget, DummyDataView, DummyNumChannels) .PanelLayoutType(PanelLayoutType) .PanelStyle(&OscilloscopeStyle)
```

<a id="sym-595748"></a>

## UAudioOscilloscope::CreateDataProvider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscopeUMG.cpp, строка 39 · function

```
void UAudioOscilloscope::CreateDataProvider()
```

AST · строки 39–56

```
41 Объявляет — UWorld* World = GetWorld();
42 Если (!World)
44   Завершает вызов без значения
47 Объявляет — const FAudioDeviceHandle AudioDevice = World->GetAudioDevice();
48 Если (!AudioDevice.IsValid())
50   Завершает вызов без значения
53 Объявляет — const uint32 NumChannelsToProvide = (PanelLayoutType == EAudioPanelLayoutType::Advanced) ? 1 : AudioBus->GetNumChannels();
55 Записывает в AudioSamplesDataProvider значение MakeShared<AudioWidgets::FWaveformAudioSamplesDataProvider>(AudioDevice.GetDeviceID(), AudioBus, NumChannelsToProvide, TimeWindowMs, MaxTimeWindowMs, AnalysisPeriodMs)
```

<a id="sym-595749"></a>

## UAudioOscilloscope::CreateOscilloscopeWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscopeUMG.cpp, строка 58 · function

```
void UAudioOscilloscope::CreateOscilloscopeWidget()
```

AST · строки 58–81

```
60 Вызывает check(AudioSamplesDataProvider)
62 Объявляет — using namespace AudioWidgets;
64 Объявляет — const FFixedSampledSequenceView SequenceView = AudioSamplesDataProvider->GetDataView();
66 Записывает в OscilloscopePanelWidget значение SNew(SAudioOscilloscopePanelWidget, SequenceView, AudioSamplesDataProvider->GetNumChannels()) .PanelLayoutType(PanelLayoutType) .PanelStyle(&OscilloscopeStyle)
71 Вызывает AudioSamplesDataProvider->OnDataViewGenerated.AddSP(OscilloscopePanelWidget.Get(), &SAudioOscilloscopePanelWidget::ReceiveSequenceView)
73 Если (PanelLayoutType == EAudioPanelLayoutType::Advanced)
75   Вызывает OscilloscopePanelWidget->OnSelectedChannelChanged.AddSP(AudioSamplesDataProvider.Get(), &FWaveformAudioSamplesDataProvider::SetChannelToAnalyze)
76   Вызывает OscilloscopePanelWidget->OnTriggerModeChanged.AddSP(AudioSamplesDataProvider.Get(), &FWaveformAudioSamplesDataProvider::SetTriggerMode)
77   Вызывает OscilloscopePanelWidget->OnTriggerThresholdChanged.AddSP(AudioSamplesDataProvider.Get(), &FWaveformAudioSamplesDataProvider::SetTriggerThreshold)
78   Вызывает OscilloscopePanelWidget->OnTimeWindowValueChanged.AddSP(AudioSamplesDataProvider.Get(), &FWaveformAudioSamplesDataProvider::SetTimeWindow)
79   Вызывает OscilloscopePanelWidget->OnAnalysisPeriodChanged.AddSP(AudioSamplesDataProvider.Get(), &FWaveformAudioSamplesDataProvider::SetAnalysisPeriod)
```

<a id="sym-595750"></a>

## UAudioOscilloscope::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscopeUMG.cpp, строка 83 · function

```
TSharedRef<SWidget> UAudioOscilloscope::RebuildWidget()
```

AST · строки 83–102

```
85 Записывает в TimeWindowMs значение FMath::Clamp(TimeWindowMs, 10.0f, MaxTimeWindowMs)
87 Если (!AudioBus)
89   Записывает в NumChannels значение DummyNumChannels
91   Вызывает CreateDummyOscilloscopeWidget()
93 Иначе
95   Записывает в NumChannels значение AudioBus->GetNumChannels()
97   Вызывает CreateDataProvider()
98   Вызывает CreateOscilloscopeWidget()
101 Возвращает OscilloscopePanelWidget.ToSharedRef()
```

<a id="sym-595751"></a>

## UAudioOscilloscope::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscopeUMG.cpp, строка 104 · function

```
void UAudioOscilloscope::SynchronizeProperties()
```

AST · строки 104–208

```
106 Вызывает Super::SynchronizeProperties()
108 Записывает в TimeWindowMs значение FMath::Clamp(TimeWindowMs, 10.0f, MaxTimeWindowMs)
110 Если (!AudioBus)
112   Записывает в NumChannels значение DummyNumChannels
114   Если (AudioSamplesDataProvider.IsValid())
116     Вызывает AudioSamplesDataProvider.Reset()
117     Вызывает CreateDummyOscilloscopeWidget()
120 Иначе
122   Если (!AudioSamplesDataProvider.IsValid() || AudioBus != AudioSamplesDataProvider->GetAudioBus() || AudioBus->GetNumChannels() != NumChannels)
124     Записывает в NumChannels значение AudioBus->GetNumChannels()
126     Вызывает CreateDataProvider()
127     Вызывает CreateOscilloscopeWidget()
131 Если (PanelLayoutType == EAudioPanelLayoutType::Advanced)
133   Записывает в ChannelToAnalyze значение FMath::Clamp(ChannelToAnalyze, 1, NumChannels)
136 Если (AudioSamplesDataProvider.IsValid())
138   Если (MaxTimeWindowMs != AudioSamplesDataProvider->GetMaxTimeWindowMs())
140     Вызывает AudioSamplesDataProvider->SetMaxTimeWindowMs(MaxTimeWindowMs)
143   Если (PanelLayoutType == EAudioPanelLayoutType::Advanced)
145     Вызывает AudioSamplesDataProvider->SetChannelToAnalyze(ChannelToAnalyze)
148   Если (CanTriggeringBeSet())
150     Вызывает AudioSamplesDataProvider->SetTriggerMode(TriggerMode)
151     Вызывает AudioSamplesDataProvider->SetTriggerThreshold(TriggerThreshold)
153   Иначе
155     Вызывает AudioSamplesDataProvider->SetTriggerMode(EAudioOscilloscopeTriggerMode::None)
158   Вызывает AudioSamplesDataProvider->SetTimeWindow(TimeWindowMs)
159   Вызывает AudioSamplesDataProvider->SetAnalysisPeriod(AnalysisPeriodMs)
161   Вызывает AudioSamplesDataProvider->RequestSequenceView(TRange<double>::Inclusive(0, 1))
164 Если (OscilloscopePanelWidget.IsValid())
166   Если (PanelLayoutType != OscilloscopePanelWidget->GetPanelLayoutType() && AudioSamplesDataProvider.IsValid())
168     Вызывает CreateOscilloscopeWidget()
171   Если (!AudioBus)
173     Записывает в DummyDataView значение FFixedSampledSequenceView{ MakeArrayView(DummyAudioSamples.GetData(), static_cast<int32>((TimeWindowMs / 1000.0f) * DummySampleRate)), DummyNumChannels, DummySampleRate}
174     Вызывает OscilloscopePanelWidget->ReceiveSequenceView(DummyDataView, 0)
177   Вызывает OscilloscopePanelWidget->UpdateSequenceRulerStyle(OscilloscopeStyle.TimeRulerStyle)
178   Вызывает OscilloscopePanelWidget->UpdateValueGridOverlayStyle(OscilloscopeStyle.ValueGridStyle)
179   Вызывает OscilloscopePanelWidget->UpdateSequenceViewerStyle(OscilloscopeStyle.WaveViewerStyle)
181   Вызывает OscilloscopePanelWidget->SetXAxisGridVisibility(bShowTimeGrid)
182   Вызывает OscilloscopePanelWidget->SetSequenceRulerDisplayUnit(TimeGridLabelsUnit)
184   Вызывает OscilloscopePanelWidget->SetYAxisGridVisibility(bShowAmplitudeGrid)
185   Вызывает OscilloscopePanelWidget->SetYAxisLabelsVisibility(bShowAmplitudeLabels)
186   Вызывает OscilloscopePanelWidget->SetValueGridOverlayDisplayUnit(AmplitudeGridLabelsUnit)
188   Вызывает OscilloscopePanelWidget->SetMaxTimeWindowMs(MaxTimeWindowMs)
190   Если (PanelLayoutType == EAudioPanelLayoutType::Advanced)
192     Вызывает OscilloscopePanelWidget->SetChannelToAnalyze(ChannelToAnalyze)
195   Если (CanTriggeringBeSet())
197     Вызывает OscilloscopePanelWidget->SetTriggerMode(TriggerMode)
198     Вызывает OscilloscopePanelWidget->SetTriggerThreshold(TriggerThreshold)
200   Иначе
202     Вызывает OscilloscopePanelWidget->SetTriggerMode(EAudioOscilloscopeTriggerMode::None)
205   Вызывает OscilloscopePanelWidget->SetTimeWindow(TimeWindowMs)
206   Вызывает OscilloscopePanelWidget->SetAnalysisPeriod(AnalysisPeriodMs)
```

<a id="sym-595752"></a>

## UAudioOscilloscope::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscopeUMG.cpp, строка 210 · function

```
void UAudioOscilloscope::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 210–215

```
212 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
214 Вызывает OscilloscopePanelWidget.Reset()
```

<a id="sym-595753"></a>

## UAudioOscilloscope::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscopeUMG.cpp, строка 218 · function

```
const FText UAudioOscilloscope::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Audio", "Audio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает LOCTEXT("Audio", "Audio")
```

<a id="sym-595754"></a>

## UAudioOscilloscope::CanTriggeringBeSet

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscopeUMG.cpp, строка 224 · function

```
bool UAudioOscilloscope::CanTriggeringBeSet()
```

AST · строки 224–227

```
226 Возвращает PanelLayoutType == EAudioPanelLayoutType::Advanced || (PanelLayoutType == EAudioPanelLayoutType::Basic && NumChannels == 1)
```

<a id="sym-595755"></a>

## UAudioOscilloscope::StartProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscopeUMG.cpp, строка 229 · function

```
void UAudioOscilloscope::StartProcessing()
```

AST · строки 229–235

```
231 Если (AudioSamplesDataProvider.IsValid())
233   Вызывает AudioSamplesDataProvider->StartProcessing()
```

<a id="sym-595756"></a>

## UAudioOscilloscope::StopProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioOscilloscopeUMG.cpp, строка 237 · function

```
void UAudioOscilloscope::StopProcessing()
```

AST · строки 237–243

```
239 Если (AudioSamplesDataProvider.IsValid())
241   Вызывает AudioSamplesDataProvider->StopProcessing()
```

<a id="sym-595757"></a>

## UAudioRadialSlider::UAudioRadialSlider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 20 · function

```
UAudioRadialSlider::UAudioRadialSlider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–62

```
21 Инициализирует — : Super(ObjectInitializer)
23 Если (DefaultAudioRadialSliderStyle == nullptr)
25   Записывает в DefaultAudioRadialSliderStyle значение new FAudioRadialSliderStyle(FAudioRadialSliderStyle::GetDefault())
28 Записывает в WidgetStyle значение *DefaultAudioRadialSliderStyle
30 Ветка препроцессора — #if WITH_EDITOR
31   Если (EditorAudioRadialSliderStyle == nullptr)
33     Вызывает FModuleManager::LoadModuleChecked<FAudioWidgetsModule>("AudioWidgets")
34     Записывает в EditorAudioRadialSliderStyle значение new FAudioRadialSliderStyle(FSlateStyleRegistry::FindSlateStyle("AudioWidgetsStyle")->GetWidgetStyle<FAudioRadialSliderStyle>("AudioRadialSlider.Style"))
37   Если (IsEditorWidget())
39     Записывает в WidgetStyle значение *EditorAudioRadialSliderStyle
43 Записывает в Value значение 0.0f
44 Записывает в WidgetLayout значение EAudioRadialSliderLayout::Layout_LabelBottom
45 Записывает в CenterBackgroundColor значение FStyleColors::Recessed.GetSpecifiedColor()
46 Записывает в SliderProgressColor значение FStyleColors::White.GetSpecifiedColor()
47 Записывает в SliderBarColor значение FStyleColors::AccentGray.GetSpecifiedColor()
48 Записывает в TextLabelBackgroundColor значение FStyleColors::Recessed.GetSpecifiedColor()
49 Записывает в UnitsText значение FText::FromString("units")
50 Записывает в HandStartEndRatio значение FVector2D(0.0f, 1.0f)
51 Записывает в ShowLabelOnlyOnHover значение false
52 Записывает в ShowUnitsText значение true
53 Записывает в IsUnitsTextReadOnly значение true
54 Записывает в IsValueTextReadOnly значение false
55 Записывает в SliderThickness значение 5.0f
56 Записывает в OutputRange значение FVector2D(0.0f, 1.0f)
58 Ветка препроцессора — #if WITH_EDITORONLY_DATA
59   Записывает в AccessibleBehavior значение ESlateAccessibleBehavior::NotAccessible
60   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-595758"></a>

## UAudioRadialSlider::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 64 · function

```
float UAudioRadialSlider::GetOutputValue(const float InSliderValue)
```

Возвращает результат MyAudioRadialSlider->GetOutputValue с аргументами InSliderValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает MyAudioRadialSlider->GetOutputValue(InSliderValue)
```

<a id="sym-595759"></a>

## UAudioRadialSlider::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 69 · function

```
float UAudioRadialSlider::GetSliderValue(const float OutputValue)
```

Возвращает результат MyAudioRadialSlider->GetSliderValue с аргументами OutputValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает MyAudioRadialSlider->GetSliderValue(OutputValue)
```

<a id="sym-595760"></a>

## UAudioRadialSlider::SetWidgetLayout

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 74 · function

```
void UAudioRadialSlider::SetWidgetLayout(EAudioRadialSliderLayout InLayout)
```

AST · строки 74–81

```
76 Записывает в WidgetLayout значение InLayout
77 Если (MyAudioRadialSlider.IsValid())
79   Вызывает MyAudioRadialSlider->SetWidgetLayout(InLayout)
```

<a id="sym-595761"></a>

## UAudioRadialSlider::SetCenterBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 83 · function

```
void UAudioRadialSlider::SetCenterBackgroundColor(FLinearColor InValue)
```

AST · строки 83–90

```
85 Записывает в CenterBackgroundColor значение InValue
86 Если (MyAudioRadialSlider.IsValid())
88   Вызывает MyAudioRadialSlider->SetCenterBackgroundColor(InValue)
```

<a id="sym-595762"></a>

## UAudioRadialSlider::SetSliderProgressColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 92 · function

```
void UAudioRadialSlider::SetSliderProgressColor(FLinearColor InValue)
```

AST · строки 92–99

```
94 Записывает в SliderProgressColor значение InValue
95 Если (MyAudioRadialSlider.IsValid())
97   Вызывает MyAudioRadialSlider->SetSliderProgressColor(InValue)
```

<a id="sym-595763"></a>

## UAudioRadialSlider::SetSliderBarColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 101 · function

```
void UAudioRadialSlider::SetSliderBarColor(FLinearColor InValue)
```

AST · строки 101–108

```
103 Записывает в SliderBarColor значение InValue
104 Если (MyAudioRadialSlider.IsValid())
106   Вызывает MyAudioRadialSlider->SetSliderBarColor(InValue)
```

<a id="sym-595764"></a>

## UAudioRadialSlider::SetHandStartEndRatio

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 110 · function

```
void UAudioRadialSlider::SetHandStartEndRatio(const FVector2D InHandStartEndRatio)
```

AST · строки 110–117

```
112 Записывает в HandStartEndRatio значение InHandStartEndRatio
113 Если (MyAudioRadialSlider.IsValid())
115   Вызывает MyAudioRadialSlider->SetHandStartEndRatio(InHandStartEndRatio)
```

<a id="sym-595765"></a>

## UAudioRadialSlider::SetTextLabelBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 119 · function

```
void UAudioRadialSlider::SetTextLabelBackgroundColor(FSlateColor InColor)
```

AST · строки 119–126

```
121 Записывает в TextLabelBackgroundColor значение InColor.GetSpecifiedColor()
122 Если (MyAudioRadialSlider.IsValid())
124   Вызывает MyAudioRadialSlider->SetLabelBackgroundColor(InColor)
```

<a id="sym-595766"></a>

## UAudioRadialSlider::SetUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 128 · function

```
void UAudioRadialSlider::SetUnitsText(const FText Units)
```

AST · строки 128–135

```
130 Записывает в UnitsText значение Units
131 Если (MyAudioRadialSlider.IsValid())
133   Вызывает MyAudioRadialSlider->SetUnitsText(Units)
```

<a id="sym-595767"></a>

## UAudioRadialSlider::SetUnitsTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 137 · function

```
void UAudioRadialSlider::SetUnitsTextReadOnly(const bool bIsReadOnly)
```

AST · строки 137–144

```
139 Записывает в IsUnitsTextReadOnly значение bIsReadOnly
140 Если (MyAudioRadialSlider.IsValid())
142   Вызывает MyAudioRadialSlider->SetUnitsTextReadOnly(bIsReadOnly)
```

<a id="sym-595768"></a>

## UAudioRadialSlider::SetValueTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 146 · function

```
void UAudioRadialSlider::SetValueTextReadOnly(const bool bIsReadOnly)
```

AST · строки 146–153

```
148 Записывает в IsValueTextReadOnly значение bIsReadOnly
149 Если (MyAudioRadialSlider.IsValid())
151   Вызывает MyAudioRadialSlider->SetValueTextReadOnly(bIsReadOnly)
```

<a id="sym-595769"></a>

## UAudioRadialSlider::SetShowLabelOnlyOnHover

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 155 · function

```
void UAudioRadialSlider::SetShowLabelOnlyOnHover(const bool bShowLabelOnlyOnHover)
```

AST · строки 155–162

```
157 Записывает в ShowLabelOnlyOnHover значение bShowLabelOnlyOnHover
158 Если (MyAudioRadialSlider.IsValid())
160   Вызывает MyAudioRadialSlider->SetShowLabelOnlyOnHover(bShowLabelOnlyOnHover)
```

<a id="sym-595770"></a>

## UAudioRadialSlider::SetShowUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 164 · function

```
void UAudioRadialSlider::SetShowUnitsText(const bool bShowUnitsText)
```

AST · строки 164–171

```
166 Записывает в ShowUnitsText значение bShowUnitsText
167 Если (MyAudioRadialSlider.IsValid())
169   Вызывает MyAudioRadialSlider->SetShowUnitsText(bShowUnitsText)
```

<a id="sym-595771"></a>

## UAudioRadialSlider::SetSliderThickness

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 173 · function

```
void UAudioRadialSlider::SetSliderThickness(const float InThickness)
```

AST · строки 173–180

```
175 Записывает в SliderThickness значение InThickness
176 Если (MyAudioRadialSlider.IsValid())
178   Вызывает MyAudioRadialSlider->SetSliderThickness(InThickness)
```

<a id="sym-595772"></a>

## UAudioRadialSlider::SetOutputRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 182 · function

```
void UAudioRadialSlider::SetOutputRange(const FVector2D InOutputRange)
```

AST · строки 182–189

```
184 Записывает в OutputRange значение InOutputRange
185 Если (MyAudioRadialSlider.IsValid())
187   Вызывает MyAudioRadialSlider->SetOutputRange(InOutputRange)
```

<a id="sym-595773"></a>

## UAudioRadialSlider::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 191 · function

```
void UAudioRadialSlider::SynchronizeProperties()
```

AST · строки 191–208

```
193 Вызывает Super::SynchronizeProperties()
195 Вызывает MyAudioRadialSlider->SetCenterBackgroundColor(CenterBackgroundColor)
196 Вызывает MyAudioRadialSlider->SetWidgetLayout(WidgetLayout)
197 Вызывает MyAudioRadialSlider->SetLabelBackgroundColor(TextLabelBackgroundColor)
198 Вызывает MyAudioRadialSlider->SetSliderProgressColor(SliderProgressColor)
199 Вызывает MyAudioRadialSlider->SetSliderBarColor(SliderBarColor)
200 Вызывает MyAudioRadialSlider->SetHandStartEndRatio(HandStartEndRatio)
201 Вызывает MyAudioRadialSlider->SetUnitsText(UnitsText)
202 Вызывает MyAudioRadialSlider->SetUnitsTextReadOnly(IsUnitsTextReadOnly)
203 Вызывает MyAudioRadialSlider->SetValueTextReadOnly(IsValueTextReadOnly)
204 Вызывает MyAudioRadialSlider->SetShowLabelOnlyOnHover(ShowLabelOnlyOnHover)
205 Вызывает MyAudioRadialSlider->SetShowUnitsText(ShowUnitsText)
206 Вызывает MyAudioRadialSlider->SetSliderThickness(SliderThickness)
207 Вызывает MyAudioRadialSlider->SetOutputRange(OutputRange)
```

<a id="sym-595774"></a>

## UAudioRadialSlider::HandleOnValueChanged

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 210 · function

```
void UAudioRadialSlider::HandleOnValueChanged(float InValue)
```

Передаёт управление OnValueChanged.Broadcast с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает OnValueChanged.Broadcast(InValue)
```

<a id="sym-595775"></a>

## UAudioRadialSlider::HandleOnMouseCaptureBegin

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 215 · function

```
void UAudioRadialSlider::HandleOnMouseCaptureBegin()
```

Передаёт управление OnMouseCaptureBegin.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает OnMouseCaptureBegin.Broadcast()
```

<a id="sym-595776"></a>

## UAudioRadialSlider::HandleOnMouseCaptureEnd

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 220 · function

```
void UAudioRadialSlider::HandleOnMouseCaptureEnd()
```

Передаёт управление OnMouseCaptureEnd.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает OnMouseCaptureEnd.Broadcast()
```

<a id="sym-595777"></a>

## UAudioRadialSlider::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 226 · function

```
const FText UAudioRadialSlider::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Audio", "Audio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает LOCTEXT("Audio", "Audio")
```

<a id="sym-595778"></a>

## UAudioRadialSlider::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 232 · function

```
void UAudioRadialSlider::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 232–237

```
234 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
236 Вызывает MyAudioRadialSlider.Reset()
```

<a id="sym-595779"></a>

## UAudioRadialSlider::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 239 · function

```
TSharedRef<SWidget> UAudioRadialSlider::RebuildWidget()
```

AST · строки 239–248

```
241 Записывает в MyAudioRadialSlider значение SNew(SAudioRadialSlider) .Style(&WidgetStyle) .OnValueChanged(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnValueChanged)) .OnMouseCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureBegin)) .OnMouseCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureEnd))
247 Возвращает MyAudioRadialSlider.ToSharedRef()
```

<a id="sym-595780"></a>

## UAudioVolumeRadialSlider::UAudioVolumeRadialSlider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 251 · function

```
UAudioVolumeRadialSlider::UAudioVolumeRadialSlider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 251–256

```
252 Инициализирует — : Super(ObjectInitializer)
254 Вызывает Super::SetUnitsText(FText::FromString("dB"))
255 Записывает в OutputRange значение FVector2D(-12.0f, 0.0f)
```

<a id="sym-595781"></a>

## UAudioVolumeRadialSlider::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 258 · function

```
TSharedRef<SWidget> UAudioVolumeRadialSlider::RebuildWidget()
```

AST · строки 258–267

```
260 Записывает в MyAudioRadialSlider значение SNew(SAudioVolumeRadialSlider) .Style(&WidgetStyle) .OnValueChanged(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnValueChanged)) .OnMouseCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureBegin)) .OnMouseCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureEnd))
266 Возвращает MyAudioRadialSlider.ToSharedRef()
```

<a id="sym-595782"></a>

## UAudioFrequencyRadialSlider::UAudioFrequencyRadialSlider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 270 · function

```
UAudioFrequencyRadialSlider::UAudioFrequencyRadialSlider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 270–275

```
271 Инициализирует — : Super(ObjectInitializer)
273 Вызывает Super::SetUnitsText(FText::FromString("Hz"))
274 Записывает в OutputRange значение FVector2D(MIN_FILTER_FREQUENCY, MAX_FILTER_FREQUENCY)
```

<a id="sym-595783"></a>

## UAudioFrequencyRadialSlider::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioRadialSlider.cpp, строка 277 · function

```
TSharedRef<SWidget> UAudioFrequencyRadialSlider::RebuildWidget()
```

AST · строки 277–286

```
279 Записывает в MyAudioRadialSlider значение SNew(SAudioFrequencyRadialSlider) .Style(&WidgetStyle) .OnValueChanged(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnValueChanged)) .OnMouseCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureBegin)) .OnMouseCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureEnd))
285 Возвращает MyAudioRadialSlider.ToSharedRef()
```

<a id="sym-595784"></a>

## UAudioSliderBase::UAudioSliderBase

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 17 · function

```
UAudioSliderBase::UAudioSliderBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–64

```
18 Инициализирует — : Super(ObjectInitializer)
20 Если (DefaultAudioSliderStyle == nullptr)
22   Записывает в DefaultAudioSliderStyle значение new FAudioSliderStyle(FAudioSliderStyle::GetDefault())
25   Вызывает DefaultAudioSliderStyle->UnlinkColors()
28 Записывает в WidgetStyle значение *DefaultAudioSliderStyle
30 Ветка препроцессора — #if WITH_EDITOR
31   Если (EditorAudioSliderStyle == nullptr)
33     Вызывает FModuleManager::LoadModuleChecked<FAudioWidgetsModule>("AudioWidgets")
34     Записывает в EditorAudioSliderStyle значение new FAudioSliderStyle(FSlateStyleRegistry::FindSlateStyle("AudioWidgetsStyle")->GetWidgetStyle<FAudioSliderStyle>("AudioSlider.Style"))
37     Вызывает EditorAudioSliderStyle->UnlinkColors()
40   Если (IsEditorWidget())
42     Записывает в WidgetStyle значение *EditorAudioSliderStyle
47 Записывает в Value значение 0.0f
48 Записывает в UnitsText значение FText::FromString("units")
49 Записывает в ShowLabelOnlyOnHover значение false
50 Записывает в ShowUnitsText значение true
51 Записывает в IsUnitsTextReadOnly значение true
52 Записывает в IsValueTextReadOnly значение false
53 Записывает в Orientation значение Orient_Vertical
54 Записывает в TextLabelBackgroundColor значение FStyleColors::Recessed.GetSpecifiedColor()
55 Записывает в SliderBackgroundColor значение FStyleColors::Recessed.GetSpecifiedColor()
56 Записывает в SliderBarColor значение FStyleColors::Black.GetSpecifiedColor()
57 Записывает в SliderThumbColor значение FStyleColors::AccentGray.GetSpecifiedColor()
58 Записывает в WidgetBackgroundColor значение FStyleColors::Transparent.GetSpecifiedColor()
60 Ветка препроцессора — #if WITH_EDITORONLY_DATA
61   Записывает в AccessibleBehavior значение ESlateAccessibleBehavior::NotAccessible
62   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-595785"></a>

## UAudioSliderBase::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 66 · function

```
void UAudioSliderBase::SynchronizeProperties()
```

AST с фрагментами · строки 66–94

```
68 Вызывает Super::SynchronizeProperties()
70 Если (MyAudioSlider.IsValid())
72   Вызывает MyAudioSlider->SetLabelBackgroundColor(TextLabelBackgroundColor)
73   Вызывает MyAudioSlider->SetUnitsText(UnitsText)
74   Вызывает MyAudioSlider->SetUnitsTextReadOnly(IsUnitsTextReadOnly)
75   Вызывает MyAudioSlider->SetValueTextReadOnly(IsValueTextReadOnly)
76   Вызывает MyAudioSlider->SetShowLabelOnlyOnHover(ShowLabelOnlyOnHover)
77   Вызывает MyAudioSlider->SetShowUnitsText(ShowUnitsText)
78   Вызывает MyAudioSlider->SetOrientation(Orientation)
79   Вызывает MyAudioSlider->SetSliderBackgroundColor(SliderBackgroundColor)
80   Вызывает MyAudioSlider->SetSliderBarColor(SliderBarColor)
81   Вызывает MyAudioSlider->SetSliderThumbColor(SliderThumbColor)
82   Вызывает MyAudioSlider->SetWidgetBackgroundColor(WidgetBackgroundColor)
84   Объявляет — TAttribute<float> ValueBinding = PROPERTY_BINDING(float, Value);
85   Если (ValueBinding.IsBound())
87     Вызывает MyAudioSlider->SetSliderValue(ValueBinding)
89   Иначе
91     Вызывает MyAudioSlider->SetSliderValue(Value)
```

<a id="sym-595786"></a>

## UAudioSliderBase::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 96 · function

```
void UAudioSliderBase::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 96–101

```
98 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
100 Вызывает MyAudioSlider.Reset()
```

<a id="sym-595787"></a>

## UAudioSliderBase::HandleOnValueChanged

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 103 · function

```
void UAudioSliderBase::HandleOnValueChanged(float InValue)
```

AST · строки 103–107

```
105 Записывает в Value значение InValue
106 Вызывает OnValueChanged.Broadcast(InValue)
```

<a id="sym-595788"></a>

## UAudioSliderBase::HandleOnMouseCaptureBegin

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 109 · function

```
void UAudioSliderBase::HandleOnMouseCaptureBegin()
```

Передаёт управление OnMouseCaptureBegin.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает OnMouseCaptureBegin.Broadcast()
```

<a id="sym-595789"></a>

## UAudioSliderBase::HandleOnMouseCaptureEnd

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 114 · function

```
void UAudioSliderBase::HandleOnMouseCaptureEnd()
```

Передаёт управление OnMouseCaptureEnd.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает OnMouseCaptureEnd.Broadcast()
```

<a id="sym-595790"></a>

## UAudioSliderBase::SetTextLabelBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 119 · function

```
void UAudioSliderBase::SetTextLabelBackgroundColor(FSlateColor InColor)
```

AST · строки 119–126

```
121 Записывает в TextLabelBackgroundColor значение InColor.GetSpecifiedColor()
122 Если (MyAudioSlider.IsValid())
124   Вызывает MyAudioSlider->SetLabelBackgroundColor(InColor)
```

<a id="sym-595791"></a>

## UAudioSliderBase::SetUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 128 · function

```
void UAudioSliderBase::SetUnitsText(const FText Units)
```

AST · строки 128–135

```
130 Записывает в UnitsText значение Units
131 Если (MyAudioSlider.IsValid())
133   Вызывает MyAudioSlider->SetUnitsText(Units)
```

<a id="sym-595792"></a>

## UAudioSliderBase::SetUnitsTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 137 · function

```
void UAudioSliderBase::SetUnitsTextReadOnly(const bool bIsReadOnly)
```

AST · строки 137–144

```
139 Записывает в IsUnitsTextReadOnly значение bIsReadOnly
140 Если (MyAudioSlider.IsValid())
142   Вызывает MyAudioSlider->SetUnitsTextReadOnly(bIsReadOnly)
```

<a id="sym-595793"></a>

## UAudioSliderBase::SetValueTextReadOnly

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 146 · function

```
void UAudioSliderBase::SetValueTextReadOnly(const bool bIsReadOnly)
```

AST · строки 146–153

```
148 Записывает в IsValueTextReadOnly значение bIsReadOnly
149 Если (MyAudioSlider.IsValid())
151   Вызывает MyAudioSlider->SetValueTextReadOnly(bIsReadOnly)
```

<a id="sym-595794"></a>

## UAudioSliderBase::SetShowLabelOnlyOnHover

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 155 · function

```
void UAudioSliderBase::SetShowLabelOnlyOnHover(const bool bShowLabelOnlyOnHover)
```

AST · строки 155–162

```
157 Записывает в ShowLabelOnlyOnHover значение bShowLabelOnlyOnHover
158 Если (MyAudioSlider.IsValid())
160   Вызывает MyAudioSlider->SetShowLabelOnlyOnHover(bShowLabelOnlyOnHover)
```

<a id="sym-595795"></a>

## UAudioSliderBase::SetShowUnitsText

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 164 · function

```
void UAudioSliderBase::SetShowUnitsText(const bool bShowUnitsText)
```

AST · строки 164–171

```
166 Записывает в ShowUnitsText значение bShowUnitsText
167 Если (MyAudioSlider.IsValid())
169   Вызывает MyAudioSlider->SetShowUnitsText(bShowUnitsText)
```

<a id="sym-595796"></a>

## UAudioSliderBase::GetOutputValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 173 · function

```
float UAudioSliderBase::GetOutputValue(const float InSliderValue)
```

Возвращает результат MyAudioSlider->GetOutputValue с аргументами InSliderValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает MyAudioSlider->GetOutputValue(InSliderValue)
```

<a id="sym-595797"></a>

## UAudioSliderBase::GetLinValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 178 · function

```
float UAudioSliderBase::GetLinValue(const float OutputValue)
```

Возвращает результат GetSliderValue с аргументами OutputValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает GetSliderValue(OutputValue)
```

<a id="sym-595798"></a>

## UAudioSliderBase::GetSliderValue

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 183 · function

```
float UAudioSliderBase::GetSliderValue(const float OutputValue)
```

Возвращает результат MyAudioSlider->GetSliderValue с аргументами OutputValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает MyAudioSlider->GetSliderValue(OutputValue)
```

<a id="sym-595799"></a>

## UAudioSliderBase::SetSliderBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 188 · function

```
void UAudioSliderBase::SetSliderBackgroundColor(FLinearColor InValue)
```

AST · строки 188–195

```
190 Записывает в SliderBackgroundColor значение InValue
191 Если (MyAudioSlider.IsValid())
193   Вызывает MyAudioSlider->SetSliderBackgroundColor(InValue)
```

<a id="sym-595800"></a>

## UAudioSliderBase::SetSliderBarColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 197 · function

```
void UAudioSliderBase::SetSliderBarColor(FLinearColor InValue)
```

AST · строки 197–204

```
199 Записывает в SliderBarColor значение InValue
200 Если (MyAudioSlider.IsValid())
202   Вызывает MyAudioSlider->SetSliderBarColor(InValue)
```

<a id="sym-595801"></a>

## UAudioSliderBase::SetSliderThumbColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 206 · function

```
void UAudioSliderBase::SetSliderThumbColor(FLinearColor InValue)
```

AST · строки 206–213

```
208 Записывает в SliderThumbColor значение InValue
209 Если (MyAudioSlider.IsValid())
211   Вызывает MyAudioSlider->SetSliderThumbColor(InValue)
```

<a id="sym-595802"></a>

## UAudioSliderBase::SetWidgetBackgroundColor

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 215 · function

```
void UAudioSliderBase::SetWidgetBackgroundColor(FLinearColor InValue)
```

AST · строки 215–222

```
217 Записывает в WidgetBackgroundColor значение InValue
218 Если (MyAudioSlider.IsValid())
220   Вызывает MyAudioSlider->SetWidgetBackgroundColor(InValue)
```

<a id="sym-595803"></a>

## UAudioSliderBase::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 224 · function

```
TSharedRef<SWidget> UAudioSliderBase::RebuildWidget()
```

AST · строки 224–233

```
226 Записывает в MyAudioSlider значение SNew(SAudioSliderBase) .Style(&WidgetStyle) .OnValueChanged(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnValueChanged)) .OnMouseCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureBegin)) .OnMouseCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureEnd))
232 Возвращает MyAudioSlider.ToSharedRef()
```

<a id="sym-595804"></a>

## UAudioSliderBase::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 237 · function

```
const FText UAudioSliderBase::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Audio", "Audio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает LOCTEXT("Audio", "Audio")
```

<a id="sym-595805"></a>

## UAudioSlider::UAudioSlider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 245 · function

```
UAudioSlider::UAudioSlider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 245–248

```
246 Инициализирует — : Super(ObjectInitializer)
247 Пустое тело функции.
```

<a id="sym-595806"></a>

## UAudioSlider::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 250 · function

```
void UAudioSlider::SynchronizeProperties()
```

AST · строки 250–256

```
252 Вызывает UAudioSliderBase::SynchronizeProperties()
254 Вызывает StaticCastSharedPtr<SAudioSlider>(MyAudioSlider)->SetLinToOutputCurve(LinToOutputCurve)
255 Вызывает StaticCastSharedPtr<SAudioSlider>(MyAudioSlider)->SetOutputToLinCurve(OutputToLinCurve)
```

<a id="sym-595807"></a>

## UAudioSlider::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 258 · function

```
TSharedRef<SWidget> UAudioSlider::RebuildWidget()
```

AST · строки 258–267

```
260 Записывает в MyAudioSlider значение SNew(SAudioSlider) .Style(&WidgetStyle) .OnValueChanged(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnValueChanged)) .OnMouseCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureBegin)) .OnMouseCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureEnd))
266 Возвращает MyAudioSlider.ToSharedRef()
```

<a id="sym-595808"></a>

## UAudioVolumeSlider::UAudioVolumeSlider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 270 · function

```
UAudioVolumeSlider::UAudioVolumeSlider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 270–274

```
271 Инициализирует — : Super(ObjectInitializer)
273 Вызывает Super::SetUnitsText(FText::FromString("dB"))
```

<a id="sym-595809"></a>

## UAudioVolumeSlider::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 276 · function

```
TSharedRef<SWidget> UAudioVolumeSlider::RebuildWidget()
```

AST · строки 276–286

```
278 Записывает в MyAudioSlider значение SNew(SAudioVolumeSlider) .OnValueChanged(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnValueChanged)) .OnMouseCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureBegin)) .OnMouseCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureEnd))
282 Записывает в LinToOutputCurve значение StaticCastSharedPtr<SAudioSlider>(MyAudioSlider)->GetLinToOutputCurve()
283 Записывает в OutputToLinCurve значение StaticCastSharedPtr<SAudioSlider>(MyAudioSlider)->GetOutputToLinCurve()
285 Возвращает MyAudioSlider.ToSharedRef()
```

<a id="sym-595810"></a>

## UAudioFrequencySlider::UAudioFrequencySlider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 289 · function

```
UAudioFrequencySlider::UAudioFrequencySlider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 289–294

```
290 Инициализирует — : Super(ObjectInitializer) , OutputRange(FVector2D(MIN_FILTER_FREQUENCY, MAX_FILTER_FREQUENCY))
293 Вызывает Super::SetUnitsText(FText::FromString("Hz"))
```

<a id="sym-595811"></a>

## UAudioFrequencySlider::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSlider.cpp, строка 296 · function

```
TSharedRef<SWidget> UAudioFrequencySlider::RebuildWidget()
```

AST · строки 296–306

```
298 Записывает в MyAudioSlider значение SNew(SAudioFrequencySlider) .Style(&WidgetStyle) .OnValueChanged(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnValueChanged)) .OnMouseCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureBegin)) .OnMouseCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureEnd))
303 Вызывает StaticCastSharedPtr<SAudioFrequencySlider>(MyAudioSlider)->SetOutputRange(OutputRange)
305 Возвращает MyAudioSlider.ToSharedRef()
```

<a id="sym-595812"></a>

## AudioWidgets::AudioSpectrogramPrivate::FRackUnitSettingsHelper::FRackUnitSettingsHelper

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 24 · function

```
AudioWidgets::AudioSpectrogramPrivate::FRackUnitSettingsHelper::FRackUnitSettingsHelper(const FProperty & InSettingsProperty)
```

AST · строки 24–28

```
25 Инициализирует — : SettingsProperty(InSettingsProperty)
26 Пустое тело функции.
```

<a id="sym-595813"></a>

## AudioWidgets::AudioSpectrogramPrivate::FRackUnitSettingsHelper::GetRackUnitSettings

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 30 · function

```
FSpectrogramRackUnitSettings * AudioWidgets::AudioSpectrogramPrivate::FRackUnitSettingsHelper::GetRackUnitSettings() const
```

AST · строки 30–34

```
32 Объявляет — UObject* EditorSettingsObject = GetEditorSettingsObject();
33 Возвращает SettingsProperty.ContainerPtrToValuePtr<FSpectrogramRackUnitSettings>(EditorSettingsObject)
```

<a id="sym-595814"></a>

## AudioWidgets::AudioSpectrogramPrivate::FRackUnitSettingsHelper::SaveConfig

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 36 · function

```
void AudioWidgets::AudioSpectrogramPrivate::FRackUnitSettingsHelper::SaveConfig() const
```

AST · строки 36–39

```
38 Вызывает GetEditorSettingsObject()->SaveConfig()
```

<a id="sym-595815"></a>

## AudioWidgets::AudioSpectrogramPrivate::FRackUnitSettingsHelper::GetEditorSettingsObject

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 42 · function

```
UObject * AudioWidgets::AudioSpectrogramPrivate::FRackUnitSettingsHelper::GetEditorSettingsObject() const
```

AST · строки 42–45

```
44 Возвращает SettingsProperty.GetOwnerClass()->GetDefaultObject()
```

<a id="sym-595816"></a>

## AudioWidgets::FAudioSpectrogram::FAudioSpectrogram

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 59 · function

```
AudioWidgets::FAudioSpectrogram::FAudioSpectrogram(const FAudioSpectrogramParams & Params)
```

AST · строки 59–100

```
60 Инициализирует — : SpectrumAnalysisSettings(NewObject<USynesthesiaSpectrumAnalysisSettings>()) , ConstantQSettings(NewObject<UConstantQSettings>()) , Widget(SNew(SAudioSpectrogram) .Clipping(EWidgetClipping::ClipToBounds) .FrequencyAxisScale(Params.FrequencyAxisScale) .FrequencyAxisPixelBucketMode(Params.FrequencyAxisPixelBucketMode) .ColorMap(Params.ColorMap) .Orientation(Params.Orientation) .FillBackground(true) .OnFrequencyAxisPixelBucketModeMenuEntryClicked(Params.OnFrequencyAxisPixelBucketModeMenuEntryClicked) .OnFrequencyAxisScaleMenuEntryClicked(Params.OnFrequencyAxisScaleMenuEntryClicked) .OnColorMapMenuEntryClicked(Params.OnColorMapMenuEntryClicked) .OnOrientationMenuEntryClicked(Params.OnOrientationMenuEntryClicked) ) , AnalyzerType(Params.AnalyzerType) , FFTAnalyzerFFTSize(Params.FFTAnalyzerFFTSize) , CQTAnalyzerFFTSize(Params.CQTAnalyzerFFTSize) , OnAnalyzerTypeMenuEntryClicked(Params.OnAnalyzerTypeMenuEntryClicked) , OnFFTAnalyzerFFTSizeMenuEntryClicked(Params.OnFFTAnalyzerFFTSizeMenuEntryClicked) , OnCQTAnalyzerFFTSizeMenuEntryClicked(Params.OnCQTAnalyzerFFTSizeMenuEntryClicked)
81 Записывает в SpectrumAnalysisSettings->SpectrumType значение EAudioSpectrumType::PowerSpectrum
82 Записывает в SpectrumAnalysisSettings->FFTSize значение FFTAnalyzerFFTSize.Get()
83 Записывает в SpectrumAnalysisSettings->WindowType значение EFFTWindowType::Blackman
84 Записывает в SpectrumAnalysisSettings->bDownmixToMono значение true
86 Записывает в ConstantQSettings->SpectrumType значение EAudioSpectrumType::PowerSpectrum
87 Записывает в ConstantQSettings->NumBandsPerOctave значение 6.0f
88 Записывает в ConstantQSettings->NumBands значение 61
89 Записывает в ConstantQSettings->StartingFrequencyHz значение 20000.0f * FMath::Pow(0.5f, (ConstantQSettings->NumBands - 1) / ConstantQSettings->NumBandsPerOctave)
90 Записывает в ConstantQSettings->FFTSize значение CQTAnalyzerFFTSize.Get()
91 Записывает в ConstantQSettings->WindowType значение EFFTWindowType::Blackman
92 Записывает в ConstantQSettings->bDownmixToMono значение true
93 Записывает в ConstantQSettings->BandWidthStretch значение 2.0f
95 Записывает в ContextMenuExtension значение Widget->AddContextMenuExtension(EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateRaw(this, &FAudioSpectrogram::ExtendSpectrumPlotContextMenu))
97 Записывает в ActiveTimer значение Widget->RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateRaw(this, &FAudioSpectrogram::Update))
99 Вызывает Init(Params.NumChannels, Params.AudioDeviceId, Params.ExternalAudioBus)
```

<a id="sym-595817"></a>

## AudioWidgets::FAudioSpectrogram::~FAudioSpectrogram

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 102 · function

```
AudioWidgets::FAudioSpectrogram::~FAudioSpectrogram()
```

AST · строки 102–115

```
104 Вызывает Teardown()
106 Если (ContextMenuExtension.IsValid())
108   Вызывает Widget->RemoveContextMenuExtension(ContextMenuExtension.ToSharedRef())
111 Если (ActiveTimer.IsValid())
113   Вызывает Widget->UnRegisterActiveTimer(ActiveTimer.ToSharedRef())
```

<a id="sym-595818"></a>

## AudioWidgets::FAudioSpectrogram::GetAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 117 · function

```
UAudioBus * AudioWidgets::FAudioSpectrogram::GetAudioBus() const
```

Возвращает результат AudioBus.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает AudioBus.Get()
```

<a id="sym-595819"></a>

## AudioWidgets::FAudioSpectrogram::GetWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 122 · function

```
TSharedRef<SWidget> AudioWidgets::FAudioSpectrogram::GetWidget() const
```

Возвращает результат Widget->AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Widget->AsShared()
```

<a id="sym-595820"></a>

## AudioWidgets::FAudioSpectrogram::Init

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 127 · function

```
void AudioWidgets::FAudioSpectrogram::Init(int32 InNumChannels,Audio::FDeviceId InAudioDeviceId,TObjectPtr<UAudioBus> InExternalAudioBus)
```

AST · строки 127–147

```
129 Вызывает Teardown()
131 Записывает в AudioDeviceId значение InAudioDeviceId
134 Если (AudioDeviceId != FAudioBusInfo::InvalidAudioDeviceId)
136   Вызывает check(InNumChannels > 0)
138   Записывает в bUseExternalAudioBus значение InExternalAudioBus != nullptr
139   Записывает в AudioBus значение bUseExternalAudioBus ? TStrongObjectPtr(InExternalAudioBus.Get()) : TStrongObjectPtr(NewObject<UAudioBus>())
140   Записывает в AudioBus->AudioBusChannels значение EAudioBusChannels(InNumChannels - 1)
142   Вызывает CreateSynesthesiaSpectrumAnalyzer()
143   Вызывает CreateConstantQAnalyzer()
145   Вызывает StartAnalyzing(AnalyzerType.Get())
```

<a id="sym-595821"></a>

## AudioWidgets::FAudioSpectrogram::StartAnalyzing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 149 · function

```
void AudioWidgets::FAudioSpectrogram::StartAnalyzing(const EAudioSpectrumAnalyzerType InAnalyzerType)
```

AST · строки 149–166

```
151 Вызывает ensure(!ActiveAnalyzerType.IsSet())
153 Выбор ветви — switch (InAnalyzerType)
155   Ветка EAudioSpectrumAnalyzerType::FFT
156     Вызывает SpectrumAnalyzer->StartAnalyzing(AudioDeviceId, AudioBus.Get())
157     Выходит из ближайшего цикла или switch — break;
158   Ветка EAudioSpectrumAnalyzerType::CQT
159     Вызывает ConstantQAnalyzer->StartAnalyzing(AudioDeviceId, AudioBus.Get())
160     Выходит из ближайшего цикла или switch — break;
161   Ветка default
162     Выходит из ближайшего цикла или switch — break;
165 Записывает в ActiveAnalyzerType значение InAnalyzerType
```

<a id="sym-595822"></a>

## AudioWidgets::FAudioSpectrogram::StopAnalyzing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 168 · function

```
void AudioWidgets::FAudioSpectrogram::StopAnalyzing()
```

AST · строки 168–185

```
170 Вызывает ensure(ActiveAnalyzerType.IsSet())
172 Выбор ветви — switch (ActiveAnalyzerType.GetValue())
174   Ветка EAudioSpectrumAnalyzerType::FFT
175     Вызывает SpectrumAnalyzer->StopAnalyzing()
176     Выходит из ближайшего цикла или switch — break;
177   Ветка EAudioSpectrumAnalyzerType::CQT
178     Вызывает ConstantQAnalyzer->StopAnalyzing()
179     Выходит из ближайшего цикла или switch — break;
180   Ветка default
181     Выходит из ближайшего цикла или switch — break;
184 Вызывает ActiveAnalyzerType.Reset()
```

<a id="sym-595823"></a>

## AudioWidgets::FAudioSpectrogram::OnSpectrumResults

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 187 · function

```
void AudioWidgets::FAudioSpectrogram::OnSpectrumResults(USynesthesiaSpectrumAnalyzer * InSpectrumAnalyzer,int32 ChannelIndex,const TArray<FSynesthesiaSpectrumResults> & InSpectrumResultsArray)
```

AST · строки 187–206

```
189 Если (ActiveAnalyzerType == EAudioSpectrumAnalyzerType::FFT && InSpectrumAnalyzer == SpectrumAnalyzer.Get())
191   Перебор — for (const FSynesthesiaSpectrumResults& SpectrumResults : InSpectrumResultsArray)
194     Объявляет — float SampleRate = 48000.0f;
195     Если (const FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
197       Если (const FAudioDevice* AudioDevice = AudioDeviceManager->GetAudioDeviceRaw(AudioDeviceId))
199         Записывает в SampleRate значение AudioDevice->GetSampleRate()
203     Вызывает Widget->AddFrame(SpectrumResults, SpectrumAnalysisSettings->SpectrumType, SampleRate)
```

<a id="sym-595824"></a>

## AudioWidgets::FAudioSpectrogram::OnConstantQResults

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 208 · function

```
void AudioWidgets::FAudioSpectrogram::OnConstantQResults(UConstantQAnalyzer * InSpectrumAnalyzer,int32 ChannelIndex,const TArray<FConstantQResults> & InSpectrumResultsArray)
```

AST · строки 208–217

```
210 Если (ActiveAnalyzerType == EAudioSpectrumAnalyzerType::CQT && InSpectrumAnalyzer == ConstantQAnalyzer.Get())
212   Перебор — for (const FConstantQResults& SpectrumResults : InSpectrumResultsArray)
214     Вызывает Widget->AddFrame(SpectrumResults, ConstantQSettings->StartingFrequencyHz, ConstantQSettings->NumBandsPerOctave, ConstantQSettings->SpectrumType)
```

<a id="sym-595825"></a>

## AudioWidgets::FAudioSpectrogram::Teardown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 219 · function

```
void AudioWidgets::FAudioSpectrogram::Teardown()
```

AST · строки 219–254

```
221 Если (UObjectInitialized())
223   Если (SpectrumAnalyzer.IsValid() && SpectrumAnalyzer->IsValidLowLevel())
225     Если (ActiveAnalyzerType == EAudioSpectrumAnalyzerType::FFT)
227       Вызывает SpectrumAnalyzer->StopAnalyzing()
230     Вызывает ReleaseSynesthesiaSpectrumAnalyzer()
233   Если (ConstantQAnalyzer.IsValid() && ConstantQAnalyzer->IsValidLowLevel())
235     Если (ActiveAnalyzerType == EAudioSpectrumAnalyzerType::CQT)
237       Вызывает ConstantQAnalyzer->StopAnalyzing()
240     Вызывает ReleaseConstantQAnalyzer()
244 Вызывает SpectrumResultsDelegateHandle.Reset()
245 Вызывает SpectrumAnalyzer.Reset()
247 Вызывает ConstantQResultsDelegateHandle.Reset()
248 Вызывает ConstantQAnalyzer.Reset()
250 Вызывает ActiveAnalyzerType.Reset()
252 Вызывает AudioBus.Reset()
253 Записывает в bUseExternalAudioBus значение false
```

<a id="sym-595826"></a>

## AudioWidgets::FAudioSpectrogram::ExtendSpectrumPlotContextMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 256 · function

```
void AudioWidgets::FAudioSpectrogram::ExtendSpectrumPlotContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 256–268

```
258 Вызывает MenuBuilder.BeginSection("AnalyzerSettings", LOCTEXT("AnalyzerSettings", "Analyzer Settings"))
259 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AnalyzerType", "Analyzer Type"), FText(), FNewMenuDelegate::CreateSP(this, &FAudioSpectrogram::BuildAnalyzerTypeSubMenu))
263 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("FFTSize", "FFT Size"), FText(), FNewMenuDelegate::CreateSP(this, &FAudioSpectrogram::BuildFFTSizeSubMenu))
267 Вызывает MenuBuilder.EndSection()
```

<a id="sym-595827"></a>

## AudioWidgets::FAudioSpectrogram::BuildAnalyzerTypeSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 270 · function

```
void AudioWidgets::FAudioSpectrogram::BuildAnalyzerTypeSubMenu(FMenuBuilder & SubMenu)
```

AST с фрагментами · строки 270–302

```
272 Объявляет — const UEnum* EnumClass = StaticEnum<EAudioSpectrumAnalyzerType>();
273 Объявляет — const int32 NumEnumValues = EnumClass->NumEnums() - 1;
274 Цикл — for (int32 Index = 0; Index < NumEnumValues; Index++)
276   Объявляет — const auto EnumValue = static_cast<EAudioSpectrumAnalyzerType>(EnumClass->GetValueByIndex(Index));
278   Фрагмент с неоднозначным синтаксисом — SubMenu.AddMenuEntry( EnumClass->GetDisplayNameTextByIndex(Index),
280   Ветка препроцессора — #if WITH_EDITOR
281     Операция — EnumClass->GetToolTipTextByIndex(Index), #else FText(), #endif FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this, EnumValue]() { if (!AnalyzerType.IsBound()) { AnalyzerType = EnumValue; } OnAnalyzerTypeMenuEntryClicked.ExecuteIfBound(EnumValue); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, EnumValue]() { return (AnalyzerType.Get() == EnumValue); }) ), NAME_None, EUserInterfaceActionType::ToggleButton
```

<a id="sym-595828"></a>

## AudioWidgets::FAudioSpectrogram::BuildAnalyzerTypeSubMenu::__anon566e196d0102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 288 · function

```
AudioWidgets::FAudioSpectrogram::BuildAnalyzerTypeSubMenu::__anon566e196d0102()
```

Лямбда AST · строки 288–295

```
287 Захват лямбды — [this, EnumValue]
289 Если (!AnalyzerType.IsBound())
291   Записывает в AnalyzerType значение EnumValue
294 Вызывает OnAnalyzerTypeMenuEntryClicked.ExecuteIfBound(EnumValue)
```

<a id="sym-595829"></a>

## AudioWidgets::FAudioSpectrogram::BuildAnalyzerTypeSubMenu::__anon566e196d0202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 297 · function

```
AudioWidgets::FAudioSpectrogram::BuildAnalyzerTypeSubMenu::__anon566e196d0202()
```

Лямбда AST · строки 297–297

```
297 Захват лямбды — [this, EnumValue]
297 Возвращает (AnalyzerType.Get() == EnumValue)
```

<a id="sym-595830"></a>

## AudioWidgets::FAudioSpectrogram::BuildFFTSizeSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 304 · function

```
void AudioWidgets::FAudioSpectrogram::BuildFFTSizeSubMenu(FMenuBuilder & SubMenu)
```

AST с фрагментами · строки 304–379

```
308 Если (AnalyzerType.Get() == EAudioSpectrumAnalyzerType::FFT)
310   Объявляет — const UEnum* EnumClass = StaticEnum<EFFTSize>();
311   Объявляет — const int32 NumEnumValues = EnumClass->NumEnums() - 1;
312   Цикл — for (int32 Index = 0; Index < NumEnumValues; Index++)
314     Объявляет — const auto EnumValue = static_cast<EFFTSize>(EnumClass->GetValueByIndex(Index));
315     Если (EnumValue == EFFTSize::DefaultSize)
318       Переходит к следующей итерации — continue;
321     Фрагмент с неоднозначным синтаксисом — SubMenu.AddMenuEntry( EnumClass->GetDisplayNameTextByIndex(Index),
323     Ветка препроцессора — #if WITH_EDITOR
324       Операция — EnumClass->GetToolTipTextByIndex(Index), #else FText(), #endif FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this, EnumValue]() { if (!FFTAnalyzerFFTSize.IsBound()) { FFTAnalyzerFFTSize = EnumValue; } OnFFTAnalyzerFFTSizeMenuEntryClicked.ExecuteIfBound(EnumValue); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, EnumValue]() { return (FFTAnalyzerFFTSize.Get() == EnumValue); }) ), NAME_None, EUserInterfaceActionType::ToggleButton
346 Иначе
346   Если (AnalyzerType.Get() == EAudioSpectrumAnalyzerType::CQT)
348     Объявляет — const UEnum* EnumClass = StaticEnum<EConstantQFFTSizeEnum>();
349     Объявляет — const int32 NumEnumValues = EnumClass->NumEnums() - 1;
350     Цикл — for (int32 Index = 0; Index < NumEnumValues; Index++)
352       Объявляет — const auto EnumValue = static_cast<EConstantQFFTSizeEnum>(EnumClass->GetValueByIndex(Index));
354       Фрагмент с неоднозначным синтаксисом — SubMenu.AddMenuEntry( EnumClass->GetDisplayNameTextByIndex(Index),
356       Ветка препроцессора — #if WITH_EDITOR
357         Операция — EnumClass->GetToolTipTextByIndex(Index), #else FText(), #endif FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this, EnumValue]() { if (!CQTAnalyzerFFTSize.IsBound()) { CQTAnalyzerFFTSize = EnumValue; } OnCQTAnalyzerFFTSizeMenuEntryClicked.ExecuteIfBound(EnumValue); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, EnumValue]() { return (CQTAnalyzerFFTSize.Get() == EnumValue); }) ), NAME_None, EUserInterfaceActionType::ToggleButton
```

<a id="sym-595831"></a>

## AudioWidgets::FAudioSpectrogram::BuildFFTSizeSubMenu::__anon566e196d0302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 331 · function

```
AudioWidgets::FAudioSpectrogram::BuildFFTSizeSubMenu::__anon566e196d0302()
```

Лямбда AST · строки 331–338

```
330 Захват лямбды — [this, EnumValue]
332 Если (!FFTAnalyzerFFTSize.IsBound())
334   Записывает в FFTAnalyzerFFTSize значение EnumValue
337 Вызывает OnFFTAnalyzerFFTSizeMenuEntryClicked.ExecuteIfBound(EnumValue)
```

<a id="sym-595832"></a>

## AudioWidgets::FAudioSpectrogram::BuildFFTSizeSubMenu::__anon566e196d0402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 340 · function

```
AudioWidgets::FAudioSpectrogram::BuildFFTSizeSubMenu::__anon566e196d0402()
```

Лямбда AST · строки 340–340

```
340 Захват лямбды — [this, EnumValue]
340 Возвращает (FFTAnalyzerFFTSize.Get() == EnumValue)
```

<a id="sym-595833"></a>

## AudioWidgets::FAudioSpectrogram::BuildFFTSizeSubMenu::__anon566e196d0502

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 364 · function

```
AudioWidgets::FAudioSpectrogram::BuildFFTSizeSubMenu::__anon566e196d0502()
```

Лямбда AST · строки 364–371

```
363 Захват лямбды — [this, EnumValue]
365 Если (!CQTAnalyzerFFTSize.IsBound())
367   Записывает в CQTAnalyzerFFTSize значение EnumValue
370 Вызывает OnCQTAnalyzerFFTSizeMenuEntryClicked.ExecuteIfBound(EnumValue)
```

<a id="sym-595834"></a>

## AudioWidgets::FAudioSpectrogram::BuildFFTSizeSubMenu::__anon566e196d0602

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 373 · function

```
AudioWidgets::FAudioSpectrogram::BuildFFTSizeSubMenu::__anon566e196d0602()
```

Лямбда AST · строки 373–373

```
373 Захват лямбды — [this, EnumValue]
373 Возвращает (CQTAnalyzerFFTSize.Get() == EnumValue)
```

<a id="sym-595835"></a>

## AudioWidgets::FAudioSpectrogram::Update

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 381 · function

```
EActiveTimerReturnType AudioWidgets::FAudioSpectrogram::Update(double InCurrentTime,float InDeltaTime)
```

AST · строки 381–419

```
383 Если (AudioDeviceId == FAudioBusInfo::InvalidAudioDeviceId)
386   Вызывает ensure(!ActiveAnalyzerType.IsSet())
387   Возвращает EActiveTimerReturnType::Continue
390 Объявляет — const EAudioSpectrumAnalyzerType RequiredAnalyzerType = AnalyzerType.Get();
391 Объявляет — const EFFTSize FFTAnalyzerRequiredFFTSize = FFTAnalyzerFFTSize.Get();
392 Объявляет — const EConstantQFFTSizeEnum CQTAnalyzerRequiredFFTSize = CQTAnalyzerFFTSize.Get();
394 Объявляет — const bool bRequiredAnalyzerTypeChanged = (ActiveAnalyzerType != RequiredAnalyzerType);
395 Объявляет — const bool bFFTAnalyzerRequiredFFTSizeChanged = (SpectrumAnalysisSettings->FFTSize != FFTAnalyzerRequiredFFTSize);
396 Объявляет — const bool bCQTAnalyzerRequiredFFTSizeChanged = (ConstantQSettings->FFTSize != CQTAnalyzerRequiredFFTSize);
397 Если (bRequiredAnalyzerTypeChanged || bFFTAnalyzerRequiredFFTSizeChanged || bCQTAnalyzerRequiredFFTSizeChanged)
399   Вызывает StopAnalyzing()
401   Если (bFFTAnalyzerRequiredFFTSizeChanged)
403     Вызывает ReleaseSynesthesiaSpectrumAnalyzer()
404     Записывает в SpectrumAnalysisSettings->FFTSize значение FFTAnalyzerRequiredFFTSize
405     Вызывает CreateSynesthesiaSpectrumAnalyzer()
408   Если (bCQTAnalyzerRequiredFFTSizeChanged)
410     Вызывает ReleaseConstantQAnalyzer()
411     Записывает в ConstantQSettings->FFTSize значение CQTAnalyzerRequiredFFTSize
412     Вызывает CreateConstantQAnalyzer()
415   Вызывает StartAnalyzing(RequiredAnalyzerType)
418 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-595836"></a>

## AudioWidgets::FAudioSpectrogram::CreateSynesthesiaSpectrumAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 421 · function

```
void AudioWidgets::FAudioSpectrogram::CreateSynesthesiaSpectrumAnalyzer()
```

AST · строки 421–429

```
423 Вызывает ensure(!SpectrumAnalyzer.IsValid())
424 Вызывает ensure(!SpectrumResultsDelegateHandle.IsValid())
426 Записывает в SpectrumAnalyzer значение TStrongObjectPtr(NewObject<USynesthesiaSpectrumAnalyzer>())
427 Записывает в SpectrumAnalyzer->Settings значение SpectrumAnalysisSettings.Get()
428 Записывает в SpectrumResultsDelegateHandle значение SpectrumAnalyzer->OnSpectrumResultsNative.AddRaw(this, &FAudioSpectrogram::OnSpectrumResults)
```

<a id="sym-595837"></a>

## AudioWidgets::FAudioSpectrogram::ReleaseSynesthesiaSpectrumAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 431 · function

```
void AudioWidgets::FAudioSpectrogram::ReleaseSynesthesiaSpectrumAnalyzer()
```

AST · строки 431–440

```
433 Если (ensure(SpectrumAnalyzer.IsValid() && SpectrumResultsDelegateHandle.IsValid()))
435   Вызывает SpectrumAnalyzer->OnSpectrumResultsNative.Remove(SpectrumResultsDelegateHandle)
438 Вызывает SpectrumResultsDelegateHandle.Reset()
439 Вызывает SpectrumAnalyzer.Reset()
```

<a id="sym-595838"></a>

## AudioWidgets::FAudioSpectrogram::CreateConstantQAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 442 · function

```
void AudioWidgets::FAudioSpectrogram::CreateConstantQAnalyzer()
```

AST · строки 442–447

```
444 Записывает в ConstantQAnalyzer значение TStrongObjectPtr(NewObject<UConstantQAnalyzer>())
445 Записывает в ConstantQAnalyzer->Settings значение ConstantQSettings.Get()
446 Записывает в ConstantQResultsDelegateHandle значение ConstantQAnalyzer->OnConstantQResultsNative.AddRaw(this, &FAudioSpectrogram::OnConstantQResults)
```

<a id="sym-595839"></a>

## AudioWidgets::FAudioSpectrogram::ReleaseConstantQAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 449 · function

```
void AudioWidgets::FAudioSpectrogram::ReleaseConstantQAnalyzer()
```

AST · строки 449–458

```
451 Если (ensure(ConstantQAnalyzer.IsValid() && ConstantQResultsDelegateHandle.IsValid()))
453   Вызывает ConstantQAnalyzer->OnConstantQResultsNative.Remove(ConstantQResultsDelegateHandle)
456 Вызывает ConstantQResultsDelegateHandle.Reset()
457 Вызывает ConstantQAnalyzer.Reset()
```

<a id="sym-595840"></a>

## AudioWidgets::FAudioSpectrogram::SpawnTab

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 460 · function

```
TSharedRef<SDockTab> AudioWidgets::FAudioSpectrogram::SpawnTab(const FSpawnTabArgs & Args) const
```

AST · строки 460–468

```
462 Возвращает SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) .Label(RackUnitTypeInfo.DisplayName) [ GetWidget() ]
```

<a id="sym-595841"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 470 · function

```
TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioSpectrogram::MakeRackUnit(const FAudioAnalyzerRackUnitConstructParams & Params)
```

AST · строки 470–555

```
472 Объявляет — using namespace AudioSpectrogramPrivate;
474 Объявляет — FAudioSpectrogramParams AnalyzerParams;
475 Записывает в AnalyzerParams.NumChannels значение Params.AudioBusInfo.GetNumChannels()
476 Записывает в AnalyzerParams.AudioDeviceId значение Params.AudioBusInfo.AudioDeviceId
477 Записывает в AnalyzerParams.ExternalAudioBus значение Params.AudioBusInfo.AudioBus
479 Если (Params.EditorSettingsClass != nullptr)
482   Объявляет — const FProperty* SpectrogramSettingsProperty = Params.EditorSettingsClass->FindPropertyByName("SpectrogramSettings");
483   Если (SpectrogramSettingsProperty != nullptr)
485     Объявляет — const FRackUnitSettingsHelper SettingsHelper(*SpectrogramSettingsProperty);
487     Вызывает AnalyzerParams.AnalyzerType.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings()->AnalyzerType; })
491     Вызывает AnalyzerParams.FFTAnalyzerFFTSize.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings()->FFTAnalyzerFFTSize; })
495     Вызывает AnalyzerParams.CQTAnalyzerFFTSize.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings()->CQTAnalyzerFFTSize; })
499     Вызывает AnalyzerParams.FrequencyAxisPixelBucketMode.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings()->PixelPlotMode; })
503     Вызывает AnalyzerParams.FrequencyAxisScale.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings()->FrequencyScale; })
507     Вызывает AnalyzerParams.ColorMap.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings()->ColorMap; })
511     Вызывает AnalyzerParams.Orientation.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings()->Orientation; })
516     Вызывает AnalyzerParams.OnAnalyzerTypeMenuEntryClicked.BindLambda([=](EAudioSpectrumAnalyzerType SelectedValue) { SettingsHelper.GetRackUnitSettings()->AnalyzerType = SelectedValue; SettingsHelper.SaveConfig(); })
521     Вызывает AnalyzerParams.OnFFTAnalyzerFFTSizeMenuEntryClicked.BindLambda([=](EFFTSize SelectedValue) { SettingsHelper.GetRackUnitSettings()->FFTAnalyzerFFTSize = SelectedValue; SettingsHelper.SaveConfig(); })
526     Вызывает AnalyzerParams.OnCQTAnalyzerFFTSizeMenuEntryClicked.BindLambda([=](EConstantQFFTSizeEnum SelectedValue) { SettingsHelper.GetRackUnitSettings()->CQTAnalyzerFFTSize = SelectedValue; SettingsHelper.SaveConfig(); })
531     Вызывает AnalyzerParams.OnFrequencyAxisPixelBucketModeMenuEntryClicked.BindLambda([=](EAudioSpectrogramFrequencyAxisPixelBucketMode SelectedValue) { SettingsHelper.GetRackUnitSettings()->PixelPlotMode = SelectedValue; SettingsHelper.SaveConfig(); })
536     Вызывает AnalyzerParams.OnFrequencyAxisScaleMenuEntryClicked.BindLambda([=](EAudioSpectrogramFrequencyAxisScale SelectedValue) { SettingsHelper.GetRackUnitSettings()->FrequencyScale = SelectedValue; SettingsHelper.SaveConfig(); })
541     Вызывает AnalyzerParams.OnColorMapMenuEntryClicked.BindLambda([=](EAudioColorGradient SelectedValue) { SettingsHelper.GetRackUnitSettings()->ColorMap = SelectedValue; SettingsHelper.SaveConfig(); })
546     Вызывает AnalyzerParams.OnOrientationMenuEntryClicked.BindLambda([=](EOrientation SelectedValue) { SettingsHelper.GetRackUnitSettings()->Orientation = SelectedValue; SettingsHelper.SaveConfig(); })
554 Возвращает MakeShared<FAudioSpectrogram>(AnalyzerParams)
```

<a id="sym-595842"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0702

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 488 · function

```
AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0702()
```

Лямбда AST · строки 488–490

```
487 Захват лямбды — [=]
489 Возвращает SettingsHelper.GetRackUnitSettings()->AnalyzerType
```

<a id="sym-595843"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0802

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 492 · function

```
AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0802()
```

Лямбда AST · строки 492–494

```
491 Захват лямбды — [=]
493 Возвращает SettingsHelper.GetRackUnitSettings()->FFTAnalyzerFFTSize
```

<a id="sym-595844"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0902

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 496 · function

```
AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0902()
```

Лямбда AST · строки 496–498

```
495 Захват лямбды — [=]
497 Возвращает SettingsHelper.GetRackUnitSettings()->CQTAnalyzerFFTSize
```

<a id="sym-595845"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0a02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 500 · function

```
AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0a02()
```

Лямбда AST · строки 500–502

```
499 Захват лямбды — [=]
501 Возвращает SettingsHelper.GetRackUnitSettings()->PixelPlotMode
```

<a id="sym-595846"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0b02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 504 · function

```
AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0b02()
```

Лямбда AST · строки 504–506

```
503 Захват лямбды — [=]
505 Возвращает SettingsHelper.GetRackUnitSettings()->FrequencyScale
```

<a id="sym-595847"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0c02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 508 · function

```
AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0c02()
```

Лямбда AST · строки 508–510

```
507 Захват лямбды — [=]
509 Возвращает SettingsHelper.GetRackUnitSettings()->ColorMap
```

<a id="sym-595848"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0d02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 512 · function

```
AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0d02()
```

Лямбда AST · строки 512–514

```
511 Захват лямбды — [=]
513 Возвращает SettingsHelper.GetRackUnitSettings()->Orientation
```

<a id="sym-595849"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0e02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 517 · function

```
AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0e02(EAudioSpectrumAnalyzerType SelectedValue)
```

Лямбда AST · строки 517–520

```
516 Захват лямбды — [=]
518 Записывает в SettingsHelper.GetRackUnitSettings()->AnalyzerType значение SelectedValue
519 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595850"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0f02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 522 · function

```
AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d0f02(EFFTSize SelectedValue)
```

Лямбда AST · строки 522–525

```
521 Захват лямбды — [=]
523 Записывает в SettingsHelper.GetRackUnitSettings()->FFTAnalyzerFFTSize значение SelectedValue
524 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595851"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d1002

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 527 · function

```
AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d1002(EConstantQFFTSizeEnum SelectedValue)
```

Лямбда AST · строки 527–530

```
526 Захват лямбды — [=]
528 Записывает в SettingsHelper.GetRackUnitSettings()->CQTAnalyzerFFTSize значение SelectedValue
529 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595852"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d1102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 532 · function

```
AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d1102(EAudioSpectrogramFrequencyAxisPixelBucketMode SelectedValue)
```

Лямбда AST · строки 532–535

```
531 Захват лямбды — [=]
533 Записывает в SettingsHelper.GetRackUnitSettings()->PixelPlotMode значение SelectedValue
534 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595853"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d1202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 537 · function

```
AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d1202(EAudioSpectrogramFrequencyAxisScale SelectedValue)
```

Лямбда AST · строки 537–540

```
536 Захват лямбды — [=]
538 Записывает в SettingsHelper.GetRackUnitSettings()->FrequencyScale значение SelectedValue
539 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595854"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d1302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 542 · function

```
AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d1302(EAudioColorGradient SelectedValue)
```

Лямбда AST · строки 542–545

```
541 Захват лямбды — [=]
543 Записывает в SettingsHelper.GetRackUnitSettings()->ColorMap значение SelectedValue
544 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595855"></a>

## AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d1402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogram.cpp, строка 547 · function

```
AudioWidgets::FAudioSpectrogram::MakeRackUnit::__anon566e196d1402(EOrientation SelectedValue)
```

Лямбда AST · строки 547–550

```
546 Захват лямбды — [=]
548 Записывает в SettingsHelper.GetRackUnitSettings()->Orientation значение SelectedValue
549 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595856"></a>

## FAudioSpectrogramRenderTransformHelper::FAudioSpectrogramRenderTransformHelper

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 19 · function

```
FAudioSpectrogramRenderTransformHelper::FAudioSpectrogramRenderTransformHelper(const FAudioSpectrogramViewportRenderParams & RenderParams,const bool bSpectrumDataHasLogSpacedFreqencies,const float SpectrumDataMinFrequency,const float SpectrumDataMaxFrequency)
```

AST · строки 19–24

```
20 Инициализирует — : PixelToFreqTransform(RenderParams.FrequencyAxisScale, RenderParams.NumPixelsPerRow, RenderParams.ViewMinFrequency, RenderParams.ViewMaxFrequency) , FreqToDataPosTransform(bSpectrumDataHasLogSpacedFreqencies, SpectrumDataMinFrequency, SpectrumDataMaxFrequency)
22 Пустое тело функции.
```

<a id="sym-595857"></a>

## FAudioSpectrogramRenderTransformHelper::PixelToNormalizedDataPos

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 27 · function

```
float FAudioSpectrogramRenderTransformHelper::PixelToNormalizedDataPos(const float Pixel) const
```

AST · строки 27–31

```
29 Объявляет — const float Frequency = PixelToFreqTransform.PixelToFrequency(Pixel);
30 Возвращает FreqToDataPosTransform.FrequencyToNormalizedDataPos(Frequency)
```

<a id="sym-595858"></a>

## FAudioSpectrogramRenderTransformHelper::GetDesiredMipSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 34 · function

```
float FAudioSpectrogramRenderTransformHelper::GetDesiredMipSize(const int Pixel) const
```

AST · строки 34–41

```
36 Объявляет — const float NormalizedDataPosLo = PixelToNormalizedDataPos(float(Pixel) - 0.5f);
37 Объявляет — const float NormalizedDataPosHi = PixelToNormalizedDataPos(float(Pixel) + 0.5f);
38 Объявляет — const float NormalizedDataPosDelta = FMath::Abs(NormalizedDataPosHi - NormalizedDataPosLo);
39 Объявляет — constexpr float MinDelta = 1.0f / float(1 << 24);
40 Возвращает 1.0f / FMath::Max(NormalizedDataPosDelta, MinDelta)
```

<a id="sym-595859"></a>

## FAudioSpectrogramRenderTransformHelper::FPixelToFreqTransform::FPixelToFreqTransform

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 50 · function

```
FAudioSpectrogramRenderTransformHelper::FPixelToFreqTransform::FPixelToFreqTransform(const EAudioSpectrogramFrequencyAxisScale InFrequencyAxisScale,const int NumPixelsPerRow,const float InViewMinFrequency,const float InViewMaxFrequency)
```

AST · строки 50–56

```
51 Инициализирует — : FrequencyAxisScale(InFrequencyAxisScale) , TransformedViewMinFrequency(ForwardTransformFrequency(InViewMinFrequency)) , ScalingValue((ForwardTransformFrequency(InViewMaxFrequency) - TransformedViewMinFrequency) / float(NumPixelsPerRow - 1))
55 Вызывает check(NumPixelsPerRow >= 2)
```

<a id="sym-595860"></a>

## FAudioSpectrogramRenderTransformHelper::FPixelToFreqTransform::PixelToFrequency

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 58 · function

```
float FAudioSpectrogramRenderTransformHelper::FPixelToFreqTransform::PixelToFrequency(const float Index) const
```

AST · строки 58–62

```
60 Объявляет — const float TransformedFrequency = TransformedViewMinFrequency + (Index * ScalingValue);
61 Возвращает InverseTransformFrequency(TransformedFrequency)
```

<a id="sym-595861"></a>

## FAudioSpectrogramRenderTransformHelper::FPixelToFreqTransform::ForwardTransformFrequency

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 65 · function

```
float FAudioSpectrogramRenderTransformHelper::FPixelToFreqTransform::ForwardTransformFrequency(const float Frequency) const
```

AST · строки 65–68

```
67 Возвращает (FrequencyAxisScale == EAudioSpectrogramFrequencyAxisScale::Logarithmic) ? FMath::Loge(Frequency) : Frequency
```

<a id="sym-595862"></a>

## FAudioSpectrogramRenderTransformHelper::FPixelToFreqTransform::InverseTransformFrequency

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 70 · function

```
float FAudioSpectrogramRenderTransformHelper::FPixelToFreqTransform::InverseTransformFrequency(const float TransformedFrequency) const
```

AST · строки 70–73

```
72 Возвращает (FrequencyAxisScale == EAudioSpectrogramFrequencyAxisScale::Logarithmic) ? FMath::Exp(TransformedFrequency) : TransformedFrequency
```

<a id="sym-595863"></a>

## FAudioSpectrogramRenderTransformHelper::FFreqToDataPosTransform::FFreqToDataPosTransform

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 86 · function

```
FAudioSpectrogramRenderTransformHelper::FFreqToDataPosTransform::FFreqToDataPosTransform(const bool bInSpectrumDataHasLogSpacedFreqencies,const float InSpectrumDataMinFrequency,const float InSpectrumDataMaxFrequency)
```

AST · строки 86–92

```
87 Инициализирует — : bSpectrumDataHasLogSpacedFreqencies(bInSpectrumDataHasLogSpacedFreqencies) , TransformedSpectrumDataMinFrequency(TransformFrequency(InSpectrumDataMinFrequency)) , ScalingValue(1.0f / (TransformFrequency(InSpectrumDataMaxFrequency) - TransformedSpectrumDataMinFrequency))
91 Вызывает check(InSpectrumDataMaxFrequency != InSpectrumDataMinFrequency)
```

<a id="sym-595864"></a>

## FAudioSpectrogramRenderTransformHelper::FFreqToDataPosTransform::FrequencyToNormalizedDataPos

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 94 · function

```
float FAudioSpectrogramRenderTransformHelper::FFreqToDataPosTransform::FrequencyToNormalizedDataPos(const float Frequency) const
```

AST · строки 94–97

```
96 Возвращает ScalingValue * (TransformFrequency(Frequency) - TransformedSpectrumDataMinFrequency)
```

<a id="sym-595865"></a>

## FAudioSpectrogramRenderTransformHelper::FFreqToDataPosTransform::TransformFrequency

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 100 · function

```
float FAudioSpectrogramRenderTransformHelper::FFreqToDataPosTransform::TransformFrequency(const float Frequency) const
```

AST · строки 100–103

```
102 Возвращает (bSpectrumDataHasLogSpacedFreqencies) ? FMath::Loge(Frequency) : Frequency
```

<a id="sym-595866"></a>

## FAudioSpectrogramViewport::FAudioSpectrogramViewport

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 116 · function

```
FAudioSpectrogramViewport::FAudioSpectrogramViewport()
```

Передаёт управление ensure с аргументами RenderParams.NumRows == 0. Сам вызов записан как отдельная инструкция.

AST · строки 116–120

```
119 Вызывает ensure(RenderParams.NumRows == 0)
```

<a id="sym-595867"></a>

## FAudioSpectrogramViewport::~FAudioSpectrogramViewport

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 122 · function

```
FAudioSpectrogramViewport::~FAudioSpectrogramViewport()
```

AST · строки 122–138

```
125 Если (UpdatableTexture != nullptr)
127   Если (FSlateApplication::IsInitialized())
129     Если (FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer())
131       Вызывает Renderer->ReleaseUpdatableTexture(UpdatableTexture)
135   Записывает в UpdatableTexture значение nullptr
136   Записывает в UpdatableTexturePixelFormat значение PF_Unknown
```

<a id="sym-595868"></a>

## FAudioSpectrogramViewport::GetSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 140 · function

```
FIntPoint FAudioSpectrogramViewport::GetSize() const
```

AST · строки 140–149

```
142 Объявляет — const FSlateShaderResource* SlateResource = GetViewportRenderTargetTexture();
143 Если (SlateResource != nullptr)
145   Возвращает FIntPoint(SlateResource->GetWidth(), SlateResource->GetHeight())
148 Возвращает FIntPoint::ZeroValue
```

<a id="sym-595869"></a>

## FAudioSpectrogramViewport::SetRenderParams

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 151 · function

```
void FAudioSpectrogramViewport::SetRenderParams(const FAudioSpectrogramViewportRenderParams & InRenderParams)
```

AST · строки 151–175

```
153 Если (RenderParams.NumRows != InRenderParams.NumRows || RenderParams.NumPixelsPerRow != InRenderParams.NumPixelsPerRow || RenderParams.ViewMinFrequency != InRenderParams.ViewMinFrequency || RenderParams.ViewMaxFrequency != InRenderParams.ViewMaxFrequency || RenderParams.ColorMapMinSoundLevel != InRenderParams.ColorMapMinSoundLevel || RenderParams.ColorMapMaxSoundLevel != InRenderParams.ColorMapMaxSoundLevel || RenderParams.ColorMap != InRenderParams.ColorMap || RenderParams.FrequencyAxisScale != InRenderParams.FrequencyAxisScale || RenderParams.FrequencyAxisPixelBucketMode != InRenderParams.FrequencyAxisPixelBucketMode)
163   Записывает в RenderParams значение InRenderParams
165   Если (History.Num() > RenderParams.NumRows)
168     Объявляет — const int ExcessFrames = History.Num() - RenderParams.NumRows;
169     Вызывает History.PopFront(ExcessFrames)
173   Вызывает UpdateTextureData(true)
```

<a id="sym-595870"></a>

## FAudioSpectrogramViewport::AddFrame

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 177 · function

```
void FAudioSpectrogramViewport::AddFrame(const FAudioSpectrogramFrameData & SpectrogramFrameData)
```

AST · строки 177–195

```
179 Если (RenderParams.NumRows == 0)
181   Завершает вызов без значения
184 Если (History.Num() == RenderParams.NumRows)
187   Вызывает History.PopFront()
191 Вызывает History.Emplace(SpectrogramFrameData, RenderParams.FrequencyAxisPixelBucketMode)
194 Вызывает UpdateTextureData()
```

<a id="sym-595871"></a>

## FAudioSpectrogramViewport::UpdateTextureData

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 197 · function

```
void FAudioSpectrogramViewport::UpdateTextureData(const bool bInvalidateCachedPixelData)
```

AST · строки 197–254

```
199 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioSpectrogramViewport::UpdateTextureData)
202 Объявляет — const int32 Width = RenderParams.NumPixelsPerRow;
203 Объявляет — const int32 Height = RenderParams.NumRows;
205 Если (UpdatableTexture == nullptr)
208   Если (FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer())
210     Записывает в UpdatableTexture значение Renderer->CreateUpdatableTexture(Width, Height)
211     Записывает в UpdatableTexturePixelFormat значение Renderer->GetSlateRecommendedColorFormat()
215 Если (UpdatableTexture != nullptr)
218   Объявляет — TArray<uint8> RawData;
221   Вызывает check(UpdatableTexturePixelFormat != PF_Unknown)
222   Объявляет — const int32 BytesPerPixel = GPixelFormats[UpdatableTexturePixelFormat].BlockBytes;
223   Объявляет — const int32 BytesPerRow = Width * BytesPerPixel;
224   Объявляет — const int32 SizeInBytes = Height * BytesPerRow;
225   Вызывает RawData.AddZeroed(SizeInBytes)
228   Если (ensure(BytesPerPixel == sizeof(FColor) && UpdatableTexturePixelFormat == PF_B8G8R8A8))
231     Вызывает check(History.Num() <= Height)
232     Объявляет — const int32 NumSkipRows = Height - History.Num();
233     Цикл — for (int32 RowIndex = NumSkipRows; RowIndex < Height; RowIndex++)
235       Объявляет — FHistoryFrameData& HistoryFrameData = History[RowIndex - NumSkipRows];
238       Если (HistoryFrameData.GetCachedPixels().Num() != Width || bInvalidateCachedPixelData)
240         Вызывает HistoryFrameData.UpdateCachedPixels(RenderParams)
244       Объявляет — const TConstArrayView<FColor> CachedPixels = HistoryFrameData.GetCachedPixels();
245       Вызывает check(CachedPixels.Num() == Width)
246       Вызывает memcpy(&RawData[RowIndex * BytesPerRow], CachedPixels.GetData(), BytesPerRow)
251   Объявляет — FSlateTextureData* BulkData = new FSlateTextureData(Width, Height, BytesPerPixel, MoveTemp(RawData));
252   Вызывает UpdatableTexture->UpdateTextureThreadSafeWithTextureData(BulkData)
```

<a id="sym-595872"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::FHistoryFrameData

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 258 · function

```
FAudioSpectrogramViewport::FHistoryFrameData::FHistoryFrameData(const FAudioSpectrogramFrameData & SpectrogramFrameData,const EAudioSpectrogramFrequencyAxisPixelBucketMode InFrequencyAxisPixelBucketMode)
```

Границы Ctags · строки 258–285

```
266 Вызывает SetMipChainLengthUninitialized(InFrequencyAxisPixelBucketMode)
269 Выбор ветви — switch (SpectrogramFrameData.SpectrumType)
271   Ветка EAudioSpectrumType::MagnitudeSpectrum
272     Вызывает ArrayMagnitudeToDecibel(SpectrogramFrameData.SpectrumValues, SoundLevelsMipChain, -200.0f)
273     Выходит из ближайшего цикла или switch — break;
274   Ветка EAudioSpectrumType::PowerSpectrum
275     Вызывает ArrayPowerToDecibel(SpectrogramFrameData.SpectrumValues, SoundLevelsMipChain, -200.0f)
276     Выходит из ближайшего цикла или switch — break;
277   Ветка default
278   Ветка EAudioSpectrumType::Decibel
279     Вызывает FMemory::Memcpy(SoundLevelsMipChain.GetData(), SpectrogramFrameData.SpectrumValues.GetData(), NumSoundLevels * sizeof(float))
280     Выходит из ближайшего цикла или switch — break;
284 Вызывает UpdateMipChain(InFrequencyAxisPixelBucketMode)
```

<a id="sym-595873"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::FHistoryFrameData

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 287 · function

```
FAudioSpectrogramViewport::FHistoryFrameData::FHistoryFrameData(FHistoryFrameData && Other)
```

Границы Ctags · строки 287–297

```
295 Пустое тело функции.
```

<a id="sym-595874"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::UpdateCachedPixels

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 299 · function

```
void FAudioSpectrogramViewport::FHistoryFrameData::UpdateCachedPixels(const FAudioSpectrogramViewportRenderParams & InRenderParams)
```

Границы Ctags · строки 299–344

```
302 Объявляет — const FAudioSpectrogramRenderTransformHelper RenderTransformHelper(InRenderParams, bSpectrumDataHasLogSpacedFreqencies, SpectrumDataMinFrequency, SpectrumDataMaxFrequency);
303 Объявляет — const FAudioColorMapper ColorMapper(InRenderParams.ColorMapMinSoundLevel, InRenderParams.ColorMapMaxSoundLevel, InRenderParams.ColorMap);
306 Если (SoundLevelsMipChainPixelBucketMode != InRenderParams.FrequencyAxisPixelBucketMode)
308   Вызывает UpdateMipChain(InRenderParams.FrequencyAxisPixelBucketMode)
309   Записывает в SoundLevelsMipChainPixelBucketMode значение InRenderParams.FrequencyAxisPixelBucketMode
313 Вызывает CachedPixels.SetNumUninitialized(InRenderParams.NumPixelsPerRow)
315 Если (HasMips())
317   Цикл — for (int Index = 0; Index < InRenderParams.NumPixelsPerRow; Index++)
320     Объявляет — const float DesiredMipSize = RenderTransformHelper.GetDesiredMipSize(Index);
323     Объявляет — const float NormalizedDataPos = RenderTransformHelper.PixelToNormalizedDataPos(Index);
324     Объявляет — const float InterpolatedSoundLevel = GetMipInterpolatedSoundLevel(DesiredMipSize, NormalizedDataPos);
327     Записывает в CachedPixels[Index] значение ColorMapper.GetColorFromValue(InterpolatedSoundLevel)
330 Иначе
333   Объявляет — const TConstArrayView<float> Mip0(SoundLevelsMipChain);
334   Цикл — for (int Index = 0; Index < InRenderParams.NumPixelsPerRow; Index++)
337     Объявляет — const float NormalizedDataPos = RenderTransformHelper.PixelToNormalizedDataPos(Index);
338     Объявляет — const float InterpolatedSoundLevel = GetInterpolatedSoundLevel(Mip0, NormalizedDataPos);
341     Записывает в CachedPixels[Index] значение ColorMapper.GetColorFromValue(InterpolatedSoundLevel)
```

<a id="sym-595875"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::SetMipChainLengthUninitialized

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 346 · function

```
void FAudioSpectrogramViewport::FHistoryFrameData::SetMipChainLengthUninitialized(const EAudioSpectrogramFrequencyAxisPixelBucketMode InFrequencyAxisPixelBucketMode)
```

Границы Ctags · строки 346–353

```
349 Объявляет — const bool bUseMipMaps = FMath::IsPowerOfTwo(NumSoundLevels) && (InFrequencyAxisPixelBucketMode != EAudioSpectrogramFrequencyAxisPixelBucketMode::Sample) && !bSpectrumDataHasLogSpacedFreqencies;
351 Объявляет — const int SoundLevelsMipChainLength = (bUseMipMaps) ? 2 * NumSoundLevels - 1 : NumSoundLevels;
352 Вызывает SoundLevelsMipChain.SetNumUninitialized(SoundLevelsMipChainLength)
```

<a id="sym-595876"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::UpdateMipChain

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 355 · function

```
void FAudioSpectrogramViewport::FHistoryFrameData::UpdateMipChain(const EAudioSpectrogramFrequencyAxisPixelBucketMode InFrequencyAxisPixelBucketMode)
```

Границы Ctags · строки 355–398

```
358 Вызывает check(SoundLevelsMipChain.Num() >= NumSoundLevels)
361 Вызывает SetMipChainLengthUninitialized(InFrequencyAxisPixelBucketMode)
364 Вызывает check(SoundLevelsMipChain.Num() >= NumSoundLevels)
366 Если (HasMips())
369   Вызывает check(InFrequencyAxisPixelBucketMode == EAudioSpectrogramFrequencyAxisPixelBucketMode::Peak || InFrequencyAxisPixelBucketMode == EAudioSpectrogramFrequencyAxisPixelBucketMode::Average)
372   Объявляет — int ReadIndex = 0;
375   Объявляет — int WriteIndex = NumSoundLevels;
378   Цикл — for (int CurrentMipSize = NumSoundLevels / 2; CurrentMipSize >= 1; CurrentMipSize /= 2)
380     Цикл — for (int Count = 0; Count < CurrentMipSize; Count++)
382       Объявляет — const float ReadA = SoundLevelsMipChain[ReadIndex++];
383       Объявляет — const float ReadB = SoundLevelsMipChain[ReadIndex++];
384       Если (InFrequencyAxisPixelBucketMode == EAudioSpectrogramFrequencyAxisPixelBucketMode::Peak)
386         Записывает в SoundLevelsMipChain[WriteIndex++] значение FMath::Max(ReadA, ReadB)
388       Иначе
390         Записывает в SoundLevelsMipChain[WriteIndex++] значение 0.5f * (ReadA + ReadB)
396   Вызывает check(WriteIndex == SoundLevelsMipChain.Num())
```

<a id="sym-595877"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::GetMipFromMipSize

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 400 · function

```
TConstArrayView<float> FAudioSpectrogramViewport::FHistoryFrameData::GetMipFromMipSize(const int MipSize) const
```

Границы Ctags · строки 400–408

```
402 Вызывает check(FMath::IsPowerOfTwo(MipSize))
403 Вызывает check(FMath::IsPowerOfTwo(NumSoundLevels))
404 Вызывает check(MipSize <= NumSoundLevels)
406 Объявляет — const int StartIndex = 2 * (NumSoundLevels - MipSize);
407 Возвращает TConstArrayView<float>(SoundLevelsMipChain).Slice(StartIndex, MipSize)
```

<a id="sym-595878"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::GetMipInterpolatedSoundLevel

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 410 · function

```
float FAudioSpectrogramViewport::FHistoryFrameData::GetMipInterpolatedSoundLevel(const float DesiredMipSize,const float NormalizedDataPos) const
```

Границы Ctags · строки 410–425

```
413 Объявляет — const int MipHiSize = FMath::Clamp(FMath::RoundUpToPowerOfTwo(FMath::CeilToInt(DesiredMipSize)), 2, NumSoundLevels);
414 Объявляет — const int MipLoSize = MipHiSize / 2;
415 Объявляет — const TConstArrayView<float> MipHi = GetMipFromMipSize(MipHiSize);
416 Объявляет — const TConstArrayView<float> MipLo = GetMipFromMipSize(MipLoSize);
419 Объявляет — const float MipHiSample = GetInterpolatedSoundLevel(MipHi, NormalizedDataPos);
420 Объявляет — const float MipLoSample = GetInterpolatedSoundLevel(MipLo, NormalizedDataPos);
423 Объявляет — const float MipLerpParam = FMath::Clamp(float(DesiredMipSize - MipLoSize) / float(MipHiSize - MipLoSize), 0.0f, 1.0f);
424 Возвращает FMath::Lerp(MipLoSample, MipHiSample, MipLerpParam)
```

<a id="sym-595879"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::GetInterpolatedSoundLevel

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 427 · function

```
float FAudioSpectrogramViewport::FHistoryFrameData::GetInterpolatedSoundLevel(const TConstArrayView<float> MipData,const float NormalizedDataPos)
```

Границы Ctags · строки 427–438

```
429 Вызывает check(NormalizedDataPos >= 0.0f)
431 Объявляет — const int MipSize = MipData.Num();
432 Объявляет — const float IndexFloat = NormalizedDataPos * (MipSize - 1);
433 Объявляет — const float IndexFloor = FMath::Floor(IndexFloat);
434 Объявляет — const float LerpParam = IndexFloat - IndexFloor;
435 Объявляет — const int IndexLo = FMath::Min(static_cast<int>(IndexFloor) + 0, MipSize - 1);
436 Объявляет — const int IndexHi = FMath::Min(static_cast<int>(IndexFloor) + 1, MipSize - 1);
437 Возвращает FMath::Lerp(MipData[IndexLo], MipData[IndexHi], LerpParam)
```

<a id="sym-595880"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::ArrayMagnitudeToDecibel

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 440 · function

```
void FAudioSpectrogramViewport::FHistoryFrameData::ArrayMagnitudeToDecibel(TConstArrayView<float> InValues,TArrayView<float> OutValues,float InMinimumDb)
```

Границы Ctags · строки 440–449

```
442 Объявляет — const float ClampMinMagnitude = Audio::ConvertToLinear(InMinimumDb);
443 Объявляет — const float Scale = 20.0f / FMath::Loge(10.0f);
444 Цикл — for (int32 Index = 0; Index < InValues.Num(); Index++)
446   Объявляет — const float Magnitude = FMath::Max(InValues[Index], ClampMinMagnitude);
447   Записывает в OutValues[Index] значение Scale * FMath::Loge(Magnitude)
```

<a id="sym-595881"></a>

## FAudioSpectrogramViewport::FHistoryFrameData::ArrayPowerToDecibel

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrogramViewport.cpp, строка 451 · function

```
void FAudioSpectrogramViewport::FHistoryFrameData::ArrayPowerToDecibel(TConstArrayView<float> InValues,TArrayView<float> OutValues,float InMinimumDb)
```

Границы Ctags · строки 451–460

```
453 Объявляет — const float ClampMinMagnitudeSquared = FMath::Pow(10.0f, InMinimumDb / 10.0f);
454 Объявляет — const float Scale = 10.0f / FMath::Loge(10.0f);
455 Цикл — for (int32 Index = 0; Index < InValues.Num(); Index++)
457   Объявляет — const float MagnitudeSquared = FMath::Max(InValues[Index], ClampMinMagnitudeSquared);
458   Записывает в OutValues[Index] значение Scale * FMath::Loge(MagnitudeSquared)
```

<a id="sym-595882"></a>

## AudioWidgets::AudioSpectrumAnalyzerPrivate::GetWindowCompensationPowerGain

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 21 · function

```
float AudioWidgets::AudioSpectrumAnalyzerPrivate::GetWindowCompensationPowerGain(Audio::EWindowType WindowType,int32 FFTSize)
```

AST · строки 21–46

```
23 Вызывает ensure(FFTSize <= 16384)
24 Вызывает ensure(FMath::IsPowerOfTwo(FFTSize))
26 Объявляет — using namespace Audio;
29 Объявляет — FAlignedFloatBuffer Samples;
30 Вызывает Samples.SetNumUninitialized(FFTSize)
31 Вызывает Audio::ArraySetToConstantInplace(Samples, 1.0f)
34 Объявляет — FWindow Window(WindowType, FFTSize, /*NumChannels=*/1, /*bIsPeriodic=*/false);
37 Вызывает Window.ApplyToBuffer(Samples.GetData())
40 Объявляет — float WindowedDCMeanSquare = 1.0f;
41 Вызывает Audio::ArrayMeanSquared(Samples, WindowedDCMeanSquare)
44 Объявляет — constexpr float DCMeanSquare = 1.0f;
45 Возвращает DCMeanSquare / WindowedDCMeanSquare
```

<a id="sym-595883"></a>

## AudioWidgets::AudioSpectrumAnalyzerPrivate::FRackUnitSettingsHelper::FRackUnitSettingsHelper

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 54 · function

```
AudioWidgets::AudioSpectrumAnalyzerPrivate::FRackUnitSettingsHelper::FRackUnitSettingsHelper(const FProperty & InSettingsProperty)
```

AST · строки 54–58

```
55 Инициализирует — : SettingsProperty(InSettingsProperty)
56 Пустое тело функции.
```

<a id="sym-595884"></a>

## AudioWidgets::AudioSpectrumAnalyzerPrivate::FRackUnitSettingsHelper::GetRackUnitSettings

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 60 · function

```
FSpectrumAnalyzerRackUnitSettings * AudioWidgets::AudioSpectrumAnalyzerPrivate::FRackUnitSettingsHelper::GetRackUnitSettings() const
```

AST · строки 60–64

```
62 Объявляет — UObject* EditorSettingsObject = GetEditorSettingsObject();
63 Возвращает SettingsProperty.ContainerPtrToValuePtr<FSpectrumAnalyzerRackUnitSettings>(EditorSettingsObject)
```

<a id="sym-595885"></a>

## AudioWidgets::AudioSpectrumAnalyzerPrivate::FRackUnitSettingsHelper::SaveConfig

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 66 · function

```
void AudioWidgets::AudioSpectrumAnalyzerPrivate::FRackUnitSettingsHelper::SaveConfig() const
```

AST · строки 66–69

```
68 Вызывает GetEditorSettingsObject()->SaveConfig()
```

<a id="sym-595886"></a>

## AudioWidgets::AudioSpectrumAnalyzerPrivate::FRackUnitSettingsHelper::GetEditorSettingsObject

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 72 · function

```
UObject * AudioWidgets::AudioSpectrumAnalyzerPrivate::FRackUnitSettingsHelper::GetEditorSettingsObject() const
```

AST · строки 72–75

```
74 Возвращает SettingsProperty.GetOwnerClass()->GetDefaultObject()
```

<a id="sym-595887"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::FAudioSpectrumAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 89 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::FAudioSpectrumAnalyzer(const FAudioSpectrumAnalyzerParams & Params)
```

AST · строки 89–133

```
90 Инициализирует — : SpectrumAnalysisSettings(NewObject<USynesthesiaSpectrumAnalysisSettings>()) , ConstantQSettings(NewObject<UConstantQSettings>()) , Widget(SNew(SAudioSpectrumPlot) .Style(Params.PlotStyle ? Params.PlotStyle : &FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioSpectrumPlotStyle>("AudioSpectrumPlot.Style")) .Clipping(EWidgetClipping::ClipToBounds) .TiltExponent(Params.TiltExponent) .DisplayCrosshair(true) .DisplayFrequencyAxisLabels(Params.bDisplayFrequencyAxisLabels) .DisplaySoundLevelAxisLabels(Params.bDisplaySoundLevelAxisLabels) .FrequencyAxisScale(Params.FrequencyAxisScale) .FrequencyAxisPixelBucketMode(Params.FrequencyAxisPixelBucketMode) .OnTiltSpectrumMenuEntryClicked(Params.OnTiltSpectrumMenuEntryClicked) .OnFrequencyAxisPixelBucketModeMenuEntryClicked(Params.OnFrequencyAxisPixelBucketModeMenuEntryClicked) .OnFrequencyAxisScaleMenuEntryClicked(Params.OnFrequencyAxisScaleMenuEntryClicked) .OnDisplayFrequencyAxisLabelsButtonToggled(Params.OnDisplayFrequencyAxisLabelsButtonToggled) .OnDisplaySoundLevelAxisLabelsButtonToggled(Params.OnDisplaySoundLevelAxisLabelsButtonToggled) .OnGetAudioSpectrumData_Raw(this, &FAudioSpectrumAnalyzer::GetAudioSpectrumData)) , Ballistics(Params.Ballistics) , AnalyzerType(Params.AnalyzerType) , FFTAnalyzerFFTSize(Params.FFTAnalyzerFFTSize) , CQTAnalyzerFFTSize(Params.CQTAnalyzerFFTSize) , OnBallisticsMenuEntryClicked(Params.OnBallisticsMenuEntryClicked) , OnAnalyzerTypeMenuEntryClicked(Params.OnAnalyzerTypeMenuEntryClicked) , OnFFTAnalyzerFFTSizeMenuEntryClicked(Params.OnFFTAnalyzerFFTSizeMenuEntryClicked) , OnCQTAnalyzerFFTSizeMenuEntryClicked(Params.OnCQTAnalyzerFFTSizeMenuEntryClicked)
116 Записывает в SpectrumAnalysisSettings->SpectrumType значение EAudioSpectrumType::PowerSpectrum
117 Записывает в SpectrumAnalysisSettings->FFTSize значение FFTAnalyzerFFTSize.Get()
118 Записывает в SpectrumAnalysisSettings->WindowType значение EFFTWindowType::Blackman
119 Записывает в SpectrumAnalysisSettings->bDownmixToMono значение true
121 Записывает в ConstantQSettings->SpectrumType значение EAudioSpectrumType::PowerSpectrum
122 Записывает в ConstantQSettings->NumBandsPerOctave значение 6.0f
123 Записывает в ConstantQSettings->NumBands значение 61
124 Записывает в ConstantQSettings->StartingFrequencyHz значение 20000.0f * FMath::Pow(0.5f, (ConstantQSettings->NumBands - 1) / ConstantQSettings->NumBandsPerOctave)
125 Записывает в ConstantQSettings->FFTSize значение CQTAnalyzerFFTSize.Get()
126 Записывает в ConstantQSettings->WindowType значение EFFTWindowType::Blackman
127 Записывает в ConstantQSettings->bDownmixToMono значение true
128 Записывает в ConstantQSettings->BandWidthStretch значение 2.0f
130 Записывает в ContextMenuExtension значение Widget->AddContextMenuExtension(EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateRaw(this, &FAudioSpectrumAnalyzer::ExtendSpectrumPlotContextMenu))
132 Вызывает Init(Params.NumChannels, Params.AudioDeviceId, Params.ExternalAudioBus)
```

<a id="sym-595888"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::FAudioSpectrumAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 135 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::FAudioSpectrumAnalyzer(int32 InNumChannels,Audio::FDeviceId InAudioDeviceId,TObjectPtr<UAudioBus> InExternalAudioBus)
```

AST · строки 135–139

```
136 Инициализирует — : FAudioSpectrumAnalyzer({ .NumChannels = InNumChannels, .AudioDeviceId = InAudioDeviceId, .ExternalAudioBus = InExternalAudioBus })
137 Пустое тело функции.
```

<a id="sym-595889"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::~FAudioSpectrumAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 141 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::~FAudioSpectrumAnalyzer()
```

AST · строки 141–151

```
143 Вызывает Teardown()
145 Вызывает Widget->UnbindOnGetAudioSpectrumData()
147 Если (ContextMenuExtension.IsValid())
149   Вызывает Widget->RemoveContextMenuExtension(ContextMenuExtension.ToSharedRef())
```

<a id="sym-595890"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::GetAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 153 · function

```
UAudioBus * AudioWidgets::FAudioSpectrumAnalyzer::GetAudioBus() const
```

Возвращает результат AudioBus.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает AudioBus.Get()
```

<a id="sym-595891"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::GetWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 158 · function

```
TSharedRef<SWidget> AudioWidgets::FAudioSpectrumAnalyzer::GetWidget() const
```

Возвращает результат Widget->AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает Widget->AsShared()
```

<a id="sym-595892"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::Init

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 163 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::Init(int32 InNumChannels,Audio::FDeviceId InAudioDeviceId,TObjectPtr<UAudioBus> InExternalAudioBus)
```

AST · строки 163–183

```
165 Вызывает Teardown()
167 Записывает в AudioDeviceId значение InAudioDeviceId
170 Если (AudioDeviceId != FAudioBusInfo::InvalidAudioDeviceId)
172   Вызывает check(InNumChannels > 0)
174   Записывает в bUseExternalAudioBus значение InExternalAudioBus != nullptr
175   Записывает в AudioBus значение bUseExternalAudioBus ? TStrongObjectPtr(InExternalAudioBus.Get()) : TStrongObjectPtr(NewObject<UAudioBus>())
176   Записывает в AudioBus->AudioBusChannels значение EAudioBusChannels(InNumChannels - 1)
178   Вызывает CreateSynesthesiaSpectrumAnalyzer()
179   Вызывает CreateConstantQAnalyzer()
181   Вызывает StartAnalyzing(AnalyzerType.Get())
```

<a id="sym-595893"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::StartAnalyzing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 185 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::StartAnalyzing(const EAudioSpectrumAnalyzerType InAnalyzerType)
```

AST · строки 185–202

```
187 Вызывает ensure(!ActiveAnalyzerType.IsSet())
189 Выбор ветви — switch (InAnalyzerType)
191   Ветка EAudioSpectrumAnalyzerType::FFT
192     Вызывает SpectrumAnalyzer->StartAnalyzing(AudioDeviceId, AudioBus.Get())
193     Выходит из ближайшего цикла или switch — break;
194   Ветка EAudioSpectrumAnalyzerType::CQT
195     Вызывает ConstantQAnalyzer->StartAnalyzing(AudioDeviceId, AudioBus.Get())
196     Выходит из ближайшего цикла или switch — break;
197   Ветка default
198     Выходит из ближайшего цикла или switch — break;
201 Записывает в ActiveAnalyzerType значение InAnalyzerType
```

<a id="sym-595894"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::StopAnalyzing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 204 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::StopAnalyzing()
```

AST · строки 204–221

```
206 Вызывает ensure(ActiveAnalyzerType.IsSet())
208 Выбор ветви — switch (ActiveAnalyzerType.GetValue())
210   Ветка EAudioSpectrumAnalyzerType::FFT
211     Вызывает SpectrumAnalyzer->StopAnalyzing()
212     Выходит из ближайшего цикла или switch — break;
213   Ветка EAudioSpectrumAnalyzerType::CQT
214     Вызывает ConstantQAnalyzer->StopAnalyzing()
215     Выходит из ближайшего цикла или switch — break;
216   Ветка default
217     Выходит из ближайшего цикла или switch — break;
220 Вызывает ActiveAnalyzerType.Reset()
```

<a id="sym-595895"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::OnSpectrumResults

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 223 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::OnSpectrumResults(USynesthesiaSpectrumAnalyzer * InSpectrumAnalyzer,int32 ChannelIndex,const TArray<FSynesthesiaSpectrumResults> & InSpectrumResultsArray)
```

AST · строки 223–264

```
225 Если (ActiveAnalyzerType == EAudioSpectrumAnalyzerType::FFT && InSpectrumAnalyzer == SpectrumAnalyzer.Get())
227   Перебор — for (const FSynesthesiaSpectrumResults& SpectrumResults : InSpectrumResultsArray)
229     Если (PrevTimeStamp.IsSet() && SpectrumResults.TimeSeconds > PrevTimeStamp.GetValue())
231       Вызывает UpdateARSmoothing(SpectrumResults.TimeSeconds, SpectrumResults.SpectrumValues)
233     Иначе
236       Объявляет — float SampleRate = 48000.0f;
237       Если (const FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
239         Если (const FAudioDevice* AudioDevice = AudioDeviceManager->GetAudioDeviceRaw(AudioDeviceId))
241           Записывает в SampleRate значение AudioDevice->GetSampleRate()
246       Вызывает CenterFrequencies.SetNumUninitialized(SpectrumAnalyzer->GetNumCenterFrequencies())
247       Вызывает SpectrumAnalyzer->GetCenterFrequencies(SampleRate, CenterFrequencies)
250       Записывает в ARSmoothedSquaredMagnitudes значение SpectrumResults.SpectrumValues
253       Объявляет — TUniquePtr<Audio::IAnalyzerSettings> Settings = SpectrumAnalysisSettings->GetSettings(SampleRate, 1);
254       Объявляет — const Audio::FSynesthesiaSpectrumAnalysisSettings* ConcreteSettings = static_cast<Audio::FSynesthesiaSpectrumAnalysisSettings*>(Settings.Get());
255       Записывает в WindowCompensationPowerGain значение AudioSpectrumAnalyzerPrivate::GetWindowCompensationPowerGain(ConcreteSettings->WindowType, ConcreteSettings->FFTSize)
258       Вызывает Audio::ArrayMultiplyByConstantInPlace(ARSmoothedSquaredMagnitudes, WindowCompensationPowerGain)
261     Записывает в PrevTimeStamp значение SpectrumResults.TimeSeconds
```

<a id="sym-595896"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::OnConstantQResults

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 266 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::OnConstantQResults(UConstantQAnalyzer * InSpectrumAnalyzer,int32 ChannelIndex,const TArray<FConstantQResults> & InSpectrumResultsArray)
```

AST · строки 266–297

```
268 Если (ActiveAnalyzerType == EAudioSpectrumAnalyzerType::CQT && InSpectrumAnalyzer == ConstantQAnalyzer.Get())
270   Перебор — for (const FConstantQResults& SpectrumResults : InSpectrumResultsArray)
272     Если (PrevTimeStamp.IsSet() && SpectrumResults.TimeSeconds > PrevTimeStamp.GetValue())
274       Вызывает UpdateARSmoothing(SpectrumResults.TimeSeconds, SpectrumResults.SpectrumValues)
276     Иначе
279       Вызывает CenterFrequencies.SetNumUninitialized(ConstantQAnalyzer->GetNumCenterFrequencies())
280       Вызывает ConstantQAnalyzer->GetCenterFrequencies(CenterFrequencies)
283       Записывает в ARSmoothedSquaredMagnitudes значение SpectrumResults.SpectrumValues
286       Объявляет — TUniquePtr<Audio::IAnalyzerSettings> Settings = ConstantQSettings->GetSettings(0.0f, 1);
287       Объявляет — const Audio::FConstantQSettings* ConcreteSettings = static_cast<Audio::FConstantQSettings*>(Settings.Get());
288       Записывает в WindowCompensationPowerGain значение AudioSpectrumAnalyzerPrivate::GetWindowCompensationPowerGain(ConcreteSettings->WindowType, ConcreteSettings->FFTSize)
291       Вызывает Audio::ArrayMultiplyByConstantInPlace(ARSmoothedSquaredMagnitudes, WindowCompensationPowerGain)
294     Записывает в PrevTimeStamp значение SpectrumResults.TimeSeconds
```

<a id="sym-595897"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::UpdateARSmoothing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 299 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::UpdateARSmoothing(const float TimeStamp,TConstArrayView<float> SquaredMagnitudes)
```

AST · строки 299–315

```
302 Объявляет — const float DeltaT = (TimeStamp - PrevTimeStamp.GetValue());
303 Объявляет — const bool bIsAnalogAttackRelease = (Ballistics.Get() == EAudioSpectrumAnalyzerBallistics::Analog);
304 Объявляет — Audio::FAttackRelease AttackRelease(1.0f / DeltaT, AttackTimeMsec, ReleaseTimeMsec, bIsAnalogAttackRelease);
307 Вызывает check(SquaredMagnitudes.Num() == ARSmoothedSquaredMagnitudes.Num())
308 Цикл — for (int Index = 0; Index < SquaredMagnitudes.Num(); Index++)
310   Объявляет — const float OldValue = ARSmoothedSquaredMagnitudes[Index];
311   Объявляет — const float NewValue = WindowCompensationPowerGain * SquaredMagnitudes[Index];
312   Объявляет — const float ARSmootherCoefficient = (NewValue >= OldValue) ? AttackRelease.GetAttackTimeSamples() : AttackRelease.GetReleaseTimeSamples();
313   Записывает в ARSmoothedSquaredMagnitudes[Index] значение FMath::Lerp(NewValue, OldValue, ARSmootherCoefficient)
```

<a id="sym-595898"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::Teardown

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 317 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::Teardown()
```

AST · строки 317–355

```
319 Если (UObjectInitialized())
321   Если (SpectrumAnalyzer.IsValid() && SpectrumAnalyzer->IsValidLowLevel())
323     Если (ActiveAnalyzerType == EAudioSpectrumAnalyzerType::FFT)
325       Вызывает SpectrumAnalyzer->StopAnalyzing()
328     Вызывает ReleaseSynesthesiaSpectrumAnalyzer()
331   Если (ConstantQAnalyzer.IsValid() && ConstantQAnalyzer->IsValidLowLevel())
333     Если (ActiveAnalyzerType == EAudioSpectrumAnalyzerType::CQT)
335       Вызывает ConstantQAnalyzer->StopAnalyzing()
338     Вызывает ReleaseConstantQAnalyzer()
342 Вызывает SpectrumResultsDelegateHandle.Reset()
343 Вызывает SpectrumAnalyzer.Reset()
345 Вызывает ConstantQResultsDelegateHandle.Reset()
346 Вызывает ConstantQAnalyzer.Reset()
348 Вызывает ActiveAnalyzerType.Reset()
349 Вызывает PrevTimeStamp.Reset()
350 Вызывает CenterFrequencies.Empty()
351 Вызывает ARSmoothedSquaredMagnitudes.Empty()
353 Вызывает AudioBus.Reset()
354 Записывает в bUseExternalAudioBus значение false
```

<a id="sym-595899"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::GetAudioSpectrumData

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 357 · function

```
FAudioPowerSpectrumData AudioWidgets::FAudioSpectrumAnalyzer::GetAudioSpectrumData()
```

AST · строки 357–365

```
361 Вызывает UpdateAnalyzerSettings()
363 Вызывает check(CenterFrequencies.Num() == ARSmoothedSquaredMagnitudes.Num())
364 Возвращает FAudioPowerSpectrumData{ CenterFrequencies, ARSmoothedSquaredMagnitudes }
```

<a id="sym-595900"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::ExtendSpectrumPlotContextMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 367 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::ExtendSpectrumPlotContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 367–383

```
369 Вызывает MenuBuilder.BeginSection("AnalyzerSettings", LOCTEXT("AnalyzerSettings", "Analyzer Settings"))
370 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("Ballistics", "Ballistics"), FText(), FNewMenuDelegate::CreateSP(this, &FAudioSpectrumAnalyzer::BuildBallisticsSubMenu))
374 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AnalyzerType", "Analyzer Type"), FText(), FNewMenuDelegate::CreateSP(this, &FAudioSpectrumAnalyzer::BuildAnalyzerTypeSubMenu))
378 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("FFTSize", "FFT Size"), FText(), FNewMenuDelegate::CreateSP(this, &FAudioSpectrumAnalyzer::BuildFFTSizeSubMenu))
382 Вызывает MenuBuilder.EndSection()
```

<a id="sym-595901"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::BuildBallisticsSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 385 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::BuildBallisticsSubMenu(FMenuBuilder & SubMenu)
```

AST с фрагментами · строки 385–417

```
387 Объявляет — const UEnum* EnumClass = StaticEnum<EAudioSpectrumAnalyzerBallistics>();
388 Объявляет — const int32 NumEnumValues = EnumClass->NumEnums() - 1;
389 Цикл — for (int32 Index = 0; Index < NumEnumValues; Index++)
391   Объявляет — const auto EnumValue = static_cast<EAudioSpectrumAnalyzerBallistics>(EnumClass->GetValueByIndex(Index));
393   Фрагмент с неоднозначным синтаксисом — SubMenu.AddMenuEntry( EnumClass->GetDisplayNameTextByIndex(Index),
395   Ветка препроцессора — #if WITH_EDITOR
396     Операция — EnumClass->GetToolTipTextByIndex(Index), #else FText(), #endif FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this, EnumValue]() { if (!Ballistics.IsBound()) { Ballistics = EnumValue; } OnBallisticsMenuEntryClicked.ExecuteIfBound(EnumValue); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, EnumValue]() { return (Ballistics.Get() == EnumValue); }) ), NAME_None, EUserInterfaceActionType::ToggleButton
```

<a id="sym-595902"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::BuildBallisticsSubMenu::__anonc4d8409f0102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 403 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::BuildBallisticsSubMenu::__anonc4d8409f0102()
```

Лямбда AST · строки 403–410

```
402 Захват лямбды — [this, EnumValue]
404 Если (!Ballistics.IsBound())
406   Записывает в Ballistics значение EnumValue
409 Вызывает OnBallisticsMenuEntryClicked.ExecuteIfBound(EnumValue)
```

<a id="sym-595903"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::BuildBallisticsSubMenu::__anonc4d8409f0202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 412 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::BuildBallisticsSubMenu::__anonc4d8409f0202()
```

Лямбда AST · строки 412–412

```
412 Захват лямбды — [this, EnumValue]
412 Возвращает (Ballistics.Get() == EnumValue)
```

<a id="sym-595904"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::BuildAnalyzerTypeSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 419 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::BuildAnalyzerTypeSubMenu(FMenuBuilder & SubMenu)
```

AST с фрагментами · строки 419–451

```
421 Объявляет — const UEnum* EnumClass = StaticEnum<EAudioSpectrumAnalyzerType>();
422 Объявляет — const int32 NumEnumValues = EnumClass->NumEnums() - 1;
423 Цикл — for (int32 Index = 0; Index < NumEnumValues; Index++)
425   Объявляет — const auto EnumValue = static_cast<EAudioSpectrumAnalyzerType>(EnumClass->GetValueByIndex(Index));
427   Фрагмент с неоднозначным синтаксисом — SubMenu.AddMenuEntry( EnumClass->GetDisplayNameTextByIndex(Index),
429   Ветка препроцессора — #if WITH_EDITOR
430     Операция — EnumClass->GetToolTipTextByIndex(Index), #else FText(), #endif FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this, EnumValue]() { if (!AnalyzerType.IsBound()) { AnalyzerType = EnumValue; } OnAnalyzerTypeMenuEntryClicked.ExecuteIfBound(EnumValue); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, EnumValue]() { return (AnalyzerType.Get() == EnumValue); }) ), NAME_None, EUserInterfaceActionType::ToggleButton
```

<a id="sym-595905"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::BuildAnalyzerTypeSubMenu::__anonc4d8409f0302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 437 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::BuildAnalyzerTypeSubMenu::__anonc4d8409f0302()
```

Лямбда AST · строки 437–444

```
436 Захват лямбды — [this, EnumValue]
438 Если (!AnalyzerType.IsBound())
440   Записывает в AnalyzerType значение EnumValue
443 Вызывает OnAnalyzerTypeMenuEntryClicked.ExecuteIfBound(EnumValue)
```

<a id="sym-595906"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::BuildAnalyzerTypeSubMenu::__anonc4d8409f0402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 446 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::BuildAnalyzerTypeSubMenu::__anonc4d8409f0402()
```

Лямбда AST · строки 446–446

```
446 Захват лямбды — [this, EnumValue]
446 Возвращает (AnalyzerType.Get() == EnumValue)
```

<a id="sym-595907"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::BuildFFTSizeSubMenu

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 453 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::BuildFFTSizeSubMenu(FMenuBuilder & SubMenu)
```

AST с фрагментами · строки 453–528

```
457 Если (AnalyzerType.Get() == EAudioSpectrumAnalyzerType::FFT)
459   Объявляет — const UEnum* EnumClass = StaticEnum<EFFTSize>();
460   Объявляет — const int32 NumEnumValues = EnumClass->NumEnums() - 1;
461   Цикл — for (int32 Index = 0; Index < NumEnumValues; Index++)
463     Объявляет — const auto EnumValue = static_cast<EFFTSize>(EnumClass->GetValueByIndex(Index));
464     Если (EnumValue == EFFTSize::DefaultSize)
467       Переходит к следующей итерации — continue;
470     Фрагмент с неоднозначным синтаксисом — SubMenu.AddMenuEntry( EnumClass->GetDisplayNameTextByIndex(Index),
472     Ветка препроцессора — #if WITH_EDITOR
473       Операция — EnumClass->GetToolTipTextByIndex(Index), #else FText(), #endif FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this, EnumValue]() { if (!FFTAnalyzerFFTSize.IsBound()) { FFTAnalyzerFFTSize = EnumValue; } OnFFTAnalyzerFFTSizeMenuEntryClicked.ExecuteIfBound(EnumValue); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, EnumValue]() { return (FFTAnalyzerFFTSize.Get() == EnumValue); }) ), NAME_None, EUserInterfaceActionType::ToggleButton
495 Иначе
495   Если (AnalyzerType.Get() == EAudioSpectrumAnalyzerType::CQT)
497     Объявляет — const UEnum* EnumClass = StaticEnum<EConstantQFFTSizeEnum>();
498     Объявляет — const int32 NumEnumValues = EnumClass->NumEnums() - 1;
499     Цикл — for (int32 Index = 0; Index < NumEnumValues; Index++)
501       Объявляет — const auto EnumValue = static_cast<EConstantQFFTSizeEnum>(EnumClass->GetValueByIndex(Index));
503       Фрагмент с неоднозначным синтаксисом — SubMenu.AddMenuEntry( EnumClass->GetDisplayNameTextByIndex(Index),
505       Ветка препроцессора — #if WITH_EDITOR
506         Операция — EnumClass->GetToolTipTextByIndex(Index), #else FText(), #endif FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this, EnumValue]() { if (!CQTAnalyzerFFTSize.IsBound()) { CQTAnalyzerFFTSize = EnumValue; } OnCQTAnalyzerFFTSizeMenuEntryClicked.ExecuteIfBound(EnumValue); }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, EnumValue]() { return (CQTAnalyzerFFTSize.Get() == EnumValue); }) ), NAME_None, EUserInterfaceActionType::ToggleButton
```

<a id="sym-595908"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::BuildFFTSizeSubMenu::__anonc4d8409f0502

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 480 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::BuildFFTSizeSubMenu::__anonc4d8409f0502()
```

Лямбда AST · строки 480–487

```
479 Захват лямбды — [this, EnumValue]
481 Если (!FFTAnalyzerFFTSize.IsBound())
483   Записывает в FFTAnalyzerFFTSize значение EnumValue
486 Вызывает OnFFTAnalyzerFFTSizeMenuEntryClicked.ExecuteIfBound(EnumValue)
```

<a id="sym-595909"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::BuildFFTSizeSubMenu::__anonc4d8409f0602

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 489 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::BuildFFTSizeSubMenu::__anonc4d8409f0602()
```

Лямбда AST · строки 489–489

```
489 Захват лямбды — [this, EnumValue]
489 Возвращает (FFTAnalyzerFFTSize.Get() == EnumValue)
```

<a id="sym-595910"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::BuildFFTSizeSubMenu::__anonc4d8409f0702

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 513 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::BuildFFTSizeSubMenu::__anonc4d8409f0702()
```

Лямбда AST · строки 513–520

```
512 Захват лямбды — [this, EnumValue]
514 Если (!CQTAnalyzerFFTSize.IsBound())
516   Записывает в CQTAnalyzerFFTSize значение EnumValue
519 Вызывает OnCQTAnalyzerFFTSizeMenuEntryClicked.ExecuteIfBound(EnumValue)
```

<a id="sym-595911"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::BuildFFTSizeSubMenu::__anonc4d8409f0802

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 522 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::BuildFFTSizeSubMenu::__anonc4d8409f0802()
```

Лямбда AST · строки 522–522

```
522 Захват лямбды — [this, EnumValue]
522 Возвращает (CQTAnalyzerFFTSize.Get() == EnumValue)
```

<a id="sym-595912"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::UpdateAnalyzerSettings

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 530 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::UpdateAnalyzerSettings()
```

AST · строки 530–574

```
532 Если (AudioDeviceId == FAudioBusInfo::InvalidAudioDeviceId)
535   Вызывает ensure(!ActiveAnalyzerType.IsSet())
536   Завершает вызов без значения
539 Объявляет — const EAudioSpectrumAnalyzerType RequiredAnalyzerType = AnalyzerType.Get();
540 Объявляет — const EFFTSize FFTAnalyzerRequiredFFTSize = FFTAnalyzerFFTSize.Get();
541 Объявляет — const EConstantQFFTSizeEnum CQTAnalyzerRequiredFFTSize = CQTAnalyzerFFTSize.Get();
543 Объявляет — const bool bRequiredAnalyzerTypeChanged = (ActiveAnalyzerType != RequiredAnalyzerType);
544 Объявляет — const bool bFFTAnalyzerRequiredFFTSizeChanged = (SpectrumAnalysisSettings->FFTSize != FFTAnalyzerRequiredFFTSize);
545 Объявляет — const bool bCQTAnalyzerRequiredFFTSizeChanged = (ConstantQSettings->FFTSize != CQTAnalyzerRequiredFFTSize);
546 Если (bRequiredAnalyzerTypeChanged || bFFTAnalyzerRequiredFFTSizeChanged || bCQTAnalyzerRequiredFFTSizeChanged)
548   Вызывает StopAnalyzing()
550   Если (bRequiredAnalyzerTypeChanged)
553     Вызывает PrevTimeStamp.Reset()
554     Вызывает CenterFrequencies.Reset()
555     Вызывает ARSmoothedSquaredMagnitudes.Reset()
558   Если (bFFTAnalyzerRequiredFFTSizeChanged)
560     Вызывает ReleaseSynesthesiaSpectrumAnalyzer()
561     Записывает в SpectrumAnalysisSettings->FFTSize значение FFTAnalyzerRequiredFFTSize
562     Вызывает CreateSynesthesiaSpectrumAnalyzer()
565   Если (bCQTAnalyzerRequiredFFTSizeChanged)
567     Вызывает ReleaseConstantQAnalyzer()
568     Записывает в ConstantQSettings->FFTSize значение CQTAnalyzerRequiredFFTSize
569     Вызывает CreateConstantQAnalyzer()
572   Вызывает StartAnalyzing(RequiredAnalyzerType)
```

<a id="sym-595913"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::CreateSynesthesiaSpectrumAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 576 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::CreateSynesthesiaSpectrumAnalyzer()
```

AST · строки 576–584

```
578 Вызывает ensure(!SpectrumAnalyzer.IsValid())
579 Вызывает ensure(!SpectrumResultsDelegateHandle.IsValid())
581 Записывает в SpectrumAnalyzer значение TStrongObjectPtr(NewObject<USynesthesiaSpectrumAnalyzer>())
582 Записывает в SpectrumAnalyzer->Settings значение SpectrumAnalysisSettings.Get()
583 Записывает в SpectrumResultsDelegateHandle значение SpectrumAnalyzer->OnSpectrumResultsNative.AddRaw(this, &FAudioSpectrumAnalyzer::OnSpectrumResults)
```

<a id="sym-595914"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::ReleaseSynesthesiaSpectrumAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 586 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::ReleaseSynesthesiaSpectrumAnalyzer()
```

AST · строки 586–595

```
588 Если (ensure(SpectrumAnalyzer.IsValid() && SpectrumResultsDelegateHandle.IsValid()))
590   Вызывает SpectrumAnalyzer->OnSpectrumResultsNative.Remove(SpectrumResultsDelegateHandle)
593 Вызывает SpectrumResultsDelegateHandle.Reset()
594 Вызывает SpectrumAnalyzer.Reset()
```

<a id="sym-595915"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::CreateConstantQAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 597 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::CreateConstantQAnalyzer()
```

AST · строки 597–602

```
599 Записывает в ConstantQAnalyzer значение TStrongObjectPtr(NewObject<UConstantQAnalyzer>())
600 Записывает в ConstantQAnalyzer->Settings значение ConstantQSettings.Get()
601 Записывает в ConstantQResultsDelegateHandle значение ConstantQAnalyzer->OnConstantQResultsNative.AddRaw(this, &FAudioSpectrumAnalyzer::OnConstantQResults)
```

<a id="sym-595916"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::ReleaseConstantQAnalyzer

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 604 · function

```
void AudioWidgets::FAudioSpectrumAnalyzer::ReleaseConstantQAnalyzer()
```

AST · строки 604–613

```
606 Если (ensure(ConstantQAnalyzer.IsValid() && ConstantQResultsDelegateHandle.IsValid()))
608   Вызывает ConstantQAnalyzer->OnConstantQResultsNative.Remove(ConstantQResultsDelegateHandle)
611 Вызывает ConstantQResultsDelegateHandle.Reset()
612 Вызывает ConstantQAnalyzer.Reset()
```

<a id="sym-595917"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::SpawnTab

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 615 · function

```
TSharedRef<SDockTab> AudioWidgets::FAudioSpectrumAnalyzer::SpawnTab(const FSpawnTabArgs & Args) const
```

AST · строки 615–623

```
617 Возвращает SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) .Label(RackUnitTypeInfo.DisplayName) [ GetWidget() ]
```

<a id="sym-595918"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 625 · function

```
TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit(const FAudioAnalyzerRackUnitConstructParams & Params)
```

AST · строки 625–733

```
627 Объявляет — using namespace AudioSpectrumAnalyzerPrivate;
629 Объявляет — FAudioSpectrumAnalyzerParams AnalyzerParams;
630 Записывает в AnalyzerParams.NumChannels значение Params.AudioBusInfo.GetNumChannels()
631 Записывает в AnalyzerParams.AudioDeviceId значение Params.AudioBusInfo.AudioDeviceId
632 Записывает в AnalyzerParams.ExternalAudioBus значение Params.AudioBusInfo.AudioBus
634 Если (Params.EditorSettingsClass != nullptr)
637   Объявляет — const FProperty* SpectrumAnalyzerSettingsProperty = Params.EditorSettingsClass->FindPropertyByName("SpectrumAnalyzerSettings");
638   Если (SpectrumAnalyzerSettingsProperty != nullptr)
640     Объявляет — const FRackUnitSettingsHelper SettingsHelper(*SpectrumAnalyzerSettingsProperty);
642     Вызывает AnalyzerParams.Ballistics.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings()->Ballistics; })
646     Вызывает AnalyzerParams.AnalyzerType.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings()->AnalyzerType; })
650     Вызывает AnalyzerParams.FFTAnalyzerFFTSize.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings()->FFTAnalyzerFFTSize; })
654     Вызывает AnalyzerParams.CQTAnalyzerFFTSize.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings()->CQTAnalyzerFFTSize; })
658     Вызывает AnalyzerParams.TiltExponent.BindLambda([=]() { const EAudioSpectrumPlotTilt TiltSpectrum = SettingsHelper.GetRackUnitSettings()->TiltSpectrum; return SAudioSpectrumPlot::GetTiltExponentValue(TiltSpectrum); })
663     Вызывает AnalyzerParams.FrequencyAxisPixelBucketMode.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings()->PixelPlotMode; })
667     Вызывает AnalyzerParams.FrequencyAxisScale.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings()->FrequencyScale; })
671     Вызывает AnalyzerParams.bDisplayFrequencyAxisLabels.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings()->bDisplayFrequencyAxisLabels; })
675     Вызывает AnalyzerParams.bDisplaySoundLevelAxisLabels.BindLambda([=]() { return SettingsHelper.GetRackUnitSettings()->bDisplaySoundLevelAxisLabels; })
680     Вызывает AnalyzerParams.OnBallisticsMenuEntryClicked.BindLambda([=](EAudioSpectrumAnalyzerBallistics SelectedValue) { SettingsHelper.GetRackUnitSettings()->Ballistics = SelectedValue; SettingsHelper.SaveConfig(); })
685     Вызывает AnalyzerParams.OnAnalyzerTypeMenuEntryClicked.BindLambda([=](EAudioSpectrumAnalyzerType SelectedValue) { SettingsHelper.GetRackUnitSettings()->AnalyzerType = SelectedValue; SettingsHelper.SaveConfig(); })
690     Вызывает AnalyzerParams.OnFFTAnalyzerFFTSizeMenuEntryClicked.BindLambda([=](EFFTSize SelectedValue) { SettingsHelper.GetRackUnitSettings()->FFTAnalyzerFFTSize = SelectedValue; SettingsHelper.SaveConfig(); })
695     Вызывает AnalyzerParams.OnCQTAnalyzerFFTSizeMenuEntryClicked.BindLambda([=](EConstantQFFTSizeEnum SelectedValue) { SettingsHelper.GetRackUnitSettings()->CQTAnalyzerFFTSize = SelectedValue; SettingsHelper.SaveConfig(); })
700     Вызывает AnalyzerParams.OnTiltSpectrumMenuEntryClicked.BindLambda([=](EAudioSpectrumPlotTilt SelectedValue) { SettingsHelper.GetRackUnitSettings()->TiltSpectrum = SelectedValue; SettingsHelper.SaveConfig(); })
705     Вызывает AnalyzerParams.OnFrequencyAxisPixelBucketModeMenuEntryClicked.BindLambda([=](EAudioSpectrumPlotFrequencyAxisPixelBucketMode SelectedValue) { SettingsHelper.GetRackUnitSettings()->PixelPlotMode = SelectedValue; SettingsHelper.SaveConfig(); })
710     Вызывает AnalyzerParams.OnFrequencyAxisScaleMenuEntryClicked.BindLambda([=](EAudioSpectrumPlotFrequencyAxisScale SelectedValue) { SettingsHelper.GetRackUnitSettings()->FrequencyScale = SelectedValue; SettingsHelper.SaveConfig(); })
715     Вызывает AnalyzerParams.OnDisplayFrequencyAxisLabelsButtonToggled.BindLambda([=]() { FSpectrumAnalyzerRackUnitSettings* SpectrumAnalyzerSettings = SettingsHelper.GetRackUnitSettings(); SpectrumAnalyzerSettings->bDisplayFrequencyAxisLabels = !SpectrumAnalyzerSettings->bDisplayFrequencyAxisLabels; SettingsHelper.SaveConfig(); })
721     Вызывает AnalyzerParams.OnDisplaySoundLevelAxisLabelsButtonToggled.BindLambda([=]() { FSpectrumAnalyzerRackUnitSettings* SpectrumAnalyzerSettings = SettingsHelper.GetRackUnitSettings(); SpectrumAnalyzerSettings->bDisplaySoundLevelAxisLabels = !SpectrumAnalyzerSettings->bDisplaySoundLevelAxisLabels; SettingsHelper.SaveConfig(); })
730 Записывает в AnalyzerParams.PlotStyle значение &Params.StyleSet->GetWidgetStyle<FAudioSpectrumPlotStyle>("AudioSpectrumPlot.Style")
732 Возвращает MakeShared<FAudioSpectrumAnalyzer>(AnalyzerParams)
```

<a id="sym-595919"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f0902

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 643 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f0902()
```

Лямбда AST · строки 643–645

```
642 Захват лямбды — [=]
644 Возвращает SettingsHelper.GetRackUnitSettings()->Ballistics
```

<a id="sym-595920"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f0a02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 647 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f0a02()
```

Лямбда AST · строки 647–649

```
646 Захват лямбды — [=]
648 Возвращает SettingsHelper.GetRackUnitSettings()->AnalyzerType
```

<a id="sym-595921"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f0b02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 651 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f0b02()
```

Лямбда AST · строки 651–653

```
650 Захват лямбды — [=]
652 Возвращает SettingsHelper.GetRackUnitSettings()->FFTAnalyzerFFTSize
```

<a id="sym-595922"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f0c02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 655 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f0c02()
```

Лямбда AST · строки 655–657

```
654 Захват лямбды — [=]
656 Возвращает SettingsHelper.GetRackUnitSettings()->CQTAnalyzerFFTSize
```

<a id="sym-595923"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f0d02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 659 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f0d02()
```

Лямбда AST · строки 659–662

```
658 Захват лямбды — [=]
660 Объявляет — const EAudioSpectrumPlotTilt TiltSpectrum = SettingsHelper.GetRackUnitSettings()->TiltSpectrum;
661 Возвращает SAudioSpectrumPlot::GetTiltExponentValue(TiltSpectrum)
```

<a id="sym-595924"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f0e02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 664 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f0e02()
```

Лямбда AST · строки 664–666

```
663 Захват лямбды — [=]
665 Возвращает SettingsHelper.GetRackUnitSettings()->PixelPlotMode
```

<a id="sym-595925"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f0f02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 668 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f0f02()
```

Лямбда AST · строки 668–670

```
667 Захват лямбды — [=]
669 Возвращает SettingsHelper.GetRackUnitSettings()->FrequencyScale
```

<a id="sym-595926"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1002

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 672 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1002()
```

Лямбда AST · строки 672–674

```
671 Захват лямбды — [=]
673 Возвращает SettingsHelper.GetRackUnitSettings()->bDisplayFrequencyAxisLabels
```

<a id="sym-595927"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 676 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1102()
```

Лямбда AST · строки 676–678

```
675 Захват лямбды — [=]
677 Возвращает SettingsHelper.GetRackUnitSettings()->bDisplaySoundLevelAxisLabels
```

<a id="sym-595928"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 681 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1202(EAudioSpectrumAnalyzerBallistics SelectedValue)
```

Лямбда AST · строки 681–684

```
680 Захват лямбды — [=]
682 Записывает в SettingsHelper.GetRackUnitSettings()->Ballistics значение SelectedValue
683 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595929"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 686 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1302(EAudioSpectrumAnalyzerType SelectedValue)
```

Лямбда AST · строки 686–689

```
685 Захват лямбды — [=]
687 Записывает в SettingsHelper.GetRackUnitSettings()->AnalyzerType значение SelectedValue
688 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595930"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 691 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1402(EFFTSize SelectedValue)
```

Лямбда AST · строки 691–694

```
690 Захват лямбды — [=]
692 Записывает в SettingsHelper.GetRackUnitSettings()->FFTAnalyzerFFTSize значение SelectedValue
693 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595931"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1502

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 696 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1502(EConstantQFFTSizeEnum SelectedValue)
```

Лямбда AST · строки 696–699

```
695 Захват лямбды — [=]
697 Записывает в SettingsHelper.GetRackUnitSettings()->CQTAnalyzerFFTSize значение SelectedValue
698 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595932"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1602

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 701 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1602(EAudioSpectrumPlotTilt SelectedValue)
```

Лямбда AST · строки 701–704

```
700 Захват лямбды — [=]
702 Записывает в SettingsHelper.GetRackUnitSettings()->TiltSpectrum значение SelectedValue
703 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595933"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1702

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 706 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1702(EAudioSpectrumPlotFrequencyAxisPixelBucketMode SelectedValue)
```

Лямбда AST · строки 706–709

```
705 Захват лямбды — [=]
707 Записывает в SettingsHelper.GetRackUnitSettings()->PixelPlotMode значение SelectedValue
708 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595934"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1802

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 711 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1802(EAudioSpectrumPlotFrequencyAxisScale SelectedValue)
```

Лямбда AST · строки 711–714

```
710 Захват лямбды — [=]
712 Записывает в SettingsHelper.GetRackUnitSettings()->FrequencyScale значение SelectedValue
713 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595935"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1902

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 716 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1902()
```

Лямбда AST · строки 716–720

```
715 Захват лямбды — [=]
717 Объявляет — FSpectrumAnalyzerRackUnitSettings* SpectrumAnalyzerSettings = SettingsHelper.GetRackUnitSettings();
718 Записывает в SpectrumAnalyzerSettings->bDisplayFrequencyAxisLabels значение !SpectrumAnalyzerSettings->bDisplayFrequencyAxisLabels
719 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595936"></a>

## AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1a02

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumAnalyzer.cpp, строка 722 · function

```
AudioWidgets::FAudioSpectrumAnalyzer::MakeRackUnit::__anonc4d8409f1a02()
```

Лямбда AST · строки 722–726

```
721 Захват лямбды — [=]
723 Объявляет — FSpectrumAnalyzerRackUnitSettings* SpectrumAnalyzerSettings = SettingsHelper.GetRackUnitSettings();
724 Записывает в SpectrumAnalyzerSettings->bDisplaySoundLevelAxisLabels значение !SpectrumAnalyzerSettings->bDisplaySoundLevelAxisLabels
725 Вызывает SettingsHelper.SaveConfig()
```

<a id="sym-595937"></a>

## FAudioSpectrumPlotStyle::FAudioSpectrumPlotStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumPlotStyle.cpp, строка 8 · function

```
FAudioSpectrumPlotStyle::FAudioSpectrumPlotStyle()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-595938"></a>

## FAudioSpectrumPlotStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioSpectrumPlotStyle.cpp, строка 15 · function

```
const FAudioSpectrumPlotStyle & FAudioSpectrumPlotStyle::GetDefault()
```

Границы Ctags · строки 15–19

```
17 Объявляет — static FAudioSpectrumPlotStyle Default;
18 Возвращает Default
```

<a id="sym-595939"></a>

## AudioWidgets::FAudioVectorscope::FAudioVectorscope

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscope.cpp, строка 20 · function

```
AudioWidgets::FAudioVectorscope::FAudioVectorscope(Audio::FDeviceId InAudioDeviceId,const uint32 InNumChannels,const float InTimeWindowMs,const float InMaxTimeWindowMs,const float InAnalysisPeriodMs,const EAudioPanelLayoutType InPanelLayoutType,const FAudioVectorscopePanelStyle * InPanelStyle,TObjectPtr<UAudioBus> InExternalAudioBus)
```

AST · строки 20–43

```
29 Записывает в VectorscopePanelStyle значение InPanelStyle ? *InPanelStyle : FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioVectorscopePanelStyle>("AudioVectorscope.PanelStyle")
31 Если (InExternalAudioBus != nullptr)
33   Вызывает ensure(InExternalAudioBus->GetNumChannels() == InNumChannels)
34   Записывает в AudioBus значение TStrongObjectPtr(InExternalAudioBus.Get())
36 Иначе
36   Если (InNumChannels > 0)
38     Вызывает CreateAudioBus(InNumChannels)
41 Вызывает CreateDataProvider(InAudioDeviceId, InTimeWindowMs, InMaxTimeWindowMs, InAnalysisPeriodMs)
42 Вызывает CreateVectorscopeWidget(InPanelLayoutType)
```

<a id="sym-595940"></a>

## AudioWidgets::FAudioVectorscope::CreateAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscope.cpp, строка 45 · function

```
void AudioWidgets::FAudioVectorscope::CreateAudioBus(const uint32 InNumChannels)
```

AST · строки 45–49

```
47 Записывает в AudioBus значение TStrongObjectPtr(NewObject<UAudioBus>())
48 Записывает в AudioBus->AudioBusChannels значение AudioBusUtils::ConvertIntToEAudioBusChannels(InNumChannels)
```

<a id="sym-595941"></a>

## AudioWidgets::FAudioVectorscope::CreateDataProvider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscope.cpp, строка 51 · function

```
void AudioWidgets::FAudioVectorscope::CreateDataProvider(Audio::FDeviceId InAudioDeviceId,const float InTimeWindowMs,const float InMaxTimeWindowMs,const float InAnalysisPeriodMs)
```

AST · строки 51–63

```
53 Если (InAudioDeviceId == FAudioBusInfo::InvalidAudioDeviceId)
56   Вызывает AudioSamplesDataProvider.Reset()
57   Завершает вызов без значения
60 Вызывает check(AudioBus)
62 Записывает в AudioSamplesDataProvider значение MakeShared<FWaveformAudioSamplesDataProvider>(InAudioDeviceId, AudioBus.Get(), AudioBus->GetNumChannels(), InTimeWindowMs, InMaxTimeWindowMs, InAnalysisPeriodMs)
```

<a id="sym-595942"></a>

## AudioWidgets::FAudioVectorscope::CreateVectorscopeWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscope.cpp, строка 65 · function

```
void AudioWidgets::FAudioVectorscope::CreateVectorscopeWidget(const EAudioPanelLayoutType InPanelLayoutType,const FAudioVectorscopePanelStyle * PanelStyle)
```

AST · строки 65–101

```
67 Объявляет — FFixedSampledSequenceView SequenceView{ .NumDimensions = 2, .SampleRate = 48000 };
69 Если (AudioSamplesDataProvider.IsValid())
72   Записывает в SequenceView значение AudioSamplesDataProvider->GetDataView()
75 Если (PanelStyle)
77   Записывает в VectorscopePanelStyle значение *PanelStyle
80 Если (!VectorscopePanelWidget.IsValid())
82   Записывает в VectorscopePanelWidget значение SNew(SAudioVectorscopePanelWidget, SequenceView) .PanelLayoutType(InPanelLayoutType) .PanelStyle(&VectorscopePanelStyle)
86 Иначе
88   Вызывает VectorscopePanelWidget->BuildWidget(SequenceView, InPanelLayoutType)
91 Если (AudioSamplesDataProvider.IsValid())
94   Вызывает AudioSamplesDataProvider->OnDataViewGenerated.AddSP(VectorscopePanelWidget.Get(), &SAudioVectorscopePanelWidget::ReceiveSequenceView)
96   Если (InPanelLayoutType == EAudioPanelLayoutType::Advanced)
98     Вызывает VectorscopePanelWidget->OnDisplayPersistenceValueChanged.AddSP(AudioSamplesDataProvider.Get(), &FWaveformAudioSamplesDataProvider::SetTimeWindow)
```

<a id="sym-595943"></a>

## AudioWidgets::FAudioVectorscope::StartProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscope.cpp, строка 103 · function

```
void AudioWidgets::FAudioVectorscope::StartProcessing()
```

AST · строки 103–109

```
105 Если (AudioSamplesDataProvider.IsValid())
107   Вызывает AudioSamplesDataProvider->StartProcessing()
```

<a id="sym-595944"></a>

## AudioWidgets::FAudioVectorscope::StopProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscope.cpp, строка 111 · function

```
void AudioWidgets::FAudioVectorscope::StopProcessing()
```

AST · строки 111–117

```
113 Если (AudioSamplesDataProvider.IsValid())
115   Вызывает AudioSamplesDataProvider->StopProcessing()
```

<a id="sym-595945"></a>

## AudioWidgets::FAudioVectorscope::GetAudioBus

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscope.cpp, строка 119 · function

```
UAudioBus * AudioWidgets::FAudioVectorscope::GetAudioBus() const
```

Возвращает результат AudioBus.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает AudioBus.Get()
```

<a id="sym-595946"></a>

## AudioWidgets::FAudioVectorscope::GetPanelWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscope.cpp, строка 124 · function

```
TSharedRef<SWidget> AudioWidgets::FAudioVectorscope::GetPanelWidget() const
```

Возвращает результат VectorscopePanelWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает VectorscopePanelWidget.ToSharedRef()
```

<a id="sym-595947"></a>

## AudioWidgets::FAudioVectorscope::SetAudioBusInfo

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscope.cpp, строка 129 · function

```
void AudioWidgets::FAudioVectorscope::SetAudioBusInfo(const FAudioBusInfo & AudioBusInfo)
```

AST · строки 129–134

```
131 Записывает в AudioBus значение TStrongObjectPtr(AudioBusInfo.AudioBus.Get())
132 Вызывает CreateDataProvider(AudioBusInfo.AudioDeviceId, RackUnitTimeWindowMs, RackUnitMaxTimeWindowMs, RackUnitAnalysisPeriodMs)
133 Вызывает CreateVectorscopeWidget(RackUnitPanelLayoutType)
```

<a id="sym-595948"></a>

## AudioWidgets::FAudioVectorscope::SpawnTab

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscope.cpp, строка 136 · function

```
TSharedRef<SDockTab> AudioWidgets::FAudioVectorscope::SpawnTab(const FSpawnTabArgs & Args) const
```

AST · строки 136–144

```
138 Возвращает SNew(SDockTab) .Clipping(EWidgetClipping::ClipToBounds) .Label(RackUnitTypeInfo.DisplayName) [ GetPanelWidget() ]
```

<a id="sym-595949"></a>

## AudioWidgets::FAudioVectorscope::MakeRackUnit

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscope.cpp, строка 146 · function

```
TSharedRef<IAudioAnalyzerRackUnit> AudioWidgets::FAudioVectorscope::MakeRackUnit(const FAudioAnalyzerRackUnitConstructParams & Params)
```

AST · строки 146–157

```
148 Возвращает MakeShared<FAudioVectorscope>( Params.AudioBusInfo.AudioDeviceId, Params.AudioBusInfo.GetNumChannels(), RackUnitTimeWindowMs, RackUnitMaxTimeWindowMs, RackUnitAnalysisPeriodMs, RackUnitPanelLayoutType, &Params.StyleSet->GetWidgetStyle<FAudioVectorscopePanelStyle>("AudioVectorscope.PanelStyle"), Params.AudioBusInfo.AudioBus)
```

<a id="sym-595950"></a>

## UAudioVectorscope::UAudioVectorscope

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscopeUMG.cpp, строка 14 · function

```
UAudioVectorscope::UAudioVectorscope(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–25

```
15 Инициализирует — : Super(ObjectInitializer) , VectorscopeStyle(FAudioWidgetsStyle::Get().GetWidgetStyle<FAudioVectorscopePanelStyle>("AudioVectorscope.PanelStyle"))
18 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19   Записывает в AccessibleBehavior значение ESlateAccessibleBehavior::NotAccessible
20   Записывает в bCanChildrenBeAccessible значение false
23 Вызывает DummyAudioSamples.Init(0.0f, 100)
24 Записывает в DummyDataView значение FFixedSampledSequenceView{ MakeArrayView(DummyAudioSamples.GetData(), DummyAudioSamples.Num()), 2, 48000 }
```

<a id="sym-595951"></a>

## UAudioVectorscope::CreateDummyVectorscopeWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscopeUMG.cpp, строка 27 · function

```
void UAudioVectorscope::CreateDummyVectorscopeWidget()
```

AST · строки 27–32

```
29 Записывает в VectorscopePanelWidget значение SNew(SAudioVectorscopePanelWidget, DummyDataView) .PanelLayoutType(PanelLayoutType) .PanelStyle(&VectorscopeStyle)
```

<a id="sym-595952"></a>

## UAudioVectorscope::CreateDataProvider

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscopeUMG.cpp, строка 34 · function

```
void UAudioVectorscope::CreateDataProvider()
```

AST · строки 34–49

```
36 Объявляет — UWorld* World = GetWorld();
37 Если (!World)
39   Завершает вызов без значения
42 Объявляет — const FAudioDeviceHandle AudioDevice = World->GetAudioDevice();
43 Если (!AudioDevice.IsValid())
45   Завершает вызов без значения
48 Записывает в AudioSamplesDataProvider значение MakeShared<AudioWidgets::FWaveformAudioSamplesDataProvider>(AudioDevice.GetDeviceID(), AudioBus, AudioBus->GetNumChannels(), DisplayPersistenceMs, MaxDisplayPersistenceMs, AnalysisPeriodMs)
```

<a id="sym-595953"></a>

## UAudioVectorscope::CreateVectorscopeWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscopeUMG.cpp, строка 51 · function

```
void UAudioVectorscope::CreateVectorscopeWidget()
```

AST · строки 51–70

```
53 Вызывает check(AudioSamplesDataProvider)
55 Объявляет — using namespace AudioWidgets;
57 Объявляет — const FFixedSampledSequenceView SequenceView = AudioSamplesDataProvider->GetDataView();
59 Записывает в VectorscopePanelWidget значение SNew(SAudioVectorscopePanelWidget, SequenceView) .PanelLayoutType(PanelLayoutType) .PanelStyle(&VectorscopeStyle)
64 Вызывает AudioSamplesDataProvider->OnDataViewGenerated.AddSP(VectorscopePanelWidget.Get(), &SAudioVectorscopePanelWidget::ReceiveSequenceView)
66 Если (PanelLayoutType == EAudioPanelLayoutType::Advanced)
68   Вызывает VectorscopePanelWidget->OnDisplayPersistenceValueChanged.AddSP(AudioSamplesDataProvider.Get(), &FWaveformAudioSamplesDataProvider::SetTimeWindow)
```

<a id="sym-595954"></a>

## UAudioVectorscope::RebuildWidget

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscopeUMG.cpp, строка 72 · function

```
TSharedRef<SWidget> UAudioVectorscope::RebuildWidget()
```

AST · строки 72–87

```
74 Записывает в DisplayPersistenceMs значение FMath::Clamp(DisplayPersistenceMs, 10.0f, MaxDisplayPersistenceMs)
76 Если (!AudioBus)
78   Вызывает CreateDummyVectorscopeWidget()
80 Иначе
82   Вызывает CreateDataProvider()
83   Вызывает CreateVectorscopeWidget()
86 Возвращает VectorscopePanelWidget.ToSharedRef()
```

<a id="sym-595955"></a>

## UAudioVectorscope::SynchronizeProperties

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscopeUMG.cpp, строка 89 · function

```
void UAudioVectorscope::SynchronizeProperties()
```

AST · строки 89–143

```
91 Вызывает Super::SynchronizeProperties()
93 Записывает в DisplayPersistenceMs значение FMath::Clamp(DisplayPersistenceMs, 10.0f, MaxDisplayPersistenceMs)
95 Если (!AudioBus)
97   Если (AudioSamplesDataProvider.IsValid())
99     Вызывает AudioSamplesDataProvider.Reset()
100     Вызывает CreateDummyVectorscopeWidget()
103 Иначе
105   Если (!AudioSamplesDataProvider.IsValid() || AudioBus != AudioSamplesDataProvider->GetAudioBus())
107     Вызывает CreateDataProvider()
108     Вызывает CreateVectorscopeWidget()
112 Если (AudioSamplesDataProvider.IsValid())
114   Если (MaxDisplayPersistenceMs != AudioSamplesDataProvider->GetMaxTimeWindowMs())
116     Вызывает AudioSamplesDataProvider->SetMaxTimeWindowMs(MaxDisplayPersistenceMs)
119   Вызывает AudioSamplesDataProvider->SetTimeWindow(DisplayPersistenceMs)
121   Вызывает AudioSamplesDataProvider->RequestSequenceView(TRange<double>::Inclusive(0, 1))
124 Если (VectorscopePanelWidget.IsValid())
126   Если (PanelLayoutType != VectorscopePanelWidget->GetPanelLayoutType() && AudioSamplesDataProvider.IsValid())
128     Вызывает CreateVectorscopeWidget()
131   Вызывает VectorscopePanelWidget->UpdateValueGridOverlayStyle(VectorscopeStyle.ValueGridStyle)
132   Вызывает VectorscopePanelWidget->SetValueGridOverlayMaxNumDivisions(GridDivisions)
134   Вызывает VectorscopePanelWidget->UpdateSequenceVectorViewerStyle(VectorscopeStyle.VectorViewerStyle)
136   Вызывает VectorscopePanelWidget->SetMaxDisplayPersistence(MaxDisplayPersistenceMs)
138   Вызывает VectorscopePanelWidget->SetDisplayPersistence(DisplayPersistenceMs)
139   Вызывает VectorscopePanelWidget->SetVectorViewerScaleFactor(Scale)
141   Вызывает VectorscopePanelWidget->SetGridVisibility(bShowGrid)
```

<a id="sym-595956"></a>

## UAudioVectorscope::ReleaseSlateResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscopeUMG.cpp, строка 145 · function

```
void UAudioVectorscope::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 145–150

```
147 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
149 Вызывает VectorscopePanelWidget.Reset()
```

<a id="sym-595957"></a>

## UAudioVectorscope::GetPaletteCategory

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscopeUMG.cpp, строка 153 · function

```
const FText UAudioVectorscope::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Audio", "Audio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает LOCTEXT("Audio", "Audio")
```

<a id="sym-595958"></a>

## UAudioVectorscope::StartProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscopeUMG.cpp, строка 159 · function

```
void UAudioVectorscope::StartProcessing()
```

AST · строки 159–165

```
161 Если (AudioSamplesDataProvider.IsValid())
163   Вызывает AudioSamplesDataProvider->StartProcessing()
```

<a id="sym-595959"></a>

## UAudioVectorscope::StopProcessing

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioVectorscopeUMG.cpp, строка 167 · function

```
void UAudioVectorscope::StopProcessing()
```

AST · строки 167–173

```
169 Если (AudioSamplesDataProvider.IsValid())
171   Вызывает AudioSamplesDataProvider->StopProcessing()
```

<a id="sym-595960"></a>

## FAudioWidgetsModule::StartupModule

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgets.cpp, строка 17 · function

```
void FAudioWidgetsModule::StartupModule()
```

AST · строки 17–34

```
19 Объявляет — using namespace AudioWidgets;
23 Вызывает FModuleManager::Get().LoadModuleChecked<FAdvancedWidgetsModule>("AdvancedWidgets")
25 Вызывает FAudioWidgetsStyle::Get()
28 Вызывает RegisterAudioAnalyzerRackUnitType(&FAudioLoudnessMeter::RackUnitTypeInfo)
29 Вызывает RegisterAudioAnalyzerRackUnitType(&FAudioMeter::RackUnitTypeInfo)
30 Вызывает RegisterAudioAnalyzerRackUnitType(&FAudioOscilloscope::RackUnitTypeInfo)
31 Вызывает RegisterAudioAnalyzerRackUnitType(&FAudioVectorscope::RackUnitTypeInfo)
32 Вызывает RegisterAudioAnalyzerRackUnitType(&FAudioSpectrogram::RackUnitTypeInfo)
33 Вызывает RegisterAudioAnalyzerRackUnitType(&FAudioSpectrumAnalyzer::RackUnitTypeInfo)
```

<a id="sym-595961"></a>

## FAudioWidgetsModule::ShutdownModule

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgets.cpp, строка 36 · function

```
void FAudioWidgetsModule::ShutdownModule()
```

Передаёт управление AudioWidgets::FAudioAnalyzerRackUnitRegistry::TearDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает AudioWidgets::FAudioAnalyzerRackUnitRegistry::TearDown()
```

<a id="sym-595962"></a>

## FAudioWidgetsModule::RegisterAudioAnalyzerRackUnitType

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgets.cpp, строка 41 · function

```
void FAudioWidgetsModule::RegisterAudioAnalyzerRackUnitType(const AudioWidgets::FAudioAnalyzerRackUnitTypeInfo * RackUnitTypeInfo)
```

AST · строки 41–44

```
43 Вызывает AudioWidgets::FAudioAnalyzerRackUnitRegistry::Get().RegisterRackUnitType(RackUnitTypeInfo)
```

<a id="sym-595963"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioWidgets)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-595964"></a>

## FAudioTextBoxStyle::FAudioTextBoxStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 22 · function

```
FAudioTextBoxStyle::FAudioTextBoxStyle()
```

AST · строки 22–26

```
23 Инициализирует — : BackgroundImage(FSlateRoundedBoxBrush(FStyleColors::White, 4.0f, FVector2D(56.0f, 28.0f))) , BackgroundColor(FStyleColors::Recessed)
25 Пустое тело функции.
```

<a id="sym-595965"></a>

## FAudioTextBoxStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 28 · function

```
void FAudioTextBoxStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

Передаёт управление OutBrushes.Add с аргументами &BackgroundImage. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает OutBrushes.Add(&BackgroundImage)
```

<a id="sym-595966"></a>

## FAudioTextBoxStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 35 · function

```
const FAudioTextBoxStyle & FAudioTextBoxStyle::GetDefault()
```

Границы Ctags · строки 35–39

```
37 Объявляет — static FAudioTextBoxStyle Default;
38 Возвращает Default
```

<a id="sym-595967"></a>

## FAudioSliderStyle::FAudioSliderStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 42 · function

```
FAudioSliderStyle::FAudioSliderStyle()
```

AST · строки 42–52

```
43 Инициализирует — : SliderStyle(FSliderStyle::GetDefault()) , TextBoxStyle(FAudioTextBoxStyle::GetDefault()) , WidgetBackgroundImage(FSlateOptionalBrush()) , SliderBackgroundColor(FStyleColors::AccentGray) , SliderBackgroundSize(FVector2D(28.0f, 450.0f)) , LabelPadding(0.0f) , SliderBarColor(FStyleColors::Black) , SliderThumbColor(FStyleColors::White)
51 Пустое тело функции.
```

<a id="sym-595968"></a>

## FAudioSliderStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 54 · function

```
void FAudioSliderStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

Передаёт управление OutBrushes.Add с аргументами &WidgetBackgroundImage. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает OutBrushes.Add(&WidgetBackgroundImage)
```

<a id="sym-595969"></a>

## FAudioSliderStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 61 · function

```
const FAudioSliderStyle & FAudioSliderStyle::GetDefault()
```

Границы Ctags · строки 61–65

```
63 Объявляет — static FAudioSliderStyle Default;
64 Возвращает Default
```

<a id="sym-595970"></a>

## FAudioRadialSliderStyle::FAudioRadialSliderStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 68 · function

```
FAudioRadialSliderStyle::FAudioRadialSliderStyle()
```

AST · строки 68–76

```
69 Инициализирует — : TextBoxStyle(FAudioTextBoxStyle::GetDefault()) , CenterBackgroundColor(FStyleColors::Recessed) , SliderBarColor(FStyleColors::AccentGray) , SliderProgressColor(FStyleColors::White) , LabelPadding(0.0f) , DefaultSliderRadius(50.0f)
75 Пустое тело функции.
```

<a id="sym-595971"></a>

## FAudioRadialSliderStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 80 · function

```
const FAudioRadialSliderStyle & FAudioRadialSliderStyle::GetDefault()
```

Границы Ctags · строки 80–84

```
82 Объявляет — static FAudioRadialSliderStyle Default;
83 Возвращает Default
```

<a id="sym-595972"></a>

## FSampledSequenceViewerStyle::FSampledSequenceViewerStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 88 · function

```
FSampledSequenceViewerStyle::FSampledSequenceViewerStyle()
```

AST · строки 88–101

```
89 Инициализирует — : SequenceColor(FLinearColor::White) , SequenceLineThickness(1.f) , MajorGridLineColor(FLinearColor::Black) , MinorGridLineColor(FLinearColor(0.f, 0.f, 0.f, 0.5f)) , ZeroCrossingLineColor(FLinearColor::Black) , ZeroCrossingLineThickness(1.f) , SampleMarkersSize(2.5f) , SequenceBackgroundColor(FLinearColor(0.02f, 0.02f, 0.02f, 1.f)) , BackgroundBrush(*FAppStyle::GetBrush(AudioWidgetStylesSharedParams::BackgroundBrushName)) , DesiredWidth(AudioWidgetStylesSharedParams::DefaultWidth) , DesiredHeight(AudioWidgetStylesSharedParams::DefaultHeight)
100 Пустое тело функции.
```

<a id="sym-595973"></a>

## FSampledSequenceViewerStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 103 · function

```
const FSampledSequenceViewerStyle & FSampledSequenceViewerStyle::GetDefault()
```

Границы Ctags · строки 103–107

```
105 Объявляет — static FSampledSequenceViewerStyle Default;
106 Возвращает Default
```

<a id="sym-595974"></a>

## FSampledSequenceViewerStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 109 · function

```
void FSampledSequenceViewerStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

Передаёт управление OutBrushes.Add с аргументами &BackgroundBrush. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает OutBrushes.Add(&BackgroundBrush)
```

<a id="sym-595975"></a>

## FPlayheadOverlayStyle::FPlayheadOverlayStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 116 · function

```
FPlayheadOverlayStyle::FPlayheadOverlayStyle()
```

AST · строки 116–122

```
117 Инициализирует — : PlayheadColor(AudioWidgetStylesSharedParams::PlayheadColor) , PlayheadWidth(1.0f) , DesiredWidth(AudioWidgetStylesSharedParams::DefaultWidth) , DesiredHeight(AudioWidgetStylesSharedParams::DefaultHeight)
121 Пустое тело функции.
```

<a id="sym-595976"></a>

## FPlayheadOverlayStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 124 · function

```
const FPlayheadOverlayStyle & FPlayheadOverlayStyle::GetDefault()
```

Границы Ctags · строки 124–128

```
126 Объявляет — static FPlayheadOverlayStyle Default;
127 Возвращает Default
```

<a id="sym-595977"></a>

## FFixedSampleSequenceRulerStyle::FFixedSampleSequenceRulerStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 132 · function

```
FFixedSampleSequenceRulerStyle::FFixedSampleSequenceRulerStyle()
```

AST · строки 132–145

```
133 Инициализирует — : HandleWidth(15.f) , HandleColor(AudioWidgetStylesSharedParams::PlayheadColor) , HandleBrush() , TicksColor(AudioWidgetStylesSharedParams::RulerTicksColor) , TicksTextColor(AudioWidgetStylesSharedParams::RulerTicksColor) , TicksTextFont(FAppStyle::GetFontStyle("Regular")) , TicksTextOffset(5.f) , BackgroundColor(FLinearColor::Black) , BackgroundBrush(*FAppStyle::GetBrush(AudioWidgetStylesSharedParams::BackgroundBrushName)) , DesiredWidth(AudioWidgetStylesSharedParams::DefaultWidth) , DesiredHeight(30.f)
144 Пустое тело функции.
```

<a id="sym-595978"></a>

## FFixedSampleSequenceRulerStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 147 · function

```
const FFixedSampleSequenceRulerStyle & FFixedSampleSequenceRulerStyle::GetDefault()
```

Границы Ctags · строки 147–151

```
149 Объявляет — static FFixedSampleSequenceRulerStyle Default;
150 Возвращает Default
```

<a id="sym-595979"></a>

## FFixedSampleSequenceRulerStyle::GetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 153 · function

```
void FFixedSampleSequenceRulerStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 153–157

```
155 Вызывает OutBrushes.Add(&HandleBrush)
156 Вызывает OutBrushes.Add(&BackgroundBrush)
```

<a id="sym-595980"></a>

## FSampledSequenceValueGridOverlayStyle::FSampledSequenceValueGridOverlayStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 159 · function

```
FSampledSequenceValueGridOverlayStyle::FSampledSequenceValueGridOverlayStyle()
```

AST · строки 159–167

```
160 Инициализирует — : GridColor(FLinearColor::Black) , GridThickness(1.f) , LabelTextColor(FLinearColor::White) , LabelTextFont(FAppStyle::GetFontStyle("Regular")) , DesiredWidth(AudioWidgetStylesSharedParams::DefaultWidth) , DesiredHeight(AudioWidgetStylesSharedParams::DefaultHeight)
166 Пустое тело функции.
```

<a id="sym-595981"></a>

## FSampledSequenceValueGridOverlayStyle::GetDefault

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsSlateTypes.cpp, строка 169 · function

```
const FSampledSequenceValueGridOverlayStyle & FSampledSequenceValueGridOverlayStyle::GetDefault()
```

Границы Ctags · строки 169–173

```
171 Объявляет — static FSampledSequenceValueGridOverlayStyle Default;
172 Возвращает Default
```

<a id="sym-595982"></a>

## FAudioWidgetsStyle::FAudioWidgetsStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsStyle.cpp, строка 35 · function

```
FAudioWidgetsStyle::FAudioWidgetsStyle()
```

AST · строки 35–187

```
36 Инициализирует — : FSlateStyleSet(StyleName)
38 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
39 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Runtime/AudioWidgets/Content"))
40 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
41 Вызывает SetResources()
42 Вызывает SetupStyles()
47 Объявляет — const float LabelWidth = 64.0f;
48 Объявляет — const float LabelHeight = 28.0f;
49 Объявляет — const FVector2D LabelBackgroundSize = FVector2D(LabelWidth, LabelHeight);
50 Объявляет — const FLinearColor LabelBackgroundColor = FStyleColors::Recessed.GetSpecifiedColor();
51 Объявляет — const float LabelCornerRadius = 4.0f;
53 Вызывает Set("AudioTextBox.Style", FAudioTextBoxStyle() .SetBackgroundColor(FStyleColors::Recessed) .SetBackgroundImage(FSlateRoundedBoxBrush(FStyleColors::White, LabelCornerRadius, LabelBackgroundSize)))
61 Объявляет — const FVector2D ThumbImageSize = FVector2D(22.0f, 22.0f);
63 Объявляет — const float SliderBarWidth = 10.0f;
64 Объявляет — const float SliderBarHeight = 432.0f;
65 Объявляет — const float SliderBackgroundOutlineWidth = 9.0f;
66 Объявляет — const FVector2D SliderBarCapSize = FVector2D(SliderBarWidth, SliderBarWidth / 2.0f);
67 Объявляет — const FVector2D SliderBarRectangleSize = FVector2D(SliderBarWidth, SliderBarHeight - SliderBarWidth);
69 Объявляет — const float SliderBackgroundWidth = 28.0f;
70 Объявляет — const float SliderBackgroundHeight = 450.0f;
71 Объявляет — const FVector2D SliderBackgroundCapSize = FVector2D(SliderBackgroundWidth, SliderBackgroundWidth / 2.0f);
72 Объявляет — const FVector2D SliderBackgroundRectangleSize = FVector2D(SliderBackgroundWidth, SliderBackgroundHeight - SliderBackgroundWidth);
73 Объявляет — const FVector2D SliderBackgroundSize = FVector2D(SliderBackgroundWidth, SliderBackgroundHeight);
75 Объявляет — const float LabelPadding = 3.0f;
76 Объявляет — const FVector2D SliderDesiredWidgetSizeVertical = FVector2D(LabelBackgroundSize.X, LabelBackgroundSize.Y + LabelPadding + SliderBackgroundHeight);
77 Объявляет — const FVector2D SliderDesiredWidgetSizeHorizontal = FVector2D(SliderBackgroundHeight + LabelBackgroundSize.X + LabelPadding, SliderBackgroundWidth);
79 Объявляет — const FSlateColor ThumbColor = FStyleColors::White;
80 Объявляет — FSlateRoundedBoxBrush ThumbImage = FSlateRoundedBoxBrush(ThumbColor, ThumbImageSize.X / 2.0f, ThumbImageSize);
81 Объявляет — FSlateRoundedBoxBrush WidgetBackgroundImage = FSlateRoundedBoxBrush(FStyleColors::White, LabelCornerRadius, SliderDesiredWidgetSizeVertical);
83 Вызывает Set("AudioSlider.Slider", FSliderStyle() .SetNormalBarImage(FSlateNoResource()) .SetHoveredBarImage(FSlateNoResource()) .SetDisabledBarImage(FSlateNoResource()) .SetNormalThumbImage(ThumbImage) .SetHoveredThumbImage(ThumbImage) .SetDisabledThumbImage(FSlateNoResource()) )
92 Вызывает Set("AudioSlider.Style", FAudioSliderStyle() .SetSliderStyle(FSliderStyle() .SetNormalBarImage(FSlateNoResource()) .SetHoveredBarImage(FSlateNoResource()) .SetDisabledBarImage(FSlateNoResource()) .SetNormalThumbImage(ThumbImage) .SetHoveredThumbImage(ThumbImage) .SetDisabledThumbImage(FSlateNoResource())) .SetTextBoxStyle(FAudioTextBoxStyle::GetDefault()) .SetWidgetBackgroundImage(WidgetBackgroundImage) .SetSliderBackgroundColor(FStyleColors::Recessed) .SetSliderBarColor(FStyleColors::Black) .SetSliderThumbColor(ThumbColor) .SetSliderBackgroundSize(SliderBackgroundSize) .SetWidgetBackgroundColor(FStyleColors::Transparent) .SetLabelPadding(LabelPadding) )
113 Объявляет — const float RadialSliderDefaultRadius = 50.0f;
114 Объявляет — const FVector2D RadialSliderDesiredSize = FVector2D(RadialSliderDefaultRadius, RadialSliderDefaultRadius + LabelPadding + LabelHeight);
115 Вызывает Set("AudioRadialSlider.DesiredWidgetSize", RadialSliderDesiredSize)
117 Вызывает Set("AudioRadialSlider.Style", FAudioRadialSliderStyle() .SetTextBoxStyle(FAudioTextBoxStyle::GetDefault()) .SetCenterBackgroundColor(FStyleColors::Recessed) .SetSliderProgressColor(FStyleColors::White) .SetSliderBarColor(FStyleColors::AccentGray) .SetLabelPadding(3.0f) .SetDefaultSliderRadius(50.0f))
128 Вызывает Set("SampledSequenceViewer.Style", FSampledSequenceViewerStyle())
133 Вызывает Set("FixedSampledSequenceRuler.Style", FFixedSampleSequenceRulerStyle() .SetHandleBrush(*GetBrush(AudioWidgetsStylePrivate::ScrubHandleBrushName)))
139 Вызывает Set("PlayheadOverlay.Style", FPlayheadOverlayStyle())
145 Вызывает Set("ValueGridOverlay.Style", FSampledSequenceValueGridOverlayStyle())
150 Вызывает Set("AudioMaterialKnob.Style", FAudioMaterialKnobStyle())
155 Вызывает Set("AudioMaterialMeter.Style", FAudioMaterialMeterStyle())
160 Вызывает Set("AudioMaterialEnvelope.Style", FAudioMaterialEnvelopeStyle())
165 Вызывает Set("AudioMaterialButton.Style", FAudioMaterialButtonStyle())
170 Вызывает Set("AudioMaterialSlider.Style", FAudioMaterialSliderStyle() .SetTextBoxStyle(FAudioTextBoxStyle::GetDefault()))
176 Вызывает Set("AudioMeter.DefaultColorStyle", FAudioMeterDefaultColorStyle())
177 Вызывает Set("AudioMeter.Style", FAudioMeterStyle())
178 Вызывает Set("AudioOscilloscope.PanelStyle", FAudioOscilloscopePanelStyle())
179 Вызывает Set("AudioSpectrumPlot.Style", FAudioSpectrumPlotStyle())
180 Вызывает Set("AudioVectorscope.PanelStyle", FAudioVectorscopePanelStyle())
181 Вызывает Set("SampledSequenceVectorViewer.Style", FSampledSequenceVectorViewerStyle())
182 Вызывает Set("TriggerThresholdLine.Style", FTriggerThresholdLineStyle())
184 Вызывает Set("AudioAnalyzerRack.BackgroundColor", FLinearColor::Transparent)
186 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-595983"></a>

## FAudioWidgetsStyle::SetResources

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsStyle.cpp, строка 188 · function

```
void FAudioWidgetsStyle::SetResources()
```

AST · строки 188–191

```
190 Вызывает Set(AudioWidgetsStylePrivate::ScrubHandleBrushName, new FSlateBoxBrush(LoadObject<UTexture2D>(nullptr, TEXT("/AudioWidgets/Resources/ScrubHandleDown_Clamped.ScrubHandleDown_Clamped")), FMargin(6.f / 13.f, 3.f / 12.f, 6.f / 13.f, 7.f / 12.f)))
```

<a id="sym-595984"></a>

## FAudioWidgetsStyle::SetupStyles

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsStyle.cpp, строка 193 · function

```
void FAudioWidgetsStyle::SetupStyles()
```

AST · строки 193–221

```
195 Объявляет — const FVector2f Icon16x16 = FVector2f(16.0f, 16.0f);
196 Объявляет — const FVector2f Icon20x20 = FVector2f(20.0f, 20.0f);
197 Объявляет — const FVector2f Icon30x30 = FVector2f(30.0f, 30.0f);
199 Вызывает Set("AudioWidgetsStyle.FadeIn", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/FadeIn_20"), Icon20x20))
200 Вызывает Set("AudioWidgetsStyle.FadeInLinear", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/FadeInLinear_16"), Icon16x16))
201 Вызывает Set("AudioWidgetsStyle.FadeInLogarithmic", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/FadeInLogarithmic_16"), Icon16x16))
202 Вызывает Set("AudioWidgetsStyle.FadeInExponential", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/FadeInExponential_16"), Icon16x16))
203 Вызывает Set("AudioWidgetsStyle.FadeInSigmoid", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/FadeInSigmoid_16"), Icon16x16))
205 Вызывает Set("AudioWidgetsStyle.FadeOut", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/FadeOut_20"), Icon20x20))
206 Вызывает Set("AudioWidgetsStyle.FadeOutLinear", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/FadeOutLinear_16"), Icon16x16))
207 Вызывает Set("AudioWidgetsStyle.FadeOutLogarithmic", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/FadeOutLogarithmic_16"), Icon16x16))
208 Вызывает Set("AudioWidgetsStyle.FadeOutExponential", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/FadeOutExponential_16"), Icon16x16))
209 Вызывает Set("AudioWidgetsStyle.FadeOutSigmoid", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/FadeOutSigmoid_16"), Icon16x16))
211 Вызывает Set("AudioWidgetsStyle.FadeStart", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/FadeStart_30"), Icon30x30))
212 Вызывает Set("AudioWidgetsStyle.FadeEnd", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/FadeEnd_30"), Icon30x30))
214 Вызывает Set("AudioWidgetsStyle.MarkerAdd", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/Marker_20"), Icon20x20))
215 Вызывает Set("AudioWidgetsStyle.MarkerDelete", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/MarkerDelete_20"), Icon20x20))
217 Вызывает Set("AudioWidgetsStyle.LoopStart", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/LoopStart_30"), Icon30x30))
218 Вызывает Set("AudioWidgetsStyle.LoopEnd", new IMAGE_BRUSH_SVG(TEXT("Slate/Icons/LoopEnd_30"), Icon30x30))
220 Вызывает Set("AudioWidgetsStyle.Reset", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Reset", Icon16x16))
```

<a id="sym-595985"></a>

## FAudioWidgetsStyle::~FAudioWidgetsStyle

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsStyle.cpp, строка 223 · function

```
FAudioWidgetsStyle::~FAudioWidgetsStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-595986"></a>

## FAudioWidgetsStyle::Get

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsStyle.cpp, строка 228 · function

```
FAudioWidgetsStyle & FAudioWidgetsStyle::Get()
```

Границы Ctags · строки 228–232

```
230 Объявляет — static FAudioWidgetsStyle Inst;
231 Возвращает Inst
```

<a id="sym-595987"></a>

## AudioWidgetsUtils::RouteMouseInput

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsUtils.cpp, строка 5 · function

```
FReply AudioWidgetsUtils::RouteMouseInput(WidgetMouseInputFunction InputFunction,const FPointerEvent & MouseEvent,TArrayView<TSharedPtr<SWidget>> WidgetsStack,const bool bReverse)
```

AST с фрагментами · строки 5–37

```
7 Объявляет — FReply TransformationInteraction = FReply::Unhandled();
9 Объявляет — const int32 StartIndex = bReverse ? WidgetsStack.Num() - 1 : 0;
11 Объявляет — auto ExitCondition = [&bReverse, &WidgetsStack](const int32 i) { return bReverse ? i >= 0 : i < WidgetsStack.Num(); };
16 Объявляет — auto Increment = [&bReverse](int32& i) { i = bReverse ? i - 1 : i + 1; };
21 Цикл — for (int32 i = StartIndex; ExitCondition(i); Increment(i))
23   Объявляет — const TSharedPtr<SWidget>& LayerWidget = WidgetsStack[i];
25   Если (LayerWidget)
27     Записывает в TransformationInteraction значение (LayerWidget.Get()->*InputFunction)(LayerWidget->GetTickSpaceGeometry(), MouseEvent)
29     Если (TransformationInteraction.IsEventHandled())
31       Возвращает TransformationInteraction
36 Возвращает TransformationInteraction
```

<a id="sym-595988"></a>

## AudioWidgetsUtils::RouteMouseInput::__anon2ef2c9ee0102

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsUtils.cpp, строка 12 · function

```
AudioWidgetsUtils::RouteMouseInput::__anon2ef2c9ee0102(const int32 i)
```

Лямбда AST · строки 12–14

```
11 Захват лямбды — [&bReverse, &WidgetsStack]
13 Возвращает bReverse ? i >= 0 : i < WidgetsStack.Num()
```

<a id="sym-595989"></a>

## AudioWidgetsUtils::RouteMouseInput::__anon2ef2c9ee0202

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsUtils.cpp, строка 17 · function

```
AudioWidgetsUtils::RouteMouseInput::__anon2ef2c9ee0202(int32& i)
```

Лямбда AST · строки 17–19

```
16 Захват лямбды — [&bReverse]
18 Записывает в i значение bReverse ? i - 1 : i + 1
```

<a id="sym-595990"></a>

## AudioWidgetsUtils::RouteCursorQuery

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsUtils.cpp, строка 39 · function

```
FCursorReply AudioWidgetsUtils::RouteCursorQuery(const FPointerEvent & CursorEvent,TArrayView<const TSharedPtr<SWidget>> WidgetsStack,const bool bReverse)
```

AST · строки 39–71

```
41 Объявляет — FCursorReply CursorReply = FCursorReply::Unhandled();
43 Объявляет — const int32 StartIndex = bReverse ? WidgetsStack.Num() - 1 : 0;
45 Объявляет — auto ExitCondition = [&bReverse, &WidgetsStack](const int32 i) { return bReverse ? i >= 0 : i < WidgetsStack.Num(); };
50 Объявляет — auto Increment = [&bReverse](int32& i) { i = bReverse ? i - 1 : i + 1; };
55 Цикл — for (int32 i = StartIndex; ExitCondition(i); i = bReverse ? i - 1 : i + 1)
57   Объявляет — const TSharedPtr<SWidget>& LayerWidget = WidgetsStack[i];
59   Если (LayerWidget)
61     Записывает в CursorReply значение LayerWidget->OnCursorQuery(LayerWidget->GetTickSpaceGeometry(), CursorEvent)
63     Если (CursorReply.IsEventHandled())
65       Возвращает CursorReply
70 Возвращает CursorReply
```

<a id="sym-595991"></a>

## AudioWidgetsUtils::RouteCursorQuery::__anon2ef2c9ee0302

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsUtils.cpp, строка 46 · function

```
AudioWidgetsUtils::RouteCursorQuery::__anon2ef2c9ee0302(const int32 i)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [&bReverse, &WidgetsStack]
47 Возвращает bReverse ? i >= 0 : i < WidgetsStack.Num()
```

<a id="sym-595992"></a>

## AudioWidgetsUtils::RouteCursorQuery::__anon2ef2c9ee0402

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/AudioWidgetsUtils.cpp, строка 51 · function

```
AudioWidgetsUtils::RouteCursorQuery::__anon2ef2c9ee0402(int32& i)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [&bReverse]
52 Записывает в i значение bReverse ? i - 1 : i + 1
```

<a id="sym-595993"></a>

## FFixedSampledSequenceGridData::FFixedSampledSequenceGridData

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/FixedSampledSequenceGridData.cpp, строка 9 · function

```
FFixedSampledSequenceGridData::FFixedSampledSequenceGridData(const uint32 InTotalFrames,const uint32 InSampleRateHz,const FSlateFontInfo & InTicksTimeFont,const float InGridSizePixels)
```

AST · строки 9–16

```
10 Инициализирует — : DisplayRange(TRange<uint32>::Inclusive(0, InTotalFrames)) , GridSizePixels(InGridSizePixels) , TicksTimeFont(InTicksTimeFont) , GridFrameRate(InSampleRateHz, 1)
15 Вызывает UpdateGridMetrics(GridSizePixels)
```

<a id="sym-595994"></a>

## FFixedSampledSequenceGridData::FFixedSampledSequenceGridData

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/FixedSampledSequenceGridData.cpp, строка 18 · function

```
FFixedSampledSequenceGridData::FFixedSampledSequenceGridData(const uint32 InTotalFrames,const uint32 InSampleRateHz,const float InGridSizePixels,const FSlateFontInfo * InTicksTimeFont)
```

AST · строки 18–30

```
19 Инициализирует — : TotalFrames(InTotalFrames) , DisplayRange(TRange<uint32>::Inclusive(0, InTotalFrames)) , GridSizePixels(InGridSizePixels) , GridFrameRate(InSampleRateHz, 1)
24 Если (InTicksTimeFont)
26   Записывает в TicksTimeFont значение *InTicksTimeFont
29 Вызывает UpdateGridMetrics(GridSizePixels)
```

<a id="sym-595995"></a>

## FFixedSampledSequenceGridData::UpdateDisplayRange

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/FixedSampledSequenceGridData.cpp, строка 32 · function

```
void FFixedSampledSequenceGridData::UpdateDisplayRange(const TRange<uint32> InDisplayRange)
```

AST с фрагментами · строки 32–43

```
34 Вызывает check(DisplayRange.Size<uint32>() >= 2)
36 Если (InDisplayRange == DisplayRange)
38   Завершает вызов без значения
41 Записывает в DisplayRange значение InDisplayRange
42 Вызывает UpdateGridMetrics(GridSizePixels)
```

<a id="sym-595996"></a>

## FFixedSampledSequenceGridData::UpdateGridMetrics

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/FixedSampledSequenceGridData.cpp, строка 45 · function

```
bool FFixedSampledSequenceGridData::UpdateGridMetrics(const float InGridSizePixels)
```

AST · строки 45–86

```
47 Если (GridSizePixels != InGridSizePixels)
49   Записывает в GridSizePixels значение InGridSizePixels
52 Объявляет — const float WaveformDurationSeconds = TotalFrames / (double)GridFrameRate.Numerator;
53 Объявляет — const double StartTimeSeconds = DisplayRange.GetLowerBoundValue() / (double)GridFrameRate.Numerator;
54 Объявляет — const double DisplayedDuration = (DisplayRange.Size<double>() - 1) / GridFrameRate.Numerator;
55 Объявляет — const double PixelsPerSecond = GridSizePixels / DisplayedDuration;
56 Объявляет — double MajorGridStepSeconds = 0.0;
57 Объявляет — float MinTicksPixelSpacing = 30.0f;
60 Объявляет — TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
61 Объявляет — FString LongestDisplayedTimeString = FString::Printf(TEXT("%.3f"), WaveformDurationSeconds * DisplayRange.GetUpperBoundValue());
62 Объявляет — FVector2D MaxTextSize = FontMeasureService->Measure(LongestDisplayedTimeString, TicksTimeFont);
63 Записывает в MinTicksPixelSpacing значение MaxTextSize.X
67 Если (!GridFrameRate.ComputeGridSpacing(PixelsPerSecond, MajorGridStepSeconds, GridMetrics.NumMinorGridDivisions, MinTicksPixelSpacing + 5.f))
69   Возвращает false
72 Объявляет — const bool bZeroGridOffset = DisplayRange.Size<uint32>() < GridSizePixels;
73 Объявляет — const double GridOffset = bZeroGridOffset ? 0 : FGenericPlatformMath::Fmod(StartTimeSeconds, MajorGridStepSeconds);
74 Записывает в GridMetrics.FirstMajorTickX значение (0.f - GridOffset) * PixelsPerSecond
75 Записывает в GridMetrics.MajorGridXStep значение MajorGridStepSeconds * PixelsPerSecond
76 Записывает в GridMetrics.StartFrame значение DisplayRange.GetLowerBoundValue()
77 Записывает в GridMetrics.PixelsPerFrame значение PixelsPerSecond / GridFrameRate.Numerator
78 Записывает в GridMetrics.SampleRate значение GridFrameRate.Numerator
80 Если (OnGridMetricsUpdated.IsBound())
82   Вызывает OnGridMetricsUpdated.Broadcast()
85 Возвращает true
```

<a id="sym-595997"></a>

## FFixedSampledSequenceGridData::GetGridMetrics

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/FixedSampledSequenceGridData.cpp, строка 88 · function

```
const FFixedSampledSequenceGridMetrics FFixedSampledSequenceGridData::GetGridMetrics() const
```

AST · строки 88–91

```
90 Возвращает GridMetrics
```

<a id="sym-595998"></a>

## FFixedSampledSequenceGridData::SetTicksTimeFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/FixedSampledSequenceGridData.cpp, строка 93 · function

```
void FFixedSampledSequenceGridData::SetTicksTimeFont(const FSlateFontInfo & InNewFont)
```

AST · строки 93–97

```
95 Записывает в TicksTimeFont значение InNewFont
96 Вызывает UpdateGridMetrics(GridSizePixels)
```

<a id="sym-595999"></a>

## FFixedSampledSequenceGridData::SetTicksTimeFont

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/FixedSampledSequenceGridData.cpp, строка 99 · function

```
void FFixedSampledSequenceGridData::SetTicksTimeFont(const FSlateFontInfo * InNewFont)
```

AST · строки 99–105

```
101 Если (InNewFont)
103   Записывает в TicksTimeFont значение *InNewFont
```

<a id="sym-596000"></a>

## FFixedSampledSequenceGridData::SnapPositionToClosestFrame

Plugins/Runtime/AudioWidgets/Source/AudioWidgets/Private/FixedSampledSequenceGridData.cpp, строка 107 · function

```
const float FFixedSampledSequenceGridData::SnapPositionToClosestFrame(const float InPixelPosition) const
```

AST · строки 107–124

```
109 Объявляет — const float DistanceFromPreviousSample = FGenericPlatformMath::Fmod(InPixelPosition, GridMetrics.PixelsPerFrame);
110 Объявляет — const bool bSnapToNext = DistanceFromPreviousSample > GridMetrics.PixelsPerFrame / 2.f;
111 Объявляет — float SnappedPosition = 0.f;
113 Если (bSnapToNext)
115   Записывает в SnappedPosition значение InPixelPosition + (GridMetrics.PixelsPerFrame - DistanceFromPreviousSample)
117 Иначе
119   Записывает в SnappedPosition значение InPixelPosition - DistanceFromPreviousSample
123 Возвращает SnappedPosition
```

