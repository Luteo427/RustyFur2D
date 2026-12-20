# Записи 756001–757000

[По модулям](README.md) · [Предыдущий том](symbols-0756.md) · [Следующий том](symbols-0758.md)

<a id="sym-756001"></a>

## USubmixEffectFilterPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 164 · function

```
void USubmixEffectFilterPreset::SetSettings(const FSubmixEffectFilterSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает UpdateSettings(InSettings)
```

<a id="sym-756002"></a>

## USubmixEffectFilterPreset::SetFilterType

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 169 · function

```
void USubmixEffectFilterPreset::SetFilterType(ESubmixFilterType InType)
```

AST · строки 169–175

```
171 Вызывает EffectCommand<FSubmixEffectFilter>([InType](FSubmixEffectFilter& FilterEffect) { FilterEffect.SetFilterType(InType); })
```

<a id="sym-756003"></a>

## USubmixEffectFilterPreset::SetFilterType::__anon407aa0410102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 172 · function

```
USubmixEffectFilterPreset::SetFilterType::__anon407aa0410102(FSubmixEffectFilter& FilterEffect)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [InType]
173 Вызывает FilterEffect.SetFilterType(InType)
```

<a id="sym-756004"></a>

## USubmixEffectFilterPreset::SetFilterAlgorithm

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 177 · function

```
void USubmixEffectFilterPreset::SetFilterAlgorithm(ESubmixFilterAlgorithm InAlgorithm)
```

AST · строки 177–183

```
179 Вызывает EffectCommand<FSubmixEffectFilter>([InAlgorithm](FSubmixEffectFilter& FilterEffect) { FilterEffect.SetFilterAlgorithm(InAlgorithm); })
```

<a id="sym-756005"></a>

## USubmixEffectFilterPreset::SetFilterAlgorithm::__anon407aa0410202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 180 · function

```
USubmixEffectFilterPreset::SetFilterAlgorithm::__anon407aa0410202(FSubmixEffectFilter& FilterEffect)
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [InAlgorithm]
181 Вызывает FilterEffect.SetFilterAlgorithm(InAlgorithm)
```

<a id="sym-756006"></a>

## USubmixEffectFilterPreset::SetFilterCutoffFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 185 · function

```
void USubmixEffectFilterPreset::SetFilterCutoffFrequency(float InFrequency)
```

AST · строки 185–191

```
187 Вызывает EffectCommand<FSubmixEffectFilter>([InFrequency](FSubmixEffectFilter& FilterEffect) { FilterEffect.SetFilterCutoffFrequency(InFrequency); })
```

<a id="sym-756007"></a>

## USubmixEffectFilterPreset::SetFilterCutoffFrequency::__anon407aa0410302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 188 · function

```
USubmixEffectFilterPreset::SetFilterCutoffFrequency::__anon407aa0410302(FSubmixEffectFilter& FilterEffect)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [InFrequency]
189 Вызывает FilterEffect.SetFilterCutoffFrequency(InFrequency)
```

<a id="sym-756008"></a>

## USubmixEffectFilterPreset::SetFilterCutoffFrequencyMod

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 193 · function

```
void USubmixEffectFilterPreset::SetFilterCutoffFrequencyMod(float InFrequency)
```

AST · строки 193–199

```
195 Вызывает EffectCommand<FSubmixEffectFilter>([InFrequency](FSubmixEffectFilter& FilterEffect) { FilterEffect.SetFilterCutoffFrequencyMod(InFrequency); })
```

<a id="sym-756009"></a>

## USubmixEffectFilterPreset::SetFilterCutoffFrequencyMod::__anon407aa0410402

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 196 · function

```
USubmixEffectFilterPreset::SetFilterCutoffFrequencyMod::__anon407aa0410402(FSubmixEffectFilter& FilterEffect)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — [InFrequency]
197 Вызывает FilterEffect.SetFilterCutoffFrequencyMod(InFrequency)
```

<a id="sym-756010"></a>

## USubmixEffectFilterPreset::SetFilterQ

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 201 · function

```
void USubmixEffectFilterPreset::SetFilterQ(float InQ)
```

AST · строки 201–207

```
203 Вызывает EffectCommand<FSubmixEffectFilter>([InQ](FSubmixEffectFilter& FilterEffect) { FilterEffect.SetFilterQ(InQ); })
```

<a id="sym-756011"></a>

## USubmixEffectFilterPreset::SetFilterQ::__anon407aa0410502

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 204 · function

```
USubmixEffectFilterPreset::SetFilterQ::__anon407aa0410502(FSubmixEffectFilter& FilterEffect)
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [InQ]
205 Вызывает FilterEffect.SetFilterQ(InQ)
```

<a id="sym-756012"></a>

## USubmixEffectFilterPreset::SetFilterQMod

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 209 · function

```
void USubmixEffectFilterPreset::SetFilterQMod(float InQ)
```

AST · строки 209–215

```
211 Вызывает EffectCommand<FSubmixEffectFilter>([InQ](FSubmixEffectFilter& FilterEffect) { FilterEffect.SetFilterQMod(InQ); })
```

<a id="sym-756013"></a>

## USubmixEffectFilterPreset::SetFilterQMod::__anon407aa0410602

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFilter.cpp, строка 212 · function

```
USubmixEffectFilterPreset::SetFilterQMod::__anon407aa0410602(FSubmixEffectFilter& FilterEffect)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [InQ]
213 Вызывает FilterEffect.SetFilterQMod(InQ)
```

<a id="sym-756014"></a>

## FSubmixEffectFlexiverb::FSubmixEffectFlexiverb

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFlexiverb.cpp, строка 10 · function

```
FSubmixEffectFlexiverb::FSubmixEffectFlexiverb()
```

AST · строки 10–13

```
11 Инициализирует — : bIsEnabled(false)
12 Пустое тело функции.
```

<a id="sym-756015"></a>

## FSubmixEffectFlexiverb::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFlexiverb.cpp, строка 15 · function

```
void FSubmixEffectFlexiverb::Init(const FSoundEffectSubmixInitData & InitData)
```

AST · строки 15–22

```
17 Объявляет — Audio::FFlexiverbSettings NewSettings;
18 Вызывает Params.SetParams(NewSettings)
20 Вызывает Flexiverb.Init(InitData.SampleRate, NewSettings)
21 Записывает в bIsEnabled значение true
```

<a id="sym-756016"></a>

## FSubmixEffectFlexiverb::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFlexiverb.cpp, строка 24 · function

```
void FSubmixEffectFlexiverb::OnPresetChanged()
```

AST · строки 24–36

```
26 Вызывает GET_EFFECT_SETTINGS(SubmixEffectFlexiverb)
28 Объявляет — Audio::FFlexiverbSettings NewSettings;
30 Записывает в NewSettings.Complexity значение Settings.Complexity
31 Записывает в NewSettings.RoomDampening значение Settings.RoomDampening
32 Записывает в NewSettings.DecayTime значение Settings.DecayTime
33 Записывает в NewSettings.PreDelay значение Settings.PreDelay
35 Вызывает SetEffectParameters(NewSettings)
```

<a id="sym-756017"></a>

## FSubmixEffectFlexiverb::SetEffectParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFlexiverb.cpp, строка 38 · function

```
void FSubmixEffectFlexiverb::SetEffectParameters(const Audio::FFlexiverbSettings & InReverbEffectParameters)
```

Передаёт управление Params.SetParams с аргументами InReverbEffectParameters. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает Params.SetParams(InReverbEffectParameters)
```

<a id="sym-756018"></a>

## FSubmixEffectFlexiverb::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFlexiverb.cpp, строка 43 · function

```
void FSubmixEffectFlexiverb::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

AST · строки 43–56

```
45 Вызывает UpdateParameters()
47 Объявляет — const float* InputBuffer = InData.AudioBuffer->GetData();
48 Объявляет — float* OutputBuffer = OutData.AudioBuffer->GetData();
50 Объявляет — int32 InputBufferIndex = 0;
51 Цикл — for (int32 OutputBufferIndex = 0; OutputBufferIndex < OutData.AudioBuffer->Num(); OutputBufferIndex += OutData.NumChannels)
53   Вызывает Flexiverb.ProcessAudioFrame(&(InputBuffer[InputBufferIndex]), InData.NumChannels, &(OutputBuffer[OutputBufferIndex]), OutData.NumChannels)
54   Обновляет InputBuffer операцией += с InData.NumChannels
```

<a id="sym-756019"></a>

## FSubmixEffectFlexiverb::UpdateParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFlexiverb.cpp, строка 58 · function

```
void FSubmixEffectFlexiverb::UpdateParameters()
```

AST · строки 58–65

```
60 Объявляет — Audio::FFlexiverbSettings NewSettings;
61 Если (Params.GetParams(&NewSettings))
63   Вызывает Flexiverb.SetSettings(NewSettings)
```

<a id="sym-756020"></a>

## USubmixEffectFlexiverbPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectFlexiverb.cpp, строка 67 · function

```
void USubmixEffectFlexiverbPreset::SetSettings(const FSubmixEffectFlexiverbSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает UpdateSettings(InSettings)
```

<a id="sym-756021"></a>

## FSubmixEffectMultibandCompressor::FSubmixEffectMultibandCompressor

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 13 · function

```
FSubmixEffectMultibandCompressor::FSubmixEffectMultibandCompressor()
```

AST · строки 13–19

```
15 Вызывает ScratchBuffer.AddUninitialized(FSubmixEffectMultibandCompressor::MaxBlockNumSamples)
17 Записывает в DeviceCreatedHandle значение FAudioDeviceManagerDelegates::OnAudioDeviceCreated.AddRaw(this, &FSubmixEffectMultibandCompressor::OnDeviceCreated)
18 Записывает в DeviceDestroyedHandle значение FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.AddRaw(this, &FSubmixEffectMultibandCompressor::OnDeviceDestroyed)
```

<a id="sym-756022"></a>

## FSubmixEffectMultibandCompressor::~FSubmixEffectMultibandCompressor

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 21 · function

```
FSubmixEffectMultibandCompressor::~FSubmixEffectMultibandCompressor()
```

AST · строки 21–27

```
23 Вызывает ResetKey()
25 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceCreated.Remove(DeviceCreatedHandle)
26 Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.Remove(DeviceDestroyedHandle)
```

<a id="sym-756023"></a>

## FSubmixEffectMultibandCompressor::GetDeviceId

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 29 · function

```
Audio::FDeviceId FSubmixEffectMultibandCompressor::GetDeviceId() const
```

AST · строки 29–32

```
31 Возвращает DeviceId
```

<a id="sym-756024"></a>

## FSubmixEffectMultibandCompressor::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 34 · function

```
void FSubmixEffectMultibandCompressor::Init(const FSoundEffectSubmixInitData & InitData)
```

AST · строки 34–73

```
36 Записывает в NumChannels значение 0
37 Записывает в SampleRate значение InitData.SampleRate
39 Вызывает MultiBandBuffer.Init(4, 2 * 1024)
40 Вызывает KeyMultiBandBuffer.Init(4, 2 * 1024)
42 Записывает в DeviceId значение InitData.DeviceID
44 Если (USubmixEffectMultibandCompressorPreset* ProcPreset = Cast<USubmixEffectMultibandCompressorPreset>(Preset.Get()))
46   Выбор ветви — switch (ProcPreset->Settings.KeySource)
48     Ветка ESubmixEffectDynamicsKeySource::AudioBus
50       Если (UAudioBus* AudioBus = ProcPreset->Settings.ExternalAudioBus)
52         Вызывает KeySource.Update(ESubmixEffectDynamicsKeySource::AudioBus, AudioBus->GetUniqueID(), static_cast<int32>(AudioBus->AudioBusChannels) + 1)
55       Выходит из ближайшего цикла или switch — break;
57     Ветка ESubmixEffectDynamicsKeySource::Submix
59       Если (USoundSubmix* Submix = ProcPreset->Settings.ExternalSubmix)
61         Вызывает KeySource.Update(ESubmixEffectDynamicsKeySource::Submix, Submix->GetUniqueID())
64       Выходит из ближайшего цикла или switch — break;
66     Ветка default
70       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-756025"></a>

## FSubmixEffectMultibandCompressor::ResetKey

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 75 · function

```
void FSubmixEffectMultibandCompressor::ResetKey()
```

Передаёт управление KeySource.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает KeySource.Reset()
```

<a id="sym-756026"></a>

## FSubmixEffectMultibandCompressor::GetMixerDevice

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 80 · function

```
Audio::FMixerDevice * FSubmixEffectMultibandCompressor::GetMixerDevice()
```

AST · строки 80–88

```
82 Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
84   Возвращает static_cast<Audio::FMixerDevice*>(DeviceManager->GetAudioDeviceRaw(DeviceId))
87 Возвращает nullptr
```

<a id="sym-756027"></a>

## FSubmixEffectMultibandCompressor::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 90 · function

```
void FSubmixEffectMultibandCompressor::OnPresetChanged()
```

AST · строки 90–201

```
92 Вызывает GET_EFFECT_SETTINGS(SubmixEffectMultibandCompressor)
94 Если (Settings.Bands.Num() == 0 || NumChannels == 0)
96   Завершает вызов без значения
99 Объявляет — bool bNeedsReinit = (bInitialized == false || Settings.Bands.Num() != PrevNumBands || Settings.Bands.Num() - 1 != PrevCrossovers.Num() || Settings.bFourPole != bPrevFourPole);
106 Объявляет — bool bCrossoversChanged = false;
107 Цикл — for (int32 CrossoverId = 0; CrossoverId < PrevCrossovers.Num(); CrossoverId++)
109   Объявляет — float CrossoverFrequency = Settings.Bands[CrossoverId].CrossoverTopFrequency;
110   Если (CrossoverFrequency != PrevCrossovers[CrossoverId])
112     Вызывает PrevCrossovers.Reset(Settings.Bands.Num())
113     Цикл — for (int32 BandId = 0; BandId < Settings.Bands.Num(); ++BandId)
115       Вызывает PrevCrossovers.Add(Settings.Bands[BandId].CrossoverTopFrequency)
118     Записывает в bCrossoversChanged значение true
119     Выходит из ближайшего цикла или switch — break;
123 Если (bNeedsReinit)
126   Вызывает Initialize(Settings)
128 Иначе
128   Если (bCrossoversChanged)
131     Вызывает BandSplitter.SetCrossovers(PrevCrossovers)
132     Вызывает KeyBandSplitter.SetCrossovers(PrevCrossovers)
135 Записывает в bBypass значение Settings.bBypass
137 Объявляет — Audio::EDynamicsProcessingMode::Type TypeToSet;
138 Выбор ветви — switch (Settings.DynamicsProcessorType)
140   Ветка default
141   Ветка ESubmixEffectDynamicsProcessorType::Compressor
142     Записывает в TypeToSet значение Audio::EDynamicsProcessingMode::Compressor
143     Выходит из ближайшего цикла или switch — break;
145   Ветка ESubmixEffectDynamicsProcessorType::Limiter
146     Записывает в TypeToSet значение Audio::EDynamicsProcessingMode::Limiter
147     Выходит из ближайшего цикла или switch — break;
149   Ветка ESubmixEffectDynamicsProcessorType::Expander
150     Записывает в TypeToSet значение Audio::EDynamicsProcessingMode::Expander
151     Выходит из ближайшего цикла или switch — break;
153   Ветка ESubmixEffectDynamicsProcessorType::Gate
154     Записывает в TypeToSet значение Audio::EDynamicsProcessingMode::Gate
155     Выходит из ближайшего цикла или switch — break;
158 Объявляет — Audio::EPeakMode::Type PeakModeToSet;
159 Выбор ветви — switch (Settings.PeakMode)
161   Ветка default
162   Ветка ESubmixEffectDynamicsPeakMode::MeanSquared
163     Записывает в PeakModeToSet значение Audio::EPeakMode::MeanSquared
164     Выходит из ближайшего цикла или switch — break;
166   Ветка ESubmixEffectDynamicsPeakMode::RootMeanSquared
167     Записывает в PeakModeToSet значение Audio::EPeakMode::RootMeanSquared
168     Выходит из ближайшего цикла или switch — break;
170   Ветка ESubmixEffectDynamicsPeakMode::Peak
171     Записывает в PeakModeToSet значение Audio::EPeakMode::Peak
172     Выходит из ближайшего цикла или switch — break;
175 Цикл — for (int32 BandId = 0; BandId < DynamicsProcessors.Num(); ++BandId)
177   Объявляет — Audio::FDynamicsProcessor& DynamicsProcessor = DynamicsProcessors[BandId];
179   Вызывает DynamicsProcessor.SetChannelLinkMode(static_cast<Audio::EDynamicsProcessorChannelLinkMode>(Settings.LinkMode))
181   Вызывает DynamicsProcessor.SetLookaheadMsec(Settings.LookAheadMsec)
182   Вызывает DynamicsProcessor.SetAnalogMode(Settings.bAnalogMode)
184   Вызывает DynamicsProcessor.SetAttackTime(Settings.Bands[BandId].AttackTimeMsec)
185   Вызывает DynamicsProcessor.SetReleaseTime(Settings.Bands[BandId].ReleaseTimeMsec)
186   Вызывает DynamicsProcessor.SetThreshold(Settings.Bands[BandId].ThresholdDb)
187   Вызывает DynamicsProcessor.SetRatio(Settings.Bands[BandId].Ratio)
188   Вызывает DynamicsProcessor.SetKneeBandwidth(Settings.Bands[BandId].KneeBandwidthDb)
189   Вызывает DynamicsProcessor.SetInputGain(Settings.Bands[BandId].InputGainDb)
190   Вызывает DynamicsProcessor.SetOutputGain(Settings.Bands[BandId].OutputGainDb)
192   Вызывает DynamicsProcessor.SetProcessingMode(TypeToSet)
193   Вызывает DynamicsProcessor.SetPeakMode(PeakModeToSet)
196   Вызывает DynamicsProcessor.SetKeyAudition(Settings.bKeyAudition)
197   Вызывает DynamicsProcessor.SetKeyGain(Settings.KeyGainDb)
199   Вызывает UpdateKeyFromSettings(Settings)
```

<a id="sym-756028"></a>

## FSubmixEffectMultibandCompressor::UpdateKeySourcePatch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 203 · function

```
bool FSubmixEffectMultibandCompressor::UpdateKeySourcePatch()
```

AST · строки 203–286

```
207 Если (KeySource.GetType() == ESubmixEffectDynamicsKeySource::Default)
209   Возвращает false
212 Если (KeySource.Patch.IsValid())
214   Возвращает true
217 Выбор ветви — switch (KeySource.GetType())
219   Ветка ESubmixEffectDynamicsKeySource::AudioBus
225     Если (Audio::FMixerDevice* MixerDevice = GetMixerDevice())
227       Объявляет — const uint32 ObjectId = KeySource.GetObjectId();
228       Если (ObjectId != INDEX_NONE)
230         Объявляет — UAudioBusSubsystem* AudioBusSubsystem = MixerDevice->GetSubsystem<UAudioBusSubsystem>();
231         Вызывает check(AudioBusSubsystem)
232         Записывает в KeySource.Patch значение AudioBusSubsystem->AddPatchOutputForAudioBus(ObjectId, MixerDevice->GetNumOutputFrames(), KeySource.GetNumChannels())
233         Если (KeySource.Patch.IsValid())
235           Перебор — for (Audio::FDynamicsProcessor& DynamicsProcessor : DynamicsProcessors)
237             Вызывает DynamicsProcessor.SetKeyNumChannels(KeySource.GetNumChannels())
240           Возвращает true
245     Выходит из ближайшего цикла или switch — break;
247   Ветка ESubmixEffectDynamicsKeySource::Submix
253     Если (Audio::FMixerDevice* MixerDevice = GetMixerDevice())
255       Объявляет — const uint32 ObjectId = KeySource.GetObjectId();
256       Если (ObjectId != INDEX_NONE)
258         Записывает в KeySource.Patch значение MixerDevice->AddPatchForSubmix(ObjectId, 1.0f /* PatchGain */)
259         Если (KeySource.Patch.IsValid())
261           Объявляет — Audio::FMixerSubmixPtr SubmixPtr = MixerDevice->FindSubmixInstanceByObjectId(KeySource.GetObjectId());
262           Если (SubmixPtr.IsValid())
264             Объявляет — const int32 SubmixNumChannels = SubmixPtr->GetNumOutputChannels();
265             Вызывает KeySource.SetNumChannels(SubmixNumChannels)
267             Перебор — for (Audio::FDynamicsProcessor& DynamicsProcessor : DynamicsProcessors)
269               Вызывает DynamicsProcessor.SetKeyNumChannels(SubmixNumChannels)
272             Возвращает true
278     Выходит из ближайшего цикла или switch — break;
280   Ветка ESubmixEffectDynamicsKeySource::Default
281   Ветка default
282     Выходит из ближайшего цикла или switch — break;
285 Возвращает false
```

<a id="sym-756029"></a>

## FSubmixEffectMultibandCompressor::Initialize

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 288 · function

```
void FSubmixEffectMultibandCompressor::Initialize(FSubmixEffectMultibandCompressorSettings & Settings)
```

AST · строки 288–327

```
290 Объявляет — const int32 NumBands = Settings.Bands.Num();
292 Если (NumBands <= 0)
294   Записывает в bInitialized значение false
295   Вызывает DynamicsProcessors.Reset()
296   Вызывает PrevCrossovers.Reset()
297   Завершает вызов без значения
300 Записывает в FrameSize значение sizeof(float) * NumChannels
302 Вызывает PrevCrossovers.Reset(NumBands - 1)
303 Цикл — for (int32 BandId = 0; BandId < NumBands - 1; BandId++)
305   Вызывает PrevCrossovers.Add(Settings.Bands[BandId].CrossoverTopFrequency)
308 Объявляет — Audio::EFilterOrder CrossoverMode = Settings.bFourPole ? Audio::EFilterOrder::FourPole : Audio::EFilterOrder::TwoPole;
310 Вызывает BandSplitter.Init(NumChannels, SampleRate, CrossoverMode, true /*Phase Compensate*/, PrevCrossovers)
311 Вызывает KeyBandSplitter.Init(NumChannels, SampleRate, CrossoverMode, false /*Phase Compensate*/, PrevCrossovers)
313 Вызывает MultiBandBuffer.SetBands(NumBands)
314 Вызывает KeyMultiBandBuffer.SetBands(NumBands)
316 Вызывает DynamicsProcessors.Reset(NumBands)
317 Вызывает DynamicsProcessors.AddDefaulted(NumBands)
319 Цикл — for (int32 BandId = 0; BandId < NumBands; ++BandId)
321   Вызывает DynamicsProcessors[BandId].Init(SampleRate, NumChannels)
324 Записывает в PrevNumBands значение Settings.Bands.Num()
325 Записывает в bPrevFourPole значение Settings.bFourPole
326 Записывает в bInitialized значение true
```

<a id="sym-756030"></a>

## FSubmixEffectMultibandCompressor::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 329 · function

```
void FSubmixEffectMultibandCompressor::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

AST · строки 329–450

```
331 Если (NumChannels != InData.NumChannels)
333   Вызывает GET_EFFECT_SETTINGS(SubmixEffectMultibandCompressor)
334   Записывает в NumChannels значение InData.NumChannels
336   Вызывает Initialize(Settings)
337   Вызывает OnPresetChanged()
340 Объявляет — const int32 NumSamples = InData.NumFrames * NumChannels;
342 Объявляет — const Audio::FAlignedFloatBuffer& InBuffer = *InData.AudioBuffer;
343 Объявляет — Audio::FAlignedFloatBuffer& OutBuffer = *OutData.AudioBuffer;
345 Если (bBypass || bInitialized == false || DynamicsProcessors.IsEmpty())
348   Вызывает FMemory::Memcpy(OutBuffer.GetData(), InBuffer.GetData(), FrameSize * InData.NumFrames)
349   Завершает вызов без значения
352 Объявляет — int32 NumKeyChannels = DynamicsProcessors[0].GetKeyNumChannels();
353 Объявляет — int32 NumKeySamples = InData.NumFrames * NumKeyChannels;
355 Вызывает AudioExternal.Reset(NumKeySamples)
360 Если (KeySource.GetType() == ESubmixEffectDynamicsKeySource::Default)
362   Если (InData.NumChannels != NumKeyChannels)
364     Записывает в NumKeyChannels значение InData.NumChannels
365     Записывает в NumKeySamples значение InData.NumFrames * NumKeyChannels
367     Перебор — for (Audio::FDynamicsProcessor& DynamicsProcessor : DynamicsProcessors)
369       Вызывает DynamicsProcessor.SetKeyNumChannels(NumKeyChannels)
373 Иначе
375   Вызывает AudioExternal.AddZeroed(NumKeySamples)
378 Объявляет — const bool bUseKey = UpdateKeySourcePatch();
380 Если (bUseKey)
382   Вызывает KeySource.Patch->PopAudio(AudioExternal.GetData(), NumKeySamples, true /* bUseLatestAudio */)
385 Если (InData.NumChannels != DynamicsProcessors[0].GetNumChannels())
387   Перебор — for (Audio::FDynamicsProcessor& DynamicsProcessor : DynamicsProcessors)
389     Вызывает DynamicsProcessor.SetNumChannels(InData.NumChannels)
394 Вызывает FMemory::Memzero(OutBuffer.GetData(), FrameSize * InData.NumFrames)
397 Объявляет — const int32 BlockSize = FMath::Min(MaxBlockNumSamples, NumSamples);
399 Если (BlockSize > MultiBandBuffer.NumSamples)
401   Вызывает MultiBandBuffer.SetSamples(NumSamples)
403   Если (bUseKey)
405     Вызывает KeyMultiBandBuffer.SetSamples(NumKeySamples)
409 Цикл — for (int32 SampleIdx = 0; SampleIdx < NumSamples; SampleIdx += BlockSize)
411   Объявляет — const float* InPtr = &InBuffer[SampleIdx];
412   Объявляет — float* OutPtr = &OutBuffer[SampleIdx];
413   Объявляет — const int32 NumBlockFrames = BlockSize / NumChannels;
415   Объявляет — const float* KeyPtr = nullptr;
417   Если (bUseKey)
419     Объявляет — const int32 KeySampleIdx = (SampleIdx / NumChannels) * NumKeyChannels;
420     Вызывает ensure(KeySampleIdx < AudioExternal.Num())
421     Записывает в KeyPtr значение &AudioExternal[KeySampleIdx]
424   Вызывает ScratchBuffer.SetNumUninitialized(BlockSize, EAllowShrinking::No)
426   Вызывает BandSplitter.ProcessAudioBuffer(InPtr, MultiBandBuffer, NumBlockFrames)
428   Если (bUseKey)
430     Вызывает KeyBandSplitter.ProcessAudioBuffer(KeyPtr, KeyMultiBandBuffer, NumBlockFrames)
432   Иначе
435     Перебор — for (Audio::FDynamicsProcessor& DynamicsProcessor : DynamicsProcessors)
441   Объявляет — TArrayView<const float> ScratchBufferView(ScratchBuffer.GetData(), BlockSize);
442   Объявляет — TArrayView<float> OutPtrView(OutPtr, BlockSize);
444   Цикл — for (int32 Band = 0; Band < DynamicsProcessors.Num(); ++Band)
446     Вызывает DynamicsProcessors[Band].ProcessAudio(MultiBandBuffer[Band], BlockSize, ScratchBuffer.GetData(), bUseKey ? KeyMultiBandBuffer[Band] : nullptr)
447     Вызывает Audio::ArrayMixIn(ScratchBufferView, OutPtrView)
```

<a id="sym-756031"></a>

## FSubmixEffectMultibandCompressor::UpdateKeyFromSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 452 · function

```
void FSubmixEffectMultibandCompressor::UpdateKeyFromSettings(const FSubmixEffectMultibandCompressorSettings & InSettings)
```

AST · строки 452–484

```
454 Объявляет — uint32 ObjectId = INDEX_NONE;
455 Объявляет — int32 SourceNumChannels = 0;
456 Выбор ветви — switch (InSettings.KeySource)
458   Ветка ESubmixEffectDynamicsKeySource::AudioBus
460     Если (InSettings.ExternalAudioBus)
462       Записывает в ObjectId значение InSettings.ExternalAudioBus->GetUniqueID()
463       Записывает в SourceNumChannels значение static_cast<int32>(InSettings.ExternalAudioBus->AudioBusChannels) + 1
466     Выходит из ближайшего цикла или switch — break;
468   Ветка ESubmixEffectDynamicsKeySource::Submix
470     Если (InSettings.ExternalSubmix)
472       Записывает в ObjectId значение InSettings.ExternalSubmix->GetUniqueID()
475     Выходит из ближайшего цикла или switch — break;
477   Ветка default
480     Выходит из ближайшего цикла или switch — break;
483 Вызывает KeySource.Update(InSettings.KeySource, ObjectId, SourceNumChannels)
```

<a id="sym-756032"></a>

## FSubmixEffectMultibandCompressor::OnDeviceCreated

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 486 · function

```
void FSubmixEffectMultibandCompressor::OnDeviceCreated(Audio::FDeviceId InDeviceId)
```

AST · строки 486–495

```
488 Если (InDeviceId == DeviceId)
490   Вызывает GET_EFFECT_SETTINGS(SubmixEffectMultibandCompressor)
491   Вызывает UpdateKeyFromSettings(Settings)
493   Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceCreated.Remove(DeviceCreatedHandle)
```

<a id="sym-756033"></a>

## FSubmixEffectMultibandCompressor::OnDeviceDestroyed

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 497 · function

```
void FSubmixEffectMultibandCompressor::OnDeviceDestroyed(Audio::FDeviceId InDeviceId)
```

AST · строки 497–506

```
499 Если (InDeviceId == DeviceId)
503   Вызывает ResetKey()
504   Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.Remove(DeviceDestroyedHandle)
```

<a id="sym-756034"></a>

## USubmixEffectMultibandCompressorPreset::OnInit

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 511 · function

```
void USubmixEffectMultibandCompressorPreset::OnInit()
```

AST · строки 511–530

```
513 Выбор ветви — switch (Settings.KeySource)
515   Ветка ESubmixEffectDynamicsKeySource::AudioBus
517     Вызывает SetAudioBus(Settings.ExternalAudioBus)
519     Выходит из ближайшего цикла или switch — break;
521   Ветка ESubmixEffectDynamicsKeySource::Submix
523     Вызывает SetExternalSubmix(Settings.ExternalSubmix)
525     Выходит из ближайшего цикла или switch — break;
527   Ветка default
528     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-756035"></a>

## USubmixEffectMultibandCompressorPreset::PostEditChangeChainProperty

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 533 · function

```
void USubmixEffectMultibandCompressorPreset::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & InChainEvent)
```

AST · строки 533–563

```
535 Если (InChainEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FSubmixEffectMultibandCompressorSettings, KeySource))
537   Выбор ветви — switch (Settings.KeySource)
539     Ветка ESubmixEffectDynamicsKeySource::AudioBus
541       Записывает в Settings.ExternalSubmix значение nullptr
543       Выходит из ближайшего цикла или switch — break;
545     Ветка ESubmixEffectDynamicsKeySource::Submix
547       Записывает в Settings.ExternalAudioBus значение nullptr
549       Выходит из ближайшего цикла или switch — break;
551     Ветка ESubmixEffectDynamicsKeySource::Default
552     Ветка default
554       Записывает в Settings.ExternalSubmix значение nullptr
555       Записывает в Settings.ExternalAudioBus значение nullptr
556       Операция — static_assert(static_cast<int32>(ESubmixEffectDynamicsKeySource::Count) == 3, "Possible missing KeySource switch case coverage");
558       Выходит из ближайшего цикла или switch — break;
562 Вызывает Super::PostEditChangeChainProperty(InChainEvent)
```

<a id="sym-756036"></a>

## USubmixEffectMultibandCompressorPreset::ResetKey

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 566 · function

```
void USubmixEffectMultibandCompressorPreset::ResetKey()
```

AST · строки 566–572

```
568 Вызывает EffectCommand<FSubmixEffectMultibandCompressor>([](FSubmixEffectMultibandCompressor& Instance) { Instance.ResetKey(); })
```

<a id="sym-756037"></a>

## USubmixEffectMultibandCompressorPreset::ResetKey::__anonb22b70480102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 569 · function

```
USubmixEffectMultibandCompressorPreset::ResetKey::__anonb22b70480102(FSubmixEffectMultibandCompressor& Instance)
```

Лямбда AST · строки 569–571

```
568 Захват лямбды — []
570 Вызывает Instance.ResetKey()
```

<a id="sym-756038"></a>

## USubmixEffectMultibandCompressorPreset::SetAudioBus

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 574 · function

```
void USubmixEffectMultibandCompressorPreset::SetAudioBus(UAudioBus * InAudioBus)
```

AST · строки 574–586

```
576 Объявляет — int32 BusChannels = 0;
577 Если (InAudioBus)
579   Записывает в BusChannels значение static_cast<int32>(InAudioBus->AudioBusChannels) + 1
580   Вызывает SetKey(ESubmixEffectDynamicsKeySource::AudioBus, InAudioBus, BusChannels)
582 Иначе
584   Вызывает ResetKey()
```

<a id="sym-756039"></a>

## USubmixEffectMultibandCompressorPreset::SetExternalSubmix

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 588 · function

```
void USubmixEffectMultibandCompressorPreset::SetExternalSubmix(USoundSubmix * InSubmix)
```

AST · строки 588–598

```
590 Если (InSubmix)
592   Вызывает SetKey(ESubmixEffectDynamicsKeySource::Submix, InSubmix)
594 Иначе
596   Вызывает ResetKey()
```

<a id="sym-756040"></a>

## USubmixEffectMultibandCompressorPreset::SetKey

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 600 · function

```
void USubmixEffectMultibandCompressorPreset::SetKey(ESubmixEffectDynamicsKeySource InKeySource,UObject * InObject,int32 InNumChannels)
```

AST · строки 600–609

```
602 Если (InObject)
604   Вызывает EffectCommand<FSubmixEffectMultibandCompressor>([this, ObjectId = InObject->GetUniqueID(), InKeySource, InNumChannels](FSubmixEffectMultibandCompressor& Instance) { Instance.KeySource.Update(InKeySource, ObjectId, InNumChannels); })
```

<a id="sym-756041"></a>

## USubmixEffectMultibandCompressorPreset::SetKey::__anonb22b70480202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 605 · function

```
USubmixEffectMultibandCompressorPreset::SetKey::__anonb22b70480202(FSubmixEffectMultibandCompressor& Instance)
```

Лямбда AST · строки 605–607

```
604 Захват лямбды — [this, ObjectId = InObject->GetUniqueID(), InKeySource, InNumChannels]
606 Вызывает Instance.KeySource.Update(InKeySource, ObjectId, InNumChannels)
```

<a id="sym-756042"></a>

## USubmixEffectMultibandCompressorPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 611 · function

```
void USubmixEffectMultibandCompressorPreset::SetSettings(const FSubmixEffectMultibandCompressorSettings & InSettings)
```

AST · строки 611–619

```
613 Вызывает UpdateSettings(InSettings)
615 Вызывает IterateEffects<FSubmixEffectMultibandCompressor>([&](FSubmixEffectMultibandCompressor& Instance) { Instance.UpdateKeyFromSettings(InSettings); })
```

<a id="sym-756043"></a>

## USubmixEffectMultibandCompressorPreset::SetSettings::__anonb22b70480302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectMultiBandCompressor.cpp, строка 616 · function

```
USubmixEffectMultibandCompressorPreset::SetSettings::__anonb22b70480302(FSubmixEffectMultibandCompressor& Instance)
```

Лямбда AST · строки 616–618

```
615 Захват лямбды — [&]
617 Вызывает Instance.UpdateKeyFromSettings(InSettings)
```

<a id="sym-756044"></a>

## FSubmixEffectStereoDelay::FSubmixEffectStereoDelay

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectStereoDelay.cpp, строка 8 · function

```
FSubmixEffectStereoDelay::FSubmixEffectStereoDelay()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-756045"></a>

## FSubmixEffectStereoDelay::~FSubmixEffectStereoDelay

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectStereoDelay.cpp, строка 12 · function

```
FSubmixEffectStereoDelay::~FSubmixEffectStereoDelay()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-756046"></a>

## FSubmixEffectStereoDelay::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectStereoDelay.cpp, строка 16 · function

```
void FSubmixEffectStereoDelay::Init(const FSoundEffectSubmixInitData & InData)
```

Передаёт управление DelayStereo.Init с аргументами InData.SampleRate, 2. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает DelayStereo.Init(InData.SampleRate, 2)
```

<a id="sym-756047"></a>

## FSubmixEffectStereoDelay::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectStereoDelay.cpp, строка 21 · function

```
void FSubmixEffectStereoDelay::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

AST · строки 21–68

```
23 Если (InData.NumChannels > 2)
28   Вызывает FMemory::Memcpy(OutData.AudioBuffer->GetData(), InData.AudioBuffer->GetData(), InData.NumFrames * InData.NumChannels * sizeof(float))
30   Вызывает ScratchStereoBuffer.Reset()
31   Вызывает ScratchStereoBuffer.AddUninitialized(InData.NumFrames * 2)
33   Объявляет — float* InputBufferPtr = InData.AudioBuffer->GetData();
36   Цикл — for (int32 Frame = 0; Frame < InData.NumFrames; ++Frame)
38     Цикл — for (int32 Channel = 0; Channel < 2; ++Channel)
40       Объявляет — int32 OutputSampleIndex = 2 * Frame + Channel;
41       Объявляет — int32 InputSamplesIndex = InData.NumChannels * Frame + Channel;
42       Записывает в ScratchStereoBuffer[OutputSampleIndex] значение InputBufferPtr[InputSamplesIndex]
46   Вызывает DelayStereo.ProcessAudio(ScratchStereoBuffer.GetData(), ScratchStereoBuffer.Num(), ScratchStereoBuffer.GetData())
48   Объявляет — float* OutputBufferPtr = OutData.AudioBuffer->GetData();
51   Цикл — for (int32 Frame = 0; Frame < InData.NumFrames; ++Frame)
53     Цикл — for (int32 Channel = 0; Channel < 2; ++Channel)
55       Объявляет — int32 OutputSampleIndex = 2 * Frame + Channel;
56       Объявляет — int32 InputSamplesIndex = InData.NumChannels * Frame + Channel;
57       Записывает в OutputBufferPtr[InputSamplesIndex] значение ScratchStereoBuffer[OutputSampleIndex]
61 Иначе
63   Объявляет — float* InputBufferPtr = InData.AudioBuffer->GetData();
64   Объявляет — float* OutputBufferPtr = OutData.AudioBuffer->GetData();
65   Объявляет — int32 NumSamples = InData.NumChannels * InData.NumFrames;
66   Вызывает DelayStereo.ProcessAudio(InputBufferPtr, NumSamples, OutputBufferPtr)
```

<a id="sym-756048"></a>

## FSubmixEffectStereoDelay::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectStereoDelay.cpp, строка 70 · function

```
void FSubmixEffectStereoDelay::OnPresetChanged()
```

AST · строки 70–82

```
72 Вызывает GET_EFFECT_SETTINGS(SubmixEffectStereoDelay)
74 Вызывает DelayStereo.SetDelayTimeMsec(Settings.DelayTimeMsec)
75 Вызывает DelayStereo.SetFeedback(Settings.Feedback)
76 Вызывает DelayStereo.SetWetLevel(Settings.WetLevel)
77 Вызывает DelayStereo.SetDelayRatio(Settings.DelayRatio)
78 Вызывает DelayStereo.SetMode((Audio::EStereoDelayMode::Type)Settings.DelayMode)
79 Вызывает DelayStereo.SetDryLevel(Settings.DryLevel)
80 Вызывает DelayStereo.SetFilterEnabled(Settings.bFilterEnabled)
81 Вызывает DelayStereo.SetFilterSettings((Audio::EBiquadFilter::Type)Settings.FilterType, Settings.FilterFrequency, Settings.FilterQ)
```

<a id="sym-756049"></a>

## USubmixEffectStereoDelayPreset::OnInit

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectStereoDelay.cpp, строка 84 · function

```
void USubmixEffectStereoDelayPreset::OnInit()
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-756050"></a>

## USubmixEffectStereoDelayPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectStereoDelay.cpp, строка 88 · function

```
void USubmixEffectStereoDelayPreset::SetSettings(const FSubmixEffectStereoDelaySettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает UpdateSettings(InSettings)
```

<a id="sym-756051"></a>

## FSubmixEffectStereoToQuad::FSubmixEffectStereoToQuad

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectStereoToQuad.cpp, строка 9 · function

```
FSubmixEffectStereoToQuad::FSubmixEffectStereoToQuad()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-756052"></a>

## FSubmixEffectStereoToQuad::~FSubmixEffectStereoToQuad

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectStereoToQuad.cpp, строка 13 · function

```
FSubmixEffectStereoToQuad::~FSubmixEffectStereoToQuad()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-756053"></a>

## FSubmixEffectStereoToQuad::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectStereoToQuad.cpp, строка 17 · function

```
void FSubmixEffectStereoToQuad::Init(const FSoundEffectSubmixInitData & InData)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-756054"></a>

## FSubmixEffectStereoToQuad::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectStereoToQuad.cpp, строка 21 · function

```
void FSubmixEffectStereoToQuad::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

AST · строки 21–84

```
24 Вызывает FMemory::Memcpy(OutData.AudioBuffer->GetData(), InData.AudioBuffer->GetData(), InData.NumFrames * InData.NumChannels * sizeof(float))
26 Если (InData.NumChannels > 2)
28   Объявляет — float* InputBufferPtr = InData.AudioBuffer->GetData();
29   Объявляет — float* OutputBufferPtr = OutData.AudioBuffer->GetData();
32   Объявляет — int32 ChannelOffset = 0;
35   Если (InData.NumChannels == 4)
37     Записывает в ChannelOffset значение 2
40   Иначе
40     Если (InData.NumChannels == 6)
42       Записывает в ChannelOffset значение 4
45     Иначе
45       Если (InData.NumChannels == 8)
47         Записывает в ChannelOffset значение 6
49       Иначе
52         Завершает вызов без значения
55   Если (CurrentSettings.bFlipChannels)
58     Цикл — for (int32 Frame = 0; Frame < InData.NumFrames; ++Frame)
61       Объявляет — int32 LeftChannelInputIndex = Frame * InData.NumChannels;
62       Объявляет — int32 SideLeftChannelOutputIndex = Frame * InData.NumChannels + ChannelOffset;
65       Обновляет OutputBufferPtr[SideLeftChannelOutputIndex + 1] операцией += с LinearGain * InputBufferPtr[LeftChannelInputIndex]
66       Обновляет OutputBufferPtr[SideLeftChannelOutputIndex] операцией += с LinearGain * InputBufferPtr[LeftChannelInputIndex + 1]
69   Иначе
72     Цикл — for (int32 Frame = 0; Frame < InData.NumFrames; ++Frame)
75       Объявляет — int32 LeftChannelInputIndex = Frame * InData.NumChannels;
76       Объявляет — int32 SideLeftChannelOutputIndex = Frame * InData.NumChannels + ChannelOffset;
79       Обновляет OutputBufferPtr[SideLeftChannelOutputIndex] операцией += с LinearGain * InputBufferPtr[LeftChannelInputIndex]
80       Обновляет OutputBufferPtr[SideLeftChannelOutputIndex + 1] операцией += с LinearGain * InputBufferPtr[LeftChannelInputIndex + 1]
```

<a id="sym-756055"></a>

## FSubmixEffectStereoToQuad::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectStereoToQuad.cpp, строка 86 · function

```
void FSubmixEffectStereoToQuad::OnPresetChanged()
```

AST · строки 86–94

```
88 Вызывает GET_EFFECT_SETTINGS(SubmixEffectStereoToQuad)
90 Записывает в CurrentSettings значение Settings
93 Записывает в LinearGain значение Audio::ConvertToLinear(CurrentSettings.RearChannelGain)
```

<a id="sym-756056"></a>

## USubmixEffectStereoToQuadPreset::OnInit

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectStereoToQuad.cpp, строка 96 · function

```
void USubmixEffectStereoToQuadPreset::OnInit()
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-756057"></a>

## USubmixEffectStereoToQuadPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectStereoToQuad.cpp, строка 100 · function

```
void USubmixEffectStereoToQuadPreset::SetSettings(const FSubmixEffectStereoToQuadSettings & InSettings)
```

Передаёт управление UpdateSettings с аргументами InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает UpdateSettings(InSettings)
```

<a id="sym-756058"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogTapDelay)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-756059"></a>

## TapDelayUtils::GetMultichannelPan

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 10 · function

```
void TapDelayUtils::GetMultichannelPan(const float & Input,const float & Angle,const float & Gain,const int32 & NumChannels,float * DestinationFrame)
```

AST · строки 10–59

```
12 Объявляет — const float InputWithGain = Input * Gain;
14 Если (NumChannels == 2)
16   Объявляет — float LeftGain;
17   Объявляет — float RightGain;
18   Вызывает Audio::GetStereoPan(Angle / 90.0f, LeftGain, RightGain)
20   Обновляет DestinationFrame[0] операцией += с LeftGain * InputWithGain
21   Обновляет DestinationFrame[1] операцией += с RightGain * InputWithGain
23 Иначе
25   Объявляет — float QuadChannelMap[4] = { 0.0f, 0.0f, 0.0f, 0.0f };
32   Объявляет — const float NormalizedAngle = FMath::Fmod((Angle + 180.0f) / 360.0f + 0.625f, 1.0f);
34   Объявляет — const float ChannelFraction = 4 * NormalizedAngle;
35   Объявляет — const int32 Channel0 = FMath::FloorToInt(ChannelFraction);
36   Объявляет — const int32 Channel1 = (Channel0 + 1) % 4;
37   Объявляет — const float ChannelAlpha = (ChannelFraction - Channel0) * 2.0f - 1.0f;
39   Вызывает Audio::GetStereoPan(ChannelAlpha, QuadChannelMap[Channel0], QuadChannelMap[Channel1])
42   Если (NumChannels == 6 || NumChannels == 8)
45     Обновляет DestinationFrame[0] операцией += с QuadChannelMap[0] * InputWithGain
46     Обновляет DestinationFrame[1] операцией += с QuadChannelMap[1] * InputWithGain
47     Обновляет DestinationFrame[5] операцией += с QuadChannelMap[2] * InputWithGain
48     Обновляет DestinationFrame[4] операцией += с QuadChannelMap[3] * InputWithGain
50   Иначе
50     Если (NumChannels >= 4)
53       Цикл — for (int32 i = 0; i < 4; ++i)
55         Обновляет DestinationFrame[i] операцией += с QuadChannelMap[i] * InputWithGain
```

<a id="sym-756060"></a>

## FTapDelayInfo::FTapDelayInfo

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 65 · function

```
FTapDelayInfo::FTapDelayInfo()
```

AST · строки 65–73

```
66 Инициализирует — : TapLineMode(ETapLineMode::Panning) , DelayLength(1000.0f) , Gain(-3.0f) , OutputChannel(0) , PanInDegrees(0.0f) , TapId(TapDelayUtils::IdCount++)
72 Пустое тело функции.
```

<a id="sym-756061"></a>

## FSubmixEffectTapDelay::FSubmixEffectTapDelay

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 75 · function

```
FSubmixEffectTapDelay::FSubmixEffectTapDelay()
```

AST · строки 75–80

```
76 Инициализирует — : SampleRate(0.0f) , MaxDelayLineLength(10000.0f) , TapIncrementsRemaining(0)
79 Пустое тело функции.
```

<a id="sym-756062"></a>

## FSubmixEffectTapDelay::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 82 · function

```
void FSubmixEffectTapDelay::Init(const FSoundEffectSubmixInitData & InData)
```

AST · строки 82–86

```
84 Записывает в SampleRate значение InData.SampleRate
85 Вызывает DelayLine.Init(SampleRate, MaxDelayLineLength / 1000.0f)
```

<a id="sym-756063"></a>

## FSubmixEffectTapDelay::OnProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 88 · function

```
void FSubmixEffectTapDelay::OnProcessAudio(const FSoundEffectSubmixInputData & InData,FSoundEffectSubmixOutputData & OutData)
```

AST · строки 88–137

```
90 Вызывает UpdateParameters()
91 Вызывает check(InData.NumChannels == OutData.NumChannels)
94 Объявляет — const float* InBuffer = InData.AudioBuffer->GetData();
95 Объявляет — float* OutBuffer = OutData.AudioBuffer->GetData();
97 Объявляет — const FTapDelayInfo* TapsPointer = TargetTaps.GetData();
98 Объявляет — FTapDelayInterpolationInfo* CurrentTapsPtr = CurrentTaps.GetData();
99 Объявляет — const int32 NumTaps = TargetTaps.Num();
102 Если (!NumTaps)
104   Завершает вызов без значения
107 Объявляет — int32 InputBufferIndex = 0;
108 Цикл — for (int32 OutputBufferIndex = 0; OutputBufferIndex < OutData.AudioBuffer->Num(); OutputBufferIndex += OutData.NumChannels)
111   Цикл — for (int32 TapIndex = 0; TapIndex < NumTaps; TapIndex++)
113     Объявляет — const FTapDelayInfo& TargetTap = TapsPointer[TapIndex];
114     Объявляет — FTapDelayInterpolationInfo& CurrentTap = CurrentTapsPtr[TapIndex];
116     Если (TargetTap.TapLineMode == ETapLineMode::Panning || TargetTap.TapLineMode == ETapLineMode::Disabled)
118       Вызывает TapDelayUtils::GetMultichannelPan(DelayLine.ReadDelayAt(CurrentTap.GetLengthValue()), TargetTap.PanInDegrees, CurrentTap.GetGainValue(), OutData.NumChannels, &(OutBuffer[OutputBufferIndex]))
120     Иначе
122       Объявляет — const int32 BufferIndex = OutputBufferIndex + (TargetTap.OutputChannel % OutData.NumChannels);
123       Обновляет OutBuffer[BufferIndex] операцией += с DelayLine.ReadDelayAt(CurrentTap.GetLengthValue()) * CurrentTap.GetGainValue()
128   Объявляет — float Input = 0.0f;
129   Цикл — for (int32 Channel = 0; Channel < InData.NumChannels; Channel++)
131     Обновляет Input операцией += с (&InBuffer[InputBufferIndex])[Channel]
134   Вызывает DelayLine.WriteDelayAndInc(Input)
135   Обновляет InputBufferIndex операцией += с InData.NumChannels
```

<a id="sym-756064"></a>

## FSubmixEffectTapDelay::OnPresetChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 139 · function

```
void FSubmixEffectTapDelay::OnPresetChanged()
```

AST · строки 139–147

```
141 Вызывает GET_EFFECT_SETTINGS(SubmixEffectTapDelay)
143 Объявляет — FSubmixEffectTapDelaySettings NewSettings;
144 Записывает в NewSettings значение Settings
146 Вызывает SetEffectParameters(NewSettings)
```

<a id="sym-756065"></a>

## FSubmixEffectTapDelay::SetEffectParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 149 · function

```
void FSubmixEffectTapDelay::SetEffectParameters(const FSubmixEffectTapDelaySettings & InTapEffectParameters)
```

Передаёт управление Params.SetParams с аргументами InTapEffectParameters. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает Params.SetParams(InTapEffectParameters)
```

<a id="sym-756066"></a>

## FSubmixEffectTapDelay::AddTap

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 154 · function

```
void FSubmixEffectTapDelay::AddTap(int32 TapId)
```

AST · строки 154–166

```
156 Объявляет — FTapDelayInfo Info = FTapDelayInfo();
157 Записывает в Info.TapId значение TapId
160 Вызывает TargetTaps.Add(Info)
162 Объявляет — int32 TapIndex = CurrentTaps.Add(FTapDelayInterpolationInfo());
163 Вызывает CurrentTaps[TapIndex].Init(SampleRate)
165 Записывает в bSettingsModified значение true
```

<a id="sym-756067"></a>

## FSubmixEffectTapDelay::RemoveTap

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 168 · function

```
void FSubmixEffectTapDelay::RemoveTap(int32 TapId)
```

AST · строки 168–179

```
170 Цикл — for (int32 TapIndex = 0; TapIndex < TargetTaps.Num(); TapIndex++)
172   Если (TargetTaps[TapIndex].TapId == TapId)
174     Вызывает TargetTaps.RemoveAtSwap(TapIndex, EAllowShrinking::Yes)
175     Вызывает CurrentTaps.RemoveAtSwap(TapIndex, EAllowShrinking::Yes)
176     Записывает в bSettingsModified значение true
```

<a id="sym-756068"></a>

## FSubmixEffectTapDelay::SetTap

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 181 · function

```
void FSubmixEffectTapDelay::SetTap(int32 TapId,const FTapDelayInfo & DelayInfo)
```

AST · строки 181–198

```
183 Перебор — for (FTapDelayInfo& TapInfo : TargetTaps)
185   Если (TapInfo.TapId == TapId)
187     Записывает в TapInfo.TapLineMode значение DelayInfo.TapLineMode
188     Записывает в TapInfo.DelayLength значение FMath::Clamp(DelayInfo.DelayLength, 0.1f, MaxDelayLineLength)
189     Записывает в TapInfo.PanInDegrees значение DelayInfo.PanInDegrees
190     Записывает в TapInfo.OutputChannel значение DelayInfo.OutputChannel
193     Записывает в TapInfo.Gain значение Audio::ConvertToLinear(DelayInfo.Gain)
194     Записывает в bSettingsModified значение true
195     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-756069"></a>

## FSubmixEffectTapDelay::SetInterpolationTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 200 · function

```
void FSubmixEffectTapDelay::SetInterpolationTime(float Time)
```

AST · строки 200–204

```
202 Записывает в InterpolationTime значение Time / 1000.0f
203 Записывает в bSettingsModified значение true
```

<a id="sym-756070"></a>

## FSubmixEffectTapDelay::UpdateParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 206 · function

```
void FSubmixEffectTapDelay::UpdateParameters()
```

AST · строки 206–260

```
208 Объявляет — FSubmixEffectTapDelaySettings NewSettings;
210 Если (Params.GetParams(&NewSettings))
213   Если (MaxDelayLineLength != NewSettings.MaximumDelayLength)
215     Вызывает DelayLine.Init(SampleRate, NewSettings.MaximumDelayLength / 1000.0f)
216     Записывает в MaxDelayLineLength значение NewSettings.MaximumDelayLength
219   Записывает в InterpolationTime значение NewSettings.InterpolationTime / 1000.0f
222   Если (NewSettings.Taps.Num() == 0)
224     Вызывает TargetTaps.Reset()
225     Вызывает CurrentTaps.Reset()
226     Завершает вызов без значения
229   Записывает в TargetTaps значение NewSettings.Taps
232   Объявляет — const int32 CurrentNumTaps = CurrentTaps.Num();
233   Объявляет — const int32 InterpolationsToAdd = TargetTaps.Num() - CurrentNumTaps;
234   Вызывает CurrentTaps.SetNum(TargetTaps.Num())
237   Если (InterpolationsToAdd > 0)
239     Цикл — for (int32 TapIndex = CurrentNumTaps; TapIndex < CurrentTaps.Num(); TapIndex++)
241       Вызывает CurrentTaps[TapIndex].Init(SampleRate)
246   Цикл — for (int32 TapIndex = 0; TapIndex < TargetTaps.Num(); TapIndex++)
248     Записывает в TargetTaps[TapIndex].Gain значение Audio::ConvertToLinear(TargetTaps[TapIndex].Gain)
251   Записывает в bSettingsModified значение true
255 Если (bSettingsModified)
257   Вызывает UpdateInterpolations()
258   Записывает в bSettingsModified значение false
```

<a id="sym-756071"></a>

## FSubmixEffectTapDelay::UpdateInterpolations

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 262 · function

```
void FSubmixEffectTapDelay::UpdateInterpolations()
```

AST · строки 262–284

```
265 Цикл — for (int32 TapIndex = 0; TapIndex < CurrentTaps.Num(); TapIndex++)
267   Объявляет — FTapDelayInfo& TargetTap = TargetTaps[TapIndex];
268   Объявляет — FTapDelayInterpolationInfo& CurrentTap = CurrentTaps[TapIndex];
270   Если (TargetTap.TapLineMode == ETapLineMode::Disabled)
273     Записывает в TargetTap.Gain значение 0.0f
275   Иначе
278     Объявляет — const float ClampedTarget = FMath::Clamp(TargetTap.DelayLength, 0.1f, MaxDelayLineLength);
279     Вызывает CurrentTap.SetLengthValue(ClampedTarget, InterpolationTime)
282   Вызывает CurrentTap.SetGainValue(TargetTap.Gain, InterpolationTime)
```

<a id="sym-756072"></a>

## USubmixEffectTapDelayPreset::SetInterpolationTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 286 · function

```
void USubmixEffectTapDelayPreset::SetInterpolationTime(float Time)
```

AST · строки 286–295

```
288 Записывает в DynamicSettings.InterpolationTime значение Time
291 Вызывает EffectCommand<FSubmixEffectTapDelay>([Time](FSubmixEffectTapDelay& TapDelay) { TapDelay.SetInterpolationTime(Time); })
```

<a id="sym-756073"></a>

## USubmixEffectTapDelayPreset::SetInterpolationTime::__anonaf65a74f0102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 292 · function

```
USubmixEffectTapDelayPreset::SetInterpolationTime::__anonaf65a74f0102(FSubmixEffectTapDelay& TapDelay)
```

Лямбда AST · строки 292–294

```
291 Захват лямбды — [Time]
293 Вызывает TapDelay.SetInterpolationTime(Time)
```

<a id="sym-756074"></a>

## USubmixEffectTapDelayPreset::OnInit

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 297 · function

```
void USubmixEffectTapDelayPreset::OnInit()
```

Выполняет присваивание DynamicSettings из Settings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 297–301

```
300 Записывает в DynamicSettings значение Settings
```

<a id="sym-756075"></a>

## USubmixEffectTapDelayPreset::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 303 · function

```
void USubmixEffectTapDelayPreset::SetSettings(const FSubmixEffectTapDelaySettings & InSettings)
```

AST · строки 303–307

```
305 Записывает в DynamicSettings значение InSettings
306 Вызывает UpdateSettings(InSettings)
```

<a id="sym-756076"></a>

## USubmixEffectTapDelayPreset::AddTap

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 309 · function

```
void USubmixEffectTapDelayPreset::AddTap(int32 & OutTapId)
```

AST · строки 309–322

```
311 Объявляет — FTapDelayInfo TapInfo = FTapDelayInfo();
313 Записывает в OutTapId значение TapInfo.TapId
315 Вызывает DynamicSettings.Taps.Add(TapInfo)
318 Вызывает EffectCommand<FSubmixEffectTapDelay>([OutTapId](FSubmixEffectTapDelay& TapDelay) { TapDelay.AddTap(OutTapId); })
```

<a id="sym-756077"></a>

## USubmixEffectTapDelayPreset::AddTap::__anonaf65a74f0202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 319 · function

```
USubmixEffectTapDelayPreset::AddTap::__anonaf65a74f0202(FSubmixEffectTapDelay& TapDelay)
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — [OutTapId]
320 Вызывает TapDelay.AddTap(OutTapId)
```

<a id="sym-756078"></a>

## USubmixEffectTapDelayPreset::RemoveTap

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 324 · function

```
void USubmixEffectTapDelayPreset::RemoveTap(int32 TapId)
```

AST · строки 324–345

```
326 Цикл — for (int32 TapIndex = 0; TapIndex < DynamicSettings.Taps.Num(); TapIndex++)
328   Если (DynamicSettings.Taps[TapIndex].TapId == TapId)
330     Вызывает DynamicSettings.Taps.RemoveAtSwap(TapIndex)
333     Вызывает EffectCommand<FSubmixEffectTapDelay>([TapId](FSubmixEffectTapDelay& TapDelay) { TapDelay.RemoveTap(TapId); })
338     Завершает вызов без значения
343 Вызывает UE_LOGF(LogTapDelay, Warning, "Tried to remove Invalid Tap ID %d!", TapId)
```

<a id="sym-756079"></a>

## USubmixEffectTapDelayPreset::RemoveTap::__anonaf65a74f0302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 334 · function

```
USubmixEffectTapDelayPreset::RemoveTap::__anonaf65a74f0302(FSubmixEffectTapDelay& TapDelay)
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [TapId]
335 Вызывает TapDelay.RemoveTap(TapId)
```

<a id="sym-756080"></a>

## USubmixEffectTapDelayPreset::SetTap

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 347 · function

```
void USubmixEffectTapDelayPreset::SetTap(int32 TapId,const FTapDelayInfo & TapInfo)
```

AST · строки 347–372

```
349 Перебор — for (FTapDelayInfo& DelayInfo : DynamicSettings.Taps)
351   Если (DelayInfo.TapId == TapId)
354     Записывает в DelayInfo значение TapInfo
357     Записывает в DelayInfo.TapId значение TapId
360     Объявляет — const FTapDelayInfo PassedTapInfo = TapInfo;
361     Вызывает EffectCommand<FSubmixEffectTapDelay>([TapId, PassedTapInfo](FSubmixEffectTapDelay& TapDelay) { TapDelay.SetTap(TapId, PassedTapInfo); })
366     Завершает вызов без значения
371 Вызывает UE_LOGF(LogTapDelay, Warning, "Tried to set Invalid Tap ID %d!", TapId)
```

<a id="sym-756081"></a>

## USubmixEffectTapDelayPreset::SetTap::__anonaf65a74f0402

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 362 · function

```
USubmixEffectTapDelayPreset::SetTap::__anonaf65a74f0402(FSubmixEffectTapDelay& TapDelay)
```

Лямбда AST · строки 362–364

```
361 Захват лямбды — [TapId, PassedTapInfo]
363 Вызывает TapDelay.SetTap(TapId, PassedTapInfo)
```

<a id="sym-756082"></a>

## USubmixEffectTapDelayPreset::GetTap

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 374 · function

```
void USubmixEffectTapDelayPreset::GetTap(int32 TapId,FTapDelayInfo & TapInfo)
```

AST · строки 374–387

```
376 Перебор — for (FTapDelayInfo& Tap : DynamicSettings.Taps)
378   Если (Tap.TapId == TapId)
380     Записывает в TapInfo значение Tap
381     Завершает вызов без значения
386 Вызывает UE_LOGF(LogTapDelay, Warning, "Tried to get Invalid Tap ID %d!", TapId)
```

<a id="sym-756083"></a>

## USubmixEffectTapDelayPreset::GetTapIds

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 389 · function

```
void USubmixEffectTapDelayPreset::GetTapIds(TArray<int32> & TapIds)
```

AST · строки 389–395

```
391 Перебор — for (FTapDelayInfo& DelayInfo : DynamicSettings.Taps)
393   Вызывает TapIds.Add(DelayInfo.TapId)
```

<a id="sym-756084"></a>

## FTapDelayInterpolationInfo::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 397 · function

```
void FTapDelayInterpolationInfo::Init(float SampleRate)
```

AST · строки 397–401

```
399 Вызывает LengthParam.Init(SampleRate)
400 Вызывает GainParam.Init(SampleRate)
```

<a id="sym-756085"></a>

## FTapDelayInterpolationInfo::SetGainValue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 403 · function

```
void FTapDelayInterpolationInfo::SetGainValue(float Value,float InterpolationTime)
```

Передаёт управление GainParam.SetValue с аргументами Value, InterpolationTime. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает GainParam.SetValue(Value, InterpolationTime)
```

<a id="sym-756086"></a>

## FTapDelayInterpolationInfo::GetGainValue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 408 · function

```
float FTapDelayInterpolationInfo::GetGainValue()
```

Возвращает результат GainParam.GetNextValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает GainParam.GetNextValue()
```

<a id="sym-756087"></a>

## FTapDelayInterpolationInfo::SetLengthValue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 413 · function

```
void FTapDelayInterpolationInfo::SetLengthValue(float Value,float InterpolationTime)
```

Передаёт управление LengthParam.SetValue с аргументами Value, InterpolationTime. Сам вызов записан как отдельная инструкция.

AST · строки 413–416

```
415 Вызывает LengthParam.SetValue(Value, InterpolationTime)
```

<a id="sym-756088"></a>

## FTapDelayInterpolationInfo::GetLengthValue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SubmixEffectTapDelay.cpp, строка 418 · function

```
float FTapDelayInterpolationInfo::GetLengthValue()
```

Возвращает результат LengthParam.GetNextValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает LengthParam.GetNextValue()
```

<a id="sym-756089"></a>

## UGranularSynth::UGranularSynth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 10 · function

```
UGranularSynth::UGranularSynth(const FObjectInitializer & ObjInitializer)
```

AST · строки 10–16

```
11 Инициализирует — : Super(ObjInitializer) , bIsLoaded(false) , bRegistered(false)
15 Записывает в PrimaryComponentTick.bCanEverTick значение true
```

<a id="sym-756090"></a>

## UGranularSynth::~UGranularSynth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 18 · function

```
UGranularSynth::~UGranularSynth()
```

AST · строки 18–21

```
19 Пустое тело функции.
```

<a id="sym-756091"></a>

## UGranularSynth::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 23 · function

```
bool UGranularSynth::Init(int32 & SampleRate)
```

AST · строки 23–27

```
25 Записывает в NumChannels значение 2
26 Возвращает true
```

<a id="sym-756092"></a>

## UGranularSynth::OnGenerateAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 29 · function

```
int32 UGranularSynth::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

AST · строки 29–34

```
31 Объявляет — const int32 NumFrames = NumSamples / NumChannels;
32 Вызывает GranularSynth.Generate(OutAudio, NumFrames)
33 Возвращает NumSamples
```

<a id="sym-756093"></a>

## UGranularSynth::OnRegister

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 36 · function

```
void UGranularSynth::OnRegister()
```

AST · строки 36–51

```
38 Вызывает Super::OnRegister()
40 Если (!bRegistered)
42   Записывает в bRegistered значение true
43   Вызывает SetComponentTickEnabled(true)
44   Вызывает RegisterComponent()
46   Если (FAudioDevice* AudioDevice = GetAudioDevice())
48     Вызывает GranularSynth.Init(AudioDevice->GetSampleRate(), 500)
```

<a id="sym-756094"></a>

## UGranularSynth::OnUnregister

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 53 · function

```
void UGranularSynth::OnUnregister()
```

Передаёт управление Super::OnUnregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает Super::OnUnregister()
```

<a id="sym-756095"></a>

## UGranularSynth::SetAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 58 · function

```
void UGranularSynth::SetAttackTime(const float AttackTimeMsec)
```

AST · строки 58–64

```
60 Вызывает SynthCommand([this, AttackTimeMsec]() { GranularSynth.SetAttackTime(AttackTimeMsec); })
```

<a id="sym-756096"></a>

## UGranularSynth::SetAttackTime::__anon2810f7be0102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 61 · function

```
UGranularSynth::SetAttackTime::__anon2810f7be0102()
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [this, AttackTimeMsec]
62 Вызывает GranularSynth.SetAttackTime(AttackTimeMsec)
```

<a id="sym-756097"></a>

## UGranularSynth::SetDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 66 · function

```
void UGranularSynth::SetDecayTime(const float DecayTimeMsec)
```

AST · строки 66–72

```
68 Вызывает SynthCommand([this, DecayTimeMsec]() { GranularSynth.SetAttackTime(DecayTimeMsec); })
```

<a id="sym-756098"></a>

## UGranularSynth::SetDecayTime::__anon2810f7be0202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 69 · function

```
UGranularSynth::SetDecayTime::__anon2810f7be0202()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this, DecayTimeMsec]
70 Вызывает GranularSynth.SetAttackTime(DecayTimeMsec)
```

<a id="sym-756099"></a>

## UGranularSynth::SetSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 74 · function

```
void UGranularSynth::SetSustainGain(const float SustainGain)
```

AST · строки 74–80

```
76 Вызывает SynthCommand([this, SustainGain]() { GranularSynth.SetSustainGain(SustainGain); })
```

<a id="sym-756100"></a>

## UGranularSynth::SetSustainGain::__anon2810f7be0302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 77 · function

```
UGranularSynth::SetSustainGain::__anon2810f7be0302()
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this, SustainGain]
78 Вызывает GranularSynth.SetSustainGain(SustainGain)
```

<a id="sym-756101"></a>

## UGranularSynth::SetReleaseTimeMsec

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 82 · function

```
void UGranularSynth::SetReleaseTimeMsec(const float ReleaseTimeMsec)
```

AST · строки 82–88

```
84 Вызывает SynthCommand([this, ReleaseTimeMsec]() { GranularSynth.SetReleaseTime(ReleaseTimeMsec); })
```

<a id="sym-756102"></a>

## UGranularSynth::SetReleaseTimeMsec::__anon2810f7be0402

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 85 · function

```
UGranularSynth::SetReleaseTimeMsec::__anon2810f7be0402()
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [this, ReleaseTimeMsec]
86 Вызывает GranularSynth.SetReleaseTime(ReleaseTimeMsec)
```

<a id="sym-756103"></a>

## UGranularSynth::NoteOn

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 90 · function

```
void UGranularSynth::NoteOn(const float Note,const int32 Velocity,const float Duration)
```

AST · строки 90–96

```
92 Вызывает SynthCommand([this, Note, Velocity, Duration]() { GranularSynth.NoteOn(Note, Velocity, Duration); })
```

<a id="sym-756104"></a>

## UGranularSynth::NoteOn::__anon2810f7be0502

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 93 · function

```
UGranularSynth::NoteOn::__anon2810f7be0502()
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [this, Note, Velocity, Duration]
94 Вызывает GranularSynth.NoteOn(Note, Velocity, Duration)
```

<a id="sym-756105"></a>

## UGranularSynth::NoteOff

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 98 · function

```
void UGranularSynth::NoteOff(const float Note,const bool bKill)
```

AST · строки 98–104

```
100 Вызывает SynthCommand([this, Note, bKill]() { GranularSynth.NoteOff(Note, bKill); })
```

<a id="sym-756106"></a>

## UGranularSynth::NoteOff::__anon2810f7be0602

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 101 · function

```
UGranularSynth::NoteOff::__anon2810f7be0602()
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [this, Note, bKill]
102 Вызывает GranularSynth.NoteOff(Note, bKill)
```

<a id="sym-756107"></a>

## UGranularSynth::TickComponent

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 106 · function

```
void UGranularSynth::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

Передаёт управление SoundWaveLoader.Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает SoundWaveLoader.Update()
```

<a id="sym-756108"></a>

## UGranularSynth::SetSoundWave

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 111 · function

```
void UGranularSynth::SetSoundWave(USoundWave * InSoundWave)
```

AST · строки 111–137

```
113 Если (InSoundWave != GranulatedSoundWave)
115   Записывает в GranulatedSoundWave значение InSoundWave
116   Записывает в bIsLoaded значение false
118   Если (InSoundWave && InSoundWave->GetLoadingBehavior(/*bCheckSoundClasses*/ false) == ESoundWaveLoadingBehavior::ForceInline)
120     Объявляет — TFunction<void(const USoundWave * SoundWave, const Audio::FSampleBuffer & SampleBuffer)> OnLoaded = [this](const USoundWave * SoundWave, const Audio::FSampleBuffer & SampleBuffer) { if (SoundWave == GranulatedSoundWave) { SynthCommand([this, SampleBuffer]() { GranularSynth.LoadSampleBuffer(SampleBuffer); }); bIsLoaded = true; } };
134     Вызывает SoundWaveLoader.LoadSoundWave(InSoundWave, MoveTemp(OnLoaded))
```

<a id="sym-756109"></a>

## UGranularSynth::SetSoundWave::__anon2810f7be0702

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 122 · function

```
UGranularSynth::SetSoundWave::__anon2810f7be0702(const USoundWave * SoundWave, const Audio::FSampleBuffer & SampleBuffer)
```

Лямбда AST · строки 122–132

```
121 Захват лямбды — [this]
123 Если (SoundWave == GranulatedSoundWave)
125   Вызывает SynthCommand([this, SampleBuffer]() { GranularSynth.LoadSampleBuffer(SampleBuffer); })
130   Записывает в bIsLoaded значение true
```

<a id="sym-756110"></a>

## UGranularSynth::SetSoundWave::__anon2810f7be0702::__anon2810f7be0802

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 126 · function

```
UGranularSynth::SetSoundWave::__anon2810f7be0702::__anon2810f7be0802()
```

Лямбда AST · строки 126–128

```
125 Захват лямбды — [this, SampleBuffer]
127 Вызывает GranularSynth.LoadSampleBuffer(SampleBuffer)
```

<a id="sym-756111"></a>

## UGranularSynth::SetGrainsPerSecond

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 139 · function

```
void UGranularSynth::SetGrainsPerSecond(const float GrainsPerSecond)
```

AST · строки 139–145

```
141 Вызывает SynthCommand([this, GrainsPerSecond]() { GranularSynth.SetGrainsPerSecond(GrainsPerSecond); })
```

<a id="sym-756112"></a>

## UGranularSynth::SetGrainsPerSecond::__anon2810f7be0902

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 142 · function

```
UGranularSynth::SetGrainsPerSecond::__anon2810f7be0902()
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [this, GrainsPerSecond]
143 Вызывает GranularSynth.SetGrainsPerSecond(GrainsPerSecond)
```

<a id="sym-756113"></a>

## UGranularSynth::SetGrainProbability

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 147 · function

```
void UGranularSynth::SetGrainProbability(const float InGrainProbability)
```

AST · строки 147–153

```
149 Вызывает SynthCommand([this, InGrainProbability]() { GranularSynth.SetGrainProbability(InGrainProbability); })
```

<a id="sym-756114"></a>

## UGranularSynth::SetGrainProbability::__anon2810f7be0a02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 150 · function

```
UGranularSynth::SetGrainProbability::__anon2810f7be0a02()
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [this, InGrainProbability]
151 Вызывает GranularSynth.SetGrainProbability(InGrainProbability)
```

<a id="sym-756115"></a>

## UGranularSynth::SetGrainEnvelopeType

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 155 · function

```
void UGranularSynth::SetGrainEnvelopeType(const EGranularSynthEnvelopeType EnvelopeType)
```

AST · строки 155–161

```
157 Вызывает SynthCommand([this, EnvelopeType]() { GranularSynth.SetGrainEnvelopeType((Audio::EGrainEnvelopeType)EnvelopeType); })
```

<a id="sym-756116"></a>

## UGranularSynth::SetGrainEnvelopeType::__anon2810f7be0b02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 158 · function

```
UGranularSynth::SetGrainEnvelopeType::__anon2810f7be0b02()
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — [this, EnvelopeType]
159 Вызывает GranularSynth.SetGrainEnvelopeType((Audio::EGrainEnvelopeType)EnvelopeType)
```

<a id="sym-756117"></a>

## UGranularSynth::SetPlaybackSpeed

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 163 · function

```
void UGranularSynth::SetPlaybackSpeed(const float InPlayheadRate)
```

AST · строки 163–169

```
165 Вызывает SynthCommand([this, InPlayheadRate]() { GranularSynth.SetPlaybackSpeed(InPlayheadRate); })
```

<a id="sym-756118"></a>

## UGranularSynth::SetPlaybackSpeed::__anon2810f7be0c02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 166 · function

```
UGranularSynth::SetPlaybackSpeed::__anon2810f7be0c02()
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [this, InPlayheadRate]
167 Вызывает GranularSynth.SetPlaybackSpeed(InPlayheadRate)
```

<a id="sym-756119"></a>

## UGranularSynth::SetGrainPitch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 171 · function

```
void UGranularSynth::SetGrainPitch(const float BasePitch,const FVector2D PitchRange)
```

AST · строки 171–177

```
173 Вызывает SynthCommand([this, BasePitch, PitchRange]() { GranularSynth.SetGrainPitch(BasePitch, PitchRange); })
```

<a id="sym-756120"></a>

## UGranularSynth::SetGrainPitch::__anon2810f7be0d02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 174 · function

```
UGranularSynth::SetGrainPitch::__anon2810f7be0d02()
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — [this, BasePitch, PitchRange]
175 Вызывает GranularSynth.SetGrainPitch(BasePitch, PitchRange)
```

<a id="sym-756121"></a>

## UGranularSynth::SetGrainVolume

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 179 · function

```
void UGranularSynth::SetGrainVolume(const float BaseVolume,FVector2D VolumeRange)
```

AST · строки 179–185

```
181 Вызывает SynthCommand([this, BaseVolume, VolumeRange]() { GranularSynth.SetGrainVolume(BaseVolume, VolumeRange); })
```

<a id="sym-756122"></a>

## UGranularSynth::SetGrainVolume::__anon2810f7be0e02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 182 · function

```
UGranularSynth::SetGrainVolume::__anon2810f7be0e02()
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [this, BaseVolume, VolumeRange]
183 Вызывает GranularSynth.SetGrainVolume(BaseVolume, VolumeRange)
```

<a id="sym-756123"></a>

## UGranularSynth::SetGrainPan

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 187 · function

```
void UGranularSynth::SetGrainPan(const float BasePan,FVector2D PanRange)
```

AST · строки 187–193

```
189 Вызывает SynthCommand([this, BasePan, PanRange]() { GranularSynth.SetGrainPan(BasePan, PanRange); })
```

<a id="sym-756124"></a>

## UGranularSynth::SetGrainPan::__anon2810f7be0f02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 190 · function

```
UGranularSynth::SetGrainPan::__anon2810f7be0f02()
```

Лямбда AST · строки 190–192

```
189 Захват лямбды — [this, BasePan, PanRange]
191 Вызывает GranularSynth.SetGrainPan(BasePan, PanRange)
```

<a id="sym-756125"></a>

## UGranularSynth::SetGrainDuration

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 195 · function

```
void UGranularSynth::SetGrainDuration(const float BaseDurationMsec,FVector2D DurationRange)
```

AST · строки 195–201

```
197 Вызывает SynthCommand([this, BaseDurationMsec, DurationRange]() { GranularSynth.SetGrainDuration(BaseDurationMsec, DurationRange); })
```

<a id="sym-756126"></a>

## UGranularSynth::SetGrainDuration::__anon2810f7be1002

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 198 · function

```
UGranularSynth::SetGrainDuration::__anon2810f7be1002()
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — [this, BaseDurationMsec, DurationRange]
199 Вызывает GranularSynth.SetGrainDuration(BaseDurationMsec, DurationRange)
```

<a id="sym-756127"></a>

## UGranularSynth::GetSampleDuration

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 203 · function

```
float UGranularSynth::GetSampleDuration() const
```

Возвращает результат GranularSynth.GetSampleDuration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает GranularSynth.GetSampleDuration()
```

<a id="sym-756128"></a>

## UGranularSynth::SetScrubMode

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 208 · function

```
void UGranularSynth::SetScrubMode(const bool bScrubMode)
```

AST · строки 208–214

```
210 Вызывает SynthCommand([this, bScrubMode]() { GranularSynth.SetScrubMode(bScrubMode); })
```

<a id="sym-756129"></a>

## UGranularSynth::SetScrubMode::__anon2810f7be1102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 211 · function

```
UGranularSynth::SetScrubMode::__anon2810f7be1102()
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [this, bScrubMode]
212 Вызывает GranularSynth.SetScrubMode(bScrubMode)
```

<a id="sym-756130"></a>

## UGranularSynth::SetPlayheadTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 216 · function

```
void UGranularSynth::SetPlayheadTime(const float InPositionSec,const float InLerpTimeSec,EGranularSynthSeekType SeekType)
```

AST · строки 216–222

```
218 Вызывает SynthCommand([this, InPositionSec, InLerpTimeSec, SeekType]() { GranularSynth.SeekTime(InPositionSec, InLerpTimeSec, (Audio::ESeekType::Type)SeekType); })
```

<a id="sym-756131"></a>

## UGranularSynth::SetPlayheadTime::__anon2810f7be1202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 219 · function

```
UGranularSynth::SetPlayheadTime::__anon2810f7be1202()
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [this, InPositionSec, InLerpTimeSec, SeekType]
220 Вызывает GranularSynth.SeekTime(InPositionSec, InLerpTimeSec, (Audio::ESeekType::Type)SeekType)
```

<a id="sym-756132"></a>

## UGranularSynth::GetCurrentPlayheadTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 225 · function

```
float UGranularSynth::GetCurrentPlayheadTime() const
```

Возвращает результат GranularSynth.GetCurrentPlayheadTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает GranularSynth.GetCurrentPlayheadTime()
```

<a id="sym-756133"></a>

## UGranularSynth::IsLoaded

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentGranulator.cpp, строка 230 · function

```
bool UGranularSynth::IsLoaded() const
```

AST · строки 230–233

```
232 Возвращает bIsLoaded
```

<a id="sym-756134"></a>

## UMonoWaveTableSynthPreset::UMonoWaveTableSynthPreset

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 10 · function

```
UMonoWaveTableSynthPreset::UMonoWaveTableSynthPreset()
```

AST · строки 10–31

```
10 Инициализирует — : PresetName(TEXT("Default")) , LockKeyframesToGrid(16) , WaveTableResolution(512) , bNormalizeWaveTables(true) , PropertyChangedCallbacks() , CachedGridSize{ LockKeyframesToGrid }
17 Объявляет — FRichCurve* DefaultCurvePointer = DefaultCurve.GetRichCurve();
19 Вызывает check(DefaultCurvePointer)
22 Вызывает DefaultCurvePointer->AddKey(0.0f, 0.0f)
23 Вызывает DefaultCurvePointer->AddKey(0.25f, 0.8f)
24 Вызывает DefaultCurvePointer->AddKey(0.5f, 0.0f)
25 Вызывает DefaultCurvePointer->AddKey(0.75f, -0.8f)
26 Вызывает DefaultCurvePointer->AddKey(1.0f, 0.0f)
28 Записывает в bWasLockedToGrid значение bLockKeyframesToGridBool
30 Вызывает CacheAssetData()
```

<a id="sym-756135"></a>

## UMonoWaveTableSynthPreset::RegisterWTComponentCallback

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 33 · function

```
void UMonoWaveTableSynthPreset::RegisterWTComponentCallback(uint32 ID,TFunction<void (const AssetChangeInfo & ChangeInfo)> Callback)
```

AST · строки 33–36

```
35 Вызывает PropertyChangedCallbacks.Add(ID, MoveTemp(Callback))
```

<a id="sym-756136"></a>

## UMonoWaveTableSynthPreset::UnRegisterWTSynthComponentCallback

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 38 · function

```
void UMonoWaveTableSynthPreset::UnRegisterWTSynthComponentCallback(const uint32 ID)
```

Передаёт управление PropertyChangedCallbacks.Remove с аргументами ID. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает PropertyChangedCallbacks.Remove(ID)
```

<a id="sym-756137"></a>

## UMonoWaveTableSynthPreset::PostEditChangeChainProperty

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 44 · function

```
void UMonoWaveTableSynthPreset::PostEditChangeChainProperty(FPropertyChangedChainEvent &)
```

Передаёт управление EditChangeInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает EditChangeInternal()
```

<a id="sym-756138"></a>

## UMonoWaveTableSynthPreset::EditChangeInternal

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 50 · function

```
void UMonoWaveTableSynthPreset::EditChangeInternal()
```

AST · строки 50–248

```
52 Объявляет — AssetChangeInfo ChangeInfo;
55 Если (!WaveTable.Num())
57   Записывает в ChangeInfo.bNeedsFullRebuild значение true
61 Если (CurveBiDirTangents.Num() < WaveTable.Num())
63   Вызывает CurveBiDirTangents.AddZeroed(WaveTable.Num() - CurveBiDirTangents.Num())
67 Объявляет — const bool bGridSizeChanged = LockKeyframesToGrid != CachedGridSize;
68 Если (bLockKeyframesToGridBool && (!bWasLockedToGrid || bGridSizeChanged))
70   Вызывает SampleAllToGrid(LockKeyframesToGrid)
71   Записывает в ChangeInfo.bNeedsFullRebuild значение true
76 Объявляет — uint32 CurveIndex = 0;
77 Перебор — for (FRuntimeFloatCurve& Curve : WaveTable)
79   Объявляет — bool bChangedThisCurve = false;
81   Если (Curve.EditorCurveData.GetNumKeys() == 0)
83     Записывает в Curve значение DefaultCurve
84     Записывает в bChangedThisCurve значение true
87   Если (bLockKeyframesToGridBool && Curve.EditorCurveData.GetNumKeys() != CachedGridSize)
89     Вызывает SampleToGrid(LockKeyframesToGrid, CurveIndex)
90     Записывает в bChangedThisCurve значение true
93   Вызывает Curve.EditorCurveData.RemoveRedundantAutoTangentKeys(SMALL_NUMBER, -0.1f, 1.1f)
96   Перебор — for (auto& Key : Curve.EditorCurveData.Keys)
99     Объявляет — float ClampedValue = FMath::Clamp(Key.Value, -1.0f, 1.0f);
101     Если (!FMath::IsNearlyEqual(ClampedValue, Key.Value))
103       Объявляет — ERichCurveInterpMode Mode = Key.InterpMode;
104       Объявляет — ERichCurveTangentMode Tan = Key.TangentMode;
106       Записывает в Key.Value значение ClampedValue
108       Записывает в Key.InterpMode значение Mode
109       Записывает в Key.TangentMode значение Tan
111       Записывает в bChangedThisCurve значение true
116   Объявляет — auto FirstKey = Curve.EditorCurveData.GetFirstKeyHandle();
117   Объявляет — auto LastKey = Curve.EditorCurveData.GetLastKeyHandle();
119   Если (Curve.EditorCurveData.GetFirstKey().Time < 0.0)
121     Вызывает Curve.EditorCurveData.SetKeyTime(FirstKey, 0.0)
122     Записывает в bChangedThisCurve значение true
124   Иначе
124     Если (Curve.EditorCurveData.GetLastKey().Time > 1.0)
126       Вызывает Curve.EditorCurveData.SetKeyTime(LastKey, 1.0)
127       Записывает в bChangedThisCurve значение true
131   Если (bLockKeyframesToGridBool)
133     Объявляет — const float SamplePeriod = 1.0f / (CachedGridSize - 1);
134     Объявляет — auto KeyHandle = Curve.EditorCurveData.GetKeyHandleIterator();
136     Цикл — for (int32 i = 0; i < CachedGridSize; ++i)
138       Если (!FMath::IsNearlyEqual(Curve.EditorCurveData.GetKeyTime(*KeyHandle), i * SamplePeriod))
140         Объявляет — ERichCurveInterpMode Mode = Curve.EditorCurveData.GetKeyInterpMode(*KeyHandle);
141         Объявляет — ERichCurveTangentMode Tan = Curve.EditorCurveData.GetKeyTangentMode(*KeyHandle);
143         Вызывает Curve.EditorCurveData.SetKeyTime(*KeyHandle, i * SamplePeriod)
145         Вызывает Curve.EditorCurveData.SetKeyInterpMode(*KeyHandle, Mode)
146         Вызывает Curve.EditorCurveData.SetKeyTangentMode(*KeyHandle, Tan)
148         Записывает в bChangedThisCurve значение true
151       Операция — ++KeyHandle
156   Вызывает Curve.EditorCurveData.AutoSetTangents(CurveBiDirTangents[CurveIndex])
159   Если (bChangedThisCurve)
161     Вызывает ChangeInfo.FlagCurveAsAltered(CurveIndex)
164   Операция — ++CurveIndex
170 Если (bCachedNormalizationSetting != bNormalizeWaveTables)
172   Записывает в ChangeInfo.bNeedsFullRebuild значение true
175 Иначе
175   Если (CachedTableResolution != WaveTableResolution)
177     Записывает в ChangeInfo.bNeedsFullRebuild значение true
180   Иначе
180     Если (CachedWaveTable.Num() != WaveTable.Num())
183       Объявляет — bool bNewEntryIsLastEntry = true;
185       Объявляет — int NumTableEntries = FMath::Min(CachedWaveTable.Num(), WaveTable.Num());
186       Цикл — for (Audio::DefaultWaveTableIndexType i = 0; i < NumTableEntries; ++i)
188         Если (!IsCachedTableEntryStillValid(i))
191           Записывает в ChangeInfo.bNeedsFullRebuild значение true
192           Записывает в bNewEntryIsLastEntry значение false
193           Выходит из ближайшего цикла или switch — break;
198       Если (CachedWaveTable.Num() == (WaveTable.Num() - 1))
200         Если (WaveTable.Num())
202           Если (bNewEntryIsLastEntry)
205             Вызывает DuplicateCurveToEnd()
206             Записывает в ChangeInfo.CurveThatWasAltered значение WaveTable.Num() - 1
210           Если (WaveTable.Num() == 1 && CachedWaveTable.Num() == 0)
212             Если (bLockKeyframesToGridBool)
214               Вызывает SampleToGrid(LockKeyframesToGrid, 0)
217             Записывает в ChangeInfo.bNeedsFullRebuild значение true
222     Иначе
225       Объявляет — int NumTableEntries = WaveTable.Num();
226       Цикл — for (Audio::DefaultWaveTableIndexType i = 0; i < NumTableEntries; ++i)
228         Если (!IsCachedTableEntryStillValid(i))
230           Вызывает ChangeInfo.FlagCurveAsAltered(i)
231           Выходит из ближайшего цикла или switch — break;
236 Вызывает CacheAssetData()
239 Перебор — for (const auto& Entry : PropertyChangedCallbacks)
241   Вызывает Entry.Value(ChangeInfo)
244 Записывает в bWasLockedToGrid значение bLockKeyframesToGridBool
245 Записывает в CachedGridSize значение LockKeyframesToGrid
247 Вызывает this->MarkPackageDirty()
```

<a id="sym-756139"></a>

## UMonoWaveTableSynthPreset::SampleAllToGrid

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 250 · function

```
void UMonoWaveTableSynthPreset::SampleAllToGrid(uint32 InGridsize)
```

AST · строки 250–274

```
252 Записывает в CachedGridSize значение InGridsize
254 Объявляет — TArray<float> NewSamples;
255 Вызывает NewSamples.AddZeroed(CachedGridSize)
257 Объявляет — const float SamplePeriod = 1.0f / (CachedGridSize - 1);
259 Перебор — for (FRuntimeFloatCurve& Curve : WaveTable)
262   Цикл — for (int32 i = 0; i < CachedGridSize; ++i)
264     Записывает в NewSamples[i] значение Curve.EditorCurveData.Eval(i * SamplePeriod)
268   Вызывает Curve.EditorCurveData.Reset()
269   Цикл — for (int32 i = 0; i < CachedGridSize; ++i)
271     Вызывает Curve.EditorCurveData.AddKey(i*SamplePeriod, NewSamples[i])
```

<a id="sym-756140"></a>

## UMonoWaveTableSynthPreset::SampleToGrid

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 276 · function

```
void UMonoWaveTableSynthPreset::SampleToGrid(uint32 InGridSize,uint32 InTableIndex)
```

AST · строки 276–299

```
278 Записывает в CachedGridSize значение InGridSize
280 Объявляет — TArray<float> NewSamples;
281 Вызывает NewSamples.AddZeroed(CachedGridSize)
283 Объявляет — const float SamplePeriod = 1.0f / (CachedGridSize - 1);
285 Объявляет — FRuntimeFloatCurve& Curve = WaveTable[InTableIndex];
288 Цикл — for (int32 i = 0; i < CachedGridSize; ++i)
290   Записывает в NewSamples[i] значение Curve.EditorCurveData.Eval(i * SamplePeriod)
294 Вызывает Curve.EditorCurveData.Reset()
295 Цикл — for (int32 i = 0; i < CachedGridSize; ++i)
297   Вызывает Curve.EditorCurveData.AddKey(i*SamplePeriod, NewSamples[i])
```

<a id="sym-756141"></a>

## UMonoWaveTableSynthPreset::DuplicateCurveToEnd

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 301 · function

```
void UMonoWaveTableSynthPreset::DuplicateCurveToEnd()
```

AST · строки 301–325

```
303 Если (!WaveTable.Num())
305   Вызывает WaveTable.AddDefaulted()
308 Если (CurveBiDirTangents.Num() < WaveTable.Num())
310   Вызывает CurveBiDirTangents.AddZeroed(WaveTable.Num() - CurveBiDirTangents.Num())
314 Если (WaveTable.Num() >= 2)
316   Записывает в WaveTable[WaveTable.Num() - 1] значение WaveTable[WaveTable.Num() - 2]
317   Записывает в CurveBiDirTangents[WaveTable.Num() - 1] значение CurveBiDirTangents[WaveTable.Num() - 2]
319 Иначе
322   Записывает в WaveTable[WaveTable.Num() - 1] значение DefaultCurve
323   Записывает в CurveBiDirTangents[WaveTable.Num() - 1] значение 0.0f
```

<a id="sym-756142"></a>

## UMonoWaveTableSynthPreset::CacheAssetData

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 327 · function

```
void UMonoWaveTableSynthPreset::CacheAssetData()
```

AST · строки 327–332

```
329 Записывает в bCachedNormalizationSetting значение bNormalizeWaveTables
330 Записывает в CachedWaveTable значение WaveTable
331 Записывает в CachedTableResolution значение WaveTableResolution
```

<a id="sym-756143"></a>

## UMonoWaveTableSynthPreset::IsCachedTableEntryStillValid

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 334 · function

```
bool UMonoWaveTableSynthPreset::IsCachedTableEntryStillValid(Audio::DefaultWaveTableIndexType Index)
```

AST · строки 334–347

```
336 Объявляет — FRichCurve* OldCurve = CachedWaveTable[Index].GetRichCurve();
337 Объявляет — FRichCurve* NewCurve = WaveTable[Index].GetRichCurve();
339 Если (!OldCurve || !NewCurve)
341   Возвращает false
344 Объявляет — const bool bIsValid = *OldCurve == *NewCurve;
346 Возвращает bIsValid
```

<a id="sym-756144"></a>

## USynthComponentMonoWaveTable::USynthComponentMonoWaveTable

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 349 · function

```
USynthComponentMonoWaveTable::USynthComponentMonoWaveTable(const FObjectInitializer & ObjectInitializer)
```

AST · строки 349–353

```
350 Инициализирует — : Super(ObjectInitializer) , CachedPreset(nullptr)
352 Пустое тело функции.
```

<a id="sym-756145"></a>

## USynthComponentMonoWaveTable::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 355 · function

```
bool USynthComponentMonoWaveTable::Init(int32 & InSampleRate)
```

AST · строки 355–375

```
357 Записывает в SampleRate значение InSampleRate
359 Вызывает SetSynthPreset(CurrentPreset)
362 Вызывает SynthCommand([this] { Synth.Init(SampleRate, GetNumTableEntries(), CachedPreset ? CachedPreset->WaveTableResolution : 256); })
367 Если (CachedPreset)
370   Вызывает CachedPreset->CacheAssetData()
371   Вызывает RefreshAllWaveTables()
374 Возвращает true
```

<a id="sym-756146"></a>

## USynthComponentMonoWaveTable::Init::__anon5214d7330102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 363 · function

```
USynthComponentMonoWaveTable::Init::__anon5214d7330102
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [this]
364 Вызывает Synth.Init(SampleRate, GetNumTableEntries(), CachedPreset ? CachedPreset->WaveTableResolution : 256)
```

<a id="sym-756147"></a>

## USynthComponentMonoWaveTable::OnGenerateAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 376 · function

```
Audio::DefaultWaveTableIndexType USynthComponentMonoWaveTable::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

Возвращает результат Synth.OnGenerateAudio с аргументами OutAudio, NumSamples. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–380

```
379 Возвращает Synth.OnGenerateAudio(OutAudio, NumSamples)
```

<a id="sym-756148"></a>

## USynthComponentMonoWaveTable::RefreshWaveTable

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 383 · function

```
void USynthComponentMonoWaveTable::RefreshWaveTable(int32 Index)
```

AST с фрагментами · строки 383–454

```
385 Вызывает check(Index < CachedPreset->WaveTable.Num())
388 Объявляет — Audio::DefaultWaveTableIndexType TableRes = static_cast<Audio::DefaultWaveTableIndexType>(CachedPreset->WaveTableResolution);
389 Объявляет — FRichCurve* PointerToCurve = CachedPreset->WaveTable[Index].GetRichCurve();
391 Вызывает check(PointerToCurve)
393 Объявляет — FRichCurve RichCurveToProcess = *PointerToCurve;
395 Вызывает RichCurveToProcess.BakeCurve(TableRes, 0.0f, 1.0f)
398 Объявляет — TArray<float> DestinationTable;
401 Вызывает DestinationTable.SetNumUninitialized(TableRes)
403 Объявляет — double SamplePeriod = 1.0 / CachedPreset->WaveTableResolution;
404 Объявляет — double CurrTime = 0.0;
407 Объявляет — float MaxValue = 0.0f;
408 Объявляет — float MinValue = 0.0f;
410 Цикл — for (Audio::DefaultWaveTableIndexType i = 0; i < TableRes; ++i)
412   Записывает в DestinationTable[i] значение RichCurveToProcess.Eval(CurrTime)
413   Объявляет — const float CurrSample = DestinationTable[i];
415   Записывает в MaxValue значение CurrSample > MaxValue ? CurrSample : MaxValue
416   Записывает в MinValue значение CurrSample < MinValue ? CurrSample : MinValue
417   Обновляет CurrTime операцией += с SamplePeriod
420 Объявляет — const float DCShift = -0.5f * (FMath::Abs(MaxValue) - FMath::Abs(MinValue));
421 Обновляет MaxValue операцией += с DCShift
422 Обновляет MinValue операцией += с DCShift
424 Объявляет — TArrayView<float> DestinationTableView(DestinationTable.GetData(), TableRes);
427 Если (!FMath::IsNearlyZero(DCShift))
429   Вызывает Audio::ArrayAddConstantInplace(DestinationTableView, DCShift)
432 Если (CachedPreset->bNormalizeWaveTables)
434   Объявляет — const float MaxAbsValue = FMath::Max(FMath::Abs(MaxValue), FMath::Abs(MinValue));
435   Объявляет — const float NormalizationScalar = 1.0f / MaxAbsValue;
437   Вызывает Audio::ArrayMultiplyByConstantInPlace(DestinationTableView, NormalizationScalar)
439 Иначе
441   Перебор — for (auto& Sample : DestinationTable)
443     Записывает в Sample значение FMath::Clamp(Sample, -1.0f, 1.0f)
450 Вызывает SynthCommand([this, Index, DestinationTable{ MoveTemp(DestinationTable) }]() { Synth.UpdateWaveTable(Index, static_cast<TArray<float>>(DestinationTable)); })
```

<a id="sym-756149"></a>

## USynthComponentMonoWaveTable::RefreshWaveTable::__anon5214d7330202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 451 · function

```
USynthComponentMonoWaveTable::RefreshWaveTable::__anon5214d7330202()
```

Тело лямбды · строки 451–453

```
452 Вызывает Synth.UpdateWaveTable(Index, static_cast<TArray<float>>(DestinationTable))
```

<a id="sym-756150"></a>

## USynthComponentMonoWaveTable::RefreshAllWaveTables

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 457 · function

```
void USynthComponentMonoWaveTable::RefreshAllWaveTables()
```

AST · строки 457–463

```
459 Цикл — for (Audio::DefaultWaveTableIndexType i = 0; i < CachedPreset->WaveTable.Num(); ++i)
461   Вызывает RefreshWaveTable(i)
```

<a id="sym-756151"></a>

## USynthComponentMonoWaveTable::SetSynthPreset

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 465 · function

```
void USynthComponentMonoWaveTable::SetSynthPreset(UMonoWaveTableSynthPreset * SynthPreset)
```

AST · строки 465–493

```
467 Если (CachedPreset == SynthPreset)
469   Завершает вызов без значения
472 Если (CachedPreset)
474   Вызывает CachedPreset->UnRegisterWTSynthComponentCallback(GetUniqueID())
477 Записывает в CachedPreset значение SynthPreset
479 Если (CachedPreset)
481   Вызывает CachedPreset->RegisterWTComponentCallback(GetUniqueID(), { [&](const AssetChangeInfo& ChangeInfo) { ReactToAssetChange(ChangeInfo); } })
484   Вызывает this->OnNumTablesChanged.Broadcast()
486   Цикл — for (int i = 0; i < CachedPreset->WaveTable.Num(); ++i)
488     Вызывает this->OnTableAltered.Broadcast(i)
492 Вызывает InitSynth()
```

<a id="sym-756152"></a>

## USynthComponentMonoWaveTable::SetSynthPreset::__anon5214d7330302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 481 · function

```
USynthComponentMonoWaveTable::SetSynthPreset::__anon5214d7330302(const AssetChangeInfo& ChangeInfo)
```

Лямбда AST · строки 481–481

```
481 Захват лямбды — [&]
481 Вызывает ReactToAssetChange(ChangeInfo)
```

<a id="sym-756153"></a>

## USynthComponentMonoWaveTable::SetLowPassFilterFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 496 · function

```
void USynthComponentMonoWaveTable::SetLowPassFilterFrequency(float InLowPassFilterFrequency)
```

AST · строки 496–503

```
498 Записывает в InLowPassFilterFrequency значение FMath::Max(InLowPassFilterFrequency, 5.0f)
499 Вызывает SynthCommand([this, InLowPassFilterFrequency] { Synth.SetLpfFreq(InLowPassFilterFrequency); })
```

<a id="sym-756154"></a>

## USynthComponentMonoWaveTable::SetLowPassFilterFrequency::__anon5214d7330402

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 500 · function

```
USynthComponentMonoWaveTable::SetLowPassFilterFrequency::__anon5214d7330402
```

Лямбда AST · строки 500–502

```
499 Захват лямбды — [this, InLowPassFilterFrequency]
501 Вызывает Synth.SetLpfFreq(InLowPassFilterFrequency)
```

<a id="sym-756155"></a>

## USynthComponentMonoWaveTable::SetLowPassFilterResonance

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 505 · function

```
void USynthComponentMonoWaveTable::SetLowPassFilterResonance(float InNewQ)
```

AST · строки 505–511

```
507 Вызывает SynthCommand([this, InNewQ] { Synth.SetLpfRes(InNewQ); })
```

<a id="sym-756156"></a>

## USynthComponentMonoWaveTable::SetLowPassFilterResonance::__anon5214d7330502

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 508 · function

```
USynthComponentMonoWaveTable::SetLowPassFilterResonance::__anon5214d7330502
```

Лямбда AST · строки 508–510

```
507 Захват лямбды — [this, InNewQ]
509 Вызывает Synth.SetLpfRes(InNewQ)
```

<a id="sym-756157"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 514 · function

```
void USynthComponentMonoWaveTable::SetAmpEnvelopeAttackTime(const float InAttackTimeMsec)
```

AST · строки 514–520

```
516 Вызывает SynthCommand([this, InAttackTimeMsec] { Synth.SetAmpEnvelopeAttackTime(InAttackTimeMsec); })
```

<a id="sym-756158"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeAttackTime::__anon5214d7330602

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 517 · function

```
USynthComponentMonoWaveTable::SetAmpEnvelopeAttackTime::__anon5214d7330602
```

Лямбда AST · строки 517–519

```
516 Захват лямбды — [this, InAttackTimeMsec]
518 Вызывает Synth.SetAmpEnvelopeAttackTime(InAttackTimeMsec)
```

<a id="sym-756159"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 522 · function

```
void USynthComponentMonoWaveTable::SetAmpEnvelopeDecayTime(const float InDecayTimeMsec)
```

AST · строки 522–528

```
524 Вызывает SynthCommand([this, InDecayTimeMsec] { Synth.SetAmpEnvelopeDecayTime(InDecayTimeMsec); })
```

<a id="sym-756160"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeDecayTime::__anon5214d7330702

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 525 · function

```
USynthComponentMonoWaveTable::SetAmpEnvelopeDecayTime::__anon5214d7330702
```

Лямбда AST · строки 525–527

```
524 Захват лямбды — [this, InDecayTimeMsec]
526 Вызывает Synth.SetAmpEnvelopeDecayTime(InDecayTimeMsec)
```

<a id="sym-756161"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 530 · function

```
void USynthComponentMonoWaveTable::SetAmpEnvelopeSustainGain(const float InSustainGain)
```

AST · строки 530–536

```
532 Вызывает SynthCommand([this, InSustainGain] { Synth.SetAmpEnvelopeSustainGain(InSustainGain); })
```

<a id="sym-756162"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeSustainGain::__anon5214d7330802

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 533 · function

```
USynthComponentMonoWaveTable::SetAmpEnvelopeSustainGain::__anon5214d7330802
```

Лямбда AST · строки 533–535

```
532 Захват лямбды — [this, InSustainGain]
534 Вызывает Synth.SetAmpEnvelopeSustainGain(InSustainGain)
```

<a id="sym-756163"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 538 · function

```
void USynthComponentMonoWaveTable::SetAmpEnvelopeReleaseTime(const float InReleaseTimeMsec)
```

AST · строки 538–544

```
540 Вызывает SynthCommand([this, InReleaseTimeMsec] { Synth.SetAmpEnvelopeReleaseTime(InReleaseTimeMsec); })
```

<a id="sym-756164"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeReleaseTime::__anon5214d7330902

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 541 · function

```
USynthComponentMonoWaveTable::SetAmpEnvelopeReleaseTime::__anon5214d7330902
```

Лямбда AST · строки 541–543

```
540 Захват лямбды — [this, InReleaseTimeMsec]
542 Вызывает Synth.SetAmpEnvelopeReleaseTime(InReleaseTimeMsec)
```

<a id="sym-756165"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 546 · function

```
void USynthComponentMonoWaveTable::SetAmpEnvelopeInvert(const bool bInInvert)
```

AST · строки 546–552

```
548 Вызывает SynthCommand([this, bInInvert] { Synth.SetAmpEnvelopeInvert(bInInvert); })
```

<a id="sym-756166"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeInvert::__anon5214d7330a02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 549 · function

```
USynthComponentMonoWaveTable::SetAmpEnvelopeInvert::__anon5214d7330a02
```

Лямбда AST · строки 549–551

```
548 Захват лямбды — [this, bInInvert]
550 Вызывает Synth.SetAmpEnvelopeInvert(bInInvert)
```

<a id="sym-756167"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 554 · function

```
void USynthComponentMonoWaveTable::SetAmpEnvelopeBiasInvert(const bool bInBiasInvert)
```

AST · строки 554–560

```
556 Вызывает SynthCommand([this, bInBiasInvert] { Synth.SetAmpEnvelopeBiasInvert(bInBiasInvert); })
```

<a id="sym-756168"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeBiasInvert::__anon5214d7330b02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 557 · function

```
USynthComponentMonoWaveTable::SetAmpEnvelopeBiasInvert::__anon5214d7330b02
```

Лямбда AST · строки 557–559

```
556 Захват лямбды — [this, bInBiasInvert]
558 Вызывает Synth.SetAmpEnvelopeBiasInvert(bInBiasInvert)
```

<a id="sym-756169"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 562 · function

```
void USynthComponentMonoWaveTable::SetAmpEnvelopeDepth(const float InDepth)
```

AST · строки 562–568

```
564 Вызывает SynthCommand([this, InDepth] { Synth.SetAmpEnvelopeDepth(InDepth); })
```

<a id="sym-756170"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeDepth::__anon5214d7330c02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 565 · function

```
USynthComponentMonoWaveTable::SetAmpEnvelopeDepth::__anon5214d7330c02
```

Лямбда AST · строки 565–567

```
564 Захват лямбды — [this, InDepth]
566 Вызывает Synth.SetAmpEnvelopeDepth(InDepth)
```

<a id="sym-756171"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeBiasDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 570 · function

```
void USynthComponentMonoWaveTable::SetAmpEnvelopeBiasDepth(const float InDepth)
```

AST · строки 570–576

```
572 Вызывает SynthCommand([this, InDepth] { Synth.SetAmpEnvelopeBiasDepth(InDepth); })
```

<a id="sym-756172"></a>

## USynthComponentMonoWaveTable::SetAmpEnvelopeBiasDepth::__anon5214d7330d02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 573 · function

```
USynthComponentMonoWaveTable::SetAmpEnvelopeBiasDepth::__anon5214d7330d02
```

Лямбда AST · строки 573–575

```
572 Захват лямбды — [this, InDepth]
574 Вызывает Synth.SetAmpEnvelopeBiasDepth(InDepth)
```

<a id="sym-756173"></a>

## USynthComponentMonoWaveTable::SetPosLfoFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 578 · function

```
void USynthComponentMonoWaveTable::SetPosLfoFrequency(const float InFrequency)
```

AST · строки 578–584

```
580 Вызывает SynthCommand([this, InFrequency]() { Synth.SetPosLFOFrequency(InFrequency); })
```

<a id="sym-756174"></a>

## USynthComponentMonoWaveTable::SetPosLfoFrequency::__anon5214d7330e02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 581 · function

```
USynthComponentMonoWaveTable::SetPosLfoFrequency::__anon5214d7330e02()
```

Лямбда AST · строки 581–583

```
580 Захват лямбды — [this, InFrequency]
582 Вызывает Synth.SetPosLFOFrequency(InFrequency)
```

<a id="sym-756175"></a>

## USynthComponentMonoWaveTable::SetPosLfoDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 586 · function

```
void USynthComponentMonoWaveTable::SetPosLfoDepth(const float InLfoDepth)
```

AST · строки 586–592

```
588 Вызывает SynthCommand([this, InLfoDepth]() { Synth.SetPosLFODepth(InLfoDepth); })
```

<a id="sym-756176"></a>

## USynthComponentMonoWaveTable::SetPosLfoDepth::__anon5214d7330f02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 589 · function

```
USynthComponentMonoWaveTable::SetPosLfoDepth::__anon5214d7330f02()
```

Лямбда AST · строки 589–591

```
588 Захват лямбды — [this, InLfoDepth]
590 Вызывает Synth.SetPosLFODepth(InLfoDepth)
```

<a id="sym-756177"></a>

## USynthComponentMonoWaveTable::SetPosLfoType

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 594 · function

```
void USynthComponentMonoWaveTable::SetPosLfoType(const ESynthLFOType InLfoType)
```

AST · строки 594–600

```
596 Вызывает SynthCommand([this, InLfoType] { Synth.SetPosLFOType((Audio::ELFO::Type)InLfoType); })
```

<a id="sym-756178"></a>

## USynthComponentMonoWaveTable::SetPosLfoType::__anon5214d7331002

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 597 · function

```
USynthComponentMonoWaveTable::SetPosLfoType::__anon5214d7331002
```

Лямбда AST · строки 597–599

```
596 Захват лямбды — [this, InLfoType]
598 Вызывает Synth.SetPosLFOType((Audio::ELFO::Type)InLfoType)
```

<a id="sym-756179"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 603 · function

```
void USynthComponentMonoWaveTable::SetFilterEnvelopeAttackTime(const float InAttackTimeMsec)
```

AST · строки 603–609

```
605 Вызывает SynthCommand([this, InAttackTimeMsec] { Synth.SetFilterEnvelopeAttackTime(InAttackTimeMsec); })
```

<a id="sym-756180"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeAttackTime::__anon5214d7331102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 606 · function

```
USynthComponentMonoWaveTable::SetFilterEnvelopeAttackTime::__anon5214d7331102
```

Лямбда AST · строки 606–608

```
605 Захват лямбды — [this, InAttackTimeMsec]
607 Вызывает Synth.SetFilterEnvelopeAttackTime(InAttackTimeMsec)
```

<a id="sym-756181"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopenDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 611 · function

```
void USynthComponentMonoWaveTable::SetFilterEnvelopenDecayTime(const float InDecayTimeMsec)
```

AST · строки 611–617

```
613 Вызывает SynthCommand([this, InDecayTimeMsec] { Synth.SetFilterEnvelopenDecayTime(InDecayTimeMsec); })
```

<a id="sym-756182"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopenDecayTime::__anon5214d7331202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 614 · function

```
USynthComponentMonoWaveTable::SetFilterEnvelopenDecayTime::__anon5214d7331202
```

Лямбда AST · строки 614–616

```
613 Захват лямбды — [this, InDecayTimeMsec]
615 Вызывает Synth.SetFilterEnvelopenDecayTime(InDecayTimeMsec)
```

<a id="sym-756183"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 619 · function

```
void USynthComponentMonoWaveTable::SetFilterEnvelopeSustainGain(const float InSustainGain)
```

AST · строки 619–625

```
621 Вызывает SynthCommand([this, InSustainGain] { Synth.SetFilterEnvelopeSustainGain(InSustainGain); })
```

<a id="sym-756184"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeSustainGain::__anon5214d7331302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 622 · function

```
USynthComponentMonoWaveTable::SetFilterEnvelopeSustainGain::__anon5214d7331302
```

Лямбда AST · строки 622–624

```
621 Захват лямбды — [this, InSustainGain]
623 Вызывает Synth.SetFilterEnvelopeSustainGain(InSustainGain)
```

<a id="sym-756185"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 627 · function

```
void USynthComponentMonoWaveTable::SetFilterEnvelopeReleaseTime(const float InReleaseTimeMsec)
```

AST · строки 627–633

```
629 Вызывает SynthCommand([this, InReleaseTimeMsec] { Synth.SetFilterEnvelopeReleaseTime(InReleaseTimeMsec); })
```

<a id="sym-756186"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeReleaseTime::__anon5214d7331402

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 630 · function

```
USynthComponentMonoWaveTable::SetFilterEnvelopeReleaseTime::__anon5214d7331402
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — [this, InReleaseTimeMsec]
631 Вызывает Synth.SetFilterEnvelopeReleaseTime(InReleaseTimeMsec)
```

<a id="sym-756187"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 635 · function

```
void USynthComponentMonoWaveTable::SetFilterEnvelopeInvert(const bool bInInvert)
```

AST · строки 635–641

```
637 Вызывает SynthCommand([this, bInInvert] { Synth.SetFilterEnvelopeInvert(bInInvert); })
```

<a id="sym-756188"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeInvert::__anon5214d7331502

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 638 · function

```
USynthComponentMonoWaveTable::SetFilterEnvelopeInvert::__anon5214d7331502
```

Лямбда AST · строки 638–640

```
637 Захват лямбды — [this, bInInvert]
639 Вызывает Synth.SetFilterEnvelopeInvert(bInInvert)
```

<a id="sym-756189"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 643 · function

```
void USynthComponentMonoWaveTable::SetFilterEnvelopeBiasInvert(const bool bInBiasInvert)
```

AST · строки 643–649

```
645 Вызывает SynthCommand([this, bInBiasInvert] { Synth.SetFilterEnvelopeBiasInvert(bInBiasInvert); })
```

<a id="sym-756190"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeBiasInvert::__anon5214d7331602

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 646 · function

```
USynthComponentMonoWaveTable::SetFilterEnvelopeBiasInvert::__anon5214d7331602
```

Лямбда AST · строки 646–648

```
645 Захват лямбды — [this, bInBiasInvert]
647 Вызывает Synth.SetFilterEnvelopeBiasInvert(bInBiasInvert)
```

<a id="sym-756191"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 651 · function

```
void USynthComponentMonoWaveTable::SetFilterEnvelopeDepth(const float InDepth)
```

AST · строки 651–657

```
653 Вызывает SynthCommand([this, InDepth] { Synth.SetFilterEnvelopeDepth(InDepth); })
```

<a id="sym-756192"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeDepth::__anon5214d7331702

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 654 · function

```
USynthComponentMonoWaveTable::SetFilterEnvelopeDepth::__anon5214d7331702
```

Лямбда AST · строки 654–656

```
653 Захват лямбды — [this, InDepth]
655 Вызывает Synth.SetFilterEnvelopeDepth(InDepth)
```

<a id="sym-756193"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeBiasDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 659 · function

```
void USynthComponentMonoWaveTable::SetFilterEnvelopeBiasDepth(const float InDepth)
```

AST · строки 659–665

```
661 Вызывает SynthCommand([this, InDepth] { Synth.SetFilterEnvelopeBiasDepth(InDepth); })
```

<a id="sym-756194"></a>

## USynthComponentMonoWaveTable::SetFilterEnvelopeBiasDepth::__anon5214d7331802

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 662 · function

```
USynthComponentMonoWaveTable::SetFilterEnvelopeBiasDepth::__anon5214d7331802
```

Лямбда AST · строки 662–664

```
661 Захват лямбды — [this, InDepth]
663 Вызывает Synth.SetFilterEnvelopeBiasDepth(InDepth)
```

<a id="sym-756195"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 668 · function

```
void USynthComponentMonoWaveTable::SetPositionEnvelopeAttackTime(const float InAttackTimeMsec)
```

AST · строки 668–674

```
670 Вызывает SynthCommand([this, InAttackTimeMsec] { Synth.SetPositionEnvelopeAttackTime(InAttackTimeMsec); })
```

<a id="sym-756196"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeAttackTime::__anon5214d7331902

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 671 · function

```
USynthComponentMonoWaveTable::SetPositionEnvelopeAttackTime::__anon5214d7331902
```

Лямбда AST · строки 671–673

```
670 Захват лямбды — [this, InAttackTimeMsec]
672 Вызывает Synth.SetPositionEnvelopeAttackTime(InAttackTimeMsec)
```

<a id="sym-756197"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 676 · function

```
void USynthComponentMonoWaveTable::SetPositionEnvelopeDecayTime(const float InDecayTimeMsec)
```

AST · строки 676–682

```
678 Вызывает SynthCommand([this, InDecayTimeMsec] { Synth.SetPositionEnvelopeDecayTime(InDecayTimeMsec); })
```

<a id="sym-756198"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeDecayTime::__anon5214d7331a02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 679 · function

```
USynthComponentMonoWaveTable::SetPositionEnvelopeDecayTime::__anon5214d7331a02
```

Лямбда AST · строки 679–681

```
678 Захват лямбды — [this, InDecayTimeMsec]
680 Вызывает Synth.SetPositionEnvelopeDecayTime(InDecayTimeMsec)
```

<a id="sym-756199"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 684 · function

```
void USynthComponentMonoWaveTable::SetPositionEnvelopeSustainGain(const float InSustainGain)
```

AST · строки 684–690

```
686 Вызывает SynthCommand([this, InSustainGain] { Synth.SetPositionEnvelopeSustainGain(InSustainGain); })
```

<a id="sym-756200"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeSustainGain::__anon5214d7331b02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 687 · function

```
USynthComponentMonoWaveTable::SetPositionEnvelopeSustainGain::__anon5214d7331b02
```

Лямбда AST · строки 687–689

```
686 Захват лямбды — [this, InSustainGain]
688 Вызывает Synth.SetPositionEnvelopeSustainGain(InSustainGain)
```

<a id="sym-756201"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 692 · function

```
void USynthComponentMonoWaveTable::SetPositionEnvelopeReleaseTime(const float InReleaseTimeMsec)
```

AST · строки 692–698

```
694 Вызывает SynthCommand([this, InReleaseTimeMsec] { Synth.SetPositionEnvelopeReleaseTime(InReleaseTimeMsec); })
```

<a id="sym-756202"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeReleaseTime::__anon5214d7331c02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 695 · function

```
USynthComponentMonoWaveTable::SetPositionEnvelopeReleaseTime::__anon5214d7331c02
```

Лямбда AST · строки 695–697

```
694 Захват лямбды — [this, InReleaseTimeMsec]
696 Вызывает Synth.SetPositionEnvelopeReleaseTime(InReleaseTimeMsec)
```

<a id="sym-756203"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 700 · function

```
void USynthComponentMonoWaveTable::SetPositionEnvelopeInvert(const bool bInInvert)
```

AST · строки 700–706

```
702 Вызывает SynthCommand([this, bInInvert] { Synth.SetPositionEnvelopeInvert(bInInvert); })
```

<a id="sym-756204"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeInvert::__anon5214d7331d02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 703 · function

```
USynthComponentMonoWaveTable::SetPositionEnvelopeInvert::__anon5214d7331d02
```

Лямбда AST · строки 703–705

```
702 Захват лямбды — [this, bInInvert]
704 Вызывает Synth.SetPositionEnvelopeInvert(bInInvert)
```

<a id="sym-756205"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 708 · function

```
void USynthComponentMonoWaveTable::SetPositionEnvelopeBiasInvert(const bool bInBiasInvert)
```

AST · строки 708–714

```
710 Вызывает SynthCommand([this, bInBiasInvert] { Synth.SetPositionEnvelopeBiasInvert(bInBiasInvert); })
```

<a id="sym-756206"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeBiasInvert::__anon5214d7331e02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 711 · function

```
USynthComponentMonoWaveTable::SetPositionEnvelopeBiasInvert::__anon5214d7331e02
```

Лямбда AST · строки 711–713

```
710 Захват лямбды — [this, bInBiasInvert]
712 Вызывает Synth.SetPositionEnvelopeBiasInvert(bInBiasInvert)
```

<a id="sym-756207"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 716 · function

```
void USynthComponentMonoWaveTable::SetPositionEnvelopeDepth(const float InDepth)
```

AST · строки 716–722

```
718 Вызывает SynthCommand([this, InDepth] { Synth.SetPositionEnvelopeDepth(InDepth); })
```

<a id="sym-756208"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeDepth::__anon5214d7331f02

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 719 · function

```
USynthComponentMonoWaveTable::SetPositionEnvelopeDepth::__anon5214d7331f02
```

Лямбда AST · строки 719–721

```
718 Захват лямбды — [this, InDepth]
720 Вызывает Synth.SetPositionEnvelopeDepth(InDepth)
```

<a id="sym-756209"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeBiasDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 724 · function

```
void USynthComponentMonoWaveTable::SetPositionEnvelopeBiasDepth(const float InDepth)
```

AST · строки 724–730

```
726 Вызывает SynthCommand([this, InDepth] { Synth.SetPositionEnvelopeBiasDepth(InDepth); })
```

<a id="sym-756210"></a>

## USynthComponentMonoWaveTable::SetPositionEnvelopeBiasDepth::__anon5214d7332002

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 727 · function

```
USynthComponentMonoWaveTable::SetPositionEnvelopeBiasDepth::__anon5214d7332002
```

Лямбда AST · строки 727–729

```
726 Захват лямбды — [this, InDepth]
728 Вызывает Synth.SetPositionEnvelopeBiasDepth(InDepth)
```

<a id="sym-756211"></a>

## USynthComponentMonoWaveTable::NoteOn

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 733 · function

```
void USynthComponentMonoWaveTable::NoteOn(const float InMidiNote,const float InVelocity)
```

AST · строки 733–742

```
735 Объявляет — const float NewFrequency = Audio::GetFrequencyFromMidi(InMidiNote);
736 Объявляет — const float NewGain = Audio::GetGainFromVelocity(InVelocity);
738 Вызывает SynthCommand([this, NewFrequency, NewGain] { Synth.NoteOn(NewFrequency, NewGain); })
```

<a id="sym-756212"></a>

## USynthComponentMonoWaveTable::NoteOn::__anon5214d7332102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 739 · function

```
USynthComponentMonoWaveTable::NoteOn::__anon5214d7332102
```

Лямбда AST · строки 739–741

```
738 Захват лямбды — [this, NewFrequency, NewGain]
740 Вызывает Synth.NoteOn(NewFrequency, NewGain)
```

<a id="sym-756213"></a>

## USynthComponentMonoWaveTable::NoteOff

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 744 · function

```
void USynthComponentMonoWaveTable::NoteOff(const float InMidiNote)
```

AST · строки 744–752

```
746 Объявляет — const float TargetFrequency = Audio::GetFrequencyFromMidi(InMidiNote);
748 Вызывает SynthCommand([this, TargetFrequency] { Synth.NoteOff(TargetFrequency); })
```

<a id="sym-756214"></a>

## USynthComponentMonoWaveTable::NoteOff::__anon5214d7332202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 749 · function

```
USynthComponentMonoWaveTable::NoteOff::__anon5214d7332202
```

Лямбда AST · строки 749–751

```
748 Захват лямбды — [this, TargetFrequency]
750 Вызывает Synth.NoteOff(TargetFrequency)
```

<a id="sym-756215"></a>

## USynthComponentMonoWaveTable::SetFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 754 · function

```
void USynthComponentMonoWaveTable::SetFrequency(const float InFrequencyHz)
```

AST · строки 754–760

```
756 Вызывает SynthCommand([this, InFrequencyHz]() { Synth.SetFrequency(InFrequencyHz); })
```

<a id="sym-756216"></a>

## USynthComponentMonoWaveTable::SetFrequency::__anon5214d7332302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 757 · function

```
USynthComponentMonoWaveTable::SetFrequency::__anon5214d7332302()
```

Лямбда AST · строки 757–759

```
756 Захват лямбды — [this, InFrequencyHz]
758 Вызывает Synth.SetFrequency(InFrequencyHz)
```

<a id="sym-756217"></a>

## USynthComponentMonoWaveTable::SetFrequencyPitchBend

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 762 · function

```
void USynthComponentMonoWaveTable::SetFrequencyPitchBend(const float FrequencyOffsetCents)
```

AST · строки 762–768

```
764 Вызывает SynthCommand([this, FrequencyOffsetCents] { Synth.SetFrequencyOffset(FrequencyOffsetCents); })
```

<a id="sym-756218"></a>

## USynthComponentMonoWaveTable::SetFrequencyPitchBend::__anon5214d7332402

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 765 · function

```
USynthComponentMonoWaveTable::SetFrequencyPitchBend::__anon5214d7332402
```

Лямбда AST · строки 765–767

```
764 Захват лямбды — [this, FrequencyOffsetCents]
766 Вызывает Synth.SetFrequencyOffset(FrequencyOffsetCents)
```

<a id="sym-756219"></a>

## USynthComponentMonoWaveTable::SetFrequencyWithMidiNote

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 770 · function

```
void USynthComponentMonoWaveTable::SetFrequencyWithMidiNote(const float InMidiNote)
```

AST · строки 770–773

```
772 Вызывает SetFrequency(Audio::GetFrequencyFromMidi(InMidiNote))
```

<a id="sym-756220"></a>

## USynthComponentMonoWaveTable::SetWaveTablePosition

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 775 · function

```
void USynthComponentMonoWaveTable::SetWaveTablePosition(float InPosition)
```

AST · строки 775–781

```
777 Вызывает SynthCommand([this, InPosition]() { Synth.SetPosition(InPosition); })
```

<a id="sym-756221"></a>

## USynthComponentMonoWaveTable::SetWaveTablePosition::__anon5214d7332502

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 778 · function

```
USynthComponentMonoWaveTable::SetWaveTablePosition::__anon5214d7332502()
```

Лямбда AST · строки 778–780

```
777 Захват лямбды — [this, InPosition]
779 Вызывает Synth.SetPosition(InPosition)
```

<a id="sym-756222"></a>

## USynthComponentMonoWaveTable::SetCurveValue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 783 · function

```
bool USynthComponentMonoWaveTable::SetCurveValue(int32 TableIndex,int32 KeyframeIndex,const float NewValue)
```

AST · строки 783–813

```
786 Если (!CachedPreset)
788   Вызывает UE_LOGF(LogSynthesis, Warning, "Trying to edit a Wave Table curve value when there is no Wave Table Preset Asset, returning false")
789   Возвращает false
791 Иначе
791   Если (TableIndex >= CachedPreset->WaveTable.Num())
793     Вызывает UE_LOGF(LogSynthesis, Warning, "Table index: %i is out of bounds! (Number of Curves: %i), returning false" , TableIndex, CachedPreset->WaveTable.Num())
795     Возвращает false
797   Иначе
797     Если (KeyframeIndex >= CachedPreset->WaveTable[TableIndex].EditorCurveData.GetNumKeys())
799       Вызывает UE_LOGF(LogSynthesis, Warning, "Frame index: %i is out of bounds (Number of KeyFrames: %i), returning false" , KeyframeIndex, CachedPreset->WaveTable[TableIndex].EditorCurveData.GetNumKeys())
801       Возвращает false
805 Объявляет — TArray<FRuntimeFloatCurve>& Table = CachedPreset->WaveTable;
807 Объявляет — auto KeyIterator = Table[TableIndex].EditorCurveData.GetKeyHandleIterator();
809 Вызывает Table[TableIndex].EditorCurveData.SetKeyValue(*(KeyIterator + KeyframeIndex), NewValue)
810 Вызывает CachedPreset->EditChangeInternal()
812 Возвращает true
```

<a id="sym-756223"></a>

## USynthComponentMonoWaveTable::SetCurveInterpolationType

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 815 · function

```
bool USynthComponentMonoWaveTable::SetCurveInterpolationType(CurveInterpolationType InterpolationType,int32 TableIndex)
```

AST · строки 815–869

```
818 Если (!CachedPreset)
820   Вызывает UE_LOGF(LogSynthesis, Warning, "Trying to edit a Wave Table interpolation type when there is no Wave Table Preset Asset, returning false")
821   Возвращает false
823 Иначе
823   Если (TableIndex >= CachedPreset->WaveTable.Num())
825     Вызывает UE_LOGF(LogSynthesis, Warning, "Table index: %i is out of bounds! (Number of Curves: %i), returning false" , TableIndex, CachedPreset->WaveTable.Num())
827     Возвращает false
830 Объявляет — FRichCurve& TableData = CachedPreset->WaveTable[TableIndex].EditorCurveData;
831 Объявляет — auto KeyHandleIter = TableData.GetKeyHandleIterator();
833 Объявляет — ERichCurveInterpMode NewInterpMode;
834 Объявляет — ERichCurveTangentMode NewTangentMode;
836 Выбор ветви — switch (InterpolationType)
838   Ветка CurveInterpolationType::AUTOINTERP
839     Записывает в NewInterpMode значение ERichCurveInterpMode::RCIM_Cubic
840     Записывает в NewTangentMode значение ERichCurveTangentMode::RCTM_Auto
841     Выходит из ближайшего цикла или switch — break;
843   Ветка CurveInterpolationType::LINEAR
844     Записывает в NewInterpMode значение ERichCurveInterpMode::RCIM_Linear
845     Записывает в NewTangentMode значение ERichCurveTangentMode::RCTM_Auto
846     Выходит из ближайшего цикла или switch — break;
848   Ветка CurveInterpolationType::CONSTANT
849     Записывает в NewInterpMode значение ERichCurveInterpMode::RCIM_Constant
850     Записывает в NewTangentMode значение ERichCurveTangentMode::RCTM_Auto
851     Выходит из ближайшего цикла или switch — break;
853   Ветка default
854     Записывает в NewInterpMode значение ERichCurveInterpMode::RCIM_Linear
855     Записывает в NewTangentMode значение ERichCurveTangentMode::RCTM_Auto
859 Цикл — for (int i = 0; i < TableData.GetNumKeys(); ++i)
861   Вызывает TableData.SetKeyInterpMode(*KeyHandleIter, NewInterpMode)
862   Вызывает TableData.SetKeyTangentMode(*KeyHandleIter, NewTangentMode)
863   Операция — ++KeyHandleIter
866 Вызывает CachedPreset->EditChangeInternal()
868 Возвращает true
```

<a id="sym-756224"></a>

## USynthComponentMonoWaveTable::SetCurveTangent

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 871 · function

```
bool USynthComponentMonoWaveTable::SetCurveTangent(int32 TableIndex,float InNewTangent)
```

AST · строки 871–906

```
874 Если (!CachedPreset)
876   Вызывает UE_LOGF(LogSynthesis, Warning, "Trying to edit a Wave Table curve tangent value when there is no Wave Table Preset Asset, returning false")
877   Возвращает false
879 Иначе
879   Если (TableIndex >= CachedPreset->WaveTable.Num())
881     Вызывает UE_LOGF(LogSynthesis, Warning, "Table index: %i is out of bounds! (Number of Curves: %i), returning false" , TableIndex, CachedPreset->WaveTable.Num())
883     Возвращает false
887 Объявляет — FRichCurve& TableData = CachedPreset->WaveTable[TableIndex].EditorCurveData;
888 Объявляет — auto KeyHandleIter = TableData.GetKeyHandleIterator();
890 Цикл — for (int i = 0; i < TableData.GetNumKeys(); ++i)
892   Вызывает TableData.SetKeyInterpMode(*KeyHandleIter, ERichCurveInterpMode::RCIM_Cubic)
893   Вызывает TableData.SetKeyTangentMode(*KeyHandleIter, ERichCurveTangentMode::RCTM_Auto)
894   Операция — ++KeyHandleIter
897 Если (CachedPreset->CurveBiDirTangents.Num() < CachedPreset->WaveTable.Num())
899   Вызывает CachedPreset->CurveBiDirTangents.AddUninitialized(CachedPreset->WaveTable.Num() - CachedPreset->CurveBiDirTangents.Num())
902 Записывает в CachedPreset->CurveBiDirTangents[TableIndex] значение InNewTangent
903 Вызывает CachedPreset->EditChangeInternal()
905 Возвращает true
```

<a id="sym-756225"></a>

## USynthComponentMonoWaveTable::GetCurveTangent

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 937 · function

```
float USynthComponentMonoWaveTable::GetCurveTangent(int32 TableIndex)
```

AST · строки 937–955

```
940 Если (!CachedPreset)
943   Вызывает UE_LOGF(LogSynthesis, Warning, "Trying to get Wave Table Tangent values when there is no Wave Table Curve Asset, returning 0.0")
944   Возвращает 0.0f
946 Иначе
946   Если (CachedPreset->WaveTable.Num() <= TableIndex || CachedPreset->CurveBiDirTangents.Num() <= TableIndex || TableIndex <= -1.0f)
949     Вызывает UE_LOGF(LogSynthesis, Warning, "Table index: %i is out of bounds! (Number of Curves: %i), returning 0.0" , TableIndex, CachedPreset->WaveTable.Num())
951     Возвращает 0.0f
954 Возвращает CachedPreset->CurveBiDirTangents[TableIndex]
```

<a id="sym-756226"></a>

## USynthComponentMonoWaveTable::SetSustainPedalState

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 957 · function

```
void USynthComponentMonoWaveTable::SetSustainPedalState(bool InSustainPedalState)
```

AST · строки 957–963

```
959 Вызывает SynthCommand([this, InSustainPedalState]() { Synth.SetSustainPedalPressed(InSustainPedalState); })
```

<a id="sym-756227"></a>

## USynthComponentMonoWaveTable::SetSustainPedalState::__anon5214d7332602

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 960 · function

```
USynthComponentMonoWaveTable::SetSustainPedalState::__anon5214d7332602()
```

Лямбда AST · строки 960–962

```
959 Захват лямбды — [this, InSustainPedalState]
961 Вызывает Synth.SetSustainPedalPressed(InSustainPedalState)
```

<a id="sym-756228"></a>

## USynthComponentMonoWaveTable::GetKeyFrameValuesForTable

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 965 · function

```
TArray<float> USynthComponentMonoWaveTable::GetKeyFrameValuesForTable(float TableIndex) const
```

AST · строки 965–1012

```
967 Объявляет — TArray<float> Values;
968 Вызывает Values.Reset()
971 Если (!CachedPreset)
974   Вызывает UE_LOGF(LogSynthesis, Warning, "Trying to get Wave Table curve values when there is no Wave Table Curve Asset, returning empty TArray")
975   Возвращает Values
977 Иначе
977   Если (CachedPreset->WaveTable.Num() <= TableIndex || TableIndex < 0.0f)
980     Вызывает UE_LOGF(LogSynthesis, Warning, "Table index: %f is out of bounds! (Number of Curves: %i), returning empty TArray" , TableIndex, CachedPreset->WaveTable.Num())
982     Возвращает Values
986 Объявляет — TArray<FRuntimeFloatCurve>& Table = CachedPreset->WaveTable;
987 Объявляет — int32 WholeIndex = FMath::FloorToInt(TableIndex);
988 Объявляет — int32 NextIndex = WholeIndex + 1;
990 Если (NextIndex == Table.Num())
992   Записывает в NextIndex значение 0
995 Объявляет — auto KeyIteratorA = Table[WholeIndex].EditorCurveData.GetKeyHandleIterator();
996 Объявляет — auto KeyIteratorB = Table[NextIndex].EditorCurveData.GetKeyHandleIterator();
998 Объявляет — const float Alpha = FMath::Fmod(TableIndex, 1.0f);
1000 Объявляет — int32 NumKeys = Table[0].EditorCurveData.GetNumKeys();
1001 Вызывает Values.Reserve(NumKeys)
1003 Цикл — for (int32 i = 0; i < NumKeys; ++i)
1005   Объявляет — const float ValueA = Table[WholeIndex].EditorCurveData.GetKeyValue(*(KeyIteratorA + i));
1006   Объявляет — const float ValueB = Table[NextIndex].EditorCurveData.GetKeyValue(*(KeyIteratorB + i));
1008   Вызывает Values.Add(FMath::Lerp(ValueA, ValueB, Alpha))
1011 Возвращает Values
```

<a id="sym-756229"></a>

## USynthComponentMonoWaveTable::ResetCurve

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 1014 · function

```
void USynthComponentMonoWaveTable::ResetCurve(int32 Index)
```

AST · строки 1014–1023

```
1016 Если (!CachedPreset)
1018   Завершает вызов без значения
1021 Вызывает check(Index < CachedPreset->WaveTable.Num())
1022 Записывает в CachedPreset->WaveTable[Index] значение CachedPreset->DefaultCurve
```

<a id="sym-756230"></a>

## USynthComponentMonoWaveTable::InitSynth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 1025 · function

```
void USynthComponentMonoWaveTable::InitSynth()
```

AST · строки 1025–1040

```
1027 Если (!CachedPreset)
1029   Завершает вызов без значения
1032 Объявляет — const int32 NumTableEntries = GetNumTableEntries();
1034 Вызывает SynthCommand([this, NumTableEntries]() { Synth.Init(SampleRate, NumTableEntries, CachedPreset->WaveTableResolution); })
1039 Вызывает RefreshAllWaveTables()
```

<a id="sym-756231"></a>

## USynthComponentMonoWaveTable::InitSynth::__anon5214d7332702

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 1035 · function

```
USynthComponentMonoWaveTable::InitSynth::__anon5214d7332702()
```

Лямбда AST · строки 1035–1037

```
1034 Захват лямбды — [this, NumTableEntries]
1036 Вызывает Synth.Init(SampleRate, NumTableEntries, CachedPreset->WaveTableResolution)
```

<a id="sym-756232"></a>

## USynthComponentMonoWaveTable::ReactToAssetChange

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 1042 · function

```
void USynthComponentMonoWaveTable::ReactToAssetChange(const AssetChangeInfo & ChangeInfo)
```

AST · строки 1042–1057

```
1046 Вызывает check(CachedPreset)
1048 Если (ChangeInfo.bNeedsFullRebuild)
1050   Вызывает InitSynth()
1052 Иначе
1052   Если (ChangeInfo.CurveThatWasAltered != -1)
1054     Вызывает this->OnTableAltered.Broadcast(ChangeInfo.CurveThatWasAltered)
1055     Вызывает RefreshWaveTable(ChangeInfo.CurveThatWasAltered)
```

<a id="sym-756233"></a>

## USynthComponentMonoWaveTable::PostEditChangeChainProperty

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 1060 · function

```
void USynthComponentMonoWaveTable::PostEditChangeChainProperty(FPropertyChangedChainEvent & Event)
```

Передаёт управление SetSynthPreset с аргументами CurrentPreset. Сам вызов записан как отдельная инструкция.

AST · строки 1060–1063

```
1062 Вызывает SetSynthPreset(CurrentPreset)
```

<a id="sym-756234"></a>

## USynthComponentMonoWaveTable::GetNumTableEntries

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentMonoWaveTable.cpp, строка 1066 · function

```
int32 USynthComponentMonoWaveTable::GetNumTableEntries()
```

AST · строки 1066–1074

```
1068 Если (!CachedPreset)
1070   Возвращает 0
1073 Возвращает CachedPreset->WaveTable.Num()
```

<a id="sym-756235"></a>

## FToneGenerator::FToneGenerator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentToneGenerator.cpp, строка 16 · function

```
FToneGenerator::FToneGenerator(int32 InSampleRate,int32 InNumChannels,int32 InFrequency,float InVolume,const Audio::FAudioBufferDistanceAttenuationSettings & InAttenuationSettings)
```

AST · строки 16–22

```
17 Инициализирует — : NumChannels(InNumChannels)
19 Вызывает SineOsc.Init(InSampleRate, InFrequency, InVolume)
21 Записывает в DistanceAttenuationSettings значение InAttenuationSettings
```

<a id="sym-756236"></a>

## FToneGenerator::SetDistance

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentToneGenerator.cpp, строка 24 · function

```
void FToneGenerator::SetDistance(float InCurrentDistance)
```

AST · строки 24–30

```
26 Вызывает SynthCommand([this, InCurrentDistance]() { CurrentDistance = InCurrentDistance; })
```

<a id="sym-756237"></a>

## FToneGenerator::SetDistance::__anonc097347c0102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentToneGenerator.cpp, строка 27 · function

```
FToneGenerator::SetDistance::__anonc097347c0102()
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — [this, InCurrentDistance]
28 Записывает в CurrentDistance значение InCurrentDistance
```

<a id="sym-756238"></a>

## FToneGenerator::SetFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentToneGenerator.cpp, строка 32 · function

```
void FToneGenerator::SetFrequency(float InFrequency)
```

AST · строки 32–38

```
34 Вызывает SynthCommand([this, InFrequency]() { SineOsc.SetFrequency(InFrequency); })
```

<a id="sym-756239"></a>

## FToneGenerator::SetFrequency::__anonc097347c0202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentToneGenerator.cpp, строка 35 · function

```
FToneGenerator::SetFrequency::__anonc097347c0202()
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [this, InFrequency]
36 Вызывает SineOsc.SetFrequency(InFrequency)
```

<a id="sym-756240"></a>

## FToneGenerator::SetVolume

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentToneGenerator.cpp, строка 40 · function

```
void FToneGenerator::SetVolume(float InVolume)
```

AST · строки 40–46

```
42 Вызывает SynthCommand([this, InVolume]() { SineOsc.SetScale(InVolume); })
```

<a id="sym-756241"></a>

## FToneGenerator::SetVolume::__anonc097347c0302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentToneGenerator.cpp, строка 43 · function

```
FToneGenerator::SetVolume::__anonc097347c0302()
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [this, InVolume]
44 Вызывает SineOsc.SetScale(InVolume)
```

<a id="sym-756242"></a>

## FToneGenerator::OnGenerateAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentToneGenerator.cpp, строка 48 · function

```
int32 FToneGenerator::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

AST · строки 48–91

```
50 Вызывает check(NumChannels != 0)
52 Объявляет — int32 NumFrames = NumSamples / NumChannels;
53 Объявляет — int32 SampleIndex = 0;
55 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
57   Объявляет — float Sample = SineOsc.ProcessAudio() * 0.5f;
58   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
60     Записывает в OutAudio[SampleIndex++] значение Sample
64 Ветка препроцессора — #if SYNTH_COMP_ENABLE_DIST_ATTENUATION
65   Ветка препроцессора — #if TEST_INT16_ATTENUATION
68     Объявляет — TArray<int16> AudioBuffer;
69     Вызывает AudioBuffer.AddUninitialized(NumSamples)
70     Цикл — for ( SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
72       Записывает в AudioBuffer[SampleIndex] значение (int16)(OutAudio[SampleIndex] * 32768.0f)
75     Объявляет — TArrayView<int16> AudioBufferView = MakeArrayView(AudioBuffer);
76     Вызывает Audio::DistanceAttenuationProcessAudio(AudioBufferView, NumChannels, CurrentDistance, DistanceAttenuationSettings, CurrentAttenuation)
79     Цикл — for (SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
81       Записывает в OutAudio[SampleIndex] значение (float)AudioBuffer[SampleIndex] / 32768.0f
83     Ветка препроцессора — #else
84       Объявляет — TArrayView<float> AudioBufferView = MakeArrayView(OutAudio, NumFrames * NumChannels);
86       Вызывает Audio::DistanceAttenuationProcessAudio(AudioBufferView, NumChannels, CurrentDistance, DistanceAttenuationSettings, CurrentAttenuation)
90 Возвращает NumSamples
```

<a id="sym-756243"></a>

## USynthComponentToneGenerator::USynthComponentToneGenerator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentToneGenerator.cpp, строка 93 · function

```
USynthComponentToneGenerator::USynthComponentToneGenerator(const FObjectInitializer & ObjInitializer)
```

AST · строки 93–104

```
94 Инициализирует — : Super(ObjInitializer)
96 Записывает в Frequency значение 440.0f
97 Записывает в Volume значение 0.5f
98 Записывает в NumChannels значение 1
100 Записывает в PrimaryComponentTick.bCanEverTick значение true
101 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
102 Записывает в PrimaryComponentTick.TickGroup значение TG_DuringPhysics
103 Записывает в bTickInEditor значение true
```

<a id="sym-756244"></a>

## USynthComponentToneGenerator::~USynthComponentToneGenerator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentToneGenerator.cpp, строка 106 · function

```
USynthComponentToneGenerator::~USynthComponentToneGenerator()
```

AST · строки 106–108

```
107 Пустое тело функции.
```

<a id="sym-756245"></a>

## USynthComponentToneGenerator::SetFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentToneGenerator.cpp, строка 110 · function

```
void USynthComponentToneGenerator::SetFrequency(float InFrequency)
```

AST · строки 110–118

```
112 Записывает в Frequency значение InFrequency
113 Если (ToneGenerator.IsValid())
115   Объявляет — FToneGenerator* ToneGen = static_cast<FToneGenerator*>(ToneGenerator.Get());
116   Вызывает ToneGen->SetFrequency(InFrequency)
```

<a id="sym-756246"></a>

## USynthComponentToneGenerator::SetVolume

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentToneGenerator.cpp, строка 120 · function

```
void USynthComponentToneGenerator::SetVolume(float InVolume)
```

AST · строки 120–128

```
122 Записывает в Volume значение InVolume
123 Если (ToneGenerator.IsValid())
125   Объявляет — FToneGenerator* ToneGen = static_cast<FToneGenerator*>(ToneGenerator.Get());
126   Вызывает ToneGen->SetVolume(InVolume)
```

<a id="sym-756247"></a>

## USynthComponentToneGenerator::TickComponent

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentToneGenerator.cpp, строка 130 · function

```
void USynthComponentToneGenerator::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 130–144

```
132 Если (ToneGenerator.IsValid())
134   Объявляет — FToneGenerator* ToneGen = static_cast<FToneGenerator*>(ToneGenerator.Get());
136   Объявляет — FVector Location = GetComponentLocation();
137   Объявляет — FAudioDevice* AudioDevice = GetAudioDevice();
138   Если (AudioDevice)
140     Объявляет — float Distance = AudioDevice->GetDistanceToNearestListener(Location);
141     Вызывает ToneGen->SetDistance(Distance)
```

<a id="sym-756248"></a>

## USynthComponentToneGenerator::CreateSoundGenerator

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentToneGenerator.cpp, строка 147 · function

```
ISoundGeneratorPtr USynthComponentToneGenerator::CreateSoundGenerator(const FSoundGeneratorInitParams & InParams)
```

AST · строки 147–182

```
149 Записывает в DistanceAttenuationSettings.DistanceRange значение DistanceRange
150 Записывает в DistanceAttenuationSettings.AttenuationDbAtMaxRange значение AttenuationDbAtMaxRange
154 Объявляет — FRichCurve* RichCurve = DistanceAttenuationCurve.GetRichCurve();
156 Если (RichCurve->HasAnyData())
158   Объявляет — constexpr int32 NumPoints = 10;
159   Объявляет — const float DomainDelta = 1.0f / NumPoints;
161   Объявляет — float CurrentDomain = 0.0f;
163   Объявляет — TArray<FVector2D> Points;
164   Вызывает Points.AddUninitialized(NumPoints + 1)
165   Цикл — for (int32 i = 0; i < NumPoints + 1; ++i)
167     Объявляет — float Value = RichCurve->Eval(CurrentDomain);
168     Обновляет CurrentDomain операцией += с DomainDelta
169     Записывает в Points[i] значение { CurrentDomain, Value }
172   Вызывает DistanceAttenuationSettings.AttenuationCurve.SetCurvePoints(MoveTemp(Points))
175 Записывает в PrimaryComponentTick.bCanEverTick значение true
177 Вызывает SetComponentTickEnabled(true)
178 Вызывает RegisterComponent()
179 Вызывает Activate()
181 Возвращает ToneGenerator = ISoundGeneratorPtr(new FToneGenerator(InParams.SampleRate, InParams.NumChannels, Frequency, Volume, DistanceAttenuationSettings))
```

<a id="sym-756249"></a>

## USynthSamplePlayer::USynthSamplePlayer

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 7 · function

```
USynthSamplePlayer::USynthSamplePlayer(const FObjectInitializer & ObjInitializer)
```

AST · строки 7–15

```
8 Инициализирует — : Super(ObjInitializer) , SoundWave(nullptr) , SampleDurationSec(0.0f) , SamplePlaybackProgressSec(0.0f) , bIsLoaded(false)
14 Записывает в PrimaryComponentTick.bCanEverTick значение true
```

<a id="sym-756250"></a>

## USynthSamplePlayer::~USynthSamplePlayer

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 17 · function

```
USynthSamplePlayer::~USynthSamplePlayer()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-756251"></a>

## USynthSamplePlayer::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 21 · function

```
bool USynthSamplePlayer::Init(int32 & SampleRate)
```

AST · строки 21–33

```
23 Записывает в NumChannels значение 2
25 Вызывает SampleBufferReader.Init(SampleRate)
27 Если (SoundWave != nullptr)
29   Вызывает LoadSoundWaveInternal()
32 Возвращает true
```

<a id="sym-756252"></a>

## USynthSamplePlayer::SetPitch

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 35 · function

```
void USynthSamplePlayer::SetPitch(float InPitch,float InTimeSec)
```

AST · строки 35–41

```
37 Вызывает SynthCommand([this, InPitch, InTimeSec]() { SampleBufferReader.SetPitch(InPitch, InTimeSec); })
```

<a id="sym-756253"></a>

## USynthSamplePlayer::SetPitch::__anond7a4539a0102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 38 · function

```
USynthSamplePlayer::SetPitch::__anond7a4539a0102()
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [this, InPitch, InTimeSec]
39 Вызывает SampleBufferReader.SetPitch(InPitch, InTimeSec)
```

<a id="sym-756254"></a>

## USynthSamplePlayer::SeekToTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 43 · function

```
void USynthSamplePlayer::SeekToTime(float InTimeSecs,ESamplePlayerSeekType InSeekType,bool bWrap)
```

AST · строки 43–66

```
45 Объявляет — Audio::ESeekType::Type SeekType;
46 Выбор ветви — switch (InSeekType)
48   Ветка default
49   Ветка ESamplePlayerSeekType::FromBeginning
50     Записывает в SeekType значение Audio::ESeekType::FromBeginning
51     Выходит из ближайшего цикла или switch — break;
53   Ветка ESamplePlayerSeekType::FromCurrentPosition
54     Записывает в SeekType значение Audio::ESeekType::FromCurrentPosition
55     Выходит из ближайшего цикла или switch — break;
57   Ветка ESamplePlayerSeekType::FromEnd
58     Записывает в SeekType значение Audio::ESeekType::FromEnd
59     Выходит из ближайшего цикла или switch — break;
62 Вызывает SynthCommand([this, InTimeSecs, SeekType, bWrap]() { SampleBufferReader.SeekTime(InTimeSecs, SeekType, bWrap); })
```

<a id="sym-756255"></a>

## USynthSamplePlayer::SeekToTime::__anond7a4539a0202

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 63 · function

```
USynthSamplePlayer::SeekToTime::__anond7a4539a0202()
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [this, InTimeSecs, SeekType, bWrap]
64 Вызывает SampleBufferReader.SeekTime(InTimeSecs, SeekType, bWrap)
```

<a id="sym-756256"></a>

## USynthSamplePlayer::SetScrubMode

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 68 · function

```
void USynthSamplePlayer::SetScrubMode(bool bScrubMode)
```

AST · строки 68–74

```
70 Вызывает SynthCommand([this, bScrubMode]() { SampleBufferReader.SetScrubMode(bScrubMode); })
```

<a id="sym-756257"></a>

## USynthSamplePlayer::SetScrubMode::__anond7a4539a0302

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 71 · function

```
USynthSamplePlayer::SetScrubMode::__anond7a4539a0302()
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [this, bScrubMode]
72 Вызывает SampleBufferReader.SetScrubMode(bScrubMode)
```

<a id="sym-756258"></a>

## USynthSamplePlayer::SetScrubTimeWidth

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 76 · function

```
void USynthSamplePlayer::SetScrubTimeWidth(float InScrubTimeWidthSec)
```

AST · строки 76–82

```
78 Вызывает SynthCommand([this, InScrubTimeWidthSec]() { SampleBufferReader.SetScrubTimeWidth(InScrubTimeWidthSec); })
```

<a id="sym-756259"></a>

## USynthSamplePlayer::SetScrubTimeWidth::__anond7a4539a0402

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 79 · function

```
USynthSamplePlayer::SetScrubTimeWidth::__anond7a4539a0402()
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [this, InScrubTimeWidthSec]
80 Вызывает SampleBufferReader.SetScrubTimeWidth(InScrubTimeWidthSec)
```

<a id="sym-756260"></a>

## USynthSamplePlayer::GetSampleDuration

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 84 · function

```
float USynthSamplePlayer::GetSampleDuration() const
```

AST · строки 84–87

```
86 Возвращает SampleDurationSec
```

<a id="sym-756261"></a>

## USynthSamplePlayer::IsLoaded

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 89 · function

```
bool USynthSamplePlayer::IsLoaded() const
```

AST · строки 89–92

```
91 Возвращает bIsLoaded
```

<a id="sym-756262"></a>

## USynthSamplePlayer::GetCurrentPlaybackProgressTime

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 94 · function

```
float USynthSamplePlayer::GetCurrentPlaybackProgressTime() const
```

AST · строки 94–97

```
96 Возвращает SamplePlaybackProgressSec
```

<a id="sym-756263"></a>

## USynthSamplePlayer::GetCurrentPlaybackProgressPercent

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 99 · function

```
float USynthSamplePlayer::GetCurrentPlaybackProgressPercent() const
```

AST · строки 99–106

```
101 Если (SampleDurationSec > 0.0f)
103   Возвращает SamplePlaybackProgressSec / SampleDurationSec
105 Возвращает 0.0f
```

<a id="sym-756264"></a>

## USynthSamplePlayer::LoadSoundWaveInternal

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 108 · function

```
void USynthSamplePlayer::LoadSoundWaveInternal()
```

AST · строки 108–133

```
110 Записывает в bIsLoaded значение false
112 Если (SoundWave)
114   Объявляет — TFunction<void(const USoundWave * OutSoundWave, const Audio::FSampleBuffer & OutSampleBuffer)> OnLoaded = [this](const USoundWave * OutSoundWave, const Audio::FSampleBuffer & OutSampleBuffer) { if (OutSoundWave == SoundWave) { OnSampleLoaded.Broadcast(); SynthCommand([this, OutSampleBuffer]() { SampleBuffer = OutSampleBuffer; SampleBufferReader.ClearBuffer(); }); bIsLoaded = true; } };
131   Вызывает SoundWaveLoader.LoadSoundWave(SoundWave, MoveTemp(OnLoaded), true)
```

<a id="sym-756265"></a>

## USynthSamplePlayer::LoadSoundWaveInternal::__anond7a4539a0502

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 116 · function

```
USynthSamplePlayer::LoadSoundWaveInternal::__anond7a4539a0502(const USoundWave * OutSoundWave, const Audio::FSampleBuffer & OutSampleBuffer)
```

Лямбда AST · строки 116–129

```
115 Захват лямбды — [this]
117 Если (OutSoundWave == SoundWave)
119   Вызывает OnSampleLoaded.Broadcast()
121   Вызывает SynthCommand([this, OutSampleBuffer]() { SampleBuffer = OutSampleBuffer; SampleBufferReader.ClearBuffer(); })
127   Записывает в bIsLoaded значение true
```

<a id="sym-756266"></a>

## USynthSamplePlayer::LoadSoundWaveInternal::__anond7a4539a0502::__anond7a4539a0602

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 122 · function

```
USynthSamplePlayer::LoadSoundWaveInternal::__anond7a4539a0502::__anond7a4539a0602()
```

Лямбда AST · строки 122–125

```
121 Захват лямбды — [this, OutSampleBuffer]
123 Записывает в SampleBuffer значение OutSampleBuffer
124 Вызывает SampleBufferReader.ClearBuffer()
```

<a id="sym-756267"></a>

## USynthSamplePlayer::SetSoundWave

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 135 · function

```
void USynthSamplePlayer::SetSoundWave(USoundWave * InSoundWave)
```

AST · строки 135–142

```
137 Если (SoundWave != InSoundWave)
139   Записывает в SoundWave значение InSoundWave
140   Вызывает LoadSoundWaveInternal()
```

<a id="sym-756268"></a>

## USynthSamplePlayer::OnRegister

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 144 · function

```
void USynthSamplePlayer::OnRegister()
```

AST · строки 144–150

```
146 Вызывает Super::OnRegister()
148 Вызывает SetComponentTickEnabled(true)
149 Вызывает RegisterComponent()
```

<a id="sym-756269"></a>

## USynthSamplePlayer::OnUnregister

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 152 · function

```
void USynthSamplePlayer::OnUnregister()
```

Передаёт управление Super::OnUnregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает Super::OnUnregister()
```

<a id="sym-756270"></a>

## USynthSamplePlayer::TickComponent

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 157 · function

```
void USynthSamplePlayer::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 157–164

```
159 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
161 Вызывает SoundWaveLoader.Update()
163 Вызывает OnSamplePlaybackProgress.Broadcast(GetCurrentPlaybackProgressTime(), GetCurrentPlaybackProgressPercent())
```

<a id="sym-756271"></a>

## USynthSamplePlayer::OnGenerateAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthComponentWaveTable.cpp, строка 166 · function

```
int32 USynthSamplePlayer::OnGenerateAudio(float * OutAudio,int32 NumSamples)
```

AST · строки 166–190

```
168 Если (SampleBuffer.GetData() && !SampleBufferReader.HasBuffer())
170   Объявляет — const int16* BufferData = SampleBuffer.GetData();
171   Объявляет — const int32 BufferNumSamples = SampleBuffer.GetNumSamples();
172   Объявляет — const int32 BufferNumChannels = SampleBuffer.GetNumChannels();
173   Объявляет — const int32 BufferSampleRate = SampleBuffer.GetSampleRate();
175   Вызывает SampleBufferReader.SetBuffer(BufferData, BufferNumSamples, BufferNumChannels, BufferSampleRate)
176   Записывает в SampleDurationSec значение BufferNumSamples / (BufferSampleRate * BufferNumChannels)
179 Если (SampleBufferReader.HasBuffer())
181   Объявляет — const int32 NumFrames = NumSamples / NumChannels;
182   Вызывает SampleBufferReader.Generate(OutAudio, NumFrames, NumChannels, true)
183   Записывает в SamplePlaybackProgressSec значение SampleBufferReader.GetPlaybackProgress()
185 Иначе
187   Вызывает FMemory::Memzero(OutAudio, NumSamples * sizeof(float))
189 Возвращает NumSamples
```

<a id="sym-756272"></a>

## USynthesisUtilitiesBlueprintFunctionLibrary::GetLogFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthesisBlueprintUtilities.cpp, строка 8 · function

```
float USynthesisUtilitiesBlueprintFunctionLibrary::GetLogFrequency(float InLinearValue,float InDomainMin,float InDomainMax,float InRangeMin,float InRangeMax)
```

Возвращает результат Audio::GetLogFrequencyClamped с аргументами InLinearValue, { InDomainMin, InDomainMax }, { InRangeMin, InRangeMax }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает Audio::GetLogFrequencyClamped(InLinearValue, { InDomainMin, InDomainMax }, { InRangeMin, InRangeMax })
```

<a id="sym-756273"></a>

## USynthesisUtilitiesBlueprintFunctionLibrary::GetLinearFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthesisBlueprintUtilities.cpp, строка 13 · function

```
float USynthesisUtilitiesBlueprintFunctionLibrary::GetLinearFrequency(float InLogFrequencyValue,float InDomainMin,float InDomainMax,float InRangeMin,float InRangeMax)
```

Возвращает результат Audio::GetLinearFrequencyClamped с аргументами InLogFrequencyValue, { InDomainMin, InDomainMax }, { InRangeMin, InRangeMax }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает Audio::GetLinearFrequencyClamped(InLogFrequencyValue, { InDomainMin, InDomainMax }, { InRangeMin, InRangeMax })
```

<a id="sym-756274"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthesisModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogSynthesis)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-756275"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthesisModule.cpp, строка 10 · function

```
IMPLEMENT_MODULE(FSynthesisModule,Synthesis)
```

Границы Ctags · строки 10–18

```
14 Вызывает LLM_SCOPE(ELLMTag::AudioSynthesis)
15 Вызывает FSynthSlateStyleSet::Initialize()
17 Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("SignalProcessing"))
```

<a id="sym-756276"></a>

## FSynthesisModule::ShutdownModule

Plugins/Runtime/Synthesis/Source/Synthesis/Private/SynthesisModule.cpp, строка 20 · function

```
void FSynthesisModule::ShutdownModule()
```

AST · строки 20–24

```
22 Вызывает LLM_SCOPE(ELLMTag::AudioSynthesis)
23 Вызывает FSynthSlateStyleSet::Shutdown()
```

<a id="sym-756277"></a>

## SSynth2DSlider::Construct

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 6 · function

```
void SSynth2DSlider::Construct(const SSynth2DSlider::FArguments & InDeclaration)
```

AST · строки 6–26

```
8 Вызывает check(InDeclaration._Style)
10 Записывает в Style значение InDeclaration._Style
12 Записывает в IndentHandle значение InDeclaration._IndentHandle
13 Записывает в LockedAttribute значение InDeclaration._Locked
14 Записывает в StepSize значение InDeclaration._StepSize
15 Записывает в ValueAttributeX значение InDeclaration._ValueX
16 Записывает в ValueAttributeY значение InDeclaration._ValueY
17 Записывает в bIsFocusable значение InDeclaration._IsFocusable
18 Записывает в OnMouseCaptureBegin значение InDeclaration._OnMouseCaptureBegin
19 Записывает в OnMouseCaptureEnd значение InDeclaration._OnMouseCaptureEnd
20 Записывает в OnControllerCaptureBegin значение InDeclaration._OnControllerCaptureBegin
21 Записывает в OnControllerCaptureEnd значение InDeclaration._OnControllerCaptureEnd
22 Записывает в OnValueChangedX значение InDeclaration._OnValueChangedX
23 Записывает в OnValueChangedY значение InDeclaration._OnValueChangedY
25 Записывает в bControllerInputCaptured значение false
```

<a id="sym-756278"></a>

## SSynth2DSlider::OnPaint

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 28 · function

```
int32 SSynth2DSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 28–72

```
30 Объявляет — const float AllottedWidth = AllottedGeometry.GetLocalSize().X;
31 Объявляет — const float AllottedHeight = AllottedGeometry.GetLocalSize().Y;
33 Объявляет — FVector2D HandleTopLeftPoint;
35 Объявляет — const FVector2D HandleSize = Style->NormalThumbImage.ImageSize;
36 Объявляет — const FVector2D HalfHandleSize = 0.5f * HandleSize;
37 Объявляет — const float IndentationX = IndentHandle.Get() ? HalfHandleSize.X : 0.0f;
38 Объявляет — const float IndentationY = IndentHandle.Get() ? HalfHandleSize.Y : 0.0f;
40 Объявляет — const float ValueX = ValueAttributeX.Get();
41 Объявляет — const float ValueY = ValueAttributeY.Get();
43 Объявляет — const float SliderLengthX = AllottedWidth - IndentationX;
44 Объявляет — const float SliderPercentX = ValueX;
45 Объявляет — const float SliderHandleOffsetX = SliderPercentX * SliderLengthX;
47 Объявляет — const float SliderLengthY = AllottedHeight - IndentationY;
48 Объявляет — const float SliderPercentY = ValueY;
49 Объявляет — const float SliderHandleOffsetY = SliderPercentY * SliderLengthY;
51 Объявляет — FGeometry SliderGeometry = AllottedGeometry;
52 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
53 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
55 Объявляет — const FLinearColor FinalColorAndOpacity(InWidgetStyle.GetColorAndOpacityTint() * Style->BackgroundImage.GetTint(InWidgetStyle));
56 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), &Style->BackgroundImage, DrawEffects, FinalColorAndOpacity)
58 Записывает в HandleTopLeftPoint значение FVector2D(SliderHandleOffsetX - (HandleSize.X * SliderPercentX) + 0.5f * IndentationX, SliderHandleOffsetY - (HandleSize.Y * SliderPercentY) + 0.5f * IndentationY)
62 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, SliderGeometry.ToPaintGeometry(Style->NormalThumbImage.ImageSize, FSlateLayoutTransform(HandleTopLeftPoint)), LockedAttribute.Get() ? &Style->DisabledThumbImage : &Style->NormalThumbImage, DrawEffects, SliderHandleColor.Get().GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
71 Возвращает LayerId
```

<a id="sym-756279"></a>

## SSynth2DSlider::ComputeDesiredSize

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 74 · function

```
FVector2D SSynth2DSlider::ComputeDesiredSize(float) const
```

AST · строки 74–91

```
76 Объявляет — static const FVector2D SSynth2DSliderDesiredSize(16.0f, 16.0f);
78 Если (Style == nullptr)
80   Возвращает SSynth2DSliderDesiredSize
83 Объявляет — const float Thickness = FMath::Max(Style->BarThickness, Style->NormalThumbImage.ImageSize.Y);
85 Если (Orientation == Orient_Vertical)
87   Возвращает FVector2D(Thickness, SSynth2DSliderDesiredSize.Y)
90 Возвращает FVector2D(SSynth2DSliderDesiredSize.X, Thickness)
```

<a id="sym-756280"></a>

## SSynth2DSlider::IsLocked

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 94 · function

```
bool SSynth2DSlider::IsLocked() const
```

Возвращает результат LockedAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает LockedAttribute.Get()
```

<a id="sym-756281"></a>

## SSynth2DSlider::IsInteractable

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 99 · function

```
bool SSynth2DSlider::IsInteractable() const
```

AST · строки 99–102

```
101 Возвращает IsEnabled() && !IsLocked() && SupportsKeyboardFocus()
```

<a id="sym-756282"></a>

## SSynth2DSlider::SupportsKeyboardFocus

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 104 · function

```
bool SSynth2DSlider::SupportsKeyboardFocus() const
```

AST · строки 104–107

```
106 Возвращает bIsFocusable
```

<a id="sym-756283"></a>

## SSynth2DSlider::ResetControllerState

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 109 · function

```
void SSynth2DSlider::ResetControllerState()
```

AST · строки 109–116

```
111 Если (bControllerInputCaptured)
113   Вызывает OnControllerCaptureEnd.ExecuteIfBound()
114   Записывает в bControllerInputCaptured значение false
```

<a id="sym-756284"></a>

## SSynth2DSlider::OnKeyDown

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 118 · function

```
FReply SSynth2DSlider::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 118–186

```
120 Объявляет — FReply Reply = FReply::Unhandled();
121 Объявляет — const EUINavigation NavDirection = FSlateApplication::Get().GetNavigationDirectionFromKey(InKeyEvent);
123 Если (IsInteractable())
128   Если (FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent) == EUINavigationAction::Accept)
130     Если (bControllerInputCaptured == false)
133       Записывает в bControllerInputCaptured значение true
134       Вызывает OnControllerCaptureBegin.ExecuteIfBound()
135       Записывает в Reply значение FReply::Handled()
137     Иначе
139       Вызывает ResetControllerState()
140       Записывает в Reply значение FReply::Handled()
144   Если (bControllerInputCaptured)
146     Объявляет — float NewValueX = ValueAttributeX.Get();
147     Объявляет — float NewValueY = ValueAttributeY.Get();
149     Если (Orientation == EOrientation::Orient_Horizontal)
151       Если (NavDirection == EUINavigation::Left)
153         Обновляет NewValueX операцией -= с StepSize.Get()
155       Иначе
155         Если (NavDirection == EUINavigation::Right)
157           Обновляет NewValueX операцией += с StepSize.Get()
160     Иначе
162       Если (NavDirection == EUINavigation::Down)
164         Обновляет NewValueY операцией -= с StepSize.Get()
166       Иначе
166         Если (NavDirection == EUINavigation::Up)
168           Обновляет NewValueY операцией += с StepSize.Get()
172     Вызывает CommitValue(FMath::Clamp(NewValueX, 0.0f, 1.0f), FMath::Clamp(NewValueY, 0.0f, 1.0f))
173     Записывает в Reply значение FReply::Handled()
175   Иначе
177     Записывает в Reply значение SLeafWidget::OnKeyDown(MyGeometry, InKeyEvent)
180 Иначе
182   Записывает в Reply значение SLeafWidget::OnKeyDown(MyGeometry, InKeyEvent)
185 Возвращает Reply
```

<a id="sym-756285"></a>

## SSynth2DSlider::OnKeyUp

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 188 · function

```
FReply SSynth2DSlider::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 188–196

```
190 Объявляет — FReply Reply = FReply::Unhandled();
191 Если (bControllerInputCaptured)
193   Записывает в Reply значение FReply::Handled()
195 Возвращает Reply
```

<a id="sym-756286"></a>

## SSynth2DSlider::OnFocusLost

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 198 · function

```
void SSynth2DSlider::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 198–206

```
200 Если (bControllerInputCaptured)
203   Вызывает CommitValue(ValueAttributeX.Get(), ValueAttributeY.Get())
204   Вызывает ResetControllerState()
```

<a id="sym-756287"></a>

## SSynth2DSlider::OnMouseButtonDown

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 208 · function

```
FReply SSynth2DSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 208–223

```
210 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && !IsLocked())
212   Вызывает OnMouseCaptureBegin.ExecuteIfBound()
213   Объявляет — FVector2D Value2D = PositionToValue(MyGeometry, MouseEvent.GetLastScreenSpacePosition());
214   Вызывает CommitValue(Value2D.X, Value2D.Y)
217   Вызывает ResetControllerState()
219   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
222 Возвращает FReply::Unhandled()
```

<a id="sym-756288"></a>

## SSynth2DSlider::OnMouseButtonUp

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 225 · function

```
FReply SSynth2DSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 225–238

```
227 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && HasMouseCapture())
229   Вызывает OnMouseCaptureEnd.ExecuteIfBound()
232   Вызывает ResetControllerState()
234   Возвращает FReply::Handled().ReleaseMouseCapture()
237 Возвращает FReply::Unhandled()
```

<a id="sym-756289"></a>

## SSynth2DSlider::OnMouseMove

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 240 · function

```
FReply SSynth2DSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 240–255

```
242 Если (this->HasMouseCapture() && !IsLocked())
244   Объявляет — FVector2D Vector2D = PositionToValue(MyGeometry, MouseEvent.GetLastScreenSpacePosition());
246   Вызывает CommitValue(Vector2D.X, Vector2D.Y)
249   Вызывает ResetControllerState()
251   Возвращает FReply::Handled()
254 Возвращает FReply::Unhandled()
```

<a id="sym-756290"></a>

## SSynth2DSlider::CommitValue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 257 · function

```
void SSynth2DSlider::CommitValue(float NewValueX,float NewValueY)
```

AST · строки 257–271

```
259 Если (!ValueAttributeX.IsBound())
261   Вызывает ValueAttributeX.Set(NewValueX)
264 Если (!ValueAttributeY.IsBound())
266   Вызывает ValueAttributeY.Set(NewValueY)
269 Вызывает OnValueChangedX.ExecuteIfBound(NewValueX)
270 Вызывает OnValueChangedY.ExecuteIfBound(NewValueY)
```

<a id="sym-756291"></a>

## SSynth2DSlider::PositionToValue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 273 · function

```
FVector2D SSynth2DSlider::PositionToValue(const FGeometry & MyGeometry,const FVector2D & AbsolutePosition)
```

AST · строки 273–286

```
275 Объявляет — const FVector2D LocalPosition = MyGeometry.AbsoluteToLocal(AbsolutePosition);
276 Объявляет — const float IndentationX = Style->NormalThumbImage.ImageSize.X;
277 Объявляет — const float IndentationY = Style->NormalThumbImage.ImageSize.Y;
279 Объявляет — float RelativeValueX = (LocalPosition.X - 0.5f * IndentationX) / (MyGeometry.Size.X - IndentationX);
279 Операция — ;
280 Объявляет — float RelativeValueY = (LocalPosition.Y - 0.5f * IndentationY) / (MyGeometry.Size.Y - IndentationY);
280 Операция — ;
282 Записывает в RelativeValueX значение FMath::Clamp(RelativeValueX, 0.0f, 1.0f)
283 Записывает в RelativeValueY значение FMath::Clamp(RelativeValueY, 0.0f, 1.0f)
285 Возвращает FVector2D(RelativeValueX, RelativeValueY)
```

<a id="sym-756292"></a>

## SSynth2DSlider::GetValueX

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 288 · function

```
float SSynth2DSlider::GetValueX() const
```

Возвращает результат ValueAttributeX.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает ValueAttributeX.Get()
```

<a id="sym-756293"></a>

## SSynth2DSlider::GetValueY

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 293 · function

```
float SSynth2DSlider::GetValueY() const
```

Возвращает результат ValueAttributeY.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает ValueAttributeY.Get()
```

<a id="sym-756294"></a>

## SSynth2DSlider::SetValueX

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 298 · function

```
void SSynth2DSlider::SetValueX(const TAttribute<float> & InValueAttribute)
```

Выполняет присваивание ValueAttributeX из InValueAttribute. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 298–301

```
300 Записывает в ValueAttributeX значение InValueAttribute
```

<a id="sym-756295"></a>

## SSynth2DSlider::SetValueY

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 303 · function

```
void SSynth2DSlider::SetValueY(const TAttribute<float> & InValueAttribute)
```

Выполняет присваивание ValueAttributeY из InValueAttribute. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 303–306

```
305 Записывает в ValueAttributeY значение InValueAttribute
```

<a id="sym-756296"></a>

## SSynth2DSlider::SetIndentHandle

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 308 · function

```
void SSynth2DSlider::SetIndentHandle(const TAttribute<bool> & InIndentHandle)
```

Выполняет присваивание IndentHandle из InIndentHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 308–311

```
310 Записывает в IndentHandle значение InIndentHandle
```

<a id="sym-756297"></a>

## SSynth2DSlider::SetLocked

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 313 · function

```
void SSynth2DSlider::SetLocked(const TAttribute<bool> & InLocked)
```

Выполняет присваивание LockedAttribute из InLocked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 313–316

```
315 Записывает в LockedAttribute значение InLocked
```

<a id="sym-756298"></a>

## SSynth2DSlider::SetOrientation

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 318 · function

```
void SSynth2DSlider::SetOrientation(EOrientation InOrientation)
```

Выполняет присваивание Orientation из InOrientation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 318–321

```
320 Записывает в Orientation значение InOrientation
```

<a id="sym-756299"></a>

## SSynth2DSlider::SetSliderBarColor

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 323 · function

```
void SSynth2DSlider::SetSliderBarColor(FSlateColor InSliderBarColor)
```

Выполняет присваивание SliderBarColor из InSliderBarColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 323–326

```
325 Записывает в SliderBarColor значение InSliderBarColor
```

<a id="sym-756300"></a>

## SSynth2DSlider::SetSliderHandleColor

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 328 · function

```
void SSynth2DSlider::SetSliderHandleColor(FSlateColor InSliderHandleColor)
```

Выполняет присваивание SliderHandleColor из InSliderHandleColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 328–331

```
330 Записывает в SliderHandleColor значение InSliderHandleColor
```

<a id="sym-756301"></a>

## SSynth2DSlider::SetStepSize

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynth2DSlider.cpp, строка 333 · function

```
void SSynth2DSlider::SetStepSize(const TAttribute<float> & InStepSize)
```

Выполняет присваивание StepSize из InStepSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 333–336

```
335 Записывает в StepSize значение InStepSize
```

<a id="sym-756302"></a>

## SSynthKnob::Construct

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 8 · function

```
void SSynthKnob::Construct(const SSynthKnob::FArguments & InDeclaration)
```

AST · строки 8–40

```
10 Вызывает check(InDeclaration._Style)
12 Записывает в Style значение InDeclaration._Style
14 Записывает в LockedAttribute значение InDeclaration._Locked
15 Записывает в ValueAttribute значение InDeclaration._Value
16 Записывает в bIsFocusable значение InDeclaration._IsFocusable
17 Записывает в MouseSpeed значение InDeclaration._MouseSpeed
18 Записывает в MouseFineTuneSpeed значение InDeclaration._MouseFineTuneSpeed
19 Записывает в StepSize значение InDeclaration._StepSize
20 Записывает в OnMouseCaptureBegin значение InDeclaration._OnMouseCaptureBegin
21 Записывает в OnMouseCaptureEnd значение InDeclaration._OnMouseCaptureEnd
22 Записывает в OnControllerCaptureBegin значение InDeclaration._OnControllerCaptureBegin
23 Записывает в OnControllerCaptureEnd значение InDeclaration._OnControllerCaptureEnd
24 Записывает в OnValueChanged значение InDeclaration._OnValueChanged
26 Записывает в ParameterName значение InDeclaration._ParameterName
27 Записывает в ParameterUnits значение InDeclaration._ParameterUnits
28 Записывает в ParameterRange значение InDeclaration._ParameterRange
29 Записывает в ShowTooltip значение InDeclaration._ShowParamTooltip
31 Записывает в MouseDownValue значение 0.0f
32 Записывает в PixelDelta значение 50
33 Записывает в bIsFineTune значение false
34 Записывает в bIsMouseDown значение false
35 Записывает в FineTuneKey значение EKeys::LeftShift
37 Записывает в bControllerInputCaptured значение false
```

<a id="sym-756303"></a>

## SSynthKnob::OnPaint

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 42 · function

```
int32 SSynthKnob::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 42–74

```
45 Объявляет — const float KnobPercent = ValueAttribute.Get();
47 Объявляет — const bool bIsEnabled = ShouldBeEnabled(bParentEnabled);
48 Объявляет — const ESlateDrawEffect DrawEffects = bIsEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
50 Объявляет — const FSlateBrush* BaseImageBrush = Style->GetBaseBrush();
51 Объявляет — const FSlateBrush* OverlayImageBrush = Style->GetOverlayBrush();
53 Если (BaseImageBrush != nullptr)
55   Объявляет — const FLinearColor FinalColorAndOpacity(InWidgetStyle.GetColorAndOpacityTint() * BaseImageBrush->GetTint(InWidgetStyle));
56   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), BaseImageBrush, DrawEffects, FinalColorAndOpacity)
59 Если (OverlayImageBrush != nullptr)
61   Объявляет — const float MinValueAngle = Style->MinValueAngle;
62   Объявляет — const float MaxValueAngle = Style->MaxValueAngle;
63   Объявляет — const float CurrentValue = GetValue();
64   Объявляет — const FVector2D ImageCenter = AllottedGeometry.GetLocalSize() * 0.5f;
66   Объявляет — float NormalizedRotationAngle = CurrentValue * (MaxValueAngle - MinValueAngle) + MinValueAngle;
67   Объявляет — float RotationAngle = 2.0f * PI * NormalizedRotationAngle;
69   Объявляет — const FLinearColor FinalColorAndOpacity(InWidgetStyle.GetColorAndOpacityTint() * OverlayImageBrush->GetTint(InWidgetStyle));
70   Вызывает FSlateDrawElement::MakeRotatedBox(OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), OverlayImageBrush, DrawEffects, RotationAngle, ImageCenter, FSlateDrawElement::RelativeToElement, FinalColorAndOpacity)
73 Возвращает LayerId
```

<a id="sym-756304"></a>

## SSynthKnob::ComputeDesiredSize

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 76 · function

```
FVector2D SSynthKnob::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 76–84

```
78 Объявляет — const FSlateBrush* ImageBrush = Style->GetBaseBrush();
79 Если (ImageBrush != nullptr)
81   Возвращает ImageBrush->ImageSize
83 Возвращает FVector2D::ZeroVector
```

<a id="sym-756305"></a>

## SSynthKnob::IsLocked

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 86 · function

```
bool SSynthKnob::IsLocked() const
```

Возвращает результат LockedAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает LockedAttribute.Get()
```

<a id="sym-756306"></a>

## SSynthKnob::IsInteractable

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 91 · function

```
bool SSynthKnob::IsInteractable() const
```

AST · строки 91–94

```
93 Возвращает IsEnabled() && !IsLocked() && SupportsKeyboardFocus()
```

<a id="sym-756307"></a>

## SSynthKnob::SupportsKeyboardFocus

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 96 · function

```
bool SSynthKnob::SupportsKeyboardFocus() const
```

AST · строки 96–99

```
98 Возвращает bIsFocusable
```

<a id="sym-756308"></a>

## SSynthKnob::ResetControllerState

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 101 · function

```
void SSynthKnob::ResetControllerState()
```

AST · строки 101–108

```
103 Если (bControllerInputCaptured)
105   Вызывает OnControllerCaptureEnd.ExecuteIfBound()
106   Записывает в bControllerInputCaptured значение false
```

<a id="sym-756309"></a>

## SSynthKnob::OnKeyDown

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 110 · function

```
FReply SSynthKnob::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 110–167

```
112 Объявляет — FReply Reply = FReply::Unhandled();
113 Объявляет — const EUINavigation NavDirection = FSlateApplication::Get().GetNavigationDirectionFromKey(InKeyEvent);
115 Если (InKeyEvent.GetKey() == FineTuneKey)
117   Записывает в bIsFineTune значение true
120 Если (IsInteractable())
125   Если (FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent) == EUINavigationAction::Accept)
127     Если (bControllerInputCaptured == false)
130       Записывает в bControllerInputCaptured значение true
131       Вызывает OnControllerCaptureBegin.ExecuteIfBound()
132       Записывает в Reply значение FReply::Handled()
134     Иначе
136       Вызывает ResetControllerState()
137       Записывает в Reply значение FReply::Handled()
141   Если (bControllerInputCaptured)
143     Объявляет — float NewValue = ValueAttribute.Get();
144     Если (NavDirection == EUINavigation::Down)
146       Обновляет NewValue операцией -= с StepSize.Get()
148     Иначе
148       Если (NavDirection == EUINavigation::Up)
150         Обновляет NewValue операцией += с StepSize.Get()
153     Вызывает CommitValue(FMath::Clamp(NewValue, 0.0f, 1.0f))
154     Записывает в Reply значение FReply::Handled()
156   Иначе
158     Записывает в Reply значение SWidget::OnKeyDown(MyGeometry, InKeyEvent)
161 Иначе
163   Записывает в Reply значение SWidget::OnKeyDown(MyGeometry, InKeyEvent)
166 Возвращает Reply
```

<a id="sym-756310"></a>

## SSynthKnob::OnKeyUp

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 169 · function

```
FReply SSynthKnob::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 169–180

```
171 Объявляет — FReply Reply = FReply::Unhandled();
173 Записывает в bIsFineTune значение false
175 Если (bControllerInputCaptured)
177   Записывает в Reply значение FReply::Handled()
179 Возвращает Reply
```

<a id="sym-756311"></a>

## SSynthKnob::OnFocusLost

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 182 · function

```
void SSynthKnob::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 182–190

```
184 Если (bControllerInputCaptured)
187   Вызывает CommitValue(ValueAttribute.Get())
188   Вызывает ResetControllerState()
```

<a id="sym-756312"></a>

## SSynthKnob::OnMouseButtonDown

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 192 · function

```
FReply SSynthKnob::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 192–212

```
194 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && !IsLocked())
196   Вызывает OnMouseCaptureBegin.ExecuteIfBound()
198   Записывает в bIsMouseDown значение true
199   Записывает в MouseDownPosition значение MouseEvent.GetScreenSpacePosition()
200   Записывает в MouseDownValue значение ValueAttribute.Get()
203   Вызывает ResetControllerState()
205   Объявляет — FReply Reply = FReply::Handled().CaptureMouse(SharedThis(this));
206   Объявляет — bool bHasMouseCapture = this->HasMouseCapture();
208   Возвращает Reply
211 Возвращает FReply::Unhandled()
```

<a id="sym-756313"></a>

## SSynthKnob::OnMouseButtonUp

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 214 · function

```
FReply SSynthKnob::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 214–229

```
216 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && this->HasMouseCapture())
218   Вызывает OnMouseCaptureEnd.ExecuteIfBound()
220   Записывает в bIsMouseDown значение false
223   Вызывает ResetControllerState()
225   Возвращает FReply::Handled().ReleaseMouseCapture()
228 Возвращает FReply::Unhandled()
```

<a id="sym-756314"></a>

## SSynthKnob::OnMouseMove

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 231 · function

```
FReply SSynthKnob::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 231–255

```
233 Если (this->HasMouseCapture() && !IsLocked())
235   Объявляет — int32 CurrentYValue = MouseEvent.GetLastScreenSpacePosition().Y;
241   Объявляет — const float MouseSpeedClamped = bIsFineTune ? 0.05f : 0.2f;
243   Объявляет — float ValueDelta = (float) (MouseDownPosition.Y - CurrentYValue) / PixelDelta * MouseSpeedClamped;
245   Объявляет — float NewValue = FMath::Clamp(MouseDownValue + ValueDelta, 0.0f, 1.0f);
246   Вызывает CommitValue(NewValue)
249   Вызывает ResetControllerState()
251   Возвращает FReply::Handled()
254 Возвращает FReply::Unhandled()
```

<a id="sym-756315"></a>

## SSynthKnob::CommitValue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 257 · function

```
void SSynthKnob::CommitValue(float NewValue)
```

AST · строки 257–265

```
259 Если (!ValueAttribute.IsBound())
261   Вызывает ValueAttribute.Set(NewValue)
264 Вызывает OnValueChanged.ExecuteIfBound(NewValue)
```

<a id="sym-756316"></a>

## SSynthKnob::GetValue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 267 · function

```
float SSynthKnob::GetValue() const
```

Возвращает результат ValueAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает ValueAttribute.Get()
```

<a id="sym-756317"></a>

## SSynthKnob::SetValue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 272 · function

```
void SSynthKnob::SetValue(const TAttribute<float> & InValueAttribute)
```

Выполняет присваивание ValueAttribute из InValueAttribute. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 272–275

```
274 Записывает в ValueAttribute значение InValueAttribute
```

<a id="sym-756318"></a>

## SSynthKnob::SetLocked

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 277 · function

```
void SSynthKnob::SetLocked(const TAttribute<bool> & InLocked)
```

Выполняет присваивание LockedAttribute из InLocked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–280

```
279 Записывает в LockedAttribute значение InLocked
```

<a id="sym-756319"></a>

## SSynthKnob::SetStepSize

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 282 · function

```
void SSynthKnob::SetStepSize(const float InStepSize)
```

Выполняет присваивание StepSize из InStepSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–285

```
284 Записывает в StepSize значение InStepSize
```

<a id="sym-756320"></a>

## SSynthKnob::SetMouseSpeed

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 287 · function

```
void SSynthKnob::SetMouseSpeed(const float InMouseSpeed)
```

Выполняет присваивание MouseSpeed из InMouseSpeed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–290

```
289 Записывает в MouseSpeed значение InMouseSpeed
```

<a id="sym-756321"></a>

## SSynthKnob::SetMouseFineTuneSpeed

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 292 · function

```
void SSynthKnob::SetMouseFineTuneSpeed(const float InMouseFineTuneSpeed)
```

Выполняет присваивание MouseFineTuneSpeed из InMouseFineTuneSpeed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 292–295

```
294 Записывает в MouseFineTuneSpeed значение InMouseFineTuneSpeed
```

<a id="sym-756322"></a>

## SSynthKnob::GetMouseDownPosition

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthKnob.cpp, строка 297 · function

```
FVector2D SSynthKnob::GetMouseDownPosition()
```

AST · строки 297–300

```
299 Возвращает MouseDownPosition
```

<a id="sym-756323"></a>

## SSynthTooltip::~SSynthTooltip

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthTooltip.cpp, строка 9 · function

```
SSynthTooltip::~SSynthTooltip()
```

AST · строки 9–16

```
11 Если (WindowContainer.IsValid())
13   Вызывает WindowContainer->RequestDestroyWindow()
15 Вызывает WindowContainer.Reset()
```

<a id="sym-756324"></a>

## SSynthTooltip::Construct

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthTooltip.cpp, строка 18 · function

```
void SSynthTooltip::Construct(const FArguments & InArgs)
```

AST · строки 18–39

```
21 Записывает в WindowContainer значение SWindow::MakeCursorDecorator()
22 Вызывает FSlateApplication::Get().AddWindow(WindowContainer.ToSharedRef(), false)
24 Записывает в TooltipText значение SNew(STextBlock) .Text(FText::GetEmpty())
27 Вызывает WindowContainer->SetContent( // Im using Stooltip only because it looks nicer than empty window SNew(SToolTip) .Content() [ TooltipText.ToSharedRef() ])
36 Вызывает Children.AddSlots(MoveTemp(const_cast<TArray<SOverlay::FOverlaySlot::FSlotArguments>&>(InArgs._Slots)))
38 Записывает в bIsVisible значение false
```

<a id="sym-756325"></a>

## SSynthTooltip::SetWindowContainerVisibility

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthTooltip.cpp, строка 41 · function

```
void SSynthTooltip::SetWindowContainerVisibility(bool bShowVisibility)
```

AST · строки 41–57

```
43 Если (WindowContainer.IsValid())
45   Если (bShowVisibility && !bIsVisible)
47     Записывает в bIsVisible значение true
48     Вызывает WindowContainer->MoveWindowTo(WindowPosition)
49     Вызывает WindowContainer->ShowWindow()
51   Иначе
51     Если (!bShowVisibility && bIsVisible)
53       Записывает в bIsVisible значение false
54       Вызывает WindowContainer->HideWindow()
```

<a id="sym-756326"></a>

## SSynthTooltip::SetOverlayWindowPosition

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthTooltip.cpp, строка 59 · function

```
void SSynthTooltip::SetOverlayWindowPosition(FVector2D Position)
```

AST · строки 59–63

```
61 Записывает в WindowPosition значение Position
62 Вызывает WindowContainer->MoveWindowTo(WindowPosition)
```

<a id="sym-756327"></a>

## SSynthTooltip::SetOverlayText

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SSynthTooltip.cpp, строка 65 · function

```
void SSynthTooltip::SetOverlayText(const FText & InText)
```

AST · строки 65–71

```
67 Если (TooltipText.IsValid())
69   Вызывает TooltipText->SetText(InText)
```

<a id="sym-756328"></a>

## USynth2DSlider::USynth2DSlider

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 11 · function

```
USynth2DSlider::USynth2DSlider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–21

```
12 Инициализирует — : Super(ObjectInitializer)
14 Вызывает FSynth2DSliderStyle::Initialize()
16 Записывает в SliderHandleColor значение FLinearColor::White
17 Записывает в StepSize значение 0.01f
18 Объявляет — SSynth2DSlider::FArguments Defaults;
19 Записывает в WidgetStyle значение *Defaults._Style
20 Записывает в IsFocusable значение true
```

<a id="sym-756329"></a>

## USynth2DSlider::RebuildWidget

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 23 · function

```
TSharedRef<SWidget> USynth2DSlider::RebuildWidget()
```

AST · строки 23–36

```
25 Записывает в MySlider значение SNew(SSynth2DSlider) .Style(&WidgetStyle) .IsFocusable(IsFocusable) .OnMouseCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureBegin)) .OnMouseCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureEnd)) .OnControllerCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnControllerCaptureBegin)) .OnControllerCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnControllerCaptureEnd)) .OnValueChangedX(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnValueChangedX)) .OnValueChangedY(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnValueChangedY))
35 Возвращает MySlider.ToSharedRef()
```

<a id="sym-756330"></a>

## USynth2DSlider::SynchronizeProperties

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 38 · function

```
void USynth2DSlider::SynchronizeProperties()
```

AST с фрагментами · строки 38–51

```
40 Вызывает Super::SynchronizeProperties()
42 Объявляет — TAttribute<float> ValueXBinding = PROPERTY_BINDING(float, ValueX);
43 Объявляет — TAttribute<float> ValueYBinding = PROPERTY_BINDING(float, ValueY);
45 Вызывает MySlider->SetSliderHandleColor(SliderHandleColor)
46 Вызывает MySlider->SetValueX(ValueXBinding)
47 Вызывает MySlider->SetValueY(ValueYBinding)
48 Вызывает MySlider->SetLocked(Locked)
49 Вызывает MySlider->SetIndentHandle(IndentHandle)
50 Вызывает MySlider->SetStepSize(StepSize)
```

<a id="sym-756331"></a>

## USynth2DSlider::ReleaseSlateResources

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 53 · function

```
void USynth2DSlider::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 53–58

```
55 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
57 Вызывает MySlider.Reset()
```

<a id="sym-756332"></a>

## USynth2DSlider::HandleOnValueChangedX

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 60 · function

```
void USynth2DSlider::HandleOnValueChangedX(float InValue)
```

Передаёт управление OnValueChangedX.Broadcast с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает OnValueChangedX.Broadcast(InValue)
```

<a id="sym-756333"></a>

## USynth2DSlider::HandleOnValueChangedY

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 65 · function

```
void USynth2DSlider::HandleOnValueChangedY(float InValue)
```

Передаёт управление OnValueChangedY.Broadcast с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает OnValueChangedY.Broadcast(InValue)
```

<a id="sym-756334"></a>

## USynth2DSlider::HandleOnMouseCaptureBegin

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 70 · function

```
void USynth2DSlider::HandleOnMouseCaptureBegin()
```

Передаёт управление OnMouseCaptureBegin.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает OnMouseCaptureBegin.Broadcast()
```

<a id="sym-756335"></a>

## USynth2DSlider::HandleOnMouseCaptureEnd

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 75 · function

```
void USynth2DSlider::HandleOnMouseCaptureEnd()
```

Передаёт управление OnMouseCaptureEnd.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает OnMouseCaptureEnd.Broadcast()
```

<a id="sym-756336"></a>

## USynth2DSlider::HandleOnControllerCaptureBegin

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 80 · function

```
void USynth2DSlider::HandleOnControllerCaptureBegin()
```

Передаёт управление OnControllerCaptureBegin.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает OnControllerCaptureBegin.Broadcast()
```

<a id="sym-756337"></a>

## USynth2DSlider::HandleOnControllerCaptureEnd

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 85 · function

```
void USynth2DSlider::HandleOnControllerCaptureEnd()
```

Передаёт управление OnControllerCaptureEnd.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает OnControllerCaptureEnd.Broadcast()
```

<a id="sym-756338"></a>

## USynth2DSlider::GetValue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 90 · function

```
FVector2D USynth2DSlider::GetValue() const
```

AST · строки 90–101

```
92 Если (MySlider.IsValid())
94   Объявляет — FVector2D OutValue;
95   Записывает в OutValue.X значение MySlider->GetValueX()
96   Записывает в OutValue.Y значение MySlider->GetValueY()
97   Возвращает OutValue
100 Возвращает FVector2D::ZeroVector
```

<a id="sym-756339"></a>

## USynth2DSlider::SetValue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 103 · function

```
void USynth2DSlider::SetValue(FVector2D InValue)
```

AST · строки 103–112

```
105 Записывает в ValueX значение InValue.X
106 Записывает в ValueY значение InValue.Y
107 Если (MySlider.IsValid())
109   Вызывает MySlider->SetValueX(InValue.X)
110   Вызывает MySlider->SetValueY(InValue.Y)
```

<a id="sym-756340"></a>

## USynth2DSlider::SetIndentHandle

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 114 · function

```
void USynth2DSlider::SetIndentHandle(bool InIndentHandle)
```

AST · строки 114–121

```
116 Записывает в IndentHandle значение InIndentHandle
117 Если (MySlider.IsValid())
119   Вызывает MySlider->SetIndentHandle(InIndentHandle)
```

<a id="sym-756341"></a>

## USynth2DSlider::SetLocked

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 123 · function

```
void USynth2DSlider::SetLocked(bool InLocked)
```

AST · строки 123–130

```
125 Записывает в Locked значение InLocked
126 Если (MySlider.IsValid())
128   Вызывает MySlider->SetLocked(InLocked)
```

<a id="sym-756342"></a>

## USynth2DSlider::SetStepSize

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 132 · function

```
void USynth2DSlider::SetStepSize(float InValue)
```

AST · строки 132–139

```
134 Записывает в StepSize значение InValue
135 Если (MySlider.IsValid())
137   Вызывает MySlider->SetStepSize(InValue)
```

<a id="sym-756343"></a>

## USynth2DSlider::SetSliderHandleColor

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 141 · function

```
void USynth2DSlider::SetSliderHandleColor(FLinearColor InValue)
```

AST · строки 141–148

```
143 Записывает в SliderHandleColor значение InValue
144 Если (MySlider.IsValid())
146   Вызывает MySlider->SetSliderHandleColor(InValue)
```

<a id="sym-756344"></a>

## USynth2DSlider::GetPaletteCategory

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSlider.cpp, строка 152 · function

```
const FText USynth2DSlider::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Synth", "Synth". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает LOCTEXT("Synth", "Synth")
```

<a id="sym-756345"></a>

## FSynth2DSliderStyle::FSynth2DSliderStyle

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSliderStyle.cpp, строка 9 · function

```
FSynth2DSliderStyle::FSynth2DSliderStyle()
```

AST · строки 9–12

```
10 Инициализирует — : BarThickness(2.0f)
11 Пустое тело функции.
```

<a id="sym-756346"></a>

## FSynth2DSliderStyle::~FSynth2DSliderStyle

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSliderStyle.cpp, строка 14 · function

```
FSynth2DSliderStyle::~FSynth2DSliderStyle()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-756347"></a>

## FSynth2DSliderStyle::Initialize

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSliderStyle.cpp, строка 18 · function

```
void FSynth2DSliderStyle::Initialize()
```

AST · строки 18–24

```
21 Вызывает FSynthSlateStyleSet::Initialize()
23 Вызывает FSynthSlateStyleSet::Get()->Set(FSynth2DSliderStyle::TypeName, FSynth2DSliderStyle::GetDefault())
```

<a id="sym-756348"></a>

## FSynth2DSliderStyle::GetResources

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSliderStyle.cpp, строка 27 · function

```
void FSynth2DSliderStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-756349"></a>

## FSynth2DSliderStyle::GetDefault

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/Synth2DSliderStyle.cpp, строка 31 · function

```
const FSynth2DSliderStyle & FSynth2DSliderStyle::GetDefault()
```

Границы Ctags · строки 31–35

```
33 Объявляет — static FSynth2DSliderStyle Default;
34 Возвращает Default
```

<a id="sym-756350"></a>

## USynthKnob::USynthKnob

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnob.cpp, строка 10 · function

```
USynthKnob::USynthKnob(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–21

```
11 Инициализирует — : Super(ObjectInitializer)
13 Вызывает FSynthKnobStyle::Initialize()
15 Записывает в StepSize значение 0.01f
16 Записывает в MouseSpeed значение 1.0f
17 Записывает в MouseFineTuneSpeed значение 0.2f
18 Объявляет — SSynthKnob::FArguments Defaults;
19 Записывает в WidgetStyle значение *Defaults._Style
20 Записывает в IsFocusable значение true
```

<a id="sym-756351"></a>

## USynthKnob::RebuildWidget

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnob.cpp, строка 23 · function

```
TSharedRef<SWidget> USynthKnob::RebuildWidget()
```

AST · строки 23–35

```
25 Записывает в MySynthKnob значение SNew(SSynthKnob) .Style(&WidgetStyle) .IsFocusable(IsFocusable) .OnMouseCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureBegin)) .OnMouseCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureEnd)) .OnControllerCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnControllerCaptureBegin)) .OnControllerCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnControllerCaptureEnd)) .OnValueChanged(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnValueChanged))
34 Возвращает MySynthKnob.ToSharedRef()
```

<a id="sym-756352"></a>

## USynthKnob::SynchronizeProperties

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnob.cpp, строка 37 · function

```
void USynthKnob::SynchronizeProperties()
```

AST с фрагментами · строки 37–48

```
39 Вызывает Super::SynchronizeProperties()
41 Объявляет — TAttribute<float> ValueBinding = PROPERTY_BINDING(float, Value);
43 Вызывает MySynthKnob->SetValue(ValueBinding)
44 Вызывает MySynthKnob->SetLocked(Locked)
45 Вызывает MySynthKnob->SetStepSize(StepSize)
46 Вызывает MySynthKnob->SetMouseSpeed(MouseSpeed)
47 Вызывает MySynthKnob->SetMouseFineTuneSpeed(MouseFineTuneSpeed)
```

<a id="sym-756353"></a>

## USynthKnob::ReleaseSlateResources

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnob.cpp, строка 50 · function

```
void USynthKnob::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 50–55

```
52 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
54 Вызывает MySynthKnob.Reset()
```

<a id="sym-756354"></a>

## USynthKnob::HandleOnValueChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnob.cpp, строка 57 · function

```
void USynthKnob::HandleOnValueChanged(float InValue)
```

Передаёт управление OnValueChanged.Broadcast с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает OnValueChanged.Broadcast(InValue)
```

<a id="sym-756355"></a>

## USynthKnob::HandleOnMouseCaptureBegin

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnob.cpp, строка 62 · function

```
void USynthKnob::HandleOnMouseCaptureBegin()
```

AST · строки 62–67

```
64 Вызывает OnMouseCaptureBegin.Broadcast()
66 Объявляет — UPanelWidget* PanelWidget = GetParent();
```

<a id="sym-756356"></a>

## USynthKnob::HandleOnMouseCaptureEnd

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnob.cpp, строка 69 · function

```
void USynthKnob::HandleOnMouseCaptureEnd()
```

Передаёт управление OnMouseCaptureEnd.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает OnMouseCaptureEnd.Broadcast()
```

<a id="sym-756357"></a>

## USynthKnob::HandleOnControllerCaptureBegin

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnob.cpp, строка 74 · function

```
void USynthKnob::HandleOnControllerCaptureBegin()
```

Передаёт управление OnControllerCaptureBegin.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает OnControllerCaptureBegin.Broadcast()
```

<a id="sym-756358"></a>

## USynthKnob::HandleOnControllerCaptureEnd

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnob.cpp, строка 79 · function

```
void USynthKnob::HandleOnControllerCaptureEnd()
```

Передаёт управление OnControllerCaptureEnd.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает OnControllerCaptureEnd.Broadcast()
```

<a id="sym-756359"></a>

## USynthKnob::GetValue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnob.cpp, строка 84 · function

```
float USynthKnob::GetValue() const
```

AST · строки 84–92

```
86 Если (MySynthKnob.IsValid())
88   Возвращает MySynthKnob->GetValue()
91 Возвращает Value
```

<a id="sym-756360"></a>

## USynthKnob::SetValue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnob.cpp, строка 94 · function

```
void USynthKnob::SetValue(float InValue)
```

AST · строки 94–101

```
96 Записывает в Value значение InValue
97 Если (MySynthKnob.IsValid())
99   Вызывает MySynthKnob->SetValue(InValue)
```

<a id="sym-756361"></a>

## USynthKnob::SetLocked

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnob.cpp, строка 103 · function

```
void USynthKnob::SetLocked(bool InLocked)
```

AST · строки 103–110

```
105 Записывает в Locked значение InLocked
106 Если (MySynthKnob.IsValid())
108   Вызывает MySynthKnob->SetLocked(InLocked)
```

<a id="sym-756362"></a>

## USynthKnob::SetStepSize

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnob.cpp, строка 112 · function

```
void USynthKnob::SetStepSize(float InValue)
```

AST · строки 112–119

```
114 Записывает в StepSize значение InValue
115 Если (MySynthKnob.IsValid())
117   Вызывает MySynthKnob->SetStepSize(InValue)
```

<a id="sym-756363"></a>

## USynthKnob::GetPaletteCategory

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnob.cpp, строка 123 · function

```
const FText USynthKnob::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Synth", "Synth". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает LOCTEXT("Synth", "Synth")
```

<a id="sym-756364"></a>

## FSynthKnobResources::FSynthKnobResources

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnobStyle.cpp, строка 13 · function

```
FSynthKnobResources::FSynthKnobResources()
```

AST · строки 13–16

```
14 Инициализирует — : bImagesLoaded(false)
15 Пустое тело функции.
```

<a id="sym-756365"></a>

## FSynthKnobResources::LoadImages

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnobStyle.cpp, строка 18 · function

```
void FSynthKnobResources::LoadImages()
```

AST · строки 18–40

```
20 Если (!bImagesLoaded)
22   Записывает в bImagesLoaded значение true
24   Объявляет — FString SynthesisPluginBaseDir = IPluginManager::Get().FindPlugin(TEXT("Synthesis"))->GetBaseDir();
25   Обновляет SynthesisPluginBaseDir операцией += с "/Content/UI/"
27   Объявляет — FString BrushPath = SynthesisPluginBaseDir + "SynthKnobLarge.png";
28   Записывает в DefaultLargeKnob значение MakeShareable(new FSlateDynamicImageBrush(FName(*BrushPath), FVector2D(150.0f, 150.0f)))
30   Записывает в BrushPath значение SynthesisPluginBaseDir + "SynthKnobLargeOverlay.png"
31   Записывает в DefaultLargeKnobOverlay значение MakeShareable(new FSlateDynamicImageBrush(FName(*BrushPath), FVector2D(150.0f, 150.0f)))
33   Записывает в BrushPath значение SynthesisPluginBaseDir + "SynthKnobMedium.png"
34   Записывает в DefaultMediumKnob значение MakeShareable(new FSlateDynamicImageBrush(FName(*BrushPath), FVector2D(150.0f, 150.0f)))
36   Записывает в BrushPath значение SynthesisPluginBaseDir + "SynthKnobMediumOverlay.png"
37   Записывает в DefaultMediumKnobOverlay значение MakeShareable(new FSlateDynamicImageBrush(FName(*BrushPath), FVector2D(150.0f, 150.0f)))
```

<a id="sym-756366"></a>

## FSynthKnobStyle::FSynthKnobStyle

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnobStyle.cpp, строка 52 · function

```
FSynthKnobStyle::FSynthKnobStyle()
```

AST · строки 52–73

```
53 Инициализирует — : KnobSize(ESynthKnobSize::Medium)
55 Записывает в MinValueAngle значение -0.4f
56 Записывает в MaxValueAngle значение 0.4f
58 Вызывает Resources.LoadImages()
60 Объявляет — const FSlateBrush* DefaultMediumBrush = Resources.DefaultMediumKnob.Get();
61 Записывает в MediumKnob значение *DefaultMediumBrush
63 Объявляет — const FSlateBrush* DefaultMediumBrushOverlay = Resources.DefaultMediumKnobOverlay.Get();
64 Записывает в MediumKnobOverlay значение *DefaultMediumBrushOverlay
66 Объявляет — const FSlateBrush* DefaultLargBrush = Resources.DefaultLargeKnob.Get();
67 Записывает в LargeKnob значение *DefaultLargBrush
69 Объявляет — const FSlateBrush* DefaultLargBrushOverlay = Resources.DefaultLargeKnobOverlay.Get();
70 Записывает в LargeKnobOverlay значение *DefaultLargBrushOverlay
```

<a id="sym-756367"></a>

## FSynthKnobStyle::~FSynthKnobStyle

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnobStyle.cpp, строка 75 · function

```
FSynthKnobStyle::~FSynthKnobStyle()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-756368"></a>

## FSynthKnobStyle::Initialize

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnobStyle.cpp, строка 80 · function

```
void FSynthKnobStyle::Initialize()
```

AST · строки 80–86

```
83 Вызывает FSynthSlateStyleSet::Initialize()
85 Вызывает FSynthSlateStyleSet::Get()->Set(FSynthKnobStyle::TypeName, FSynthKnobStyle::GetDefault())
```

<a id="sym-756369"></a>

## FSynthKnobStyle::GetBaseBrush

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnobStyle.cpp, строка 89 · function

```
const FSlateBrush * FSynthKnobStyle::GetBaseBrush() const
```

AST · строки 89–100

```
91 Если (KnobSize == ESynthKnobSize::Medium)
93   Возвращает &MediumKnob
95 Иначе
97   Возвращает &LargeKnob
```

<a id="sym-756370"></a>

## FSynthKnobStyle::GetOverlayBrush

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnobStyle.cpp, строка 102 · function

```
const FSlateBrush * FSynthKnobStyle::GetOverlayBrush() const
```

AST · строки 102–112

```
104 Если (KnobSize == ESynthKnobSize::Medium)
106   Возвращает &MediumKnobOverlay
108 Иначе
110   Возвращает &LargeKnobOverlay
```

<a id="sym-756371"></a>

## FSynthKnobStyle::GetResources

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnobStyle.cpp, строка 114 · function

```
void FSynthKnobStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 114–120

```
116 Вызывает OutBrushes.Add(&LargeKnob)
117 Вызывает OutBrushes.Add(&LargeKnobOverlay)
118 Вызывает OutBrushes.Add(&MediumKnob)
119 Вызывает OutBrushes.Add(&MediumKnobOverlay)
```

<a id="sym-756372"></a>

## FSynthKnobStyle::GetDefault

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthKnobStyle.cpp, строка 122 · function

```
const FSynthKnobStyle & FSynthKnobStyle::GetDefault()
```

Границы Ctags · строки 122–126

```
124 Объявляет — static FSynthKnobStyle Default;
125 Возвращает Default
```

<a id="sym-756373"></a>

## FSynthSlateStyleSet::Initialize

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthSlateStyle.cpp, строка 18 · function

```
void FSynthSlateStyleSet::Initialize()
```

AST · строки 18–27

```
20 Если (!StyleInstance.IsValid())
22   Записывает в StyleInstance значение MakeShareable(new FSlateStyleSet("SynthesisStyle"))
23   Вызывает StyleInstance->SetContentRoot(IPluginManager::Get().FindPlugin(TEXT("Synthesis"))->GetBaseDir() / TEXT("Resources"))
25   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-756374"></a>

## FSynthSlateStyleSet::Shutdown

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthSlateStyle.cpp, строка 29 · function

```
void FSynthSlateStyleSet::Shutdown()
```

AST · строки 29–34

```
31 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
32 Вызывает ensure(StyleInstance.IsUnique())
33 Вызывает StyleInstance.Reset()
```

<a id="sym-756375"></a>

## FSynthSlateStyleSet::Get

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthSlateStyle.cpp, строка 36 · function

```
TSharedPtr<class FSlateStyleSet> FSynthSlateStyleSet::Get()
```

AST · строки 36–39

```
38 Возвращает StyleInstance
```

<a id="sym-756376"></a>

## ISynthSlateResources::ISynthSlateResources

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthSlateStyle.cpp, строка 43 · function

```
ISynthSlateResources::ISynthSlateResources()
```

AST · строки 43–46

```
44 Инициализирует — : bResourcesLoaded(false)
45 Пустое тело функции.
```

<a id="sym-756377"></a>

## ISynthSlateResources::~ISynthSlateResources

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthSlateStyle.cpp, строка 48 · function

```
ISynthSlateResources::~ISynthSlateResources()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-756378"></a>

## ISynthSlateResources::GetNumberForImageName

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthSlateStyle.cpp, строка 52 · function

```
int32 ISynthSlateResources::GetNumberForImageName(const FString & ImageName)
```

AST · строки 52–68

```
54 Объявляет — static const FRegexPattern Digitpattern(TEXT("(?!2x)\\d+"));
55 Объявляет — FRegexMatcher Matcher(Digitpattern, ImageName);
57 Если (Matcher.FindNext())
59   Объявляет — int32 Beginning = Matcher.GetMatchBeginning();
60   Объявляет — int32 Ending = Matcher.GetMatchEnding();
61   Объявляет — FString Number = ImageName.Mid(Beginning, Ending - Beginning);
62   Возвращает FCString::Atoi(*Number)
65 Вызывает UE_LOGF(LogSynthesis, Error, "Invalid image name for knob png: '%ls'", *ImageName)
67 Возвращает INDEX_NONE
```

<a id="sym-756379"></a>

## ISynthSlateResources::GetImagesAtPath

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthSlateStyle.cpp, строка 70 · function

```
void ISynthSlateResources::GetImagesAtPath(const FString & DirPath,TArray<TSharedPtr<FSlateDynamicImageBrush>> & OutImages,const float Size)
```

AST · строки 70–92

```
72 Объявляет — IFileManager& FileManager = IFileManager::Get();
73 Объявляет — TArray<FString> ImageNames;
74 Вызывает FileManager.FindFiles(ImageNames, *DirPath, TEXT(".png"))
77 Вызывает ImageNames.Sort([this](const FString& A, const FString& B) { int32 NumberA = GetNumberForImageName(A); int32 NumberB = GetNumberForImageName(B); return NumberA < NumberB; })
84 Перебор — for (const FString& ImageName : ImageNames)
86   Объявляет — TSharedPtr<FSlateDynamicImageBrush> SlateEImageBrush;
87   Объявляет — FString BrushPath = DirPath + ImageName;
88   Объявляет — const FName BrushName = FName(*BrushPath);
89   Записывает в SlateEImageBrush значение MakeShareable(new FSlateDynamicImageBrush(BrushName, FVector2D(Size, Size)))
90   Вызывает OutImages.Add(SlateEImageBrush)
```

<a id="sym-756380"></a>

## ISynthSlateResources::GetImagesAtPath::__anon0faa77a30102

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthSlateStyle.cpp, строка 78 · function

```
ISynthSlateResources::GetImagesAtPath::__anon0faa77a30102(const FString& A, const FString& B)
```

Лямбда AST · строки 78–82

```
77 Захват лямбды — [this]
79 Объявляет — int32 NumberA = GetNumberForImageName(A);
80 Объявляет — int32 NumberB = GetNumberForImageName(B);
81 Возвращает NumberA < NumberB
```

<a id="sym-756381"></a>

## FSynthSlateStyle::FSynthSlateStyle

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthSlateStyle.cpp, строка 96 · function

```
FSynthSlateStyle::FSynthSlateStyle()
```

AST · строки 96–109

```
97 Инициализирует — : SizeType(ESynthSlateSizeType::Small) , ColorStyle(ESynthSlateColorStyle::Light)
100 Если (SynthSlateResources == nullptr)
102   Записывает в SynthSlateResources значение CreateSynthSlateResources()
105 Если (SynthSlateResources)
107   Вызывает SynthSlateResources->LoadResources()
```

<a id="sym-756382"></a>

## FSynthSlateStyle::~FSynthSlateStyle

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthSlateStyle.cpp, строка 111 · function

```
FSynthSlateStyle::~FSynthSlateStyle()
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-756383"></a>

## FSynthSlateStyle::GetBrushForValue

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthSlateStyle.cpp, строка 115 · function

```
const FSlateBrush * FSynthSlateStyle::GetBrushForValue(const float InValue) const
```

AST · строки 115–134

```
118 Если (InValue < 0.0f || InValue > 1.0f)
120   Возвращает nullptr
123 Если (SynthSlateResources)
125   Объявляет — const TArray<TSharedPtr<FSlateDynamicImageBrush>>& Images = SynthSlateResources->GetImagesList(SizeType, ColorStyle);
126   Объявляет — int32 ImageIndex = (int32)(InValue * (Images.Num() - 1));
127   Если (ImageIndex < Images.Num())
129     Объявляет — const FSlateBrush* OutBrush = Images[ImageIndex].Get();
130     Возвращает OutBrush
133 Возвращает nullptr
```

<a id="sym-756384"></a>

## FSynthSlateStyle::GetDefault

Plugins/Runtime/Synthesis/Source/Synthesis/Private/UI/SynthSlateStyle.cpp, строка 136 · function

```
const FSynthSlateStyle & FSynthSlateStyle::GetDefault()
```

Границы Ctags · строки 136–140

```
138 Объявляет — static FSynthSlateStyle Default;
139 Возвращает Default
```

<a id="sym-756385"></a>

## Audio::FConvolutionReverbGainEntry::FConvolutionReverbGainEntry

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 29 · function

```
Audio::FConvolutionReverbGainEntry::FConvolutionReverbGainEntry(int32 InInputIndex,int32 InImpulseIndex,int32 InOutputIndex,float InGain)
```

AST · строки 29–35

```
30 Инициализирует — : InputIndex(InInputIndex) , ImpulseIndex(InImpulseIndex) , OutputIndex(InOutputIndex) , Gain(InGain)
34 Пустое тело функции.
```

<a id="sym-756386"></a>

## Audio::FConvolutionReverbSettings::FConvolutionReverbSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 41 · prototype

```
UE_API Audio::FConvolutionReverbSettings::FConvolutionReverbSettings()
```

[Разбор связанной реализации](symbols-0756.md#sym-755420)

<a id="sym-756387"></a>

## Audio::FConvolutionReverb::FConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 144 · prototype

```
Audio::FConvolutionReverb::FConvolutionReverb()
```

Явное объявление · строки 144–144

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-756388"></a>

## Audio::FConvolutionReverb::FConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 145 · prototype

```
Audio::FConvolutionReverb::FConvolutionReverb(const FConvolutionReverb &)
```

Явное объявление · строки 145–145

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-756389"></a>

## Audio::FConvolutionReverb::operator =

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 146 · prototype

```
FConvolutionReverb & Audio::FConvolutionReverb::operator =(const FConvolutionReverb &)
```

Явное объявление · строки 146–146

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-756390"></a>

## Audio::FConvolutionReverb::FConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 147 · prototype

```
Audio::FConvolutionReverb::FConvolutionReverb(const FConvolutionReverb &&)
```

Явное объявление · строки 147–147

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-756391"></a>

## Audio::FConvolutionReverb::~FConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 151 · prototype

```
Audio::FConvolutionReverb::~FConvolutionReverb()
```

[Разбор связанной реализации](symbols-0756.md#sym-755423)

<a id="sym-756392"></a>

## Audio::FConvolutionReverb::CreateConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 161 · prototype

```
TUniquePtr<FConvolutionReverb> Audio::FConvolutionReverb::CreateConvolutionReverb(const FConvolutionReverbInitData & InInitData,const FConvolutionReverbSettings & InSettings=FConvolutionReverbSettings::DefaultSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755421)

Комментарий исходника

```
Create a convolution reverb object. This performs creation of the convolution algorithm object,
converting sample rates of impulse responses, sets the impulse response and initializes the
gain matrix of the convolution algorithm, and initializes and upmix or downmix objects.

@params InInitData - Contains all the information needed to create a convolution reverb.
@params InSettings - The initial settings for the convolution reverb.

@return TUniquePtr<Audio::IConvolutionAlgorithm>  Will be invalid if there was an error.
```

<a id="sym-756393"></a>

## Audio::FConvolutionReverb::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 163 · prototype

```
void Audio::FConvolutionReverb::SetSettings(const FConvolutionReverbSettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755424)

<a id="sym-756394"></a>

## Audio::FConvolutionReverb::GetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 165 · prototype

```
const FConvolutionReverbSettings & Audio::FConvolutionReverb::GetSettings() const
```

[Разбор связанной реализации](symbols-0756.md#sym-755425)

<a id="sym-756395"></a>

## Audio::FConvolutionReverb::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 169 · prototype

```
void Audio::FConvolutionReverb::ProcessAudio(int32 InNumInputChannels,const FAlignedFloatBuffer & InputAudio,int32 InNumOutputChannels,FAlignedFloatBuffer & OutputAudio)
```

[Разбор связанной реализации](symbols-0756.md#sym-755426)

Комментарий исходника

```
If the number of input frames changes between callbacks, the output may contain discontinuities.
```

<a id="sym-756396"></a>

## Audio::FConvolutionReverb::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 170 · prototype

```
void Audio::FConvolutionReverb::ProcessAudio(int32 InNumInputChannels,const float * InputAudio,int32 InNumOutputChannels,float * OutputAudio,const int32 InNumFrames)
```

[Разбор связанной реализации](symbols-0756.md#sym-755427)

<a id="sym-756397"></a>

## Audio::FConvolutionReverb::GetNumInputChannels

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 172 · prototype

```
int32 Audio::FConvolutionReverb::GetNumInputChannels() const
```

[Разбор связанной реализации](symbols-0756.md#sym-755429)

<a id="sym-756398"></a>

## Audio::FConvolutionReverb::GetNumOutputChannels

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 173 · prototype

```
int32 Audio::FConvolutionReverb::GetNumOutputChannels() const
```

[Разбор связанной реализации](symbols-0756.md#sym-755430)

<a id="sym-756399"></a>

## Audio::FConvolutionReverb::InterleaveBuffer

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 175 · prototype

```
void Audio::FConvolutionReverb::InterleaveBuffer(FAlignedFloatBuffer & OutBuffer,const TArray<FAlignedFloatBuffer> & InputBuffers,const int32 NumChannels)
```

[Разбор связанной реализации](symbols-0756.md#sym-755435)

<a id="sym-756400"></a>

## Audio::FConvolutionReverb::DeinterleaveBuffer

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 176 · prototype

```
void Audio::FConvolutionReverb::DeinterleaveBuffer(TArray<FAlignedFloatBuffer> & OutputBuffers,TArrayView<const float> InputBuffer,const int32 NumChannels)
```

[Разбор связанной реализации](symbols-0756.md#sym-755436)

<a id="sym-756401"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 188 · prototype

```
Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper()
```

Явное объявление · строки 188–188

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-756402"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 189 · prototype

```
Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper(TUniquePtr<FSimpleUpmixer> InConverter)
```

[Разбор связанной реализации](symbols-0756.md#sym-755409)

<a id="sym-756403"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 190 · prototype

```
Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper(TUniquePtr<IChannelFormatConverter> InConverter)
```

[Разбор связанной реализации](symbols-0756.md#sym-755410)

<a id="sym-756404"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 191 · prototype

```
Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper(FChannelFormatConverterWrapper && InOther)
```

[Разбор связанной реализации](symbols-0756.md#sym-755411)

<a id="sym-756405"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::operator =

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 192 · prototype

```
FChannelFormatConverterWrapper & Audio::FConvolutionReverb::FChannelFormatConverterWrapper::operator =(FChannelFormatConverterWrapper && InOther)
```

[Разбор связанной реализации](symbols-0756.md#sym-755412)

<a id="sym-756406"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 194 · prototype

```
Audio::FConvolutionReverb::FChannelFormatConverterWrapper::FChannelFormatConverterWrapper(const FChannelFormatConverterWrapper & InOther)
```

Явное объявление · строки 194–194

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-756407"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::operator =

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 195 · prototype

```
FChannelFormatConverterWrapper & Audio::FConvolutionReverb::FChannelFormatConverterWrapper::operator =(const FChannelFormatConverterWrapper & InOther)
```

Явное объявление · строки 195–195

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-756408"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::IsValid

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 197 · prototype

```
bool Audio::FConvolutionReverb::FChannelFormatConverterWrapper::IsValid() const
```

[Разбор связанной реализации](symbols-0756.md#sym-755413)

<a id="sym-756409"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::GetInputFormat

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 199 · prototype

```
const FInputFormat & Audio::FConvolutionReverb::FChannelFormatConverterWrapper::GetInputFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-756410"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::GetOutputFormat

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 201 · prototype

```
const FOutputFormat & Audio::FConvolutionReverb::FChannelFormatConverterWrapper::GetOutputFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-756411"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 203 · prototype

```
void Audio::FConvolutionReverb::FChannelFormatConverterWrapper::ProcessAudio(const TArray<FAlignedFloatBuffer> & InInputBuffers,TArray<FAlignedFloatBuffer> & OutOutputBuffers)
```

[Разбор связанной реализации](symbols-0756.md#sym-755416)

<a id="sym-756412"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::SetRearChannelBleed

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 205 · prototype

```
void Audio::FConvolutionReverb::FChannelFormatConverterWrapper::SetRearChannelBleed(float InGain,bool bFadeToGain=true)
```

[Разбор связанной реализации](symbols-0756.md#sym-755417)

<a id="sym-756413"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::SetRearChannelFlip

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 207 · prototype

```
void Audio::FConvolutionReverb::FChannelFormatConverterWrapper::SetRearChannelFlip(bool bInDoRearChannelFlip,bool bFadeFlip=true)
```

[Разбор связанной реализации](symbols-0756.md#sym-755418)

<a id="sym-756414"></a>

## Audio::FConvolutionReverb::FChannelFormatConverterWrapper::GetRearChannelFlip

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 209 · prototype

```
bool Audio::FConvolutionReverb::FChannelFormatConverterWrapper::GetRearChannelFlip() const
```

[Разбор связанной реализации](symbols-0756.md#sym-755419)

<a id="sym-756415"></a>

## Audio::FConvolutionReverb::FConvolutionReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 222 · prototype

```
Audio::FConvolutionReverb::FConvolutionReverb(TUniquePtr<IConvolutionAlgorithm> InAlgorithm,TUniquePtr<IChannelFormatConverter> InInputConverter,FChannelFormatConverterWrapper && InOutputConverter,const FConvolutionReverbSettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755422)

<a id="sym-756416"></a>

## Audio::FConvolutionReverb::SetConvolutionAlgorithm

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 224 · prototype

```
void Audio::FConvolutionReverb::SetConvolutionAlgorithm(TUniquePtr<IConvolutionAlgorithm> InAlgorithm)
```

Реализация для этой записи пока не установлена.

<a id="sym-756417"></a>

## Audio::FConvolutionReverb::ProcessAudioBlock

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 226 · prototype

```
void Audio::FConvolutionReverb::ProcessAudioBlock(const float * InputAudio,int32 InNumInputChannels,FAlignedFloatBuffer & OutputAudio,int32 InNumOutputChannels)
```

[Разбор связанной реализации](symbols-0756.md#sym-755428)

<a id="sym-756418"></a>

## Audio::FConvolutionReverb::Update

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 228 · prototype

```
void Audio::FConvolutionReverb::Update(bool bFadeToParams)
```

[Разбор связанной реализации](symbols-0756.md#sym-755431)

<a id="sym-756419"></a>

## Audio::FConvolutionReverb::ResizeBlockBuffers

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 230 · prototype

```
void Audio::FConvolutionReverb::ResizeBlockBuffers()
```

[Разбор связанной реализации](symbols-0756.md#sym-755434)

<a id="sym-756420"></a>

## Audio::FConvolutionReverb::ResizeProcessingBuffers

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 232 · prototype

```
void Audio::FConvolutionReverb::ResizeProcessingBuffers()
```

[Разбор связанной реализации](symbols-0756.md#sym-755432)

<a id="sym-756421"></a>

## Audio::FConvolutionReverb::ResizeArrayOfBuffers

Plugins/Runtime/Synthesis/Source/Synthesis/Public/ConvolutionReverb.h, строка 234 · prototype

```
void Audio::FConvolutionReverb::ResizeArrayOfBuffers(TArray<FAlignedFloatBuffer> & InArrayOfBuffers,int32 MinNumBuffers,int32 NumFrames) const
```

[Разбор связанной реализации](symbols-0756.md#sym-755433)

<a id="sym-756422"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 26 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FAudioImpulseResponsePropertyChange,FPropertyChangedEvent &)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FAudioImpulseResponsePropertyChange,FPropertyChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-756423"></a>

## UAudioImpulseResponse::UAudioImpulseResponse

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 39 · prototype

```
UE_API UAudioImpulseResponse::UAudioImpulseResponse()
```

[Разбор связанной реализации](symbols-0756.md#sym-755438)

<a id="sym-756424"></a>

## UAudioImpulseResponse::Serialize

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 63 · prototype

```
UE_API void UAudioImpulseResponse::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0756.md#sym-755440)

<a id="sym-756425"></a>

## UAudioImpulseResponse::PostEditChangeProperty

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 66 · prototype

```
UE_API void UAudioImpulseResponse::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0756.md#sym-755439)

<a id="sym-756426"></a>

## AudioConvReverbIntrinsics::FVersionData::FVersionData

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 87 · function

```
AudioConvReverbIntrinsics::FVersionData::FVersionData()
```

Выполняет присваивание ConvolutionID из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–90

```
89 Записывает в ConvolutionID значение 0
```

<a id="sym-756427"></a>

## AudioConvReverbIntrinsics::FVersionData::operator ==

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 92 · function

```
bool AudioConvReverbIntrinsics::FVersionData::operator ==(const FVersionData & Other) const
```

Результат определяет оператор == для левого операнда ConvolutionID и правого операнда Other.ConvolutionID.

AST · строки 92–96

```
95 Возвращает ConvolutionID == Other.ConvolutionID
```

<a id="sym-756428"></a>

## Audio::FEffectConvolutionReverb::ProcessAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 106 · prototype

```
UE_API void Audio::FEffectConvolutionReverb::ProcessAudio(int32 InNumInputChannels,const float * InputAudio,int32 InNumOutputChannels,float * OutputAudio,const int32 InNumFrames)
```

[Разбор связанной реализации](symbols-0756.md#sym-755459)

<a id="sym-756429"></a>

## Audio::FEffectConvolutionReverb::CreateConvolutionReverbInitData

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 108 · prototype

```
UE_API FConvolutionReverbInitData Audio::FEffectConvolutionReverb::CreateConvolutionReverbInitData()
```

[Разбор связанной реализации](symbols-0756.md#sym-755444)

<a id="sym-756430"></a>

## Audio::FEffectConvolutionReverb::BuildReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 111 · prototype

```
UE_API void Audio::FEffectConvolutionReverb::BuildReverb()
```

[Разбор связанной реализации](symbols-0756.md#sym-755445)

Комментарий исходника

```
Fire off an async task to build a new reverb algorithm with new settings
```

<a id="sym-756431"></a>

## Audio::FEffectConvolutionReverb::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 114 · prototype

```
UE_API void Audio::FEffectConvolutionReverb::Init()
```

[Разбор связанной реализации](symbols-0756.md#sym-755446)

Комментарий исходника

```
Immediately build the initial reverb algorithm
```

<a id="sym-756432"></a>

## Audio::FEffectConvolutionReverb::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 116 · prototype

```
UE_API void Audio::FEffectConvolutionReverb::SetSettings(const FConvolutionReverbSettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755447)

<a id="sym-756433"></a>

## Audio::FEffectConvolutionReverb::SetSampleRate

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 117 · prototype

```
UE_API void Audio::FEffectConvolutionReverb::SetSampleRate(const float InSampleRate)
```

[Разбор связанной реализации](symbols-0756.md#sym-755449)

<a id="sym-756434"></a>

## Audio::FEffectConvolutionReverb::SetInitData

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 118 · prototype

```
UE_API void Audio::FEffectConvolutionReverb::SetInitData(const FConvolutionReverbInitData & InData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755450)

<a id="sym-756435"></a>

## Audio::FEffectConvolutionReverb::SetReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 119 · prototype

```
UE_API void Audio::FEffectConvolutionReverb::SetReverb(TUniquePtr<FConvolutionReverb> InReverb)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 249](symbols-0756.md#sym-755446)

<a id="sym-756436"></a>

## Audio::FEffectConvolutionReverb::SetBypass

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 120 · prototype

```
UE_API void Audio::FEffectConvolutionReverb::SetBypass(const bool InBypass)
```

[Разбор связанной реализации](symbols-0756.md#sym-755452)

<a id="sym-756437"></a>

## Audio::FEffectConvolutionReverb::UpdateVersion

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 122 · prototype

```
UE_API AudioConvReverbIntrinsics::FVersionData Audio::FEffectConvolutionReverb::UpdateVersion()
```

[Разбор связанной реализации](symbols-0756.md#sym-755457)

<a id="sym-756438"></a>

## Audio::FEffectConvolutionReverb::UpdateChannelCount

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 123 · prototype

```
UE_API void Audio::FEffectConvolutionReverb::UpdateChannelCount(const int32 InNumInputChannels,const int32 InNumOutputChannels)
```

[Разбор связанной реализации](symbols-0756.md#sym-755453)

<a id="sym-756439"></a>

## Audio::FEffectConvolutionReverb::UpdateParameters

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 124 · prototype

```
UE_API void Audio::FEffectConvolutionReverb::UpdateParameters()
```

[Разбор связанной реализации](symbols-0756.md#sym-755448)

<a id="sym-756440"></a>

## Audio::FEffectConvolutionReverb::EnqueueNewReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 126 · prototype

```
UE_API void Audio::FEffectConvolutionReverb::EnqueueNewReverb(TUniquePtr<FConvolutionReverb> InReverb,const AudioConvReverbIntrinsics::FVersionData & InVersionData)
```

[Разбор связанной реализации](symbols-0756.md#sym-755454)

<a id="sym-756441"></a>

## Audio::FEffectConvolutionReverb::DequeueNewReverb

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 127 · prototype

```
UE_API void Audio::FEffectConvolutionReverb::DequeueNewReverb()
```

[Разбор связанной реализации](symbols-0756.md#sym-755455)

<a id="sym-756442"></a>

## Audio::FEffectConvolutionReverb::IsVersionCurrent

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 129 · prototype

```
UE_API bool Audio::FEffectConvolutionReverb::IsVersionCurrent(const AudioConvReverbIntrinsics::FVersionData & InVersionData) const
```

[Разбор связанной реализации](symbols-0756.md#sym-755456)

<a id="sym-756443"></a>

## Audio::FEffectConvolutionReverb::IsChannelCountUpToDate

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EffectConvolutionReverb.h, строка 130 · prototype

```
UE_API bool Audio::FEffectConvolutionReverb::IsChannelCountUpToDate(const int32 InNumInputChannels,const int32 InNumOutputChannels) const
```

[Разбор связанной реализации](symbols-0756.md#sym-755458)

<a id="sym-756444"></a>

## Audio::FEpicSynth1Voice::FEpicSynth1Voice

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 22 · prototype

```
Audio::FEpicSynth1Voice::FEpicSynth1Voice()
```

[Разбор связанной реализации](symbols-0756.md#sym-755460)

<a id="sym-756445"></a>

## Audio::FEpicSynth1Voice::~FEpicSynth1Voice

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 23 · prototype

```
Audio::FEpicSynth1Voice::~FEpicSynth1Voice()
```

[Разбор связанной реализации](symbols-0756.md#sym-755461)

<a id="sym-756446"></a>

## Audio::FEpicSynth1Voice::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 25 · prototype

```
void Audio::FEpicSynth1Voice::Init(FEpicSynth1 * InParentSynth,const int32 InVoiceId)
```

[Разбор связанной реализации](symbols-0756.md#sym-755462)

<a id="sym-756447"></a>

## Audio::FEpicSynth1Voice::Reset

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 26 · prototype

```
void Audio::FEpicSynth1Voice::Reset()
```

[Разбор связанной реализации](symbols-0756.md#sym-755468)

<a id="sym-756448"></a>

## Audio::FEpicSynth1Voice::NoteOn

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 28 · prototype

```
void Audio::FEpicSynth1Voice::NoteOn(const uint32 InMidiNote,const float InVelocity,const float InDurationSec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755469)

<a id="sym-756449"></a>

## Audio::FEpicSynth1Voice::NoteOff

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 29 · prototype

```
void Audio::FEpicSynth1Voice::NoteOff(const uint32 InMidiNote,const bool bAllNotesOff=false)
```

[Разбор связанной реализации](symbols-0756.md#sym-755470)

<a id="sym-756450"></a>

## Audio::FEpicSynth1Voice::Kill

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 30 · prototype

```
void Audio::FEpicSynth1Voice::Kill()
```

[Разбор связанной реализации](symbols-0756.md#sym-755471)

<a id="sym-756451"></a>

## Audio::FEpicSynth1Voice::Shutdown

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 31 · prototype

```
void Audio::FEpicSynth1Voice::Shutdown()
```

[Разбор связанной реализации](symbols-0756.md#sym-755472)

<a id="sym-756452"></a>

## Audio::FEpicSynth1Voice::IsFinished

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 33 · function

```
bool Audio::FEpicSynth1Voice::IsFinished() const
```

AST · строки 33–33

```
33 Возвращает bIsFinished
```

<a id="sym-756453"></a>

## Audio::FEpicSynth1Voice::IsActive

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 34 · function

```
bool Audio::FEpicSynth1Voice::IsActive() const
```

AST · строки 34–34

```
34 Возвращает bIsActive
```

<a id="sym-756454"></a>

## Audio::FEpicSynth1Voice::GetGeneration

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 36 · function

```
uint32 Audio::FEpicSynth1Voice::GetGeneration() const
```

AST · строки 36–36

```
36 Возвращает VoiceGeneration
```

<a id="sym-756455"></a>

## Audio::FEpicSynth1Voice::GetMidiNote

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 37 · function

```
int32 Audio::FEpicSynth1Voice::GetMidiNote() const
```

AST · строки 37–37

```
37 Возвращает MidiNote
```

<a id="sym-756456"></a>

## Audio::FEpicSynth1Voice::SetLFOPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 38 · prototype

```
void Audio::FEpicSynth1Voice::SetLFOPatch(const int32 InLFOIndex,const ESynthLFOPatchType InPatchType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755473)

<a id="sym-756457"></a>

## Audio::FEpicSynth1Voice::SetEnvModPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 39 · prototype

```
void Audio::FEpicSynth1Voice::SetEnvModPatch(const ESynthModEnvPatch InPatchType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755474)

<a id="sym-756458"></a>

## Audio::FEpicSynth1Voice::SetEnvModBiasPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 40 · prototype

```
void Audio::FEpicSynth1Voice::SetEnvModBiasPatch(const ESynthModEnvBiasPatch InPatchType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755475)

<a id="sym-756459"></a>

## Audio::FEpicSynth1Voice::Generate

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 42 · prototype

```
void Audio::FEpicSynth1Voice::Generate(float InSamples[2])
```

Реализация для этой записи пока не установлена.

<a id="sym-756460"></a>

## Audio::FEpicSynth1Voice::ClearPatches

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 44 · prototype

```
void Audio::FEpicSynth1Voice::ClearPatches()
```

[Разбор связанной реализации](symbols-0756.md#sym-755465)

<a id="sym-756461"></a>

## Audio::FEpicSynth1Voice::CreatePatch

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 45 · prototype

```
bool Audio::FEpicSynth1Voice::CreatePatch(const FPatchId PatchId,const ESynth1PatchSource PatchSource,const TArray<FSynth1PatchCable> & PatchCables,const bool bEnableByDefault)
```

[Разбор связанной реализации](symbols-0756.md#sym-755466)

<a id="sym-756462"></a>

## Audio::FEpicSynth1Voice::SetEnablePatch

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 46 · prototype

```
bool Audio::FEpicSynth1Voice::SetEnablePatch(const FPatchId PatchId,const bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0756.md#sym-755467)

<a id="sym-756463"></a>

## Audio::FEpicSynth1Voice::GetPatchSource

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 50 · prototype

```
FPatchSource Audio::FEpicSynth1Voice::GetPatchSource(ESynth1PatchSource PatchSource)
```

[Разбор связанной реализации](symbols-0756.md#sym-755463)

<a id="sym-756464"></a>

## Audio::FEpicSynth1Voice::GetPatchDestinations

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 51 · prototype

```
void Audio::FEpicSynth1Voice::GetPatchDestinations(ESynth1PatchDestination PatchDestination,TArray<FPatchDestination> & Destinations)
```

[Разбор связанной реализации](symbols-0756.md#sym-755464)

<a id="sym-756465"></a>

## Audio::FEpicSynth1::FEpicSynth1

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 108 · prototype

```
Audio::FEpicSynth1::FEpicSynth1()
```

[Разбор связанной реализации](symbols-0756.md#sym-755477)

<a id="sym-756466"></a>

## Audio::FEpicSynth1::~FEpicSynth1

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 109 · prototype

```
Audio::FEpicSynth1::~FEpicSynth1()
```

[Разбор связанной реализации](symbols-0756.md#sym-755478)

<a id="sym-756467"></a>

## Audio::FEpicSynth1::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 111 · prototype

```
void Audio::FEpicSynth1::Init(const float InSampleRate,const int32 InMaxVoices)
```

[Разбор связанной реализации](symbols-0756.md#sym-755479)

<a id="sym-756468"></a>

## Audio::FEpicSynth1::SetMonoMode

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 114 · prototype

```
void Audio::FEpicSynth1::SetMonoMode(const bool bIsMono)
```

[Разбор связанной реализации](symbols-0756.md#sym-755480)

Комментарий исходника

```
Set the synth to be in mono mode
```

<a id="sym-756469"></a>

## Audio::FEpicSynth1::NoteOn

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 117 · prototype

```
void Audio::FEpicSynth1::NoteOn(const uint32 InMidiNote,const float InVelocity,const float Duration=-1.0f)
```

[Разбор связанной реализации](symbols-0756.md#sym-755482)

Комментарий исходника

```
Plays a note with the given midi note and midi velocity
```

<a id="sym-756470"></a>

## Audio::FEpicSynth1::NoteOff

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 120 · prototype

```
void Audio::FEpicSynth1::NoteOff(const uint32 InMidiNote,const bool bAllNotesOff=false,const bool bKillAllNotes=false)
```

[Разбор связанной реализации](symbols-0756.md#sym-755483)

Комментарий исходника

```
Turns the note off (triggers release envelope)
```

<a id="sym-756471"></a>

## Audio::FEpicSynth1::SetOscType

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 123 · prototype

```
void Audio::FEpicSynth1::SetOscType(const int32 InOscIndex,const EOsc::Type InOscType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755484)

Комментарий исходника

```
Oscillator setting
```

<a id="sym-756472"></a>

## Audio::FEpicSynth1::SetOscGain

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 124 · prototype

```
void Audio::FEpicSynth1::SetOscGain(const int32 InOscIndex,const float InGain)
```

[Разбор связанной реализации](symbols-0756.md#sym-755485)

<a id="sym-756473"></a>

## Audio::FEpicSynth1::SetOscGainMod

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 125 · prototype

```
void Audio::FEpicSynth1::SetOscGainMod(const int32 InOscIndex,const float InGain)
```

[Разбор связанной реализации](symbols-0756.md#sym-755486)

<a id="sym-756474"></a>

## Audio::FEpicSynth1::SetOscDetune

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 126 · prototype

```
void Audio::FEpicSynth1::SetOscDetune(const int32 InOscIndex,const float InDetuneFreq)
```

[Разбор связанной реализации](symbols-0756.md#sym-755487)

<a id="sym-756475"></a>

## Audio::FEpicSynth1::SetOscOctave

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 127 · prototype

```
void Audio::FEpicSynth1::SetOscOctave(const int32 InOscIndex,const float InOctave)
```

[Разбор связанной реализации](symbols-0756.md#sym-755488)

<a id="sym-756476"></a>

## Audio::FEpicSynth1::SetOscSemitones

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 128 · prototype

```
void Audio::FEpicSynth1::SetOscSemitones(const int32 InOscIndex,const float InSemitones)
```

[Разбор связанной реализации](symbols-0756.md#sym-755489)

<a id="sym-756477"></a>

## Audio::FEpicSynth1::SetOscCents

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 129 · prototype

```
void Audio::FEpicSynth1::SetOscCents(const int32 InOscIndex,const float InCents)
```

[Разбор связанной реализации](symbols-0756.md#sym-755490)

<a id="sym-756478"></a>

## Audio::FEpicSynth1::SetOscPitchBend

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 130 · prototype

```
void Audio::FEpicSynth1::SetOscPitchBend(const int32 InOscIndex,const float InPitchBend)
```

[Разбор связанной реализации](symbols-0756.md#sym-755491)

<a id="sym-756479"></a>

## Audio::FEpicSynth1::SetOscPulseWidth

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 131 · prototype

```
void Audio::FEpicSynth1::SetOscPulseWidth(const int32 InOscIndex,const float InPulseWidth)
```

[Разбор связанной реализации](symbols-0756.md#sym-755493)

<a id="sym-756480"></a>

## Audio::FEpicSynth1::SetOscPortamento

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 132 · prototype

```
void Audio::FEpicSynth1::SetOscPortamento(const float InPortamento)
```

[Разбор связанной реализации](symbols-0756.md#sym-755492)

<a id="sym-756481"></a>

## Audio::FEpicSynth1::SetOscSpread

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 133 · prototype

```
void Audio::FEpicSynth1::SetOscSpread(const float InSpread)
```

[Разбор связанной реализации](symbols-0756.md#sym-755494)

<a id="sym-756482"></a>

## Audio::FEpicSynth1::SetOscUnison

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 134 · prototype

```
void Audio::FEpicSynth1::SetOscUnison(const bool bInUnison)
```

[Разбор связанной реализации](symbols-0756.md#sym-755495)

<a id="sym-756483"></a>

## Audio::FEpicSynth1::SetOscSync

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 135 · prototype

```
void Audio::FEpicSynth1::SetOscSync(const bool bIsSync)
```

[Разбор связанной реализации](symbols-0756.md#sym-755496)

<a id="sym-756484"></a>

## Audio::FEpicSynth1::SetFilterAlgorithm

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 138 · prototype

```
void Audio::FEpicSynth1::SetFilterAlgorithm(const ESynthFilterAlgorithm FilterAlgorithm)
```

[Разбор связанной реализации](symbols-0756.md#sym-755505)

Комментарий исходника

```
Filter setting
```

<a id="sym-756485"></a>

## Audio::FEpicSynth1::SetFilterType

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 139 · prototype

```
void Audio::FEpicSynth1::SetFilterType(const EFilter::Type FilterType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755506)

<a id="sym-756486"></a>

## Audio::FEpicSynth1::SetFilterFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 140 · prototype

```
void Audio::FEpicSynth1::SetFilterFrequency(const float InFilterFrequency)
```

[Разбор связанной реализации](symbols-0756.md#sym-755507)

<a id="sym-756487"></a>

## Audio::FEpicSynth1::SetFilterFrequencyMod

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 141 · prototype

```
void Audio::FEpicSynth1::SetFilterFrequencyMod(const float InFilterFrequencyModulation)
```

[Разбор связанной реализации](symbols-0756.md#sym-755508)

<a id="sym-756488"></a>

## Audio::FEpicSynth1::SetFilterQ

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 142 · prototype

```
void Audio::FEpicSynth1::SetFilterQ(const float InFilterQ)
```

[Разбор связанной реализации](symbols-0756.md#sym-755509)

<a id="sym-756489"></a>

## Audio::FEpicSynth1::SetFilterQMod

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 143 · prototype

```
void Audio::FEpicSynth1::SetFilterQMod(const float InFilterQModulation)
```

[Разбор связанной реализации](symbols-0756.md#sym-755510)

<a id="sym-756490"></a>

## Audio::FEpicSynth1::SetLFOType

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 146 · prototype

```
void Audio::FEpicSynth1::SetLFOType(const int32 LFOIndex,const ELFO::Type InLFOType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755497)

Комментарий исходника

```
LFO setting
```

<a id="sym-756491"></a>

## Audio::FEpicSynth1::SetLFOMode

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 147 · prototype

```
void Audio::FEpicSynth1::SetLFOMode(const int32 LFOIndex,const ELFOMode::Type InLFOMode)
```

[Разбор связанной реализации](symbols-0756.md#sym-755498)

<a id="sym-756492"></a>

## Audio::FEpicSynth1::SetLFOPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 148 · prototype

```
void Audio::FEpicSynth1::SetLFOPatch(const int32 LFOIndex,const ESynthLFOPatchType InRouteType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755499)

<a id="sym-756493"></a>

## Audio::FEpicSynth1::SetLFOGain

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 149 · prototype

```
void Audio::FEpicSynth1::SetLFOGain(const int32 LFOIndex,const float InLFOGain)
```

[Разбор связанной реализации](symbols-0756.md#sym-755500)

<a id="sym-756494"></a>

## Audio::FEpicSynth1::SetLFOGainMod

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 150 · prototype

```
void Audio::FEpicSynth1::SetLFOGainMod(const int32 LFOIndex,const float InLFOGainMod)
```

[Разбор связанной реализации](symbols-0756.md#sym-755501)

<a id="sym-756495"></a>

## Audio::FEpicSynth1::SetLFOFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 151 · prototype

```
void Audio::FEpicSynth1::SetLFOFrequency(const int32 LFOIndex,const float InLFOFrequency)
```

[Разбор связанной реализации](symbols-0756.md#sym-755502)

<a id="sym-756496"></a>

## Audio::FEpicSynth1::SetLFOFrequencyMod

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 152 · prototype

```
void Audio::FEpicSynth1::SetLFOFrequencyMod(const int32 LFOIndex,const float InLFOFrequencyMod)
```

[Разбор связанной реализации](symbols-0756.md#sym-755503)

<a id="sym-756497"></a>

## Audio::FEpicSynth1::SetLFOPulseWidth

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 153 · prototype

```
void Audio::FEpicSynth1::SetLFOPulseWidth(const int32 LFOIndex,const float InPulseWidth)
```

[Разбор связанной реализации](symbols-0756.md#sym-755504)

<a id="sym-756498"></a>

## Audio::FEpicSynth1::SetEnvAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 156 · prototype

```
void Audio::FEpicSynth1::SetEnvAttackTime(const float InAttackTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755513)

Комментарий исходника

```
Envelope setting
```

<a id="sym-756499"></a>

## Audio::FEpicSynth1::SetEnvDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 157 · prototype

```
void Audio::FEpicSynth1::SetEnvDecayTime(const float InDecayTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755514)

<a id="sym-756500"></a>

## Audio::FEpicSynth1::SetEnvSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 158 · prototype

```
void Audio::FEpicSynth1::SetEnvSustainGain(const float InSustainGain)
```

[Разбор связанной реализации](symbols-0756.md#sym-755515)

<a id="sym-756501"></a>

## Audio::FEpicSynth1::SetEnvReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 159 · prototype

```
void Audio::FEpicSynth1::SetEnvReleaseTime(const float InReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755516)

<a id="sym-756502"></a>

## Audio::FEpicSynth1::SetEnvLegatoEnabled

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 160 · prototype

```
void Audio::FEpicSynth1::SetEnvLegatoEnabled(const bool bIsLegatoEnabled)
```

[Разбор связанной реализации](symbols-0756.md#sym-755517)

<a id="sym-756503"></a>

## Audio::FEpicSynth1::SetEnvRetriggerMode

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 161 · prototype

```
void Audio::FEpicSynth1::SetEnvRetriggerMode(const bool bIsRetriggerMode)
```

[Разбор связанной реализации](symbols-0756.md#sym-755518)

<a id="sym-756504"></a>

## Audio::FEpicSynth1::SetModEnvPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 164 · prototype

```
void Audio::FEpicSynth1::SetModEnvPatch(const ESynthModEnvPatch InPatchType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755519)

Комментарий исходника

```
Modulation Envelope Setting
```

<a id="sym-756505"></a>

## Audio::FEpicSynth1::SetModEnvBiasPatch

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 165 · prototype

```
void Audio::FEpicSynth1::SetModEnvBiasPatch(const ESynthModEnvBiasPatch InPatchType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755520)

<a id="sym-756506"></a>

## Audio::FEpicSynth1::SetModEnvInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 166 · prototype

```
void Audio::FEpicSynth1::SetModEnvInvert(const bool bInInvert)
```

[Разбор связанной реализации](symbols-0756.md#sym-755521)

<a id="sym-756507"></a>

## Audio::FEpicSynth1::SetModEnvBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 167 · prototype

```
void Audio::FEpicSynth1::SetModEnvBiasInvert(const bool bInInvert)
```

[Разбор связанной реализации](symbols-0756.md#sym-755522)

<a id="sym-756508"></a>

## Audio::FEpicSynth1::SetModEnvDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 168 · prototype

```
void Audio::FEpicSynth1::SetModEnvDepth(const float InDepth)
```

[Разбор связанной реализации](symbols-0756.md#sym-755523)

<a id="sym-756509"></a>

## Audio::FEpicSynth1::SetModEnvAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 169 · prototype

```
void Audio::FEpicSynth1::SetModEnvAttackTime(const float InAttackTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755524)

<a id="sym-756510"></a>

## Audio::FEpicSynth1::SetModEnvDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 170 · prototype

```
void Audio::FEpicSynth1::SetModEnvDecayTime(const float InDecayTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755525)

<a id="sym-756511"></a>

## Audio::FEpicSynth1::SetModEnvSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 171 · prototype

```
void Audio::FEpicSynth1::SetModEnvSustainGain(const float InSustainGain)
```

[Разбор связанной реализации](symbols-0756.md#sym-755526)

<a id="sym-756512"></a>

## Audio::FEpicSynth1::SetModEnvReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 172 · prototype

```
void Audio::FEpicSynth1::SetModEnvReleaseTime(const float InReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755527)

<a id="sym-756513"></a>

## Audio::FEpicSynth1::SetPan

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 175 · prototype

```
void Audio::FEpicSynth1::SetPan(const float InPan)
```

[Разбор связанной реализации](symbols-0756.md#sym-755528)

Комментарий исходника

```
Pan and gain setting
```

<a id="sym-756514"></a>

## Audio::FEpicSynth1::SetGainDb

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 176 · prototype

```
void Audio::FEpicSynth1::SetGainDb(const float InGainDb)
```

[Разбор связанной реализации](symbols-0756.md#sym-755529)

<a id="sym-756515"></a>

## Audio::FEpicSynth1::SetStereoDelayIsEnabled

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 179 · prototype

```
void Audio::FEpicSynth1::SetStereoDelayIsEnabled(const bool bInIsStereoEnabled)
```

[Разбор связанной реализации](symbols-0756.md#sym-755530)

Комментарий исходника

```
Stereo Delay parameters
```

<a id="sym-756516"></a>

## Audio::FEpicSynth1::SetStereoDelayMode

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 180 · prototype

```
void Audio::FEpicSynth1::SetStereoDelayMode(EStereoDelayMode::Type InStereoDelayMode)
```

[Разбор связанной реализации](symbols-0756.md#sym-755531)

<a id="sym-756517"></a>

## Audio::FEpicSynth1::SetStereoDelayTimeMsec

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 181 · prototype

```
void Audio::FEpicSynth1::SetStereoDelayTimeMsec(const float InDelayTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755532)

<a id="sym-756518"></a>

## Audio::FEpicSynth1::SetStereoDelayFeedback

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 182 · prototype

```
void Audio::FEpicSynth1::SetStereoDelayFeedback(const float InDelayFeedback)
```

[Разбор связанной реализации](symbols-0756.md#sym-755533)

<a id="sym-756519"></a>

## Audio::FEpicSynth1::SetStereoDelayRatio

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 183 · prototype

```
void Audio::FEpicSynth1::SetStereoDelayRatio(const float InDelayRatio)
```

[Разбор связанной реализации](symbols-0756.md#sym-755534)

<a id="sym-756520"></a>

## Audio::FEpicSynth1::SetStereoDelayWetLevel

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 184 · prototype

```
void Audio::FEpicSynth1::SetStereoDelayWetLevel(const float InDelayWetLevel)
```

[Разбор связанной реализации](symbols-0756.md#sym-755535)

<a id="sym-756521"></a>

## Audio::FEpicSynth1::SetChorusEnabled

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 187 · prototype

```
void Audio::FEpicSynth1::SetChorusEnabled(const bool bInIsChorusEnabled)
```

[Разбор связанной реализации](symbols-0756.md#sym-755536)

Комментарий исходника

```
Chorus parameters
```

<a id="sym-756522"></a>

## Audio::FEpicSynth1::SetChorusDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 188 · prototype

```
void Audio::FEpicSynth1::SetChorusDepth(const EChorusDelays::Type InType,const float InDepth)
```

[Разбор связанной реализации](symbols-0756.md#sym-755537)

<a id="sym-756523"></a>

## Audio::FEpicSynth1::SetChorusFeedback

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 189 · prototype

```
void Audio::FEpicSynth1::SetChorusFeedback(const EChorusDelays::Type InType,const float InFeedback)
```

[Разбор связанной реализации](symbols-0756.md#sym-755538)

<a id="sym-756524"></a>

## Audio::FEpicSynth1::SetChorusFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 190 · prototype

```
void Audio::FEpicSynth1::SetChorusFrequency(const EChorusDelays::Type InType,const float InFrequency)
```

[Разбор связанной реализации](symbols-0756.md#sym-755539)

<a id="sym-756525"></a>

## Audio::FEpicSynth1::ClearPatches

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 192 · prototype

```
void Audio::FEpicSynth1::ClearPatches()
```

[Разбор связанной реализации](symbols-0756.md#sym-755540)

<a id="sym-756526"></a>

## Audio::FEpicSynth1::CreatePatch

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 193 · prototype

```
FPatchId Audio::FEpicSynth1::CreatePatch(const ESynth1PatchSource PatchSource,const TArray<FSynth1PatchCable> & PatchCables,const bool bEnableByDefault)
```

[Разбор связанной реализации](symbols-0756.md#sym-755541)

<a id="sym-756527"></a>

## Audio::FEpicSynth1::SetEnablePatch

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 194 · prototype

```
bool Audio::FEpicSynth1::SetEnablePatch(const FPatchId PatchId,bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0756.md#sym-755542)

<a id="sym-756528"></a>

## Audio::FEpicSynth1::GenerateFrame

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 197 · prototype

```
void Audio::FEpicSynth1::GenerateFrame(float * OutFrame)
```

[Разбор связанной реализации](symbols-0756.md#sym-755543)

Комментарий исходника

```
Generate the next frame of audio
```

<a id="sym-756529"></a>

## Audio::FEpicSynth1::SwitchFilter

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 201 · prototype

```
void Audio::FEpicSynth1::SwitchFilter()
```

[Разбор связанной реализации](symbols-0756.md#sym-755512)

<a id="sym-756530"></a>

## Audio::FEpicSynth1::GetOldestPlayingId

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 202 · prototype

```
uint32 Audio::FEpicSynth1::GetOldestPlayingId()
```

[Разбор связанной реализации](symbols-0756.md#sym-755511)

<a id="sym-756531"></a>

## Audio::FEpicSynth1::StopAllVoicesExceptNewest

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1.h, строка 203 · prototype

```
void Audio::FEpicSynth1::StopAllVoicesExceptNewest()
```

[Разбор связанной реализации](symbols-0756.md#sym-755481)

<a id="sym-756532"></a>

## FSynth1PatchCable::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1Types.h, строка 147 · prototype

```
FSynth1PatchCable::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-756533"></a>

## FPatchId::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Public/EpicSynth1Types.h, строка 161 · prototype

```
FPatchId::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-756534"></a>

## Audio::FFlexiverbSettings::FFlexiverbSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Public/Flexiverb.h, строка 28 · function

```
Audio::FFlexiverbSettings::FFlexiverbSettings()
```

AST · строки 28–34

```
29 Инициализирует — : Complexity(4) , DecayTime(6.0f) , PreDelay(6.0f) , RoomDampening(220.0f)
33 Пустое тело функции.
```

<a id="sym-756535"></a>

## Audio::FFlexiverb::FFlexiverb

Plugins/Runtime/Synthesis/Source/Synthesis/Public/Flexiverb.h, строка 52 · prototype

```
Audio::FFlexiverb::FFlexiverb()
```

[Разбор связанной реализации](symbols-0756.md#sym-755664)

<a id="sym-756536"></a>

## Audio::FFlexiverb::~FFlexiverb

Plugins/Runtime/Synthesis/Source/Synthesis/Public/Flexiverb.h, строка 53 · prototype

```
Audio::FFlexiverb::~FFlexiverb()
```

[Разбор связанной реализации](symbols-0756.md#sym-755665)

<a id="sym-756537"></a>

## Audio::FFlexiverb::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Public/Flexiverb.h, строка 56 · prototype

```
void Audio::FFlexiverb::Init(const int32 InSampleRate,const FFlexiverbSettings Settings=FFlexiverbSettings ())
```

[Разбор связанной реализации](symbols-0756.md#sym-755666)

Комментарий исходника

```
Initialize the reverb with the given sample rate and initial settings.
```

<a id="sym-756538"></a>

## Audio::FFlexiverb::SetSettings

Plugins/Runtime/Synthesis/Source/Synthesis/Public/Flexiverb.h, строка 59 · prototype

```
void Audio::FFlexiverb::SetSettings(const FFlexiverbSettings & InSettings)
```

[Разбор связанной реализации](symbols-0756.md#sym-755667)

Комментарий исходника

```
Updates the current settings of this reverb.
```

<a id="sym-756539"></a>

## Audio::FFlexiverb::ProcessAudioFrame

Plugins/Runtime/Synthesis/Source/Synthesis/Public/Flexiverb.h, строка 62 · prototype

```
void Audio::FFlexiverb::ProcessAudioFrame(const float * InBuffer,const int32 InChannels,float * OutBuffer,const int32 OutChannels)
```

[Разбор связанной реализации](symbols-0756.md#sym-755670)

Комментарий исходника

```
Process a single audio frame.
```

<a id="sym-756540"></a>

## Audio::FFlexiverb::Update

Plugins/Runtime/Synthesis/Source/Synthesis/Public/Flexiverb.h, строка 66 · prototype

```
void Audio::FFlexiverb::Update()
```

[Разбор связанной реализации](symbols-0756.md#sym-755668)

Комментарий исходника

```
Calculates coefficients based on the current settings.
```

<a id="sym-756541"></a>

## Audio::FFlexiverb::UpdateComplexity

Plugins/Runtime/Synthesis/Source/Synthesis/Public/Flexiverb.h, строка 69 · prototype

```
void Audio::FFlexiverb::UpdateComplexity(const int32 Complexity)
```

[Разбор связанной реализации](symbols-0756.md#sym-755669)

Комментарий исходника

```
Manage memory associated with our FDN.
```

<a id="sym-756542"></a>

## Audio::FMonoWaveTable::FMonoWaveTable

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 17 · prototype

```
Audio::FMonoWaveTable::FMonoWaveTable()
```

[Разбор связанной реализации](symbols-0756.md#sym-755671)

<a id="sym-756543"></a>

## Audio::FMonoWaveTable::~FMonoWaveTable

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 18 · prototype

```
Audio::FMonoWaveTable::~FMonoWaveTable()
```

[Разбор связанной реализации](symbols-0756.md#sym-755672)

<a id="sym-756544"></a>

## Audio::FMonoWaveTable::Init

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 20 · prototype

```
void Audio::FMonoWaveTable::Init(int32 & InSampleRate,DefaultWaveTableIndexType InNumTableElements,float InWaveTableResolution)
```

[Разбор связанной реализации](symbols-0756.md#sym-755673)

<a id="sym-756545"></a>

## Audio::FMonoWaveTable::NoteOn

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 21 · prototype

```
void Audio::FMonoWaveTable::NoteOn(float InFrequency,float Velocity=1.0f)
```

[Разбор связанной реализации](symbols-0756.md#sym-755675)

<a id="sym-756546"></a>

## Audio::FMonoWaveTable::NoteOff

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 22 · prototype

```
void Audio::FMonoWaveTable::NoteOff(float InFrequency)
```

[Разбор связанной реализации](symbols-0756.md#sym-755676)

<a id="sym-756547"></a>

## Audio::FMonoWaveTable::GetWaveTableResolution

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 25 · function

```
float Audio::FMonoWaveTable::GetWaveTableResolution()
```

AST · строки 25–25

```
25 Возвращает WaveTableResolution
```

<a id="sym-756548"></a>

## Audio::FMonoWaveTable::UpdateWaveTable

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 26 · prototype

```
void Audio::FMonoWaveTable::UpdateWaveTable(DefaultWaveTableIndexType Index,const TArray<float> & InTable)
```

[Разбор связанной реализации](symbols-0756.md#sym-755674)

<a id="sym-756549"></a>

## Audio::FMonoWaveTable::SetFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 27 · function

```
void Audio::FMonoWaveTable::SetFrequency(float InFrequencyHz)
```

Выполняет присваивание FrequencyInHz из InFrequencyHz. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в FrequencyInHz значение InFrequencyHz
```

<a id="sym-756550"></a>

## Audio::FMonoWaveTable::SetFrequencyOffset

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 28 · function

```
void Audio::FMonoWaveTable::SetFrequencyOffset(float InFrequencyCents)
```

Выполняет присваивание PitchOffsetCents из InFrequencyCents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в PitchOffsetCents значение InFrequencyCents
```

<a id="sym-756551"></a>

## Audio::FMonoWaveTable::SetPosition

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 29 · function

```
void Audio::FMonoWaveTable::SetPosition(float InPosition)
```

AST · строки 29–29

```
29 Записывает в WaveTablePosition значение FMath::Clamp(InPosition, 0.0f, 1.0f)
```

<a id="sym-756552"></a>

## Audio::FMonoWaveTable::SetLpfFreq

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 32 · function

```
void Audio::FMonoWaveTable::SetLpfFreq(float InNewFrequency)
```

Выполняет присваивание LPFBaseFreqHz из InNewFrequency. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в LPFBaseFreqHz значение InNewFrequency
```

<a id="sym-756553"></a>

## Audio::FMonoWaveTable::SetLpfRes

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 33 · function

```
void Audio::FMonoWaveTable::SetLpfRes(float InNewQ)
```

Передаёт управление LPF.SetQ с аргументами InNewQ. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает LPF.SetQ(InNewQ)
```

<a id="sym-756554"></a>

## Audio::FMonoWaveTable::SetPosLFOFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 37 · prototype

```
void Audio::FMonoWaveTable::SetPosLFOFrequency(const float InPosLFOFrequency)
```

[Разбор связанной реализации](symbols-0756.md#sym-755680)

Комментарий исходника

```
LFO setting
Table Position
```

<a id="sym-756555"></a>

## Audio::FMonoWaveTable::SetPosLFODepth

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 38 · prototype

```
void Audio::FMonoWaveTable::SetPosLFODepth(const float InPosLFODepth)
```

[Разбор связанной реализации](symbols-0756.md#sym-755681)

<a id="sym-756556"></a>

## Audio::FMonoWaveTable::SetPosLFOType

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 39 · prototype

```
void Audio::FMonoWaveTable::SetPosLFOType(const ELFO::Type InPosLFOType)
```

[Разбор связанной реализации](symbols-0756.md#sym-755682)

<a id="sym-756557"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 43 · prototype

```
void Audio::FMonoWaveTable::SetAmpEnvelopeAttackTime(const float InAttackTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755683)

Комментарий исходника

```
Envelope setting
Amp
```

<a id="sym-756558"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 44 · prototype

```
void Audio::FMonoWaveTable::SetAmpEnvelopeDecayTime(const float InDecayTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755684)

<a id="sym-756559"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 45 · prototype

```
void Audio::FMonoWaveTable::SetAmpEnvelopeSustainGain(const float InSustainGain)
```

[Разбор связанной реализации](symbols-0756.md#sym-755685)

<a id="sym-756560"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 46 · prototype

```
void Audio::FMonoWaveTable::SetAmpEnvelopeReleaseTime(const float InReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755686)

<a id="sym-756561"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 47 · prototype

```
void Audio::FMonoWaveTable::SetAmpEnvelopeInvert(const bool bInInvert)
```

[Разбор связанной реализации](symbols-0756.md#sym-755687)

<a id="sym-756562"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 48 · prototype

```
void Audio::FMonoWaveTable::SetAmpEnvelopeBiasInvert(const bool bInBiasInvert)
```

[Разбор связанной реализации](symbols-0756.md#sym-755688)

<a id="sym-756563"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 49 · prototype

```
void Audio::FMonoWaveTable::SetAmpEnvelopeDepth(const float InDepth)
```

[Разбор связанной реализации](symbols-0756.md#sym-755689)

<a id="sym-756564"></a>

## Audio::FMonoWaveTable::SetAmpEnvelopeBiasDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 50 · prototype

```
void Audio::FMonoWaveTable::SetAmpEnvelopeBiasDepth(const float InDepth)
```

[Разбор связанной реализации](symbols-0756.md#sym-755690)

<a id="sym-756565"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopeAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 53 · prototype

```
void Audio::FMonoWaveTable::SetFilterEnvelopeAttackTime(const float InAttackTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755691)

Комментарий исходника

```
Filter
```

<a id="sym-756566"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopenDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 54 · prototype

```
void Audio::FMonoWaveTable::SetFilterEnvelopenDecayTime(const float InDecayTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755692)

<a id="sym-756567"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopeSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 55 · prototype

```
void Audio::FMonoWaveTable::SetFilterEnvelopeSustainGain(const float InSustainGain)
```

[Разбор связанной реализации](symbols-0756.md#sym-755693)

<a id="sym-756568"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopeReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 56 · prototype

```
void Audio::FMonoWaveTable::SetFilterEnvelopeReleaseTime(const float InReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755694)

<a id="sym-756569"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopeInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 57 · prototype

```
void Audio::FMonoWaveTable::SetFilterEnvelopeInvert(const bool bInInvert)
```

[Разбор связанной реализации](symbols-0756.md#sym-755695)

<a id="sym-756570"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopeBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 58 · prototype

```
void Audio::FMonoWaveTable::SetFilterEnvelopeBiasInvert(const bool bInBiasInvert)
```

[Разбор связанной реализации](symbols-0756.md#sym-755696)

<a id="sym-756571"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopeDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 59 · prototype

```
void Audio::FMonoWaveTable::SetFilterEnvelopeDepth(const float InDepth)
```

[Разбор связанной реализации](symbols-0756.md#sym-755697)

<a id="sym-756572"></a>

## Audio::FMonoWaveTable::SetFilterEnvelopeBiasDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 60 · prototype

```
void Audio::FMonoWaveTable::SetFilterEnvelopeBiasDepth(const float InDepth)
```

[Разбор связанной реализации](symbols-0756.md#sym-755698)

<a id="sym-756573"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeAttackTime

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 63 · prototype

```
void Audio::FMonoWaveTable::SetPositionEnvelopeAttackTime(const float InAttackTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755699)

Комментарий исходника

```
Table Position
```

<a id="sym-756574"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeDecayTime

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 64 · prototype

```
void Audio::FMonoWaveTable::SetPositionEnvelopeDecayTime(const float InDecayTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755700)

<a id="sym-756575"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeSustainGain

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 65 · prototype

```
void Audio::FMonoWaveTable::SetPositionEnvelopeSustainGain(const float InSustainGain)
```

[Разбор связанной реализации](symbols-0756.md#sym-755701)

<a id="sym-756576"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeReleaseTime

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 66 · prototype

```
void Audio::FMonoWaveTable::SetPositionEnvelopeReleaseTime(const float InReleaseTimeMsec)
```

[Разбор связанной реализации](symbols-0756.md#sym-755702)

<a id="sym-756577"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 67 · prototype

```
void Audio::FMonoWaveTable::SetPositionEnvelopeInvert(const bool bInInvert)
```

[Разбор связанной реализации](symbols-0756.md#sym-755703)

<a id="sym-756578"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeBiasInvert

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 68 · prototype

```
void Audio::FMonoWaveTable::SetPositionEnvelopeBiasInvert(const bool bInBiasInvert)
```

[Разбор связанной реализации](symbols-0756.md#sym-755704)

<a id="sym-756579"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 69 · prototype

```
void Audio::FMonoWaveTable::SetPositionEnvelopeDepth(const float InDepth)
```

[Разбор связанной реализации](symbols-0756.md#sym-755705)

<a id="sym-756580"></a>

## Audio::FMonoWaveTable::SetPositionEnvelopeBiasDepth

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 70 · prototype

```
void Audio::FMonoWaveTable::SetPositionEnvelopeBiasDepth(const float InDepth)
```

[Разбор связанной реализации](symbols-0756.md#sym-755706)

<a id="sym-756581"></a>

## Audio::FMonoWaveTable::SetSustainPedalPressed

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 73 · prototype

```
void Audio::FMonoWaveTable::SetSustainPedalPressed(bool bInSustainPedalState)
```

[Разбор связанной реализации](symbols-0756.md#sym-755707)

Комментарий исходника

```
Performance
```

<a id="sym-756582"></a>

## Audio::FMonoWaveTable::OnGenerateAudio

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 77 · prototype

```
DefaultWaveTableIndexType Audio::FMonoWaveTable::OnGenerateAudio(float * OutAudio,DefaultWaveTableIndexType NumSamples)
```

[Разбор связанной реализации](symbols-0756.md#sym-755677)

Комментарий исходника

```
Generate the next frame of audio
```

<a id="sym-756583"></a>

## Audio::FMonoWaveTable::UpdateWaveTableLookupOutput

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 123 · prototype

```
float Audio::FMonoWaveTable::UpdateWaveTableLookupOutput(float InPhaseIndex)
```

[Разбор связанной реализации](symbols-0756.md#sym-755678)

Комментарий исходника

```
helper that performs fractional indexing and wraps TableIndex
```

<a id="sym-756584"></a>

## Audio::FMonoWaveTable::GetMonoSynthOutput

Plugins/Runtime/Synthesis/Source/Synthesis/Public/MonoWaveTable.h, строка 124 · prototype

```
float Audio::FMonoWaveTable::GetMonoSynthOutput(float InTablePosition)
```

[Разбор связанной реализации](symbols-0756.md#sym-755679)

<a id="sym-756585"></a>

## USynthesisUtilitiesBlueprintFunctionLibrary::GetLogFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Public/SynthesisBlueprintUtilities.h, строка 18 · prototype

```
float USynthesisUtilitiesBlueprintFunctionLibrary::GetLogFrequency(float InLinearValue,float InDomainMin,float InDomainMax,float InRangeMin,float InRangeMax)
```

[Разбор связанной реализации](symbols-0757.md#sym-756272)

Комментарий исходника

```
Returns the log frequency of the input value. Maps linear domain and range values to log output (good for linear slider controlling frequency)
```

<a id="sym-756586"></a>

## USynthesisUtilitiesBlueprintFunctionLibrary::GetLinearFrequency

Plugins/Runtime/Synthesis/Source/Synthesis/Public/SynthesisBlueprintUtilities.h, строка 22 · prototype

```
float USynthesisUtilitiesBlueprintFunctionLibrary::GetLinearFrequency(float InLogFrequencyValue,float InDomainMin,float InDomainMax,float InRangeMin,float InRangeMax)
```

[Разбор связанной реализации](symbols-0757.md#sym-756273)

Комментарий исходника

```
Returns the log frequency of the input value. Maps linear domain and range values to log output (good for linear slider controlling frequency)
```

<a id="sym-756587"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Synthesis/Source/Synthesis/Public/SynthesisModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSynthesis,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-756588"></a>

## FSynthesisModule::StartupModule

Plugins/Runtime/Synthesis/Source/Synthesis/Public/SynthesisModule.h, строка 15 · prototype

```
void FSynthesisModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-756589"></a>

## FSynthesisModule::ShutdownModule

Plugins/Runtime/Synthesis/Source/Synthesis/Public/SynthesisModule.h, строка 16 · prototype

```
void FSynthesisModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0757.md#sym-756276)

<a id="sym-756590"></a>

## SSynth2DSlider::SLATE_BEGIN_ARGS

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 26 · function

```
SSynth2DSlider::SLATE_BEGIN_ARGS(SSynth2DSlider)
```

AST · строки 26–38

```
27 Инициализирует — : _IndentHandle(true) , _Locked(false) , _Style(&FSynthSlateStyleSet::Get()->GetWidgetStyle<FSynth2DSliderStyle>("Synth2DSliderStyle")) , _StepSize(0.01f) , _ValueX(1.f) , _ValueY(1.f) , _IsFocusable(true) , _OnMouseCaptureBegin() , _OnMouseCaptureEnd() , _OnValueChangedX() , _OnValueChangedY()
38 Пустое тело функции.
```

<a id="sym-756591"></a>

## SSynth2DSlider::SLATE_ATTRIBUTE

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 41 · prototype

```
SSynth2DSlider::SLATE_ATTRIBUTE(bool,IndentHandle)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Whether the slidable area should be indented to fit the handle.
```

<a id="sym-756592"></a>

## SSynth2DSlider::GetValueX

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 89 · prototype

```
UE_API float SSynth2DSlider::GetValueX() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756292)

Комментарий исходника

```
See the Value attribute
```

<a id="sym-756593"></a>

## SSynth2DSlider::GetValueY

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 90 · prototype

```
UE_API float SSynth2DSlider::GetValueY() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756293)

<a id="sym-756594"></a>

## SSynth2DSlider::SetValueX

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 93 · prototype

```
UE_API void SSynth2DSlider::SetValueX(const TAttribute<float> & InValueAttribute)
```

[Разбор связанной реализации](symbols-0757.md#sym-756294)

Комментарий исходника

```
See the Value attribute
```

<a id="sym-756595"></a>

## SSynth2DSlider::SetValueY

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 94 · prototype

```
UE_API void SSynth2DSlider::SetValueY(const TAttribute<float> & InValueAttribute)
```

[Разбор связанной реализации](symbols-0757.md#sym-756295)

<a id="sym-756596"></a>

## SSynth2DSlider::SetIndentHandle

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 97 · prototype

```
UE_API void SSynth2DSlider::SetIndentHandle(const TAttribute<bool> & InIndentHandle)
```

[Разбор связанной реализации](symbols-0757.md#sym-756296)

Комментарий исходника

```
See the IndentHandle attribute
```

<a id="sym-756597"></a>

## SSynth2DSlider::SetLocked

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 100 · prototype

```
UE_API void SSynth2DSlider::SetLocked(const TAttribute<bool> & InLocked)
```

[Разбор связанной реализации](symbols-0757.md#sym-756297)

Комментарий исходника

```
See the Locked attribute
```

<a id="sym-756598"></a>

## SSynth2DSlider::SetOrientation

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 103 · prototype

```
UE_API void SSynth2DSlider::SetOrientation(EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-0757.md#sym-756298)

Комментарий исходника

```
See the Orientation attribute
```

<a id="sym-756599"></a>

## SSynth2DSlider::SetSliderBarColor

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 106 · prototype

```
UE_API void SSynth2DSlider::SetSliderBarColor(FSlateColor InSliderBarColor)
```

[Разбор связанной реализации](symbols-0757.md#sym-756299)

Комментарий исходника

```
See the SliderBarColor attribute
```

<a id="sym-756600"></a>

## SSynth2DSlider::SetSliderHandleColor

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 109 · prototype

```
UE_API void SSynth2DSlider::SetSliderHandleColor(FSlateColor InSliderHandleColor)
```

[Разбор связанной реализации](symbols-0757.md#sym-756300)

Комментарий исходника

```
See the SliderHandleColor attribute
```

<a id="sym-756601"></a>

## SSynth2DSlider::SetStepSize

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 112 · prototype

```
UE_API void SSynth2DSlider::SetStepSize(const TAttribute<float> & InStepSize)
```

[Разбор связанной реализации](symbols-0757.md#sym-756301)

Комментарий исходника

```
See the StepSize attribute
```

<a id="sym-756602"></a>

## SSynth2DSlider::OnPaint

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 118 · prototype

```
UE_API int32 SSynth2DSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0757.md#sym-756278)

<a id="sym-756603"></a>

## SSynth2DSlider::ComputeDesiredSize

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 119 · prototype

```
UE_API FVector2D SSynth2DSlider::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0757.md#sym-756279)

<a id="sym-756604"></a>

## SSynth2DSlider::OnMouseButtonDown

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 120 · prototype

```
UE_API FReply SSynth2DSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0757.md#sym-756287)

<a id="sym-756605"></a>

## SSynth2DSlider::OnMouseButtonUp

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 121 · prototype

```
UE_API FReply SSynth2DSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0757.md#sym-756288)

<a id="sym-756606"></a>

## SSynth2DSlider::OnMouseMove

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 122 · prototype

```
UE_API FReply SSynth2DSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0757.md#sym-756289)

<a id="sym-756607"></a>

## SSynth2DSlider::OnKeyDown

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 123 · prototype

```
UE_API FReply SSynth2DSlider::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0757.md#sym-756284)

<a id="sym-756608"></a>

## SSynth2DSlider::OnKeyUp

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 124 · prototype

```
UE_API FReply SSynth2DSlider::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0757.md#sym-756285)

<a id="sym-756609"></a>

## SSynth2DSlider::OnFocusLost

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 125 · prototype

```
UE_API void SSynth2DSlider::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0757.md#sym-756286)

<a id="sym-756610"></a>

## SSynth2DSlider::SupportsKeyboardFocus

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 127 · prototype

```
UE_API bool SSynth2DSlider::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756282)

<a id="sym-756611"></a>

## SSynth2DSlider::IsInteractable

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 128 · prototype

```
UE_API bool SSynth2DSlider::IsInteractable() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756281)

<a id="sym-756612"></a>

## SSynth2DSlider::IsLocked

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 131 · prototype

```
UE_API bool SSynth2DSlider::IsLocked() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756280)

Комментарий исходника

```
@return Is the handle locked or not? Defaults to false
```

<a id="sym-756613"></a>

## SSynth2DSlider::CommitValue

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 140 · prototype

```
UE_API void SSynth2DSlider::CommitValue(float NewValueX,float NewValueY)
```

[Разбор связанной реализации](symbols-0757.md#sym-756290)

Комментарий исходника

```
Commits the specified slider value.

@param NewValue The value to commit.
```

<a id="sym-756614"></a>

## SSynth2DSlider::PositionToValue

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 149 · prototype

```
UE_API FVector2D SSynth2DSlider::PositionToValue(const FGeometry & MyGeometry,const FVector2D & AbsolutePosition)
```

[Разбор связанной реализации](symbols-0757.md#sym-756291)

Комментарий исходника

```
Calculates the new value based on the given absolute coordinates.

@param MyGeometry The slider's geometry.
@param AbsolutePosition The absolute position of the slider.
@return The new value.
```

<a id="sym-756615"></a>

## SSynth2DSlider::ResetControllerState

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynth2DSlider.h, строка 187 · prototype

```
void SSynth2DSlider::ResetControllerState()
```

[Разбор связанной реализации](symbols-0757.md#sym-756283)

Комментарий исходника

```
Resets controller input state. Fires delegates.
```

<a id="sym-756616"></a>

## SSynthKnob::SLATE_BEGIN_ARGS

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 21 · function

```
SSynthKnob::SLATE_BEGIN_ARGS(SSynthKnob)
```

AST · строки 21–36

```
22 Инициализирует — : _Locked(false) , _Style(&FSynthSlateStyleSet::Get()->GetWidgetStyle<FSynthKnobStyle>("SynthKnobStyle")) , _StepSize(0.01f) , _MouseSpeed(1.0f) , _MouseFineTuneSpeed(0.2f) , _Value(0.5f) , _ParameterName(FText::GetEmpty()) , _ParameterUnits(FText::GetEmpty()) , _ParameterRange(FVector2D(0.0f, 1.0f)) , _ShowParamTooltip(true) , _IsFocusable(true) , _OnMouseCaptureBegin() , _OnMouseCaptureEnd() , _OnValueChanged()
36 Пустое тело функции.
```

<a id="sym-756617"></a>

## SSynthKnob::SLATE_ATTRIBUTE

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 39 · prototype

```
SSynthKnob::SLATE_ATTRIBUTE(bool,Locked)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Whether the handle is interactive or fixed.
```

<a id="sym-756618"></a>

## SSynthKnob::GetValue

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 96 · prototype

```
float SSynthKnob::GetValue() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756316)

Комментарий исходника

```
See the Value attribute
```

<a id="sym-756619"></a>

## SSynthKnob::SetValue

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 99 · prototype

```
void SSynthKnob::SetValue(const TAttribute<float> & InValueAttribute)
```

[Разбор связанной реализации](symbols-0757.md#sym-756317)

Комментарий исходника

```
See the Value attribute
```

<a id="sym-756620"></a>

## SSynthKnob::SetLocked

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 102 · prototype

```
void SSynthKnob::SetLocked(const TAttribute<bool> & InLocked)
```

[Разбор связанной реализации](symbols-0757.md#sym-756318)

Комментарий исходника

```
See the Locked attribute
```

<a id="sym-756621"></a>

## SSynthKnob::SetStepSize

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 105 · prototype

```
void SSynthKnob::SetStepSize(const float InStepSize)
```

[Разбор связанной реализации](symbols-0757.md#sym-756319)

Комментарий исходника

```
See the StepSize attribute
```

<a id="sym-756622"></a>

## SSynthKnob::SetMouseSpeed

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 108 · prototype

```
void SSynthKnob::SetMouseSpeed(const float InMouseSpeed)
```

[Разбор связанной реализации](symbols-0757.md#sym-756320)

Комментарий исходника

```
See the MousePeed attribute
```

<a id="sym-756623"></a>

## SSynthKnob::SetMouseFineTuneSpeed

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 111 · prototype

```
void SSynthKnob::SetMouseFineTuneSpeed(const float InMouseFineTuneSpeed)
```

[Разбор связанной реализации](symbols-0757.md#sym-756321)

Комментарий исходника

```
See the MousePeed attribute
```

<a id="sym-756624"></a>

## SSynthKnob::GetMouseDownPosition

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 114 · prototype

```
FVector2D SSynthKnob::GetMouseDownPosition()
```

[Разбор связанной реализации](symbols-0757.md#sym-756322)

Комментарий исходника

```
Return the last mouse down position.
```

<a id="sym-756625"></a>

## SSynthKnob::OnPaint

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 120 · prototype

```
int32 SSynthKnob::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0757.md#sym-756303)

<a id="sym-756626"></a>

## SSynthKnob::ComputeDesiredSize

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 121 · prototype

```
FVector2D SSynthKnob::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0757.md#sym-756304)

<a id="sym-756627"></a>

## SSynthKnob::OnMouseButtonDown

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 122 · prototype

```
FReply SSynthKnob::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0757.md#sym-756312)

<a id="sym-756628"></a>

## SSynthKnob::OnMouseButtonUp

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 123 · prototype

```
FReply SSynthKnob::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0757.md#sym-756313)

<a id="sym-756629"></a>

## SSynthKnob::OnMouseMove

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 124 · prototype

```
FReply SSynthKnob::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0757.md#sym-756314)

<a id="sym-756630"></a>

## SSynthKnob::OnKeyDown

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 125 · prototype

```
FReply SSynthKnob::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0757.md#sym-756309)

<a id="sym-756631"></a>

## SSynthKnob::OnKeyUp

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 126 · prototype

```
FReply SSynthKnob::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0757.md#sym-756310)

<a id="sym-756632"></a>

## SSynthKnob::OnFocusLost

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 127 · prototype

```
void SSynthKnob::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0757.md#sym-756311)

<a id="sym-756633"></a>

## SSynthKnob::SupportsKeyboardFocus

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 128 · prototype

```
bool SSynthKnob::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756307)

<a id="sym-756634"></a>

## SSynthKnob::IsInteractable

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 129 · prototype

```
bool SSynthKnob::IsInteractable() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756306)

<a id="sym-756635"></a>

## SSynthKnob::IsLocked

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 132 · prototype

```
bool SSynthKnob::IsLocked() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756305)

Комментарий исходника

```
@return Is the handle locked or not? Defaults to false
```

<a id="sym-756636"></a>

## SSynthKnob::CommitValue

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 138 · prototype

```
void SSynthKnob::CommitValue(float NewValue)
```

[Разбор связанной реализации](symbols-0757.md#sym-756315)

Комментарий исходника

```
Commits the specified slider value.

@param NewValue The value to commit.
```

<a id="sym-756637"></a>

## SSynthKnob::ResetControllerState

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthKnob.h, строка 198 · prototype

```
void SSynthKnob::ResetControllerState()
```

[Разбор связанной реализации](symbols-0757.md#sym-756308)

Комментарий исходника

```
Resets controller input state. Fires delegates.
```

<a id="sym-756638"></a>

## SSynthTooltip::SLATE_BEGIN_ARGS

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthTooltip.h, строка 14 · function

```
SSynthTooltip::SLATE_BEGIN_ARGS(SSynthTooltip)
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-756639"></a>

## SSynthTooltip::SLATE_SLOT_ARGUMENT

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthTooltip.h, строка 16 · prototype

```
SSynthTooltip::SLATE_SLOT_ARGUMENT(SOverlay::FOverlaySlot,Slots)
```

[Одноимённые определения макроса](macros.md#macro-1815)

<a id="sym-756640"></a>

## SSynthTooltip::Construct

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthTooltip.h, строка 20 · prototype

```
void SSynthTooltip::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0757.md#sym-756324)

<a id="sym-756641"></a>

## SSynthTooltip::SetWindowContainerVisibility

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthTooltip.h, строка 21 · prototype

```
void SSynthTooltip::SetWindowContainerVisibility(bool bShowVisibility)
```

[Разбор связанной реализации](symbols-0757.md#sym-756325)

<a id="sym-756642"></a>

## SSynthTooltip::SetOverlayWindowPosition

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthTooltip.h, строка 22 · prototype

```
void SSynthTooltip::SetOverlayWindowPosition(FVector2D Position)
```

[Разбор связанной реализации](symbols-0757.md#sym-756326)

<a id="sym-756643"></a>

## SSynthTooltip::SetOverlayText

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SSynthTooltip.h, строка 23 · prototype

```
void SSynthTooltip::SetOverlayText(const FText & InText)
```

[Разбор связанной реализации](symbols-0757.md#sym-756327)

<a id="sym-756644"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 13 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnMouseCaptureBeginEventSynth2D)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMouseCaptureBeginEventSynth2D). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-756645"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnMouseCaptureEndEventSynth2D)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMouseCaptureEndEventSynth2D). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-756646"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnControllerCaptureBeginEventSynth2D)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControllerCaptureBeginEventSynth2D). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-756647"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnControllerCaptureEndEventSynth2D)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControllerCaptureEndEventSynth2D). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-756648"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 17 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnFloatValueChangedEventSynth2D,float,Value)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFloatValueChangedEventSynth2D,float,Value). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-756649"></a>

## USynth2DSlider::GetValue

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 98 · prototype

```
UE_API FVector2D USynth2DSlider::GetValue() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756338)

Комментарий исходника

```
Gets the current value of the slider.
```

<a id="sym-756650"></a>

## USynth2DSlider::SetValue

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 102 · prototype

```
UE_API void USynth2DSlider::SetValue(FVector2D InValue)
```

[Разбор связанной реализации](symbols-0757.md#sym-756339)

Комментарий исходника

```
Sets the current value of the slider.
```

<a id="sym-756651"></a>

## USynth2DSlider::SetIndentHandle

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 106 · prototype

```
UE_API void USynth2DSlider::SetIndentHandle(bool InValue)
```

[Разбор связанной реализации](symbols-0757.md#sym-756340)

Комментарий исходника

```
Sets if the slidable area should be indented to fit the handle
```

<a id="sym-756652"></a>

## USynth2DSlider::SetLocked

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 110 · prototype

```
UE_API void USynth2DSlider::SetLocked(bool InValue)
```

[Разбор связанной реализации](symbols-0757.md#sym-756341)

Комментарий исходника

```
Sets the handle to be interactive or fixed
```

<a id="sym-756653"></a>

## USynth2DSlider::SetStepSize

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 114 · prototype

```
UE_API void USynth2DSlider::SetStepSize(float InValue)
```

[Разбор связанной реализации](symbols-0757.md#sym-756342)

Комментарий исходника

```
Sets the amount to adjust the value by, when using a controller or keyboard
```

<a id="sym-756654"></a>

## USynth2DSlider::SetSliderHandleColor

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 118 · prototype

```
UE_API void USynth2DSlider::SetSliderHandleColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0757.md#sym-756343)

Комментарий исходника

```
Sets the color of the handle bar
```

<a id="sym-756655"></a>

## USynth2DSlider::SynchronizeProperties

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 121 · prototype

```
UE_API void USynth2DSlider::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0757.md#sym-756330)

Комментарий исходника

```
UWidget interface
```

<a id="sym-756656"></a>

## USynth2DSlider::ReleaseSlateResources

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 125 · prototype

```
UE_API void USynth2DSlider::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0757.md#sym-756331)

Комментарий исходника

```
UVisual interface
```

<a id="sym-756657"></a>

## USynth2DSlider::GetPaletteCategory

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 129 · prototype

```
UE_API const FText USynth2DSlider::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0757.md#sym-756344)

<a id="sym-756658"></a>

## USynth2DSlider::RebuildWidget

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 137 · prototype

```
UE_API TSharedRef<SWidget> USynth2DSlider::RebuildWidget()
```

[Разбор связанной реализации](symbols-0757.md#sym-756329)

Комментарий исходника

```
UWidget interface
```

<a id="sym-756659"></a>

## USynth2DSlider::HandleOnValueChangedX

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 140 · prototype

```
UE_API void USynth2DSlider::HandleOnValueChangedX(float InValue)
```

[Разбор связанной реализации](symbols-0757.md#sym-756332)

<a id="sym-756660"></a>

## USynth2DSlider::HandleOnValueChangedY

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 141 · prototype

```
UE_API void USynth2DSlider::HandleOnValueChangedY(float InValue)
```

[Разбор связанной реализации](symbols-0757.md#sym-756333)

<a id="sym-756661"></a>

## USynth2DSlider::HandleOnMouseCaptureBegin

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 142 · prototype

```
UE_API void USynth2DSlider::HandleOnMouseCaptureBegin()
```

[Разбор связанной реализации](symbols-0757.md#sym-756334)

<a id="sym-756662"></a>

## USynth2DSlider::HandleOnMouseCaptureEnd

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 143 · prototype

```
UE_API void USynth2DSlider::HandleOnMouseCaptureEnd()
```

[Разбор связанной реализации](symbols-0757.md#sym-756335)

<a id="sym-756663"></a>

## USynth2DSlider::HandleOnControllerCaptureBegin

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 144 · prototype

```
UE_API void USynth2DSlider::HandleOnControllerCaptureBegin()
```

[Разбор связанной реализации](symbols-0757.md#sym-756336)

<a id="sym-756664"></a>

## USynth2DSlider::HandleOnControllerCaptureEnd

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 145 · prototype

```
UE_API void USynth2DSlider::HandleOnControllerCaptureEnd()
```

[Разбор связанной реализации](symbols-0757.md#sym-756337)

<a id="sym-756665"></a>

## USynth2DSlider::PROPERTY_BINDING_IMPLEMENTATION

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 148 · prototype

```
USynth2DSlider::PROPERTY_BINDING_IMPLEMENTATION(float,ValueX)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-756666"></a>

## USynth2DSlider::PROPERTY_BINDING_IMPLEMENTATION

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSlider.h, строка 149 · prototype

```
USynth2DSlider::PROPERTY_BINDING_IMPLEMENTATION(float,ValueY)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-756667"></a>

## FSynth2DSliderStyle::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSliderStyle.h, строка 19 · prototype

```
FSynth2DSliderStyle::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-756668"></a>

## FSynth2DSliderStyle::~FSynth2DSliderStyle

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSliderStyle.h, строка 23 · prototype

```
UE_API FSynth2DSliderStyle::~FSynth2DSliderStyle()
```

[Разбор связанной реализации](symbols-0757.md#sym-756346)

<a id="sym-756669"></a>

## FSynth2DSliderStyle::Initialize

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSliderStyle.h, строка 25 · prototype

```
UE_API void FSynth2DSliderStyle::Initialize()
```

[Разбор связанной реализации](symbols-0757.md#sym-756347)

<a id="sym-756670"></a>

## FSynth2DSliderStyle::GetTypeName

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSliderStyle.h, строка 48 · function

```
const FName FSynth2DSliderStyle::GetTypeName() const
```

AST · строки 48–48

```
48 Возвращает TypeName
```

<a id="sym-756671"></a>

## FSynth2DSliderStyle::GetResources

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSliderStyle.h, строка 50 · prototype

```
UE_API void FSynth2DSliderStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0757.md#sym-756348)

<a id="sym-756672"></a>

## FSynth2DSliderStyle::GetDefault

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/Synth2DSliderStyle.h, строка 52 · prototype

```
UE_API const FSynth2DSliderStyle & FSynth2DSliderStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0757.md#sym-756349)

<a id="sym-756673"></a>

## USynthKnob::GetValue

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnob.h, строка 94 · prototype

```
UE_API float USynthKnob::GetValue() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756359)

Комментарий исходника

```
Gets the current value of the slider.
```

<a id="sym-756674"></a>

## USynthKnob::SetValue

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnob.h, строка 98 · prototype

```
UE_API void USynthKnob::SetValue(float InValue)
```

[Разбор связанной реализации](symbols-0757.md#sym-756360)

Комментарий исходника

```
Sets the current value of the slider.
```

<a id="sym-756675"></a>

## USynthKnob::SetLocked

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnob.h, строка 102 · prototype

```
UE_API void USynthKnob::SetLocked(bool InValue)
```

[Разбор связанной реализации](symbols-0757.md#sym-756361)

Комментарий исходника

```
Sets the handle to be interactive or fixed
```

<a id="sym-756676"></a>

## USynthKnob::SetStepSize

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnob.h, строка 106 · prototype

```
UE_API void USynthKnob::SetStepSize(float InValue)
```

[Разбор связанной реализации](symbols-0757.md#sym-756362)

Комментарий исходника

```
Sets the amount to adjust the value by, when using a controller or keyboard
```

<a id="sym-756677"></a>

## USynthKnob::SynchronizeProperties

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnob.h, строка 109 · prototype

```
UE_API void USynthKnob::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0757.md#sym-756352)

Комментарий исходника

```
UWidget interface
```

<a id="sym-756678"></a>

## USynthKnob::ReleaseSlateResources

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnob.h, строка 113 · prototype

```
UE_API void USynthKnob::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0757.md#sym-756353)

Комментарий исходника

```
UVisual interface
```

<a id="sym-756679"></a>

## USynthKnob::GetPaletteCategory

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnob.h, строка 117 · prototype

```
UE_API const FText USynthKnob::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0757.md#sym-756363)

<a id="sym-756680"></a>

## USynthKnob::RebuildWidget

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnob.h, строка 125 · prototype

```
UE_API TSharedRef<SWidget> USynthKnob::RebuildWidget()
```

[Разбор связанной реализации](symbols-0757.md#sym-756351)

Комментарий исходника

```
UWidget interface
```

<a id="sym-756681"></a>

## USynthKnob::HandleOnValueChanged

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnob.h, строка 128 · prototype

```
UE_API void USynthKnob::HandleOnValueChanged(float InValue)
```

[Разбор связанной реализации](symbols-0757.md#sym-756354)

<a id="sym-756682"></a>

## USynthKnob::HandleOnMouseCaptureBegin

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnob.h, строка 129 · prototype

```
UE_API void USynthKnob::HandleOnMouseCaptureBegin()
```

[Разбор связанной реализации](symbols-0757.md#sym-756355)

<a id="sym-756683"></a>

## USynthKnob::HandleOnMouseCaptureEnd

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnob.h, строка 130 · prototype

```
UE_API void USynthKnob::HandleOnMouseCaptureEnd()
```

[Разбор связанной реализации](symbols-0757.md#sym-756356)

<a id="sym-756684"></a>

## USynthKnob::HandleOnControllerCaptureBegin

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnob.h, строка 131 · prototype

```
UE_API void USynthKnob::HandleOnControllerCaptureBegin()
```

[Разбор связанной реализации](symbols-0757.md#sym-756357)

<a id="sym-756685"></a>

## USynthKnob::HandleOnControllerCaptureEnd

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnob.h, строка 132 · prototype

```
UE_API void USynthKnob::HandleOnControllerCaptureEnd()
```

[Разбор связанной реализации](symbols-0757.md#sym-756358)

<a id="sym-756686"></a>

## USynthKnob::PROPERTY_BINDING_IMPLEMENTATION

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnob.h, строка 135 · prototype

```
USynthKnob::PROPERTY_BINDING_IMPLEMENTATION(float,Value)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-756687"></a>

## FSynthKnobStyle::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnobStyle.h, строка 27 · prototype

```
FSynthKnobStyle::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-756688"></a>

## FSynthKnobStyle::~FSynthKnobStyle

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnobStyle.h, строка 31 · prototype

```
UE_API FSynthKnobStyle::~FSynthKnobStyle()
```

[Разбор связанной реализации](symbols-0757.md#sym-756367)

<a id="sym-756689"></a>

## FSynthKnobStyle::Initialize

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnobStyle.h, строка 33 · prototype

```
UE_API void FSynthKnobStyle::Initialize()
```

[Разбор связанной реализации](symbols-0757.md#sym-756368)

<a id="sym-756690"></a>

## FSynthKnobStyle::GetTypeName

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnobStyle.h, строка 36 · function

```
const FName FSynthKnobStyle::GetTypeName() const
```

AST · строки 36–36

```
36 Возвращает TypeName
```

<a id="sym-756691"></a>

## FSynthKnobStyle::GetResources

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnobStyle.h, строка 38 · prototype

```
UE_API void FSynthKnobStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0757.md#sym-756371)

<a id="sym-756692"></a>

## FSynthKnobStyle::GetDefault

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnobStyle.h, строка 40 · prototype

```
UE_API const FSynthKnobStyle & FSynthKnobStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0757.md#sym-756372)

<a id="sym-756693"></a>

## FSynthKnobStyle::GetBaseBrush

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnobStyle.h, строка 43 · prototype

```
UE_API const FSlateBrush * FSynthKnobStyle::GetBaseBrush() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756369)

Комментарий исходника

```
Returns the base brush to use
```

<a id="sym-756694"></a>

## FSynthKnobStyle::GetOverlayBrush

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnobStyle.h, строка 46 · prototype

```
UE_API const FSlateBrush * FSynthKnobStyle::GetOverlayBrush() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756370)

Комментарий исходника

```
Returns the overlay brush to represent the given value
```

<a id="sym-756695"></a>

## FSynthKnobStyle::SetKnobSize

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthKnobStyle.h, строка 75 · function

```
FSynthKnobStyle & FSynthKnobStyle::SetKnobSize(const ESynthKnobSize & InKnobSize)
```

Границы Ctags · строки 75–75

```
75 Записывает в KnobSize значение InKnobSize
75 Возвращает *this
```

<a id="sym-756696"></a>

## ISynthSlateResources::ISynthSlateResources

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 31 · prototype

```
ISynthSlateResources::ISynthSlateResources()
```

[Разбор связанной реализации](symbols-0757.md#sym-756376)

<a id="sym-756697"></a>

## ISynthSlateResources::~ISynthSlateResources

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 32 · prototype

```
ISynthSlateResources::~ISynthSlateResources()
```

[Разбор связанной реализации](symbols-0757.md#sym-756377)

<a id="sym-756698"></a>

## ISynthSlateResources::LoadResources

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 34 · prototype

```
void ISynthSlateResources::LoadResources()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-756699"></a>

## ISynthSlateResources::GetImagesList

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 35 · prototype

```
const TArray<TSharedPtr<FSlateDynamicImageBrush>> & ISynthSlateResources::GetImagesList(ESynthSlateSizeType SizeType,ESynthSlateColorStyle ColorStyle) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-756700"></a>

## ISynthSlateResources::GetNumberForImageName

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 39 · prototype

```
int32 ISynthSlateResources::GetNumberForImageName(const FString & ImageName)
```

[Разбор связанной реализации](symbols-0757.md#sym-756378)

<a id="sym-756701"></a>

## ISynthSlateResources::GetImagesAtPath

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 41 · prototype

```
void ISynthSlateResources::GetImagesAtPath(const FString & DirPath,TArray<TSharedPtr<FSlateDynamicImageBrush>> & OutImages,const float Size)
```

[Разбор связанной реализации](symbols-0757.md#sym-756379)

<a id="sym-756702"></a>

## ISynthSlateResources::GetSize

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 42 · prototype

```
float ISynthSlateResources::GetSize(ESynthSlateSizeType SizeType) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-756703"></a>

## FSynthSlateStyleSet::Initialize

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 50 · prototype

```
void FSynthSlateStyleSet::Initialize()
```

[Разбор связанной реализации](symbols-0757.md#sym-756373)

<a id="sym-756704"></a>

## FSynthSlateStyleSet::Shutdown

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 51 · prototype

```
void FSynthSlateStyleSet::Shutdown()
```

[Разбор связанной реализации](symbols-0757.md#sym-756374)

<a id="sym-756705"></a>

## FSynthSlateStyleSet::Get

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 53 · prototype

```
TSharedPtr<class FSlateStyleSet> FSynthSlateStyleSet::Get()
```

[Разбор связанной реализации](symbols-0757.md#sym-756375)

<a id="sym-756706"></a>

## FSynthSlateStyle::GENERATED_USTRUCT_BODY

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 65 · prototype

```
FSynthSlateStyle::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-756707"></a>

## FSynthSlateStyle::~FSynthSlateStyle

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 69 · prototype

```
UE_API FSynthSlateStyle::~FSynthSlateStyle()
```

[Разбор связанной реализации](symbols-0757.md#sym-756382)

<a id="sym-756708"></a>

## FSynthSlateStyle::GetTypeName

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 72 · function

```
const FName FSynthSlateStyle::GetTypeName() const
```

AST · строки 72–72

```
72 Возвращает TypeName
```

<a id="sym-756709"></a>

## FSynthSlateStyle::GetDefault

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 74 · prototype

```
UE_API const FSynthSlateStyle & FSynthSlateStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0757.md#sym-756384)

<a id="sym-756710"></a>

## FSynthSlateStyle::GetBrushForValue

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 76 · prototype

```
UE_API const FSlateBrush * FSynthSlateStyle::GetBrushForValue(const float InValue) const
```

[Разбор связанной реализации](symbols-0757.md#sym-756383)

<a id="sym-756711"></a>

## FSynthSlateStyle::SetSizeType

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 81 · function

```
FSynthSlateStyle & FSynthSlateStyle::SetSizeType(const ESynthSlateSizeType & InSizeType)
```

Границы Ctags · строки 81–81

```
81 Записывает в SizeType значение InSizeType
81 Возвращает *this
```

<a id="sym-756712"></a>

## FSynthSlateStyle::SetColorStyle

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 86 · function

```
FSynthSlateStyle & FSynthSlateStyle::SetColorStyle(const ESynthSlateColorStyle & InColorStyle)
```

Границы Ctags · строки 86–86

```
86 Записывает в ColorStyle значение InColorStyle
86 Возвращает *this
```

<a id="sym-756713"></a>

## FSynthSlateStyle::CreateSynthSlateResources

Plugins/Runtime/Synthesis/Source/Synthesis/Public/UI/SynthSlateStyle.h, строка 89 · function

```
ISynthSlateResources * FSynthSlateStyle::CreateSynthSlateResources()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 89–89

```
89 Возвращает nullptr
```

<a id="sym-756714"></a>

## FAssetTypeActions_AudioImpulseResponse::GetName

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/AudioImpulseResponseAsset.h, строка 14 · function

```
FText FAssetTypeActions_AudioImpulseResponse::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_AudioImpulseResponse", "Audio Impulse Response". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_AudioImpulseResponse", "Audio Impulse Response")
```

<a id="sym-756715"></a>

## FAssetTypeActions_AudioImpulseResponse::GetTypeColor

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/AudioImpulseResponseAsset.h, строка 15 · function

```
FColor FAssetTypeActions_AudioImpulseResponse::GetTypeColor() const
```

Возвращает результат FColor с аргументами 0, 255, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(0, 255, 0)
```

<a id="sym-756716"></a>

## FAssetTypeActions_AudioImpulseResponse::GetSupportedClass

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/AudioImpulseResponseAsset.h, строка 16 · prototype

```
UClass * FAssetTypeActions_AudioImpulseResponse::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756733)

<a id="sym-756717"></a>

## FAssetTypeActions_AudioImpulseResponse::GetCategories

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/AudioImpulseResponseAsset.h, строка 17 · function

```
uint32 FAssetTypeActions_AudioImpulseResponse::GetCategories()
```

AST · строки 17–17

```
17 Возвращает EAssetTypeCategories::Sounds
```

<a id="sym-756718"></a>

## FAudioImpulseResponseExtension::RegisterMenus

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/AudioImpulseResponseAsset.h, строка 23 · prototype

```
void FAudioImpulseResponseExtension::RegisterMenus()
```

[Разбор связанной реализации](symbols-0757.md#sym-756734)

<a id="sym-756719"></a>

## FAudioImpulseResponseExtension::ExecuteCreateImpulseResponse

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/AudioImpulseResponseAsset.h, строка 24 · prototype

```
void FAudioImpulseResponseExtension::ExecuteCreateImpulseResponse(const struct FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0757.md#sym-756737)

<a id="sym-756720"></a>

## UAudioImpulseResponseFactory::FactoryCreateNew

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/AudioImpulseResponseAsset.h, строка 34 · prototype

```
UObject * UAudioImpulseResponseFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0757.md#sym-756740)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-756721"></a>

## FAssetTypeActions_ModularSynthPresetBank::GetName

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/EpicSynth1PresetBank.h, строка 12 · function

```
FText FAssetTypeActions_ModularSynthPresetBank::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_EpicSynth1PresetBank", "Modular Synth Preset Bank". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_EpicSynth1PresetBank", "Modular Synth Preset Bank")
```

<a id="sym-756722"></a>

## FAssetTypeActions_ModularSynthPresetBank::GetTypeColor

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/EpicSynth1PresetBank.h, строка 13 · function

```
FColor FAssetTypeActions_ModularSynthPresetBank::GetTypeColor() const
```

Возвращает результат FColor с аргументами 175, 100, 155. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает FColor(175, 100, 155)
```

<a id="sym-756723"></a>

## FAssetTypeActions_ModularSynthPresetBank::GetSubMenus

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/EpicSynth1PresetBank.h, строка 14 · prototype

```
const TArray<FText> & FAssetTypeActions_ModularSynthPresetBank::GetSubMenus() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756742)

<a id="sym-756724"></a>

## FAssetTypeActions_ModularSynthPresetBank::GetSupportedClass

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/EpicSynth1PresetBank.h, строка 15 · prototype

```
UClass * FAssetTypeActions_ModularSynthPresetBank::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756741)

<a id="sym-756725"></a>

## FAssetTypeActions_ModularSynthPresetBank::GetCategories

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/EpicSynth1PresetBank.h, строка 16 · function

```
uint32 FAssetTypeActions_ModularSynthPresetBank::GetCategories()
```

AST · строки 16–16

```
16 Возвращает EAssetTypeCategories::Sounds
```

<a id="sym-756726"></a>

## UModularSynthPresetBankFactory::FactoryCreateNew

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/EpicSynth1PresetBank.h, строка 25 · prototype

```
UObject * UModularSynthPresetBankFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0757.md#sym-756744)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-756727"></a>

## FAssetTypeActions_MonoWaveTableSynthPreset::GetName

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/MonoWaveTablePresetBank.h, строка 12 · function

```
FText FAssetTypeActions_MonoWaveTableSynthPreset::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_MonoWaveTableSynthPreset", "Mono Wave Table Synth Preset Bank". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_MonoWaveTableSynthPreset", "Mono Wave Table Synth Preset Bank")
```

<a id="sym-756728"></a>

## FAssetTypeActions_MonoWaveTableSynthPreset::GetTypeColor

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/MonoWaveTablePresetBank.h, строка 13 · function

```
FColor FAssetTypeActions_MonoWaveTableSynthPreset::GetTypeColor() const
```

Возвращает результат FColor с аргументами 0, 255, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает FColor(0, 255, 0)
```

<a id="sym-756729"></a>

## FAssetTypeActions_MonoWaveTableSynthPreset::GetSupportedClass

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/MonoWaveTablePresetBank.h, строка 14 · prototype

```
UClass * FAssetTypeActions_MonoWaveTableSynthPreset::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756745)

<a id="sym-756730"></a>

## FAssetTypeActions_MonoWaveTableSynthPreset::GetSubMenus

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/MonoWaveTablePresetBank.h, строка 15 · prototype

```
const TArray<FText> & FAssetTypeActions_MonoWaveTableSynthPreset::GetSubMenus() const
```

[Разбор связанной реализации](symbols-0757.md#sym-756746)

<a id="sym-756731"></a>

## FAssetTypeActions_MonoWaveTableSynthPreset::GetCategories

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/MonoWaveTablePresetBank.h, строка 16 · function

```
uint32 FAssetTypeActions_MonoWaveTableSynthPreset::GetCategories()
```

AST · строки 16–16

```
16 Возвращает EAssetTypeCategories::Sounds
```

<a id="sym-756732"></a>

## UMonoWaveTableSynthPresetFactory::FactoryCreateNew

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Classes/MonoWaveTablePresetBank.h, строка 25 · prototype

```
UObject * UMonoWaveTableSynthPresetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0757.md#sym-756748)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-756733"></a>

## FAssetTypeActions_AudioImpulseResponse::GetSupportedClass

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/AudioImpulseResponseAsset.cpp, строка 20 · function

```
UClass * FAssetTypeActions_AudioImpulseResponse::GetSupportedClass() const
```

Возвращает результат UAudioImpulseResponse::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает UAudioImpulseResponse::StaticClass()
```

<a id="sym-756734"></a>

## FAudioImpulseResponseExtension::RegisterMenus

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/AudioImpulseResponseAsset.cpp, строка 25 · function

```
void FAudioImpulseResponseExtension::RegisterMenus()
```

AST · строки 25–51

```
27 Если (!UToolMenus::IsToolMenuUIEnabled())
29   Завершает вызов без значения
32 Объявляет — const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(USoundWave::StaticClass());
33 Объявляет — FToolMenuSection* Section = CastChecked<UAssetDefinition_SoundAssetBase>(AssetDefinition)->FindSoundContextMenuSection("Sound");
34 Вызывает check(Section)
36 Вызывает Section->AddDynamicEntry("SoundWaveAssetConversion_CreateImpulseResponse", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>()) { if (!Algo::AnyOf(Context->SelectedAssets, [](const FAssetData& AssetData){ return AssetData.IsInstanceOf<USoundWaveProcedural>(); })) { const TAttribute<FText> Label = LOCTEXT("SoundWave_CreateImpulseResponse", "Create Impulse Response"); const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_CreateImpulseResponseTooltip", "Creates an impulse response asset using the selected sound wave."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.ImpulseResponse"); const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&FAudioImpulseResponseExtension::ExecuteCreateImpulseResponse); InSection.AddMenuEntry("SoundWave_CreateImpulseResponse", Label, ToolTip, Icon, UIAction); } } }))
```

<a id="sym-756735"></a>

## FAudioImpulseResponseExtension::RegisterMenus::__anon8361f3bd0102

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/AudioImpulseResponseAsset.cpp, строка 37 · function

```
FAudioImpulseResponseExtension::RegisterMenus::__anon8361f3bd0102(FToolMenuSection& InSection)
```

Лямбда AST · строки 37–50

```
36 Захват лямбды — []
38 Если (const UContentBrowserAssetContextMenuContext* Context = InSection.FindContext<UContentBrowserAssetContextMenuContext>())
40   Если (!Algo::AnyOf(Context->SelectedAssets, [](const FAssetData& AssetData){ return AssetData.IsInstanceOf<USoundWaveProcedural>(); }))
42     Объявляет — const TAttribute<FText> Label = LOCTEXT("SoundWave_CreateImpulseResponse", "Create Impulse Response");
43     Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("SoundWave_CreateImpulseResponseTooltip", "Creates an impulse response asset using the selected sound wave.");
44     Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.ImpulseResponse");
45     Объявляет — const FToolMenuExecuteAction UIAction = FToolMenuExecuteAction::CreateStatic(&FAudioImpulseResponseExtension::ExecuteCreateImpulseResponse);
47     Вызывает InSection.AddMenuEntry("SoundWave_CreateImpulseResponse", Label, ToolTip, Icon, UIAction)
```

<a id="sym-756736"></a>

## FAudioImpulseResponseExtension::RegisterMenus::__anon8361f3bd0102::__anon8361f3bd0202

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/AudioImpulseResponseAsset.cpp, строка 40 · function

```
FAudioImpulseResponseExtension::RegisterMenus::__anon8361f3bd0102::__anon8361f3bd0202(const FAssetData& AssetData)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — []
40 Возвращает AssetData.IsInstanceOf<USoundWaveProcedural>()
```

<a id="sym-756737"></a>

## FAudioImpulseResponseExtension::ExecuteCreateImpulseResponse

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/AudioImpulseResponseAsset.cpp, строка 53 · function

```
void FAudioImpulseResponseExtension::ExecuteCreateImpulseResponse(const FToolMenuContext & MenuContext)
```

AST · строки 53–77

```
55 Объявляет — const FString DefaultSuffix = TEXT("_IR");
56 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
59 Объявляет — UAudioImpulseResponseFactory* Factory = NewObject<UAudioImpulseResponseFactory>();
62 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext))
64   Перебор — for (USoundWave* Wave : Context->LoadSelectedObjectsIf<USoundWave>([](const FAssetData& AssetData) { return !AssetData.IsInstanceOf<USoundWaveProcedural>(); }))
66     Записывает в Factory->StagedSoundWave значение Wave
69     Объявляет — FString Name;
70     Объявляет — FString PackagePath;
71     Вызывает AssetToolsModule.Get().CreateUniqueAssetName(Wave->GetOutermost()->GetName(), DefaultSuffix, PackagePath, Name)
74     Вызывает AssetToolsModule.Get().CreateAsset(Name, FPackageName::GetLongPackagePath(PackagePath), UAudioImpulseResponse::StaticClass(), Factory)
```

<a id="sym-756738"></a>

## FAudioImpulseResponseExtension::ExecuteCreateImpulseResponse::__anon8361f3bd0302

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/AudioImpulseResponseAsset.cpp, строка 64 · function

```
FAudioImpulseResponseExtension::ExecuteCreateImpulseResponse::__anon8361f3bd0302(const FAssetData& AssetData)
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — []
64 Возвращает !AssetData.IsInstanceOf<USoundWaveProcedural>()
```

<a id="sym-756739"></a>

## UAudioImpulseResponseFactory::UAudioImpulseResponseFactory

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/AudioImpulseResponseAsset.cpp, строка 79 · function

```
UAudioImpulseResponseFactory::UAudioImpulseResponseFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 79–87

```
80 Инициализирует — : Super(ObjectInitializer)
82 Записывает в SupportedClass значение UAudioImpulseResponse::StaticClass()
84 Записывает в bCreateNew значение false
85 Записывает в bEditorImport значение false
86 Записывает в bEditAfterNew значение true
```

<a id="sym-756740"></a>

## UAudioImpulseResponseFactory::FactoryCreateNew

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/AudioImpulseResponseAsset.cpp, строка 89 · function

```
UObject * UAudioImpulseResponseFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 89–127

```
91 Объявляет — UAudioImpulseResponse* NewAsset = NewObject<UAudioImpulseResponse>(InParent, InName, Flags);
93 Если (StagedSoundWave.IsValid())
95   Объявляет — USoundWave* Wave = StagedSoundWave.Get();
97   Объявляет — TArray<uint8> ImportedSoundWaveData;
98   Объявляет — uint32 ImportedSampleRate;
99   Объявляет — uint16 ImportedChannelCount;
100   Вызывает Wave->GetImportedSoundWaveData(ImportedSoundWaveData, ImportedSampleRate, ImportedChannelCount)
102   Записывает в NewAsset->NumChannels значение ImportedChannelCount
103   Записывает в NewAsset->SampleRate значение ImportedSampleRate
105   Вызывает NewAsset->ImpulseResponse.Reset()
107   Объявляет — int32 NumSamples = ImportedSoundWaveData.Num() / sizeof(int16);
108   Если (NumSamples > 0)
110     Вызывает NewAsset->ImpulseResponse.AddUninitialized(NumSamples)
113     Объявляет — const int16* InputBuffer = (int16*)ImportedSoundWaveData.GetData();
114     Объявляет — float* OutputBuffer = NewAsset->ImpulseResponse.GetData();
116     Вызывает Audio::ArrayPcm16ToFloat(MakeArrayView(InputBuffer, NumSamples), MakeArrayView(OutputBuffer, NumSamples))
119   Ветка препроцессора — #if WITH_EDITORONLY_DATA
120     Записывает в NewAsset->bIsEvenChannelCount значение NewAsset->NumChannels % 2 == 0
123   Вызывает StagedSoundWave.Reset()
126 Возвращает NewAsset
```

<a id="sym-756741"></a>

## FAssetTypeActions_ModularSynthPresetBank::GetSupportedClass

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/EpicSynth1PresetBank.cpp, строка 12 · function

```
UClass * FAssetTypeActions_ModularSynthPresetBank::GetSupportedClass() const
```

Возвращает результат UModularSynthPresetBank::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает UModularSynthPresetBank::StaticClass()
```

<a id="sym-756742"></a>

## FAssetTypeActions_ModularSynthPresetBank::GetSubMenus

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/EpicSynth1PresetBank.cpp, строка 17 · function

```
const TArray<FText> & FAssetTypeActions_ModularSynthPresetBank::GetSubMenus() const
```

Границы Ctags · строки 17–25

```
19 Объявляет — static const TArray<FText> SubMenus { FText(LOCTEXT("AssetSoundSynthesisSubMenu", "Legacy")) };
24 Возвращает SubMenus
```

<a id="sym-756743"></a>

## UModularSynthPresetBankFactory::UModularSynthPresetBankFactory

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/EpicSynth1PresetBank.cpp, строка 27 · function

```
UModularSynthPresetBankFactory::UModularSynthPresetBankFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–35

```
28 Инициализирует — : Super(ObjectInitializer)
30 Записывает в SupportedClass значение UModularSynthPresetBank::StaticClass()
32 Записывает в bCreateNew значение true
33 Записывает в bEditorImport значение false
34 Записывает в bEditAfterNew значение true
```

<a id="sym-756744"></a>

## UModularSynthPresetBankFactory::FactoryCreateNew

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/EpicSynth1PresetBank.cpp, строка 37 · function

```
UObject * UModularSynthPresetBankFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 37–42

```
39 Объявляет — UModularSynthPresetBank* NewPresetBank = NewObject<UModularSynthPresetBank>(InParent, InName, Flags);
40 Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("SynthesisAndDSPEffects.ModularSynthPresetBankCreated"))
41 Возвращает NewPresetBank
```

<a id="sym-756745"></a>

## FAssetTypeActions_MonoWaveTableSynthPreset::GetSupportedClass

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/MonoWaveTablePresetBank.cpp, строка 12 · function

```
UClass * FAssetTypeActions_MonoWaveTableSynthPreset::GetSupportedClass() const
```

Возвращает результат UMonoWaveTableSynthPreset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает UMonoWaveTableSynthPreset::StaticClass()
```

<a id="sym-756746"></a>

## FAssetTypeActions_MonoWaveTableSynthPreset::GetSubMenus

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/MonoWaveTablePresetBank.cpp, строка 17 · function

```
const TArray<FText> & FAssetTypeActions_MonoWaveTableSynthPreset::GetSubMenus() const
```

Границы Ctags · строки 17–25

```
19 Объявляет — static const TArray<FText> SubMenus { FText(LOCTEXT("AssetSoundSynthesisSubMenu", "Legacy")) };
24 Возвращает SubMenus
```

<a id="sym-756747"></a>

## UMonoWaveTableSynthPresetFactory::UMonoWaveTableSynthPresetFactory

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/MonoWaveTablePresetBank.cpp, строка 27 · function

```
UMonoWaveTableSynthPresetFactory::UMonoWaveTableSynthPresetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–35

```
28 Инициализирует — : Super(ObjectInitializer)
30 Записывает в SupportedClass значение UMonoWaveTableSynthPreset::StaticClass()
32 Записывает в bCreateNew значение true
33 Записывает в bEditorImport значение false
34 Записывает в bEditAfterNew значение true
```

<a id="sym-756748"></a>

## UMonoWaveTableSynthPresetFactory::FactoryCreateNew

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/MonoWaveTablePresetBank.cpp, строка 37 · function

```
UObject * UMonoWaveTableSynthPresetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 37–42

```
39 Объявляет — UMonoWaveTableSynthPreset* NewPresetBank = NewObject<UMonoWaveTableSynthPreset>(InParent, InName, Flags);
40 Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("SynthesisAndDSPEffects.MonoWaveTableSynthPresetCreated"))
41 Возвращает NewPresetBank
```

<a id="sym-756749"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/SynthesisEditorModule.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogSynthesisEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-756750"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/SynthesisEditorModule.cpp, строка 13 · function

```
IMPLEMENT_MODULE(FSynthesisEditorModule,SynthesisEditor)
```

Границы Ctags · строки 13–30

```
18 Вызывает LLM_SCOPE(ELLMTag::AudioSynthesis)
19 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
21 Вызывает AssetTools.RegisterAssetTypeActions(MakeShared<FAssetTypeActions_ModularSynthPresetBank>())
22 Вызывает AssetTools.RegisterAssetTypeActions(MakeShared<FAssetTypeActions_MonoWaveTableSynthPreset>())
23 Вызывает AssetTools.RegisterAssetTypeActions(MakeShared<FAssetTypeActions_AudioImpulseResponse>())
26 Объявляет — IAudioEditorModule* AudioEditorModule = &FModuleManager::LoadModuleChecked<IAudioEditorModule>("AudioEditor");
27 Вызывает AudioEditorModule->RegisterEffectPresetAssetActions()
29 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FSynthesisEditorModule::RegisterMenus))
```

<a id="sym-756751"></a>

## FSynthesisEditorModule::ShutdownModule

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/SynthesisEditorModule.cpp, строка 32 · function

```
void FSynthesisEditorModule::ShutdownModule()
```

AST · строки 32–37

```
34 Вызывает UToolMenus::UnRegisterStartupCallback(this)
35 Вызывает UToolMenus::UnregisterOwner(this)
36 Вызывает UToolMenus::UnregisterOwner(UE_MODULE_NAME)
```

<a id="sym-756752"></a>

## FSynthesisEditorModule::RegisterMenus

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Private/SynthesisEditorModule.cpp, строка 39 · function

```
void FSynthesisEditorModule::RegisterMenus()
```

AST · строки 39–44

```
41 Вызывает LLM_SCOPE(ELLMTag::AudioSynthesis)
42 Объявляет — FToolMenuOwnerScoped MenuOwner(this);
43 Вызывает FAudioImpulseResponseExtension::RegisterMenus()
```

<a id="sym-756753"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Public/SynthesisEditorModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSynthesisEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-756754"></a>

## FSynthesisEditorModule::StartupModule

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Public/SynthesisEditorModule.h, строка 17 · prototype

```
void FSynthesisEditorModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-756755"></a>

## FSynthesisEditorModule::ShutdownModule

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Public/SynthesisEditorModule.h, строка 18 · prototype

```
void FSynthesisEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0757.md#sym-756751)

<a id="sym-756756"></a>

## FSynthesisEditorModule::RegisterMenus

Plugins/Runtime/Synthesis/Source/SynthesisEditor/Public/SynthesisEditorModule.h, строка 21 · prototype

```
void FSynthesisEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0757.md#sym-756752)

<a id="sym-756757"></a>

## TF_REGISTRY_FUNCTION

Plugins/Runtime/USDCore/Resources/UsdResources/Linux/X64/plugins/usd/resources/codegenTemplates/moduleDeps.cpp, строка 18 · function

```
PXR_NAMESPACE_OPEN_SCOPE TF_REGISTRY_FUNCTION(TfScriptModuleLoader)
```

AST · строки 18–25

```
20 Объявляет — const std::vector<TfToken> reqs = { // Insert dependencies here };
23 Вызывает TfScriptModuleLoader::GetInstance(). RegisterLibrary(TfToken(/* insert library name */), TfToken(/* insert module name */), reqs)
```

<a id="sym-756758"></a>

## TF_REGISTRY_FUNCTION

Plugins/Runtime/USDCore/Resources/UsdResources/Mac/plugins/usd/resources/codegenTemplates/moduleDeps.cpp, строка 18 · function

```
PXR_NAMESPACE_OPEN_SCOPE TF_REGISTRY_FUNCTION(TfScriptModuleLoader)
```

AST · строки 18–25

```
20 Объявляет — const std::vector<TfToken> reqs = { // Insert dependencies here };
23 Вызывает TfScriptModuleLoader::GetInstance(). RegisterLibrary(TfToken(/* insert library name */), TfToken(/* insert module name */), reqs)
```

<a id="sym-756759"></a>

## TF_REGISTRY_FUNCTION

Plugins/Runtime/USDCore/Resources/UsdResources/Win64/Arm64/plugins/usd/resources/codegenTemplates/moduleDeps.cpp, строка 18 · function

```
PXR_NAMESPACE_OPEN_SCOPE TF_REGISTRY_FUNCTION(TfScriptModuleLoader)
```

AST · строки 18–25

```
20 Объявляет — const std::vector<TfToken> reqs = { // Insert dependencies here };
23 Вызывает TfScriptModuleLoader::GetInstance(). RegisterLibrary(TfToken(/* insert library name */), TfToken(/* insert module name */), reqs)
```

<a id="sym-756760"></a>

## TF_REGISTRY_FUNCTION

Plugins/Runtime/USDCore/Resources/UsdResources/Win64/X64/plugins/usd/resources/codegenTemplates/moduleDeps.cpp, строка 18 · function

```
PXR_NAMESPACE_OPEN_SCOPE TF_REGISTRY_FUNCTION(TfScriptModuleLoader)
```

AST · строки 18–25

```
20 Объявляет — const std::vector<TfToken> reqs = { // Insert dependencies here };
23 Вызывает TfScriptModuleLoader::GetInstance(). RegisterLibrary(TfToken(/* insert library name */), TfToken(/* insert module name */), reqs)
```

<a id="sym-756761"></a>

## ArchAlignMemorySize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/align.h, строка 37 · function

```
PXR_NAMESPACE_OPEN_SCOPE size_t ArchAlignMemorySize(size_t nBytes)
```

AST · строки 37–39

```
38 Возвращает (nBytes + 7) & (~0x7)
```

<a id="sym-756762"></a>

## ArchAlignMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/align.h, строка 55 · function

```
void * ArchAlignMemory(void * base)
```

AST · строки 55–59

```
57 Возвращает reinterpret_cast<void *> ((reinterpret_cast<uintptr_t>(base) + 7) & ~0x7)
```

<a id="sym-756763"></a>

## ArchAlignedAlloc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/align.h, строка 73 · prototype

```
ARCH_API void * ArchAlignedAlloc(size_t alignment,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-756764"></a>

## ArchAlignedFree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/align.h, строка 78 · prototype

```
ARCH_API void ArchAlignedFree(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-756765"></a>

## Arch_PerLibInit::Arch_PerLibInit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/attributes.h, строка 240 · function

```
Arch_PerLibInit::Arch_PerLibInit()
```

AST · строки 240–241

```
241 Операция — (void)init
```

<a id="sym-756766"></a>

## Arch_ConstructorInit::Arch_ConstructorInit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/attributes.h, строка 321 · prototype

```
ARCH_API Arch_ConstructorInit::Arch_ConstructorInit()
```

Реализация для этой записи пока не установлена.

<a id="sym-756767"></a>

## Arch_ConstructorInit::~Arch_ConstructorInit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/attributes.h, строка 322 · prototype

```
ARCH_API Arch_ConstructorInit::~Arch_ConstructorInit()
```

Реализация для этой записи пока не установлена.

<a id="sym-756768"></a>

## ArchCloseAllFiles

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/daemon.h, строка 47 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API int ArchCloseAllFiles(int nExcept,const int * exceptFds)
```

Реализация для этой записи пока не установлена.

<a id="sym-756769"></a>

## ArchDebuggerTrap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/debugger.h, строка 42 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API void ArchDebuggerTrap()
```

Реализация для этой записи пока не установлена.

<a id="sym-756770"></a>

## ArchDebuggerWait

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/debugger.h, строка 52 · prototype

```
ARCH_API void ArchDebuggerWait(bool wait)
```

Реализация для этой записи пока не установлена.

<a id="sym-756771"></a>

## ArchDebuggerAttach

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/debugger.h, строка 64 · prototype

```
ARCH_API bool ArchDebuggerAttach()
```

Реализация для этой записи пока не установлена.

<a id="sym-756772"></a>

## ArchDebuggerIsAttached

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/debugger.h, строка 70 · prototype

```
ARCH_API bool ArchDebuggerIsAttached()
```

Реализация для этой записи пока не установлена.

<a id="sym-756773"></a>

## ArchAbort

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/debugger.h, строка 78 · prototype

```
ARCH_API void ArchAbort(bool logging=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-756774"></a>

## ArchDemangle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/demangle.h, строка 38 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API bool ArchDemangle(std::string * typeName)
```

Комментарий исходника

```
Demangle RTTI-generated type name.

Given a variable \c v, the construct \c typeid(v).name() returns
the type-name of \c v; unfortunately, the returned type-name is
sometimes extremely encoded (otherwise known as "mangled").
\c ArchDemangle parses the passed in type-name \c typeName into a
readable form, and overwrites \c typeName.  If \c typeName
cannot be unmangled, the function returns \c false without altering
\c typeName. Otherwise \c true is returned.
```

<a id="sym-756775"></a>

## ArchGetDemangled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/demangle.h, строка 47 · prototype

```
ARCH_API std::string ArchGetDemangled(const std::string & typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-756776"></a>

## ArchGetDemangled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/demangle.h, строка 54 · prototype

```
ARCH_API std::string ArchGetDemangled(const char * typeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-756777"></a>

## ArchGetDemangled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/demangle.h, строка 63 · function

```
std::string ArchGetDemangled(const std::type_info & typeInfo)
```

AST · строки 63–65

```
64 Возвращает ArchGetDemangled(typeInfo.name())
```

<a id="sym-756778"></a>

## ArchGetDemangled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/demangle.h, строка 74 · function

```
std::string ArchGetDemangled(const std::type_index & typeIndex)
```

AST · строки 74–76

```
75 Возвращает ArchGetDemangled(typeIndex.name())
```

<a id="sym-756779"></a>

## ArchGetDemangled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/demangle.h, строка 86 · function

```
std::string ArchGetDemangled()
```

AST · строки 86–88

```
87 Возвращает ArchGetDemangled(typeid(T).name())
```

<a id="sym-756780"></a>

## Arch_DemangleFunctionName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/demangle.h, строка 94 · prototype

```
ARCH_API void Arch_DemangleFunctionName(std::string * functionName)
```

Реализация для этой записи пока не установлена.

<a id="sym-756781"></a>

## ArchHasEnv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/env.h, строка 28 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API bool ArchHasEnv(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-756782"></a>

## ArchGetEnv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/env.h, строка 36 · prototype

```
ARCH_API std::string ArchGetEnv(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-756783"></a>

## ArchSetEnv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/env.h, строка 44 · prototype

```
ARCH_API bool ArchSetEnv(const std::string & name,const std::string & value,bool overwrite)
```

Реализация для этой записи пока не установлена.

<a id="sym-756784"></a>

## ArchRemoveEnv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/env.h, строка 52 · prototype

```
ARCH_API bool ArchRemoveEnv(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-756785"></a>

## ArchExpandEnvironmentVariables

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/env.h, строка 60 · prototype

```
ARCH_API std::string ArchExpandEnvironmentVariables(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-756786"></a>

## ArchEnviron

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/env.h, строка 68 · prototype

```
ARCH_API char ** ArchEnviron()
```

Реализация для этой записи пока не установлена.

<a id="sym-756787"></a>

## ArchStrerror

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/errno.h, строка 29 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API std::string ArchStrerror()
```

Комментарий исходника

```
Return the error string for the current value of errno.

This function provides a thread-safe method of fetching the error string
from errno. POSIX.1c defines errno as a macro which provides access to a
thread-local integer. This function is thread-safe.
\overload
```

<a id="sym-756788"></a>

## ArchStrerror

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/errno.h, строка 34 · prototype

```
ARCH_API std::string ArchStrerror(int errorCode)
```

Комментарий исходника

```
Return the error string for the specified value of errno.

This function is thread-safe.
```

<a id="sym-756789"></a>

## ArchStrSysError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/errno.h, строка 40 · prototype

```
ARCH_API std::string ArchStrSysError(unsigned long errorCode)
```

Комментарий исходника

```
Return the error string for the specified error code.

This function is thread-safe.
```

<a id="sym-756790"></a>

## Arch_Error

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/error.h, строка 32 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API void Arch_Error(const char * msg,const char * funcName,size_t lineNo,const char * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-756791"></a>

## Arch_Warning

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/error.h, строка 44 · prototype

```
ARCH_API void Arch_Warning(const char * msg,const char * funcName,size_t lineNo,const char * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-756792"></a>

## ArchOpenFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 115 · prototype

```
ARCH_API FILE * ArchOpenFile(char const * fileName,char const * mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-756793"></a>

## ArchFileAccess

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 136 · prototype

```
ARCH_API int ArchFileAccess(const char * path,int mode)
```

[Одноимённые определения макроса](macros.md#macro-40)

<a id="sym-756794"></a>

## ArchRmDir

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 160 · prototype

```
ARCH_API int ArchRmDir(const char * path)
```

[Одноимённые определения макроса](macros.md#macro-41)

<a id="sym-756795"></a>

## ArchGetFileLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 168 · prototype

```
ARCH_API int64_t ArchGetFileLength(const char * fileName)
```

Комментарий исходника

```
Return the length of a file in bytes.

Returns -1 if the file cannot be opened/read.
```

<a id="sym-756796"></a>

## ArchGetFileLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 169 · prototype

```
ARCH_API int64_t ArchGetFileLength(FILE * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-756797"></a>

## ArchGetFileName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 175 · prototype

```
ARCH_API std::string ArchGetFileName(FILE * file)
```

Комментарий исходника

```
Return a filename for this file, if one can be obtained.  Note that there
are many reasons why it may be impossible to obtain a filename, even for an
opened FILE *.  Whenever possible avoid using this function and instead
store the filename for future use.
```

<a id="sym-756798"></a>

## ArchStatIsWritable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 183 · prototype

```
ARCH_API bool ArchStatIsWritable(const ArchStatType * st)
```

Комментарий исходника

```
Returns true if the data in \c stat struct \p st indicates that the target
file or directory is writable.

This returns true if the struct pointer is valid, and the stat indicates
the target is writable by the effective user, effective group, or all
users.
```

<a id="sym-756799"></a>

## ArchGetModificationTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 190 · prototype

```
ARCH_API bool ArchGetModificationTime(const char * pathname,double * time)
```

Комментарий исходника

```
Returns the modification time (mtime) in seconds for a file.

This function stores the modification time with as much precision as is
available in the stat structure for the current platform in \p time and
returns \c true on success, otherwise just returns \c false.
```

<a id="sym-756800"></a>

## ArchGetModificationTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 196 · prototype

```
ARCH_API double ArchGetModificationTime(const ArchStatType & st)
```

Комментарий исходника

```
Returns the modification time (mtime) in seconds from the stat struct.

This function returns the modification time with as much precision as is
available in the stat structure for the current platform.
```

<a id="sym-756801"></a>

## ArchNormPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 207 · prototype

```
ARCH_API std::string ArchNormPath(const std::string & path,bool stripDriveSpecifier=false)
```

Комментарий исходника

```
Normalizes the specified path, eliminating double slashes, etc.

This canonicalizes paths, removing any double slashes, and eliminiating
'.', and '..' components of the path.  This emulates the behavior of
os.path.normpath in Python.

On Windows, all backslashes are converted to forward slashes and drive
specifiers (e.g., "C:") are lower-cased. If \p stripDriveSpecifier
is \c true, these drive specifiers are removed from the path.
```

<a id="sym-756802"></a>

## ArchAbsPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 214 · prototype

```
ARCH_API std::string ArchAbsPath(const std::string & path)
```

Комментарий исходника

```
Returns the canonical absolute path of the specified filename.

This makes the specified path absolute, by prepending the current working
directory.  If the path is already absolute, it is returned unmodified.
```

<a id="sym-756803"></a>

## ArchGetStatMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 221 · prototype

```
ARCH_API bool ArchGetStatMode(const char * pathname,int * mode)
```

Комментарий исходника

```
Returns the permissions mode (mode_t) for the given pathname.

This function stats the given pathname and returns the permissions flags
for it and returns true.  If the stat fails, returns false.
```

<a id="sym-756804"></a>

## ArchGetTmpDir

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 232 · prototype

```
ARCH_API const char * ArchGetTmpDir()
```

Комментарий исходника

```
Return the path to a temporary directory for this platform.

The returned temporary directory will be a location that will normally
be cleaned out on a reboot. This is /var/tmp on Linux machines (for
legacy reasons), but /tmp on Darwin machines (/var/tmp on Darwin is
specified as a location where files are kept between system reboots -
see "man hier"). The returned string will not have a trailing slash.

This routine is threadsafe and will not perform any memory allocations.
```

<a id="sym-756805"></a>

## ArchMakeTmpFileName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 248 · prototype

```
ARCH_API std::string ArchMakeTmpFileName(const std::string & prefix,const std::string & suffix=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-756806"></a>

## ArchMakeTmpFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 261 · prototype

```
ARCH_API int ArchMakeTmpFile(const std::string & prefix,std::string * pathname=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-756807"></a>

## ArchMakeTmpFile

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 272 · prototype

```
ARCH_API int ArchMakeTmpFile(const std::string & tmpdir,const std::string & prefix,std::string * pathname=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-756808"></a>

## ArchMakeTmpSubdir

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 284 · prototype

```
ARCH_API std::string ArchMakeTmpSubdir(const std::string & tmpdir,const std::string & prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-756809"></a>

## Arch_Unmapper::Arch_Unmapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 289 · function

```
Arch_Unmapper::Arch_Unmapper()
```

AST · строки 289–289

```
289 Инициализирует — : _length(~0)
289 Пустое тело функции.
```

<a id="sym-756810"></a>

## Arch_Unmapper::Arch_Unmapper

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 290 · function

```
Arch_Unmapper::Arch_Unmapper(size_t length)
```

AST · строки 290–290

```
290 Инициализирует — : _length(length)
290 Пустое тело функции.
```

<a id="sym-756811"></a>

## Arch_Unmapper::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 291 · prototype

```
ARCH_API void Arch_Unmapper::operator ()(char * mapStart) const
```

Реализация для этой записи пока не установлена.

<a id="sym-756812"></a>

## Arch_Unmapper::operator ()

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 292 · prototype

```
ARCH_API void Arch_Unmapper::operator ()(char const * mapStart) const
```

Реализация для этой записи пока не установлена.

<a id="sym-756813"></a>

## Arch_Unmapper::GetLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 293 · function

```
size_t Arch_Unmapper::GetLength() const
```

AST · строки 293–293

```
293 Возвращает _length
```

<a id="sym-756814"></a>

## ArchGetFileMappingLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 307 · function

```
size_t ArchGetFileMappingLength(ArchConstFileMapping const & m)
```

AST · строки 307–309

```
308 Возвращает m.get_deleter().GetLength()
```

<a id="sym-756815"></a>

## ArchGetFileMappingLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 313 · function

```
size_t ArchGetFileMappingLength(ArchMutableFileMapping const & m)
```

AST · строки 313–315

```
314 Возвращает m.get_deleter().GetLength()
```

<a id="sym-756816"></a>

## ArchMapFileReadOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 323 · prototype

```
ARCH_API ArchConstFileMapping ArchMapFileReadOnly(FILE * file,std::string * errMsg=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-756817"></a>

## ArchMapFileReadOnly

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 328 · prototype

```
ARCH_API ArchConstFileMapping ArchMapFileReadOnly(std::string const & path,std::string * errMsg=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-756818"></a>

## ArchMapFileReadWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 338 · prototype

```
ARCH_API ArchMutableFileMapping ArchMapFileReadWrite(FILE * file,std::string * errMsg=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-756819"></a>

## ArchMapFileReadWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 343 · prototype

```
ARCH_API ArchMutableFileMapping ArchMapFileReadWrite(std::string const & path,std::string * errMsg=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-756820"></a>

## ArchMemAdvise

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 357 · prototype

```
ARCH_API void ArchMemAdvise(void const * addr,size_t len,ArchMemAdvice adv)
```

Реализация для этой записи пока не установлена.

<a id="sym-756821"></a>

## ArchQueryMappedMemoryResidency

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 373 · prototype

```
ARCH_API bool ArchQueryMappedMemoryResidency(void const * addr,size_t len,unsigned char * pageMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-756822"></a>

## ArchPRead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 381 · prototype

```
ARCH_API int64_t ArchPRead(FILE * file,void * buffer,size_t count,int64_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-756823"></a>

## ArchPWrite

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 388 · prototype

```
ARCH_API int64_t ArchPWrite(FILE * file,void const * bytes,size_t count,int64_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-756824"></a>

## ArchReadLink

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 393 · prototype

```
ARCH_API std::string ArchReadLink(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-756825"></a>

## ArchFileAdvise

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 407 · prototype

```
ARCH_API void ArchFileAdvise(FILE * file,int64_t offset,size_t count,ArchFileAdvice adv)
```

Реализация для этой записи пока не установлена.

<a id="sym-756826"></a>

## ArchWindowsUtf16ToUtf8

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 413 · prototype

```
ARCH_API std::string ArchWindowsUtf16ToUtf8(const std::wstring & wstr)
```

Комментарий исходника

```
Converts UTF-16 windows string to regular std::string - Windows-only
```

<a id="sym-756827"></a>

## ArchWindowsUtf8ToUtf16

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/fileSystem.h, строка 416 · prototype

```
ARCH_API std::wstring ArchWindowsUtf8ToUtf16(const std::string & str)
```

Комментарий исходника

```
Converts regular std::string to UTF-16 windows string - Windows-only
```

<a id="sym-756828"></a>

## ArchGetPrettierFunctionName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/function.h, строка 32 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API std::string ArchGetPrettierFunctionName(const std::string & function,const std::string & prettyFunction)
```

Реализация для этой записи пока не установлена.

<a id="sym-756829"></a>

## ArchHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/hash.h, строка 26 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API uint32_t ArchHash(const char * data,size_t len)
```

Комментарий исходника

```
Hash \a len bytes of \a data.

To compute a hash value for data that is not contiguous in memory, iterate
over all the contiguous blocks of memory and accumulate the hash value by
passing it on as \p seed.  Note that this is *not* equivalent to hashing the
contiguous pieces as a whole.  Support for that may be added in future.
```

<a id="sym-756830"></a>

## ArchHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/hash.h, строка 28 · prototype

```
ARCH_API uint32_t ArchHash(const char * data,size_t len,uint32_t seed)
```

Комментарий исходника

```
\overload
```

<a id="sym-756831"></a>

## ArchHash64

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/hash.h, строка 37 · prototype

```
ARCH_API uint64_t ArchHash64(const char * data,size_t len)
```

Комментарий исходника

```
Hash \a len bytes of \a data.

To compute a hash value for data that is not contiguous in memory, iterate
over all the contiguous blocks of memory and accumulate the hash value by
passing it on as \p seed.  Note that this is *not* equivalent to hashing the
contiguous pieces as a whole.  Support for that may be added in future.
```

<a id="sym-756832"></a>

## ArchHash64

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/hash.h, строка 39 · prototype

```
ARCH_API uint64_t ArchHash64(const char * data,size_t len,uint64_t seed)
```

Комментарий исходника

```
\overload
```

<a id="sym-756833"></a>

## ArchLibraryOpen

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/library.h, строка 58 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API void * ArchLibraryOpen(const std::string & filename,int flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-756834"></a>

## ArchLibraryError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/library.h, строка 64 · prototype

```
ARCH_API std::string ArchLibraryError()
```

Реализация для этой записи пока не установлена.

<a id="sym-756835"></a>

## ArchLibraryClose

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/library.h, строка 69 · prototype

```
ARCH_API int ArchLibraryClose(void * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-756836"></a>

## ArchLibraryGetSymbolAddress

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/library.h, строка 78 · prototype

```
ARCH_API void * ArchLibraryGetSymbolAddress(void * handle,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-756837"></a>

## ArchIsPtmallocActive

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/mallocHook.h, строка 30 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API bool ArchIsPtmallocActive()
```

Комментарий исходника

```
Return true if ptmalloc is being used as the memory allocator

ptmalloc3 is an external shared library providing implementations of the
standard memory allocation functions (e.g. malloc, free). Consumers with
special behavior that depends on this library may use this function to
determine if it is the active allocator.

\ingroup group_arch_Memory
```

<a id="sym-756838"></a>

## ArchIsStlAllocatorOff

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/mallocHook.h, строка 39 · prototype

```
ARCH_API bool ArchIsStlAllocatorOff()
```

Комментарий исходника

```
Return true if the C++ STL allocator was requested to be turned off.

Under gcc, this is done by setting the environment variable
GLIBCXX_FORCE_NEW, but it might differ (or not even be possible) for other
platforms.

\ingroup group_arch_Memory
```

<a id="sym-756839"></a>

## ArchMallocHook::Initialize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/mallocHook.h, строка 72 · prototype

```
ARCH_API bool ArchMallocHook::Initialize(void * (* mallocWrapper)(size_t,const void *),void * (* reallocWrapper)(void *,size_t,const void *),void * (* memalignWrapper)(size_t,size_t,const void *),void (* freeWrapper)(void *,const void *),std::string * errMsg)
```

Реализация для этой записи пока не установлена.

<a id="sym-756840"></a>

## ArchMallocHook::IsInitialized

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/mallocHook.h, строка 84 · prototype

```
ARCH_API bool ArchMallocHook::IsInitialized()
```

Реализация для этой записи пока не установлена.

<a id="sym-756841"></a>

## ArchMallocHook::Malloc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/mallocHook.h, строка 93 · function

```
ARCH_API void * ArchMallocHook::Malloc(size_t nBytes)
```

AST · строки 93–95

```
94 Возвращает (*_underlyingMallocFunc)(nBytes)
```

<a id="sym-756842"></a>

## ArchMallocHook::Realloc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/mallocHook.h, строка 104 · function

```
ARCH_API void * ArchMallocHook::Realloc(void * ptr,size_t nBytes)
```

AST · строки 104–106

```
105 Возвращает (*_underlyingReallocFunc)(ptr, nBytes)
```

<a id="sym-756843"></a>

## ArchMallocHook::Memalign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/mallocHook.h, строка 115 · function

```
ARCH_API void * ArchMallocHook::Memalign(size_t alignment,size_t nBytes)
```

AST · строки 115–117

```
116 Возвращает (*_underlyingMemalignFunc)(alignment, nBytes)
```

<a id="sym-756844"></a>

## ArchMallocHook::Free

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/mallocHook.h, строка 126 · function

```
ARCH_API void ArchMallocHook::Free(void * ptr)
```

AST · строки 126–128

```
127 Вызывает (*_underlyingFreeFunc)(ptr)
```

<a id="sym-756845"></a>

## ArchSign

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/math.h, строка 40 · function

```
PXR_NAMESPACE_OPEN_SCOPE long ArchSign(long val)
```

AST · строки 40–42

```
41 Возвращает (val > 0) - (val < 0)
```

<a id="sym-756846"></a>

## ArchFloatToBitPattern

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/math.h, строка 46 · function

```
uint32_t ArchFloatToBitPattern(float v)
```

AST · строки 46–53

```
47 Объявляет — union { float _float; uint32_t _uint; } value;
51 Записывает в value._float значение v
52 Возвращает value._uint
```

<a id="sym-756847"></a>

## ArchBitPatternToFloat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/math.h, строка 57 · function

```
float ArchBitPatternToFloat(uint32_t v)
```

AST · строки 57–64

```
58 Объявляет — union { uint32_t _uint; float _float; } value;
62 Записывает в value._uint значение v
63 Возвращает value._float
```

<a id="sym-756848"></a>

## ArchDoubleToBitPattern

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/math.h, строка 68 · function

```
uint64_t ArchDoubleToBitPattern(double v)
```

AST · строки 68–75

```
69 Объявляет — union { double _double; uint64_t _uint; } value;
73 Записывает в value._double значение v
74 Возвращает value._uint
```

<a id="sym-756849"></a>

## ArchBitPatternToDouble

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/math.h, строка 79 · function

```
double ArchBitPatternToDouble(uint64_t v)
```

AST · строки 79–86

```
80 Объявляет — union { uint64_t _uint; double _double; } value;
84 Записывает в value._uint значение v
85 Возвращает value._double
```

<a id="sym-756850"></a>

## ArchSinCosf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/math.h, строка 95 · function

```
void ArchSinCosf(float v,float * s,float * c)
```

Передаёт управление sincosf с аргументами v, s, c. Сам вызов записан как отдельная инструкция.

AST · строки 95–95

```
95 Вызывает sincosf(v, s, c)
```

<a id="sym-756851"></a>

## ArchSinCos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/math.h, строка 98 · function

```
void ArchSinCos(double v,double * s,double * c)
```

Передаёт управление sincos с аргументами v, s, c. Сам вызов записан как отдельная инструкция.

AST · строки 98–98

```
98 Вызывает sincos(v, s, c)
```

<a id="sym-756852"></a>

## ArchSinCosf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/math.h, строка 103 · function

```
void ArchSinCosf(float v,float * s,float * c)
```

AST · строки 103–106

```
104 Записывает в *s значение std::sin(v)
105 Записывает в *c значение std::cos(v)
```

<a id="sym-756853"></a>

## ArchSinCos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/math.h, строка 107 · function

```
void ArchSinCos(double v,double * s,double * c)
```

AST · строки 107–110

```
108 Записывает в *s значение std::sin(v)
109 Записывает в *c значение std::cos(v)
```

<a id="sym-756854"></a>

## ArchCountTrailingZeros

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/math.h, строка 120 · function

```
int ArchCountTrailingZeros(uint64_t x)
```

AST · строки 120–138

```
122 Ветка препроцессора — #if defined(ARCH_COMPILER_GCC) || defined(ARCH_COMPILER_CLANG) && \
124   Возвращает __builtin_ctzl(x)
125   Ветка препроцессора — #elif defined(ARCH_COMPILER_MSVC)
126     Объявляет — unsigned long index;
127     Вызывает _BitScanForward64(&index, x)
128     Возвращает index
129     Ветка препроцессора — #else
131       Записывает в x значение (x ^ (x - 1)) >> 1
132       Объявляет — int c = 0;
133       Цикл — for (; x; ++c)
134         Обновляет x операцией >>= с 1
136       Возвращает c
```

<a id="sym-756855"></a>

## MemoryOverloads::InitMemoryOverrides

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/memoryOverloads.h, строка 19 · prototype

```
ARCH_API void MemoryOverloads::InitMemoryOverrides()
```

Реализация для этой записи пока не установлена.

<a id="sym-756856"></a>

## MemoryOverloads::Malloc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/memoryOverloads.h, строка 21 · prototype

```
ARCH_API void * MemoryOverloads::Malloc(std::size_t size,std::size_t alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-756857"></a>

## MemoryOverloads::Free

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/memoryOverloads.h, строка 22 · prototype

```
ARCH_API void MemoryOverloads::Free(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-756858"></a>

## MemoryOverloads::RegisterMallocFree

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/memoryOverloads.h, строка 23 · prototype

```
ARCH_API void MemoryOverloads::RegisterMallocFree(MallocFuncType mallocFunc,FreeFuncType freeFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-756859"></a>

## ArchRegex::ArchRegex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/regex.h, строка 26 · prototype

```
ArchRegex::ArchRegex()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-756860"></a>

## ArchRegex::ArchRegex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/regex.h, строка 28 · prototype

```
ArchRegex::ArchRegex(ArchRegex &&)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-756861"></a>

## ArchRegex::ArchRegex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/regex.h, строка 29 · prototype

```
ArchRegex::ArchRegex(ArchRegex const &)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-756862"></a>

## ArchRegex::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/regex.h, строка 30 · prototype

```
ArchRegex & ArchRegex::operator =(ArchRegex &&)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-756863"></a>

## ArchRegex::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/regex.h, строка 31 · prototype

```
ArchRegex & ArchRegex::operator =(ArchRegex const &)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-756864"></a>

## ArchRegex::ArchRegex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/regex.h, строка 34 · prototype

```
ARCH_API ArchRegex::ArchRegex(const std::string & pattern,unsigned int flags=0)
```

Комментарий исходника

```
Create with pattern and optional flags.
```

<a id="sym-756865"></a>

## ArchRegex::~ArchRegex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/regex.h, строка 37 · prototype

```
ARCH_API ArchRegex::~ArchRegex()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-756866"></a>

## ArchRegex::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/regex.h, строка 40 · prototype

```
ARCH_API ArchRegex::operator bool() const
```

Комментарий исходника

```
Returns \c true if the regex is valid.
```

<a id="sym-756867"></a>

## ArchRegex::GetError

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/regex.h, строка 44 · prototype

```
ARCH_API std::string ArchRegex::GetError() const
```

Комментарий исходника

```
Returns the reason the regex is invalid or the empty string if
it's valid.
```

<a id="sym-756868"></a>

## ArchRegex::GetFlags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/regex.h, строка 47 · prototype

```
ARCH_API unsigned int ArchRegex::GetFlags() const
```

Комментарий исходника

```
Returns the flags used to construct the regex.
```

<a id="sym-756869"></a>

## ArchRegex::Match

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/regex.h, строка 51 · prototype

```
ARCH_API bool ArchRegex::Match(const std::string & query) const
```

Комментарий исходника

```
Returns \c true if the regex matches \p query anywhere, otherwise
returns \c false.
```

<a id="sym-756870"></a>

## ArchLogFatalProcessState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 51 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API void ArchLogFatalProcessState(const char * reason,const char * message=nullptr,const char * extraLogMsg=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-756871"></a>

## ArchLogCurrentProcessState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 72 · prototype

```
ARCH_API void ArchLogCurrentProcessState(const char * reason,const char * message=nullptr,const char * extraLogMsg=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-756872"></a>

## ArchSetProcessStateLogCommand

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 98 · prototype

```
ARCH_API void ArchSetProcessStateLogCommand(const char * command,const char * const argv[],const char * const fatalArgv[])
```

Реализация для этой записи пока не установлена.

<a id="sym-756873"></a>

## ArchIsAppCrashing

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 105 · prototype

```
ARCH_API bool ArchIsAppCrashing()
```

Реализация для этой записи пока не установлена.

<a id="sym-756874"></a>

## ArchLogSessionInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 113 · prototype

```
ARCH_API void ArchLogSessionInfo(const char * crashStackTrace=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-756875"></a>

## ArchSetLogSession

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 137 · prototype

```
ARCH_API void ArchSetLogSession(const char * command,const char * const argv[],const char * const crashArgv[])
```

Реализация для этой записи пока не установлена.

<a id="sym-756876"></a>

## ArchEnableSessionLogging

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 146 · prototype

```
ARCH_API void ArchEnableSessionLogging()
```

Реализация для этой записи пока не установлена.

<a id="sym-756877"></a>

## ArchPrintStackTrace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 150 · prototype

```
ARCH_API void ArchPrintStackTrace(FILE * fout,const std::string & programName,const std::string & reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-756878"></a>

## ArchPrintStackTrace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 158 · prototype

```
ARCH_API void ArchPrintStackTrace(FILE * fout,const std::string & reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-756879"></a>

## ArchPrintStackTrace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 163 · prototype

```
ARCH_API void ArchPrintStackTrace(std::ostream & out,const std::string & programName,const std::string & reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-756880"></a>

## ArchPrintStackTrace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 171 · prototype

```
ARCH_API void ArchPrintStackTrace(std::ostream & out,const std::string & reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-756881"></a>

## ArchSetStackTraceCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 182 · prototype

```
ARCH_API void ArchSetStackTraceCallback(const ArchStackTraceCallback & cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-756882"></a>

## ArchGetStackTraceCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 187 · prototype

```
ARCH_API void ArchGetStackTraceCallback(ArchStackTraceCallback * cb)
```

Реализация для этой записи пока не установлена.

<a id="sym-756883"></a>

## ArchGetAppLaunchTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 192 · prototype

```
ARCH_API time_t ArchGetAppLaunchTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-756884"></a>

## ArchSetFatalStackLogging

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 200 · prototype

```
ARCH_API void ArchSetFatalStackLogging(bool flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-756885"></a>

## ArchGetFatalStackLogging

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 206 · prototype

```
ARCH_API bool ArchGetFatalStackLogging()
```

Реализация для этой записи пока не установлена.

<a id="sym-756886"></a>

## ArchSetProgramNameForErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 212 · prototype

```
ARCH_API void ArchSetProgramNameForErrors(const char * progName)
```

Реализация для этой записи пока не установлена.

<a id="sym-756887"></a>

## ArchGetProgramNameForErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 217 · prototype

```
ARCH_API const char * ArchGetProgramNameForErrors()
```

Реализация для этой записи пока не установлена.

<a id="sym-756888"></a>

## ArchSetProgramInfoForErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 222 · prototype

```
ARCH_API void ArchSetProgramInfoForErrors(const std::string & key,const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-756889"></a>

## ArchGetProgramInfoForErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 227 · prototype

```
ARCH_API std::string ArchGetProgramInfoForErrors(const std::string & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-756890"></a>

## ArchSetExtraLogInfoForErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 237 · prototype

```
ARCH_API void ArchSetExtraLogInfoForErrors(const std::string & key,std::vector<std::string> const * lines)
```

Реализация для этой записи пока не установлена.

<a id="sym-756891"></a>

## ArchLogStackTrace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 251 · prototype

```
ARCH_API void ArchLogStackTrace(const std::string & progName,const std::string & reason,bool fatal=false,const std::string & sessionLog="")
```

Реализация для этой записи пока не установлена.

<a id="sym-756892"></a>

## ArchLogStackTrace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 267 · prototype

```
ARCH_API void ArchLogStackTrace(const std::string & reason,bool fatal=false,const std::string & sessionLog="")
```

Реализация для этой записи пока не установлена.

<a id="sym-756893"></a>

## ArchGetStackTrace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 276 · prototype

```
ARCH_API std::vector<std::string> ArchGetStackTrace(size_t maxDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-756894"></a>

## ArchGetStackFrames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 284 · prototype

```
ARCH_API void ArchGetStackFrames(size_t maxDepth,std::vector<uintptr_t> * frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-756895"></a>

## ArchGetStackFrames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 289 · prototype

```
ARCH_API size_t ArchGetStackFrames(size_t maxDepth,uintptr_t * frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-756896"></a>

## ArchGetStackFrames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 298 · prototype

```
ARCH_API void ArchGetStackFrames(size_t maxDepth,size_t numFramesToSkipAtTop,std::vector<uintptr_t> * frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-756897"></a>

## ArchGetStackFrames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 305 · prototype

```
ARCH_API size_t ArchGetStackFrames(size_t maxDepth,size_t numFramesToSkipAtTop,uintptr_t * frames)
```

Реализация для этой записи пока не установлена.

<a id="sym-756898"></a>

## ArchPrintStackFrames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 311 · prototype

```
ARCH_API void ArchPrintStackFrames(std::ostream & out,const std::vector<uintptr_t> & frames,bool skipUnknownFrames=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-756899"></a>

## ArchCrashHandlerSystemv

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/stackTrace.h, строка 333 · prototype

```
ARCH_API int ArchCrashHandlerSystemv(const char * pathname,char * const argv[],int timeout,ArchCrashHandlerSystemCB callback,void * userData)
```

Реализация для этой записи пока не установлена.

<a id="sym-756900"></a>

## ArchGetAddressInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/symbols.h, строка 34 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API bool ArchGetAddressInfo(void * address,std::string * objectPath,void ** baseAddress,std::string * symbolName,void ** symbolAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-756901"></a>

## ArchGetCwd

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/systemInfo.h, строка 25 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API std::string ArchGetCwd()
```

Реализация для этой записи пока не установлена.

<a id="sym-756902"></a>

## ArchGetExecutablePath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/systemInfo.h, строка 29 · prototype

```
ARCH_API std::string ArchGetExecutablePath()
```

Реализация для этой записи пока не установлена.

<a id="sym-756903"></a>

## ArchGetPageSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/systemInfo.h, строка 33 · prototype

```
ARCH_API int ArchGetPageSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-756904"></a>

## ArchIsMainThread

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/threads.h, строка 30 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API bool ArchIsMainThread()
```

Комментарий исходника

```
Return true if the calling thread is the main thread, false otherwise.
\ingroup group_arch_Multithreading
```

<a id="sym-756905"></a>

## ArchGetMainThreadId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/threads.h, строка 34 · prototype

```
ARCH_API std::thread::id ArchGetMainThreadId()
```

Комментарий исходника

```
Return the std::thread_id for the thread arch considers to be the "main"
thread.
```

<a id="sym-756906"></a>

## ArchGetTickTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 67 · function

```
uint64_t ArchGetTickTime()
```

AST · строки 67–74

```
69 Ветка препроцессора — #if ARCH_USE_TSC_TIMING
70   Возвращает __rdtsc()
71   Ветка препроцессора — #else
72     Возвращает Arch_TimingClock::now().time_since_epoch().count()
```

<a id="sym-756907"></a>

## ArchGetStartTickTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 82 · function

```
uint64_t ArchGetStartTickTime()
```

AST · строки 82–111

```
84 Объявляет — uint64_t t;
86 Ветка препроцессора — #if ARCH_USE_TSC_TIMING
89   Вызывает std::atomic_signal_fence(std::memory_order_seq_cst)
90   Операция — asm volatile( "lfence\n\t" "rdtsc\n\t" "shl $32, %%rdx\n\t" "or %%rdx, %0\n\t" "lfence" : "=a"(t) : // rdtsc writes rdx // shl modifies cc flags : "rdx", "cc")
102   Ветка препроцессора — #else
104     Вызывает std::atomic_signal_fence(std::memory_order_seq_cst)
105     Записывает в t значение ArchGetTickTime()
106     Вызывает std::atomic_signal_fence(std::memory_order_seq_cst)
110 Возвращает t
```

<a id="sym-756908"></a>

## ArchGetStopTickTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 118 · function

```
uint64_t ArchGetStopTickTime()
```

AST · строки 118–146

```
120 Объявляет — uint64_t t;
122 Ветка препроцессора — #if ARCH_USE_TSC_TIMING
125   Вызывает std::atomic_signal_fence(std::memory_order_seq_cst)
126   Операция — asm volatile( "rdtscp\n\t" "shl $32, %%rdx\n\t" "or %%rdx, %0\n\t" "lfence" : "=a"(t) : // rdtscp writes rcx & rdx // shl modifies cc flags : "rcx", "rdx", "cc")
137   Ветка препроцессора — #else
139     Вызывает std::atomic_signal_fence(std::memory_order_seq_cst)
140     Записывает в t значение ArchGetTickTime()
141     Вызывает std::atomic_signal_fence(std::memory_order_seq_cst)
145 Возвращает t
```

<a id="sym-756909"></a>

## ArchIntervalTimer::ArchIntervalTimer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 152 · function

```
ArchIntervalTimer::ArchIntervalTimer(bool start=true)
```

AST · строки 152–157

```
153 Инициализирует — : _started(start)
154 Если (_started)
155   Записывает в _startTicks значение ArchGetStartTickTime()
```

<a id="sym-756910"></a>

## ArchIntervalTimer::Start

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 159 · function

```
void ArchIntervalTimer::Start()
```

AST · строки 159–162

```
160 Записывает в _started значение true
161 Записывает в _startTicks значение ArchGetStartTickTime()
```

<a id="sym-756911"></a>

## ArchIntervalTimer::IsStarted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 164 · function

```
bool ArchIntervalTimer::IsStarted() const
```

AST · строки 164–166

```
165 Возвращает _started
```

<a id="sym-756912"></a>

## ArchIntervalTimer::GetStartTicks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 168 · function

```
uint64_t ArchIntervalTimer::GetStartTicks() const
```

AST · строки 168–170

```
169 Возвращает _startTicks
```

<a id="sym-756913"></a>

## ArchIntervalTimer::GetCurrentTicks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 172 · function

```
uint64_t ArchIntervalTimer::GetCurrentTicks()
```

Возвращает результат ArchGetStopTickTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–174

```
173 Возвращает ArchGetStopTickTime()
```

<a id="sym-756914"></a>

## ArchIntervalTimer::GetElapsedTicks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 176 · function

```
uint64_t ArchIntervalTimer::GetElapsedTicks()
```

AST · строки 176–181

```
177 Если (!_started)
178   Возвращает 0
180 Возвращает ArchGetStopTickTime() - _startTicks
```

<a id="sym-756915"></a>

## ArchGetTickQuantum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 198 · prototype

```
ARCH_API uint64_t ArchGetTickQuantum()
```

Реализация для этой записи пока не установлена.

<a id="sym-756916"></a>

## ArchGetIntervalTimerTickOverhead

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 203 · prototype

```
ARCH_API uint64_t ArchGetIntervalTimerTickOverhead()
```

Реализация для этой записи пока не установлена.

<a id="sym-756917"></a>

## ArchGetNanosecondsPerTick

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 210 · prototype

```
ARCH_API double ArchGetNanosecondsPerTick()
```

[Разбор связанной реализации](symbols-0757.md#sym-756918)

<a id="sym-756918"></a>

## ArchGetNanosecondsPerTick

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 212 · function

```
double ArchGetNanosecondsPerTick()
```

AST · строки 212–215

```
214 Возвращает 1e+9 * Arch_TimingClock::period::num / Arch_TimingClock::period::den
```

<a id="sym-756919"></a>

## ArchTicksToNanoseconds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 231 · prototype

```
ARCH_API int64_t ArchTicksToNanoseconds(uint64_t nTicks)
```

[Разбор связанной реализации](symbols-0757.md#sym-756920)

<a id="sym-756920"></a>

## ArchTicksToNanoseconds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 233 · function

```
int64_t ArchTicksToNanoseconds(uint64_t nTicks)
```

AST · строки 233–237

```
235 Возвращает static_cast<int64_t>( std::llround(nTicks * ArchGetNanosecondsPerTick()))
```

<a id="sym-756921"></a>

## ArchTicksToSeconds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 244 · prototype

```
ARCH_API double ArchTicksToSeconds(uint64_t nTicks)
```

[Разбор связанной реализации](symbols-0757.md#sym-756922)

<a id="sym-756922"></a>

## ArchTicksToSeconds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 246 · function

```
double ArchTicksToSeconds(uint64_t nTicks)
```

AST · строки 246–249

```
248 Возвращает nTicks * ArchGetNanosecondsPerTick() / 1e+9
```

<a id="sym-756923"></a>

## ArchSecondsToTicks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 256 · prototype

```
ARCH_API uint64_t ArchSecondsToTicks(double seconds)
```

[Разбор связанной реализации](symbols-0757.md#sym-756924)

<a id="sym-756924"></a>

## ArchSecondsToTicks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 258 · function

```
uint64_t ArchSecondsToTicks(double seconds)
```

AST · строки 258–261

```
260 Возвращает seconds * 1e+9 / ArchGetNanosecondsPerTick()
```

<a id="sym-756925"></a>

## Arch_MeasureExecutionTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 266 · prototype

```
ARCH_API uint64_t Arch_MeasureExecutionTime(uint64_t maxTicks,bool * reachedConsensus,void const * m,uint64_t (* callM)(void const *,int))
```

Реализация для этой записи пока не установлена.

<a id="sym-756926"></a>

## ArchMeasureExecutionTime

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 280 · function

```
uint64_t ArchMeasureExecutionTime(Fn const & fn,uint64_t maxTicks=1e7,bool * reachedConsensus=nullptr)
```

AST · строки 280–303

```
285 Объявляет — auto measureN = [&fn](int nTimes) -> uint64_t { ArchIntervalTimer iTimer; for (int i = nTimes; i--; ) { std::atomic_signal_fence(std::memory_order_seq_cst); (void)fn(); std::atomic_signal_fence(std::memory_order_seq_cst); } return iTimer.GetElapsedTicks(); };
295 Операция — using MeasureNType = decltype(measureN);
297 Возвращает Arch_MeasureExecutionTime( maxTicks, reachedConsensus, static_cast<void const *>(&measureN), [](void const *mN, int nTimes) { return (*static_cast<MeasureNType const *>(mN))(nTimes); })
```

<a id="sym-756927"></a>

## ArchMeasureExecutionTime::__anon9fd1b6b30102

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 285 · function

```
uint64_t ArchMeasureExecutionTime::__anon9fd1b6b30102(int nTimes)
```

Лямбда AST · строки 285–293

```
285 Захват лямбды — [&fn]
286 Объявляет — ArchIntervalTimer iTimer;
287 Цикл — for (int i = nTimes; i--; )
288   Вызывает std::atomic_signal_fence(std::memory_order_seq_cst)
289   Операция — (void)fn()
290   Вызывает std::atomic_signal_fence(std::memory_order_seq_cst)
292 Возвращает iTimer.GetElapsedTicks()
```

<a id="sym-756928"></a>

## ArchMeasureExecutionTime::__anon9fd1b6b30202

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/timing.h, строка 300 · function

```
ArchMeasureExecutionTime::__anon9fd1b6b30202(void const *mN, int nTimes)
```

Лямбда AST · строки 300–302

```
300 Захват лямбды — []
301 Возвращает (*static_cast<MeasureNType const *>(mN))(nTimes)
```

<a id="sym-756929"></a>

## ArchReserveVirtualMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/virtualMemory.h, строка 25 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API void * ArchReserveVirtualMemory(size_t numBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-756930"></a>

## ArchCommitVirtualMemoryRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/virtualMemory.h, строка 33 · prototype

```
ARCH_API bool ArchCommitVirtualMemoryRange(void * start,size_t numBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-756931"></a>

## ArchFreeVirtualMemory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/virtualMemory.h, строка 41 · prototype

```
ARCH_API bool ArchFreeVirtualMemory(void * start,size_t numBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-756932"></a>

## ArchSetMemoryProtection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/virtualMemory.h, строка 59 · prototype

```
ARCH_API bool ArchSetMemoryProtection(void const * start,size_t numBytes,ArchMemoryProtection protection)
```

Реализация для этой записи пока не установлена.

<a id="sym-756933"></a>

## ArchVsnprintf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/vsnprintf.h, строка 40 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE ARCH_API int ArchVsnprintf(char * str,size_t size,const char * format,va_list ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-756934"></a>

## ArchStringPrintf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/vsnprintf.h, строка 63 · prototype

```
ARCH_API std::string ArchStringPrintf(const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-756935"></a>

## ArchVStringPrintf

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/arch/vsnprintf.h, строка 78 · prototype

```
ARCH_API std::string ArchVStringPrintf(const char * fmt,va_list ap)
```

Реализация для этой записи пока не установлена.

<a id="sym-756936"></a>

## GfBBox3d::GfBBox3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 74 · function

```
GfBBox3d::GfBBox3d()
```

AST · строки 74–79

```
75 Вызывает _matrix.SetIdentity()
76 Вызывает _inverse.SetIdentity()
77 Записывает в _isDegenerate значение false
78 Записывает в _hasZeroAreaPrimitives значение false
```

<a id="sym-756937"></a>

## GfBBox3d::GfBBox3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 82 · function

```
GfBBox3d::GfBBox3d(const GfRange3d & box)
```

AST · строки 82–88

```
82 Инициализирует — : _box(box)
84 Вызывает _matrix.SetIdentity()
85 Вызывает _inverse.SetIdentity()
86 Записывает в _isDegenerate значение false
87 Записывает в _hasZeroAreaPrimitives значение false
```

<a id="sym-756938"></a>

## GfBBox3d::GfBBox3d

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 91 · function

```
GfBBox3d::GfBBox3d(const GfRange3d & box,const GfMatrix4d & matrix)
```

AST · строки 91–94

```
92 Вызывает Set(box, matrix)
93 Записывает в _hasZeroAreaPrimitives значение false
```

<a id="sym-756939"></a>

## GfBBox3d::Set

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 97 · function

```
void GfBBox3d::Set(const GfRange3d & box,const GfMatrix4d & matrix)
```

AST · строки 97–100

```
98 Записывает в _box значение box
99 Вызывает _SetMatrices(matrix)
```

<a id="sym-756940"></a>

## GfBBox3d::SetMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 104 · function

```
void GfBBox3d::SetMatrix(const GfMatrix4d & matrix)
```

Передаёт управление _SetMatrices с аргументами matrix. Сам вызов записан как отдельная инструкция.

AST · строки 104–106

```
105 Вызывает _SetMatrices(matrix)
```

<a id="sym-756941"></a>

## GfBBox3d::SetRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 110 · function

```
void GfBBox3d::SetRange(const GfRange3d & box)
```

Выполняет присваивание _box из box. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–112

```
111 Записывает в _box значение box
```

<a id="sym-756942"></a>

## GfBBox3d::GetRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 115 · function

```
const GfRange3d & GfBBox3d::GetRange() const
```

Границы Ctags · строки 115–117

```
116 Возвращает _box
```

<a id="sym-756943"></a>

## GfBBox3d::GetBox

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 121 · function

```
const GfRange3d & GfBBox3d::GetBox() const
```

Возвращает результат GetRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–123

```
122 Возвращает GetRange()
```

<a id="sym-756944"></a>

## GfBBox3d::GetMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 126 · function

```
const GfMatrix4d & GfBBox3d::GetMatrix() const
```

Границы Ctags · строки 126–128

```
127 Возвращает _matrix
```

<a id="sym-756945"></a>

## GfBBox3d::GetInverseMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 132 · function

```
const GfMatrix4d & GfBBox3d::GetInverseMatrix() const
```

Границы Ctags · строки 132–134

```
133 Возвращает _inverse
```

<a id="sym-756946"></a>

## GfBBox3d::SetHasZeroAreaPrimitives

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 138 · function

```
void GfBBox3d::SetHasZeroAreaPrimitives(bool hasThem)
```

Выполняет присваивание _hasZeroAreaPrimitives из hasThem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–140

```
139 Записывает в _hasZeroAreaPrimitives значение hasThem
```

<a id="sym-756947"></a>

## GfBBox3d::HasZeroAreaPrimitives

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 144 · function

```
bool GfBBox3d::HasZeroAreaPrimitives() const
```

AST · строки 144–146

```
145 Возвращает _hasZeroAreaPrimitives
```

<a id="sym-756948"></a>

## GfBBox3d::GetVolume

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 150 · prototype

```
GF_API double GfBBox3d::GetVolume() const
```

Реализация для этой записи пока не установлена.

<a id="sym-756949"></a>

## GfBBox3d::Transform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 155 · function

```
void GfBBox3d::Transform(const GfMatrix4d & matrix)
```

Передаёт управление _SetMatrices с аргументами _matrix * matrix. Сам вызов записан как отдельная инструкция.

AST · строки 155–157

```
156 Вызывает _SetMatrices(_matrix * matrix)
```

<a id="sym-756950"></a>

## GfBBox3d::ComputeAlignedRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 163 · prototype

```
GF_API GfRange3d GfBBox3d::ComputeAlignedRange() const
```

Реализация для этой записи пока не установлена.

<a id="sym-756951"></a>

## GfBBox3d::ComputeAlignedBox

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 169 · function

```
GfRange3d GfBBox3d::ComputeAlignedBox() const
```

Возвращает результат ComputeAlignedRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–171

```
170 Возвращает ComputeAlignedRange()
```

<a id="sym-756952"></a>

## GfBBox3d::Combine

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 178 · prototype

```
GF_API GfBBox3d GfBBox3d::Combine(const GfBBox3d & b1,const GfBBox3d & b2)
```

Реализация для этой записи пока не установлена.

<a id="sym-756953"></a>

## GfBBox3d::ComputeCentroid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 183 · prototype

```
GF_API GfVec3d GfBBox3d::ComputeCentroid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-756954"></a>

## hash_value

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 186 · function

```
size_t hash_value(const GfBBox3d & b)
```

Возвращает результат TfHash::Combine с аргументами  b._box, b._matrix . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–191

```
187 Возвращает TfHash::Combine( b._box, b._matrix )
```

<a id="sym-756955"></a>

## GfBBox3d::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 197 · function

```
bool GfBBox3d::operator ==(const GfBBox3d & b) const
```

AST · строки 197–200

```
198 Возвращает (_box == b._box && _matrix == b._matrix)
```

<a id="sym-756956"></a>

## GfBBox3d::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 206 · function

```
bool GfBBox3d::operator !=(const GfBBox3d & that) const
```

AST · строки 206–208

```
207 Возвращает !(*this == that)
```

<a id="sym-756957"></a>

## GfBBox3d::_SetMatrices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 225 · prototype

```
GF_API void GfBBox3d::_SetMatrices(const GfMatrix4d & matrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-756958"></a>

## GfBBox3d::_CombineInOrder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 230 · prototype

```
GfBBox3d GfBBox3d::_CombineInOrder(const GfBBox3d & b1,const GfBBox3d & b2)
```

Комментарий исходника

```
This is used by \c Combine() when it is determined which coordinate
space to use to combine two boxes: \p b2 is transformed into the space
of \p b1 and the results are merged in that space.
```

<a id="sym-756959"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/bbox3d.h, строка 239 · prototype

```
GF_API std::ostream & operator <<(std::ostream &,const GfBBox3d &)
```

Комментарий исходника

```
Output a GfBBox3d using the format [(range) matrix zeroArea]

The zeroArea flag is true or false and indicates whether the
bbox has zero area primitives in it.

\ingroup group_gf_DebuggingOutput
```

<a id="sym-756960"></a>

## GfCamera::GfCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 61 · prototype

```
GF_API GfCamera::GfCamera(const GfMatrix4d & transform=GfMatrix4d (1.0),Projection projection=Perspective,float horizontalAperture=DEFAULT_HORIZONTAL_APERTURE,float verticalAperture=DEFAULT_VERTICAL_APERTURE,float horizontalApertureOffset=0.0,float verticalApertureOffset=0.0,float focalLength=50.0,const GfRange1f & clippingRange=GfRange1f (1,1000000),const std::vector<GfVec4f> & clippingPlanes=std::vector<GfVec4f> (),float fStop=0.0,float focusDistance=0.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-756961"></a>

## GfCamera::SetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 75 · prototype

```
GF_API void GfCamera::SetTransform(const GfMatrix4d & val)
```

Комментарий исходника

```
Sets the transform of the filmback in world space to \p val.
```

<a id="sym-756962"></a>

## GfCamera::SetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 78 · prototype

```
GF_API void GfCamera::SetProjection(const Projection & val)
```

Комментарий исходника

```
Sets the projection type.
```

<a id="sym-756963"></a>

## GfCamera::SetFocalLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 90 · prototype

```
GF_API void GfCamera::SetFocalLength(const float val)
```

Комментарий исходника

```
Sets the focal length in tenths of a world unit (e.g., mm if the world
unit is assumed to be cm).
```

<a id="sym-756964"></a>

## GfCamera::SetHorizontalAperture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 94 · prototype

```
GF_API void GfCamera::SetHorizontalAperture(const float val)
```

Комментарий исходника

```
Sets the width of the projector aperture in tenths of a world unit
(e.g., mm if the world unit is assumed to be cm).
```

<a id="sym-756965"></a>

## GfCamera::SetVerticalAperture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 98 · prototype

```
GF_API void GfCamera::SetVerticalAperture(const float val)
```

Комментарий исходника

```
Sets the height of the projector aperture in tenths of a world unit
(e.g., mm if the world unit is assumed to be cm).
```

<a id="sym-756966"></a>

## GfCamera::SetHorizontalApertureOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 102 · prototype

```
GF_API void GfCamera::SetHorizontalApertureOffset(const float val)
```

Комментарий исходника

```
Sets the horizontal offset of the projector aperture in tenths of a
world unit (e.g., mm if the world unit is assumed to be cm).
```

<a id="sym-756967"></a>

## GfCamera::SetVerticalApertureOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 106 · prototype

```
GF_API void GfCamera::SetVerticalApertureOffset(const float val)
```

Комментарий исходника

```
Sets the vertical offset of the projector aperture in tenths of a
world unit (e.g., mm if the world unit is assumed to be cm).
```

<a id="sym-756968"></a>

## GfCamera::SetPerspectiveFromAspectRatioAndFieldOfView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 119 · prototype

```
GF_API void GfCamera::SetPerspectiveFromAspectRatioAndFieldOfView(float aspectRatio,float fieldOfView,FOVDirection direction,float horizontalAperture=DEFAULT_HORIZONTAL_APERTURE)
```

Реализация для этой записи пока не установлена.

<a id="sym-756969"></a>

## GfCamera::SetOrthographicFromAspectRatioAndSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 130 · prototype

```
GF_API void GfCamera::SetOrthographicFromAspectRatioAndSize(float aspectRatio,float orthographicSize,FOVDirection direction)
```

Реализация для этой записи пока не установлена.

<a id="sym-756970"></a>

## GfCamera::SetFromViewAndProjectionMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 139 · prototype

```
GF_API void GfCamera::SetFromViewAndProjectionMatrix(const GfMatrix4d & viewMatrix,const GfMatrix4d & projMatix,const float focalLength=50.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-756971"></a>

## GfCamera::SetClippingRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 146 · prototype

```
GF_API void GfCamera::SetClippingRange(const GfRange1f & val)
```

Комментарий исходника

```
Sets the clipping range in world units.
```

<a id="sym-756972"></a>

## GfCamera::SetClippingPlanes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 155 · prototype

```
GF_API void GfCamera::SetClippingPlanes(const std::vector<GfVec4f> & val)
```

Комментарий исходника

```
Sets additional arbitrarily oriented clipping planes.
A vector (a,b,c,d) encodes a clipping plane that clips off points
(x,y,z) with

a * x + b * y + c * z + d * 1 < 0

where (x,y,z) are the coordinates in the camera's space.
```

<a id="sym-756973"></a>

## GfCamera::SetFStop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 158 · prototype

```
GF_API void GfCamera::SetFStop(const float val)
```

Комментарий исходника

```
Sets the lens aperture, unitless.
```

<a id="sym-756974"></a>

## GfCamera::SetFocusDistance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 161 · prototype

```
GF_API void GfCamera::SetFocusDistance(const float val)
```

Комментарий исходника

```
Sets the focus distance in world units.
```

<a id="sym-756975"></a>

## GfCamera::GetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 165 · prototype

```
GF_API GfMatrix4d GfCamera::GetTransform() const
```

Комментарий исходника

```
Returns the transform of the filmback in world space.  This is
exactly the transform specified via SetTransform().
```

<a id="sym-756976"></a>

## GfCamera::GetProjection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 168 · prototype

```
GF_API Projection GfCamera::GetProjection() const
```

Комментарий исходника

```
Returns the projection type.
```

<a id="sym-756977"></a>

## GfCamera::GetHorizontalAperture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 172 · prototype

```
GF_API float GfCamera::GetHorizontalAperture() const
```

Комментарий исходника

```
Returns the width of the projector aperture in tenths of a world unit
(e.g., mm if the world unit is assumed to be cm).
```

<a id="sym-756978"></a>

## GfCamera::GetVerticalAperture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 176 · prototype

```
GF_API float GfCamera::GetVerticalAperture() const
```

Комментарий исходника

```
Returns the height of the projector aperture in tenths of a world unit
(e.g., mm if the world unit is assumed to be cm).
```

<a id="sym-756979"></a>

## GfCamera::GetHorizontalApertureOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 182 · prototype

```
GF_API float GfCamera::GetHorizontalApertureOffset() const
```

Комментарий исходника

```
Returns the horizontal offset of the projector aperture in tenths of a
world unit (e.g., mm if the world unit is assumed to be cm).
In particular, an offset is necessary when writing out a stereo camera
with finite convergence distance as two cameras.
```

<a id="sym-756980"></a>

## GfCamera::GetVerticalApertureOffset

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 186 · prototype

```
GF_API float GfCamera::GetVerticalApertureOffset() const
```

Комментарий исходника

```
Returns the vertical offset of the projector aperture in tenths of a
world unit (e.g., mm if the world unit is assumed to be cm).
```

<a id="sym-756981"></a>

## GfCamera::GetAspectRatio

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 189 · prototype

```
GF_API float GfCamera::GetAspectRatio() const
```

Комментарий исходника

```
Returns the projector aperture aspect ratio.
```

<a id="sym-756982"></a>

## GfCamera::GetFocalLength

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 193 · prototype

```
GF_API float GfCamera::GetFocalLength() const
```

Комментарий исходника

```
Returns the focal length in tenths of a world unit (e.g., mm if the
world unit is assumed to be cm).
```

<a id="sym-756983"></a>

## GfCamera::GetFieldOfView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 196 · prototype

```
GF_API float GfCamera::GetFieldOfView(FOVDirection direction) const
```

Комментарий исходника

```
Returns the horizontal or vertical field of view in degrees.
```

<a id="sym-756984"></a>

## GfCamera::GetClippingRange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 199 · prototype

```
GF_API GfRange1f GfCamera::GetClippingRange() const
```

Комментарий исходника

```
Returns the clipping range in world units.
```

<a id="sym-756985"></a>

## GfCamera::GetClippingPlanes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 202 · prototype

```
GF_API const std::vector<GfVec4f> & GfCamera::GetClippingPlanes() const
```

Комментарий исходника

```
Returns additional clipping planes.
```

<a id="sym-756986"></a>

## GfCamera::GetFrustum

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 206 · prototype

```
GF_API GfFrustum GfCamera::GetFrustum() const
```

Комментарий исходника

```
Returns the computed, world-space camera frustum.  The frustum
will always be that of a Y-up, -Z-looking camera.
```

<a id="sym-756987"></a>

## GfCamera::GetFStop

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 209 · prototype

```
GF_API float GfCamera::GetFStop() const
```

Комментарий исходника

```
Returns the lens aperture.
```

<a id="sym-756988"></a>

## GfCamera::GetFocusDistance

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 212 · prototype

```
GF_API float GfCamera::GetFocusDistance() const
```

Комментарий исходника

```
Returns the focus distance in world units.
```

<a id="sym-756989"></a>

## GfCamera::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 215 · prototype

```
GF_API bool GfCamera::operator ==(const GfCamera & other) const
```

Комментарий исходника

```
Equality operator. true iff all parts match.
```

<a id="sym-756990"></a>

## GfCamera::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/camera.h, строка 218 · prototype

```
GF_API bool GfCamera::operator !=(const GfCamera & other) const
```

Комментарий исходника

```
Inequality operator. true iff not equality.
```

<a id="sym-756991"></a>

## GfColor::GfColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/color.h, строка 44 · prototype

```
GF_API GfColor::GfColor()
```

Комментарий исходника

```
The default constructor creates black, in the "lin_rec709" color space.
```

<a id="sym-756992"></a>

## GfColor::GfColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/color.h, строка 49 · prototype

```
GF_API GfColor::GfColor(const GfColorSpace & colorSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-756993"></a>

## GfColor::GfColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/color.h, строка 56 · prototype

```
GF_API GfColor::GfColor(const GfVec3f & rgb,const GfColorSpace & colorSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-756994"></a>

## GfColor::GfColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/color.h, строка 62 · prototype

```
GF_API GfColor::GfColor(const GfColor & color,const GfColorSpace & colorSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-756995"></a>

## GfColor::SetFromPlanckianLocus

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/color.h, строка 71 · prototype

```
GF_API void GfColor::SetFromPlanckianLocus(float kelvin,float luminance)
```

Реализация для этой записи пока не установлена.

<a id="sym-756996"></a>

## GfColor::GetRGB

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/color.h, строка 75 · function

```
GfVec3f GfColor::GetRGB() const
```

AST · строки 75–75

```
75 Возвращает _rgb
```

<a id="sym-756997"></a>

## GfColor::GetColorSpace

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/color.h, строка 79 · function

```
GfColorSpace GfColor::GetColorSpace() const
```

AST · строки 79–79

```
79 Возвращает _colorSpace
```

<a id="sym-756998"></a>

## GfColor::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/color.h, строка 84 · function

```
bool GfColor::operator ==(const GfColor & rh) const
```

AST · строки 84–86

```
85 Возвращает _rgb == rh._rgb && _colorSpace == rh._colorSpace
```

<a id="sym-756999"></a>

## GfColor::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/color.h, строка 91 · function

```
bool GfColor::operator !=(const GfColor & rh) const
```

AST · строки 91–91

```
91 Возвращает !(*this == rh)
```

<a id="sym-757000"></a>

## GfColor::_GetChromaticity

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/base/gf/color.h, строка 100 · prototype

```
GF_API GfVec2f GfColor::_GetChromaticity() const
```

Реализация для этой записи пока не установлена.

