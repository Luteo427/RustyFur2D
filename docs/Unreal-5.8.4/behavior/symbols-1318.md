# Записи 1317001–1318000

[По модулям](README.md) · [Предыдущий том](symbols-1317.md) · [Следующий том](symbols-1319.md)

<a id="sym-1317001"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 45 · prototype

```
DEFINE_STAT(STAT_AudioFinishedDelegatesCalled)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317002"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 46 · prototype

```
DEFINE_STAT(STAT_AudioFinishedDelegates)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317003"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 47 · prototype

```
DEFINE_STAT(STAT_AudioBufferTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317004"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 48 · prototype

```
DEFINE_STAT(STAT_AudioBufferTimeChannels)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317005"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 50 · prototype

```
DEFINE_STAT(STAT_AudioDecompressTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317006"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 51 · prototype

```
DEFINE_STAT(STAT_AudioPrepareDecompressionTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317007"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 52 · prototype

```
DEFINE_STAT(STAT_AudioStreamedDecompressTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317008"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 54 · prototype

```
DEFINE_STAT(STAT_AudioUpdateEffects)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317009"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 55 · prototype

```
DEFINE_STAT(STAT_AudioEvaluateConcurrency)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317010"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 56 · prototype

```
DEFINE_STAT(STAT_AudioUpdateSources)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317011"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 57 · prototype

```
DEFINE_STAT(STAT_AudioResourceCreationTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317012"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 58 · prototype

```
DEFINE_STAT(STAT_AudioSourceInitTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317013"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 59 · prototype

```
DEFINE_STAT(STAT_AudioSourceCreateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317014"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 60 · prototype

```
DEFINE_STAT(STAT_AudioSubmitBuffersTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317015"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 61 · prototype

```
DEFINE_STAT(STAT_AudioStartSources)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317016"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 62 · prototype

```
DEFINE_STAT(STAT_AudioGatherWaveInstances)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317017"></a>

## DEFINE_STAT

Source/Runtime/Engine/Private/Audio.cpp, строка 63 · prototype

```
DEFINE_STAT(STAT_AudioFindNearestLocation)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1317018"></a>

## IsAudioPluginEnabled

Source/Runtime/Engine/Private/Audio.cpp, строка 114 · function

```
bool IsAudioPluginEnabled(EAudioPlugin PluginType)
```

AST · строки 114–129

```
116 Выбор ветви — switch (PluginType)
118   Ветка EAudioPlugin::SPATIALIZATION
119     Возвращает AudioPluginUtilities::GetDesiredSpatializationPlugin() != nullptr
120   Ветка EAudioPlugin::REVERB
121     Возвращает AudioPluginUtilities::GetDesiredReverbPlugin() != nullptr
122   Ветка EAudioPlugin::OCCLUSION
123     Возвращает AudioPluginUtilities::GetDesiredOcclusionPlugin() != nullptr
124   Ветка EAudioPlugin::MODULATION
125     Возвращает AudioPluginUtilities::GetDesiredModulationPlugin() != nullptr
126   Ветка default
127     Возвращает false
```

<a id="sym-1317019"></a>

## GetAudioPluginCustomSettingsClass

Source/Runtime/Engine/Private/Audio.cpp, строка 131 · function

```
UClass * GetAudioPluginCustomSettingsClass(EAudioPlugin PluginType)
```

AST · строки 131–182

```
133 Выбор ветви — switch (PluginType)
135   Ветка EAudioPlugin::SPATIALIZATION
137     Если (IAudioSpatializationFactory* Factory = AudioPluginUtilities::GetDesiredSpatializationPlugin())
139       Возвращает Factory->GetCustomSpatializationSettingsClass()
142     Выходит из ближайшего цикла или switch — break;
144   Ветка EAudioPlugin::REVERB
146     Если (IAudioReverbFactory* Factory = AudioPluginUtilities::GetDesiredReverbPlugin())
148       Возвращает Factory->GetCustomReverbSettingsClass()
151     Выходит из ближайшего цикла или switch — break;
153   Ветка EAudioPlugin::OCCLUSION
155     Если (IAudioOcclusionFactory* Factory = AudioPluginUtilities::GetDesiredOcclusionPlugin())
157       Возвращает Factory->GetCustomOcclusionSettingsClass()
160     Выходит из ближайшего цикла или switch — break;
162   Ветка EAudioPlugin::MODULATION
164     Возвращает nullptr
167   Ветка EAudioPlugin::SOURCEDATAOVERRIDE
169     Если (IAudioSourceDataOverrideFactory* Factory = AudioPluginUtilities::GetDesiredSourceDataOverridePlugin())
171       Возвращает Factory->GetCustomSourceDataOverrideSettingsClass()
174     Выходит из ближайшего цикла или switch — break;
176   Ветка default
177   Операция — static_assert(static_cast<uint32>(EAudioPlugin::COUNT) == 5, "Possible missing audio plugin type case coverage");
178   Выходит из ближайшего цикла или switch — break;
181 Возвращает nullptr
```

<a id="sym-1317020"></a>

## IsSpatializationCVarEnabled

Source/Runtime/Engine/Private/Audio.cpp, строка 184 · function

```
bool IsSpatializationCVarEnabled()
```

Результат определяет оператор != для левого операнда AllowAudioSpatializationCVar и правого операнда 0.

AST · строки 184–187

```
186 Возвращает AllowAudioSpatializationCVar != 0
```

<a id="sym-1317021"></a>

## FWaveInstance::GetEffectiveModulationValue

Source/Runtime/Engine/Private/Audio.cpp, строка 189 · function

```
float FWaveInstance::GetEffectiveModulationValue(const EModulationDestination InDestination) const
```

AST · строки 189–196

```
191 Объявляет — FSoundModulationDestinationSettings Settings;
192 Объявляет — float OutValue;
193 Вызывает CalculateInheritedModulationSettingsAndValue(InDestination, Settings, OutValue)
195 Возвращает OutValue
```

<a id="sym-1317022"></a>

## FWaveInstance::GetEffectiveModulationSettings

Source/Runtime/Engine/Private/Audio.cpp, строка 198 · function

```
FSoundModulationDestinationSettings FWaveInstance::GetEffectiveModulationSettings(const EModulationDestination InDestination) const
```

AST · строки 198–205

```
200 Объявляет — FSoundModulationDestinationSettings Settings;
201 Объявляет — float OutValue;
202 Вызывает CalculateInheritedModulationSettingsAndValue(InDestination, Settings, OutValue)
204 Возвращает Settings
```

<a id="sym-1317023"></a>

## FWaveInstance::GetParameterBasedOnDestination

Source/Runtime/Engine/Private/Audio.cpp, строка 207 · function

```
Audio::FModulationParameter FWaveInstance::GetParameterBasedOnDestination(const EModulationDestination InDestination)
```

AST · строки 207–239

```
209 Выбор ветви — switch (InDestination)
211   Ветка EModulationDestination::Volume
212     Если (const Audio::FModulationParameter* Parameter = Audio::GetModulationParameterPtr(AudioModulationPrivate::VolumeParameterName))
214       Возвращает *Parameter
216     Выходит из ближайшего цикла или switch — break;
217   Ветка EModulationDestination::Pitch
218     Если (const Audio::FModulationParameter* Parameter = Audio::GetModulationParameterPtr(AudioModulationPrivate::PitchParameterName))
220       Возвращает *Parameter
222     Выходит из ближайшего цикла или switch — break;
223   Ветка EModulationDestination::Highpass
224     Если (const Audio::FModulationParameter* Parameter = Audio::GetModulationParameterPtr(AudioModulationPrivate::HighpassParameterName))
226       Возвращает *Parameter
228     Выходит из ближайшего цикла или switch — break;
229   Ветка EModulationDestination::Lowpass
230     Если (const Audio::FModulationParameter* Parameter = Audio::GetModulationParameterPtr(AudioModulationPrivate::LowpassParameterName))
232       Возвращает *Parameter
234     Выходит из ближайшего цикла или switch — break;
235   Ветка default
236     Выходит из ближайшего цикла или switch — break;
238 Возвращает Audio::GetDefaultModulationParameter()
```

<a id="sym-1317024"></a>

## FWaveInstance::CalculateInheritedModulationSettingsAndValue

Source/Runtime/Engine/Private/Audio.cpp, строка 241 · function

```
void FWaveInstance::CalculateInheritedModulationSettingsAndValue(const EModulationDestination InDestination,FSoundModulationDestinationSettings & InOutSettings,float & OutValue) const
```

AST · строки 241–371

```
243 Объявляет — const Audio::FModulationParameter& InParam = GetParameterBasedOnDestination(InDestination);
245 Записывает в OutValue значение InParam.DefaultValue
247 Объявляет — const FActiveSound& InActiveSound = *ActiveSound;
248 Объявляет — const FSoundModulationDestinationSettings& InWaveSettings = WaveData->ModulationSettings.GetSettingsForDestination(InDestination);
249 Объявляет — EModulationRouting InWaveRouting = WaveData->ModulationSettings.GetRoutingForDestination(InDestination);
251 Объявляет — const USoundClass* EffectiveSoundClass = InActiveSound.GetSoundClass();
252 Если (SoundClass)
254   Записывает в EffectiveSoundClass значение SoundClass
257 Объявляет — auto MixInRoutedValue = [&InParam](float& InOutValueA, float InValueB) { if (InParam.bRequiresConversion) { InParam.NormalizedFunction(InOutValueA); InParam.NormalizedFunction(InValueB); } InParam.MixFunction(InOutValueA, InValueB); if (InParam.bRequiresConversion) { InParam.UnitFunction(InOutValueA); } };
271 Объявляет — auto UnionSoundClassSettings = [&](FSoundModulationDestinationSettings& Settings) { if (EffectiveSoundClass) { const FSoundModulationDestinationSettings& ClassSettings = EffectiveSoundClass->Properties.ModulationSettings.GetSettingsForDestination(InDestination); OutValue = Settings.Value; MixInRoutedValue(OutValue, ClassSettings.Value); Settings.Modulators = Settings.Modulators.Union(ClassSettings.Modulators); } };
282 Выбор ветви — switch (InActiveSound.ModulationRouting.GetRoutingForDestination(InDestination))
284   Ветка EModulationRouting::Union
286     Объявляет — FSoundModulationDestinationSettings UnionSettings = InActiveSound.ModulationRouting.GetSettingsForDestination(InDestination);
287     Выбор ветви — switch (InWaveRouting)
289       Ветка EModulationRouting::Union
291         Записывает в OutValue значение UnionSettings.Value
292         Вызывает MixInRoutedValue(OutValue, InWaveSettings.Value)
293         Записывает в UnionSettings.Modulators значение UnionSettings.Modulators.Union(InWaveSettings.Modulators)
294         Вызывает UnionSoundClassSettings(UnionSettings)
296         Выходит из ближайшего цикла или switch — break;
298       Ветка EModulationRouting::Inherit
300         Вызывает UnionSoundClassSettings(UnionSettings)
302         Выходит из ближайшего цикла или switch — break;
304       Ветка EModulationRouting::Override
306         Записывает в OutValue значение UnionSettings.Value
307         Вызывает MixInRoutedValue(OutValue, InWaveSettings.Value)
308         Записывает в UnionSettings.Modulators значение UnionSettings.Modulators.Union(InWaveSettings.Modulators)
310         Выходит из ближайшего цикла или switch — break;
312       Ветка EModulationRouting::Disable
313       Ветка default
314         Выходит из ближайшего цикла или switch — break;
317     Записывает в InOutSettings значение UnionSettings
318     Записывает в OutValue значение UnionSettings.Value
319     Завершает вызов без значения
322   Ветка EModulationRouting::Inherit
324     Выбор ветви — switch (InWaveRouting)
326       Ветка EModulationRouting::Union
328         Объявляет — FSoundModulationDestinationSettings UnionSettings = InWaveSettings;
329         Вызывает UnionSoundClassSettings(UnionSettings)
330         Записывает в InOutSettings значение UnionSettings
331         Записывает в OutValue значение UnionSettings.Value
333         Выходит из ближайшего цикла или switch — break;
335       Ветка EModulationRouting::Inherit
337         Если (EffectiveSoundClass)
339           Объявляет — FSoundModulationDestinationSettings InheritSettings = EffectiveSoundClass->Properties.ModulationSettings.GetSettingsForDestination(InDestination);
340           Записывает в InOutSettings значение InheritSettings
341           Записывает в OutValue значение InheritSettings.Value
344         Выходит из ближайшего цикла или switch — break;
346       Ветка EModulationRouting::Override
348         Записывает в InOutSettings значение InWaveSettings
349         Записывает в OutValue значение InWaveSettings.Value
352       Ветка EModulationRouting::Disable
353       Ветка default
354         Выходит из ближайшего цикла или switch — break;
357     Выходит из ближайшего цикла или switch — break;
359   Ветка EModulationRouting::Override
361     Объявляет — FSoundModulationDestinationSettings OverrideSettings = InActiveSound.ModulationRouting.GetSettingsForDestination(InDestination);
362     Записывает в InOutSettings значение OverrideSettings
363     Записывает в OutValue значение OverrideSettings.Value
365     Выходит из ближайшего цикла или switch — break;
367   Ветка EModulationRouting::Disable
368   Ветка default
369     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1317025"></a>

## FWaveInstance::CalculateInheritedModulationSettingsAndValue::__anon48326bca0102

Source/Runtime/Engine/Private/Audio.cpp, строка 258 · function

```
FWaveInstance::CalculateInheritedModulationSettingsAndValue::__anon48326bca0102(float& InOutValueA, float InValueB)
```

Лямбда AST · строки 258–269

```
257 Захват лямбды — [&InParam]
259 Если (InParam.bRequiresConversion)
261   Вызывает InParam.NormalizedFunction(InOutValueA)
262   Вызывает InParam.NormalizedFunction(InValueB)
264 Вызывает InParam.MixFunction(InOutValueA, InValueB)
265 Если (InParam.bRequiresConversion)
267   Вызывает InParam.UnitFunction(InOutValueA)
```

<a id="sym-1317026"></a>

## FWaveInstance::CalculateInheritedModulationSettingsAndValue::__anon48326bca0202

Source/Runtime/Engine/Private/Audio.cpp, строка 272 · function

```
FWaveInstance::CalculateInheritedModulationSettingsAndValue::__anon48326bca0202(FSoundModulationDestinationSettings& Settings)
```

Лямбда AST · строки 272–280

```
271 Захват лямбды — [&]
273 Если (EffectiveSoundClass)
275   Объявляет — const FSoundModulationDestinationSettings& ClassSettings = EffectiveSoundClass->Properties.ModulationSettings.GetSettingsForDestination(InDestination);
276   Записывает в OutValue значение Settings.Value
277   Вызывает MixInRoutedValue(OutValue, ClassSettings.Value)
278   Записывает в Settings.Modulators значение Settings.Modulators.Union(ClassSettings.Modulators)
```

<a id="sym-1317027"></a>

## FSoundBuffer::~FSoundBuffer

Source/Runtime/Engine/Private/Audio.cpp, строка 377 · function

```
FSoundBuffer::~FSoundBuffer()
```

AST · строки 377–379

```
378 Пустое тело функции.
```

<a id="sym-1317028"></a>

## FSoundBuffer::GetSoundClassName

Source/Runtime/Engine/Private/Audio.cpp, строка 386 · function

```
FName FSoundBuffer::GetSoundClassName()
```

AST · строки 386–436

```
389 Цикл — for (TObjectIterator<USoundBase> It; It; ++It)
391   Объявляет — USoundCue* Cue = Cast<USoundCue>(*It);
392   Если (Cue)
395     Объявляет — TArray<USoundNodeWavePlayer*> WavePlayers;
396     Вызывает Cue->RecursiveFindNode<USoundNodeWavePlayer>(Cue->FirstNode, WavePlayers)
399     Цикл — for (int32 WaveIndex = 0; WaveIndex < WavePlayers.Num(); ++WaveIndex)
401       Объявляет — USoundWave* WaveNode = WavePlayers[WaveIndex]->GetSoundWave();
402       Если (WaveNode != NULL)
404         Если (WaveNode->ResourceID == ResourceID)
406           Если (Cue->GetSoundClass())
408             Возвращает Cue->GetSoundClass()->GetFName()
410           Иначе
412             Возвращает NAME_None
418   Иначе
420     Объявляет — USoundWave* Wave = Cast<USoundWave>(*It);
421     Если (Wave && Wave->ResourceID == ResourceID)
423       Если (Wave->GetSoundClass())
425         Возвращает Wave->GetSoundClass()->GetFName()
427       Иначе
429         Возвращает NAME_None
435 Возвращает NAME_None
```

<a id="sym-1317029"></a>

## FSoundBuffer::GetChannelsDesc

Source/Runtime/Engine/Private/Audio.cpp, строка 438 · function

```
FString FSoundBuffer::GetChannelsDesc()
```

AST · строки 438–453

```
440 Выбор ветви — switch (NumChannels)
442   Ветка 1
443     Возвращает FString("Mono")
444   Ветка 2
445     Возвращает FString("Stereo")
446   Ветка 6
447     Возвращает FString("5.1")
448   Ветка 8
449     Возвращает FString("7.1")
450   Ветка default
451     Возвращает FString::Printf(TEXT("%d Channels"), NumChannels)
```

<a id="sym-1317030"></a>

## FSoundBuffer::Describe

Source/Runtime/Engine/Private/Audio.cpp, строка 455 · function

```
FString FSoundBuffer::Describe(bool bUseLongName)
```

AST · строки 455–464

```
458 Объявляет — const FName SoundClassName = GetSoundClassName();
459 Объявляет — FString AllocationString = bAllocationInPermanentPool ? TEXT("Permanent, ") : TEXT("");
460 Объявляет — FString ChannelsDesc = GetChannelsDesc();
461 Объявляет — FString SoundName = bUseLongName ? ResourceName : FPaths::GetExtension(ResourceName);
463 Возвращает FString::Printf(TEXT("%8.2fkb, %s%s, '%s', Class: %s"), GetSize() / 1024.0f, *AllocationString, *ChannelsDesc, *ResourceName, *SoundClassName.ToString())
```

<a id="sym-1317031"></a>

## FSoundSource::~FSoundSource

Source/Runtime/Engine/Private/Audio.cpp, строка 470 · prototype

```
FSoundSource::~FSoundSource()
```

Явное объявление · строки 470–470

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1317032"></a>

## FSoundSource::Describe

Source/Runtime/Engine/Private/Audio.cpp, строка 472 · function

```
FString FSoundSource::Describe(bool bUseLongName)
```

AST · строки 472–478

```
474 Возвращает FString::Printf(TEXT("Wave: %s, Volume: %6.2f, Owner: %s"), bUseLongName ? *WaveInstance->WaveData->GetPathName() : *WaveInstance->WaveData->GetName(), WaveInstance->GetVolume(), WaveInstance->ActiveSound ? *WaveInstance->ActiveSound->GetOwnerName() : TEXT("None"))
```

<a id="sym-1317033"></a>

## FSoundSource::Stop

Source/Runtime/Engine/Private/Audio.cpp, строка 480 · function

```
void FSoundSource::Stop()
```

AST · строки 480–496

```
482 Если (WaveInstance)
485   Вызывает WaveInstance->SetEnvelopeValue(0.0f)
486   Вызывает NotifyPlaybackData()
488   Вызывает check(AudioDevice)
489   Вызывает AudioDevice->WaveInstanceSourceMap.Remove(WaveInstance)
490   Вызывает WaveInstance->NotifyFinished(true)
491   Записывает в WaveInstance значение nullptr
495 Вызывает AudioDevice->FreeSources.AddUnique(this)
```

<a id="sym-1317034"></a>

## FSoundSource::SetPauseByGame

Source/Runtime/Engine/Private/Audio.cpp, строка 498 · function

```
void FSoundSource::SetPauseByGame(bool bInIsPauseByGame)
```

AST · строки 498–502

```
500 Записывает в bIsPausedByGame значение bInIsPauseByGame
501 Вызывает UpdatePause()
```

<a id="sym-1317035"></a>

## FSoundSource::SetPauseManually

Source/Runtime/Engine/Private/Audio.cpp, строка 504 · function

```
void FSoundSource::SetPauseManually(bool bInIsPauseManually)
```

AST · строки 504–508

```
506 Записывает в bIsManuallyPaused значение bInIsPauseManually
507 Вызывает UpdatePause()
```

<a id="sym-1317036"></a>

## FSoundSource::UpdatePause

Source/Runtime/Engine/Private/Audio.cpp, строка 510 · function

```
void FSoundSource::UpdatePause()
```

AST · строки 510–520

```
512 Если (IsPaused() && !bIsPausedByGame && !bIsManuallyPaused)
514   Вызывает Play()
516 Иначе
516   Если (!IsPaused() && (bIsManuallyPaused || bIsPausedByGame))
518     Вызывает Pause()
```

<a id="sym-1317037"></a>

## FSoundSource::IsGameOnly

Source/Runtime/Engine/Private/Audio.cpp, строка 522 · function

```
bool FSoundSource::IsGameOnly() const
```

AST · строки 522–525

```
524 Возвращает (WaveInstance && !WaveInstance->bIsUISound)
```

<a id="sym-1317038"></a>

## FSoundSource::SetReverbApplied

Source/Runtime/Engine/Private/Audio.cpp, строка 527 · function

```
bool FSoundSource::SetReverbApplied(bool bHardwareAvailable)
```

AST · строки 527–541

```
532 Записывает в bReverbApplied значение WaveInstance->bReverb && bHardwareAvailable
535 Если (WaveInstance->bIsMusic)
537   Записывает в bReverbApplied значение false
540 Возвращает (bReverbApplied)
```

<a id="sym-1317039"></a>

## FSoundSource::SetLFEBleed

Source/Runtime/Engine/Private/Audio.cpp, строка 543 · function

```
float FSoundSource::SetLFEBleed()
```

AST · строки 543–553

```
545 Записывает в LFEBleed значение WaveInstance->LFEBleed
547 Если (AudioDevice->GetMixDebugState() == DEBUGSTATE_TestLFEBleed)
549   Записывает в LFEBleed значение 10.0f
552 Возвращает LFEBleed
```

<a id="sym-1317040"></a>

## FSoundSource::SetFilterFrequency

Source/Runtime/Engine/Private/Audio.cpp, строка 555 · function

```
void FSoundSource::SetFilterFrequency()
```

AST · строки 555–623

```
558 Выбор ветви — switch (AudioDevice->GetMixDebugState())
560   Ветка DEBUGSTATE_TestLPF
562     Записывает в LPFFrequency значение MIN_FILTER_FREQUENCY
564     Выходит из ближайшего цикла или switch — break;
566   Ветка DEBUGSTATE_DisableLPF
568     Записывает в LPFFrequency значение MAX_FILTER_FREQUENCY
570     Выходит из ближайшего цикла или switch — break;
572   Ветка default
575     Объявляет — float OcclusionFilterScale = 1.0f;
576     Если (OcclusionFilterScaleEnabledCVar == 1 && !FMath::IsNearlyEqual(WaveInstance->OcclusionFilterFrequency, MAX_FILTER_FREQUENCY))
578       Записывает в OcclusionFilterScale значение 0.25f
582     Записывает в LPFFrequency значение WaveInstance->OcclusionFilterFrequency * OcclusionFilterScale
584     Если (WaveInstance->bEnableLowPassFilter)
586       Записывает в LPFFrequency значение FMath::Min(LPFFrequency, WaveInstance->LowPassFilterFrequency)
589     Записывает в LPFFrequency значение FMath::Min(LPFFrequency, WaveInstance->AmbientZoneFilterFrequency)
590     Записывает в LPFFrequency значение FMath::Min(LPFFrequency, WaveInstance->AttenuationLowpassFilterFrequency)
591     Записывает в LPFFrequency значение FMath::Min(LPFFrequency, WaveInstance->SoundClassFilterFrequency)
593     Выходит из ближайшего цикла или switch — break;
597 Выбор ветви — switch (AudioDevice->GetMixDebugState())
599   Ветка DEBUGSTATE_TestHPF
601     Записывает в HPFFrequency значение MAX_FILTER_FREQUENCY
603     Выходит из ближайшего цикла или switch — break;
605   Ветка DEBUGSTATE_DisableHPF
607     Записывает в HPFFrequency значение MIN_FILTER_FREQUENCY
609     Выходит из ближайшего цикла или switch — break;
611   Ветка default
614     Записывает в HPFFrequency значение WaveInstance->AttenuationHighpassFilterFrequency
616     Если (WaveInstance->bEnableHighPassFilter)
618       Записывает в HPFFrequency значение FMath::Max(HPFFrequency, WaveInstance->HighPassFilterFrequency)
621     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1317041"></a>

## FSoundSource::UpdateStereoEmitterPositions

Source/Runtime/Engine/Private/Audio.cpp, строка 625 · function

```
void FSoundSource::UpdateStereoEmitterPositions()
```

AST · строки 625–658

```
628 Вызывает check(WaveInstance->GetUseSpatialization())
629 Вызывает check(GetNumChannels() == 2)
631 Если (!DisableStereoSpreadCvar && WaveInstance->StereoSpread > 0.0f)
634   Объявляет — FVector ListenerPosition;
636   Объявляет — const bool bAllowAttenuationOverride = false;
637   Объявляет — const int32 ListenerIndex = WaveInstance->ActiveSound ? WaveInstance->ActiveSound->GetClosestListenerIndex() : 0;
638   Вызывает AudioDevice->GetListenerPosition(ListenerIndex, ListenerPosition, bAllowAttenuationOverride)
639   Объявляет — FVector ListenerToSourceDir = (WaveInstance->Location - ListenerPosition).GetSafeNormal();
641   Объявляет — float HalfSpread = 0.5f * WaveInstance->StereoSpread;
644   Объявляет — FVector LeftEmitterDir = FVector::CrossProduct(ListenerToSourceDir, FVector::UpVector);
645   Объявляет — FVector LeftEmitterOffset = LeftEmitterDir * HalfSpread;
648   Записывает в LeftChannelSourceLocation значение WaveInstance->Location + LeftEmitterOffset
651   Записывает в RightChannelSourceLocation значение WaveInstance->Location - LeftEmitterOffset
653 Иначе
655   Записывает в LeftChannelSourceLocation значение WaveInstance->Location
656   Записывает в RightChannelSourceLocation значение WaveInstance->Location
```

<a id="sym-1317042"></a>

## FSoundSource::GetDebugVolume

Source/Runtime/Engine/Private/Audio.cpp, строка 660 · function

```
float FSoundSource::GetDebugVolume(const float InVolume)
```

AST · строки 660–722

```
662 Объявляет — float OutVolume = InVolume;
664 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
667   Если (!GEngine || !GEngine->GetAudioDeviceManager() || !WaveInstance || !DebugInfo.IsValid() )
669     Возвращает OutVolume
673   Объявляет — Audio::FAudioDebugger& Debugger = GEngine->GetAudioDeviceManager()->GetDebugger();
674   Объявляет — FDebugInfo Info;
677   Если (OutVolume != 0.0f)
679     Вызывает Debugger.QuerySoloMuteSoundWave(WaveInstance->GetName(), Info.bIsSoloed, Info.bIsMuted, Info.MuteSoloReason)
680     Если (Info.bIsMuted)
682       Записывает в OutVolume значение 0.0f
687   Если (OutVolume != 0.0f && WaveInstance->ActiveSound)
689     Если (USoundBase* ActiveSound= WaveInstance->ActiveSound->GetSound())
691       Вызывает Debugger.QuerySoloMuteSoundCue(ActiveSound->GetName(), Info.bIsSoloed, Info.bIsMuted, Info.MuteSoloReason)
692       Если (Info.bIsMuted)
694         Записывает в OutVolume значение 0.0f
700   Если (OutVolume != 0.0f && WaveInstance->SoundClass)
702     Объявляет — FString SoundClassName;
703     Вызывает WaveInstance->SoundClass->GetName(SoundClassName)
704     Вызывает Debugger.QuerySoloMuteSoundClass(SoundClassName, Info.bIsSoloed, Info.bIsMuted, Info.MuteSoloReason)
705     Если (Info.bIsMuted)
707       Записывает в OutVolume значение 0.0f
712   Объявляет — FScopeLock Lock(&DebugInfo->CS);
714   Записывает в DebugInfo->bIsMuted значение Info.bIsMuted
715   Записывает в DebugInfo->bIsSoloed значение Info.bIsSoloed
716   Записывает в DebugInfo->MuteSoloReason значение MoveTemp(Info.MuteSoloReason)
721 Возвращает OutVolume
```

<a id="sym-1317043"></a>

## FSoundSource::GetSpatializationParams

Source/Runtime/Engine/Private/Audio.cpp, строка 724 · function

```
FSpatializationParams FSoundSource::GetSpatializationParams()
```

AST · строки 724–817

```
726 Объявляет — FSpatializationParams Params;
729 Записывает в Params.AudioClock значение AudioDevice->GetAudioTime()
731 Если (WaveInstance->GetUseSpatialization())
733   Объявляет — FVector EmitterPosition = AudioDevice->GetListenerTransformedDirection(WaveInstance->Location, &Params.Distance);
736   Записывает в Params.AttenuationDistance значение AudioDevice->GetDistanceToNearestListener(WaveInstance->Location)
739   Если (WaveInstance->NonSpatializedRadiusStart > 0.0f)
741     Объявляет — float NonSpatializedRadiusEnd = FMath::Min(WaveInstance->NonSpatializedRadiusStart, WaveInstance->NonSpatializedRadiusEnd);
743     Если (Params.Distance > 0.0f)
746       Если (NonSpatializedRadiusEnd > 0.0f)
749         Если (Params.Distance < WaveInstance->NonSpatializedRadiusStart)
751           Объявляет — float NonSpatializationRange = WaveInstance->NonSpatializedRadiusStart - NonSpatializedRadiusEnd;
752           Записывает в NonSpatializationRange значение FMath::Max(NonSpatializationRange, 1.0f)
753           Записывает в Params.NonSpatializedAmount значение FMath::Clamp((WaveInstance->NonSpatializedRadiusStart - Params.Distance)/ NonSpatializationRange, 0.0f, 1.0f)
756       Иначе
759         Объявляет — static const float MaxNormalizedRadius = 1000000.0f;
760         Объявляет — float NormalizedOmniRadus = FMath::Clamp(WaveInstance->NonSpatializedRadiusStart / Params.Distance, 0.0f, MaxNormalizedRadius);
761         Если (NormalizedOmniRadus > 1.0f)
763           Объявляет — float NormalizedOmniRadusSquared = NormalizedOmniRadus * NormalizedOmniRadus;
764           Записывает в Params.NonSpatializedAmount значение 1.0f - 1.0f / NormalizedOmniRadusSquared
766         Иначе
768           Записывает в Params.NonSpatializedAmount значение 0.0f
776   Иначе
778     Записывает в Params.NonSpatializedAmount значение 0.0f
781   Записывает в Params.EmitterPosition значение EmitterPosition
783   Если (GetNumChannels() == 2)
785     Записывает в Params.LeftChannelPosition значение AudioDevice->GetListenerTransformedDirection(LeftChannelSourceLocation, nullptr)
786     Записывает в Params.RightChannelPosition значение AudioDevice->GetListenerTransformedDirection(RightChannelSourceLocation, nullptr)
790 Иначе
792   Записывает в Params.NormalizedOmniRadius значение 0.0f
793   Записывает в Params.NonSpatializedAmount значение 0.0f
794   Записывает в Params.Distance значение 0.0f
795   Записывает в Params.EmitterPosition значение FVector::ZeroVector
797 Записывает в Params.EmitterWorldPosition значение WaveInstance->Location
799 Объявляет — int32 ListenerIndex = 0;
800 Если (WaveInstance->ActiveSound != nullptr)
802   Записывает в Params.EmitterWorldRotation значение WaveInstance->ActiveSound->Transform.GetRotation()
803   Записывает в ListenerIndex значение WaveInstance->ActiveSound->GetClosestListenerIndex()
805 Иначе
807   Записывает в Params.EmitterWorldRotation значение FQuat::Identity
811 Объявляет — FTransform ListenerTransform;
812 Вызывает AudioDevice->GetListenerTransform(ListenerIndex, ListenerTransform)
813 Записывает в Params.ListenerOrientation значение ListenerTransform.GetRotation()
814 Записывает в Params.ListenerPosition значение ListenerTransform.GetLocation()
816 Возвращает Params
```

<a id="sym-1317044"></a>

## FSoundSource::InitCommon

Source/Runtime/Engine/Private/Audio.cpp, строка 819 · function

```
void FSoundSource::InitCommon()
```

AST · строки 819–831

```
821 Записывает в PlaybackTime значение 0.0f
822 Записывает в TickCount значение 0
825 Записывает в bIsPausedByGame значение false
826 Записывает в bIsManuallyPaused значение false
828 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
829   Записывает в DebugInfo значение MakeShared<FDebugInfo, ESPMode::ThreadSafe>()
```

<a id="sym-1317045"></a>

## FSoundSource::UpdateCommon

Source/Runtime/Engine/Private/Audio.cpp, строка 833 · function

```
void FSoundSource::UpdateCommon()
```

AST · строки 833–852

```
835 Вызывает check(WaveInstance)
837 Записывает в Pitch значение WaveInstance->GetPitch()
840 Если (!WaveInstance->bIsUISound)
842   Обновляет Pitch операцией *= с AudioDevice->GetGlobalPitchScale().GetValue()
845 Записывает в Pitch значение AudioDevice->ClampPitch(Pitch)
848 Объявляет — const float DeviceDeltaTime = AudioDevice->GetDeviceDeltaTime();
851 Обновляет PlaybackTime операцией += с DeviceDeltaTime * Pitch
```

<a id="sym-1317046"></a>

## FSoundSource::GetPlaybackPercent

Source/Runtime/Engine/Private/Audio.cpp, строка 854 · function

```
float FSoundSource::GetPlaybackPercent() const
```

AST · строки 854–867

```
856 Объявляет — const float Percentage = PlaybackTime / WaveInstance->WaveData->GetDuration();
857 Если (WaveInstance->LoopingMode == LOOP_Never)
859   Возвращает FMath::Clamp(Percentage, 0.0f, 1.0f)
861 Иначе
864   Возвращает FMath::Fmod(Percentage, 1.0f)
```

<a id="sym-1317047"></a>

## FSoundSource::GetSourceSampleRate

Source/Runtime/Engine/Private/Audio.cpp, строка 869 · function

```
float FSoundSource::GetSourceSampleRate() const
```

AST · строки 869–877

```
871 Если (WaveInstance == nullptr || WaveInstance->WaveData == nullptr || WaveInstance->WaveData->bIsSourceBus)
873   Возвращает AudioDevice->GetSampleRate()
876 Возвращает WaveInstance->WaveData->GetSampleRateForCurrentPlatform()
```

<a id="sym-1317048"></a>

## FSoundSource::GetNumFramesPlayed

Source/Runtime/Engine/Private/Audio.cpp, строка 879 · function

```
int64 FSoundSource::GetNumFramesPlayed() const
```

AST · строки 879–882

```
881 Возвращает NumFramesPlayed
```

<a id="sym-1317049"></a>

## FSoundSource::GetNumTotalFrames

Source/Runtime/Engine/Private/Audio.cpp, строка 884 · function

```
int32 FSoundSource::GetNumTotalFrames() const
```

AST · строки 884–887

```
886 Возвращает NumTotalFrames
```

<a id="sym-1317050"></a>

## FSoundSource::GetStartFrame

Source/Runtime/Engine/Private/Audio.cpp, строка 889 · function

```
int32 FSoundSource::GetStartFrame() const
```

AST · строки 889–892

```
891 Возвращает StartFrame
```

<a id="sym-1317051"></a>

## FSoundSource::GetChannelLocations

Source/Runtime/Engine/Private/Audio.cpp, строка 894 · function

```
void FSoundSource::GetChannelLocations(FVector & Left,FVector & Right) const
```

AST · строки 894–898

```
896 Записывает в Left значение LeftChannelSourceLocation
897 Записывает в Right значение RightChannelSourceLocation
```

<a id="sym-1317052"></a>

## FSoundSource::NotifyPlaybackData

Source/Runtime/Engine/Private/Audio.cpp, строка 901 · function

```
void FSoundSource::NotifyPlaybackData()
```

AST · строки 901–955

```
903 Объявляет — const uint64 AudioComponentID = WaveInstance->ActiveSound->GetAudioComponentID();
904 Если (AudioComponentID > 0)
906   Объявляет — const USoundWave* SoundWave = WaveInstance->WaveData;
908   Если (WaveInstance->ActiveSound->bUpdatePlayPercentage)
910     Объявляет — const float PlaybackPercent = GetPlaybackPercent();
911     Вызывает FAudioThread::RunCommandOnGameThread([AudioComponentID, SoundWave, PlaybackPercent]() { if (UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(AudioComponentID)) { if (AudioComponent->OnAudioPlaybackPercent.IsBound()) { AudioComponent->OnAudioPlaybackPercent.Broadcast(SoundWave, PlaybackPercent); } if (AudioComponent->OnAudioPlaybackPercentNative.IsBound()) { AudioComponent->OnAudioPlaybackPercentNative.Broadcast(AudioComponent, SoundWave, PlaybackPercent); } } })
928   Если (WaveInstance->ActiveSound->bUpdateSingleEnvelopeValue)
930     Объявляет — const float EnvelopeValue = GetEnvelopeValue();
931     Вызывает FAudioThread::RunCommandOnGameThread([AudioComponentID, SoundWave, EnvelopeValue]() { if (UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(AudioComponentID)) { if (AudioComponent->OnAudioSingleEnvelopeValue.IsBound()) { AudioComponent->OnAudioSingleEnvelopeValue.Broadcast(SoundWave, EnvelopeValue); } if (AudioComponent->OnAudioSingleEnvelopeValueNative.IsBound()) { AudioComponent->OnAudioSingleEnvelopeValueNative.Broadcast(AudioComponent, SoundWave, EnvelopeValue); } } })
949   Если (WaveInstance->ActiveSound->bUpdateMultiEnvelopeValue)
951     Объявляет — const float EnvelopeValue = GetEnvelopeValue();
952     Вызывает WaveInstance->SetEnvelopeValue(EnvelopeValue)
```

<a id="sym-1317053"></a>

## FSoundSource::NotifyPlaybackData::__anon48326bca0302

Source/Runtime/Engine/Private/Audio.cpp, строка 912 · function

```
FSoundSource::NotifyPlaybackData::__anon48326bca0302()
```

Лямбда AST · строки 912–925

```
911 Захват лямбды — [AudioComponentID, SoundWave, PlaybackPercent]
913 Если (UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(AudioComponentID))
915   Если (AudioComponent->OnAudioPlaybackPercent.IsBound())
917     Вызывает AudioComponent->OnAudioPlaybackPercent.Broadcast(SoundWave, PlaybackPercent)
920   Если (AudioComponent->OnAudioPlaybackPercentNative.IsBound())
922     Вызывает AudioComponent->OnAudioPlaybackPercentNative.Broadcast(AudioComponent, SoundWave, PlaybackPercent)
```

<a id="sym-1317054"></a>

## FSoundSource::NotifyPlaybackData::__anon48326bca0402

Source/Runtime/Engine/Private/Audio.cpp, строка 932 · function

```
FSoundSource::NotifyPlaybackData::__anon48326bca0402()
```

Лямбда AST · строки 932–945

```
931 Захват лямбды — [AudioComponentID, SoundWave, EnvelopeValue]
933 Если (UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(AudioComponentID))
935   Если (AudioComponent->OnAudioSingleEnvelopeValue.IsBound())
937     Вызывает AudioComponent->OnAudioSingleEnvelopeValue.Broadcast(SoundWave, EnvelopeValue)
940   Если (AudioComponent->OnAudioSingleEnvelopeValueNative.IsBound())
942     Вызывает AudioComponent->OnAudioSingleEnvelopeValueNative.Broadcast(AudioComponent, SoundWave, EnvelopeValue)
```

<a id="sym-1317055"></a>

## FNotifyBufferFinishedHooks::AddNotify

Source/Runtime/Engine/Private/Audio.cpp, строка 961 · function

```
void FNotifyBufferFinishedHooks::AddNotify(USoundNode * NotifyNode,UPTRINT WaveInstanceHash)
```

AST · строки 961–964

```
963 Вызывает Notifies.Add(FNotifyBufferDetails(NotifyNode, WaveInstanceHash))
```

<a id="sym-1317056"></a>

## FNotifyBufferFinishedHooks::GetHashForNode

Source/Runtime/Engine/Private/Audio.cpp, строка 966 · function

```
UPTRINT FNotifyBufferFinishedHooks::GetHashForNode(USoundNode * NotifyNode) const
```

AST · строки 966–977

```
968 Перебор — for (const FNotifyBufferDetails& NotifyDetails : Notifies)
970   Если (NotifyDetails.NotifyNode == NotifyNode)
972     Возвращает NotifyDetails.NotifyNodeWaveInstanceHash
976 Возвращает 0
```

<a id="sym-1317057"></a>

## FNotifyBufferFinishedHooks::DispatchNotifies

Source/Runtime/Engine/Private/Audio.cpp, строка 979 · function

```
void FNotifyBufferFinishedHooks::DispatchNotifies(FWaveInstance * WaveInstance,const bool bStopped)
```

AST · строки 979–993

```
981 Цикл — for (int32 NotifyIndex = Notifies.Num() - 1; NotifyIndex >= 0; --NotifyIndex)
984   Если (Notifies[NotifyIndex].NotifyNode)
986     Если (Notifies[NotifyIndex].NotifyNode->NotifyWaveInstanceFinished(WaveInstance) && !bStopped)
988       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1317058"></a>

## FNotifyBufferFinishedHooks::AddReferencedObjects

Source/Runtime/Engine/Private/Audio.cpp, строка 995 · function

```
void FNotifyBufferFinishedHooks::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 995–1001

```
997 Перебор — for (FNotifyBufferDetails& NotifyDetails : Notifies)
999   Вызывает Collector.AddReferencedObject( NotifyDetails.NotifyNode )
```

<a id="sym-1317059"></a>

## operator <<

Source/Runtime/Engine/Private/Audio.cpp, строка 1003 · function

```
FArchive & operator <<(FArchive & Ar,FNotifyBufferFinishedHooks & NotifyHook)
```

Границы Ctags · строки 1003–1013

```
1005 Если ( !Ar.IsLoading() && !Ar.IsSaving() )
1007   Перебор — for (FNotifyBufferFinishedHooks::FNotifyBufferDetails& NotifyDetails : NotifyHook.Notifies)
1009     Операция — Ar << NotifyDetails.NotifyNode
1012 Возвращает ( Ar )
```

<a id="sym-1317060"></a>

## FWaveInstance::FWaveInstance

Source/Runtime/Engine/Private/Audio.cpp, строка 1024 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FWaveInstance::FWaveInstance(FWaveInstance &&)
```

Явное объявление · строки 1024–1024

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1317061"></a>

## FWaveInstance::operator =

Source/Runtime/Engine/Private/Audio.cpp, строка 1025 · prototype

```
FWaveInstance & FWaveInstance::operator =(FWaveInstance &&)
```

Явное объявление · строки 1025–1025

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1317062"></a>

## FWaveInstance::FWaveInstance

Source/Runtime/Engine/Private/Audio.cpp, строка 1033 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FWaveInstance::FWaveInstance(const UPTRINT InWaveInstanceHash,FActiveSound & InActiveSound)
```

AST · строки 1033–1105

```
1034 Инициализирует — : WaveData(nullptr) , SoundClass(nullptr) , SoundSubmix(nullptr) , SourceEffectChain(nullptr) , ActiveSound(&InActiveSound) , Volume(0.0f) , DistanceAttenuation(1.0f) , OcclusionAttenuation(1.0f) , VolumeMultiplier(1.0f) , EnvelopValue(0.0f) , RelativeRenderCost(1.0f) , EnvelopeFollowerAttackTime(10) , EnvelopeFollowerReleaseTime(100) , Priority(1.0f) , VoiceCenterChannelVolume(0.0f) , RadioFilterVolume(0.0f) , RadioFilterVolumeThreshold(0.0f) , LFEBleed(0.0f) , LoopingMode(LOOP_Never) , StartTime(-1.f) , bEnableBusSends(ActiveSound->bEnableBusSendRoutingOverride) , bEnableBaseSubmix(ActiveSound->bEnableMainSubmixOutputOverride) , bEnableSubmixSends(ActiveSound->bEnableSubmixSendRoutingOverride) , bApplyRadioFilter(false) , bIsStarted(false) , bIsFinished(false) , bAlreadyNotifiedHook(false) , bUseSpatialization(false) , bEnableLowPassFilter(false) , bEnableHighPassFilter(false) , bIsOccluded(false) , bIsUISound(false) , bIsMusic(false) , bReverb(true) , bCenterChannelOnly(false) , bIsPaused(false) , bReportedSpatializationWarning(false) , bIsAmbisonics(false) , bIsStopping(false) , bIsDynamic(false) , SpatializationMethod(ESoundSpatializationAlgorithm::SPATIALIZATION_Default) , SpatializationPluginSettings(nullptr) , OcclusionPluginSettings(nullptr) , ReverbPluginSettings(nullptr) , SourceDataOverridePluginSettings(nullptr) , OutputTarget(EAudioOutputTarget::Speaker) , LowPassFilterFrequency(MAX_FILTER_FREQUENCY) , HighPassFilterFrequency(MIN_FILTER_FREQUENCY) , SoundClassFilterFrequency(MAX_FILTER_FREQUENCY) , OcclusionFilterFrequency(MAX_FILTER_FREQUENCY) , AmbientZoneFilterFrequency(MAX_FILTER_FREQUENCY) , AttenuationLowpassFilterFrequency(MAX_FILTER_FREQUENCY) , AttenuationHighpassFilterFrequency(MIN_FILTER_FREQUENCY) , Pitch(0.0f) , Location(FVector::ZeroVector) , NonSpatializedRadiusStart(0.0f) , NonSpatializedRadiusEnd(0.0f) , NonSpatializedRadiusMode(ENonSpatializedRadiusSpeakerMapMode::OmniDirectional) , StereoSpread(0.0f) , AttenuationDistance(0.0f) , ListenerToSoundDistance(0.0f) , ListenerToSoundDistanceForPanning(0.0f) , AbsoluteAzimuth(0.0f) , PlaybackTime(0.0f) , ReverbSendLevel(0.0f) , ManualReverbSendLevel(0.0f) , PlayOrder(0) , WaveInstanceHash(InWaveInstanceHash) , UserIndex(0)
1104 Записывает в PlayOrder значение ++PlayOrderCounter
```

<a id="sym-1317063"></a>

## FWaveInstance::IsPlaying

Source/Runtime/Engine/Private/Audio.cpp, строка 1107 · function

```
bool FWaveInstance::IsPlaying() const
```

AST · строки 1107–1145

```
1109 Вызывает check(ActiveSound)
1111 Если (!WaveData)
1113   Возвращает false
1116 Если (ActiveSound->bIsPreviewSound)
1118   Возвращает true
1122 Объявляет — const bool bHasSubtitles = ActiveSound->bHandleSubtitles && (ActiveSound->bHasExternalSubtitles || WaveData->Subtitles.Num() > 0);
1123 Если (bHasSubtitles)
1125   Возвращает true
1128 Если (ActiveSound->IsPlayWhenSilent() && (!BypassPlayWhenSilentCVar || WaveData->bProcedural))
1130   Возвращает true
1133 Объявляет — const float WaveInstanceVolume = Volume * VolumeMultiplier * GetDistanceAndOcclusionAttenuation() * GetDynamicVolume();
1134 Если (WaveInstanceVolume > WaveInstanceMinVolumeThresholdCVar)
1136   Возвращает true
1139 Если (ActiveSound->ComponentVolumeFader.IsFadingIn())
1141   Возвращает true
1144 Возвращает false
```

<a id="sym-1317064"></a>

## FWaveInstance::NotifyFinished

Source/Runtime/Engine/Private/Audio.cpp, строка 1150 · function

```
void FWaveInstance::NotifyFinished(const bool bStopped)
```

AST · строки 1150–1168

```
1152 Если ( !bAlreadyNotifiedHook )
1155   Если ( !bIsStarted )
1157     Вызывает UE_LOGF(LogAudio, Warning, "Received finished notification from waveinstance that hasn't started!" )
1161   Записывает в bIsFinished значение true
1164   Записывает в bAlreadyNotifiedHook значение true
1166   Вызывает NotifyBufferFinishedHooks.DispatchNotifies(this, bStopped)
```

<a id="sym-1317065"></a>

## FWaveInstance::StopWithoutNotification

Source/Runtime/Engine/Private/Audio.cpp, строка 1174 · function

```
void FWaveInstance::StopWithoutNotification(void)
```

AST · строки 1174–1187

```
1176 Если ( LoopingMode == LOOP_Forever || ActiveSound->bShouldRemainActiveIfDropped )
1180   Записывает в bIsFinished значение false
1182 Иначе
1185   Записывает в bIsFinished значение true
```

<a id="sym-1317066"></a>

## operator <<

Source/Runtime/Engine/Private/Audio.cpp, строка 1189 · function

```
FArchive & operator <<(FArchive & Ar,FWaveInstance * WaveInstance)
```

Границы Ctags · строки 1189–1198

```
1191 Если ( !Ar.IsLoading() && !Ar.IsSaving() )
1193   Операция — Ar << WaveInstance->WaveData
1194   Операция — Ar << WaveInstance->SoundClass
1195   Операция — Ar << WaveInstance->NotifyBufferFinishedHooks
1197 Возвращает ( Ar )
```

<a id="sym-1317067"></a>

## FWaveInstance::AddReferencedObjects

Source/Runtime/Engine/Private/Audio.cpp, строка 1200 · function

```
void FWaveInstance::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1200–1239

```
1202 Вызывает Collector.AddReferencedObject( WaveData )
1204 Если (USynthSound* SynthSound = Cast<USynthSound>(WaveData))
1206   Вызывает Collector.AddReferencedObject(SynthSound->GetOwningSynthComponentPtr())
1209 Объявляет — auto AddSubmixSendRef = [&Collector](FSoundSubmixSendInfoBase& Info) { if (Info.SoundSubmix) { Collector.AddReferencedObject(Info.SoundSubmix); } };
1217 Вызывает Algo::ForEach(SoundSubmixSends, AddSubmixSendRef)
1218 Вызывает Algo::ForEach(AttenuationSubmixSends, AddSubmixSendRef)
1220 Вызывает Collector.AddReferencedObject( SoundClass )
1221 Вызывает NotifyBufferFinishedHooks.AddReferencedObjects( Collector )
1223 Объявляет — auto AddBusSendRef = [&Collector](FSoundSourceBusSendInfo& Info) { if (Info.SoundSourceBus) { Collector.AddReferencedObject(Info.SoundSourceBus); } if (Info.AudioBus) { Collector.AddReferencedObject(Info.AudioBus); } };
1235 Цикл — for (int32 BusSendCount = 0; BusSendCount < (int32)EBusSendType::Count; ++BusSendCount)
1237   Вызывает Algo::ForEach(BusSends[BusSendCount], AddBusSendRef)
```

<a id="sym-1317068"></a>

## FWaveInstance::AddReferencedObjects::__anon48326bca0502

Source/Runtime/Engine/Private/Audio.cpp, строка 1210 · function

```
FWaveInstance::AddReferencedObjects::__anon48326bca0502(FSoundSubmixSendInfoBase& Info)
```

Лямбда AST · строки 1210–1215

```
1209 Захват лямбды — [&Collector]
1211 Если (Info.SoundSubmix)
1213   Вызывает Collector.AddReferencedObject(Info.SoundSubmix)
```

<a id="sym-1317069"></a>

## FWaveInstance::AddReferencedObjects::__anon48326bca0602

Source/Runtime/Engine/Private/Audio.cpp, строка 1224 · function

```
FWaveInstance::AddReferencedObjects::__anon48326bca0602(FSoundSourceBusSendInfo& Info)
```

Лямбда AST · строки 1224–1233

```
1223 Захват лямбды — [&Collector]
1225 Если (Info.SoundSourceBus)
1227   Вызывает Collector.AddReferencedObject(Info.SoundSourceBus)
1229 Если (Info.AudioBus)
1231   Вызывает Collector.AddReferencedObject(Info.AudioBus)
```

<a id="sym-1317070"></a>

## FWaveInstance::GetActualVolume

Source/Runtime/Engine/Private/Audio.cpp, строка 1241 · function

```
float FWaveInstance::GetActualVolume() const
```

AST · строки 1241–1258

```
1244 Объявляет — float ActualVolume = GetVolume() * GetDistanceAndOcclusionAttenuation();
1245 Если (ActualVolume != 0.0f)
1247   Обновляет ActualVolume операцией *= с GetDynamicVolume()
1249   Вызывает check(ActiveSound)
1250   Если (!ActiveSound->bIsPreviewSound)
1252     Вызывает check(ActiveSound->AudioDevice)
1253     Обновляет ActualVolume операцией *= с ActiveSound->AudioDevice->GetPrimaryVolume()
1257 Возвращает ActualVolume
```

<a id="sym-1317071"></a>

## FWaveInstance::GetDistanceAndOcclusionAttenuation

Source/Runtime/Engine/Private/Audio.cpp, строка 1260 · function

```
float FWaveInstance::GetDistanceAndOcclusionAttenuation() const
```

AST · строки 1260–1263

```
1262 Возвращает DistanceAttenuation * OcclusionAttenuation
```

<a id="sym-1317072"></a>

## FWaveInstance::GetDistanceAttenuation

Source/Runtime/Engine/Private/Audio.cpp, строка 1265 · function

```
float FWaveInstance::GetDistanceAttenuation() const
```

AST · строки 1265–1268

```
1267 Возвращает DistanceAttenuation
```

<a id="sym-1317073"></a>

## FWaveInstance::GetOcclusionAttenuation

Source/Runtime/Engine/Private/Audio.cpp, строка 1270 · function

```
float FWaveInstance::GetOcclusionAttenuation() const
```

AST · строки 1270–1273

```
1272 Возвращает OcclusionAttenuation
```

<a id="sym-1317074"></a>

## FWaveInstance::GetDynamicVolume

Source/Runtime/Engine/Private/Audio.cpp, строка 1275 · function

```
float FWaveInstance::GetDynamicVolume() const
```

AST · строки 1275–1304

```
1277 Объявляет — float OutVolume = 1.0f;
1279 Если (GEngine)
1281   Если (FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager())
1283     Если (WaveData)
1285       Обновляет OutVolume операцией *= с DeviceManager->GetDynamicSoundVolume(ESoundType::Wave, WaveData->GetFName())
1288     Если (ActiveSound)
1290       Если (const USoundCue* Sound = Cast<USoundCue>(ActiveSound->GetSound()))
1292         Обновляет OutVolume операцией *= с DeviceManager->GetDynamicSoundVolume(ESoundType::Cue, Sound->GetFName())
1296     Если (SoundClass)
1298       Обновляет OutVolume операцией *= с DeviceManager->GetDynamicSoundVolume(ESoundType::Class, SoundClass->GetFName())
1303 Возвращает OutVolume
```

<a id="sym-1317075"></a>

## FWaveInstance::GetVolumeWithDistanceAndOcclusionAttenuation

Source/Runtime/Engine/Private/Audio.cpp, строка 1306 · function

```
float FWaveInstance::GetVolumeWithDistanceAndOcclusionAttenuation() const
```

AST · строки 1306–1309

```
1308 Возвращает GetVolume() * GetDistanceAndOcclusionAttenuation()
```

<a id="sym-1317076"></a>

## FWaveInstance::GetPitch

Source/Runtime/Engine/Private/Audio.cpp, строка 1311 · function

```
float FWaveInstance::GetPitch() const
```

AST · строки 1311–1314

```
1313 Возвращает Pitch
```

<a id="sym-1317077"></a>

## FWaveInstance::GetVolume

Source/Runtime/Engine/Private/Audio.cpp, строка 1316 · function

```
float FWaveInstance::GetVolume() const
```

AST · строки 1316–1320

```
1319 Возвращает Volume * VolumeMultiplier
```

<a id="sym-1317078"></a>

## FWaveInstance::ShouldStopDueToMaxConcurrency

Source/Runtime/Engine/Private/Audio.cpp, строка 1322 · function

```
bool FWaveInstance::ShouldStopDueToMaxConcurrency() const
```

AST · строки 1322–1326

```
1324 Вызывает check(ActiveSound)
1325 Возвращает ActiveSound->bShouldStopDueToMaxConcurrency
```

<a id="sym-1317079"></a>

## FWaveInstance::GetVolumeWeightedPriority

Source/Runtime/Engine/Private/Audio.cpp, строка 1328 · function

```
float FWaveInstance::GetVolumeWeightedPriority() const
```

AST · строки 1328–1359

```
1331 Если (Priority > MAX_SOUND_PRIORITY)
1333   Возвращает Priority
1337 Объявляет — float ActualVolume = GetVolumeWithDistanceAndOcclusionAttenuation();
1338 Если (ActualVolume > 0.0f)
1341   Если (WaveData && WaveData->bBypassVolumeScaleForPriority)
1343     Возвращает Priority
1345   Иначе
1347     Возвращает ActualVolume * Priority
1350 Иначе
1350   Если (IsStopping())
1353     Возвращает ActualVolume * Priority - MAX_SOUND_PRIORITY - 1.0f
1355   Иначе
1357     Возвращает Priority - 2.0f * MAX_SOUND_PRIORITY - 1.0f
```

<a id="sym-1317080"></a>

## FWaveInstance::IsSeekable

Source/Runtime/Engine/Private/Audio.cpp, строка 1361 · function

```
bool FWaveInstance::IsSeekable() const
```

AST · строки 1361–1371

```
1363 Вызывает check(WaveData)
1365 Если (StartTime == 0.0f)
1367   Возвращает false
1370 Возвращает WaveData->IsSeekable()
```

<a id="sym-1317081"></a>

## FWaveInstance::IsStreaming

Source/Runtime/Engine/Private/Audio.cpp, строка 1373 · function

```
bool FWaveInstance::IsStreaming() const
```

AST · строки 1373–1376

```
1375 Возвращает FPlatformProperties::SupportsAudioStreaming() && WaveData != nullptr && WaveData->IsStreaming(nullptr)
```

<a id="sym-1317082"></a>

## FWaveInstance::GetUseSpatialization

Source/Runtime/Engine/Private/Audio.cpp, строка 1378 · function

```
bool FWaveInstance::GetUseSpatialization() const
```

AST · строки 1378–1381

```
1380 Возвращает AllowAudioSpatializationCVar && bUseSpatialization
```

<a id="sym-1317083"></a>

## FWaveInstance::GetName

Source/Runtime/Engine/Private/Audio.cpp, строка 1383 · function

```
FString FWaveInstance::GetName() const
```

AST · строки 1383–1390

```
1385 Если (WaveData)
1387   Возвращает WaveData->GetName()
1389 Возвращает TEXT("Null")
```

<a id="sym-1317084"></a>

## FSubformatGUID::FSubformatGUID

Source/Runtime/Engine/Private/Audio.cpp, строка 1558 · function

```
FSubformatGUID::FSubformatGUID()
```

AST · строки 1558–1568

```
1560 Записывает в Data4[0] значение 0x80
1561 Записывает в Data4[1] значение 0x00
1562 Записывает в Data4[2] значение 0x00
1563 Записывает в Data4[3] значение 0xaa
1564 Записывает в Data4[4] значение 0x00
1565 Записывает в Data4[5] значение 0x38
1566 Записывает в Data4[6] значение 0x9b
1567 Записывает в Data4[7] значение 0x71
```

<a id="sym-1317085"></a>

## FWaveModInfo::GetRequiredWaveChunkIds

Source/Runtime/Engine/Private/Audio.cpp, строка 1590 · function

```
const TArray<uint32> & FWaveModInfo::GetRequiredWaveChunkIds()
```

Границы Ctags · строки 1590–1599

```
1592 Объявляет — static TArray<uint32> RequiredChunkIds = { UE_mmioFOURCC('f', 'm', 't', ' '), UE_mmioFOURCC('d', 'a', 't', 'a') };
1598 Возвращает RequiredChunkIds
```

<a id="sym-1317086"></a>

## FWaveModInfo::GetOptionalWaveChunkIds

Source/Runtime/Engine/Private/Audio.cpp, строка 1601 · function

```
const TArray<uint32> & FWaveModInfo::GetOptionalWaveChunkIds()
```

Границы Ctags · строки 1601–1620

```
1603 Объявляет — static TArray<uint32> OptionalChunkIds = { UE_mmioFOURCC('f', 'a', 'c', 't'), UE_mmioFOURCC('c', 'u', 'e', ' '), UE_mmioFOURCC('p', 'l', 's', 't'), UE_mmioFOURCC('L', 'I', 'S', 'T'), UE_mmioFOURCC('l', 'a', 'b', 'l'), UE_mmioFOURCC('l', 't', 'x', 't'), UE_mmioFOURCC('n', 'o', 't', 'e'), UE_mmioFOURCC('s', 'm', 'p', 'l'), UE_mmioFOURCC('i', 'n', 's', 't'), UE_mmioFOURCC('a', 'c', 'i', 'd'), UE_mmioFOURCC('b', 'e', 'x', 't'), UE_mmioFOURCC('i', 'X', 'M', 'L') };
1619 Возвращает OptionalChunkIds
```

<a id="sym-1317087"></a>

## FWaveModInfo::GetChunkId

Source/Runtime/Engine/Private/Audio.cpp, строка 1622 · function

```
const uint32 FWaveModInfo::GetChunkId(const char ChunkID[4])
```

Возвращает результат UE_mmioFOURCC с аргументами ChunkID[0], ChunkID[1], ChunkID[2], ChunkID[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1622–1625

```
1624 Возвращает UE_mmioFOURCC(ChunkID[0], ChunkID[1], ChunkID[2], ChunkID[3])
```

<a id="sym-1317088"></a>

## IsKnownChunkId

Source/Runtime/Engine/Private/Audio.cpp, строка 1627 · function

```
bool IsKnownChunkId(uint32 ChunkId)
```

AST · строки 1627–1633

```
1629 Объявляет — bool bIsKnown = FWaveModInfo::GetRequiredWaveChunkIds().Contains(ChunkId) || FWaveModInfo::GetOptionalWaveChunkIds().Contains(ChunkId);
1632 Возвращает bIsKnown
```

<a id="sym-1317089"></a>

## FindRiffChunk

Source/Runtime/Engine/Private/Audio.cpp, строка 1635 · function

```
FRiffChunkOld * FindRiffChunk(FRiffChunkOld * RiffChunkStart,const uint8 * RiffChunkEnd,uint32 ChunkId)
```

AST · строки 1635–1695

```
1638 Если (!ensure(RiffChunkStart))
1640   Возвращает nullptr
1644 Если (!ensure(RiffChunkEnd))
1646   Возвращает nullptr
1650 Объявляет — FRiffChunkOld* RiffChunk = RiffChunkStart;
1653 Цикл с условием — while ((uint8*)RiffChunk < RiffChunkEnd)
1655   Если (INTEL_ORDER32(RiffChunk->ChunkID) == ChunkId)
1657     Возвращает RiffChunk
1663   Если (RiffChunk->ChunkLen == 0)
1665     Возвращает nullptr
1671   Если (INTEL_ORDER32(RiffChunk->ChunkLen) % 2 == 0)
1673     Записывает в RiffChunk значение (FRiffChunkOld*)((uint8*)RiffChunk + INTEL_ORDER32(RiffChunk->ChunkLen) + 8)
1675   Иначе
1682     Объявляет — FRiffChunkOld* NoPaddingChunk = (FRiffChunkOld*)((uint8*)RiffChunk + INTEL_ORDER32(RiffChunk->ChunkLen) + 8);
1683     Если ((uint8*)NoPaddingChunk + 8 < RiffChunkEnd && IsKnownChunkId(NoPaddingChunk->ChunkID))
1685       Записывает в RiffChunk значение NoPaddingChunk
1687     Иначе
1689       Записывает в RiffChunk значение (FRiffChunkOld*)((uint8*)RiffChunk + FWaveModInfo::Pad16Bit(INTEL_ORDER32(RiffChunk->ChunkLen)) + 8)
1694 Возвращает nullptr
```

<a id="sym-1317090"></a>

## FWaveModInfo::ReadWaveInfo

Source/Runtime/Engine/Private/Audio.cpp, строка 1700 · function

```
bool FWaveModInfo::ReadWaveInfo(const uint8 * WaveData,int32 WaveDataSize,FString * ErrorReason,bool InHeaderDataOnly,void ** OutFormatHeader)
```

AST с фрагментами · строки 1700–2167

```
1702 Объявляет — FRiffFormatChunk* FmtChunk;
1703 Объявляет — FExtendedFormatChunk* FmtChunkEx = nullptr;
1704 Объявляет — FRiffWaveHeaderChunk* RiffHdr = (FRiffWaveHeaderChunk*)WaveData;
1705 Записывает в WaveDataEnd значение WaveData + WaveDataSize
1707 Если (WaveDataSize == 0)
1709   Возвращает false
1713 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
1714   Если (RiffHdr->wID != UE_mmioFOURCC('W','A','V','E'))
1716     Если (ErrorReason)
1716       Записывает в *ErrorReason значение TEXT("Invalid WAVE file.")
1717     Возвращает false
1719   Ветка препроцессора — #else
1720     Если ((RiffHdr->wID != (UE_mmioFOURCC('W','A','V','E'))) && (RiffHdr->wID != (UE_mmioFOURCC('E','V','A','W'))))
1723       Записывает в ErrorReason значение TEXT("Invalid WAVE file.")
1724       Возвращает false
1727     Объявляет — bool AlreadySwapped = (RiffHdr->wID == (UE_mmioFOURCC('W','A','V','E')));
1728     Если (!AlreadySwapped)
1730       Записывает в RiffHdr->rID значение INTEL_ORDER32(RiffHdr->rID)
1731       Записывает в RiffHdr->ChunkLen значение INTEL_ORDER32(RiffHdr->ChunkLen)
1732       Записывает в RiffHdr->wID значение INTEL_ORDER32(RiffHdr->wID)
1736 Объявляет — FRiffChunkOld* RiffChunkStart = (FRiffChunkOld*)&WaveData[3 * 4];
1737 Записывает в pMasterSize значение &RiffHdr->ChunkLen
1740 Объявляет — FRiffChunkOld* RiffChunk = FindRiffChunk(RiffChunkStart, WaveDataEnd, UE_mmioFOURCC('f', 'm', 't', ' '));
1742 Если (RiffChunk == nullptr)
1744   Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN // swap them back just in case.
1745     Если ( !AlreadySwapped )
1747       Записывает в RiffHdr->rID значение INTEL_ORDER32( RiffHdr->rID )
1748       Записывает в RiffHdr->ChunkLen значение INTEL_ORDER32( RiffHdr->ChunkLen )
1749       Записывает в RiffHdr->wID значение INTEL_ORDER32( RiffHdr->wID )
1752   Если (ErrorReason)
1754     Записывает в *ErrorReason значение TEXT("Invalid WAVE file.")
1757   Возвращает ( false )
1760 Записывает в FmtChunk значение (FRiffFormatChunk*)((uint8*)RiffChunk + 8)
1761 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
1762   Если (!AlreadySwapped)
1764     Записывает в FmtChunk->wFormatTag значение INTEL_ORDER16(FmtChunk->wFormatTag)
1765     Записывает в FmtChunk->nChannels значение INTEL_ORDER16(FmtChunk->nChannels)
1766     Записывает в FmtChunk->nSamplesPerSec значение INTEL_ORDER32(FmtChunk->nSamplesPerSec)
1767     Записывает в FmtChunk->nAvgBytesPerSec значение INTEL_ORDER32(FmtChunk->nAvgBytesPerSec)
1768     Записывает в FmtChunk->nBlockAlign значение INTEL_ORDER16(FmtChunk->nBlockAlign)
1769     Записывает в FmtChunk->wBitsPerSample значение INTEL_ORDER16(FmtChunk->wBitsPerSample)
1772 Записывает в pBitsPerSample значение &FmtChunk->wBitsPerSample
1773 Записывает в pSamplesPerSec значение &FmtChunk->nSamplesPerSec
1774 Записывает в pAvgBytesPerSec значение &FmtChunk->nAvgBytesPerSec
1775 Записывает в pBlockAlign значение &FmtChunk->nBlockAlign
1776 Записывает в pChannels значение &FmtChunk->nChannels
1777 Записывает в pFormatTag значение &FmtChunk->wFormatTag
1779 Если (OutFormatHeader != NULL)
1781   Записывает в *OutFormatHeader значение FmtChunk
1785 Если (INTEL_ORDER32(RiffChunk->ChunkLen) >= 40 && FmtChunk->wFormatTag == 0xFFFE)
1787   Записывает в FmtChunkEx значение (FExtendedFormatChunk*)((uint8*)RiffChunk + 8)
1789   Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
1790     Если (!AlreadySwapped)
1792       Записывает в FmtChunkEx->Samples.wValidBitsPerSample значение INTEL_ORDER16(FmtChunkEx->Samples.wValidBitsPerSample)
1793       Записывает в FmtChunkEx->SubFormat.Data1 значение INTEL_ORDER32(FmtChunkEx->SubFormat.Data1)
1794       Записывает в FmtChunkEx->SubFormat.Data2 значение INTEL_ORDER16(FmtChunkEx->SubFormat.Data2)
1795       Записывает в FmtChunkEx->SubFormat.Data3 значение INTEL_ORDER16(FmtChunkEx->SubFormat.Data3)
1796       Записывает в *((uint64*)FmtChunkEx->SubFormat.Data4) значение INTEL_ORDER64(*(uint64*)FmtChunkEx->SubFormat.Data4)
1800   Объявляет — bool bValid = true;
1801   Объявляет — static const FSubformatGUID GUID;
1803   Если (FmtChunkEx->SubFormat.Data1 == 0x00000001 /* PCM */ && FmtChunkEx->Samples.wValidBitsPerSample > 0 && FmtChunkEx->Samples.wValidBitsPerSample != FmtChunk->wBitsPerSample)
1806     Записывает в bValid значение false
1807     Если (ErrorReason)
1807       Записывает в *ErrorReason значение TEXT("Unsupported WAVE file format: actual bit rate does not match the container size.")
1809   Иначе
1809     Если (FMemory::Memcmp((uint8*)&FmtChunkEx->SubFormat + 4, (uint8*)&GUID + 4, sizeof(GUID) - 4) != 0)
1811       Записывает в bValid значение false
1812       Если (ErrorReason)
1812         Записывает в *ErrorReason значение TEXT("Unsupported WAVE file format: subformat identifier not recognized.")
1815   Если (!bValid)
1817     Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN // swap them back just in case.
1818       Если (!AlreadySwapped)
1820         Записывает в FmtChunkEx->Samples.wValidBitsPerSample значение INTEL_ORDER16(FmtChunkEx->Samples.wValidBitsPerSample)
1821         Записывает в FmtChunkEx->SubFormat.Data1 значение INTEL_ORDER32(FmtChunkEx->SubFormat.Data1)
1822         Записывает в FmtChunkEx->SubFormat.Data2 значение INTEL_ORDER16(FmtChunkEx->SubFormat.Data2)
1823         Записывает в FmtChunkEx->SubFormat.Data3 значение INTEL_ORDER16(FmtChunkEx->SubFormat.Data3)
1824         Записывает в *((uint64*)FmtChunkEx->SubFormat.Data4) значение INTEL_ORDER64(*(uint64*)FmtChunkEx->SubFormat.Data4)
1827     Возвращает (false)
1831   Записывает в pFormatTag значение reinterpret_cast<uint16*>(&FmtChunkEx->SubFormat.Data1)
1836 Записывает в RiffChunk значение FindRiffChunk(RiffChunkStart, WaveDataEnd, UE_mmioFOURCC('d', 'a', 't', 'a'))
1838 Если (RiffChunk == nullptr)
1840   Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN // swap them back just in case.
1841     Если (!AlreadySwapped)
1843       Записывает в RiffHdr->rID значение INTEL_ORDER32(RiffHdr->rID)
1844       Записывает в RiffHdr->ChunkLen значение INTEL_ORDER32(RiffHdr->ChunkLen)
1845       Записывает в RiffHdr->wID значение INTEL_ORDER32(RiffHdr->wID)
1846       Записывает в FmtChunk->wFormatTag значение INTEL_ORDER16(FmtChunk->wFormatTag)
1847       Записывает в FmtChunk->nChannels значение INTEL_ORDER16(FmtChunk->nChannels)
1848       Записывает в FmtChunk->nSamplesPerSec значение INTEL_ORDER32(FmtChunk->nSamplesPerSec)
1849       Записывает в FmtChunk->nAvgBytesPerSec значение INTEL_ORDER32(FmtChunk->nAvgBytesPerSec)
1850       Записывает в FmtChunk->nBlockAlign значение INTEL_ORDER16(FmtChunk->nBlockAlign)
1851       Записывает в FmtChunk->wBitsPerSample значение INTEL_ORDER16(FmtChunk->wBitsPerSample)
1852       Если (FmtChunkEx != nullptr)
1854         Записывает в FmtChunkEx->Samples.wValidBitsPerSample значение INTEL_ORDER16(FmtChunkEx->Samples.wValidBitsPerSample)
1855         Записывает в FmtChunkEx->SubFormat.Data1 значение INTEL_ORDER32(FmtChunkEx->SubFormat.Data1)
1856         Записывает в FmtChunkEx->SubFormat.Data2 значение INTEL_ORDER16(FmtChunkEx->SubFormat.Data2)
1857         Записывает в FmtChunkEx->SubFormat.Data3 значение INTEL_ORDER16(FmtChunkEx->SubFormat.Data3)
1858         Записывает в *((uint64*)FmtChunkEx->SubFormat.Data4) значение INTEL_ORDER64(*(uint64*)FmtChunkEx->SubFormat.Data4)
1862   Если (ErrorReason)
1862     Записывает в *ErrorReason значение TEXT("Invalid WAVE file.")
1863   Возвращает false
1866 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN // swap them back just in case.
1867   Если (AlreadySwapped)
1869     Записывает в RiffChunk->ChunkLen значение INTEL_ORDER32(RiffChunk->ChunkLen)
1873 Записывает в SampleDataStart значение (uint8*)RiffChunk + 8
1874 Записывает в pWaveDataSize значение &RiffChunk->ChunkLen
1875 Записывает в SampleDataSize значение INTEL_ORDER32( RiffChunk->ChunkLen )
1876 Записывает в SampleDataEnd значение SampleDataStart + SampleDataSize
1878 Ветка препроцессора — #if !WITH_SNDFILE_IO
1879   Если (!IsFormatSupported())
1881     Вызывает ReportImportFailure()
1882     Если (ErrorReason)
1882       Записывает в *ErrorReason значение TEXT("Unsupported wave file format.  Only PCM, ADPCM, and DVI ADPCM can be imported.")
1883     Возвращает false
1887 Если (!InHeaderDataOnly && IsFormatSupported())
1889   Если ((uint8*)SampleDataEnd > (uint8*)WaveDataEnd)
1891     Вызывает UE_LOG(LogAudio, Warning, TEXT("Wave data chunk exceeds end of wave file by %" SIZE_T_FMT " bytes, truncating"), (SampleDataEnd - WaveDataEnd))
1894     Записывает в SampleDataEnd значение (uint8*)WaveDataEnd
1895     Записывает в SampleDataSize значение SampleDataEnd - SampleDataStart
1896     Записывает в RiffChunk->ChunkLen значение INTEL_ORDER32(SampleDataSize)
1901   Если (pBlockAlign && *pBlockAlign > 0)
1903     Объявляет — const uint16 BlockAlign = *pBlockAlign;
1904     Объявляет — const uint32 ExtraBytes = SampleDataSize % BlockAlign;
1906     Если (ExtraBytes > 0)
1908       Вызывает UE_LOGF(LogAudio, Warning, "Wave data chunk has %u invalid byte(s), truncating invalid block of compressed data", ExtraBytes)
1910       Записывает в SampleDataEnd значение SampleDataEnd - ExtraBytes
1911       Записывает в SampleDataSize значение SampleDataEnd - SampleDataStart
1915   Записывает в NewDataSize значение SampleDataSize
1917   Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
1918     Если (!AlreadySwapped)
1920       Если (FmtChunk->wBitsPerSample == 16)
1922         Цикл — for (uint16* i = (uint16*)SampleDataStart; i < (uint16*)SampleDataEnd; i++)
1924           Записывает в *i значение INTEL_ORDER16(*i)
1927       Иначе
1927         Если (FmtChunk->wBitsPerSample == 32)
1929           Цикл — for (uint32* i = (uint32*)SampleDataStart; i < (uint32*)SampleDataEnd; i++)
1931             Записывает в *i значение INTEL_ORDER32( *i )
1939 Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
1940   Записывает в *pWaveDataSize значение INTEL_ORDER32(*pWaveDataSize)
1944 Записывает в RiffChunk значение FindRiffChunk(RiffChunkStart, WaveDataEnd, UE_mmioFOURCC('c', 'u', 'e', ' '))
1947 Если (RiffChunk != nullptr)
1949   Объявляет — FRiffCueChunk* CueChunk = (FRiffCueChunk*)((uint8*)RiffChunk);
1953   Объявляет — const uint8* CuePointDataStart = (uint8*)RiffChunk + sizeof(FRiffCueChunk);
1956   Объявляет — const uint32 NumCueDataBytes = CueChunk->ChunkDataSize >= sizeof(uint32) ? CueChunk->ChunkDataSize - sizeof(uint32) : 0;
1959   Объявляет — const uint32 MaxCuePointsByChunk = NumCueDataBytes / sizeof(FRiffCuePointChunk);
1962   Объявляет — const uint32 MaxCuePointsByFile = CuePointDataStart < (const uint8*)WaveDataEnd ? static_cast<uint32>(((const uint8*)WaveDataEnd - CuePointDataStart) / sizeof(FRiffCuePointChunk)) : 0;
1967   Объявляет — const uint32 SafeNumCuePoints = FMath::Min(FMath::Min(CueChunk->NumCuePoints, MaxCuePointsByChunk), MaxCuePointsByFile);
1969   Если (SafeNumCuePoints != CueChunk->NumCuePoints)
1971     Вызывает UE_LOG(LogAudio, Warning, TEXT("FWaveModInfo::ReadWaveInfo: WAV cue chunk NumCuePoints (%u) exceeds available data; clamping to %u. File may be malformed."), CueChunk->NumCuePoints, SafeNumCuePoints)
1975   Вызывает WaveCues.Reset(SafeNumCuePoints)
1978   Объявляет — FRiffCuePointChunk* CuePointChunks = (FRiffCuePointChunk*)CuePointDataStart;
1979   Цикл — for (uint32 CuePointId = 0; CuePointId < SafeNumCuePoints; ++CuePointId)
1981     Объявляет — FWaveCue NewCue;
1982     Записывает в NewCue.CuePointID значение CuePointChunks[CuePointId].CueID
1983     Записывает в NewCue.Position значение CuePointChunks[CuePointId].Position
1984     Вызывает WaveCues.Add(NewCue)
1990   Записывает в RiffChunk значение FindRiffChunk(RiffChunkStart, WaveDataEnd, UE_mmioFOURCC('L', 'I', 'S', 'T'))
1993   Если (RiffChunk != nullptr)
1995     Объявляет — FRiffListChunk* ListChunk = (FRiffListChunk*)((uint8*)RiffChunk);
1997     Записывает в RiffChunk значение (FRiffChunkOld*)(ListChunk + 1)
1998     Объявляет — uint8* ListChunkEnd = (uint8*)RiffChunk + ListChunk->ChunkDataSize + 4;
1999     Если (ListChunkEnd > WaveDataEnd)
2001       Записывает в ListChunkEnd значение (uint8*)WaveDataEnd
2004     Цикл с условием — while (((uint8*)RiffChunk + 8) <= ListChunkEnd)
2008       Если (INTEL_ORDER32(RiffChunk->ChunkID) == UE_mmioFOURCC('l', 't', 'x', 't'))
2010         Объявляет — FRiffLabeledTextChunk* LabeledTextChunk = (FRiffLabeledTextChunk*)((uint8*)RiffChunk);
2011         Перебор — for (FWaveCue& WaveCue : WaveCues)
2013           Если (WaveCue.CuePointID == LabeledTextChunk->CuePointID)
2015             Записывает в WaveCue.SampleLength значение LabeledTextChunk->SampleLength
2016             Выходит из ближайшего цикла или switch — break;
2021       Иначе
2021         Если (INTEL_ORDER32(RiffChunk->ChunkID) == UE_mmioFOURCC('l', 'a', 'b', 'l'))
2023           Объявляет — FRiffLabelChunk* LabelChunk = (FRiffLabelChunk*)((uint8*)RiffChunk);
2025           Перебор — for (FWaveCue& WaveCue : WaveCues)
2027             Если (WaveCue.CuePointID == LabelChunk->CuePointID)
2029               Объявляет — char* LabelCharText = (char*)(LabelChunk + 1);
2030               Цикл с условием — while (*LabelCharText != '\0')
2032                 Вызывает WaveCue.Label.AppendChar(*LabelCharText)
2033                 Операция — ++LabelCharText
2035               Вызывает WaveCue.Label.AppendChar('\0')
2036               Выходит из ближайшего цикла или switch — break;
2040       Записывает в RiffChunk значение (FRiffChunkOld*)((uint8*)RiffChunk + Pad16Bit(INTEL_ORDER32(RiffChunk->ChunkLen)) + 8)
2046 Записывает в RiffChunk значение FindRiffChunk(RiffChunkStart, WaveDataEnd, UE_mmioFOURCC('b', 'e', 'x', 't'))
2048 Если (RiffChunk != nullptr)
2050   Объявляет — const FRiffBroadcastAudioExtension* BextChunk = (const FRiffBroadcastAudioExtension*)((uint8*)RiffChunk);
2051   Объявляет — uint64 NumSamplesSinceMidnight = ((uint64) BextChunk->TimeReferenceHigh << 32) | (uint64) BextChunk->TimeReferenceLow;
2054   Если (NumSamplesSinceMidnight > 0 && FmtChunk && FmtChunk->nSamplesPerSec)
2056     Записывает в TimecodeInfo значение MakePimpl<FSoundWaveTimecodeInfo, EPimplPtrMode::DeepCopy>()
2058     Записывает в TimecodeInfo->NumSamplesSinceMidnight значение NumSamplesSinceMidnight
2059     Записывает в TimecodeInfo->NumSamplesPerSecond значение FmtChunk->nSamplesPerSec
2063     Вызывает FFileHelper::BufferToString(TimecodeInfo->Description, BextChunk->Description, sizeof(BextChunk->Description))
2064     Вызывает FFileHelper::BufferToString(TimecodeInfo->OriginatorDescription, BextChunk->Originator, sizeof(BextChunk->Originator))
2065     Вызывает FFileHelper::BufferToString(TimecodeInfo->OriginatorDate, BextChunk->OriginationDate, sizeof(BextChunk->OriginationDate))
2066     Вызывает FFileHelper::BufferToString(TimecodeInfo->OriginatorReference, BextChunk->OriginatorReference, sizeof(BextChunk->OriginatorReference))
2067     Вызывает FFileHelper::BufferToString(TimecodeInfo->OriginatorTime, BextChunk->OriginationTime, sizeof(BextChunk->OriginationTime))
2071     Записывает в TimecodeInfo->TimecodeRate значение FFrameRate(TimecodeInfo->NumSamplesPerSecond, 1u)
2076 Записывает в RiffChunk значение FindRiffChunk(RiffChunkStart, WaveDataEnd, UE_mmioFOURCC('i', 'X', 'M', 'L'))
2080 Если (TimecodeInfo.IsValid() && RiffChunk != nullptr)
2082   Объявляет — const FRiffIXmlChunk* IXmlChunk = (const FRiffIXmlChunk*)((uint8*)RiffChunk);
2083   Объявляет — const FString XmlString = StringCast<TCHAR>((ANSICHAR*)IXmlChunk->XmlText).Get();
2086   Объявляет — const FXmlFile RiffXml(XmlString, EConstructMethod::ConstructFromBuffer);
2087   Если (RiffXml.IsValid())
2089     Объявляет — const FString SpeedTag("SPEED");
2090     Объявляет — const FString TimecodeRateTag("TIMECODE_RATE");
2091     Объявляет — const FString TimecodeRateDelimiter("/");
2092     Объявляет — const FString TimecodeFlagTag("TIMECODE_FLAG");
2093     Объявляет — const FString DropFrameFlag("DF");
2095     Объявляет — const FXmlNode* RootNode = RiffXml.GetRootNode();
2096     Объявляет — const FXmlNode* SpeedNode = RootNode->FindChildNode(SpeedTag);
2097     Объявляет — const FXmlNode* TimecodeRateNode = SpeedNode ? SpeedNode->FindChildNode(TimecodeRateTag) : nullptr;
2098     Если (TimecodeRateNode)
2100       Объявляет — const FString TimecodeRateContent = TimecodeRateNode->GetContent();
2101       Объявляет — TArray<FString> TimecodeRateParts;
2102       Вызывает TimecodeRateContent.ParseIntoArray(TimecodeRateParts, *TimecodeRateDelimiter)
2103       Если (TimecodeRateParts.Num() == 2)
2105         Объявляет — uint32 TimecodeRateNumerator = 0u;
2106         Объявляет — uint32 TimecodeRateDenominator = 0u;
2107         Вызывает LexFromString(TimecodeRateNumerator, *TimecodeRateParts[0])
2108         Вызывает LexFromString(TimecodeRateDenominator, *TimecodeRateParts[1])
2109         Если (TimecodeRateNumerator != 0u && TimecodeRateDenominator != 0u)
2111           Записывает в TimecodeInfo->TimecodeRate значение FFrameRate(TimecodeRateNumerator, TimecodeRateDenominator)
2116     Объявляет — const FXmlNode* TimecodeFlagNode = SpeedNode ? SpeedNode->FindChildNode(TimecodeFlagTag) : nullptr;
2117     Если (TimecodeFlagNode)
2119       Объявляет — const FString TimecodeFlagContent = TimecodeFlagNode->GetContent();
2120       Если (TimecodeFlagContent == DropFrameFlag)
2122         Записывает в TimecodeInfo->bTimecodeIsDropFrame значение true
2129 Записывает в RiffChunk значение FindRiffChunk(RiffChunkStart, WaveDataEnd, UE_mmioFOURCC('s', 'm', 'p', 'l'))
2131 Если (RiffChunk != nullptr)
2133   Объявляет — const FRiffSampleChunk* SampleChunk = (const FRiffSampleChunk*)(RiffChunk);
2136   Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
2137     Если (!AlreadySwapped)
2139       Записывает в SampleChunk->NumSampleLoops значение INTEL_ORDER32(SampleChunk->NumSampleLoops)
2142   Вызывает WaveSampleLoops.Reset(SampleChunk->NumSampleLoops)
2145   Объявляет — FRiffSampleLoopChunk* SampleLoopChunks = (FRiffSampleLoopChunk*)((uint8*)RiffChunk + sizeof(FRiffSampleChunk));
2146   Цикл — for (uint32 LoopIdx = 0; LoopIdx < SampleChunk->NumSampleLoops; ++LoopIdx)
2148     Объявляет — FRiffSampleLoopChunk& SampleLoopChunk = SampleLoopChunks[LoopIdx];
2150     Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
2151       Если (!AlreadySwapped)
2153         Записывает в SampleLoopChunk.LoopID значение INTEL_ORDER32(SampleLoopChunk.LoopID)
2154         Записывает в SampleLoopChunk.StartFrame значение INTEL_ORDER32(SampleLoopChunk.StartFrame)
2155         Записывает в SampleLoopChunk.EndFrame значение INTEL_ORDER32(SampleLoopChunk.EndFrame)
2158     Объявляет — FWaveSampleLoop NewSampleLoop;
2159     Записывает в NewSampleLoop.LoopID значение SampleLoopChunk.LoopID
2160     Записывает в NewSampleLoop.StartFrame значение SampleLoopChunk.StartFrame
2161     Записывает в NewSampleLoop.EndFrame значение SampleLoopChunk.EndFrame
2162     Вызывает WaveSampleLoops.Add(NewSampleLoop)
2166 Возвращает true
```

<a id="sym-1317091"></a>

## FWaveModInfo::ReadWaveHeader

Source/Runtime/Engine/Private/Audio.cpp, строка 2169 · function

```
bool FWaveModInfo::ReadWaveHeader(const uint8 * RawWaveData,int32 Size,int32 Offset)
```

AST · строки 2169–2189

```
2171 Если ( Size == 0 )
2173   Возвращает ( false )
2177 Если ( !ReadWaveInfo( RawWaveData + Offset, Size ) )
2179   Возвращает ( false )
2183 Если ( ( *pChannels != 1 && *pChannels != 2 ) || *pBitsPerSample != 16 )
2185   Возвращает ( false )
2188 Возвращает ( true )
```

<a id="sym-1317092"></a>

## FWaveModInfo::ReportImportFailure

Source/Runtime/Engine/Private/Audio.cpp, строка 2191 · function

```
void FWaveModInfo::ReportImportFailure() const
```

AST · строки 2191–2202

```
2193 Если (FEngineAnalytics::IsAvailable())
2195   Объявляет — TArray< FAnalyticsEventAttribute > WaveImportFailureAttributes;
2196   Вызывает WaveImportFailureAttributes.Add(FAnalyticsEventAttribute(TEXT("Format"), *pFormatTag))
2197   Вызывает WaveImportFailureAttributes.Add(FAnalyticsEventAttribute(TEXT("Channels"), *pChannels))
2198   Вызывает WaveImportFailureAttributes.Add(FAnalyticsEventAttribute(TEXT("BitsPerSample"), *pBitsPerSample))
2200   Вызывает FEngineAnalytics::GetProvider().RecordEvent(FString("Editor.Usage.WaveImportFailure"), WaveImportFailureAttributes)
```

<a id="sym-1317093"></a>

## FWaveModInfo::GetNumSamples

Source/Runtime/Engine/Private/Audio.cpp, строка 2204 · function

```
uint32 FWaveModInfo::GetNumSamples() const
```

AST · строки 2204–2214

```
2208 Если (IsFormatUncompressed() && *pBitsPerSample >= 8)
2210   Возвращает SampleDataSize / (*pBitsPerSample / 8)
2213 Возвращает 0
```

<a id="sym-1317094"></a>

## FWaveModInfo::IsFormatSupported

Source/Runtime/Engine/Private/Audio.cpp, строка 2216 · function

```
bool FWaveModInfo::IsFormatSupported() const
```

AST · строки 2216–2223

```
2218 Возвращает (*pFormatTag == WAVE_INFO_FORMAT_PCM || *pFormatTag == WAVE_INFO_FORMAT_ADPCM || *pFormatTag == WAVE_INFO_FORMAT_DVI_ADPCM || *pFormatTag == WAVE_INFO_FORMAT_IEEE_FLOAT || *pFormatTag == WAVE_INFO_FORMAT_OODLE_WAVE)
```

<a id="sym-1317095"></a>

## FWaveModInfo::IsFormatUncompressed

Source/Runtime/Engine/Private/Audio.cpp, строка 2225 · function

```
bool FWaveModInfo::IsFormatUncompressed() const
```

AST · строки 2225–2229

```
2227 Возвращает (*pFormatTag == WAVE_INFO_FORMAT_PCM || *pFormatTag == WAVE_INFO_FORMAT_IEEE_FLOAT)
```

<a id="sym-1317096"></a>

## WriteUInt32ToByteArrayLE

Source/Runtime/Engine/Private/Audio.cpp, строка 2231 · function

```
void WriteUInt32ToByteArrayLE(TArray<uint8> & InByteArray,int32 & Index,const uint32 Value)
```

AST · строки 2231–2237

```
2233 Записывает в InByteArray[Index++] значение (uint8)(Value >> 0)
2234 Записывает в InByteArray[Index++] значение (uint8)(Value >> 8)
2235 Записывает в InByteArray[Index++] значение (uint8)(Value >> 16)
2236 Записывает в InByteArray[Index++] значение (uint8)(Value >> 24)
```

<a id="sym-1317097"></a>

## WriteUInt16ToByteArrayLE

Source/Runtime/Engine/Private/Audio.cpp, строка 2239 · function

```
void WriteUInt16ToByteArrayLE(TArray<uint8> & InByteArray,int32 & Index,const uint16 Value)
```

AST · строки 2239–2243

```
2241 Записывает в InByteArray[Index++] значение (uint8)(Value >> 0)
2242 Записывает в InByteArray[Index++] значение (uint8)(Value >> 8)
```

<a id="sym-1317098"></a>

## SerializeWaveFile

Source/Runtime/Engine/Private/Audio.cpp, строка 2245 · function

```
void SerializeWaveFile(TArray<uint8> & OutWaveFileData,const uint8 * InPCMData,const int32 NumBytes,const int32 NumChannels,const int32 SampleRate)
```

AST · строки 2245–2336

```
2248 Вызывает OutWaveFileData.Empty(NumBytes + 44)
2249 Вызывает OutWaveFileData.AddZeroed(NumBytes + 44)
2251 Объявляет — int32 WaveDataByteIndex = 0;
2258 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'R'
2259 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'I'
2260 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'F'
2261 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'F'
2265 Вызывает WriteUInt32ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, NumBytes + 36)
2270 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'W'
2271 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'A'
2272 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'V'
2273 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'E'
2278 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'f'
2279 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'm'
2280 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 't'
2281 Записывает в OutWaveFileData[WaveDataByteIndex++] значение ' '
2286 Вызывает WriteUInt32ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, 16)
2291 Вызывает WriteUInt16ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, 1)
2296 Вызывает WriteUInt16ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, NumChannels)
2301 Вызывает WriteUInt32ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, SampleRate)
2306 Объявляет — int32 ByteRate = SampleRate * NumChannels * 2;
2307 Вызывает WriteUInt32ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, ByteRate)
2312 Объявляет — int32 BlockAlign = NumChannels * 2;
2313 Вызывает WriteUInt16ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, BlockAlign)
2318 Вызывает WriteUInt16ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, 16)
2324 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'd'
2325 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'a'
2326 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 't'
2327 Записывает в OutWaveFileData[WaveDataByteIndex++] значение 'a'
2332 Вызывает WriteUInt32ToByteArrayLE(OutWaveFileData, WaveDataByteIndex, NumBytes)
2335 Вызывает FMemory::Memcpy(&OutWaveFileData[WaveDataByteIndex], InPCMData, NumBytes)
```

<a id="sym-1317099"></a>

## UActorSoundParameterInterface::Fill

Source/Runtime/Engine/Private/Audio/ActorSoundParameterInterface.cpp, строка 22 · function

```
void UActorSoundParameterInterface::Fill(const AActor * OwningActor,TArray<FAudioParameter> & OutParams)
```

AST · строки 22–53

```
24 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UActorSoundParameterInterface_Fill)
26 Если (!ActorSoundParameterInterfaceConsoleVariables::bGatherImplementers)
29   Если (OwningActor && OwningActor->Implements<UActorSoundParameterInterface>())
31     Вызывает IActorSoundParameterInterface::Execute_GetActorSoundParams(OwningActor, OutParams)
33   Завершает вызов без значения
35 Иначе
37   Объявляет — TArray<const AActor*> Actors;
38   Объявляет — TArray<const UActorComponent*> Components;
41   Вызывает GetImplementers(OwningActor, Actors, Components)
43   Перебор — for (const AActor* Actor : Actors)
45     Вызывает IActorSoundParameterInterface::Execute_GetActorSoundParams(Actor, OutParams)
48   Перебор — for (const UActorComponent* Component : Components)
50     Вызывает IActorSoundParameterInterface::Execute_GetActorSoundParams(Component, OutParams)
```

<a id="sym-1317100"></a>

## UActorSoundParameterInterface::GetImplementers

Source/Runtime/Engine/Private/Audio/ActorSoundParameterInterface.cpp, строка 55 · function

```
void UActorSoundParameterInterface::GetImplementers(const AActor * InActor,TArray<const AActor * > & OutActors,TArray<const UActorComponent * > & OutComponents)
```

AST · строки 55–99

```
57 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UActorSoundParameterInterface_GetImplementers)
59 Если (!InActor)
61   Завершает вызов без значения
65 Объявляет — auto CollectFromActor = [&OutActors, &OutComponents](const AActor* InActor) { if (InActor) { if (InActor->Implements<UActorSoundParameterInterface>()) { OutActors.Add(InActor); } TArray<UActorComponent*> Components = InActor->GetComponentsByInterface(UActorSoundParameterInterface::StaticClass()); OutComponents.Append(Components); } };
80 Объявляет — const AActor* RootActor = InActor;
81 Если (USceneComponent* RootComp = RootActor->GetRootComponent())
84   Записывает в RootActor значение RootComp->GetAttachmentRootActor()
87 Вызывает CollectFromActor(RootActor)
90 Объявляет — TArray<AActor*> AttachedActors;
91 Объявляет — constexpr bool bResetArray = false;
92 Объявляет — constexpr bool bRecursivelyIncludeAttachedActors = true;
93 Вызывает RootActor->GetAttachedActors(AttachedActors, bResetArray, bRecursivelyIncludeAttachedActors)
95 Перебор — for (const AActor* Actor : AttachedActors)
97   Вызывает CollectFromActor(Actor)
```

<a id="sym-1317101"></a>

## UActorSoundParameterInterface::GetImplementers::__anon81bcebed0102

Source/Runtime/Engine/Private/Audio/ActorSoundParameterInterface.cpp, строка 66 · function

```
UActorSoundParameterInterface::GetImplementers::__anon81bcebed0102(const AActor* InActor)
```

Лямбда AST · строки 66–77

```
65 Захват лямбды — [&OutActors, &OutComponents]
67 Если (InActor)
69   Если (InActor->Implements<UActorSoundParameterInterface>())
71     Вызывает OutActors.Add(InActor)
74   Объявляет — TArray<UActorComponent*> Components = InActor->GetComponentsByInterface(UActorSoundParameterInterface::StaticClass());
75   Вызывает OutComponents.Append(Components)
```

<a id="sym-1317102"></a>

## FAudioAddressPattern::BracePatternMatches

Source/Runtime/Engine/Private/Audio/AudioAddressPattern.cpp, строка 7 · function

```
bool FAudioAddressPattern::BracePatternMatches(const FString & Pattern,int32 PatternStartIndex,int32 PatternEndIndex,const FString & Part,int32 & PartIter)
```

AST · строки 7–59

```
11 Вызывает check(PatternEndIndex - PatternStartIndex > 1)
12 Вызывает check(Pattern[PatternStartIndex] == '{')
13 Вызывает check(Pattern[PatternEndIndex] == '}')
16 Если (Pattern.Len() == 2)
18   Возвращает true
22 Объявляет — int32 PatternIter = PatternStartIndex + 1;
23 Объявляет — bool bMatches = false;
24 Цикл — for (int32 PartIndex = PartIter; PartIndex < Part.Len() && PatternIter < PatternEndIndex;)
27   Если (Pattern[PatternIter] == ',')
30     Если (bMatches)
32       Записывает в PartIter значение PartIndex
33       Возвращает true
37     Записывает в PartIndex значение PartIter
40   Иначе
40     Если (Pattern[PatternIter] == Part[PartIndex])
42       Записывает в bMatches значение true
43       Операция — ++PartIndex
46     Иначе
48       Записывает в bMatches значение false
49       Записывает в PartIndex значение PartIter
50       Цикл с условием — while (PatternIter < PatternEndIndex && Pattern[PatternIter] != ',')
52         Операция — ++PatternIter
55   Операция — ++PatternIter
58 Возвращает false
```

<a id="sym-1317103"></a>

## FAudioAddressPattern::BracketPatternMatches

Source/Runtime/Engine/Private/Audio/AudioAddressPattern.cpp, строка 61 · function

```
bool FAudioAddressPattern::BracketPatternMatches(const FString & Pattern,int32 PatternStartIndex,int32 PatternEndIndex,TCHAR MatchChar)
```

AST · строки 61–119

```
65 Вызывает check(PatternEndIndex - PatternStartIndex > 1)
66 Вызывает check(Pattern[PatternStartIndex] == '[')
67 Вызывает check(Pattern[PatternEndIndex] == ']')
70 Если (Pattern.Len() == 2)
72   Возвращает true
76 Операция — PatternStartIndex++
77 Объявляет — bool bNegate = false;
78 Если (Pattern[1] == '!')
82   Если (Pattern.Len() == 3)
84     Возвращает false
87   Операция — PatternStartIndex++
88   Записывает в bNegate значение true
92 Если (Pattern.Len() == PatternStartIndex + 4)
94   Если (Pattern[PatternStartIndex + 1] == '-')
96     Если (MatchChar >= Pattern[PatternStartIndex] && MatchChar <= Pattern[PatternStartIndex + 2])
98       Возвращает !bNegate
100     Иначе
100       Если (MatchChar >= Pattern[PatternStartIndex + 2] && MatchChar <= Pattern[PatternStartIndex])
102         Возвращает !bNegate
105     Возвращает bNegate
110 Цикл — for (int32 i = PatternStartIndex; i < PatternEndIndex; ++i)
112   Если (MatchChar == Pattern[i])
114     Возвращает !bNegate
118 Возвращает bNegate
```

<a id="sym-1317104"></a>

## FAudioAddressPattern::FindPatternTerminatorIndex

Source/Runtime/Engine/Private/Audio/AudioAddressPattern.cpp, строка 121 · function

```
int32 FAudioAddressPattern::FindPatternTerminatorIndex(const FString & Pattern,int32 PatternIter,TCHAR Terminator)
```

AST · строки 121–130

```
123 Объявляет — int32 EndIndex = PatternIter + 1;
124 Цикл — for (;Pattern[EndIndex] != Terminator; ++EndIndex)
127   Вызывает check(EndIndex < Pattern.Len())
129 Возвращает EndIndex
```

<a id="sym-1317105"></a>

## FAudioAddressPattern::GetInvalidChars

Source/Runtime/Engine/Private/Audio/AudioAddressPattern.cpp, строка 132 · function

```
const TArray<TCHAR> & FAudioAddressPattern::GetInvalidChars()
```

Границы Ctags · строки 132–136

```
134 Объявляет — static const TArray<TCHAR> InvalidChars = { ' ', '#', };
135 Возвращает InvalidChars
```

<a id="sym-1317106"></a>

## FAudioAddressPattern::GetPatternChars

Source/Runtime/Engine/Private/Audio/AudioAddressPattern.cpp, строка 138 · function

```
const TArray<TCHAR> & FAudioAddressPattern::GetPatternChars()
```

Границы Ctags · строки 138–142

```
140 Объявляет — static const TArray<TCHAR> PatternChars = { ',', '*', '?', '[', ']', '{', '}' };
141 Возвращает PatternChars
```

<a id="sym-1317107"></a>

## FAudioAddressPattern::IsValidPatternPart

Source/Runtime/Engine/Private/Audio/AudioAddressPattern.cpp, строка 144 · function

```
bool FAudioAddressPattern::IsValidPatternPart(const FString & Part)
```

AST · строки 144–230

```
146 Объявляет — bool bInBrackets = false;
147 Объявляет — bool bInBraces = false;
149 Перебор — for (TCHAR Char : Part.GetCharArray())
151   Если (Char == '/')
153     Возвращает false
156   Если (GetInvalidChars().Contains(Char))
158     Возвращает false
161   Выбор ветви — switch (Char)
163     Ветка ','
165       Если (!bInBraces)
167         Возвращает false
170       Выходит из ближайшего цикла или switch — break;
172     Ветка '?'
173     Ветка '*'
175       Если (bInBraces || bInBrackets)
177         Возвращает false
180       Выходит из ближайшего цикла или switch — break;
182     Ветка '['
185       Если (bInBraces || bInBrackets)
187         Возвращает false
189       Записывает в bInBrackets значение true
191       Выходит из ближайшего цикла или switch — break;
193     Ветка ']'
196       Если (bInBraces)
198         Возвращает false
200       Записывает в bInBrackets значение false
202       Выходит из ближайшего цикла или switch — break;
204     Ветка '{'
207       Если (bInBraces || bInBrackets)
209         Возвращает false
211       Записывает в bInBraces значение true
213       Выходит из ближайшего цикла или switch — break;
215     Ветка '}'
218       Если (bInBrackets)
220         Возвращает false
222       Записывает в bInBraces значение false
224       Выходит из ближайшего цикла или switch — break;
229 Возвращает !bInBraces && !bInBrackets
```

<a id="sym-1317108"></a>

## FAudioAddressPattern::IsValidPattern

Source/Runtime/Engine/Private/Audio/AudioAddressPattern.cpp, строка 232 · function

```
bool FAudioAddressPattern::IsValidPattern(const TArray<FString> & InContainers,const FString & InMethod)
```

AST · строки 232–249

```
234 Если (InContainers.Num() == 0 || InMethod.IsEmpty())
236   Возвращает false
240 Перебор — for (const FString& Container : InContainers)
242   Если (!IsValidPatternPart(Container))
244     Возвращает false
248 Возвращает IsValidPatternPart(InMethod)
```

<a id="sym-1317109"></a>

## FAudioAddressPattern::IsValidPath

Source/Runtime/Engine/Private/Audio/AudioAddressPattern.cpp, строка 251 · function

```
bool FAudioAddressPattern::IsValidPath(const FString & Path,bool bInvalidateSeparator)
```

AST · строки 251–281

```
253 Если (Path.IsEmpty() || Path == TEXT("/"))
255   Возвращает false
258 Перебор — for (TCHAR Char : Path.GetCharArray())
260   Если (Char == '/')
262     Если (bInvalidateSeparator)
264       Возвращает false
266     Переходит к следующей итерации — continue;
269   Если (GetInvalidChars().Contains(Char))
271     Возвращает false
274   Если (GetPatternChars().Contains(Char))
276     Возвращает false
280 Возвращает true
```

<a id="sym-1317110"></a>

## FAudioAddressPattern::PartsMatch

Source/Runtime/Engine/Private/Audio/AudioAddressPattern.cpp, строка 283 · function

```
bool FAudioAddressPattern::PartsMatch(const FString & Pattern,const FString & Part)
```

AST · строки 283–359

```
285 Объявляет — int32 PartIter = 0;
286 Цикл — for (int32 PatternIter = 0; PatternIter < Pattern.Len() && PartIter < Part.Len();)
289   Если (PatternIter >= Pattern.Len() && PartIter < Part.Len())
291     Возвращает false
295   Если (PatternIter < Pattern.Len() && PartIter >= Part.Len())
297     Возвращает false
300   Выбор ветви — switch (Pattern[PatternIter])
302     Ветка '?'
305       Операция — PatternIter++
306       Операция — PartIter++
308       Выходит из ближайшего цикла или switch — break;
310     Ветка '*'
312       Если (!WildPatternMatches(Pattern, PatternIter, Part, PartIter))
314         Возвращает false
316       Операция — PatternIter++
317       Операция — PartIter++
319       Выходит из ближайшего цикла или switch — break;
321     Ветка '['
323       Объявляет — int32 PatternEndIndex = FindPatternTerminatorIndex(Pattern, PatternIter, ']');
324       Если (!BracketPatternMatches(Pattern, PatternIter, PatternEndIndex, Part[PartIter]))
326         Возвращает false
328       Записывает в PatternIter значение PatternEndIndex + 1
329       Операция — PartIter++
331       Выходит из ближайшего цикла или switch — break;
333     Ветка '{'
335       Объявляет — int32 PatternEndIndex = FindPatternTerminatorIndex(Pattern, PatternIter, '}');
336       Если (!BracePatternMatches(Pattern, PatternIter, PatternEndIndex, Part, PartIter))
338         Возвращает false
340       Записывает в PatternIter значение PatternEndIndex + 1
341       Операция — PartIter++
343       Выходит из ближайшего цикла или switch — break;
346     Ветка default
348       Если (Pattern[PatternIter] != Part[PartIter])
350         Возвращает false
352       Операция — PatternIter++
353       Операция — PartIter++
355       Выходит из ближайшего цикла или switch — break;
358 Возвращает true
```

<a id="sym-1317111"></a>

## FAudioAddressPattern::WildPatternMatches

Source/Runtime/Engine/Private/Audio/AudioAddressPattern.cpp, строка 361 · function

```
bool FAudioAddressPattern::WildPatternMatches(const FString & Pattern,int32 & PatternIter,const FString & Part,int32 & PartIter)
```

AST · строки 361–428

```
364 Цикл — for (; PatternIter + 1 < Pattern.Len(); ++PatternIter)
366   Если (Pattern[PatternIter + 1] != '*')
368     Выходит из ближайшего цикла или switch — break;
376 Операция — ++PatternIter
380 Если (PatternIter == Pattern.Len())
382   Возвращает true
385 Объявляет — const bool bWildLeadsBrackets = Pattern[PatternIter] == '[';
386 Объявляет — const bool bWildLeadsBraces = Pattern[PatternIter] == '{';
387 Объявляет — const TCHAR Terminator = bWildLeadsBrackets ? ']' : '}';
389 Объявляет — int32 PatternEndIndex = 0;
390 Если (bWildLeadsBrackets || bWildLeadsBraces)
392   Записывает в PatternEndIndex значение FindPatternTerminatorIndex(Pattern, PatternIter, Terminator)
396 Цикл — for (;PartIter < Part.Len(); ++PartIter)
398   Если (bWildLeadsBrackets)
400     Если (BracketPatternMatches(Pattern, PatternIter, PatternEndIndex, Part[PartIter]))
402       Записывает в PatternIter значение PatternEndIndex
403       Возвращает true
406   Иначе
406     Если (bWildLeadsBraces)
410       Объявляет — int32 OutPartIter = PartIter;
411       Если (BracePatternMatches(Pattern, PatternIter, PatternEndIndex, Part, OutPartIter))
413         Записывает в PatternIter значение PatternEndIndex
414         Записывает в PartIter значение OutPartIter
415         Возвращает true
418     Иначе
420       Если (Pattern[PatternIter] == Part[PartIter] || Pattern[PatternIter] == '?')
422         Возвращает true
427 Возвращает false
```

<a id="sym-1317112"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/Audio/AudioTimingLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioTiming)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1317113"></a>

## Audio::Trace::Private::NameMatchesBaseAudioAsset

Source/Runtime/Engine/Private/Audio/AudioTraceUtil.cpp, строка 33 · function

```
bool Audio::Trace::Private::NameMatchesBaseAudioAsset(const FString & SoundClassName)
```

AST · строки 33–40

```
35 Возвращает SoundClassName == MetaSoundSource || SoundClassName == SoundWaveProcedural || SoundClassName == SoundCue || SoundClassName == SoundWave || SoundClassName == SoundCueTemplate
```

<a id="sym-1317114"></a>

## Audio::Trace::Util::GetAudioComponentName

Source/Runtime/Engine/Private/Audio/AudioTraceUtil.cpp, строка 45 · function

```
FString Audio::Trace::Util::GetAudioComponentName(const FActiveSound & InActiveSound)
```

AST · строки 45–53

```
47 Если (const TObjectPtr<UAudioComponent> AudioComponent = UAudioComponent::GetAudioComponentFromID(InActiveSound.GetAudioComponentID()))
49   Возвращает AudioComponent->GetName()
52 Возвращает FString()
```

<a id="sym-1317115"></a>

## Audio::Trace::Util::GetSoundBaseAssetName

Source/Runtime/Engine/Private/Audio/AudioTraceUtil.cpp, строка 55 · function

```
FString Audio::Trace::Util::GetSoundBaseAssetName(const TObjectPtr<UClass> SoundClass)
```

AST · строки 55–71

```
57 Если (SoundClass == nullptr)
59   Возвращает FString()
62 Объявляет — TObjectPtr<UClass> SoundSuperClass = SoundClass->GetSuperClass();
63 Объявляет — FString SoundClassName = SoundClass->GetName();
64 Цикл с условием — while (!Private::NameMatchesBaseAudioAsset(SoundClassName) && !SoundClassName.IsEmpty())
66   Записывает в SoundClassName значение SoundSuperClass ? SoundSuperClass->GetName() : FString()
67   Записывает в SoundSuperClass значение SoundSuperClass ? SoundSuperClass->GetSuperClass() : nullptr
70 Возвращает SoundClassName
```

<a id="sym-1317116"></a>

## Audio::Trace::Util::GetOwnerActorLabel

Source/Runtime/Engine/Private/Audio/AudioTraceUtil.cpp, строка 73 · function

```
FString Audio::Trace::Util::GetOwnerActorLabel(const FActiveSound & InActiveSound)
```

AST · строки 73–84

```
75 Если (const TObjectPtr<UAudioComponent> AudioComponent = UAudioComponent::GetAudioComponentFromID(InActiveSound.GetAudioComponentID()))
77   Если (const AActor* OwnerActor = AudioComponent->GetOwner())
79     Возвращает OwnerActor->GetActorNameOrLabel()
83 Возвращает InActiveSound.GetOwnerName()
```

<a id="sym-1317117"></a>

## Audio::Trace::Util::GetOwnerActorIconName

Source/Runtime/Engine/Private/Audio/AudioTraceUtil.cpp, строка 86 · function

```
FName Audio::Trace::Util::GetOwnerActorIconName(const FActiveSound & InActiveSound)
```

AST · строки 86–104

```
88 Ветка препроцессора — #if WITH_EDITOR
89   Если (const TObjectPtr<UAudioComponent> AudioComponent = UAudioComponent::GetAudioComponentFromID(InActiveSound.GetAudioComponentID()))
91     Если (const AActor* OwnerActor = AudioComponent->GetOwner())
93       Объявляет — FName IconName = OwnerActor->GetCustomIconName();
94       Если (IconName == NAME_None)
97         Возвращает FSlateIconFinder::FindIconForClass(OwnerActor->GetClass()).GetStyleName()
103 Возвращает NAME_None
```

<a id="sym-1317118"></a>

## Audio::Trace::Util::GetSoundObjectPointer

Source/Runtime/Engine/Private/Audio/AudioTraceUtil.cpp, строка 106 · function

```
TObjectPtr<UObject> Audio::Trace::Util::GetSoundObjectPointer(const FActiveSound & InActiveSound)
```

AST · строки 106–109

```
108 Возвращает InActiveSound.GetSound() != nullptr ? FSoftObjectPath(InActiveSound.GetSound()->GetPathName()).ResolveObject() : nullptr
```

<a id="sym-1317119"></a>

## Audio::Trace::EventLog::SendActiveSoundEvent

Source/Runtime/Engine/Private/Audio/AudioTraceUtil.cpp, строка 114 · function

```
void Audio::Trace::EventLog::SendActiveSoundEvent(const FActiveSound & InActiveSound,const FString & Event)
```

AST · строки 114–135

```
116 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
118 Если (bChannelEnabled && InActiveSound.AudioDevice)
120   Объявляет — const TObjectPtr<UObject> SoundObjectPtr = Util::GetSoundObjectPointer(InActiveSound);
121   Если (SoundObjectPtr == nullptr)
123     Завершает вызов без значения
126   Вызывает SendEvent(InActiveSound.AudioDevice->DeviceID , Event , InActiveSound.GetPlayOrder() , SoundObjectPtr->GetPathName() , Util::GetOwnerActorLabel(InActiveSound) , Util::GetOwnerActorIconName(InActiveSound).ToString() , Util::GetSoundBaseAssetName(SoundObjectPtr->GetClass()) , Util::GetAudioComponentName(InActiveSound))
```

<a id="sym-1317120"></a>

## Audio::Trace::EventLog::SendEvent

Source/Runtime/Engine/Private/Audio/AudioTraceUtil.cpp, строка 137 · function

```
void Audio::Trace::EventLog::SendEvent(const Audio::FDeviceId AudioDeviceID,const FString & Event,const uint32 AudioObjectID,const FString & AssetPath,const FString & ActorLabel,const FString & ActorIconName,const FString & SoundClassName,const FString & AudioComponentName)
```

AST · строки 137–154

```
139 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
141 Если (bChannelEnabled)
143   Операция — UE_TRACE_LOG(Audio, EventLog, AudioChannel) << EventLog.DeviceId(AudioDeviceID) << EventLog.Timestamp(FPlatformTime::Cycles64()) << EventLog.PlayOrder(AudioObjectID) << EventLog.AssetPath(*AssetPath) << EventLog.EventLogName(*Event) << EventLog.ActorLabel(*ActorLabel) << EventLog.ActorIconName(*ActorIconName) << EventLog.SoundClassName(*SoundClassName) << EventLog.AudioComponentName(*AudioComponentName)
```

<a id="sym-1317121"></a>

## UAudioWidgetSubsystem::CreateUserWidgets

Source/Runtime/Engine/Private/Audio/AudioWidgetSubsystem.cpp, строка 20 · function

```
TArray<UUserWidget * > UAudioWidgetSubsystem::CreateUserWidgets(UWorld & InWorld,TSubclassOf<UInterface> InWidgetInterface,TFunction<bool (UUserWidget *)> FilterFunction,TFunction<bool (UBlueprint *)> BlueprintFilterFunction) const
```

AST · строки 20–64

```
26 Объявляет — TArray<UUserWidget*> UserWidgets;
27 Объявляет — UClass* InterfaceClass = InWidgetInterface ? InWidgetInterface.Get() : UInterface::StaticClass();
28 Если (!ensure(InterfaceClass))
30   Возвращает UserWidgets
33 Объявляет — const TArray<FAssetData> AssetData = GetBlueprintAssetData(InterfaceClass);
34 Перебор — for (const FAssetData& AssetEntry : AssetData)
36   Объявляет — UObject* Asset = AssetEntry.GetAsset();
37   Если (!Asset)
39     Переходит к следующей итерации — continue;
42   Объявляет — UBlueprint* Blueprint = CastChecked<UBlueprint>(Asset);
43   Объявляет — UClass* GeneratedClass = Blueprint->GeneratedClass;
44   Если (!GeneratedClass)
46     Переходит к следующей итерации — continue;
49   Если (BlueprintFilterFunction.IsSet() && !BlueprintFilterFunction(Blueprint))
51     Переходит к следующей итерации — continue;
54   Если (UUserWidget * UserWidget = CreateWidget<UUserWidget>(&InWorld, GeneratedClass))
56     Если (!FilterFunction || FilterFunction(UserWidget))
58       Вызывает UserWidgets.Add(UserWidget)
63 Возвращает UserWidgets
```

<a id="sym-1317122"></a>

## UAudioWidgetSubsystem::GetBlueprintAssetData

Source/Runtime/Engine/Private/Audio/AudioWidgetSubsystem.cpp, строка 66 · function

```
const TArray<FAssetData> UAudioWidgetSubsystem::GetBlueprintAssetData(UClass * InInterfaceClass)
```

AST · строки 66–88

```
68 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
69 Объявляет — TArray<FAssetData> AssetData;
71 Объявляет — FARFilter Filter;
72 Вызывает Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
73 Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(TEXT("/Script/UMGEditor"), TEXT("WidgetBlueprint")))
74 Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(TEXT("/Script/Blutility"), TEXT("EditorUtilityWidget")))
75 Записывает в Filter.bRecursiveClasses значение true
77 Вызывает AssetRegistryModule.Get().EnumerateAssets(Filter, [FoundAssets = &AssetData, InInterfaceClass](const FAssetData& InAssetData) { if (ImplementsInterface(InAssetData, InInterfaceClass)) { FoundAssets->Add(InAssetData); } return true; })
87 Возвращает AssetData
```

<a id="sym-1317123"></a>

## UAudioWidgetSubsystem::GetBlueprintAssetData::__anon227f28be0102

Source/Runtime/Engine/Private/Audio/AudioWidgetSubsystem.cpp, строка 78 · function

```
UAudioWidgetSubsystem::GetBlueprintAssetData::__anon227f28be0102(const FAssetData& InAssetData)
```

Лямбда AST · строки 78–85

```
77 Захват лямбды — [FoundAssets = &AssetData, InInterfaceClass]
79 Если (ImplementsInterface(InAssetData, InInterfaceClass))
81   Вызывает FoundAssets->Add(InAssetData)
84 Возвращает true
```

<a id="sym-1317124"></a>

## UAudioWidgetSubsystem::ImplementsInterface

Source/Runtime/Engine/Private/Audio/AudioWidgetSubsystem.cpp, строка 90 · function

```
bool UAudioWidgetSubsystem::ImplementsInterface(const FAssetData & InAssetData,UClass * InInterfaceClass)
```

AST · строки 90–140

```
92 Объявляет — UClass* NativeClass = UAssetRegistryHelpers::FindAssetNativeClass(InAssetData);
94 Если (InAssetData.GetClass()->ImplementsInterface(InInterfaceClass))
96   Возвращает true
99 Объявляет — const FString ImplementedInterfaces = InAssetData.GetTagValueRef<FString>(FBlueprintTags::ImplementedInterfaces);
100 Если (!ImplementedInterfaces.IsEmpty())
102   Объявляет — FString CurrentString = *ImplementedInterfaces;
104   Объявляет — static const FString InterfaceIdentifier = "Interface=";
105   Объявляет — int32 FirstIndex = CurrentString.Find(InterfaceIdentifier);
106   Если (FirstIndex > 0)
108     Вызывает CurrentString.RightChopInline(FirstIndex)
111   Объявляет — TArray<FString> Tokens;
112   Вызывает CurrentString.ParseIntoArray(Tokens, *InterfaceIdentifier)
113   Перебор — for (FString& Token : Tokens)
115     Записывает в FirstIndex значение Token.Find(TEXT("'"))
116     Если (FirstIndex > 0)
118       Вызывает Token.RightChopInline(FirstIndex + 1)
121     Вызывает Token.RemoveFromStart(TEXT("\""))
123     Записывает в FirstIndex значение Token.Find(TEXT("'"))
124     Если (FirstIndex > 0)
126       Вызывает Token.LeftChopInline(Token.Len() - FirstIndex)
129     Вызывает Token.RemoveFromEnd(TEXT("\""))
131     Объявляет — const FCoreRedirectObjectName ResolvedInterfaceName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Class, FCoreRedirectObjectName(Token));
132     Если (InInterfaceClass->GetFName() == ResolvedInterfaceName.ObjectName)
134       Возвращает true
139 Возвращает false
```

<a id="sym-1317125"></a>

## USoundParameterControllerInterface::USoundParameterControllerInterface

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 15 · function

```
USoundParameterControllerInterface::USoundParameterControllerInterface(FObjectInitializer const & InObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(InObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1317126"></a>

## ISoundParameterControllerInterface::ResetParameters

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 20 · function

```
void ISoundParameterControllerInterface::ResetParameters()
```

AST · строки 20–36

```
22 Если (FAudioDevice* AudioDevice = GetAudioDevice())
24   Если (IsPlaying() && !GetDisableParameterUpdatesWhilePlaying())
26     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SoundParameterControllerInterface.ResetParameters"), STAT_AudioResetParameters, STATGROUP_AudioThreadCommands)
27     Вызывает AudioDevice->SendCommandToActiveSounds(GetInstanceOwnerID(), [] (FActiveSound& ActiveSound) { if (Audio::IParameterTransmitter* Transmitter = ActiveSound.GetTransmitter()) { Transmitter->ResetParameters(); } }, GET_STATID(STAT_AudioResetParameters))
```

<a id="sym-1317127"></a>

## ISoundParameterControllerInterface::ResetParameters::__anon91df9db80102

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 28 · function

```
ISoundParameterControllerInterface::ResetParameters::__anon91df9db80102(FActiveSound& ActiveSound)
```

Лямбда AST · строки 28–33

```
27 Захват лямбды — []
29 Если (Audio::IParameterTransmitter* Transmitter = ActiveSound.GetTransmitter())
31   Вызывает Transmitter->ResetParameters()
```

<a id="sym-1317128"></a>

## ISoundParameterControllerInterface::SetTriggerParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 38 · function

```
void ISoundParameterControllerInterface::SetTriggerParameter(FName InName)
```

AST · строки 38–82

```
40 Если (InName.IsNone())
42   Завершает вызов без значения
45 Если (IsPlaying() && !GetDisableParameterUpdatesWhilePlaying())
47   Если (FAudioDevice* AudioDevice = GetAudioDevice())
49     Объявляет — FAudioParameter ParamToSet = FAudioParameter(InName, EAudioParameterType::Trigger);
51     Если (USoundBase* Sound = GetSound())
53       Объявляет — TArray<FAudioParameter> Params = { MoveTemp(ParamToSet) };
54       Вызывает Sound->InitParameters(Params, SoundParameterControllerInterfacePrivate::ProxyFeatureName)
55       Если (Params.Num() == 0)
59         Завершает вызов без значения
61       Записывает в ParamToSet значение MoveTemp(Params[0])
64     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SoundParameterControllerInterface.ExecuteTriggerParameter"), STAT_AudioExecuteTriggerParameter, STATGROUP_AudioThreadCommands)
66     Вызывает AudioDevice->SendCommandToActiveSounds(GetInstanceOwnerID(), [AudioDevice, Param = MoveTemp(ParamToSet)](FActiveSound& ActiveSound) { if (Audio::IParameterTransmitter* Transmitter = ActiveSound.GetTransmitter()) { const FName ParamName = Param.ParamName; // Must be copied as original version must be preserved in case command is called on multiple ActiveSounds. TArray<FAudioParameter> TempParam = { Param }; if (!Transmitter->SetParameters(MoveTemp(TempParam))) { UE_LOGF(LogAudio, Warning, "Failed to execute trigger parameter '%ls'", *ParamName.ToString()); } } }, GET_STATID(STAT_AudioExecuteTriggerParameter))
```

<a id="sym-1317129"></a>

## ISoundParameterControllerInterface::SetTriggerParameter::__anon91df9db80202

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 67 · function

```
ISoundParameterControllerInterface::SetTriggerParameter::__anon91df9db80202(FActiveSound& ActiveSound)
```

Лямбда AST · строки 67–79

```
66 Захват лямбды — [AudioDevice, Param = MoveTemp(ParamToSet)]
68 Если (Audio::IParameterTransmitter* Transmitter = ActiveSound.GetTransmitter())
70   Объявляет — const FName ParamName = Param.ParamName;
73   Объявляет — TArray<FAudioParameter> TempParam = { Param };
74   Если (!Transmitter->SetParameters(MoveTemp(TempParam)))
76     Вызывает UE_LOGF(LogAudio, Warning, "Failed to execute trigger parameter '%ls'", *ParamName.ToString())
```

<a id="sym-1317130"></a>

## ISoundParameterControllerInterface::SetBoolParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 84 · function

```
void ISoundParameterControllerInterface::SetBoolParameter(FName InName,bool InValue)
```

AST · строки 84–87

```
86 Вызывает SetParameters({ FAudioParameter(InName, InValue) })
```

<a id="sym-1317131"></a>

## ISoundParameterControllerInterface::SetBoolArrayParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 89 · function

```
void ISoundParameterControllerInterface::SetBoolArrayParameter(FName InName,const TArray<bool> & InValue)
```

AST · строки 89–92

```
91 Вызывает SetParameters( { FAudioParameter(InName, InValue) })
```

<a id="sym-1317132"></a>

## ISoundParameterControllerInterface::SetIntParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 94 · function

```
void ISoundParameterControllerInterface::SetIntParameter(FName InName,int32 InValue)
```

AST · строки 94–97

```
96 Вызывает SetParameters( { FAudioParameter(InName, InValue) })
```

<a id="sym-1317133"></a>

## ISoundParameterControllerInterface::SetIntArrayParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 99 · function

```
void ISoundParameterControllerInterface::SetIntArrayParameter(FName InName,const TArray<int32> & InValue)
```

AST · строки 99–102

```
101 Вызывает SetParameters( { FAudioParameter(InName, InValue) })
```

<a id="sym-1317134"></a>

## ISoundParameterControllerInterface::SetFloatParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 104 · function

```
void ISoundParameterControllerInterface::SetFloatParameter(FName InName,float InValue)
```

AST · строки 104–107

```
106 Вызывает SetParameters( { FAudioParameter(InName, InValue) })
```

<a id="sym-1317135"></a>

## ISoundParameterControllerInterface::SetFloatArrayParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 109 · function

```
void ISoundParameterControllerInterface::SetFloatArrayParameter(FName InName,const TArray<float> & InValue)
```

AST · строки 109–112

```
111 Вызывает SetParameters( { FAudioParameter(InName, InValue) })
```

<a id="sym-1317136"></a>

## ISoundParameterControllerInterface::SetStringParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 114 · function

```
void ISoundParameterControllerInterface::SetStringParameter(FName InName,const FString & InValue)
```

AST · строки 114–117

```
116 Вызывает SetParameters( { FAudioParameter(InName, InValue) })
```

<a id="sym-1317137"></a>

## ISoundParameterControllerInterface::SetStringArrayParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 119 · function

```
void ISoundParameterControllerInterface::SetStringArrayParameter(FName InName,const TArray<FString> & InValue)
```

AST · строки 119–122

```
121 Вызывает SetParameters( { FAudioParameter(InName, InValue) })
```

<a id="sym-1317138"></a>

## ISoundParameterControllerInterface::SetObjectParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 124 · function

```
void ISoundParameterControllerInterface::SetObjectParameter(FName InName,UObject * InValue)
```

AST · строки 124–127

```
126 Вызывает SetParameters( { FAudioParameter(InName, InValue) })
```

<a id="sym-1317139"></a>

## ISoundParameterControllerInterface::SetObjectArrayParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 129 · function

```
void ISoundParameterControllerInterface::SetObjectArrayParameter(FName InName,const TArray<UObject * > & InValue)
```

AST · строки 129–132

```
131 Вызывает SetParameters( { FAudioParameter(InName, InValue) })
```

<a id="sym-1317140"></a>

## ISoundParameterControllerInterface::SetParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 134 · function

```
void ISoundParameterControllerInterface::SetParameter(FAudioParameter && InValue)
```

AST · строки 134–137

```
136 Вызывает SetParameters({ MoveTemp(InValue) })
```

<a id="sym-1317141"></a>

## ISoundParameterControllerInterface::SetParameters

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 139 · function

```
void ISoundParameterControllerInterface::SetParameters(TArray<FAudioParameter> && InValues)
```

AST · строки 139–179

```
141 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ISoundParameterControllerInterface::SetParameters)
143 Объявляет — const bool bUpdateActiveSound = IsPlaying() && !GetDisableParameterUpdatesWhilePlaying();
145 Объявляет — TArray<FAudioParameter> ParamsToSet;
146 Если (bUpdateActiveSound)
148   Записывает в ParamsToSet значение InValues
151 Объявляет — TArray<FAudioParameter>& InstanceParameters = GetInstanceParameters();
152 Вызывает FAudioParameter::Merge(MoveTemp(InValues), InstanceParameters)
154 Если (bUpdateActiveSound)
156   Если (FAudioDevice* AudioDevice = GetAudioDevice())
158     Если (USoundBase* Sound = GetSound())
160       Вызывает Sound->InitParameters(ParamsToSet, SoundParameterControllerInterfacePrivate::ProxyFeatureName)
165     Если (!ParamsToSet.IsEmpty())
167       Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SoundParameterControllerInterface.SetParameters"), STAT_AudioSetParameters, STATGROUP_AudioThreadCommands)
168       Вызывает AudioDevice->SendCommandToActiveSounds(GetInstanceOwnerID(), [AudioDevice, Params = MoveTemp(ParamsToSet)](FActiveSound& ActiveSound) mutable { if (Audio::IParameterTransmitter* Transmitter = ActiveSound.GetTransmitter()) { TArray<FAudioParameter> Temp = Params; Transmitter->SetParameters(MoveTemp(Temp)); } }, GET_STATID(STAT_AudioSetParameters))
```

<a id="sym-1317142"></a>

## ISoundParameterControllerInterface::SetParameters::__anon91df9db80302

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 169 · function

```
ISoundParameterControllerInterface::SetParameters::__anon91df9db80302(FActiveSound& ActiveSound)
```

Лямбда AST · строки 169–175

```
168 Захват лямбды — [AudioDevice, Params = MoveTemp(ParamsToSet)]
170 Если (Audio::IParameterTransmitter* Transmitter = ActiveSound.GetTransmitter())
172   Объявляет — TArray<FAudioParameter> Temp = Params;
173   Вызывает Transmitter->SetParameters(MoveTemp(Temp))
```

<a id="sym-1317143"></a>

## ISoundParameterControllerInterface::SetParameters_Blueprint

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 181 · function

```
void ISoundParameterControllerInterface::SetParameters_Blueprint(const TArray<FAudioParameter> & InValues)
```

AST · строки 181–185

```
183 Объявляет — TArray<FAudioParameter> Values = InValues;
184 Вызывает SetParameters(MoveTemp(Values))
```

<a id="sym-1317144"></a>

## UAudioParameterConversionStatics::BooleanToAudioParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 187 · function

```
FAudioParameter UAudioParameterConversionStatics::BooleanToAudioParameter(FName Name,bool Bool)
```

AST · строки 187–187

```
187 Возвращает { Name, Bool }
```

<a id="sym-1317145"></a>

## UAudioParameterConversionStatics::FloatToAudioParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 189 · function

```
FAudioParameter UAudioParameterConversionStatics::FloatToAudioParameter(FName Name,float Float)
```

AST · строки 189–189

```
189 Возвращает { Name, Float }
```

<a id="sym-1317146"></a>

## UAudioParameterConversionStatics::IntegerToAudioParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 191 · function

```
FAudioParameter UAudioParameterConversionStatics::IntegerToAudioParameter(FName Name,int32 Integer)
```

AST · строки 191–191

```
191 Возвращает { Name, Integer }
```

<a id="sym-1317147"></a>

## UAudioParameterConversionStatics::StringToAudioParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 193 · function

```
FAudioParameter UAudioParameterConversionStatics::StringToAudioParameter(FName Name,FString String)
```

AST · строки 193–193

```
193 Возвращает { Name, MoveTemp(String) }
```

<a id="sym-1317148"></a>

## UAudioParameterConversionStatics::ObjectToAudioParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 195 · function

```
FAudioParameter UAudioParameterConversionStatics::ObjectToAudioParameter(FName Name,UObject * Object)
```

AST · строки 195–195

```
195 Возвращает { Name, Object }
```

<a id="sym-1317149"></a>

## UAudioParameterConversionStatics::BooleanArrayToAudioParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 197 · function

```
FAudioParameter UAudioParameterConversionStatics::BooleanArrayToAudioParameter(FName Name,TArray<bool> Bools)
```

AST · строки 197–197

```
197 Возвращает { Name, MoveTemp(Bools) }
```

<a id="sym-1317150"></a>

## UAudioParameterConversionStatics::FloatArrayToAudioParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 199 · function

```
FAudioParameter UAudioParameterConversionStatics::FloatArrayToAudioParameter(FName Name,TArray<float> Floats)
```

AST · строки 199–199

```
199 Возвращает { Name, MoveTemp(Floats) }
```

<a id="sym-1317151"></a>

## UAudioParameterConversionStatics::IntegerArrayToAudioParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 201 · function

```
FAudioParameter UAudioParameterConversionStatics::IntegerArrayToAudioParameter(FName Name,TArray<int32> Integers)
```

AST · строки 201–201

```
201 Возвращает { Name, MoveTemp(Integers) }
```

<a id="sym-1317152"></a>

## UAudioParameterConversionStatics::StringArrayToAudioParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 203 · function

```
FAudioParameter UAudioParameterConversionStatics::StringArrayToAudioParameter(FName Name,TArray<FString> Strings)
```

AST · строки 203–203

```
203 Возвращает { Name, MoveTemp(Strings) }
```

<a id="sym-1317153"></a>

## UAudioParameterConversionStatics::ObjectArrayToAudioParameter

Source/Runtime/Engine/Private/Audio/SoundParameterControllerInterface.cpp, строка 205 · function

```
FAudioParameter UAudioParameterConversionStatics::ObjectArrayToAudioParameter(FName Name,TArray<UObject * > Objects)
```

AST · строки 205–205

```
205 Возвращает { Name, MoveTemp(Objects) }
```

<a id="sym-1317154"></a>

## FAudioBusProxy::FAudioBusProxy

Source/Runtime/Engine/Private/AudioBus.cpp, строка 11 · function

```
FAudioBusProxy::FAudioBusProxy(UAudioBus * InAudioBus)
```

AST · строки 11–19

```
13 Если (InAudioBus)
15   Записывает в AudioBusId значение InAudioBus->GetUniqueID()
16   Записывает в NumChannels значение InAudioBus->GetNumChannels()
17   Записывает в TypeHash значение ::GetTypeHash(InAudioBus)
```

<a id="sym-1317155"></a>

## UAudioBus::UAudioBus

Source/Runtime/Engine/Private/AudioBus.cpp, строка 22 · function

```
UAudioBus::UAudioBus(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–25

```
23 Инициализирует — : Super(ObjectInitializer)
24 Пустое тело функции.
```

<a id="sym-1317156"></a>

## UAudioBus::BeginDestroy

Source/Runtime/Engine/Private/AudioBus.cpp, строка 27 · function

```
void UAudioBus::BeginDestroy()
```

AST · строки 27–50

```
29 Вызывает Super::BeginDestroy()
31 Если (!GEngine)
33   Завершает вызов без значения
37 Объявляет — uint32 AudioBusId = GetUniqueID();
39 Объявляет — FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager();
40 Если (AudioDeviceManager)
42   Объявляет — TArray<FAudioDevice*> AudioDevices = AudioDeviceManager->GetAudioDevices();
43   Перебор — for (FAudioDevice* AudioDevice : AudioDevices)
45     Объявляет — UAudioBusSubsystem* AudioBusSubsystem = AudioDevice->GetSubsystem<UAudioBusSubsystem>();
46     Вызывает check(AudioBusSubsystem)
47     Вызывает AudioBusSubsystem->StopAudioBus(Audio::FAudioBusKey(AudioBusId))
```

<a id="sym-1317157"></a>

## UAudioBus::PostEditChangeProperty

Source/Runtime/Engine/Private/AudioBus.cpp, строка 53 · function

```
void UAudioBus::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 53–75

```
55 Если (!PropertyChangedEvent.Property)
57   Завершает вызов без значения
60 Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
61 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAudioBus, AudioBusChannels))
63   Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
65     Вызывает DeviceManager->IterateOverAllDevices([BusId = GetUniqueID(), Name = GetPathName(), NumChannels = AudioBusChannels](Audio::FDeviceId, FAudioDevice* InDevice) { UAudioBusSubsystem* AudioBusSubsystem = InDevice->GetSubsystem<UAudioBusSubsystem>(); check(AudioBusSubsystem); Audio::FAudioBusKey AudioBusKey = Audio::FAudioBusKey(BusId); AudioBusSubsystem->StopAudioBus(AudioBusKey); AudioBusSubsystem->StartAudioBus(AudioBusKey, Name, (int32)NumChannels + 1, false /* bInIsAutomatic */); })
```

<a id="sym-1317158"></a>

## UAudioBus::PostEditChangeProperty::__anon1baab6740102

Source/Runtime/Engine/Private/AudioBus.cpp, строка 66 · function

```
UAudioBus::PostEditChangeProperty::__anon1baab6740102(Audio::FDeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 66–72

```
65 Захват лямбды — [BusId = GetUniqueID(), Name = GetPathName(), NumChannels = AudioBusChannels]
67 Объявляет — UAudioBusSubsystem* AudioBusSubsystem = InDevice->GetSubsystem<UAudioBusSubsystem>();
68 Вызывает check(AudioBusSubsystem)
69 Объявляет — Audio::FAudioBusKey AudioBusKey = Audio::FAudioBusKey(BusId);
70 Вызывает AudioBusSubsystem->StopAudioBus(AudioBusKey)
71 Вызывает AudioBusSubsystem->StartAudioBus(AudioBusKey, Name, (int32)NumChannels + 1, false /* bInIsAutomatic */)
```

<a id="sym-1317159"></a>

## UAudioBus::CreateProxyData

Source/Runtime/Engine/Private/AudioBus.cpp, строка 78 · function

```
TSharedPtr<Audio::IProxyData> UAudioBus::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 78–81

```
80 Возвращает MakeShared<FAudioBusProxy>(this)
```

<a id="sym-1317160"></a>

## FPlatformCompressionUtilities::GetRuntimeCompressionOverridesForCurrentPlatform

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 53 · function

```
const FPlatformRuntimeAudioCompressionOverrides * FPlatformCompressionUtilities::GetRuntimeCompressionOverridesForCurrentPlatform()
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_PLATFORM_COMPRESSION_OVERRIDES && PLATFORM_ANDROID
```

AST · строки 53–61

```
55 Объявляет — static const UAndroidRuntimeSettings* Settings = GetDefault<UAndroidRuntimeSettings>();
56 Если (Settings)
58   Возвращает &(Settings->CompressionOverrides)
60 Возвращает nullptr
```

<a id="sym-1317161"></a>

## FPlatformCompressionUtilities::GetRuntimeCompressionOverridesForCurrentPlatform

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 63 · function

```
const FPlatformRuntimeAudioCompressionOverrides * FPlatformCompressionUtilities::GetRuntimeCompressionOverridesForCurrentPlatform()
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_PLATFORM_COMPRESSION_OVERRIDES && PLATFORM_ANDROID → #elif ENABLE_PLATFORM_COMPRESSION_OVERRIDES && PLATFORM_IOS
```

AST · строки 63–71

```
65 Объявляет — static const UIOSRuntimeSettings* Settings = GetDefault<UIOSRuntimeSettings>();
66 Если (Settings)
68   Возвращает &(Settings->CompressionOverrides)
70 Возвращает nullptr
```

<a id="sym-1317162"></a>

## FPlatformCompressionUtilities::GetRuntimeCompressionOverridesForCurrentPlatform

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 73 · function

```
const FPlatformRuntimeAudioCompressionOverrides * FPlatformCompressionUtilities::GetRuntimeCompressionOverridesForCurrentPlatform()
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_PLATFORM_COMPRESSION_OVERRIDES && PLATFORM_ANDROID → #elif ENABLE_PLATFORM_COMPRESSION_OVERRIDES && PLATFORM_IOS → #elif !ENABLE_PLATFORM_COMPRESSION_OVERRIDES
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 73–76

```
75 Возвращает nullptr
```

<a id="sym-1317163"></a>

## CacheAudioCookOverrides

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 79 · function

```
void CacheAudioCookOverrides(FPlatformAudioCookOverrides & OutOverrides,const TCHAR * InPlatformName=nullptr)
```

AST · строки 79–235

```
81 Вызывает SCOPED_NAMED_EVENT(CacheAudioCookOverrides, FColor::Blue)
84 Объявляет — FString PlatformName = InPlatformName ? FString(InPlatformName) : FString(FPlatformProperties::IniPlatformName());
87 Объявляет — const FDataDrivenPlatformInfo& PlatformInfo = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(PlatformName);
88 Объявляет — const FString& CategoryName = PlatformInfo.TargetSettingsIniSectionName;
91 Если (CategoryName.Len() == 0)
93   Записывает в OutOverrides значение FPlatformAudioCookOverrides()
94   Завершает вызов без значения
97 Объявляет — FConfigFile LocalPlatformEngineIni;
98 Объявляет — const FConfigFile* PlatformFile = FConfigCacheIni::FindOrLoadPlatformConfig(LocalPlatformEngineIni, TEXT("Engine"), *PlatformName);
100 Объявляет — int32 SoundCueQualityIndex = INDEX_NONE;
101 Если (PlatformFile->GetInt(*CategoryName, TEXT("SoundCueCookQualityIndex"), SoundCueQualityIndex))
103   Записывает в OutOverrides.SoundCueCookQualityIndex значение SoundCueQualityIndex
106 Если (bool bInlineFirstAudioChunk = false; PlatformFile->GetBool(*CategoryName, TEXT("bInlineFirstAudioChunk"), bInlineFirstAudioChunk))
108   Записывает в OutOverrides.bInlineFirstAudioChunk значение bInlineFirstAudioChunk
111 Если (float LengthOfFirstAudioChunkInSeconds = 0.f; PlatformFile->GetFloat(*CategoryName, TEXT("LengthOfFirstAudioChunkInSeconds"), LengthOfFirstAudioChunkInSeconds))
113   Записывает в OutOverrides.LengthOfFirstAudioChunkInSecs значение LengthOfFirstAudioChunkInSeconds
118 Объявляет — constexpr int32 DefaultCacheSizeKB = FAudioStreamCachingSettings::DefaultCacheSize;
119 Объявляет — int32 RetrievedCacheSize = DefaultCacheSizeKB;
120 Если (PlatformFile->GetInt(*CategoryName, TEXT("CacheSizeKB"), RetrievedCacheSize))
122   Если (RetrievedCacheSize == 0)
124     Вызывает UE_LOGF(LogConfig, Display, "Audio Stream Cache \"Max Cache Size KB\" set to 0 by config: \"%ls%ls.ini\". Default value of %d KB will be used. You can update Project Settings here: Project Settings->Platforms->%ls->Audio->Cook Overrides->Stream Caching->Max Cache Size (KB)", PlatformFile->Branch ? *PlatformFile->Branch->SourceProjectConfigDir : TEXT(""), *PlatformFile->Name.ToString(), DefaultCacheSizeKB, *PlatformFile->PlatformName)
126     Записывает в RetrievedCacheSize значение DefaultCacheSizeKB
130 Записывает в OutOverrides.StreamCachingSettings.CacheSizeKB значение RetrievedCacheSize
132 Объявляет — int32 RetrievedChunkSizeOverride = INDEX_NONE;
133 Если (PlatformFile->GetInt(*CategoryName, TEXT("MaxChunkSizeOverrideKB"), RetrievedChunkSizeOverride))
135   Записывает в OutOverrides.StreamCachingSettings.MaxChunkSizeOverrideKB значение RetrievedChunkSizeOverride
138 Объявляет — bool bForceLegacyStreamChunking = false;
139 Если (PlatformFile->GetBool(*CategoryName, TEXT("bForceLegacyStreamChunking"), bForceLegacyStreamChunking))
141   Записывает в OutOverrides.StreamCachingSettings.bForceLegacyStreamChunking значение bForceLegacyStreamChunking
144 Объявляет — int32 ZerothChunkSizeForLegacyStreamChunking = 0;
145 Если (PlatformFile->GetInt(*CategoryName, TEXT("ZerothChunkSizeForLegacyStreamChunking"), ZerothChunkSizeForLegacyStreamChunking))
147   Записывает в OutOverrides.StreamCachingSettings.ZerothChunkSizeForLegacyStreamChunkingKB значение ZerothChunkSizeForLegacyStreamChunking
150 Объявляет — bool bResampleForDevice = false;
151 Если (PlatformFile->GetBool(*CategoryName, TEXT("bResampleForDevice"), bResampleForDevice))
153   Записывает в OutOverrides.bResampleForDevice значение bResampleForDevice
156 Объявляет — float CompressionQualityModifier = 0.0f;
157 Если (PlatformFile->GetFloat(*CategoryName, TEXT("CompressionQualityModifier"), CompressionQualityModifier))
159   Записывает в OutOverrides.CompressionQualityModifier значение CompressionQualityModifier
162 Объявляет — float AutoStreamingThreshold = 0.0f;
163 Если (PlatformFile->GetFloat(*CategoryName, TEXT("AutoStreamingThreshold"), AutoStreamingThreshold))
165   Записывает в OutOverrides.AutoStreamingThreshold значение AutoStreamingThreshold
168 Ветка препроцессора — #if 1
170   Объявляет — float RetrievedSampleRate = -1.0f;
172   Если (PlatformFile->GetFloat(*CategoryName, TEXT("MaxSampleRate"), RetrievedSampleRate))
174     Вызывает OutOverrides.PlatformSampleRates.Add(ESoundwaveSampleRateSettings::Max, RetrievedSampleRate)
177   Записывает в RetrievedSampleRate значение -1.0f
179   Если (PlatformFile->GetFloat(*CategoryName, TEXT("HighSampleRate"), RetrievedSampleRate))
181     Вызывает OutOverrides.PlatformSampleRates.Add(ESoundwaveSampleRateSettings::High, RetrievedSampleRate)
185   Записывает в RetrievedSampleRate значение -1.0f
187   Если (PlatformFile->GetFloat(*CategoryName, TEXT("MedSampleRate"), RetrievedSampleRate))
189     Вызывает OutOverrides.PlatformSampleRates.Add(ESoundwaveSampleRateSettings::Medium, RetrievedSampleRate)
192   Записывает в RetrievedSampleRate значение -1.0f
194   Если (PlatformFile->GetFloat(*CategoryName, TEXT("LowSampleRate"), RetrievedSampleRate))
196     Вызывает OutOverrides.PlatformSampleRates.Add(ESoundwaveSampleRateSettings::Low, RetrievedSampleRate)
199   Записывает в RetrievedSampleRate значение -1.0f
201   Если (PlatformFile->GetFloat(*CategoryName, TEXT("MinSampleRate"), RetrievedSampleRate))
203     Вызывает OutOverrides.PlatformSampleRates.Add(ESoundwaveSampleRateSettings::Min, RetrievedSampleRate)
205   Ветка препроцессора — #else
208     Вызывает OutOverrides.PlatformSampleRates.Reset()
210     Объявляет — float RetrievedSampleRate = -1.0f;
212     Вызывает PlatformFile.GetFloat(*CategoryName, TEXT("MaxSampleRate"), RetrievedSampleRate)
213     Вызывает OutOverrides.PlatformSampleRates.Add(ESoundwaveSampleRateSettings::Max, RetrievedSampleRate)
215     Записывает в RetrievedSampleRate значение -1.0f
217     Вызывает PlatformFile.GetFloat(*CategoryName, TEXT("HighSampleRate"), RetrievedSampleRate)
218     Вызывает OutOverrides.PlatformSampleRates.Add(ESoundwaveSampleRateSettings::High, RetrievedSampleRate)
220     Записывает в RetrievedSampleRate значение -1.0f
222     Вызывает PlatformFile.GetFloat(*CategoryName, TEXT("MedSampleRate"), RetrievedSampleRate)
223     Вызывает OutOverrides.PlatformSampleRates.Add(ESoundwaveSampleRateSettings::Medium, RetrievedSampleRate)
225     Записывает в RetrievedSampleRate значение -1.0f
227     Вызывает PlatformFile.GetFloat(*CategoryName, TEXT("LowSampleRate"), RetrievedSampleRate)
228     Вызывает OutOverrides.PlatformSampleRates.Add(ESoundwaveSampleRateSettings::Low, RetrievedSampleRate)
230     Записывает в RetrievedSampleRate значение -1.0f
232     Вызывает PlatformFile.GetFloat(*CategoryName, TEXT("MinSampleRate"), RetrievedSampleRate)
233     Вызывает OutOverrides.PlatformSampleRates.Add(ESoundwaveSampleRateSettings::Min, RetrievedSampleRate)
```

<a id="sym-1317164"></a>

## PlatformSupportsCompressionOverrides

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 238 · function

```
bool PlatformSupportsCompressionOverrides(const FString & PlatformName)
```

AST · строки 238–241

```
240 Возвращает FDataDrivenPlatformInfoRegistry::GetPlatformInfo(PlatformName).TargetSettingsIniSectionName.Len() > 0
```

<a id="sym-1317165"></a>

## GetCookOverridePlatformName

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 243 · function

```
FString GetCookOverridePlatformName(const TCHAR * PlatformName)
```

AST · строки 243–246

```
245 Возвращает PlatformName ? FString(PlatformName) : FString(FPlatformProperties::IniPlatformName())
```

<a id="sym-1317166"></a>

## PlatformSupportsCompressionOverrides

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 248 · function

```
bool PlatformSupportsCompressionOverrides(const TCHAR * PlatformName=nullptr)
```

AST · строки 248–251

```
250 Возвращает PlatformSupportsCompressionOverrides(GetCookOverridePlatformName(PlatformName))
```

<a id="sym-1317167"></a>

## GetCacheableOverridesByPlatform

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 255 · function

```
FPlatformAudioCookOverrides & GetCacheableOverridesByPlatform(const TCHAR * InPlatformName,bool & bNeedsToBeInitialized)
```

Границы Ctags · строки 255–280

```
257 Объявляет — FScopeLock ScopeLock(&CookOverridesCriticalSection);
260 Объявляет — static TMap<FString, FPlatformAudioCookOverrides> OverridesByPlatform;
263 Если (OverridesByPlatform.Num() == 0)
266   Вызывает OverridesByPlatform.Reserve(FDataDrivenPlatformInfoRegistry::GetNumDataDrivenIniFiles())
269 Объявляет — FString PlatformName = GetCookOverridePlatformName(InPlatformName);
271 Объявляет — FPlatformAudioCookOverrides* ExistingOverrides = OverridesByPlatform.Find(PlatformName);
272 Если (ExistingOverrides != nullptr)
274   Записывает в bNeedsToBeInitialized значение false
275   Возвращает *ExistingOverrides
278 Записывает в bNeedsToBeInitialized значение true
279 Возвращает OverridesByPlatform.Add(PlatformName, FPlatformAudioCookOverrides())
```

<a id="sym-1317168"></a>

## FPlatformCompressionUtilities::RecacheCookOverrides

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 282 · function

```
void FPlatformCompressionUtilities::RecacheCookOverrides()
```

AST · строки 282–290

```
284 Если (PlatformSupportsCompressionOverrides())
286   Объявляет — FScopeLock ScopeLock(&CookOverridesCriticalSection);
287   Объявляет — bool bNeedsToBeInitialized;
288   Вызывает CacheAudioCookOverrides(GetCacheableOverridesByPlatform(nullptr, bNeedsToBeInitialized))
```

<a id="sym-1317169"></a>

## FPlatformCompressionUtilities::GetCookOverrides

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 292 · function

```
const FPlatformAudioCookOverrides * FPlatformCompressionUtilities::GetCookOverrides(const TCHAR * PlatformName,bool bForceRecache)
```

AST с фрагментами · строки 292–321

```
294 Объявляет — bool bNeedsToBeInitialized;
295 Объявляет — FPlatformAudioCookOverrides& Overrides = GetCacheableOverridesByPlatform(PlatformName, bNeedsToBeInitialized);
297 Ветка препроцессора — #if WITH_EDITOR
300   Если (GIsEditor && !IsRunningCommandlet())
302     Объявляет — static TSAN_ATOMIC(double) LastCacheTime = 0.0;
303     Объявляет — double CurrentTime = FPlatformTime::Seconds();
304     Объявляет — double TimeSinceLastCache = CurrentTime - LastCacheTime;
306     Если (bForceRecache || TimeSinceLastCache > CookOverrideCachingIntervalCvar)
308       Записывает в bNeedsToBeInitialized значение true
309       Записывает в LastCacheTime значение CurrentTime
314 Если (bNeedsToBeInitialized)
316   Объявляет — FScopeLock ScopeLock(&CookOverridesCriticalSection);
317   Вызывает CacheAudioCookOverrides(Overrides, PlatformName)
320 Возвращает &Overrides
```

<a id="sym-1317170"></a>

## FPlatformCompressionUtilities::GetStreamCachingSettingsForCurrentPlatform

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 323 · function

```
const FAudioStreamCachingSettings & FPlatformCompressionUtilities::GetStreamCachingSettingsForCurrentPlatform()
```

Границы Ctags · строки 323–328

```
325 Объявляет — const FPlatformAudioCookOverrides* Settings = GetCookOverrides();
326 Вызывает checkf(Settings, TEXT("Please only use this function if FPlatformCompressionUtilities::IsCurrentPlatformUsingLoadOnDemand() returns true."))
327 Возвращает Settings->StreamCachingSettings
```

<a id="sym-1317171"></a>

## FPlatformCompressionUtilities::BuildCachedStreamingManagerParams

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 330 · function

```
FCachedAudioStreamingManagerParams FPlatformCompressionUtilities::BuildCachedStreamingManagerParams()
```

AST · строки 330–360

```
332 Объявляет — const FAudioStreamCachingSettings& CacheSettings = GetStreamCachingSettingsForCurrentPlatform();
333 Объявляет — int32 MaxChunkSize = GetMaxChunkSizeForCookOverrides(GetCookOverrides());
335 Объявляет — const int32 MaxChunkSizeOverrideBytes = CacheSettings.MaxChunkSizeOverrideKB * 1024;
336 Если (MaxChunkSizeOverrideBytes > 0)
338   Записывает в MaxChunkSize значение FMath::Min(MaxChunkSizeOverrideBytes, MaxChunkSize)
342 Объявляет — const float MinimumCacheUsage = FMath::Clamp(MinimumCacheUsageCvar, 0.0f, (1.0f - UE_KINDA_SMALL_NUMBER));
343 Объявляет — int32 MinChunkSize = (1.0f - MinimumCacheUsage) * MaxChunkSize;
345 Объявляет — uint64 TempNumElements = ((CacheSettings.CacheSizeKB * 1024) / MinChunkSize) * FMath::Max(ChunkSlotNumScalarCvar, 1.0f);
346 Объявляет — int32 NumElements = FMath::Min(TempNumElements, static_cast<uint64>(TNumericLimits< int32 >::Max()));
348 Объявляет — FCachedAudioStreamingManagerParams Params;
349 Объявляет — FCachedAudioStreamingManagerParams::FCacheDimensions CacheDimensions;
352 Записывает в CacheDimensions.MaxChunkSize значение 256 * 1024
353 Записывает в CacheDimensions.MaxMemoryInBytes значение CacheSettings.CacheSizeKB > 0 ? CacheSettings.CacheSizeKB * 1024 : FAudioStreamCachingSettings::DefaultCacheSize * 1024
354 Записывает в CacheDimensions.NumElements значение FMath::Max(NumElements, 1)
355 Вызывает Params.Caches.Add(CacheDimensions)
359 Возвращает Params
```

<a id="sym-1317172"></a>

## FPlatformCompressionUtilities::GetMaxChunkSizeForCookOverrides

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 362 · function

```
uint32 FPlatformCompressionUtilities::GetMaxChunkSizeForCookOverrides(const FPlatformAudioCookOverrides * InCompressionOverrides)
```

AST · строки 362–382

```
364 Вызывает check(InCompressionOverrides)
369 Объявляет — const int32 MinimumNumChunks = 32;
370 Объявляет — int32 CacheSizeKB = InCompressionOverrides->StreamCachingSettings.CacheSizeKB;
372 Объявляет — const int32 DefaultMaxChunkSizeKB = 256;
373 Объявляет — const int32 MaxChunkSizeOverrideKB = InCompressionOverrides->StreamCachingSettings.MaxChunkSizeOverrideKB;
374 Объявляет — int32 ChunkSizeBasedOnUtilization = 0;
376 Если (CacheSizeKB / DefaultMaxChunkSizeKB < MinimumNumChunks)
378   Записывает в ChunkSizeBasedOnUtilization значение (CacheSizeKB / MinimumNumChunks)
381 Возвращает FMath::Max(FMath::Max(DefaultMaxChunkSizeKB, MaxChunkSizeOverrideKB), ChunkSizeBasedOnUtilization) * 1024
```

<a id="sym-1317173"></a>

## FPlatformCompressionUtilities::GetCompressionDurationForCurrentPlatform

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 384 · function

```
float FPlatformCompressionUtilities::GetCompressionDurationForCurrentPlatform()
```

AST · строки 384–395

```
386 Объявляет — float Threshold = -1.0f;
388 Объявляет — const FPlatformRuntimeAudioCompressionOverrides* Settings = GetRuntimeCompressionOverridesForCurrentPlatform();
389 Если (Settings && Settings->bOverrideCompressionTimes)
391   Записывает в Threshold значение Settings->DurationThreshold
394 Возвращает Threshold
```

<a id="sym-1317174"></a>

## FPlatformCompressionUtilities::GetTargetSampleRateForPlatform

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 397 · function

```
float FPlatformCompressionUtilities::GetTargetSampleRateForPlatform(ESoundwaveSampleRateSettings InSampleRateLevel)
```

AST · строки 397–416

```
399 Объявляет — float SampleRate = -1.0f;
400 Объявляет — const FPlatformAudioCookOverrides* Settings = GetCookOverrides();
401 Если (Settings && Settings->bResampleForDevice)
403   Объявляет — const float* FoundSampleRate = Settings->PlatformSampleRates.Find(InSampleRateLevel);
405   Если (FoundSampleRate)
407     Записывает в SampleRate значение *FoundSampleRate
409   Иначе
411     Вызывает ensureMsgf(false, TEXT("Warning: Could not find a matching sample rate for this platform. Check your project settings."))
415 Возвращает SampleRate
```

<a id="sym-1317175"></a>

## FPlatformCompressionUtilities::GetMaxPreloadedBranchesForCurrentPlatform

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 418 · function

```
int32 FPlatformCompressionUtilities::GetMaxPreloadedBranchesForCurrentPlatform()
```

AST · строки 418–430

```
420 Объявляет — const FPlatformRuntimeAudioCompressionOverrides* Settings = GetRuntimeCompressionOverridesForCurrentPlatform();
422 Если (Settings)
424   Возвращает FMath::Max(Settings->MaxNumRandomBranches, 0)
426 Иначе
428   Возвращает 0
```

<a id="sym-1317176"></a>

## FPlatformCompressionUtilities::GetQualityIndexOverrideForCurrentPlatform

Source/Runtime/Engine/Private/AudioCompressionSettingsUtils.cpp, строка 432 · function

```
int32 FPlatformCompressionUtilities::GetQualityIndexOverrideForCurrentPlatform()
```

AST · строки 432–444

```
434 Объявляет — const FPlatformRuntimeAudioCompressionOverrides* Settings = GetRuntimeCompressionOverridesForCurrentPlatform();
436 Если (Settings)
438   Возвращает Settings->SoundCueQualityIndex
440 Иначе
442   Возвращает INDEX_NONE
```

<a id="sym-1317177"></a>

## Audio::MatchesLogFilter

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 38 · function

```
bool Audio::MatchesLogFilter(const TCHAR * InName)
```

AST · строки 38–42

```
40 Возвращает !ExtraTracingSoundWaveFilterCVar.IsEmpty() // Trivially reject if we have no filter. && FCString::Stristr(InName, *ExtraTracingSoundWaveFilterCVar)
```

<a id="sym-1317178"></a>

## Audio::GetBodyColor

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 185 · function

```
FColor Audio::GetBodyColor()
```

AST · строки 185–188

```
187 Возвращает FColor::White
```

<a id="sym-1317179"></a>

## Audio::GetStatSoundBodyColor

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 190 · function

```
FColor Audio::GetStatSoundBodyColor()
```

AST · строки 190–226

```
192 Если (AudioDebugStatSoundTextColorCVar == TEXT("Red"))
194   Возвращает FColor::Red
196 Если (AudioDebugStatSoundTextColorCVar == TEXT("Orange"))
198   Возвращает FColor::Orange
200 Если (AudioDebugStatSoundTextColorCVar == TEXT("Yellow"))
202   Возвращает FColor::Yellow
204 Если (AudioDebugStatSoundTextColorCVar == TEXT("Green"))
206   Возвращает FColor::Green
208 Если (AudioDebugStatSoundTextColorCVar == TEXT("Blue"))
210   Возвращает FColor::Blue
212 Если (AudioDebugStatSoundTextColorCVar == TEXT("Magenta"))
214   Возвращает FColor::Magenta
216 Если (AudioDebugStatSoundTextColorCVar == TEXT("Purple"))
218   Возвращает FColor::Purple
220 Если (AudioDebugStatSoundTextColorCVar == TEXT("Black"))
222   Возвращает FColor::Black
225 Возвращает FColor::White
```

<a id="sym-1317180"></a>

## Audio::GetWorldAudio

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 241 · function

```
FAudioDevice * Audio::GetWorldAudio(UWorld * World)
```

AST · строки 241–251

```
243 Вызывает check(IsInGameThread())
245 Если (!World)
247   Возвращает nullptr
250 Возвращает World->GetAudioDeviceRaw()
```

<a id="sym-1317181"></a>

## Audio::FAudioStats::FAudioStats

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 330 · function

```
Audio::FAudioStats::FAudioStats()
```

AST · строки 330–335

```
331 Инициализирует — : DisplayFlags(0) , DisplaySort(EDisplaySort::Name) , EnabledStats()
334 Пустое тело функции.
```

<a id="sym-1317182"></a>

## Audio::UpdateDisplaySort

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 338 · function

```
void Audio::UpdateDisplaySort(FAudioStats & InAudioStats)
```

AST · строки 338–368

```
340 Если (AudioDebugSoundSortCVarCVar == TEXT("distance"))
342   Записывает в InAudioStats.DisplaySort значение FAudioStats::EDisplaySort::Distance
344 Иначе
344   Если (AudioDebugSoundSortCVarCVar == TEXT("class"))
346     Записывает в InAudioStats.DisplaySort значение FAudioStats::EDisplaySort::Class
348   Иначе
348     Если (AudioDebugSoundSortCVarCVar == TEXT("name"))
350       Записывает в InAudioStats.DisplaySort значение FAudioStats::EDisplaySort::Name
352     Иначе
352       Если (AudioDebugSoundSortCVarCVar == TEXT("time"))
354         Записывает в InAudioStats.DisplaySort значение FAudioStats::EDisplaySort::PlaybackTime
356       Иначе
356         Если (AudioDebugSoundSortCVarCVar == TEXT("priority"))
358           Записывает в InAudioStats.DisplaySort значение FAudioStats::EDisplaySort::Priority
360         Иначе
360           Если (AudioDebugSoundSortCVarCVar == TEXT("volume"))
362             Записывает в InAudioStats.DisplaySort значение FAudioStats::EDisplaySort::Volume
364           Иначе
364             Если (AudioDebugSoundSortCVarCVar == TEXT("waves"))
366               Записывает в InAudioStats.DisplaySort значение FAudioStats::EDisplaySort::Waves
```

<a id="sym-1317183"></a>

## Audio::FAudioStats_AudioThread::FAudioStats_AudioThread

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 374 · function

```
Audio::FAudioStats_AudioThread::FAudioStats_AudioThread()
```

AST · строки 374–377

```
375 Инициализирует — : RequestedStats()
376 Пустое тело функции.
```

<a id="sym-1317184"></a>

## Audio::HandleDumpActiveSounds

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 383 · function

```
void Audio::HandleDumpActiveSounds(UWorld * World)
```

AST · строки 383–389

```
385 Если (GEngine && GEngine->GetAudioDeviceManager())
387   Вызывает GEngine->GetAudioDeviceManager()->GetDebugger().DumpActiveSounds()
```

<a id="sym-1317185"></a>

## Audio::HandleClearMutesAndSolos

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 391 · function

```
void Audio::HandleClearMutesAndSolos(UWorld * World)
```

AST · строки 391–397

```
393 Если (GEngine && GEngine->GetAudioDeviceManager())
395   Вызывает GEngine->GetAudioDeviceManager()->GetDebugger().ClearMutesAndSolos()
```

<a id="sym-1317186"></a>

## Audio::PlayDebugSound

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 400 · function

```
void Audio::PlayDebugSound(const TCHAR * Cmd,FAudioDevice & InAudioDevice,UWorld & InWorld,TUniqueFunction<void (SoundType &)> InInitFunction)
```

AST · строки 400–487

```
402 Объявляет — UAudioComponent* TestComp = InAudioDevice.GetTestComponent(&InWorld);
403 Если (!TestComp)
405   Завершает вызов без значения
408 Объявляет — bool bAssetPathSet = false;
409 Объявляет — FString AssetPath;
410 Если (FParse::Value(Cmd, TEXT("Name"), AssetPath))
412   Если (const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>())
414     Объявляет — const FName SoundName(*AssetPath);
415     Перебор — for (const FSoundDebugEntry& DebugSound : AudioSettings->DebugSounds)
417       Объявляет — const FSoftObjectPath& ObjectPath = DebugSound.Sound;
418       Если (DebugSound.DebugName == SoundName && ObjectPath.IsValid())
420         Записывает в AssetPath значение ObjectPath.ToString()
421         Записывает в bAssetPathSet значение true
422         Выходит из ближайшего цикла или switch — break;
428 Если (!bAssetPathSet)
430   Записывает в bAssetPathSet значение FParse::Value(Cmd, TEXT("Path"), AssetPath)
433 Если (!bAssetPathSet)
435   Объявляет — TArray<FString> Tokens;
436   Объявляет — FString CmdStr = Cmd;
437   Вызывает CmdStr.ParseIntoArray(Tokens, TEXT(" "))
438   Если (!Tokens.Num())
440     Завершает вызов без значения
443   Записывает в AssetPath значение Tokens[0]
447 Объявляет — SoundType* SoundObject = LoadObject<SoundType>(nullptr, *AssetPath, nullptr, LOAD_None, nullptr);
448 Если (!SoundObject)
450   Завершает вызов без значения
453 Вызывает TestComp->Stop()
454 Записывает в TestComp->Sound значение SoundObject
455 Записывает в TestComp->bAutoDestroy значение true
457 Объявляет — float Radius = 1.0f;
458 Объявляет — float Azimuth = 0.0f;
459 Объявляет — float Elevation = 0.0f;
460 Обновляет TestComp->bAllowSpatialization операцией |= с FParse::Value(Cmd, TEXT("Radius"), Radius)
461 Обновляет TestComp->bAllowSpatialization операцией |= с FParse::Value(Cmd, TEXT("Azimuth"), Azimuth)
462 Обновляет TestComp->bAllowSpatialization операцией |= с FParse::Value(Cmd, TEXT("Elevation"), Elevation)
463 Если (TestComp->bAllowSpatialization)
465   Записывает в TestComp->bAllowSpatialization значение true
466   Объявляет — FTransform TestTransform;
467   Вызывает InAudioDevice.GetListenerTransform(0, TestTransform)
469   Объявляет — static const float AziOffset = 90.0f;
470   Объявляет — static const float ElevOffset = 90.0f;
472   Объявляет — const FVector EulerAngles = TestTransform.GetRotation().Euler();
473   Записывает в Azimuth значение FMath::DegreesToRadians(-1.0f * (EulerAngles.Z + Azimuth + AziOffset))
474   Записывает в Elevation значение FMath::DegreesToRadians(Elevation + EulerAngles.Y - ElevOffset)
476   Объявляет — const float X = Radius * FMath::Sin(Elevation) * FMath::Sin(Azimuth);
477   Объявляет — const float Y = Radius * FMath::Sin(Elevation) * FMath::Cos(Azimuth);
478   Объявляет — const float Z = Radius * FMath::Cos(Elevation);
480   Объявляет — const FVector Translation(X, Y, Z);
481   Вызывает TestTransform.AddToTranslation(Translation)
482   Вызывает TestComp->SetComponentToWorld(TestTransform)
485 Вызывает InInitFunction(*SoundObject)
486 Вызывает TestComp->Play()
```

<a id="sym-1317187"></a>

## Audio::HandlePlayDebugSoundCue

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 489 · function

```
void Audio::HandlePlayDebugSoundCue(const TArray<FString> & InArgs,UWorld * World)
```

AST · строки 489–536

```
491 Если (!World)
493   Завершает вызов без значения
496 Объявляет — auto PlayDebugSoundCue = [](const TCHAR * InCmd, FAudioDevice & InAudioDevice, UWorld & InWorld) { bool bSetLooping = false; PlayDebugSound<USoundCue>(InCmd, InAudioDevice, InWorld, [InCmd](USoundCue& InCue) { TArray<USoundNodeWavePlayer*> WavePlayers; InCue.RecursiveFindNode<USoundNodeWavePlayer>(InCue.FirstNode, WavePlayers); for (int32 i = 0; i < WavePlayers.Num(); ++i) { if (USoundWave* SoundWave = WavePlayers[i]->GetSoundWave()) { FAudioDebugger::LogSubtitle(InCmd, *SoundWave); } } }); };
514 Объявляет — FString Cmd = FString::Join(InArgs, TEXT(" "));
516 Если (FParse::Param(*Cmd, TEXT("AllViews")))
518   Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
520     Вызывает DeviceManager->IterateOverAllDevices([PlayDebugSoundCue, Cmd, World](Audio::FDeviceId, FAudioDevice* AudioDevice) { if (AudioDevice) { PlayDebugSoundCue(*Cmd, *AudioDevice, *World); } })
529 Иначе
531   Если (FAudioDevice* AudioDevice = World->GetAudioDeviceRaw())
533     Вызывает PlayDebugSoundCue(*Cmd, *AudioDevice, *World)
```

<a id="sym-1317188"></a>

## Audio::HandlePlayDebugSoundCue::__anon5f31fbd10102

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 497 · function

```
Audio::HandlePlayDebugSoundCue::__anon5f31fbd10102(const TCHAR * InCmd, FAudioDevice & InAudioDevice, UWorld & InWorld)
```

Лямбда AST · строки 497–512

```
496 Захват лямбды — []
498 Объявляет — bool bSetLooping = false;
499 Вызывает PlayDebugSound<USoundCue>(InCmd, InAudioDevice, InWorld, [InCmd](USoundCue& InCue) { TArray<USoundNodeWavePlayer*> WavePlayers; InCue.RecursiveFindNode<USoundNodeWavePlayer>(InCue.FirstNode, WavePlayers); for (int32 i = 0; i < WavePlayers.Num(); ++i) { if (USoundWave* SoundWave = WavePlayers[i]->GetSoundWave()) { FAudioDebugger::LogSubtitle(InCmd, *SoundWave); } } })
```

<a id="sym-1317189"></a>

## Audio::HandlePlayDebugSoundCue::__anon5f31fbd10102::__anon5f31fbd10202

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 500 · function

```
Audio::HandlePlayDebugSoundCue::__anon5f31fbd10102::__anon5f31fbd10202(USoundCue& InCue)
```

Лямбда AST · строки 500–511

```
499 Захват лямбды — [InCmd]
501 Объявляет — TArray<USoundNodeWavePlayer*> WavePlayers;
502 Вызывает InCue.RecursiveFindNode<USoundNodeWavePlayer>(InCue.FirstNode, WavePlayers)
504 Цикл — for (int32 i = 0; i < WavePlayers.Num(); ++i)
506   Если (USoundWave* SoundWave = WavePlayers[i]->GetSoundWave())
508     Вызывает FAudioDebugger::LogSubtitle(InCmd, *SoundWave)
```

<a id="sym-1317190"></a>

## Audio::HandlePlayDebugSoundCue::__anon5f31fbd10302

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 521 · function

```
Audio::HandlePlayDebugSoundCue::__anon5f31fbd10302(Audio::FDeviceId, FAudioDevice* AudioDevice)
```

Лямбда AST · строки 521–526

```
520 Захват лямбды — [PlayDebugSoundCue, Cmd, World]
522 Если (AudioDevice)
524   Вызывает PlayDebugSoundCue(*Cmd, *AudioDevice, *World)
```

<a id="sym-1317191"></a>

## Audio::HandlePlayDebugSoundWave

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 538 · function

```
void Audio::HandlePlayDebugSoundWave(const TArray<FString> & InArgs,UWorld * World)
```

AST · строки 538–575

```
540 Если (!World)
542   Завершает вызов без значения
545 Объявляет — FString Cmd = FString::Join(InArgs, TEXT(" "));
547 Объявляет — auto PlayDebugSoundWave = [](const TCHAR * InCmd, FAudioDevice & InAudioDevice, UWorld & InWorld) { PlayDebugSound<USoundWave>(InCmd, InAudioDevice, InWorld, [InCmd](USoundWave& InSoundWave) { FAudioDebugger::LogSubtitle(InCmd, InSoundWave); }); };
555 Если (FParse::Param(*Cmd, TEXT("AllViews")))
557   Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
559     Вызывает DeviceManager->IterateOverAllDevices([PlayDebugSoundWave, Cmd, World](Audio::FDeviceId, FAudioDevice* AudioDevice) { if (AudioDevice) { PlayDebugSoundWave(*Cmd, *AudioDevice, *World); } })
568 Иначе
568   Если (World)
570     Если (FAudioDevice* AudioDevice = World->GetAudioDeviceRaw())
572       Вызывает PlayDebugSoundWave(*Cmd, *AudioDevice, *World)
```

<a id="sym-1317192"></a>

## Audio::HandlePlayDebugSoundWave::__anon5f31fbd10402

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 548 · function

```
Audio::HandlePlayDebugSoundWave::__anon5f31fbd10402(const TCHAR * InCmd, FAudioDevice & InAudioDevice, UWorld & InWorld)
```

Лямбда AST · строки 548–553

```
547 Захват лямбды — []
549 Вызывает PlayDebugSound<USoundWave>(InCmd, InAudioDevice, InWorld, [InCmd](USoundWave& InSoundWave) { FAudioDebugger::LogSubtitle(InCmd, InSoundWave); })
```

<a id="sym-1317193"></a>

## Audio::HandlePlayDebugSoundWave::__anon5f31fbd10402::__anon5f31fbd10502

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 550 · function

```
Audio::HandlePlayDebugSoundWave::__anon5f31fbd10402::__anon5f31fbd10502(USoundWave& InSoundWave)
```

Лямбда AST · строки 550–552

```
549 Захват лямбды — [InCmd]
551 Вызывает FAudioDebugger::LogSubtitle(InCmd, InSoundWave)
```

<a id="sym-1317194"></a>

## Audio::HandlePlayDebugSoundWave::__anon5f31fbd10602

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 560 · function

```
Audio::HandlePlayDebugSoundWave::__anon5f31fbd10602(Audio::FDeviceId, FAudioDevice* AudioDevice)
```

Лямбда AST · строки 560–565

```
559 Захват лямбды — [PlayDebugSoundWave, Cmd, World]
561 Если (AudioDevice)
563   Вызывает PlayDebugSoundWave(*Cmd, *AudioDevice, *World)
```

<a id="sym-1317195"></a>

## Audio::HandleStopDebugSound

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 577 · function

```
void Audio::HandleStopDebugSound(const TArray<FString> & InArgs,UWorld * InWorld)
```

AST · строки 577–606

```
579 Если (!InWorld)
581   Завершает вызов без значения
584 Объявляет — FString Cmd = FString::Join(InArgs, TEXT(" "));
586 Если (FParse::Param(*Cmd, TEXT("AllViews")))
588   Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
590     Вызывает DeviceManager->IterateOverAllDevices([InWorld](Audio::FDeviceId, FAudioDevice* AudioDevice) { if (AudioDevice) { AudioDevice->StopTestComponent(); } })
599 Иначе
599   Если (InWorld)
601     Если (FAudioDevice* AudioDevice = InWorld->GetAudioDeviceRaw())
603       Вызывает AudioDevice->StopTestComponent()
```

<a id="sym-1317196"></a>

## Audio::HandleStopDebugSound::__anon5f31fbd10702

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 591 · function

```
Audio::HandleStopDebugSound::__anon5f31fbd10702(Audio::FDeviceId, FAudioDevice* AudioDevice)
```

Лямбда AST · строки 591–596

```
590 Захват лямбды — [InWorld]
592 Если (AudioDevice)
594   Вызывает AudioDevice->StopTestComponent()
```

<a id="sym-1317197"></a>

## Audio::DebugSoundObject

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 608 · function

```
void Audio::DebugSoundObject(const TArray<FString> & Args,UWorld * InWorld,const FName InStatToEnable,bool & bAllEnabled)
```

AST · строки 608–628

```
610 Если (Args.Num() > 0)
612   Объявляет — bool bAllViews = false;
613   Цикл — for (int32 i = 1; i < Args.Num(); ++i)
615     Обновляет bAllViews операцией |= с Args[i] == TEXT("-AllViews")
618   Объявляет — bool bEnablementRequest = Args[0].ToBool();
619   Записывает в bAllEnabled значение bAllViews ? bEnablementRequest : false
621   Объявляет — TSet<FName> Stats;
622   Вызывает Stats.Add(InStatToEnable)
624   Операция — bEnablementRequest ? Audio::FAudioDebugger::SetStats(Stats, bAllViews ? nullptr : InWorld) : Audio::FAudioDebugger::ClearStats(InStatToEnable, bAllViews ? nullptr : InWorld)
```

<a id="sym-1317198"></a>

## Audio::DebugShouldRenderStat

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 630 · function

```
bool Audio::DebugShouldRenderStat(UWorld * World,FCanvas * Canvas,bool bEnablementBool,const FName InAudioStat,FAudioDevice ** OutAudioDevice)
```

AST · строки 630–658

```
632 Если (!Canvas || !World)
634   Возвращает false
637 Записывает в *OutAudioDevice значение World->GetAudioDeviceRaw()
638 Если (!*OutAudioDevice)
640   Возвращает false
643 Если (bEnablementBool)
645   Возвращает true
648 Если (!bEnablementBool)
650   Объявляет — FAudioStats* AudioStats = AudioDeviceStats.Find((*OutAudioDevice)->DeviceID);
651   Если (!AudioStats || !(AudioStats->EnabledStats.Contains(InAudioStat)) )
653     Возвращает false
657 Возвращает true
```

<a id="sym-1317199"></a>

## Audio::FindSubmixByName

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 660 · function

```
TObjectPtr<USoundSubmix> Audio::FindSubmixByName(const FName InSubmixName)
```

AST · строки 660–672

```
662 Цикл — for (TObjectIterator<USoundSubmix> It; It; ++It)
664   Объявляет — const TObjectPtr<USoundSubmix> Submix = *It;
665   Если (Submix && Submix->GetFName() == InSubmixName)
667     Возвращает Submix
671 Возвращает nullptr
```

<a id="sym-1317200"></a>

## __anon5f31fbd10802

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 725 · function

```
__anon5f31fbd10802(const TArray<FString>& Args, UWorld* InWorld)
```

Лямбда AST · строки 725–727

```
724 Захват лямбды — []
726 Вызывает Audio::DebugSoundObject(Args, InWorld, Audio::DebugStatNames::SoundCues, Audio::bDebugCuesForAllViewsEnabled)
```

<a id="sym-1317201"></a>

## __anon5f31fbd10902

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 737 · function

```
__anon5f31fbd10902(const TArray<FString>& Args, UWorld* InWorld)
```

Лямбда AST · строки 737–739

```
736 Захват лямбды — []
738 Вызывает Audio::DebugSoundObject(Args, InWorld, Audio::DebugStatNames::Sounds, Audio::bDebugSoundsForAllViewsEnabled)
```

<a id="sym-1317202"></a>

## __anon5f31fbd10a02

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 748 · function

```
__anon5f31fbd10a02(const TArray<FString>& Args, UWorld* InWorld)
```

Лямбда AST · строки 748–762

```
747 Захват лямбды — []
749 Если (Args.Num() <= 0)
751   Завершает вызов без значения
754 Записывает в bAttenuationVisualizeEnabledCVar значение Args[0].ToBool()
758 Если (bAttenuationVisualizeEnabledCVar)
760   Вызывает Audio::DebugSoundObject(Args, InWorld, Audio::DebugStatNames::Sounds, Audio::bDebugSoundsForAllViewsEnabled)
```

<a id="sym-1317203"></a>

## __anon5f31fbd10b02

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 772 · function

```
__anon5f31fbd10b02(const TArray<FString>& Args, UWorld* InWorld)
```

Лямбда AST · строки 772–774

```
771 Захват лямбды — []
773 Вызывает Audio::DebugSoundObject(Args, InWorld, Audio::DebugStatNames::SoundWaves, Audio::bDebugWavesForAllViewsEnabled)
```

<a id="sym-1317204"></a>

## __anon5f31fbd10c02

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 784 · function

```
__anon5f31fbd10c02(const TArray<FString>& Args, UWorld* InWorld)
```

Лямбда AST · строки 784–786

```
783 Захват лямбды — []
785 Вызывает Audio::DebugSoundObject(Args, InWorld, Audio::DebugStatNames::SoundMixes, Audio::bDebugMixesForAllViewsEnabled)
```

<a id="sym-1317205"></a>

## __anon5f31fbd10d02

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 796 · function

```
__anon5f31fbd10d02(const TArray<FString>& Args, UWorld* InWorld)
```

Лямбда AST · строки 796–798

```
795 Захват лямбды — []
797 Вызывает Audio::DebugSoundObject(Args, InWorld, Audio::DebugStatNames::SoundReverb, Audio::bDebugReverbForAllViewsEnabled)
```

<a id="sym-1317206"></a>

## __anon5f31fbd10e02

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 808 · function

```
__anon5f31fbd10e02(const TArray<FString>& Args, UWorld* InWorld)
```

Лямбда AST · строки 808–810

```
807 Захват лямбды — []
809 Вызывает Audio::DebugSoundObject(Args, InWorld, Audio::DebugStatNames::SoundModulation, Audio::bDebugModulationForAllViewsEnabled)
```

<a id="sym-1317207"></a>

## __anon5f31fbd10f02

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 820 · function

```
__anon5f31fbd10f02(const TArray<FString>& Args, UWorld* InWorld)
```

Лямбда AST · строки 820–822

```
819 Захват лямбды — []
821 Вызывает Audio::DebugSoundObject(Args, InWorld, Audio::DebugStatNames::AudioStreaming, Audio::bDebugStreamingForAllViewsEnabled)
```

<a id="sym-1317208"></a>

## Audio::FAudioDebugger::FAudioDebugger

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 828 · function

```
Audio::FAudioDebugger::FAudioDebugger()
```

AST · строки 828–872

```
829 Инициализирует — : bVisualize3dDebug(0)
831 Записывает в WorldRegisteredWithDeviceHandle значение FAudioDeviceWorldDelegates::OnWorldRegisteredToAudioDevice.AddLambda([this](const UWorld* InWorld, FDeviceId InDeviceId) { TSet<FName> StatsToSet; if (bDebugSoundsForAllViewsEnabled) { StatsToSet.Add(DebugStatNames::Sounds); } if (bDebugCuesForAllViewsEnabled) { StatsToSet.Add(DebugStatNames::SoundCues); } if (bDebugWavesForAllViewsEnabled) { StatsToSet.Add(DebugStatNames::SoundWaves); } if (bDebugModulationForAllViewsEnabled) { StatsToSet.Add(DebugStatNames::SoundModulation); } if (bDebugMixesForAllViewsEnabled) { StatsToSet.Add(DebugStatNames::SoundMixes); } if (bDebugReverbForAllViewsEnabled) { StatsToSet.Add(DebugStatNames::SoundReverb); } if (bDebugStreamingForAllViewsEnabled) { StatsToSet.Add(DebugStatNames::AudioStreaming); } SetStats(InDeviceId, StatsToSet); })
```

<a id="sym-1317209"></a>

## Audio::FAudioDebugger::FAudioDebugger::__anon5f31fbd11002

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 832 · function

```
Audio::FAudioDebugger::FAudioDebugger::__anon5f31fbd11002(const UWorld* InWorld, FDeviceId InDeviceId)
```

Лямбда AST · строки 832–871

```
831 Захват лямбды — [this]
833 Объявляет — TSet<FName> StatsToSet;
835 Если (bDebugSoundsForAllViewsEnabled)
837   Вызывает StatsToSet.Add(DebugStatNames::Sounds)
840 Если (bDebugCuesForAllViewsEnabled)
842   Вызывает StatsToSet.Add(DebugStatNames::SoundCues)
845 Если (bDebugWavesForAllViewsEnabled)
847   Вызывает StatsToSet.Add(DebugStatNames::SoundWaves)
850 Если (bDebugModulationForAllViewsEnabled)
852   Вызывает StatsToSet.Add(DebugStatNames::SoundModulation)
855 Если (bDebugMixesForAllViewsEnabled)
857   Вызывает StatsToSet.Add(DebugStatNames::SoundMixes)
860 Если (bDebugReverbForAllViewsEnabled)
862   Вызывает StatsToSet.Add(DebugStatNames::SoundReverb)
865 Если (bDebugStreamingForAllViewsEnabled)
867   Вызывает StatsToSet.Add(DebugStatNames::AudioStreaming)
870 Вызывает SetStats(InDeviceId, StatsToSet)
```

<a id="sym-1317210"></a>

## Audio::FAudioDebugger::IsVisualizeDebug3dEnabled

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 874 · function

```
bool Audio::FAudioDebugger::IsVisualizeDebug3dEnabled() const
```

AST · строки 874–877

```
876 Возвращает bVisualize3dDebug
```

<a id="sym-1317211"></a>

## Audio::FAudioDebugger::ToggleVisualizeDebug3dEnabled

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 879 · function

```
void Audio::FAudioDebugger::ToggleVisualizeDebug3dEnabled()
```

AST · строки 879–882

```
881 Записывает в bVisualize3dDebug значение !bVisualize3dDebug
```

<a id="sym-1317212"></a>

## Audio::FAudioDebugger::IsVirtualLoopVisualizeEnabled

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 884 · function

```
bool Audio::FAudioDebugger::IsVirtualLoopVisualizeEnabled()
```

AST · строки 884–887

```
886 Возвращает static_cast<bool>(VirtualLoopsVisualizeEnabledCVar)
```

<a id="sym-1317213"></a>

## Audio::FAudioDebugger::OnBeginPIE

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 890 · function

```
void Audio::FAudioDebugger::OnBeginPIE()
```

AST · строки 890–897

```
892 Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
893 Если (DeviceManager)
895   Вызывает DeviceManager->GetDebugger().ClearMutesAndSolos()
```

<a id="sym-1317214"></a>

## Audio::FAudioDebugger::OnEndPIE

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 899 · function

```
void Audio::FAudioDebugger::OnEndPIE()
```

AST · строки 899–906

```
901 Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
902 Если (DeviceManager)
904   Вызывает DeviceManager->GetDebugger().ClearMutesAndSolos()
```

<a id="sym-1317215"></a>

## Audio::FAudioDebugger::QuerySoloMuteSoundClass

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 909 · function

```
void Audio::FAudioDebugger::QuerySoloMuteSoundClass(const FString & Name,bool & bOutIsSoloed,bool & bOutIsMuted,FString & OutReason) const
```

Передаёт управление GetDebugSoloMuteStateX с аргументами Name, DebugNames.SoloSoundClass, DebugNames.MuteSoundClass, bOutIsSoloed, bOutIsMuted, OutReason. Сам вызов записан как отдельная инструкция.

AST · строки 909–912

```
911 Вызывает GetDebugSoloMuteStateX(Name, DebugNames.SoloSoundClass, DebugNames.MuteSoundClass, bOutIsSoloed, bOutIsMuted, OutReason)
```

<a id="sym-1317216"></a>

## Audio::FAudioDebugger::QuerySoloMuteSoundWave

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 914 · function

```
void Audio::FAudioDebugger::QuerySoloMuteSoundWave(const FString & Name,bool & bOutIsSoloed,bool & bOutIsMuted,FString & OutReason) const
```

Передаёт управление GetDebugSoloMuteStateX с аргументами Name, DebugNames.SoloSoundWave, DebugNames.MuteSoundWave, bOutIsSoloed, bOutIsMuted, OutReason. Сам вызов записан как отдельная инструкция.

AST · строки 914–917

```
916 Вызывает GetDebugSoloMuteStateX(Name, DebugNames.SoloSoundWave, DebugNames.MuteSoundWave, bOutIsSoloed, bOutIsMuted, OutReason)
```

<a id="sym-1317217"></a>

## Audio::FAudioDebugger::QuerySoloMuteSoundCue

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 919 · function

```
void Audio::FAudioDebugger::QuerySoloMuteSoundCue(const FString & Name,bool & bOutIsSoloed,bool & bOutIsMuted,FString & OutReason) const
```

Передаёт управление GetDebugSoloMuteStateX с аргументами Name, DebugNames.SoloSoundCue, DebugNames.MuteSoundCue, bOutIsSoloed, bOutIsMuted, OutReason. Сам вызов записан как отдельная инструкция.

AST · строки 919–922

```
921 Вызывает GetDebugSoloMuteStateX(Name, DebugNames.SoloSoundCue, DebugNames.MuteSoundCue, bOutIsSoloed, bOutIsMuted, OutReason)
```

<a id="sym-1317218"></a>

## Audio::FAudioDebugger::QuerySoloMuteSubmix

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 924 · function

```
void Audio::FAudioDebugger::QuerySoloMuteSubmix(const FString & Name,bool & bOutIsSoloed,bool & bOutIsMuted,FString & OutReason) const
```

Передаёт управление GetDebugSoloMuteStateX с аргументами Name, DebugNames.SoloSubmix, DebugNames.MuteSubmix, bOutIsSoloed, bOutIsMuted, OutReason. Сам вызов записан как отдельная инструкция.

AST · строки 924–927

```
926 Вызывает GetDebugSoloMuteStateX(Name, DebugNames.SoloSubmix, DebugNames.MuteSubmix, bOutIsSoloed, bOutIsMuted, OutReason)
```

<a id="sym-1317219"></a>

## Audio::FAudioDebugger::SetNameArray

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 929 · function

```
void Audio::FAudioDebugger::SetNameArray(FName InName,TArray<FName> & InNameArray,bool bOnOff)
```

AST · строки 929–942

```
931 Вызывает ExecuteCmdOnAudioThread([InName, &InNameArray, bOnOff] { if (bOnOff) { InNameArray.AddUnique(InName); } else { InNameArray.Remove(InName); } })
```

<a id="sym-1317220"></a>

## Audio::FAudioDebugger::SetNameArray::__anon5f31fbd11102

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 932 · function

```
Audio::FAudioDebugger::SetNameArray::__anon5f31fbd11102
```

Лямбда AST · строки 932–941

```
931 Захват лямбды — [InName, &InNameArray, bOnOff]
933 Если (bOnOff)
935   Вызывает InNameArray.AddUnique(InName)
937 Иначе
939   Вызывает InNameArray.Remove(InName)
```

<a id="sym-1317221"></a>

## Audio::FAudioDebugger::ToggleNameArray

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 944 · function

```
void Audio::FAudioDebugger::ToggleNameArray(FName InName,TArray<FName> & InNameArray,bool bExclusive)
```

AST · строки 944–977

```
946 Вызывает ExecuteCmdOnAudioThread([InName, &InNameArray, bExclusive] { // On already? int32 IndexOf = InNameArray.IndexOfByKey(InName); if (IndexOf != INDEX_NONE) { if (bExclusive) { // Turn off everything if we are exclusive. InNameArray.Empty(); } else { InNameArray.RemoveAtSwap(IndexOf); } } else // Add it. { // If we are exclusive, turn off everything else first. if (bExclusive) { InNameArray.Empty(); } // Allow for NAME_None to act as a clear if (InName != NAME_None) { InNameArray.Add(InName); } } })
```

<a id="sym-1317222"></a>

## Audio::FAudioDebugger::ToggleNameArray::__anon5f31fbd11202

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 947 · function

```
Audio::FAudioDebugger::ToggleNameArray::__anon5f31fbd11202
```

Лямбда AST · строки 947–976

```
946 Захват лямбды — [InName, &InNameArray, bExclusive]
949 Объявляет — int32 IndexOf = InNameArray.IndexOfByKey(InName);
950 Если (IndexOf != INDEX_NONE)
952   Если (bExclusive)
955     Вызывает InNameArray.Empty()
957   Иначе
959     Вызывает InNameArray.RemoveAtSwap(IndexOf)
962 Иначе
965   Если (bExclusive)
967     Вызывает InNameArray.Empty()
971   Если (InName != NAME_None)
973     Вызывает InNameArray.Add(InName)
```

<a id="sym-1317223"></a>

## Audio::FAudioDebugger::SetAudioMixerDebugSound

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 979 · function

```
void Audio::FAudioDebugger::SetAudioMixerDebugSound(const TCHAR * SoundName)
```

AST · строки 979–982

```
981 Вызывает ExecuteCmdOnAudioThread([Name = FString(SoundName), this]{ DebugNames.DebugAudioMixerSoundName = Name; })
```

<a id="sym-1317224"></a>

## Audio::FAudioDebugger::SetAudioMixerDebugSound::__anon5f31fbd11302

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 981 · function

```
Audio::FAudioDebugger::SetAudioMixerDebugSound::__anon5f31fbd11302
```

Лямбда AST · строки 981–981

```
981 Захват лямбды — [Name = FString(SoundName), this]
981 Записывает в DebugNames.DebugAudioMixerSoundName значение Name
```

<a id="sym-1317225"></a>

## Audio::FAudioDebugger::SetAudioDebugSound

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 984 · function

```
void Audio::FAudioDebugger::SetAudioDebugSound(const TCHAR * SoundName)
```

AST · строки 984–990

```
986 Вызывает ExecuteCmdOnAudioThread([Name = FString(SoundName), this]{ DebugNames.DebugSoundName = Name; DebugNames.bDebugSoundName = DebugNames.DebugSoundName != TEXT(""); })
```

<a id="sym-1317226"></a>

## Audio::FAudioDebugger::SetAudioDebugSound::__anon5f31fbd11402

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 986 · function

```
Audio::FAudioDebugger::SetAudioDebugSound::__anon5f31fbd11402
```

Лямбда AST · строки 986–989

```
986 Захват лямбды — [Name = FString(SoundName), this]
987 Записывает в DebugNames.DebugSoundName значение Name
988 Записывает в DebugNames.bDebugSoundName значение DebugNames.DebugSoundName != TEXT("")
```

<a id="sym-1317227"></a>

## Audio::FAudioDebugger::GetAudioMixerDebugSoundName

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 992 · function

```
const FString & Audio::FAudioDebugger::GetAudioMixerDebugSoundName() const
```

Границы Ctags · строки 992–996

```
994 Вызывает check(IsInAudioThread())
995 Возвращает DebugNames.DebugAudioMixerSoundName
```

<a id="sym-1317228"></a>

## Audio::FAudioDebugger::GetAudioDebugSound

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 998 · function

```
bool Audio::FAudioDebugger::GetAudioDebugSound(FString & OutDebugSound)
```

AST · строки 998–1007

```
1000 Вызывает check(IsInAudioThread())
1001 Если (DebugNames.bDebugSoundName)
1003   Записывает в OutDebugSound значение DebugNames.DebugSoundName
1004   Возвращает true
1006 Возвращает false
```

<a id="sym-1317229"></a>

## Audio::FAudioDebugger::ExecuteCmdOnAudioThread

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1009 · function

```
void Audio::FAudioDebugger::ExecuteCmdOnAudioThread(TFunction<void ()> Cmd)
```

AST · строки 1009–1020

```
1012 Если (!IsInAudioThread())
1014   Вызывает FAudioThread::RunCommandOnAudioThread(Cmd)
1015   Завершает вызов без значения
1019 Вызывает Cmd()
```

<a id="sym-1317230"></a>

## Audio::FAudioDebugger::GetDebugSoloMuteStateX

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1022 · function

```
void Audio::FAudioDebugger::GetDebugSoloMuteStateX(const FString & Name,const TArray<FName> & Solos,const TArray<FName> & Mutes,bool & bOutIsSoloed,bool & bOutIsMuted,FString & OutReason) const
```

AST · строки 1022–1061

```
1030 Вызывает check(IsInAudioThread())
1032 Объявляет — const FString PlainNameString = FName(Name).GetPlainNameString();
1035 Объявляет — auto MatchesPartOfName = [&Name, &PlainNameString](FName i) -> bool { return Name.Contains(i.ToString()) || (PlainNameString == i.GetPlainNameString()); };
1041 Если (Solos.Num() > 0)
1043   Если (Solos.ContainsByPredicate(MatchesPartOfName))
1045     Записывает в bOutIsSoloed значение true
1046     Записывает в OutReason значение FString::Printf(TEXT("Sound is soloed explicitly."))
1048   Иначе
1051     Записывает в bOutIsMuted значение true
1052     Записывает в OutReason значение FString::Printf(TEXT("Sound is muted due to [%s] being soloed"), *Solos[0].ToString() )
1056 Иначе
1056   Если (Mutes.ContainsByPredicate(MatchesPartOfName))
1058     Записывает в bOutIsMuted значение true
1059     Записывает в OutReason значение FString::Printf(TEXT("Sound is explicitly muted"))
```

<a id="sym-1317231"></a>

## Audio::FAudioDebugger::GetDebugSoloMuteStateX::__anon5f31fbd11502

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1036 · function

```
bool Audio::FAudioDebugger::GetDebugSoloMuteStateX::__anon5f31fbd11502(FName i)
```

Лямбда AST · строки 1036–1038

```
1035 Захват лямбды — [&Name, &PlainNameString]
1037 Возвращает Name.Contains(i.ToString()) || (PlainNameString == i.GetPlainNameString())
```

<a id="sym-1317232"></a>

## Audio::FAudioDebugger::DrawDebugInfo

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1063 · function

```
void Audio::FAudioDebugger::DrawDebugInfo(const FSoundSource & SoundSource)
```

AST · строки 1063–1109

```
1065 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1066   Объявляет — const FWaveInstance* WaveInstance = SoundSource.GetWaveInstance();
1067   Если (!WaveInstance)
1069     Завершает вызов без значения
1072   Объявляет — const FActiveSound* ActiveSound = WaveInstance->ActiveSound;
1073   Если (!ActiveSound)
1075     Завершает вызов без значения
1078   Если (!SpatialSourceVisualizeEnabledCVar)
1080     Завершает вызов без значения
1083   Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
1084   Если (DeviceManager && DeviceManager->IsVisualizeDebug3dEnabled())
1086     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.DrawSourceDebugInfo"), STAT_AudioDrawSourceDebugInfo, STATGROUP_TaskGraphTasks)
1088     Объявляет — const bool bSpatialized = SoundSource.GetNumChannels() == 2 && WaveInstance->GetUseSpatialization();
1089     Если (bSpatialized)
1091       Объявляет — const FRotator Rotator = ActiveSound->Transform.GetRotation().Rotator();
1093       Объявляет — TWeakObjectPtr<UWorld> WorldPtr = WaveInstance->ActiveSound->GetWeakWorld();
1094       Объявляет — FVector LeftChannelSourceLoc;
1095       Объявляет — FVector RightChannelSourceLoc;
1096       Вызывает SoundSource.GetChannelLocations(LeftChannelSourceLoc, RightChannelSourceLoc)
1097       Вызывает FAudioThread::RunCommandOnGameThread([LeftChannelSourceLoc, RightChannelSourceLoc, Rotator, WorldPtr]() { if (WorldPtr.IsValid()) { UWorld* World = WorldPtr.Get(); DrawDebugCrosshairs(World, LeftChannelSourceLoc, Rotator, 20.0f, FColor::Red, false, -1.0f, SDPG_Foreground); DrawDebugCrosshairs(World, RightChannelSourceLoc, Rotator, 20.0f, FColor::Green, false, -1.0f, SDPG_Foreground); } }, GET_STATID(STAT_AudioDrawSourceDebugInfo))
```

<a id="sym-1317233"></a>

## Audio::FAudioDebugger::DrawDebugInfo::__anon5f31fbd11602

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1098 · function

```
Audio::FAudioDebugger::DrawDebugInfo::__anon5f31fbd11602()
```

Лямбда AST · строки 1098–1105

```
1097 Захват лямбды — [LeftChannelSourceLoc, RightChannelSourceLoc, Rotator, WorldPtr]
1099 Если (WorldPtr.IsValid())
1101   Объявляет — UWorld* World = WorldPtr.Get();
1102   Вызывает DrawDebugCrosshairs(World, LeftChannelSourceLoc, Rotator, 20.0f, FColor::Red, false, -1.0f, SDPG_Foreground)
1103   Вызывает DrawDebugCrosshairs(World, RightChannelSourceLoc, Rotator, 20.0f, FColor::Green, false, -1.0f, SDPG_Foreground)
```

<a id="sym-1317234"></a>

## Audio::FAudioDebugger::DrawDebugInfo

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1111 · function

```
void Audio::FAudioDebugger::DrawDebugInfo(const FActiveSound & ActiveSound,const TArray<FWaveInstance * > & ThisSoundsWaveInstances,const float DeltaTime)
```

AST · строки 1111–1240

```
1113 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1114   Если (!ActiveSoundVisualizeModeCVar)
1116     Завершает вызов без значения
1120   Объявляет — const USoundBase* Sound = ActiveSound.GetSound();
1121   Если (!Sound || !ActiveSound.bAllowSpatialization)
1123     Завершает вызов без значения
1126   Объявляет — const float PlaybackTime = ActiveSound.PlaybackTime;
1127   Объявляет — const float PlaybackTimeNonVirtualized = ActiveSound.PlaybackTimeNonVirtualized;
1128   Объявляет — const bool bOccluded = ActiveSound.bIsOccluded;
1132   Если (FMath::IsNearlyZero(PlaybackTimeNonVirtualized))
1134     Завершает вызов без значения
1137   Если (ActiveSoundVisualizeTypeCVar > 0)
1139     Если (ActiveSoundVisualizeTypeCVar == 1 && ActiveSound.GetAudioComponentID() == 0)
1141       Завершает вызов без значения
1144     Если (ActiveSoundVisualizeTypeCVar == 2 && ActiveSound.GetAudioComponentID() > 0)
1146       Завершает вызов без значения
1150   Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
1151   Если (DeviceManager && DeviceManager->IsVisualizeDebug3dEnabled())
1153     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.DrawActiveSoundDebugInfo"), STAT_AudioDrawActiveSoundDebugInfo, STATGROUP_TaskGraphTasks)
1155     Объявляет — const FString Name = Sound->GetName();
1156     Объявляет — const FTransform CurTransform = ActiveSound.Transform;
1157     Объявляет — FColor TextColor = FColor::White;
1158     Объявляет — const float CurMaxDistance = ActiveSound.MaxDistance;
1159     Объявляет — float DisplayValue = 0.0f;
1160     Объявляет — float FilterValue = 0.0f;
1161     Если (ActiveSoundVisualizeModeCVar == 1 || ActiveSoundVisualizeModeCVar == 2)
1163       Перебор — for (FWaveInstance* WaveInstance : ThisSoundsWaveInstances)
1165         Записывает в DisplayValue значение FMath::Max(DisplayValue, WaveInstance->GetVolumeWithDistanceAndOcclusionAttenuation() * WaveInstance->GetDynamicVolume())
1168     Иначе
1168       Если (ActiveSoundVisualizeModeCVar == 3)
1170         Если (ActiveSound.AudioDevice)
1172           Записывает в DisplayValue значение ActiveSound.AudioDevice->GetDistanceToNearestListener(ActiveSound.Transform.GetLocation()) / CurMaxDistance
1175       Иначе
1175         Если (ActiveSoundVisualizeModeCVar == 4)
1177           Записывает в TextColor значение ActiveSound.DebugColor
1179         Иначе
1179           Если (ActiveSoundVisualizeModeCVar == 5)
1181             Записывает в DisplayValue значение ActiveSound.CurrentOcclusionVolumeAttenuation.GetValue()
1182             Записывает в FilterValue значение ActiveSound.CurrentOcclusionFilterFrequency.GetValue()
1185     Объявляет — TWeakObjectPtr<UWorld> WorldPtr = ActiveSound.GetWeakWorld();
1186     Вызывает FAudioThread::RunCommandOnGameThread([Name, TextColor, CurTransform, DisplayValue, WorldPtr, CurMaxDistance, PlaybackTime, PlaybackTimeNonVirtualized, bOccluded, FilterValue, DeltaTime]() { if (WorldPtr.IsValid()) { static const float ColorRedHue = 0.0f; static const float ColorGreenHue = 85.0f; const FVector Location = CurTransform.GetLocation(); UWorld* DebugWorld = WorldPtr.Get(); DrawDebugSphere(DebugWorld, Location, 10.0f, 8, FColor::White, false, -1.0f, SDPG_Foreground); FColor Color = TextColor; FString Descriptor; if (ActiveSoundVisualizeModeCVar == 1 || ActiveSoundVisualizeModeCVar == 2) { const float DisplayDbVolume = Audio::ConvertToDecibels(DisplayValue); if (ActiveSoundVisualizeModeCVar == 1) { Descriptor = FString::Printf(TEXT(" (Vol: %.3f [Active: %.2fs, Playing: %.2fs])"), DisplayValue, PlaybackTime, PlaybackTimeNonVirtualized); } else { Descriptor = FString::Printf(TEXT(" (Vol: %.3f dB [Active: %.2fs, Playing: %.2fs])"), DisplayDbVolume, PlaybackTime, PlaybackTimeNonVirtualized); } static const float DbColorMinVol = -30.0f; const float DbVolume = FMath::Clamp(DisplayDbVolume, DbColorMinVol, 0.0f); const float Hue = FMath::Lerp(ColorRedHue, ColorGreenHue, (-1.0f * DbVolume / DbColorMinVol) + 1.0f); Color = FLinearColor::MakeFromHSV8(static_cast<uint8>(Hue), 255u, 255u).ToFColor(true); } else if (ActiveSoundVisualizeModeCVar == 3) { Descriptor = FString::Printf(TEXT(" (Dist: %.3f, Max: %.3f)"), DisplayValue * CurMaxDistance, CurMaxDistance); const float Hue = FMath::Lerp(ColorGreenHue, ColorRedHue, DisplayValue); Color = FLinearColor::MakeFromHSV8(static_cast<uint8>(FMath::Clamp(Hue, 0.0f, 255.f)), 255u, 255u).ToFColor(true); } else if (ActiveSoundVisualizeModeCVar == 5) { Descriptor = FString::Printf(TEXT(" (Occlusion Volume: %.3f, Occlusion Filter: %.3f)"), DisplayValue, FilterValue); if (bOccluded) { Color = FColor::Red; } else { Color = FColor::Green; } } const FString Description = FString::Printf(TEXT("%s%s"), *Name, *Descriptor); DrawDebugString(DebugWorld, Location + FVector(0, 0, 32), *Description, nullptr, Color, DeltaTime, false); } }, GET_STATID(STAT_AudioDrawActiveSoundDebugInfo))
```

<a id="sym-1317235"></a>

## Audio::FAudioDebugger::DrawDebugInfo::__anon5f31fbd11702

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1187 · function

```
Audio::FAudioDebugger::DrawDebugInfo::__anon5f31fbd11702()
```

Лямбда AST · строки 1187–1237

```
1186 Захват лямбды — [Name, TextColor, CurTransform, DisplayValue, WorldPtr, CurMaxDistance, PlaybackTime, PlaybackTimeNonVirtualized, bOccluded, FilterValue, DeltaTime]
1188 Если (WorldPtr.IsValid())
1190   Объявляет — static const float ColorRedHue = 0.0f;
1191   Объявляет — static const float ColorGreenHue = 85.0f;
1193   Объявляет — const FVector Location = CurTransform.GetLocation();
1194   Объявляет — UWorld* DebugWorld = WorldPtr.Get();
1195   Вызывает DrawDebugSphere(DebugWorld, Location, 10.0f, 8, FColor::White, false, -1.0f, SDPG_Foreground)
1196   Объявляет — FColor Color = TextColor;
1198   Объявляет — FString Descriptor;
1199   Если (ActiveSoundVisualizeModeCVar == 1 || ActiveSoundVisualizeModeCVar == 2)
1201     Объявляет — const float DisplayDbVolume = Audio::ConvertToDecibels(DisplayValue);
1202     Если (ActiveSoundVisualizeModeCVar == 1)
1204       Записывает в Descriptor значение FString::Printf(TEXT(" (Vol: %.3f [Active: %.2fs, Playing: %.2fs])"), DisplayValue, PlaybackTime, PlaybackTimeNonVirtualized)
1206     Иначе
1208       Записывает в Descriptor значение FString::Printf(TEXT(" (Vol: %.3f dB [Active: %.2fs, Playing: %.2fs])"), DisplayDbVolume, PlaybackTime, PlaybackTimeNonVirtualized)
1210     Объявляет — static const float DbColorMinVol = -30.0f;
1211     Объявляет — const float DbVolume = FMath::Clamp(DisplayDbVolume, DbColorMinVol, 0.0f);
1212     Объявляет — const float Hue = FMath::Lerp(ColorRedHue, ColorGreenHue, (-1.0f * DbVolume / DbColorMinVol) + 1.0f);
1213     Записывает в Color значение FLinearColor::MakeFromHSV8(static_cast<uint8>(Hue), 255u, 255u).ToFColor(true)
1215   Иначе
1215     Если (ActiveSoundVisualizeModeCVar == 3)
1217       Записывает в Descriptor значение FString::Printf(TEXT(" (Dist: %.3f, Max: %.3f)"), DisplayValue * CurMaxDistance, CurMaxDistance)
1218       Объявляет — const float Hue = FMath::Lerp(ColorGreenHue, ColorRedHue, DisplayValue);
1219       Записывает в Color значение FLinearColor::MakeFromHSV8(static_cast<uint8>(FMath::Clamp(Hue, 0.0f, 255.f)), 255u, 255u).ToFColor(true)
1221     Иначе
1221       Если (ActiveSoundVisualizeModeCVar == 5)
1223         Записывает в Descriptor значение FString::Printf(TEXT(" (Occlusion Volume: %.3f, Occlusion Filter: %.3f)"), DisplayValue, FilterValue)
1224         Если (bOccluded)
1226           Записывает в Color значение FColor::Red
1228         Иначе
1230           Записывает в Color значение FColor::Green
1234   Объявляет — const FString Description = FString::Printf(TEXT("%s%s"), *Name, *Descriptor);
1235   Вызывает DrawDebugString(DebugWorld, Location + FVector(0, 0, 32), *Description, nullptr, Color, DeltaTime, false)
```

<a id="sym-1317236"></a>

## Audio::FAudioDebugger::DrawDebugInfo

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1242 · function

```
void Audio::FAudioDebugger::DrawDebugInfo(UWorld & World,const TArray<FListener> & Listeners)
```

AST · строки 1242–1284

```
1244 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1245   Если (!ActiveSoundVisualizeListenersCVar)
1247     Завершает вызов без значения
1250   Вызывает check(IsInAudioThread())
1252   Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
1253   Если (DeviceManager && DeviceManager->IsVisualizeDebug3dEnabled())
1255     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.DrawListenerDebugInfo"), STAT_AudioDrawListenerDebugInfo, STATGROUP_TaskGraphTasks)
1256     Объявляет — const TWeakObjectPtr<UWorld> WorldPtr = &World;
1257     Перебор — for (const FListener& Listener : Listeners)
1259       Объявляет — const FVector ListenerPosition = Listener.GetPosition(true);
1260       Объявляет — const FVector ListenerFront = Listener.GetFront();
1261       Объявляет — const FVector ListenerUp = Listener.GetUp();
1262       Объявляет — const FVector ListenerRight = Listener.GetRight();
1264       Вызывает FAudioThread::RunCommandOnGameThread([WorldPtr, ListenerPosition, ListenerFront, ListenerUp, ListenerRight]() { if (WorldPtr.IsValid()) { static float ArrowLength = 30.0f; static float ArrowHeadSize = 8.0f; static float Lifetime = -1.0f; static float Thickness = 0.9f; static uint8 DepthPriority = SDPG_Foreground; static bool bPersistentLines = false; DrawDebugDirectionalArrow(WorldPtr.Get(), ListenerPosition, ListenerPosition + (ArrowLength * ListenerFront), ArrowHeadSize, FColor::Red, bPersistentLines, Lifetime, DepthPriority, Thickness); DrawDebugDirectionalArrow(WorldPtr.Get(), ListenerPosition, ListenerPosition + (ArrowLength * ListenerUp), ArrowHeadSize, FColor::Blue, bPersistentLines, Lifetime, DepthPriority, Thickness); DrawDebugDirectionalArrow(WorldPtr.Get(), ListenerPosition, ListenerPosition + (ArrowLength * ListenerRight), ArrowHeadSize, FColor::Green, bPersistentLines, Lifetime, DepthPriority, Thickness); DrawDebugSphere(WorldPtr.Get(), ListenerPosition, 5.0f, 8, FColor::Magenta, bPersistentLines, Lifetime, DepthPriority); } }, GET_STATID(STAT_AudioDrawListenerDebugInfo))
```

<a id="sym-1317237"></a>

## Audio::FAudioDebugger::DrawDebugInfo::__anon5f31fbd11802

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1265 · function

```
Audio::FAudioDebugger::DrawDebugInfo::__anon5f31fbd11802()
```

Лямбда AST · строки 1265–1280

```
1264 Захват лямбды — [WorldPtr, ListenerPosition, ListenerFront, ListenerUp, ListenerRight]
1266 Если (WorldPtr.IsValid())
1268   Объявляет — static float ArrowLength = 30.0f;
1269   Объявляет — static float ArrowHeadSize = 8.0f;
1270   Объявляет — static float Lifetime = -1.0f;
1271   Объявляет — static float Thickness = 0.9f;
1272   Объявляет — static uint8 DepthPriority = SDPG_Foreground;
1273   Объявляет — static bool bPersistentLines = false;
1275   Вызывает DrawDebugDirectionalArrow(WorldPtr.Get(), ListenerPosition, ListenerPosition + (ArrowLength * ListenerFront), ArrowHeadSize, FColor::Red, bPersistentLines, Lifetime, DepthPriority, Thickness)
1276   Вызывает DrawDebugDirectionalArrow(WorldPtr.Get(), ListenerPosition, ListenerPosition + (ArrowLength * ListenerUp), ArrowHeadSize, FColor::Blue, bPersistentLines, Lifetime, DepthPriority, Thickness)
1277   Вызывает DrawDebugDirectionalArrow(WorldPtr.Get(), ListenerPosition, ListenerPosition + (ArrowLength * ListenerRight), ArrowHeadSize, FColor::Green, bPersistentLines, Lifetime, DepthPriority, Thickness)
1278   Вызывает DrawDebugSphere(WorldPtr.Get(), ListenerPosition, 5.0f, 8, FColor::Magenta, bPersistentLines, Lifetime, DepthPriority)
```

<a id="sym-1317238"></a>

## Audio::FAudioDebugger::DrawDebugInfo

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1286 · function

```
void Audio::FAudioDebugger::DrawDebugInfo(const FAudioVirtualLoop & VirtualLoop)
```

AST · строки 1286–1326

```
1288 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1289   Если (!GEngine)
1291     Завершает вызов без значения
1294   Если (!VirtualLoopsVisualizeEnabledCVar)
1296     Завершает вызов без значения
1299   Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
1300   Если (DeviceManager && DeviceManager->IsVisualizeDebug3dEnabled())
1302     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.DrawVirtualLoopDebugInfo"), STAT_AudioDrawVirtualLoopDebugInfo, STATGROUP_TaskGraphTasks)
1304     Объявляет — const FActiveSound& ActiveSound = VirtualLoop.GetActiveSound();
1305     Объявляет — USoundBase* Sound = ActiveSound.GetSound();
1306     Вызывает check(Sound)
1308     Объявляет — const FTransform Transform = ActiveSound.Transform;
1309     Объявляет — const TWeakObjectPtr<UWorld> World = ActiveSound.GetWeakWorld();
1310     Объявляет — const FString Name = Sound->GetName();
1311     Объявляет — const float DrawInterval = VirtualLoop.GetUpdateInterval();
1312     Объявляет — const float TimeVirtualized = VirtualLoop.GetTimeVirtualized();
1313     Вызывает FAudioThread::RunCommandOnGameThread([World, Transform, Name, DrawInterval, TimeVirtualized]() { if (World.IsValid()) { const FString Description = FString::Printf(TEXT("%s [Virt: %.2fs]"), *Name, TimeVirtualized); FVector Location = Transform.GetLocation(); FRotator Rotation = Transform.GetRotation().Rotator(); DrawDebugCrosshairs(World.Get(), Location, Rotation, 20.0f, FColor::Blue, false, DrawInterval, SDPG_Foreground); DrawDebugString(World.Get(), Location + FVector(0, 0, 32), *Description, nullptr, FColor::Blue, DrawInterval, false); } }, GET_STATID(STAT_AudioDrawVirtualLoopDebugInfo))
```

<a id="sym-1317239"></a>

## Audio::FAudioDebugger::DrawDebugInfo::__anon5f31fbd11902

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1314 · function

```
Audio::FAudioDebugger::DrawDebugInfo::__anon5f31fbd11902()
```

Лямбда AST · строки 1314–1323

```
1313 Захват лямбды — [World, Transform, Name, DrawInterval, TimeVirtualized]
1315 Если (World.IsValid())
1317   Объявляет — const FString Description = FString::Printf(TEXT("%s [Virt: %.2fs]"), *Name, TimeVirtualized);
1318   Объявляет — FVector Location = Transform.GetLocation();
1319   Объявляет — FRotator Rotation = Transform.GetRotation().Rotator();
1320   Вызывает DrawDebugCrosshairs(World.Get(), Location, Rotation, 20.0f, FColor::Blue, false, DrawInterval, SDPG_Foreground)
1321   Вызывает DrawDebugString(World.Get(), Location + FVector(0, 0, 32), *Description, nullptr, FColor::Blue, DrawInterval, false)
```

<a id="sym-1317240"></a>

## Audio::FAudioDebugger::DrawDebugStats

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1328 · function

```
int32 Audio::FAudioDebugger::DrawDebugStats(UWorld & World,FViewport * OutViewport,FCanvas * InCanvas,int32 InY)
```

AST · строки 1328–1375

```
1330 Вызывает check(IsInGameThread())
1332 Если (OutViewport)
1334   Возвращает DrawDebugStatsInternal(World, *OutViewport, InCanvas, InY)
1337 Если (UGameViewportClient* GameViewport = World.GetGameViewport())
1339   Если (GameViewport->Viewport)
1341     Возвращает DrawDebugStatsInternal(World, *GameViewport->Viewport, InCanvas, InY)
1344   Возвращает InY
1347 Ветка препроцессора — #if WITH_EDITOR
1348   Если (GEditor)
1351     Объявляет — const TArray<FLevelEditorViewportClient*>& LevelViewportClients = GEditor->GetLevelViewportClients();
1352     Перебор — for (FLevelEditorViewportClient* ViewportClient : LevelViewportClients)
1354       Если (ViewportClient && ViewportClient->Viewport)
1356         Объявляет — UWorld* EditorWorld = ViewportClient->GetWorld();
1357         Если (EditorWorld && EditorWorld == &World)
1359           Объявляет — const FText SystemDisplayName = NSLOCTEXT("AudioDebugger", "AudioDebugger_DrawDebugData", "Audio Debug Data");
1360           Если (DrawDebugStatsEnabled())
1362             Вызывает ViewportClient->AddRealtimeOverride(true, SystemDisplayName)
1365           Вызывает ViewportClient->RemoveRealtimeOverride(SystemDisplayName)
1367           Возвращает DrawDebugStatsInternal(World, *ViewportClient->Viewport, InCanvas, InY)
1374 Возвращает InY
```

<a id="sym-1317241"></a>

## Audio::FAudioDebugger::DrawDebugStatsEnabled

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1377 · function

```
bool Audio::FAudioDebugger::DrawDebugStatsEnabled()
```

AST · строки 1377–1386

```
1379 Возвращает bDebugWavesForAllViewsEnabled || bDebugCuesForAllViewsEnabled || bDebugSoundsForAllViewsEnabled || bDebugMixesForAllViewsEnabled || bDebugReverbForAllViewsEnabled || bDebugModulationForAllViewsEnabled || bDebugStreamingForAllViewsEnabled
```

<a id="sym-1317242"></a>

## Audio::FAudioDebugger::DrawDebugStatsInternal

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1388 · function

```
int32 Audio::FAudioDebugger::DrawDebugStatsInternal(UWorld & World,FViewport & Viewport,FCanvas * InCanvas,int32 InY)
```

AST · строки 1388–1408

```
1390 Объявляет — FCanvas* Canvas = InCanvas ? InCanvas : Viewport.GetDebugCanvas();
1391 Если (!Canvas)
1393   Возвращает InY
1396 Объявляет — int32 X = SoundDebugDisplayCornerXCVar;
1397 Объявляет — int32 Y = SoundDebugDisplayCornerYCVar < 0 ? InY : SoundDebugDisplayCornerYCVar;
1399 Записывает в Y значение RenderStatMixes(&World, &Viewport, Canvas, X, Y)
1400 Записывает в Y значение RenderStatModulators(&World, &Viewport, Canvas, X, Y, nullptr, nullptr)
1401 Записывает в Y значение RenderStatReverb(&World, &Viewport, Canvas, X, Y)
1402 Записывает в Y значение RenderStatSounds(&World, &Viewport, Canvas, X, Y)
1403 Записывает в Y значение RenderStatCues(&World, &Viewport, Canvas, X, Y)
1404 Записывает в Y значение RenderStatWaves(&World, &Viewport, Canvas, X, Y)
1405 Записывает в Y значение RenderStatStreaming(&World, &Viewport, Canvas, X, Y, nullptr, nullptr)
1407 Возвращает Y
```

<a id="sym-1317243"></a>

## Audio::FAudioDebugger::DumpActiveSounds

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1410 · function

```
void Audio::FAudioDebugger::DumpActiveSounds() const
```

AST с фрагментами · строки 1410–1453

```
1412 Если (!GEngine)
1414   Завершает вызов без значения
1417 Если (!IsInAudioThread())
1419   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.DumpActiveSounds"), STAT_AudioDumpActiveSounds, STATGROUP_TaskGraphTasks)
1420   Вызывает FAudioThread::RunCommandOnAudioThread([this]() { DumpActiveSounds(); }, GET_STATID(STAT_AudioDumpActiveSounds))
1424   Завершает вызов без значения
1427 Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetAudioDeviceManager()->GetActiveAudioDevice();
1428 Если (!AudioDevice)
1430   Завершает вызов без значения
1433 Объявляет — const TArray<FActiveSound*>& ActiveSounds = AudioDevice->GetActiveSounds();
1434 Вызывает UE_LOGF(LogAudio, Display, "Active Sound Count: %d", ActiveSounds.Num())
1435 Вызывает UE_LOGF(LogAudio, Display, "------------------------")
1437 Перебор — for (const FActiveSound* ActiveSound : ActiveSounds)
1439   Если (ActiveSound)
1441     Вызывает UE_LOGF(LogAudio, Display, "%ls (%.3g) - %ls", *ActiveSound->GetSound()->GetName(), ActiveSound->GetSound()->GetDuration(), *ActiveSound->GetAudioComponentName())
1443     Перебор — for (const TPair<UPTRINT, FWaveInstance*>& WaveInstancePair : ActiveSound->GetWaveInstances())
1445       Объявляет — const FWaveInstance* WaveInstance = WaveInstancePair.Value;
1446       Вызывает UE_LOG(LogAudio, Display, TEXT("   %s (%.3g) (%" SIZE_T_FMT ") - %.3g"), *WaveInstance->GetName(), WaveInstance->WaveData->GetDuration(), WaveInstance->WaveData->GetResourceSizeBytes(EResourceSizeMode::EstimatedTotal), WaveInstance->GetVolumeWithDistanceAndOcclusionAttenuation() * WaveInstance->GetDynamicVolume())
```

<a id="sym-1317244"></a>

## Audio::FAudioDebugger::DumpActiveSounds::__anon5f31fbd11a02

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1421 · function

```
Audio::FAudioDebugger::DumpActiveSounds::__anon5f31fbd11a02()
```

Лямбда AST · строки 1421–1423

```
1420 Захват лямбды — [this]
1422 Вызывает DumpActiveSounds()
```

<a id="sym-1317245"></a>

## Audio::FAudioDebugger::ResolveDesiredStats

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1455 · function

```
void Audio::FAudioDebugger::ResolveDesiredStats(FViewportClient * ViewportClient)
```

AST · строки 1455–1522

```
1457 Если (!ViewportClient)
1459   Завершает вызов без значения
1462 Объявляет — FAudioDevice* AudioDevice = GetWorldAudio(ViewportClient->GetWorld());
1463 Если (!AudioDevice)
1465   Завершает вызов без значения
1468 Объявляет — TSet<FName> SetStatFlags;
1470 Если (ViewportClient->IsStatEnabled(TEXT("SoundCues")))
1472   Вызывает SetStatFlags.Add(DebugStatNames::SoundCues)
1475 Если (ViewportClient->IsStatEnabled(TEXT("SoundWaves")))
1477   Вызывает SetStatFlags.Add(DebugStatNames::SoundWaves)
1480 Если (ViewportClient->IsStatEnabled(TEXT("SoundMixes")))
1482   Вызывает SetStatFlags.Add(DebugStatNames::SoundMixes)
1485 Если (ViewportClient->IsStatEnabled(TEXT("Sounds")))
1487   Объявляет — FAudioStats& Stats = AudioDeviceStats.FindOrAdd(AudioDevice->DeviceID);
1488   Вызывает SetStatFlags.Add(DebugStatNames::Sounds)
1490   Если (Stats.DisplayFlags & static_cast<uint8>(FAudioStats::EDisplayFlags::Debug))
1492     Вызывает SetStatFlags.Add(DebugStatNames::DebugSounds)
1495   Если (Stats.DisplayFlags & static_cast<uint8>(FAudioStats::EDisplayFlags::Long_Names))
1497     Вызывает SetStatFlags.Add(DebugStatNames::LongSoundNames)
1501 Если (ViewportClient->IsStatEnabled(TEXT("Streaming")))
1503   Вызывает SetStatFlags.Add(DebugStatNames::AudioStreaming)
1506 Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.ResolveDesiredStats"), STAT_AudioResolveDesiredStats, STATGROUP_TaskGraphTasks)
1508 Объявляет — const uint32 DeviceID = AudioDevice->DeviceID;
1509 Если (IsInAudioThread())
1511   Объявляет — FAudioStats_AudioThread& Stats = AudioDeviceStats_AudioThread.FindOrAdd(DeviceID);
1512   Записывает в Stats.RequestedStats значение SetStatFlags
1514 Иначе
1516   Вызывает FAudioThread::RunCommandOnAudioThread([SetStatFlags, DeviceID]() { FAudioStats_AudioThread& Stats = AudioDeviceStats_AudioThread.FindOrAdd(DeviceID); Stats.RequestedStats = SetStatFlags; }, GET_STATID(STAT_AudioResolveDesiredStats))
```

<a id="sym-1317246"></a>

## Audio::FAudioDebugger::ResolveDesiredStats::__anon5f31fbd11b02

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1517 · function

```
Audio::FAudioDebugger::ResolveDesiredStats::__anon5f31fbd11b02()
```

Лямбда AST · строки 1517–1520

```
1516 Захват лямбды — [SetStatFlags, DeviceID]
1518 Объявляет — FAudioStats_AudioThread& Stats = AudioDeviceStats_AudioThread.FindOrAdd(DeviceID);
1519 Записывает в Stats.RequestedStats значение SetStatFlags
```

<a id="sym-1317247"></a>

## Audio::FAudioDebugger::RenderStatCues

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1524 · function

```
int32 Audio::FAudioDebugger::RenderStatCues(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y)
```

AST · строки 1524–1661

```
1526 Объявляет — FAudioDevice* AudioDevice = nullptr;
1527 Если (!DebugShouldRenderStat(World, Canvas, bDebugCuesForAllViewsEnabled, DebugStatNames::SoundCues, &AudioDevice))
1529   Возвращает Y
1532 Объявляет — UFont* StatsFont = GetStatsFont();
1533 Объявляет — const int32 FontSpacing = 2;
1534 Объявляет — const int32 FontHeight = StatsFont->GetMaxCharHeight() + FontSpacing;
1536 Вызывает Canvas->DrawShadowedString(X, Y, TEXT("Active Sound Cues:"), StatsFont, HeaderColor)
1537 Обновляет Y операцией += с FontHeight
1539 Объявляет — int32 ActiveSoundCount = 0;
1541 Объявляет — FAudioStats& AudioStats = AudioDeviceStats.FindOrAdd(AudioDevice->DeviceID);
1542 Если (!SoundCueDebugMinimalCVar)
1544   Перебор — for (const FAudioStats::FStatSoundInfo& StatSoundInfo : AudioStats.StatSoundInfos)
1546     Перебор — for (const FAudioStats::FStatWaveInstanceInfo& WaveInstanceInfo : StatSoundInfo.WaveInstanceInfos)
1548       Если (WaveInstanceInfo.Volume >= MinDisplayVolume)
1550         Объявляет — FColor Color = FColor::White;
1551         Объявляет — FString MuteSoloReason;
1553         Если (FSoundSource::FDebugInfo* DebugInfo = WaveInstanceInfo.DebugInfo.Get())
1556           Объявляет — FScopeLock Lock(&DebugInfo->CS);
1557           Записывает в Color значение DebugInfo->bIsMuted ? FColor::Red : DebugInfo->bIsSoloed ? FColor::Yellow : FColor::White
1558           Записывает в MuteSoloReason значение !DebugInfo->MuteSoloReason.IsEmpty() ? FString::Printf(TEXT(" - %s"), *DebugInfo->MuteSoloReason) : TEXT("")
1561         Объявляет — const FString TheString = FString::Printf(TEXT("%4i. %6.2f %s %s %s"), ActiveSoundCount++, WaveInstanceInfo.Volume, *StatSoundInfo.SoundName, *StatSoundInfo.SoundClassName.ToString(), *MuteSoloReason);
1562         Вызывает Canvas->DrawShadowedString(X, Y, *TheString, StatsFont, Color)
1563         Обновляет Y операцией += с FontHeight
1564         Выходит из ближайшего цикла или switch — break;
1569 Иначе
1571   Объявляет — FString SoundPath, SoundName;
1572   Объявляет — static int32 PrevNameLength = 0;
1573   Объявляет — static int32 PrevClassLength = 0;
1575   Объявляет — const int32 TabSpacing = FMath::Clamp(SoundCueDebugTabSpacingCVar, 1, SoundCueDebugTabSpacingCVar);
1576   Объявляет — const int32 CharSpacing = FMath::Clamp(SoundCueDebugCharSpacingCVar, 1, SoundCueDebugCharSpacingCVar);
1577   Объявляет — const int32 NumberSpacing = 6 * CharSpacing;
1580   Объявляет — int32 TabbedName = (PrevNameLength / TabSpacing + 1) * TabSpacing;
1581   Объявляет — int32 TabbedClass = (PrevClassLength / TabSpacing + 1) * TabSpacing;
1582   Записывает в PrevNameLength значение PrevClassLength = 0
1584   Перебор — for (const FAudioStats::FStatSoundInfo& StatSoundInfo : AudioStats.StatSoundInfos)
1586     Перебор — for (const FAudioStats::FStatWaveInstanceInfo& WaveInstanceInfo : StatSoundInfo.WaveInstanceInfos)
1588       Если (WaveInstanceInfo.Volume >= MinDisplayVolume)
1590         Объявляет — FColor Color = FColor::White;
1591         Объявляет — FString MuteSoloReason;
1592         Объявляет — bool bMutedOrSoloed = false;
1594         Если (!StatSoundInfo.SoundPath.Split(TEXT("."), &SoundPath, &SoundName))
1596           Если (!StatSoundInfo.SoundPath.Split(SUBOBJECT_DELIMITER, &SoundPath, &SoundName))
1598             Записывает в SoundPath значение StatSoundInfo.SoundPath
1601         Записывает в SoundName значение StatSoundInfo.SoundName
1603         Если (SoundName.Len() > PrevNameLength)
1605           Записывает в PrevNameLength значение SoundName.Len()
1608         Если ((int32)StatSoundInfo.SoundClassName.GetStringLength() > PrevClassLength)
1610           Записывает в PrevClassLength значение StatSoundInfo.SoundClassName.GetStringLength()
1613         Если (FSoundSource::FDebugInfo* DebugInfo = WaveInstanceInfo.DebugInfo.Get())
1616           Объявляет — FScopeLock Lock(&DebugInfo->CS);
1617           Записывает в Color значение DebugInfo->bIsMuted ? FColor::Red : DebugInfo->bIsSoloed ? FColor::Yellow : FColor::White
1618           Записывает в bMutedOrSoloed значение DebugInfo->bIsMuted || DebugInfo->bIsSoloed
1619           Записывает в MuteSoloReason значение !DebugInfo->MuteSoloReason.IsEmpty() ? FString::Printf(TEXT(" - %s"), *DebugInfo->MuteSoloReason) : TEXT("")
1622         Объявляет — const int32 SoundNameIndex = ActiveSoundCount++;
1623         Объявляет — const FString LeadingNumber = FString::Printf(TEXT("%4i. "), SoundNameIndex);
1624         Объявляет — const FString Volume = FString::Printf(TEXT("%6.3f "), WaveInstanceInfo.Volume);
1625         Объявляет — const FString PathAndMuting = FString::Printf(TEXT("Path: %s %s"), *SoundPath, *MuteSoloReason);
1627         Объявляет — int32 CurrentX = X;
1628         Вызывает Canvas->DrawShadowedString(CurrentX, Y, *LeadingNumber, StatsFont, Color)
1629         Обновляет CurrentX операцией += с NumberSpacing
1630         Вызывает Canvas->DrawShadowedString(CurrentX, Y, *Volume, StatsFont, bMutedOrSoloed ? Color : FColor::Orange)
1631         Обновляет CurrentX операцией += с NumberSpacing
1633         Если (SoundCueDebugShowDistanceCVar)
1635           Объявляет — const FString DistanceText = FString::Printf(TEXT("%6.2f "), StatSoundInfo.Distance);
1636           Вызывает Canvas->DrawShadowedString(CurrentX, Y, *DistanceText, StatsFont, bMutedOrSoloed ? Color : FColor::White)
1637           Обновляет CurrentX операцией += с (NumberSpacing * 2)
1640         Вызывает Canvas->DrawShadowedString(CurrentX, Y, *SoundName, StatsFont, bMutedOrSoloed ? Color : FColor(0, 255, 255))
1641         Обновляет CurrentX операцией += с (TabbedName * CharSpacing)
1642         Вызывает Canvas->DrawShadowedString(CurrentX, Y, *StatSoundInfo.SoundClassName.ToString(), StatsFont, bMutedOrSoloed ? Color : FColor::Yellow)
1644         Если (SoundCueDebugShowPathCVar)
1646           Обновляет CurrentX операцией += с (TabbedClass * CharSpacing)
1647           Вызывает Canvas->DrawShadowedString(CurrentX, Y, *PathAndMuting, StatsFont, Color)
1650         Обновляет Y операцией += с FontHeight
1651         Выходит из ближайшего цикла или switch — break;
1657 Вызывает Canvas->DrawShadowedString(X, Y, *FString::Printf(TEXT("Total: %i"), ActiveSoundCount), GetStatsFont(), GetBodyColor())
1658 Обновляет Y операцией += с FontHeight
1660 Возвращает Y
```

<a id="sym-1317248"></a>

## Audio::FAudioDebugger::RenderStatMixes

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1663 · function

```
int32 Audio::FAudioDebugger::RenderStatMixes(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y)
```

AST · строки 1663–1701

```
1665 Объявляет — FAudioDevice* AudioDevice = nullptr;
1666 Если (!DebugShouldRenderStat(World, Canvas, bDebugMixesForAllViewsEnabled, DebugStatNames::SoundMixes, &AudioDevice))
1668   Возвращает Y
1671 Объявляет — const int32 FontHeight = GetStatsFont()->GetMaxCharHeight() + 2;
1672 Объявляет — FAudioStats& AudioStats = AudioDeviceStats.FindOrAdd(AudioDevice->DeviceID);
1673 Вызывает Canvas->DrawShadowedString(X, Y, TEXT("Active Sound Mixes:"), GetStatsFont(), HeaderColor)
1674 Обновляет Y операцией += с FontHeight
1676 Объявляет — bool bDisplayedSoundMixes = false;
1678 Если (AudioStats.StatSoundMixes.Num() > 0)
1680   Записывает в bDisplayedSoundMixes значение true
1682   Перебор — for (const FAudioStats::FStatSoundMix& StatSoundMix : AudioStats.StatSoundMixes)
1684     Объявляет — const FString TheString = FString::Printf(TEXT("%s - Fade Proportion: %1.2f - Total Ref Count: %i"), *StatSoundMix.MixName, StatSoundMix.InterpValue, StatSoundMix.RefCount);
1686     Объявляет — const FColor& TextColor = (StatSoundMix.bIsCurrentEQ ? FColor::Yellow : GetBodyColor());
1688     Вызывает Canvas->DrawShadowedString(X + DebuggerTabWidth, Y, *TheString, GetStatsFont(), TextColor)
1689     Обновляет Y операцией += с FontHeight
1693 Если (!bDisplayedSoundMixes)
1695   Вызывает Canvas->DrawShadowedString(X + DebuggerTabWidth, Y, TEXT("None"), GetStatsFont(), GetBodyColor())
1696   Обновляет Y операцией += с FontHeight
1699 Обновляет Y операцией += с FontHeight
1700 Возвращает Y
```

<a id="sym-1317249"></a>

## Audio::FAudioDebugger::RenderStatModulators

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1703 · function

```
int32 Audio::FAudioDebugger::RenderStatModulators(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 1703–1731

```
1705 Объявляет — FAudioDevice* AudioDevice = nullptr;
1706 Если (!DebugShouldRenderStat(World, Canvas, bDebugModulationForAllViewsEnabled, DebugStatNames::SoundModulation, &AudioDevice))
1708   Возвращает Y
1711 Объявляет — const int32 FontHeight = GetStatsFont()->GetMaxCharHeight() + 2;
1712 Вызывает Canvas->DrawShadowedString(X, Y, TEXT("Active Sound Modulation:"), GetStatsFont(), HeaderColor)
1713 Обновляет Y операцией += с FontHeight
1715 Объявляет — bool bDisplayedSoundModulationInfo = false;
1716 Если (IAudioModulationManager* Modulation = AudioDevice->ModulationInterface.Get())
1718   Объявляет — const int32 YInit = Y;
1719   Записывает в Y значение Modulation->OnRenderStat(Viewport, Canvas, X, Y, *GetStatsFont(), ViewLocation, ViewRotation)
1720   Записывает в bDisplayedSoundModulationInfo значение Y != YInit
1723 Если (!bDisplayedSoundModulationInfo)
1725   Вызывает Canvas->DrawShadowedString(X + DebuggerTabWidth, Y, TEXT("None"), GetStatsFont(), GetBodyColor())
1726   Обновляет Y операцией += с FontHeight
1729 Обновляет Y операцией += с FontHeight
1730 Возвращает Y
```

<a id="sym-1317250"></a>

## Audio::FAudioDebugger::RenderStatReverb

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1733 · function

```
int32 Audio::FAudioDebugger::RenderStatReverb(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y)
```

AST · строки 1733–1821

```
1735 Объявляет — FAudioDevice* AudioDevice = nullptr;
1736 Если (!DebugShouldRenderStat(World, Canvas, bDebugReverbForAllViewsEnabled, DebugStatNames::SoundReverb, &AudioDevice))
1738   Возвращает Y
1741 Объявляет — const int32 Height = static_cast<int32>(GetStatsFont()->GetMaxCharHeight() + 2);
1743 Объявляет — FString TheString;
1744 Объявляет — const FLinearColor LinearBodyColor = FLinearColor(GetBodyColor());
1745 Если (UReverbEffect* ReverbEffect = AudioDevice->GetCurrentReverbEffect())
1747   Записывает в TheString значение FString::Printf(TEXT("Active Reverb Effect: %s"), *ReverbEffect->GetName())
1748   Вызывает Canvas->DrawShadowedString(X, Y, *TheString, GetStatsFont(), HeaderColor)
1749   Обновляет Y операцией += с Height
1751   Объявляет — AAudioVolume* CurrentAudioVolume = nullptr;
1752   Объявляет — const int32 ProxyCount = AudioDevice->ListenerProxies.Num();
1753   Цикл — for (int i = 0; i < ProxyCount; ++i)
1755     Объявляет — const FTransform& Transform = AudioDevice->ListenerProxies[i].Transform;
1756     Объявляет — AAudioVolume* PlayerAudioVolume = World->GetAudioSettings(Transform.GetLocation(), nullptr, nullptr);
1757     Если (PlayerAudioVolume && ((CurrentAudioVolume == nullptr) || (PlayerAudioVolume->GetPriority() > CurrentAudioVolume->GetPriority())))
1759       Записывает в CurrentAudioVolume значение PlayerAudioVolume
1762   Если (CurrentAudioVolume && CurrentAudioVolume->GetReverbSettings().ReverbEffect)
1764     Записывает в TheString значение FString::Printf(TEXT("  Audio Volume Reverb Effect: %s (Priority: %g Volume Name: %s)"), *CurrentAudioVolume->GetReverbSettings().ReverbEffect->GetName(), CurrentAudioVolume->GetPriority(), *CurrentAudioVolume->GetName())
1766   Иначе
1768     Записывает в TheString значение TEXT("  Audio Volume Reverb Effect: None")
1770   Вызывает Canvas->DrawShadowedString(X, Y, *TheString, GetStatsFont(), LinearBodyColor)
1771   Обновляет Y операцией += с Height
1773   Объявляет — const TMap<FName, FActivatedReverb>& ActivatedReverbs = AudioDevice->GetActiveReverb();
1774   Если (ActivatedReverbs.Num() == 0)
1776     Записывает в TheString значение TEXT("  Activated Reverb: None")
1777     Вызывает Canvas->DrawShadowedString(X, Y, *TheString, GetStatsFont(), LinearBodyColor)
1778     Обновляет Y операцией += с Height
1780   Иначе
1780     Если (ActivatedReverbs.Num() == 1)
1782       Объявляет — auto It = ActivatedReverbs.CreateConstIterator();
1783       Объявляет — const FActivatedReverb& ActiveReverb = It.Value();
1784       Если (ActiveReverb.ReverbSettings.ReverbEffect)
1786         Записывает в TheString значение FString::Printf(TEXT("  Activated Reverb Effect: %s (Priority: %g Tag: '%s')"), *ActiveReverb.ReverbSettings.ReverbEffect->GetName(), ActiveReverb.Priority, *It.Key().ToString())
1787         Вызывает Canvas->DrawShadowedString(X, Y, *TheString, GetStatsFont(), LinearBodyColor)
1788         Обновляет Y операцией += с Height
1791     Иначе
1793       Вызывает Canvas->DrawShadowedString(X, Y, TEXT("  Activated Reverb Effects:"), GetStatsFont(), LinearBodyColor)
1794       Обновляет Y операцией += с Height
1795       Объявляет — TMap<int32, FString> PrioritySortedActivatedReverbs;
1796       Цикл — for (auto It = ActivatedReverbs.CreateConstIterator(); It; ++It)
1798         Объявляет — const FActivatedReverb& ActiveReverb = It.Value();
1799         Если (ActiveReverb.ReverbSettings.ReverbEffect)
1801           Записывает в TheString значение FString::Printf(TEXT("    %s (Priority: %g Tag: '%s')"), *ActiveReverb.ReverbSettings.ReverbEffect->GetName(), ActiveReverb.Priority, *It.Key().ToString())
1802           Вызывает PrioritySortedActivatedReverbs.Add(ActiveReverb.Priority, TheString)
1805       Цикл — for (auto It = PrioritySortedActivatedReverbs.CreateConstIterator(); It; ++It)
1807         Вызывает Canvas->DrawShadowedString(X, Y, *It.Value(), GetStatsFont(), LinearBodyColor)
1808         Обновляет Y операцией += с Height
1812 Иначе
1814   Записывает в TheString значение TEXT("Active Reverb Effect: None")
1815   Вызывает Canvas->DrawShadowedString(X, Y, *TheString, GetStatsFont(), HeaderColor)
1816   Обновляет Y операцией += с Height
1819 Обновляет Y операцией += с Height
1820 Возвращает Y
```

<a id="sym-1317251"></a>

## Audio::FAudioDebugger::RenderStatSounds

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1823 · function

```
int32 Audio::FAudioDebugger::RenderStatSounds(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y)
```

AST · строки 1823–2118

```
1825 Объявляет — FAudioDevice* AudioDevice = nullptr;
1826 Если (!DebugShouldRenderStat(World, Canvas, bDebugSoundsForAllViewsEnabled, DebugStatNames::Sounds, &AudioDevice))
1828   Возвращает Y
1831 Объявляет — const int32 FontHeight = GetStatsFont()->GetMaxCharHeight() + 2;
1833 Объявляет — FAudioStats& AudioStats = AudioDeviceStats.FindOrAdd(AudioDevice->DeviceID);
1834 Объявляет — const uint8 bDebug = AudioStats.DisplayFlags & static_cast<uint8>(FAudioStats::EDisplayFlags::Debug);
1835 Вызывает UpdateDisplaySort(AudioStats)
1838 Объявляет — FString SortingName;
1839 Выбор ветви — switch (AudioStats.DisplaySort)
1841   Ветка FAudioStats::EDisplaySort::Class
1843     Вызывает AudioStats.StatSoundInfos.Sort([](const FAudioStats::FStatSoundInfo& A, const FAudioStats::FStatSoundInfo& B) { return A.SoundClassName.LexicalLess(B.SoundClassName); })
1844     Записывает в SortingName значение TEXT("Class")
1845     Выходит из ближайшего цикла или switch — break;
1847   Ветка FAudioStats::EDisplaySort::Distance
1849     Вызывает AudioStats.StatSoundInfos.Sort([](const FAudioStats::FStatSoundInfo& A, const FAudioStats::FStatSoundInfo& B) { return A.Distance < B.Distance; })
1850     Записывает в SortingName значение TEXT("Distance")
1851     Выходит из ближайшего цикла или switch — break;
1853   Ветка FAudioStats::EDisplaySort::PlaybackTime
1855     Вызывает AudioStats.StatSoundInfos.Sort([](const FAudioStats::FStatSoundInfo& A, const FAudioStats::FStatSoundInfo& B) { return A.PlaybackTime > B.PlaybackTime; })
1856     Записывает в SortingName значение TEXT("Time")
1857     Выходит из ближайшего цикла или switch — break;
1859   Ветка FAudioStats::EDisplaySort::Priority
1861     Вызывает AudioStats.StatSoundInfos.Sort([](const FAudioStats::FStatSoundInfo& A, const FAudioStats::FStatSoundInfo& B) { return A.Priority > B.Priority; })
1862     Записывает в SortingName значение TEXT("Priority")
1863     Выходит из ближайшего цикла или switch — break;
1865   Ветка FAudioStats::EDisplaySort::Waves
1867     Вызывает AudioStats.StatSoundInfos.Sort([](const FAudioStats::FStatSoundInfo& A, const FAudioStats::FStatSoundInfo& B) { return A.WaveInstanceInfos.Num() > B.WaveInstanceInfos.Num(); })
1868     Записывает в SortingName значение TEXT("Waves")
1869     Выходит из ближайшего цикла или switch — break;
1871   Ветка FAudioStats::EDisplaySort::Volume
1873     Вызывает AudioStats.StatSoundInfos.Sort([](const FAudioStats::FStatSoundInfo& A, const FAudioStats::FStatSoundInfo& B) { return A.Volume > B.Volume; })
1874     Записывает в SortingName значение TEXT("Volume")
1875     Выходит из ближайшего цикла или switch — break;
1877   Ветка FAudioStats::EDisplaySort::Name
1878   Ветка default
1880     Вызывает AudioStats.StatSoundInfos.Sort([](const FAudioStats::FStatSoundInfo& A, const FAudioStats::FStatSoundInfo& B) { if (AudioDebugSoundShowPathCVar) { return A.SoundPath < B.SoundPath; } return A.SoundName < B.SoundName; })
1888     Записывает в SortingName значение TEXT("Name")
1889     Выходит из ближайшего цикла или switch — break;
1893 Вызывает Canvas->DrawShadowedString(X, Y, TEXT("Active Sounds:"), GetStatsFont(), HeaderColor)
1894 Обновляет Y операцией += с FontHeight
1896 Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
1897 Объявляет — const FString InfoText = FString::Printf(TEXT(" Sorting By: %s, 3D Visualization: %s"), *SortingName, DeviceManager->IsVisualizeDebug3dEnabled() || bAttenuationVisualizeEnabledCVar ? TEXT("Enabled") : TEXT("Disabled"));
1899 Вызывает Canvas->DrawShadowedString(X, Y, *InfoText, GetStatsFont(), FColor(128, 255, 128))
1900 Обновляет Y операцией += с FontHeight
1902 Объявляет — static int32 FieldLength = 40;
1903 Объявляет — static int32 NameHeaderPad = static_cast<int32>(FieldLength * 1.25f);
1904 Если (AudioStats.DisplaySort == FAudioStats::EDisplaySort::Name || AudioStats.DisplaySort == FAudioStats::EDisplaySort::Distance)
1906   Объявляет — const FString FieldName = FString("Distance").RightPad(NameHeaderPad).Left(NameHeaderPad);
1907   Вызывает Canvas->DrawShadowedString(X, Y, *FString::Printf(TEXT("Index %s Name"), *FieldName), GetStatsFont(), GetBodyColor())
1909 Иначе
1911   Объявляет — const FString FieldName = SortingName.RightPad(FieldLength).Left(FieldLength);
1912   Вызывает Canvas->DrawShadowedString(X, Y, *FString::Printf(TEXT("Index %s Name"), *FieldName), GetStatsFont(), GetBodyColor())
1914 Обновляет Y операцией += с FontHeight
1916 Объявляет — int32 TotalSoundWavesNum = 0;
1917 Объявляет — const FColor BodyColor = GetStatSoundBodyColor();
1918 Цикл — for (int32 SoundIndex = 0; SoundIndex < AudioStats.StatSoundInfos.Num(); ++SoundIndex)
1920   Объявляет — const FAudioStats::FStatSoundInfo& StatSoundInfo = AudioStats.StatSoundInfos[SoundIndex];
1921   Объявляет — const int32 WaveInstancesNum = StatSoundInfo.WaveInstanceInfos.Num();
1922   Если (WaveInstancesNum == 0)
1924     Переходит к следующей итерации — continue;
1926   Обновляет TotalSoundWavesNum операцией += с WaveInstancesNum
1928   Если (SoundIndex >= AudioDebugSoundMaxNumDisplayedCVar)
1930     Переходит к следующей итерации — continue;
1933   Объявляет — bool bDisplayWaves = false;
1934   Объявляет — const FString DisplayName = AudioDebugSoundShowPathCVar ? StatSoundInfo.SoundPath : StatSoundInfo.SoundName;
1935   Объявляет — FString DebugValue;
1936   Выбор ветви — switch (AudioStats.DisplaySort)
1938     Ветка FAudioStats::EDisplaySort::Class
1940       Записывает в DebugValue значение *StatSoundInfo.SoundClassName.ToString()
1941       Выходит из ближайшего цикла или switch — break;
1943     Ветка FAudioStats::EDisplaySort::PlaybackTime
1945       Если (FMath::IsNearlyEqual(StatSoundInfo.PlaybackTime, StatSoundInfo.PlaybackTimeNonVirtualized))
1947         Записывает в DebugValue значение FString::Printf(TEXT("%08.2f"), StatSoundInfo.PlaybackTime)
1949       Иначе
1951         Записывает в DebugValue значение FString::Printf(TEXT("%08.2f (%08.2f Non-Virt)"), StatSoundInfo.PlaybackTime, StatSoundInfo.PlaybackTimeNonVirtualized)
1953       Выходит из ближайшего цикла или switch — break;
1955     Ветка FAudioStats::EDisplaySort::Priority
1957       Если (FMath::IsNearlyEqual(StatSoundInfo.Priority, TNumericLimits<float>::Max()))
1959         Обновляет DebugValue операцией += с TEXT("Always  ")
1961       Иначе
1963         Записывает в DebugValue значение FString::Printf(TEXT("%06.2f"), StatSoundInfo.Priority)
1965       Выходит из ближайшего цикла или switch — break;
1967     Ветка FAudioStats::EDisplaySort::Volume
1969       Записывает в DebugValue значение FString::Printf(TEXT("%01.2f (%04.2f dB)"), StatSoundInfo.Volume, Audio::ConvertToDecibels(StatSoundInfo.Volume))
1970       Выходит из ближайшего цикла или switch — break;
1972     Ветка FAudioStats::EDisplaySort::Waves
1974       Записывает в DebugValue значение FString::Printf(TEXT("%03u"), StatSoundInfo.WaveInstanceInfos.Num())
1975       Записывает в bDisplayWaves значение true
1976       Выходит из ближайшего цикла или switch — break;
1978     Ветка FAudioStats::EDisplaySort::Name
1979     Ветка FAudioStats::EDisplaySort::Distance
1980     Ветка default
1982       Записывает в DebugValue значение FString::Printf(TEXT("%08.2f"), StatSoundInfo.Distance)
1983       Выходит из ближайшего цикла или switch — break;
1987   Объявляет — const FString DebugStr = FString::Printf(TEXT("  %03i    %s %s"), SoundIndex, *DebugValue.RightPad(FieldLength - 4).Left(FieldLength - 4), *DisplayName);
1988   Вызывает Canvas->DrawShadowedString(X, Y, *DebugStr, GetStatsFont(), BodyColor)
1989   Обновляет Y операцией += с FontHeight
1991   Если (bDisplayWaves)
1993     Цикл — for (int32 WaveIndex = 0; WaveIndex < WaveInstancesNum; WaveIndex++)
1995       Объявляет — const FString WaveStr = *FString::Printf(TEXT("    %02i    %s"), WaveIndex, *StatSoundInfo.WaveInstanceInfos[WaveIndex].Description);
1996       Вызывает Canvas->DrawShadowedString(X, Y, *WaveStr, GetStatsFont(), FColor(205, 205, 205))
1997       Обновляет Y операцией += с FontHeight
2002 Вызывает Canvas->DrawShadowedString(X, Y, *FString::Printf(TEXT("Audio Device ID: %u, Max Sounds Displayed: %i"), AudioDevice->DeviceID, AudioDebugSoundMaxNumDisplayedCVar), GetStatsFont(), HeaderColor)
2003 Обновляет Y операцией += с FontHeight
2005 Вызывает Canvas->DrawShadowedString(X, Y, *FString::Printf(TEXT("Total Sounds: %i, Sound Waves: %i"), AudioStats.StatSoundInfos.Num(), TotalSoundWavesNum), GetStatsFont(), HeaderColor)
2006 Обновляет Y операцией += с FontHeight
2008 Цикл — for (int32 i = 0; i < AudioStats.ListenerTransforms.Num(); ++i)
2010   Объявляет — FString LocStr = AudioStats.ListenerTransforms[i].GetLocation().ToString();
2011   Вызывает Canvas->DrawShadowedString(X, Y, *FString::Printf(TEXT("Listener '%d' Position: %s"), i, *LocStr), GetStatsFont(), HeaderColor)
2012   Обновляет Y операцией += с FontHeight
2015 Обновляет Y операцией += с FontHeight
2018 Перебор — for (const FAudioStats::FStatSoundInfo& StatSoundInfo : AudioStats.StatSoundInfos)
2020   Объявляет — const FTransform& SoundTransform = StatSoundInfo.Transform;
2021   Объявляет — const int32 WaveInstancesNum = StatSoundInfo.WaveInstanceInfos.Num();
2023   Если (StatSoundInfo.Distance > 100.0f && WaveInstancesNum > 0)
2025     Объявляет — float SphereRadius = 0.f;
2026     Объявляет — float SphereInnerRadius = 0.f;
2028     Если (StatSoundInfo.ShapeDetailsMap.Num() > 0)
2030       Объявляет — const FString DebugName = AudioDebugSoundShowPathCVar ? StatSoundInfo.SoundPath : StatSoundInfo.SoundName;
2031       Вызывает DrawDebugString(World, SoundTransform.GetTranslation(), *DebugName, nullptr, BodyColor, 0.01f)
2033       Цикл — for (auto ShapeDetailsIt = StatSoundInfo.ShapeDetailsMap.CreateConstIterator(); ShapeDetailsIt; ++ShapeDetailsIt)
2035         Объявляет — const FBaseAttenuationSettings::AttenuationShapeDetails& ShapeDetails = ShapeDetailsIt.Value();
2036         Выбор ветви — switch (ShapeDetailsIt.Key())
2038           Ветка EAttenuationShape::Sphere
2039             Если (ShapeDetails.Falloff > 0.f)
2041               Вызывает DrawDebugSphere(World, SoundTransform.GetTranslation(), ShapeDetails.Extents.X + ShapeDetails.Falloff, 10, FColor(155, 155, 255))
2042               Вызывает DrawDebugSphere(World, SoundTransform.GetTranslation(), ShapeDetails.Extents.X, 10, FColor(55, 55, 255))
2044             Иначе
2046               Вызывает DrawDebugSphere(World, SoundTransform.GetTranslation(), ShapeDetails.Extents.X, 10, FColor(155, 155, 255))
2048             Выходит из ближайшего цикла или switch — break;
2050           Ветка EAttenuationShape::Box
2051             Если (ShapeDetails.Falloff > 0.f)
2053               Вызывает DrawDebugBox(World, SoundTransform.GetTranslation(), ShapeDetails.Extents + FVector(ShapeDetails.Falloff), SoundTransform.GetRotation(), FColor(155, 155, 255))
2054               Вызывает DrawDebugBox(World, SoundTransform.GetTranslation(), ShapeDetails.Extents, SoundTransform.GetRotation(), FColor(55, 55, 255))
2056             Иначе
2058               Вызывает DrawDebugBox(World, SoundTransform.GetTranslation(), ShapeDetails.Extents, SoundTransform.GetRotation(), FColor(155, 155, 255))
2060             Выходит из ближайшего цикла или switch — break;
2062           Ветка EAttenuationShape::Capsule
2064             Если (ShapeDetails.Falloff > 0.f)
2066               Вызывает DrawDebugCapsule(World, SoundTransform.GetTranslation(), ShapeDetails.Extents.X + ShapeDetails.Falloff, ShapeDetails.Extents.Y + ShapeDetails.Falloff, SoundTransform.GetRotation(), FColor(155, 155, 255))
2067               Вызывает DrawDebugCapsule(World, SoundTransform.GetTranslation(), ShapeDetails.Extents.X, ShapeDetails.Extents.Y, SoundTransform.GetRotation(), FColor(55, 55, 255))
2069             Иначе
2071               Вызывает DrawDebugCapsule(World, SoundTransform.GetTranslation(), ShapeDetails.Extents.X, ShapeDetails.Extents.Y, SoundTransform.GetRotation(), FColor(155, 155, 255))
2073             Выходит из ближайшего цикла или switch — break;
2075           Ветка EAttenuationShape::Cone
2077             Объявляет — const FVector Origin = SoundTransform.GetTranslation() - (SoundTransform.GetUnitAxis(EAxis::X) * ShapeDetails.ConeOffset);
2079             Если (ShapeDetails.Falloff > 0.f || ShapeDetails.Extents.Z > 0.f)
2081               Объявляет — const float OuterAngle = FMath::DegreesToRadians(ShapeDetails.Extents.Y + ShapeDetails.Extents.Z);
2082               Объявляет — const float InnerAngle = FMath::DegreesToRadians(ShapeDetails.Extents.Y);
2083               Вызывает DrawDebugCone(World, Origin, SoundTransform.GetUnitAxis(EAxis::X), ShapeDetails.Extents.X + ShapeDetails.Falloff + ShapeDetails.ConeOffset, OuterAngle, OuterAngle, 10, FColor(155, 155, 255))
2084               Вызывает DrawDebugCone(World, Origin, SoundTransform.GetUnitAxis(EAxis::X), ShapeDetails.Extents.X + ShapeDetails.ConeOffset, InnerAngle, InnerAngle, 10, FColor(55, 55, 255))
2086             Иначе
2088               Объявляет — const float Angle = FMath::DegreesToRadians(ShapeDetails.Extents.Y);
2089               Вызывает DrawDebugCone(World, Origin, SoundTransform.GetUnitAxis(EAxis::X), ShapeDetails.Extents.X + ShapeDetails.ConeOffset, Angle, Angle, 10, FColor(155, 155, 255))
2092             Если (!FMath::IsNearlyZero(ShapeDetails.ConeSphereRadius, UE_KINDA_SMALL_NUMBER))
2094               Если (ShapeDetails.ConeSphereFalloff > 0.f)
2097                 Вызывает DrawDebugSphere(World, Origin, ShapeDetails.ConeSphereRadius + ShapeDetails.ConeSphereFalloff, 10, FColor(155, 155, 255))
2098                 Вызывает DrawDebugSphere(World, Origin, ShapeDetails.ConeSphereRadius, 10, FColor(55, 55, 255))
2100               Иначе
2102                 Вызывает DrawDebugSphere(World, Origin, ShapeDetails.ConeSphereRadius, 10, FColor(155, 155, 255))
2106             Выходит из ближайшего цикла или switch — break;
2109           Ветка default
2110             Вызывает check(false)
2117 Возвращает Y
```

<a id="sym-1317252"></a>

## Audio::FAudioDebugger::RenderStatSounds::__anon5f31fbd11c02

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1843 · function

```
Audio::FAudioDebugger::RenderStatSounds::__anon5f31fbd11c02(const FAudioStats::FStatSoundInfo& A, const FAudioStats::FStatSoundInfo& B)
```

Лямбда AST · строки 1843–1843

```
1843 Захват лямбды — []
1843 Возвращает A.SoundClassName.LexicalLess(B.SoundClassName)
```

<a id="sym-1317253"></a>

## Audio::FAudioDebugger::RenderStatSounds::__anon5f31fbd11d02

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1849 · function

```
Audio::FAudioDebugger::RenderStatSounds::__anon5f31fbd11d02(const FAudioStats::FStatSoundInfo& A, const FAudioStats::FStatSoundInfo& B)
```

Лямбда AST · строки 1849–1849

```
1849 Захват лямбды — []
1849 Возвращает A.Distance < B.Distance
```

<a id="sym-1317254"></a>

## Audio::FAudioDebugger::RenderStatSounds::__anon5f31fbd11e02

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1855 · function

```
Audio::FAudioDebugger::RenderStatSounds::__anon5f31fbd11e02(const FAudioStats::FStatSoundInfo& A, const FAudioStats::FStatSoundInfo& B)
```

Лямбда AST · строки 1855–1855

```
1855 Захват лямбды — []
1855 Возвращает A.PlaybackTime > B.PlaybackTime
```

<a id="sym-1317255"></a>

## Audio::FAudioDebugger::RenderStatSounds::__anon5f31fbd11f02

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1861 · function

```
Audio::FAudioDebugger::RenderStatSounds::__anon5f31fbd11f02(const FAudioStats::FStatSoundInfo& A, const FAudioStats::FStatSoundInfo& B)
```

Лямбда AST · строки 1861–1861

```
1861 Захват лямбды — []
1861 Возвращает A.Priority > B.Priority
```

<a id="sym-1317256"></a>

## Audio::FAudioDebugger::RenderStatSounds::__anon5f31fbd12002

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1867 · function

```
Audio::FAudioDebugger::RenderStatSounds::__anon5f31fbd12002(const FAudioStats::FStatSoundInfo& A, const FAudioStats::FStatSoundInfo& B)
```

Лямбда AST · строки 1867–1867

```
1867 Захват лямбды — []
1867 Возвращает A.WaveInstanceInfos.Num() > B.WaveInstanceInfos.Num()
```

<a id="sym-1317257"></a>

## Audio::FAudioDebugger::RenderStatSounds::__anon5f31fbd12102

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1873 · function

```
Audio::FAudioDebugger::RenderStatSounds::__anon5f31fbd12102(const FAudioStats::FStatSoundInfo& A, const FAudioStats::FStatSoundInfo& B)
```

Лямбда AST · строки 1873–1873

```
1873 Захват лямбды — []
1873 Возвращает A.Volume > B.Volume
```

<a id="sym-1317258"></a>

## Audio::FAudioDebugger::RenderStatSounds::__anon5f31fbd12202

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 1881 · function

```
Audio::FAudioDebugger::RenderStatSounds::__anon5f31fbd12202(const FAudioStats::FStatSoundInfo& A, const FAudioStats::FStatSoundInfo& B)
```

Лямбда AST · строки 1881–1887

```
1880 Захват лямбды — []
1882 Если (AudioDebugSoundShowPathCVar)
1884   Возвращает A.SoundPath < B.SoundPath
1886 Возвращает A.SoundName < B.SoundName
```

<a id="sym-1317259"></a>

## Audio::FAudioDebugger::RenderStatWaves

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2120 · function

```
int32 Audio::FAudioDebugger::RenderStatWaves(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y)
```

AST · строки 2120–2197

```
2122 Объявляет — FAudioDevice* AudioDevice = nullptr;
2123 Если (!DebugShouldRenderStat(World, Canvas, bDebugWavesForAllViewsEnabled, DebugStatNames::SoundWaves, &AudioDevice))
2125   Возвращает Y
2128 Объявляет — const int32 FontHeight = GetStatsFont()->GetMaxCharHeight() + 2;
2130 Объявляет — FAudioStats& AudioStats = AudioDeviceStats.FindOrAdd(AudioDevice->DeviceID);
2131 Вызывает Canvas->DrawShadowedString(X, Y, TEXT("Active Sound Waves:"), GetStatsFont(), FLinearColor::Green)
2132 Обновляет Y операцией += с DebuggerTabWidth
2134 Операция — using FWaveInstancePair = TPair<const FAudioStats::FStatWaveInstanceInfo*, const FAudioStats::FStatSoundInfo*>;
2135 Объявляет — TArray<FWaveInstancePair> WaveInstances;
2136 Перебор — for (const FAudioStats::FStatSoundInfo& StatSoundInfo : AudioStats.StatSoundInfos)
2138   Перебор — for (const FAudioStats::FStatWaveInstanceInfo& WaveInstanceInfo : StatSoundInfo.WaveInstanceInfos)
2140     Если (WaveInstanceInfo.Volume >= MinDisplayVolume || WaveInstanceInfo.bPlayWhenSilent != 0)
2142       Вызывает WaveInstances.Emplace(&WaveInstanceInfo, &StatSoundInfo)
2147 Вызывает WaveInstances.Sort([](const FWaveInstancePair& A, const FWaveInstancePair& B) { return A.Key->InstanceIndex < B.Key->InstanceIndex; })
2149 Объявляет — const FColor BodyColor = GetBodyColor();
2150 Перебор — for (const FWaveInstancePair& WaveInstanceInfo : WaveInstances)
2152   Объявляет — UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(WaveInstanceInfo.Value->AudioComponentID);
2153   Объявляет — AActor* SoundOwner = AudioComponent ? AudioComponent->GetOwner() : nullptr;
2155   Объявляет — double CPUPercent = 0.;
2156   Объявляет — float RelativeRenderCost = 1.f;
2157   Если (WaveInstanceInfo.Key->DebugInfo.IsValid())
2159     Объявляет — FScopeLock Lock(&WaveInstanceInfo.Key->DebugInfo->CS);
2160     Записывает в CPUPercent значение 100. * WaveInstanceInfo.Key->DebugInfo->CPUCoreUtilization
2161     Записывает в RelativeRenderCost значение WaveInstanceInfo.Key->DebugInfo->RelativeRenderCost
2164   Объявляет — FString TheString = *FString::Printf(TEXT("%4i.    %6.2f  CPU:%5.2f%% RRC:%3.2f %s   Owner: %s   SoundClass: %s"), WaveInstanceInfo.Key->InstanceIndex, WaveInstanceInfo.Key->Volume, CPUPercent, RelativeRenderCost, *WaveInstanceInfo.Key->WaveInstanceName.ToString(), SoundOwner ? *SoundOwner->GetName() : TEXT("None"), *WaveInstanceInfo.Key->SoundClassName.ToString());
2172   Вызывает Canvas->DrawShadowedString(X, Y, *TheString, GetStatsFont(), WaveInstanceInfo.Key->bPlayWhenSilent == 0 ? BodyColor : FColor::Yellow)
2173   Обновляет Y операцией += с FontHeight
2176 Объявляет — const int32 ActiveInstances = WaveInstances.Num();
2178 Объявляет — const int32 Max = AudioDevice->GetMaxChannels() / 2;
2179 Объявляет — float f = FMath::Clamp<float>((float)(ActiveInstances - Max) / (float)Max, 0.f, 1.f);
2180 Объявляет — const int32 R = FMath::TruncToInt(f * 255);
2182 Если (ActiveInstances > Max)
2184   Записывает в f значение FMath::Clamp<float>((float)(Max - ActiveInstances) / (float)Max, 0.5f, 1.f)
2186 Иначе
2188   Записывает в f значение 1.0f
2190 Объявляет — const int32 G = FMath::TruncToInt(f * 255);
2191 Объявляет — const int32 B = 0;
2193 Вызывает Canvas->DrawShadowedString(X, Y, *FString::Printf(TEXT(" Total: %i"), ActiveInstances), GetStatsFont(), FColor(R, G, B))
2194 Обновляет Y операцией += с 2 * FontHeight
2196 Возвращает Y
```

<a id="sym-1317260"></a>

## Audio::FAudioDebugger::RenderStatWaves::__anon5f31fbd12302

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2147 · function

```
Audio::FAudioDebugger::RenderStatWaves::__anon5f31fbd12302(const FWaveInstancePair& A, const FWaveInstancePair& B)
```

Лямбда AST · строки 2147–2147

```
2147 Захват лямбды — []
2147 Возвращает A.Key->InstanceIndex < B.Key->InstanceIndex
```

<a id="sym-1317261"></a>

## Audio::FAudioDebugger::RenderStatStreaming

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2199 · function

```
int32 Audio::FAudioDebugger::RenderStatStreaming(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation,const FRotator * ViewRotation)
```

AST · строки 2199–2208

```
2201 Объявляет — FAudioDevice* AudioDevice = nullptr;
2202 Если (!DebugShouldRenderStat(World, Canvas, bDebugSoundsForAllViewsEnabled, DebugStatNames::AudioStreaming, &AudioDevice))
2204   Возвращает Y
2207 Возвращает IStreamingManager::Get().GetAudioStreamingManager().RenderStatAudioStreaming(World, Viewport, Canvas, X, Y, ViewLocation, ViewRotation)
```

<a id="sym-1317262"></a>

## Audio::FAudioDebugger::RemoveDevice

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2210 · function

```
void Audio::FAudioDebugger::RemoveDevice(const FAudioDevice & AudioDevice)
```

AST · строки 2210–2214

```
2212 Вызывает AudioDeviceStats.Remove(AudioDevice.DeviceID)
2213 Вызывает AudioDeviceStats_AudioThread.Remove(AudioDevice.DeviceID)
```

<a id="sym-1317263"></a>

## Audio::FAudioDebugger::ClearStats

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2221 · function

```
void Audio::FAudioDebugger::ClearStats(const FName StatsToClear,UWorld * InWorld)
```

AST · строки 2221–2241

```
2223 Если (!GEngine)
2225   Завершает вызов без значения
2228 Если (FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager())
2230   Объявляет — Audio::FAudioDebugger& DebuggerInstance = DeviceManager->GetDebugger();
2231   Вызывает DeviceManager->IterateOverAllDevices( [&DebuggerInstance, World = InWorld, ClearedStats = StatsToClear](FDeviceId DeviceId, const FAudioDevice* AudioDevice) { if (!World || World->GetAudioDevice().GetDeviceID() == DeviceId) { DebuggerInstance.ClearStats(DeviceId, ClearedStats); } } )
```

<a id="sym-1317264"></a>

## Audio::FAudioDebugger::ClearStats::__anon5f31fbd12402

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2233 · function

```
Audio::FAudioDebugger::ClearStats::__anon5f31fbd12402(FDeviceId DeviceId, const FAudioDevice* AudioDevice)
```

Лямбда AST · строки 2233–2238

```
2232 Захват лямбды — [&DebuggerInstance, World = InWorld, ClearedStats = StatsToClear]
2234 Если (!World || World->GetAudioDevice().GetDeviceID() == DeviceId)
2236   Вызывает DebuggerInstance.ClearStats(DeviceId, ClearedStats)
```

<a id="sym-1317265"></a>

## Audio::FAudioDebugger::ClearStats

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2243 · function

```
void Audio::FAudioDebugger::ClearStats(FDeviceId DeviceId,const FName StatToClear)
```

AST · строки 2243–2264

```
2245 Если (IsInGameThread())
2247   Объявляет — FAudioStats& Stats = AudioDeviceStats.FindOrAdd(DeviceId);
2248   Вызывает Stats.EnabledStats.Remove(StatToClear)
2251 Если (!IsInAudioThread())
2253   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.ClearStats"), STAT_AudioClearStats, STATGROUP_TaskGraphTasks)
2255   Вызывает FAudioThread::RunCommandOnAudioThread([this, DeviceId, StatToClear]() { ClearStats(DeviceId, StatToClear); }, GET_STATID(STAT_AudioClearStats))
2259   Завершает вызов без значения
2262 Объявляет — FAudioStats_AudioThread& Stats = AudioDeviceStats_AudioThread.FindOrAdd(DeviceId);
2263 Вызывает Stats.RequestedStats.Remove(StatToClear)
```

<a id="sym-1317266"></a>

## Audio::FAudioDebugger::ClearStats::__anon5f31fbd12502

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2256 · function

```
Audio::FAudioDebugger::ClearStats::__anon5f31fbd12502()
```

Лямбда AST · строки 2256–2258

```
2255 Захват лямбды — [this, DeviceId, StatToClear]
2257 Вызывает ClearStats(DeviceId, StatToClear)
```

<a id="sym-1317267"></a>

## Audio::FAudioDebugger::SetStats

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2266 · function

```
void Audio::FAudioDebugger::SetStats(const TSet<FName> & StatsToSet,UWorld * InWorld)
```

AST · строки 2266–2286

```
2268 Если (!GEngine)
2270   Завершает вызов без значения
2273 Если (FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager())
2275   Объявляет — Audio::FAudioDebugger& DebuggerInstance = DeviceManager->GetDebugger();
2276   Вызывает DeviceManager->IterateOverAllDevices( [&DebuggerInstance, World = InWorld, StatsSet = StatsToSet](FDeviceId DeviceId, const FAudioDevice* AudioDevice) { if (!World || World->GetAudioDevice().GetDeviceID() == DeviceId) { DebuggerInstance.SetStats(DeviceId, StatsSet); } } )
```

<a id="sym-1317268"></a>

## Audio::FAudioDebugger::SetStats::__anon5f31fbd12602

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2278 · function

```
Audio::FAudioDebugger::SetStats::__anon5f31fbd12602(FDeviceId DeviceId, const FAudioDevice* AudioDevice)
```

Лямбда AST · строки 2278–2283

```
2277 Захват лямбды — [&DebuggerInstance, World = InWorld, StatsSet = StatsToSet]
2279 Если (!World || World->GetAudioDevice().GetDeviceID() == DeviceId)
2281   Вызывает DebuggerInstance.SetStats(DeviceId, StatsSet)
```

<a id="sym-1317269"></a>

## Audio::FAudioDebugger::SetStats

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2288 · function

```
void Audio::FAudioDebugger::SetStats(FDeviceId DeviceId,const TSet<FName> & StatsToSet)
```

AST · строки 2288–2311

```
2290 Если (IsInGameThread())
2292   Объявляет — FAudioStats& Stats = AudioDeviceStats.FindOrAdd(DeviceId);
2294   Вызывает Stats.EnabledStats.Append(StatsToSet)
2297 Если (!IsInAudioThread())
2299   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetStats"), STAT_AudioSetStats, STATGROUP_TaskGraphTasks)
2301   Вызывает FAudioThread::RunCommandOnAudioThread([this, DeviceId, StatsToSet]() { SetStats(DeviceId, StatsToSet); }, GET_STATID(STAT_AudioSetStats))
2305   Завершает вызов без значения
2308 Объявляет — FAudioStats_AudioThread& Stats = AudioDeviceStats_AudioThread.FindOrAdd(DeviceId);
2310 Вызывает Stats.RequestedStats.Append(StatsToSet)
```

<a id="sym-1317270"></a>

## Audio::FAudioDebugger::SetStats::__anon5f31fbd12702

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2302 · function

```
Audio::FAudioDebugger::SetStats::__anon5f31fbd12702()
```

Лямбда AST · строки 2302–2304

```
2301 Захват лямбды — [this, DeviceId, StatsToSet]
2303 Вызывает SetStats(DeviceId, StatsToSet)
```

<a id="sym-1317271"></a>

## Audio::FAudioDebugger::PostStatModulatorHelp

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2317 · function

```
bool Audio::FAudioDebugger::PostStatModulatorHelp(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream)
```

AST · строки 2317–2340

```
2320 Если (!ViewportClient)
2322   Возвращает false
2325 Если (FAudioDevice* AudioDevice = World->GetAudioDeviceRaw())
2327   Если (AudioDevice->IsModulationPluginEnabled())
2329     Если (IAudioModulationManager* Modulation = AudioDevice->ModulationInterface.Get())
2331       Если (!Modulation->OnPostHelp(ViewportClient, Stream))
2333         Возвращает false
2339 Возвращает true
```

<a id="sym-1317272"></a>

## Audio::FAudioDebugger::SendUpdateResultsToGameThread

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2342 · function

```
void Audio::FAudioDebugger::SendUpdateResultsToGameThread(const FAudioDevice & AudioDevice,const int32 FirstActiveIndex)
```

AST · строки 2342–2474

```
2344 Вызывает check(IsInAudioThread())
2346 Объявляет — FAudioStats_AudioThread* Stats_AudioThread = AudioDeviceStats_AudioThread.Find(AudioDevice.DeviceID);
2347 Если (!Stats_AudioThread)
2349   Завершает вызов без значения
2352 Объявляет — TArray<FAudioStats::FStatSoundInfo> StatSoundInfos;
2353 Объявляет — TArray<FAudioStats::FStatSoundMix> StatSoundMixes;
2355 Объявляет — const TSet<FName> RequestedStats = Stats_AudioThread->RequestedStats;
2356 Объявляет — TMap<FActiveSound*, int32> ActiveSoundToInfoIndex;
2358 Объявляет — const bool bDebug = RequestedStats.Contains(DebugStatNames::DebugSounds);
2360 Если (RequestedStats.Contains(DebugStatNames::Sounds) || RequestedStats.Contains(DebugStatNames::SoundCues) || RequestedStats.Contains(DebugStatNames::SoundMixes) || RequestedStats.Contains(DebugStatNames::SoundWaves))
2363   Перебор — for (FActiveSound* ActiveSound : AudioDevice.GetActiveSounds())
2365     Если (USoundBase* SoundBase = ActiveSound->GetSound())
2367       Если (!bDebug || ActiveSound->GetSound()->bDebug)
2369         Вызывает ActiveSoundToInfoIndex.Add(ActiveSound, StatSoundInfos.AddDefaulted())
2370         Объявляет — FAudioStats::FStatSoundInfo& StatSoundInfo = StatSoundInfos.Last();
2371         Записывает в StatSoundInfo.SoundName значение SoundBase->GetName()
2372         Записывает в StatSoundInfo.SoundPath значение SoundBase->GetPathName()
2373         Записывает в StatSoundInfo.Distance значение 0.f
2374         Если (ActiveSound->bAllowSpatialization)
2376           Записывает в StatSoundInfo.Distance значение AudioDevice.GetDistanceToNearestListener(ActiveSound->Transform.GetTranslation())
2378         Записывает в StatSoundInfo.PlaybackTime значение ActiveSound->PlaybackTime
2379         Записывает в StatSoundInfo.Priority значение ActiveSound->GetConcurrencyPriority()
2380         Записывает в StatSoundInfo.PlaybackTimeNonVirtualized значение ActiveSound->PlaybackTimeNonVirtualized
2382         Записывает в StatSoundInfo.Volume значение 0.0f
2383         Перебор — for (const TPair<UPTRINT, FWaveInstance*>& Pair : ActiveSound->GetWaveInstances())
2385           Записывает в StatSoundInfo.Volume значение FMath::Max(StatSoundInfo.Volume, Pair.Value->GetVolumeWithDistanceAndOcclusionAttenuation() * Pair.Value->GetDynamicVolume())
2388         Если (USoundClass* SoundClass = ActiveSound->GetSoundClass())
2390           Записывает в StatSoundInfo.SoundClassName значение SoundClass->GetFName()
2393         Иначе
2395           Записывает в StatSoundInfo.SoundClassName значение NAME_None
2398         Записывает в StatSoundInfo.Transform значение ActiveSound->Transform
2399         Записывает в StatSoundInfo.AudioComponentID значение ActiveSound->GetAudioComponentID()
2401         Если (bAttenuationVisualizeEnabledCVar && ActiveSound->GetSound()->bDebug)
2403           Вызывает ActiveSound->CollectAttenuationShapesForVisualization(StatSoundInfo.ShapeDetailsMap)
2410   Объявляет — const TArray<FWaveInstance*>& WaveInstances = AudioDevice.GetActiveWaveInstances();
2411   Объявляет — auto WaveInstanceSourceMap = AudioDevice.GetWaveInstanceSourceMap();
2412   Цикл — for (int32 InstanceIndex = FirstActiveIndex; InstanceIndex < WaveInstances.Num(); ++InstanceIndex)
2414     Объявляет — const FWaveInstance* WaveInstance = WaveInstances[InstanceIndex];
2415     Объявляет — const FActiveSound* ActiveSound = WaveInstance->ActiveSound;
2416     Вызывает check(ActiveSound)
2418     Если (const int32* SoundInfoIndex = ActiveSoundToInfoIndex.Find(ActiveSound))
2420       Объявляет — const USoundClass* SoundClass = ActiveSound->GetSoundClass();
2421       Если (const USoundClass* WaveSoundClass = WaveInstance->SoundClass)
2423         Записывает в SoundClass значение WaveSoundClass
2426       Объявляет — FAudioStats::FStatWaveInstanceInfo WaveInstanceInfo;
2427       Объявляет — FSoundSource* Source = WaveInstanceSourceMap.FindRef(WaveInstance);
2428       Записывает в WaveInstanceInfo.Description значение Source ? Source->Describe(RequestedStats.Contains(DebugStatNames::LongSoundNames)) : FString("No source")
2429       Записывает в WaveInstanceInfo.Volume значение WaveInstance->GetVolumeWithDistanceAndOcclusionAttenuation() * WaveInstance->GetDynamicVolume()
2430       Записывает в WaveInstanceInfo.InstanceIndex значение InstanceIndex
2431       Записывает в WaveInstanceInfo.WaveInstanceName значение *WaveInstance->GetName()
2432       Записывает в WaveInstanceInfo.bPlayWhenSilent значение ActiveSound->IsPlayWhenSilent() ? 1 : 0
2433       Записывает в WaveInstanceInfo.DebugInfo значение Source ? Source->DebugInfo : WaveInstanceInfo.DebugInfo
2434       Записывает в WaveInstanceInfo.SoundClassName значение SoundClass ? SoundClass->GetFName() : NAME_None
2435       Вызывает StatSoundInfos[*SoundInfoIndex].WaveInstanceInfos.Add(MoveTemp(WaveInstanceInfo))
2440 Если (RequestedStats.Contains(DebugStatNames::SoundMixes))
2442   Если (const FAudioEffectsManager* Effects = AudioDevice.GetEffects())
2444     Объявляет — const USoundMix* CurrentEQMix = Effects->GetCurrentEQMix();
2446     Перебор — for (const TPair<USoundMix*, FSoundMixState>& SoundMixPair : AudioDevice.GetSoundMixModifiers())
2448       Вызывает StatSoundMixes.AddDefaulted()
2449       Объявляет — FAudioStats::FStatSoundMix& StatSoundMix = StatSoundMixes.Last();
2450       Записывает в StatSoundMix.MixName значение SoundMixPair.Key->GetName()
2451       Записывает в StatSoundMix.InterpValue значение SoundMixPair.Value.InterpValue
2452       Записывает в StatSoundMix.RefCount значение SoundMixPair.Value.ActiveRefCount + SoundMixPair.Value.PassiveRefCount
2453       Записывает в StatSoundMix.bIsCurrentEQ значение (SoundMixPair.Key == CurrentEQMix)
2458 Вызывает DECLARE_CYCLE_STAT(TEXT("FGameThreadAudioTask.AudioSendResults"), STAT_AudioSendResults, STATGROUP_TaskGraphTasks)
2460 Объявляет — const uint32 AudioDeviceID = AudioDevice.DeviceID;
2462 Объявляет — TArray<FTransform> ListenerTransforms;
2463 Перебор — for (const FListener& Listener : AudioDevice.GetListeners())
2465   Вызывает ListenerTransforms.Add(Listener.Transform)
2467 Вызывает FAudioThread::RunCommandOnGameThread([AudioDeviceID, ListenerTransforms, StatSoundInfos, StatSoundMixes]() { FAudioStats& Stats = AudioDeviceStats.FindOrAdd(AudioDeviceID); Stats.ListenerTransforms = ListenerTransforms; Stats.StatSoundInfos = StatSoundInfos; Stats.StatSoundMixes = StatSoundMixes; }, GET_STATID(STAT_AudioSendResults))
```

<a id="sym-1317273"></a>

## Audio::FAudioDebugger::SendUpdateResultsToGameThread::__anon5f31fbd12802

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2468 · function

```
Audio::FAudioDebugger::SendUpdateResultsToGameThread::__anon5f31fbd12802()
```

Лямбда AST · строки 2468–2473

```
2467 Захват лямбды — [AudioDeviceID, ListenerTransforms, StatSoundInfos, StatSoundMixes]
2469 Объявляет — FAudioStats& Stats = AudioDeviceStats.FindOrAdd(AudioDeviceID);
2470 Записывает в Stats.ListenerTransforms значение ListenerTransforms
2471 Записывает в Stats.StatSoundInfos значение StatSoundInfos
2472 Записывает в Stats.StatSoundMixes значение StatSoundMixes
```

<a id="sym-1317274"></a>

## Audio::FAudioDebugger::UpdateAudibleInactiveSounds

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2476 · function

```
void Audio::FAudioDebugger::UpdateAudibleInactiveSounds(const uint32 FirstActiveIndex,const TArray<FWaveInstance * > & WaveInstances)
```

AST · строки 2476–2492

```
2478 Ветка препроцессора — #if STATS
2479   Объявляет — uint32 AudibleInactiveSounds = 0;
2481   Цикл — for (uint32 InstanceIndex = 0; InstanceIndex < FirstActiveIndex; ++InstanceIndex)
2483     Объявляет — const FWaveInstance* WaveInstance = WaveInstances[InstanceIndex];
2484     Объявляет — const float WaveInstanceVol = WaveInstance->GetVolumeWithDistanceAndOcclusionAttenuation() * WaveInstance->GetDynamicVolume();
2485     Если (WaveInstanceVol > MinDisplayVolume)
2487       Операция — AudibleInactiveSounds++
2490   Вызывает SET_DWORD_STAT(STAT_AudibleWavesDroppedDueToPriority, AudibleInactiveSounds)
```

<a id="sym-1317275"></a>

## Audio::FAudioDebugger::ClearMutesAndSolos

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2494 · function

```
void Audio::FAudioDebugger::ClearMutesAndSolos()
```

AST · строки 2494–2510

```
2496 Вызывает ExplicitlySoloedSubmixes.Reset()
2497 Вызывает ExplicitlyMutedSubmixes.Reset()
2499 Вызывает ExecuteCmdOnAudioThread([this] { DebugNames.MuteSoundClass.Empty(); DebugNames.MuteSoundCue.Empty(); DebugNames.MuteSoundWave.Empty(); DebugNames.MuteSubmix.Empty(); DebugNames.SoloSoundClass.Empty(); DebugNames.SoloSoundCue.Empty(); DebugNames.SoloSoundWave.Empty(); DebugNames.SoloSubmix.Empty(); })
```

<a id="sym-1317276"></a>

## Audio::FAudioDebugger::ClearMutesAndSolos::__anon5f31fbd12902

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2500 · function

```
Audio::FAudioDebugger::ClearMutesAndSolos::__anon5f31fbd12902
```

Лямбда AST · строки 2500–2509

```
2499 Захват лямбды — [this]
2501 Вызывает DebugNames.MuteSoundClass.Empty()
2502 Вызывает DebugNames.MuteSoundCue.Empty()
2503 Вызывает DebugNames.MuteSoundWave.Empty()
2504 Вызывает DebugNames.MuteSubmix.Empty()
2505 Вызывает DebugNames.SoloSoundClass.Empty()
2506 Вызывает DebugNames.SoloSoundCue.Empty()
2507 Вызывает DebugNames.SoloSoundWave.Empty()
2508 Вызывает DebugNames.SoloSubmix.Empty()
```

<a id="sym-1317277"></a>

## Audio::FAudioDebugger::IsMuteOrSoloActive

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2512 · function

```
bool Audio::FAudioDebugger::IsMuteOrSoloActive() const
```

AST · строки 2512–2522

```
2514 Возвращает !DebugNames.MuteSoundClass.IsEmpty() || !DebugNames.MuteSoundCue.IsEmpty() || !DebugNames.MuteSoundWave.IsEmpty() || !DebugNames.MuteSubmix.IsEmpty() || !DebugNames.SoloSoundClass.IsEmpty() || !DebugNames.SoloSoundCue.IsEmpty() || !DebugNames.SoloSoundWave.IsEmpty() || !DebugNames.SoloSubmix.IsEmpty()
```

<a id="sym-1317278"></a>

## Audio::FAudioDebugger::IsSubmixMuteOrSoloActive

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2524 · function

```
bool Audio::FAudioDebugger::IsSubmixMuteOrSoloActive() const
```

AST · строки 2524–2528

```
2526 Возвращает !DebugNames.SoloSubmix.IsEmpty() || !DebugNames.MuteSubmix.IsEmpty()
```

<a id="sym-1317279"></a>

## Audio::FAudioDebugger::ToggleSoloSubmixChain

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2530 · function

```
void Audio::FAudioDebugger::ToggleSoloSubmixChain(const FName InSubmixName)
```

AST · строки 2530–2535

```
2532 Вызывает ensure(IsInGameThread())
2534 Вызывает SetSoloSubmixChain(InSubmixName, !IsSubmixExplicitlySoloed(InSubmixName))
```

<a id="sym-1317280"></a>

## Audio::FAudioDebugger::SetSoloSubmixChain

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2537 · function

```
void Audio::FAudioDebugger::SetSoloSubmixChain(const FName InSubmixName,const bool bInSolo)
```

AST · строки 2537–2551

```
2539 Вызывает ensure(IsInGameThread())
2541 Если (bInSolo)
2543   Вызывает ExplicitlySoloedSubmixes.Add(InSubmixName)
2545 Иначе
2547   Вызывает ExplicitlySoloedSubmixes.Remove(InSubmixName)
2550 Вызывает RefreshComputedSubmixMuteSoloChain()
```

<a id="sym-1317281"></a>

## Audio::FAudioDebugger::ToggleMuteSubmix

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2553 · function

```
void Audio::FAudioDebugger::ToggleMuteSubmix(const FName InSubmixName)
```

AST · строки 2553–2558

```
2555 Вызывает ensure(IsInGameThread())
2557 Вызывает SetMuteSubmix(InSubmixName, !IsSubmixExplicitlyMuted(InSubmixName))
```

<a id="sym-1317282"></a>

## Audio::FAudioDebugger::SetMuteSubmix

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2560 · function

```
void Audio::FAudioDebugger::SetMuteSubmix(const FName InSubmixName,const bool bInMute)
```

AST · строки 2560–2574

```
2562 Вызывает ensure(IsInGameThread())
2564 Если (bInMute)
2566   Вызывает ExplicitlyMutedSubmixes.Add(InSubmixName)
2568 Иначе
2570   Вызывает ExplicitlyMutedSubmixes.Remove(InSubmixName)
2573 Вызывает RefreshComputedSubmixMuteSoloChain()
```

<a id="sym-1317283"></a>

## Audio::FAudioDebugger::ClearSubmixMuteSoloState

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2576 · function

```
void Audio::FAudioDebugger::ClearSubmixMuteSoloState()
```

AST · строки 2576–2588

```
2578 Вызывает ensure(IsInGameThread())
2580 Вызывает ExplicitlySoloedSubmixes.Reset()
2581 Вызывает ExplicitlyMutedSubmixes.Reset()
2583 Вызывает ExecuteCmdOnAudioThread([this] { DebugNames.SoloSubmix.Empty(); DebugNames.MuteSubmix.Empty(); })
```

<a id="sym-1317284"></a>

## Audio::FAudioDebugger::ClearSubmixMuteSoloState::__anon5f31fbd12a02

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2584 · function

```
Audio::FAudioDebugger::ClearSubmixMuteSoloState::__anon5f31fbd12a02
```

Лямбда AST · строки 2584–2587

```
2583 Захват лямбды — [this]
2585 Вызывает DebugNames.SoloSubmix.Empty()
2586 Вызывает DebugNames.MuteSubmix.Empty()
```

<a id="sym-1317285"></a>

## Audio::FAudioDebugger::IsSubmixExplicitlySoloed

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2590 · function

```
bool Audio::FAudioDebugger::IsSubmixExplicitlySoloed(const FName InSubmixName) const
```

AST · строки 2590–2595

```
2592 Вызывает ensure(IsInGameThread())
2594 Возвращает ExplicitlySoloedSubmixes.Contains(InSubmixName)
```

<a id="sym-1317286"></a>

## Audio::FAudioDebugger::IsSubmixExplicitlyMuted

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2597 · function

```
bool Audio::FAudioDebugger::IsSubmixExplicitlyMuted(const FName InSubmixName) const
```

AST · строки 2597–2602

```
2599 Вызывает ensure(IsInGameThread())
2601 Возвращает ExplicitlyMutedSubmixes.Contains(InSubmixName)
```

<a id="sym-1317287"></a>

## Audio::FAudioDebugger::CollectSubmixHierarchyNames

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2604 · function

```
void Audio::FAudioDebugger::CollectSubmixHierarchyNames(const TObjectPtr<USoundSubmix> & InSubmix,const TObjectPtr<USoundSubmix> & InMainSubmix,const TObjectPtr<USoundSubmix> & InBaseDefaultSubmix,TSet<FName> & OutNames) const
```

AST · строки 2604–2691

```
2609 Если (InSubmix == nullptr)
2611   Завершает вызов без значения
2618 Объявляет — TObjectPtr<USoundSubmixBase> Ancestor = InSubmix;
2619 Цикл с условием — while (Ancestor)
2621   Объявляет — const FName AncestorName = Ancestor->GetFName();
2623   Объявляет — bool bAlreadyInSet = false;
2624   Вызывает OutNames.Add(AncestorName, &bAlreadyInSet)
2626   Если (bAlreadyInSet)
2628     Выходит из ближайшего цикла или switch — break;
2631   Объявляет — const TObjectPtr<USoundSubmixWithParentBase> Parented = Cast<USoundSubmixWithParentBase>(Ancestor);
2632   Если (Parented == nullptr)
2634     Выходит из ближайшего цикла или switch — break;
2638   Если (Parented->ParentSubmix)
2640     Записывает в Ancestor значение Parented->ParentSubmix
2648   Иначе
2648     Если (Parented->IsDynamic(true))
2650       Выходит из ближайшего цикла или switch — break;
2653     Иначе
2653       Если (InBaseDefaultSubmix && Ancestor != InBaseDefaultSubmix)
2655         Записывает в Ancestor значение InBaseDefaultSubmix
2657       Иначе
2657         Если (InMainSubmix && Ancestor != InMainSubmix)
2659           Записывает в Ancestor значение InMainSubmix
2662         Иначе
2664           Выходит из ближайшего цикла или switch — break;
2669 Объявляет — TArray<TObjectPtr<USoundSubmixBase>> Stack;
2670 Вызывает Stack.Add(InSubmix)
2672 Цикл с условием — while (Stack.Num() > 0)
2674   Объявляет — const TObjectPtr<USoundSubmixBase> Node = Stack.Pop();
2675   Перебор — for (const TObjectPtr<USoundSubmixBase>& Child : Node->ChildSubmixes)
2677     Если (Child == nullptr)
2679       Переходит к следующей итерации — continue;
2682     Объявляет — bool bAlreadyInSet = false;
2683     Вызывает OutNames.Add(Child->GetFName(), &bAlreadyInSet)
2685     Если (!bAlreadyInSet)
2687       Вызывает Stack.Add(Child)
```

<a id="sym-1317288"></a>

## Audio::FAudioDebugger::RefreshComputedSubmixMuteSoloChain

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2693 · function

```
void Audio::FAudioDebugger::RefreshComputedSubmixMuteSoloChain()
```

AST · строки 2693–2722

```
2696 Объявляет — const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>();
2698 Объявляет — TObjectPtr<USoundSubmix> MainSubmix = nullptr;
2699 Объявляет — TObjectPtr<USoundSubmix> BaseDefaultSubmix = nullptr;
2701 Если (AudioSettings != nullptr)
2703   Записывает в MainSubmix значение Cast<USoundSubmix>(AudioSettings->MasterSubmix.TryLoad())
2705   Если (AudioSettings->BaseDefaultSubmix.IsValid())
2707     Записывает в BaseDefaultSubmix значение Cast<USoundSubmix>(AudioSettings->BaseDefaultSubmix.TryLoad())
2711 Объявляет — TSet<FName> ComputedSoloNames;
2712 Вызывает ProcessExplicitlySoloedSubmixChains(MainSubmix, BaseDefaultSubmix, ComputedSoloNames)
2713 Вызывает ProcessExplicitlySoloedMainSubmixChains(MainSubmix, BaseDefaultSubmix, ComputedSoloNames)
2715 Объявляет — TSet<FName> ComputedMuteNames = ExplicitlyMutedSubmixes.Difference(ExplicitlySoloedSubmixes);
2717 Вызывает ExecuteCmdOnAudioThread([this, ComputedSoloNames = MoveTemp(ComputedSoloNames), ComputedMuteNames = MoveTemp(ComputedMuteNames)] { DebugNames.SoloSubmix = ComputedSoloNames.Array(); DebugNames.MuteSubmix = ComputedMuteNames.Array(); })
```

<a id="sym-1317289"></a>

## Audio::FAudioDebugger::RefreshComputedSubmixMuteSoloChain::__anon5f31fbd12b02

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2718 · function

```
Audio::FAudioDebugger::RefreshComputedSubmixMuteSoloChain::__anon5f31fbd12b02
```

Лямбда AST · строки 2718–2721

```
2717 Захват лямбды — [this, ComputedSoloNames = MoveTemp(ComputedSoloNames), ComputedMuteNames = MoveTemp(ComputedMuteNames)]
2719 Записывает в DebugNames.SoloSubmix значение ComputedSoloNames.Array()
2720 Записывает в DebugNames.MuteSubmix значение ComputedMuteNames.Array()
```

<a id="sym-1317290"></a>

## Audio::FAudioDebugger::ProcessExplicitlySoloedSubmixChains

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2724 · function

```
void Audio::FAudioDebugger::ProcessExplicitlySoloedSubmixChains(const TObjectPtr<USoundSubmix> & InMainSubmix,const TObjectPtr<USoundSubmix> & InBaseDefaultSubmix,TSet<FName> & OutComputedSoloNames)
```

AST · строки 2724–2742

```
2729 Перебор — for (const FName& SoloedName : ExplicitlySoloedSubmixes)
2731   Объявляет — const TObjectPtr<USoundSubmix> Submix = FindSubmixByName(SoloedName);
2732   Если (Submix == nullptr)
2734     Переходит к следующей итерации — continue;
2738   Вызывает OutComputedSoloNames.Add(SoloedName)
2740   Вызывает AddImplicitSolosFromHierarchy(Submix, InMainSubmix, InBaseDefaultSubmix, OutComputedSoloNames)
```

<a id="sym-1317291"></a>

## Audio::FAudioDebugger::ProcessExplicitlySoloedMainSubmixChains

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2744 · function

```
void Audio::FAudioDebugger::ProcessExplicitlySoloedMainSubmixChains(const TObjectPtr<USoundSubmix> & InMainSubmix,const TObjectPtr<USoundSubmix> & InBaseDefaultSubmix,TSet<FName> & OutComputedSoloNames)
```

AST · строки 2744–2791

```
2750 Объявляет — const FName MainSubmixName = InMainSubmix ? InMainSubmix->GetFName() : NAME_None;
2751 Объявляет — const FName BaseDefaultSubmixName = InBaseDefaultSubmix ? InBaseDefaultSubmix->GetFName() : NAME_None;
2753 Объявляет — const bool bExplicitlySoloedMainOrBaseDefault = ExplicitlySoloedSubmixes.Contains(MainSubmixName) || ExplicitlySoloedSubmixes.Contains(BaseDefaultSubmixName);
2756 Если (!bExplicitlySoloedMainOrBaseDefault)
2758   Завершает вызов без значения
2763 Цикл — for (TObjectIterator<USoundSubmix> It; It; ++It)
2765   Объявляет — const TObjectPtr<USoundSubmix> Submix = *It;
2766   Если (Submix == nullptr || OutComputedSoloNames.Contains(Submix->GetFName()))
2768     Переходит к следующей итерации — continue;
2772   Если (Submix->ParentSubmix != nullptr || Submix->IsDynamic(true))
2774     Переходит к следующей итерации — continue;
2777   Объявляет — const FName SubmixName = Submix->GetFName();
2780   Объявляет — const bool bRoutesToBaseDefault = BaseDefaultSubmixName != NAME_None && SubmixName != BaseDefaultSubmixName;
2781   Объявляет — const FName ImplicitParentName = bRoutesToBaseDefault ? BaseDefaultSubmixName : MainSubmixName;
2784   Если (!OutComputedSoloNames.Contains(ImplicitParentName))
2786     Переходит к следующей итерации — continue;
2789   Вызывает AddImplicitSolosFromHierarchy(Submix, InMainSubmix, InBaseDefaultSubmix, OutComputedSoloNames)
```

<a id="sym-1317292"></a>

## Audio::FAudioDebugger::AddImplicitSolosFromHierarchy

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2793 · function

```
void Audio::FAudioDebugger::AddImplicitSolosFromHierarchy(const TObjectPtr<USoundSubmix> & InSubmix,const TObjectPtr<USoundSubmix> & InMainSubmix,const TObjectPtr<USoundSubmix> & InBaseDefaultSubmix,TSet<FName> & OutComputedSoloNames)
```

AST · строки 2793–2810

```
2798 Объявляет — TSet<FName> HierarchyNames;
2799 Вызывает CollectSubmixHierarchyNames(InSubmix, InMainSubmix, InBaseDefaultSubmix, HierarchyNames)
2801 Перебор — for (const FName& Name : HierarchyNames)
2805   Если (!ExplicitlyMutedSubmixes.Contains(Name) || ExplicitlySoloedSubmixes.Contains(Name))
2807     Вызывает OutComputedSoloNames.Add(Name)
```

<a id="sym-1317293"></a>

## Audio::FAudioDebugger::LogSubtitle

Source/Runtime/Engine/Private/AudioDebug.cpp, строка 2812 · function

```
void Audio::FAudioDebugger::LogSubtitle(const TCHAR * InCmd,USoundWave & InSoundWave)
```

AST · строки 2812–2839

```
2814 Объявляет — const bool bLogSubtitle = FParse::Param(InCmd, TEXT("LogSubtitle"));
2815 Если (bLogSubtitle)
2817   Объявляет — FString Subtitle;
2818   Цикл — for (int32 i = 0; i < InSoundWave.Subtitles.Num(); i++)
2820     Обновляет Subtitle операцией += с InSoundWave.Subtitles[i].Text.ToString()
2823   Если (Subtitle.Len() == 0)
2825     Записывает в Subtitle значение InSoundWave.SpokenText_DEPRECATED
2828   Если (Subtitle.Len() == 0)
2830     Записывает в Subtitle значение "<NO SUBTITLE>"
2833   Вызывает UE_LOGF(LogAudio, Display, "Subtitle:  %ls", *Subtitle)
2834   Ветка препроцессора — #if WITH_EDITORONLY_DATA
2835     Вызывает UE_LOGF(LogAudio, Display, "Comment:   %ls", *InSoundWave.Comment)
2837   Вызывает UE_LOGF(LogAudio, Display, "Mature:    %ls", InSoundWave.bMature ? TEXT("Yes") : TEXT("No"))
```

<a id="sym-1317294"></a>

## ICompressedAudioInfo::ConformDecodeSize

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 57 · function

```
int32 ICompressedAudioInfo::ConformDecodeSize(int32 InMaxDesiredDecodeSizeInFrames)
```

AST · строки 57–79

```
60 Объявляет — static constexpr int32 DefaultMinDecodeSizeInFrames = 128;
66 Объявляет — static constexpr int32 DecodeSizeQuantizationInFrames = 128;
68 Операция — static_assert(DefaultMinDecodeSizeInFrames >= DecodeSizeQuantizationInFrames, "Min decode size less than decode size quantization");
69 Операция — static_assert((DefaultMinDecodeSizeInFrames % DecodeSizeQuantizationInFrames) == 0, "Min decode size must be equally divisible by decode size quantization");
71 Записывает в InMaxDesiredDecodeSizeInFrames значение FMath::Max(InMaxDesiredDecodeSizeInFrames, DefaultMinDecodeSizeInFrames)
72 Объявляет — const int32 QuantizedDecodeSizeInFrames = (InMaxDesiredDecodeSizeInFrames / DecodeSizeQuantizationInFrames) * DecodeSizeQuantizationInFrames;
73 Объявляет — const int32 ConformedDecodeSizeInFrames = FMath::Max(QuantizedDecodeSizeInFrames, DefaultMinDecodeSizeInFrames);
75 Вызывает check((ConformedDecodeSizeInFrames % QuantizedDecodeSizeInFrames) == 0)
76 Вызывает check(ConformedDecodeSizeInFrames > 0)
78 Возвращает ConformedDecodeSizeInFrames
```

<a id="sym-1317295"></a>

## IStreamedCompressedInfo::IStreamedCompressedInfo

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 81 · function

```
IStreamedCompressedInfo::IStreamedCompressedInfo()
```

AST · строки 81–101

```
82 Инициализирует — : bIsStreaming(false) , SrcBufferData(nullptr) , SrcBufferDataSize(0) , SrcBufferOffset(0) , AudioDataOffset(0) , AudioDataChunkIndex(0) , TrueSampleCount(0) , CurrentSampleCount(0) , NumChannels(0) , MaxFrameSizeSamples(0) , SampleStride(0) , LastPCMByteSize(0) , LastPCMOffset(0) , bStoringEndOfFile(false) , CurrentChunkIndex(0) , SrcBufferPadding(0) , StreamSeekBlockIndex(INDEX_NONE) , StreamSeekBlockOffset(0)
100 Пустое тело функции.
```

<a id="sym-1317296"></a>

## IStreamedCompressedInfo::~IStreamedCompressedInfo

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 103 · prototype

```
IStreamedCompressedInfo::~IStreamedCompressedInfo()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1317297"></a>

## IStreamedCompressedInfo::Read

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 105 · function

```
uint32 IStreamedCompressedInfo::Read(void * OutBuffer,uint32 DataSize)
```

AST · строки 105–114

```
107 Объявляет — uint32 BytesToRead = FMath::Min(DataSize, SrcBufferDataSize - SrcBufferOffset);
108 Если (BytesToRead > 0)
110   Вызывает FMemory::Memcpy(OutBuffer, SrcBufferData + SrcBufferOffset, BytesToRead)
111   Обновляет SrcBufferOffset операцией += с BytesToRead
113 Возвращает BytesToRead
```

<a id="sym-1317298"></a>

## IStreamedCompressedInfo::ReadCompressedInfo

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 116 · function

```
bool IStreamedCompressedInfo::ReadCompressedInfo(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,FSoundQualityInfo * QualityInfo)
```

AST · строки 116–142

```
118 Вызывает check(!SrcBufferData)
120 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioStreamedDecompressTime)
123 Если (!ParseHeader(InSrcBufferData, InSrcBufferDataSize, QualityInfo))
125   Вызывает UE_LOGF(LogAudio, Error, "IStreamedCompressedInfo::ReadCompressedInfo: Failed to Parse Header")
126   Записывает в bHasError значение true
127   Возвращает false
131 Вызывает check(SrcBufferData != nullptr)
134 Записывает в SampleStride значение NumChannels * MONO_PCM_SAMPLE_SIZE
136 Записывает в MaxFrameSizeSamples значение GetMaxFrameSizeSamples()
138 Вызывает LastDecodedPCM.Empty(MaxFrameSizeSamples * SampleStride)
139 Вызывает LastDecodedPCM.AddUninitialized(MaxFrameSizeSamples * SampleStride)
141 Возвращает CreateDecoder()
```

<a id="sym-1317299"></a>

## IStreamedCompressedInfo::ReadCompressedData

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 144 · function

```
bool IStreamedCompressedInfo::ReadCompressedData(uint8 * Destination,bool bLooping,uint32 BufferSize)
```

AST · строки 144–190

```
146 Вызывает check(Destination)
148 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioStreamedDecompressTime)
150 Объявляет — bool bFinished = false;
151 Объявляет — uint32 TotalBytesDecoded = 0;
153 Цикл с условием — while (TotalBytesDecoded < BufferSize)
155   Объявляет — const uint8* EncodedSrcPtr = SrcBufferData + SrcBufferOffset;
156   Объявляет — const uint32 RemainingEncodedSrcSize = SrcBufferDataSize - SrcBufferOffset;
158   Объявляет — const FDecodeResult DecodeResult = Decode(EncodedSrcPtr, RemainingEncodedSrcSize, Destination, BufferSize - TotalBytesDecoded);
159   Если (!DecodeResult.NumPcmBytesProduced)
161     Записывает в bFinished значение true
163     Если (bLooping)
165       Записывает в SrcBufferOffset значение AudioDataOffset
166       Записывает в CurrentSampleCount значение 0
168       Вызывает PrepareToLoop()
170     Иначе
173       Вызывает FMemory::Memzero(Destination, BufferSize - TotalBytesDecoded)
174       Выходит из ближайшего цикла или switch — break;
177   Иначе
177     Если (DecodeResult.NumPcmBytesProduced < 0)
180       Вызывает FMemory::Memzero(Destination, BufferSize - TotalBytesDecoded)
181       Возвращает true
184   Обновляет TotalBytesDecoded операцией += с DecodeResult.NumPcmBytesProduced
185   Обновляет SrcBufferOffset операцией += с DecodeResult.NumCompressedBytesConsumed
186   Обновляет Destination операцией += с DecodeResult.NumPcmBytesProduced
189 Возвращает bFinished
```

<a id="sym-1317300"></a>

## IStreamedCompressedInfo::SeekToTime

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 192 · function

```
void IStreamedCompressedInfo::SeekToTime(const float InSeekTimeSeconds)
```

AST · строки 192–221

```
194 Если (!StreamingSoundWaveData.IsValid())
196   Завершает вызов без значения
199 Объявляет — const TSharedRef<const FSoundWaveData> WaveData = StreamingSoundWaveData.ToSharedRef();
202 Объявляет — int64 SeekTimeAudioFrames = 0;
203 Если (InSeekTimeSeconds > 0)
205   Записывает в SeekTimeAudioFrames значение FMath::FloorToInt64(WaveData->GetSampleRate() * InSeekTimeSeconds)
206   Если (!IntFitsIn<uint32>(SeekTimeAudioFrames))
208     Вызывает UE_LOGF(LogAudio, Warning, "Seek too large (%.2f seconds), ignoring...", InSeekTimeSeconds)
209     Завершает вызов без значения
214 Объявляет — const int32 ChunkIndexToSeekTo = WaveData->FindChunkIndexForSeeking(IntCastChecked<uint32>(SeekTimeAudioFrames));
215 Если (ChunkIndexToSeekTo >= 0)
217   Записывает в StreamSeekBlockIndex значение ChunkIndexToSeekTo
218   Записывает в StreamSeekBlockOffset значение 0
219   Записывает в StreamSeekToAudioFrames значение SeekTimeAudioFrames
```

<a id="sym-1317301"></a>

## IStreamedCompressedInfo::SeekToFrame

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 223 · function

```
void IStreamedCompressedInfo::SeekToFrame(const uint32 InSeekTimeFrames)
```

AST · строки 223–240

```
225 Если (!StreamingSoundWaveData.IsValid())
227   Завершает вызов без значения
230 Объявляет — const TSharedRef<const FSoundWaveData> WaveData = StreamingSoundWaveData.ToSharedRef();
233 Объявляет — const int32 ChunkIndexToSeekTo = WaveData->FindChunkIndexForSeeking(IntCastChecked<uint32>(InSeekTimeFrames));
234 Если (ChunkIndexToSeekTo >= 0)
236   Записывает в StreamSeekBlockIndex значение ChunkIndexToSeekTo
237   Записывает в StreamSeekBlockOffset значение 0
238   Записывает в StreamSeekToAudioFrames значение InSeekTimeFrames
```

<a id="sym-1317302"></a>

## IStreamedCompressedInfo::ExpandFile

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 242 · function

```
void IStreamedCompressedInfo::ExpandFile(uint8 * DstBuffer,struct FSoundQualityInfo * QualityInfo)
```

AST · строки 242–266

```
244 Вызывает check(DstBuffer)
245 Вызывает check(QualityInfo)
248 Записывает в SrcBufferOffset значение AudioDataOffset
250 Объявляет — uint32 RawPCMOffset = 0;
252 Цикл с условием — while (RawPCMOffset < QualityInfo->SampleDataSize)
254   Объявляет — const int32 DecodedFrames = DecompressToPCMBuffer( /*Unused*/ 0);
256   Если (DecodedFrames < 0)
258     Обновляет RawPCMOffset операцией += с ZeroBuffer(DstBuffer + RawPCMOffset, QualityInfo->SampleDataSize - RawPCMOffset)
260   Иначе
262     Записывает в LastPCMByteSize значение IncrementCurrentSampleCount(DecodedFrames * NumChannels) * MONO_PCM_SAMPLE_SIZE
263     Обновляет RawPCMOffset операцией += с WriteFromDecodedPCM(DstBuffer + RawPCMOffset, QualityInfo->SampleDataSize - RawPCMOffset)
```

<a id="sym-1317303"></a>

## IStreamedCompressedInfo::StreamCompressedInfoInternal

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 268 · function

```
bool IStreamedCompressedInfo::StreamCompressedInfoInternal(const TSharedRef<const FSoundWaveData> & InWaveData,struct FSoundQualityInfo * QualityInfo)
```

AST · строки 268–313

```
271 Если (!(ensureAlways(StreamingSoundWaveData.IsValid() && (StreamingSoundWaveData == InWaveData))))
273   Возвращает false
277 Записывает в CurrentChunkIndex значение 0
278 Объявляет — uint32 ChunkSize = 0;
279 Объявляет — const uint8* ZerothChunk = GetLoadedChunk(StreamingSoundWaveData.ToSharedRef(), CurrentChunkIndex, ChunkSize);
282 Если (InWaveData->HasChunkSeekTable(CurrentChunkIndex))
284   Объявляет — uint32 SeekTableEnd = 0;
285   Если (ensureMsgf(FStreamedAudioChunkSeekTable::Parse(ZerothChunk, ChunkSize, SeekTableEnd, GetCurrentSeekTable()), TEXT("Failed to parse seektable in '%s' chunk=%d"), *StreamingSoundWaveData->GetFName().ToString(), CurrentChunkIndex))
288     Обновляет ChunkSize операцией -= с SeekTableEnd
289     Обновляет ZerothChunk операцией += с SeekTableEnd
293 Записывает в bIsStreaming значение true
294 Если (ZerothChunk)
296   Объявляет — bool HeaderReadResult = ReadCompressedInfo(ZerothChunk, ChunkSize, QualityInfo);
299   Если (SrcBufferOffset >= ChunkSize)
301     Операция — CurrentChunkIndex++
302     Записывает в SrcBufferData значение NULL
303     Записывает в SrcBufferDataSize значение 0
305     Записывает в AudioDataChunkIndex значение CurrentChunkIndex
306     Обновляет AudioDataOffset операцией -= с ChunkSize
309   Возвращает HeaderReadResult
312 Возвращает false
```

<a id="sym-1317304"></a>

## ICompressedAudioInfo::ICompressedAudioInfo

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 315 · function

```
ICompressedAudioInfo::ICompressedAudioInfo()
```

AST · строки 315–317

```
316 Инициализирует — : StreamingSoundWaveData(nullptr)
317 Пустое тело функции.
```

<a id="sym-1317305"></a>

## ICompressedAudioInfo::~ICompressedAudioInfo

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 320 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ICompressedAudioInfo::~ICompressedAudioInfo()
```

Явное объявление · строки 320–320

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1317306"></a>

## ICompressedAudioInfo::HasError

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 323 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool ICompressedAudioInfo::HasError() const
```

AST · строки 323–326

```
325 Возвращает bHasError || DECODER_MATCHES_WAVE(AudioDecompressPrivate::ForceDecoderErrorOnWaveCVar)
```

<a id="sym-1317307"></a>

## ICompressedAudioInfo::StreamCompressedInfoInternal

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 328 · function

```
bool ICompressedAudioInfo::StreamCompressedInfoInternal(const TSharedRef<const FSoundWaveData> & InWaveData,struct FSoundQualityInfo * QualityInfo)
```

AST с фрагментами · строки 328–336

```
330 Вызывает UE_LOG(LogAudio, Error, TEXT("This virtual function must be overriden, and will become pure virtual in a future release"))
332 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<const FSoundWaveProxy> WaveProxy = FSoundWaveProxy::CreateNonUpdatingCopy(InWaveData).ToSharedPtr();
334 Возвращает StreamCompressedInfoInternal(WaveProxy, QualityInfo)
335 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1317308"></a>

## IStreamedCompressedInfo::StreamCompressedData

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 338 · function

```
bool IStreamedCompressedInfo::StreamCompressedData(uint8 * Destination,bool bLooping,uint32 BufferSize,int32 & OutNumBytesStreamed)
```

AST · строки 338–622

```
340 Вызывает check(Destination)
341 Вызывает check(StreamingSoundWaveData)
342 Вызывает SCOPED_NAMED_EVENT(IStreamedCompressedInfo_StreamCompressedData, FColor::Blue)
344 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioStreamedDecompressTime)
346 Вызывает UE_LOGF(LogAudioStreamCaching, VeryVerbose, "Streaming compressed data from SoundWave'%ls' - Chunk=%d\tCurrentSampleCount=%d\tTrueSampleCount=%d\tNumChunks=%d\tOffset=%d\tChunkSize=%d\tLooping=%ls\tLastPCMOffset=%d\tContainsEOF=%ls", *StreamingSoundWaveData->GetFName().ToString(), CurrentChunkIndex, CurrentSampleCount, TrueSampleCount, StreamingSoundWaveData->GetNumChunks(), SrcBufferOffset, SrcBufferDataSize, bLooping ? TEXT("YES") : TEXT("NO"), LastPCMOffset, bStoringEndOfFile ? TEXT("YES") : TEXT("NO") )
359 Объявляет — TSharedRef<const FSoundWaveData> SoundWaveDataRef = StreamingSoundWaveData.ToSharedRef();
362 Если (StreamSeekBlockIndex != INDEX_NONE)
364   Вызывает UE_CLOG(WantsFilteredLogging(), LogAudioStreamCaching, Display, TEXT("[%s.%p] - Seek Requesting Block = %d"), *WriteToString<128>(SoundWaveDataRef->GetFName()), this, StreamSeekBlockIndex.load(std::memory_order_relaxed))
366   Объявляет — uint32 ChunkSize = 0;
367   Объявляет — const uint8* NewlySeekedChunk = GetLoadedChunk(SoundWaveDataRef, StreamSeekBlockIndex, ChunkSize);
368   Вызывает UE_LOGF(LogAudio, VeryVerbose, "Seek request for (%ls): (%ls) Chunk=%d (%ls), Offset=%d, OffsetInAudioFrames=%u", *SoundWaveDataRef->GetFName().ToString(), StreamSeekToAudioFrames != INDEX_NONE ? TEXT("Using streaming seek-tables") : TEXT("Using chunk/offset pair"), StreamSeekBlockIndex.load(), NewlySeekedChunk != nullptr ? TEXT("cache hit") : TEXT("cache miss"), StreamSeekBlockOffset, StreamSeekToAudioFrames )
377   Если (NewlySeekedChunk == nullptr)
380     Вызывает ZeroBuffer(Destination, BufferSize)
381     Возвращает false
384   Если (StreamSeekToAudioFrames == INDEX_NONE)
388     Записывает в SrcBufferData значение NewlySeekedChunk
389     Записывает в CurrentChunkIndex значение StreamSeekBlockIndex
390     Записывает в SrcBufferDataSize значение ChunkSize
391     Записывает в SrcBufferOffset значение StreamSeekBlockOffset
392     Записывает в LastPCMByteSize значение 0
393     Записывает в LastPCMOffset значение 0
394     Записывает в bStoringEndOfFile значение false
396   Иначе
399     Если (SoundWaveDataRef->HasChunkSeekTable(StreamSeekBlockIndex))
401       Объявляет — uint32 TableOffset = 0;
402       Если (ensureMsgf(FStreamedAudioChunkSeekTable::Parse(NewlySeekedChunk, ChunkSize, TableOffset, GetCurrentSeekTable()), TEXT("Failed to parse seektable in '%s', chunk=%d"), *SoundWaveDataRef->GetFName().ToString(), StreamSeekBlockIndex.load(std::memory_order_relaxed)))
405         Если (StreamSeekToAudioFrames != INDEX_NONE)
407           Объявляет — const uint32 MaxSeekableFrame = (TrueSampleCount / FMath::Max((uint32)NumChannels, uint32(1))) - 1;
408           Записывает в StreamSeekToAudioFrames значение FMath::Min(StreamSeekToAudioFrames, MaxSeekableFrame)
409           Объявляет — const FStreamedAudioChunkSeekTable& SeekTable = GetCurrentSeekTable();
411           Объявляет — uint32 Offset = SeekTable.FindOffset(StreamSeekToAudioFrames);
412           Если (Offset != INDEX_NONE)
414             Объявляет — uint32 ActualSeekFrame = SeekTable.FindTime(Offset);
415             Если (ActualSeekFrame == INDEX_NONE)
418               Записывает в ActualSeekFrame значение StreamSeekToAudioFrames
419               Вызывает UE_LOGF(LogAudioStreamCaching, Warning, "Failed to seek to frame %d in sound %ls due to bad seek table", StreamSeekToAudioFrames, *SoundWaveDataRef->GetFName().ToString())
422             Записывает в CurrentChunkIndex значение StreamSeekBlockIndex
423             Записывает в SrcBufferDataSize значение ChunkSize
424             Записывает в SrcBufferData значение NewlySeekedChunk
427             Записывает в SrcBufferOffset значение Offset + TableOffset
428             Обновляет SrcBufferOffset операцией += с CurrentChunkIndex == 0 ? AudioDataOffset : 0
431             Записывает в CurrentSampleCount значение FMath::Min(ActualSeekFrame * NumChannels, TrueSampleCount)
432             Записывает в LastPCMByteSize значение 0
433             Записывает в LastPCMOffset значение 0
434             Записывает в bStoringEndOfFile значение false
436             Вызывает UE_CLOG(WantsFilteredLogging(), LogAudioStreamCaching, Display, TEXT("[%s.%p] - Committing Seek Chunk=%d Size=%u"), *WriteToString<128>(SoundWaveDataRef->GetFName()), this, CurrentChunkIndex, ChunkSize)
438           Иначе
440             Объявляет — const float TimeInSeconds = (float)StreamSeekToAudioFrames / SoundWaveDataRef->GetSampleRate();
441             Вызывает UE_LOGF(LogAudio, Log, "Failed seeking to %2.2f seconds as it's off the end of the stream. Wave=%ls", TimeInSeconds, *SoundWaveDataRef->GetFName().ToString())
450   Записывает в StreamSeekBlockIndex значение INDEX_NONE
451   Записывает в StreamSeekBlockOffset значение INDEX_NONE
455 Если (SrcBufferData == NULL)
457   Вызывает UE_CLOG(WantsFilteredLogging(), LogAudioStreamCaching, Display, TEXT("[%s.%p] - Demand-loading Chunk=%d"), *WriteToString<128>(SoundWaveDataRef->GetFName()), this, CurrentChunkIndex)
458   Объявляет — uint32 ChunkSize = 0;
459   Записывает в SrcBufferData значение GetLoadedChunk(StreamingSoundWaveData.ToSharedRef(), CurrentChunkIndex, ChunkSize)
460   Если (SrcBufferData)
462     Записывает в SrcBufferDataSize значение ChunkSize
463     Записывает в SrcBufferOffset значение CurrentChunkIndex == 0 ? AudioDataOffset : 0
466     Если (SoundWaveDataRef->HasChunkSeekTable(CurrentChunkIndex))
468       Вызывает ensureMsgf(FStreamedAudioChunkSeekTable::Parse(SrcBufferData, SrcBufferDataSize, SrcBufferOffset, GetCurrentSeekTable()), TEXT("Failed to parse seektable in '%s' chunk=%d"), *SoundWaveDataRef->GetFName().ToString(), CurrentChunkIndex )
472   Иначе
475     Объявляет — const ESoundWaveLoadingBehavior Behavior = SoundWaveDataRef->GetLoadingBehavior();
476     Объявляет — const bool bLoadOnDemandStarting = Behavior == ESoundWaveLoadingBehavior::LoadOnDemand && CurrentChunkIndex==1;
477     Если (!bLoadOnDemandStarting)
479       Вызывает IStreamingManager::Get().GetAudioStreamingManager().HandleStarvation(SoundWaveDataRef, CurrentChunkIndex, OutNumBytesStreamed, BufferSize)
482     Вызывает ZeroBuffer(Destination, BufferSize)
483     Возвращает false
487 Объявляет — bool bLooped = false;
490 Объявляет — uint32 RawPCMOffset = WriteFromDecodedPCM(Destination, BufferSize);
492 Записывает в OutNumBytesStreamed значение RawPCMOffset
495 Если (bStoringEndOfFile && LastPCMByteSize == 0)
497   Записывает в bLooped значение true
498   Записывает в bStoringEndOfFile значение false
501 Цикл с условием — while (RawPCMOffset < BufferSize)
503   Если (HasError())
507     Записывает в LastPCMByteSize значение 0
508     Вызывает ZeroBuffer(Destination + RawPCMOffset, BufferSize - RawPCMOffset)
512     Возвращает true
516   Объявляет — const int32 DecodedFrames = DecompressToPCMBuffer(/*Unused*/ 0);
517   Вызывает UE_CLOG(WantsFilteredLogging(), LogAudioStreamCaching, Display, TEXT("[%s.%p] - Decoded frames = %d, Chunk = %d @ %u"), *WriteToString<128>(SoundWaveDataRef->GetFName()), this, DecodedFrames, CurrentChunkIndex, SrcBufferOffset)
519   Если (DecodedFrames < 0)
521     Объявляет — FXxHash64 Hash = FXxHash64::HashBuffer(SrcBufferData, SrcBufferDataSize);
522     Вызывает UE_LOGF(LogAudioStreamCaching, Warning, "Decoder error! Zero padding and terminating... Chunk=%d, Wave=%ls DecodedFrames=%d SrcBufferOffset=%d SrcBufferDataSize=%d ChunkXxHash64=0x%llx", CurrentChunkIndex, *SoundWaveDataRef->GetFName().ToString(), DecodedFrames, SrcBufferOffset, SrcBufferDataSize, Hash.Hash)
526     Записывает в bHasError значение true
528     Записывает в LastPCMByteSize значение 0
529     Вызывает ZeroBuffer(Destination + RawPCMOffset, BufferSize - RawPCMOffset)
530     Возвращает false
532   Иначе
534     Если (DecodedFrames > 0)
536       Записывает в LastPCMByteSize значение IncrementCurrentSampleCount(DecodedFrames * NumChannels) * MONO_PCM_SAMPLE_SIZE
538       Если (StreamSeekToAudioFrames != INDEX_NONE)
541         Если (SeekToDecodedPCMFrame(StreamSeekToAudioFrames))
543           Записывает в StreamSeekToAudioFrames значение INDEX_NONE
548       Обновляет RawPCMOffset операцией += с WriteFromDecodedPCM(Destination + RawPCMOffset, BufferSize - RawPCMOffset)
549       Записывает в OutNumBytesStreamed значение RawPCMOffset
552     Объявляет — const int32 PreviousChunkIndex = CurrentChunkIndex;
555     Если (SrcBufferOffset >= SrcBufferDataSize - SrcBufferPadding)
557       Вызывает UE_CLOG(WantsFilteredLogging(), LogAudioStreamCaching, Display, TEXT("[%s.%p] - End Of Buffer %d = %u/%u (pad = %u)"), *WriteToString<128>(SoundWaveDataRef->GetFName()), this, CurrentChunkIndex, SrcBufferOffset, SrcBufferDataSize, SrcBufferPadding)
560       Если (CurrentChunkIndex == SoundWaveDataRef->GetNumChunks() - 1)
562         Вызывает UE_CLOG(WantsFilteredLogging(), LogAudioStreamCaching, Display, TEXT("[%s.%p] - Last Chunk Handling LastPCMByteSize = %u"), *WriteToString<128>(SoundWaveDataRef->GetFName()), this, LastPCMByteSize)
565         Если (LastPCMByteSize == 0)
567           Записывает в bLooped значение true
569         Иначе
571           Записывает в bStoringEndOfFile значение true
574         Если (bLooping)
576           Записывает в CurrentChunkIndex значение AudioDataChunkIndex
577           Записывает в SrcBufferOffset значение AudioDataOffset
578           Записывает в CurrentSampleCount значение 0
581           Вызывает PrepareToLoop()
583         Иначе
586           Вызывает ZeroBuffer(Destination + RawPCMOffset, BufferSize - RawPCMOffset)
587           Выходит из ближайшего цикла или switch — break;
590       Иначе
592         Операция — CurrentChunkIndex++
593         Записывает в SrcBufferOffset значение 0
596       Записывает в SrcBufferData значение GetLoadedChunk(SoundWaveDataRef, CurrentChunkIndex, SrcBufferDataSize)
597       Если (SrcBufferData)
600         Если (SoundWaveDataRef->HasChunkSeekTable(CurrentChunkIndex))
602           Вызывает ensureMsgf(FStreamedAudioChunkSeekTable::Parse(SrcBufferData, SrcBufferDataSize, SrcBufferOffset, GetCurrentSeekTable()), TEXT("Failed to parse seektable in '%s' chunk=%d"), *SoundWaveDataRef->GetFName().ToString(), CurrentChunkIndex)
605         Вызывает UE_CLOGF(PreviousChunkIndex != CurrentChunkIndex, LogAudio, Log, "Changed current chunk '%ls' from %d to %d, Offset %d", *SoundWaveDataRef->GetFName().ToString(), PreviousChunkIndex, CurrentChunkIndex, SrcBufferOffset)
608       Иначе
610         Вызывает IStreamingManager::Get().GetAudioStreamingManager().HandleStarvation(SoundWaveDataRef, CurrentChunkIndex, OutNumBytesStreamed, BufferSize)
612         Записывает в SrcBufferDataSize значение 0
614         Вызывает ZeroBuffer(Destination + RawPCMOffset, BufferSize - RawPCMOffset)
615         Выходит из ближайшего цикла или switch — break;
621 Возвращает bLooped
```

<a id="sym-1317309"></a>

## IStreamedCompressedInfo::DecompressToPCMBuffer

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 624 · function

```
int32 IStreamedCompressedInfo::DecompressToPCMBuffer(uint16)
```

AST · строки 624–676

```
627 Если (SrcBufferOffset >= SrcBufferDataSize - SrcBufferPadding)
630   Возвращает 0
633 Объявляет — TSharedPtr<const FSoundWaveData> SoundWaveData = GetStreamingSoundWaveData();
634 Если (!SoundWaveData.IsValid())
636   Возвращает -1
640 Объявляет — int32 FrameSize = GetFrameSize();
641 Если (FrameSize <= 0)
643   Вызывает UE_LOGF(LogAudio, Warning, "Decoder error: Frame size negative. (indicates packet error).: Wave='%ls', FrameSize=%d, SrcBufferOffset=%u, SrcBufferDataSize=%u", *SoundWaveData->GetFName().ToString(), FrameSize, SrcBufferOffset, SrcBufferDataSize)
647   Возвращает -1
649 Если (SrcBufferOffset + FrameSize > SrcBufferDataSize)
651   Вызывает UE_LOGF(LogAudio, Warning, "Decoder error: Frame size too large (decoding it will take us out of bounds).: Wave='%ls', FrameSize=%d, SrcBufferOffset=%u, SrcBufferDataSize=%u, Overby=%d", *SoundWaveData->GetFName().ToString(), FrameSize, SrcBufferOffset, SrcBufferDataSize, (int32)SrcBufferOffset+FrameSize-SrcBufferDataSize )
655   Возвращает -1
658 Объявляет — const uint8* SrcPtr = SrcBufferData + SrcBufferOffset;
659 Обновляет SrcBufferOffset операцией += с FrameSize
660 Записывает в LastPCMOffset значение 0
662 Объявляет — const FDecodeResult DecodeResult = Decode(SrcPtr, FrameSize, LastDecodedPCM.GetData(), LastDecodedPCM.Num());
664 Если (DecodeResult.NumCompressedBytesConsumed == INDEX_NONE || DECODER_MATCHES_WAVE(AudioDecompressPrivate::ForceDecoderNegativeSamplesOnWaveCVar))
666   Вызывает UE_LOGF(LogAudio, Warning, "Decoder error: Decode call returned INDEX_NONE which indicates an error. : Wave='%ls', FrameSize=%d, SrcBufferOffset=%u, SrcBufferDataSize=%u", *SoundWaveData->GetFName().ToString(), FrameSize, SrcBufferOffset, SrcBufferDataSize)
670   Возвращает -1
673 Обновляет SrcBufferOffset операцией -= с FrameSize
674 Обновляет SrcBufferOffset операцией += с DecodeResult.NumCompressedBytesConsumed
675 Возвращает DecodeResult.NumAudioFramesProduced
```

<a id="sym-1317310"></a>

## IStreamedCompressedInfo::IncrementCurrentSampleCount

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 678 · function

```
uint32 IStreamedCompressedInfo::IncrementCurrentSampleCount(uint32 NewSamples)
```

AST · строки 678–691

```
680 Вызывает check(CurrentSampleCount <= TrueSampleCount)
681 Если (CurrentSampleCount + NewSamples > TrueSampleCount)
683   Записывает в NewSamples значение TrueSampleCount - CurrentSampleCount
684   Записывает в CurrentSampleCount значение TrueSampleCount
686 Иначе
688   Обновляет CurrentSampleCount операцией += с NewSamples
690 Возвращает NewSamples
```

<a id="sym-1317311"></a>

## IStreamedCompressedInfo::WriteFromDecodedPCM

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 693 · function

```
uint32 IStreamedCompressedInfo::WriteFromDecodedPCM(uint8 * Destination,uint32 BufferSize)
```

AST · строки 693–713

```
696 Объявляет — uint32 BytesToCopy = FMath::Min(BufferSize, LastPCMByteSize - LastPCMOffset);
699 Записывает в BytesToCopy значение FMath::Min(BytesToCopy, LastDecodedPCM.Num() - LastPCMOffset)
701 Если (BytesToCopy > 0)
703   Вызывает check(BytesToCopy <= LastDecodedPCM.Num() - LastPCMOffset)
704   Вызывает FMemory::Memcpy(Destination, LastDecodedPCM.GetData() + LastPCMOffset, BytesToCopy)
705   Обновляет LastPCMOffset операцией += с BytesToCopy
706   Если (LastPCMOffset >= LastPCMByteSize)
708     Записывает в LastPCMOffset значение 0
709     Записывает в LastPCMByteSize значение 0
712 Возвращает BytesToCopy
```

<a id="sym-1317312"></a>

## IStreamedCompressedInfo::SeekToDecodedPCMFrame

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 715 · function

```
bool IStreamedCompressedInfo::SeekToDecodedPCMFrame(uint32 InTargetAudioFrame)
```

AST · строки 715–763

```
722 Объявляет — uint32 MaxAvailablePCMBytePos = CurrentSampleCount * MONO_PCM_SAMPLE_SIZE;
723 Вызывает check(LastPCMByteSize <= MaxAvailablePCMBytePos)
724 Объявляет — uint32 MinAvailablePCMBytePos = MaxAvailablePCMBytePos - LastPCMByteSize;
726 Объявляет — uint32 TargetPCMBytePos = InTargetAudioFrame * NumChannels * MONO_PCM_SAMPLE_SIZE;
728 Если (TargetPCMBytePos >= MinAvailablePCMBytePos)
730   Записывает в LastPCMOffset значение TargetPCMBytePos - MinAvailablePCMBytePos
731   Если (LastPCMOffset < LastPCMByteSize)
735     Возвращает true
737   Иначе
740     Записывает в LastPCMOffset значение 0
741     Записывает в LastPCMByteSize значение 0
742     Возвращает false
745 Иначе
749   Объявляет — uint32 CurrentFrameOffset = MinAvailablePCMBytePos / FMath::Max(static_cast<uint32>(NumChannels * MONO_PCM_SAMPLE_SIZE), uint32(1));
750   Вызывает UE_LOGF(LogAudio, Warning, "Failed to seek to decoded PCM frame. Seek request for (%ls): (%ls) Chunk=%d, Offset=%d, OffsetInAudioFrames=%u, SeekInAudioFrames=%u", *StreamingSoundWaveData->GetFName().ToString(), StreamSeekToAudioFrames != INDEX_NONE ? TEXT("Using streaming seek-tables") : TEXT("Using chunk/offset pair"), CurrentChunkIndex, SrcBufferOffset, CurrentFrameOffset, StreamSeekToAudioFrames )
761   Возвращает true
```

<a id="sym-1317313"></a>

## IStreamedCompressedInfo::ZeroBuffer

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 765 · function

```
uint32 IStreamedCompressedInfo::ZeroBuffer(uint8 * Destination,uint32 BufferSize)
```

AST · строки 765–775

```
767 Вызывает check(Destination)
769 Если (BufferSize > 0)
771   Вызывает FMemory::Memzero(Destination, BufferSize)
772   Возвращает BufferSize
774 Возвращает 0
```

<a id="sym-1317314"></a>

## IStreamedCompressedInfo::RetainNextChunkInSequence

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 778 · function

```
void IStreamedCompressedInfo::RetainNextChunkInSequence(const TSharedRef<const FSoundWaveData> & InSoundWaveData,const uint32 InChunkIndex)
```

AST · строки 778–793

```
780 Если (AudioDecompressPrivate::bEnableRetainingNextPlayingChunkCVar)
783   Если (const int32 NextChunk = FCachedAudioStreamingManager::GetNextChunkIndex(InSoundWaveData, InChunkIndex); NextChunk != INDEX_NONE)
785     Записывает в NextPlayingChunkHandle значение IStreamingManager::Get().GetAudioStreamingManager().GetLoadedChunk( InSoundWaveData, NextChunk, /* bBlockForLoad*/ false, /* bForImmediatePlayback */ true)
788     Завершает вызов без значения
792 Записывает в NextPlayingChunkHandle значение {}
```

<a id="sym-1317315"></a>

## IStreamedCompressedInfo::RetainNextChunkInSequence

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 795 · function

```
void IStreamedCompressedInfo::RetainNextChunkInSequence(const FSoundWaveProxyPtr & InSoundWave,const uint32 InChunkIndex)
```

AST · строки 795–801

```
797 Если (ensure(InSoundWave.IsValid()))
799   Вызывает RetainNextChunkInSequence(InSoundWave->GetSoundWaveDataRef(), InChunkIndex)
```

<a id="sym-1317316"></a>

## IStreamedCompressedInfo::GetLoadedChunk

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 803 · function

```
const uint8 * IStreamedCompressedInfo::GetLoadedChunk(const TSharedRef<const FSoundWaveData> & InSoundWaveData,uint32 ChunkIndex,uint32 & OutChunkSize)
```

AST · строки 803–825

```
805 Если (ChunkIndex >= InSoundWaveData->GetNumChunks())
807   Записывает в OutChunkSize значение 0
808   Возвращает nullptr
810 Иначе
810   Если (ChunkIndex == 0)
812     Вызывает UE_CLOGF(WantsFilteredLogging(), LogAudioStreamCaching, Display, "[%ls.%p] - GetLoadedChunk(0)", *WriteToString<128>(InSoundWaveData->GetFName()), this)
813     Объявляет — TArrayView<const uint8> ZerothChunk = InSoundWaveData->GetZerothChunk(true);
814     Записывает в OutChunkSize значение ZerothChunk.Num()
815     Возвращает ZerothChunk.GetData()
817   Иначе
819     Записывает в CurCompressedChunkHandle значение IStreamingManager::Get().GetAudioStreamingManager().GetLoadedChunk(InSoundWaveData, ChunkIndex, false, true)
820     Вызывает RetainNextChunkInSequence(InSoundWaveData, ChunkIndex)
821     Записывает в OutChunkSize значение CurCompressedChunkHandle.Num()
822     Вызывает UE_CLOG(WantsFilteredLogging(), LogAudioStreamCaching, Display, TEXT("[%s.%p] - GetLoadedChunk(%d, %u)"), *WriteToString<128>(InSoundWaveData->GetFName()), this, ChunkIndex, OutChunkSize)
823     Возвращает CurCompressedChunkHandle.GetData()
```

<a id="sym-1317317"></a>

## IStreamedCompressedInfo::GetLoadedChunk

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 827 · function

```
const uint8 * IStreamedCompressedInfo::GetLoadedChunk(const FSoundWaveProxyPtr & InSoundWave,uint32 ChunkIndex,uint32 & OutChunkSize)
```

AST · строки 827–836

```
829 Если (ensure(InSoundWave.IsValid()))
831   Возвращает GetLoadedChunk(InSoundWave->GetSoundWaveDataRef(), ChunkIndex, OutChunkSize)
834 Записывает в OutChunkSize значение 0
835 Возвращает nullptr
```

<a id="sym-1317318"></a>

## IStreamedCompressedInfo::GetCurrentSeekTable

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 838 · function

```
FStreamedAudioChunkSeekTable & IStreamedCompressedInfo::GetCurrentSeekTable()
```

Границы Ctags · строки 838–845

```
840 Если (!CurrentChunkSeekTable.IsValid())
842   Записывает в CurrentChunkSeekTable значение MakePimpl<FStreamedAudioChunkSeekTable>()
844 Возвращает *CurrentChunkSeekTable
```

<a id="sym-1317319"></a>

## IStreamedCompressedInfo::GetCurrentSeekTable

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 847 · function

```
const FStreamedAudioChunkSeekTable & IStreamedCompressedInfo::GetCurrentSeekTable() const
```

Границы Ctags · строки 847–850

```
849 Возвращает const_cast<IStreamedCompressedInfo*>(this)->GetCurrentSeekTable()
```

<a id="sym-1317320"></a>

## FAsyncAudioDecompressWorker::FAsyncAudioDecompressWorker

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 855 · function

```
FAsyncAudioDecompressWorker::FAsyncAudioDecompressWorker(USoundWave * InWave,int32 InPrecacheBufferNumFrames,FAudioDevice * InAudioDevice)
```

AST · строки 855–864

```
856 Инициализирует — : Wave(InWave) , AudioInfo(nullptr) , NumPrecacheFrames(InPrecacheBufferNumFrames)
860 Вызывает check(NumPrecacheFrames > 0)
863 Записывает в AudioInfo значение IAudioInfoFactoryRegistry::Get().Create(InWave->GetRuntimeFormat())
```

<a id="sym-1317321"></a>

## FAsyncAudioDecompressWorker::DoWork

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 866 · function

```
void FAsyncAudioDecompressWorker::DoWork()
```

AST · строки 866–945

```
868 Вызывает LLM_SCOPE(ELLMTag::AudioDecompress)
870 Если (AudioInfo)
872   Объявляет — FSoundQualityInfo QualityInfo = { 0 };
875   Если (AudioInfo->ReadCompressedInfo(Wave->GetResourceData(), Wave->GetResourceSize(), &QualityInfo))
877     Объявляет — FScopeCycleCounterUObject WaveObject( Wave );
879     Ветка препроцессора — #if PLATFORM_ANDROID
881       Если (QualityInfo.SampleRate > 48000)
883         Вызывает UE_LOGF( LogAudio, Warning, "Resampling file %ls from %d", *(Wave->GetName()), QualityInfo.SampleRate)
884         Вызывает UE_LOGF( LogAudio, Warning, "  Size %d", QualityInfo.SampleDataSize)
885         Объявляет — uint32 SampleCount = QualityInfo.SampleDataSize / (QualityInfo.NumChannels * sizeof(uint16));
886         Записывает в QualityInfo.SampleRate значение QualityInfo.SampleRate / 2
887         Обновляет SampleCount операцией /= с 2
888         Записывает в QualityInfo.SampleDataSize значение SampleCount * QualityInfo.NumChannels * sizeof(uint16)
889         Вызывает AudioInfo->EnableHalfRate(true)
893     Вызывает Wave->SetSampleRate(QualityInfo.SampleRate, /* bFromDecoders*/ true)
894     Записывает в Wave->NumChannels значение QualityInfo.NumChannels
895     Если (QualityInfo.Duration > 0.0f)
897       Записывает в Wave->Duration значение QualityInfo.Duration
900     Если (Wave->DecompressionType == DTYPE_RealTime)
902       Вызывает LLM_SCOPE(ELLMTag::AudioRealtimePrecache)
903       Ветка препроцессора — #if PLATFORM_NUM_AUDIODECOMPRESSION_PRECACHE_BUFFERS > 0
904         Объявляет — const uint32 PCMBufferSize = NumPrecacheFrames * MONO_PCM_SAMPLE_SIZE * Wave->NumChannels * PLATFORM_NUM_AUDIODECOMPRESSION_PRECACHE_BUFFERS;
905         Записывает в Wave->NumPrecacheFrames значение NumPrecacheFrames
906         Если (Wave->CachedRealtimeFirstBuffer == nullptr)
908           Записывает в Wave->CachedRealtimeFirstBuffer значение (uint8*)FMemory::Malloc(PCMBufferSize)
909           Вызывает AudioInfo->ReadCompressedData(Wave->CachedRealtimeFirstBuffer, Wave->bLooping, PCMBufferSize)
911         Иначе
911           Если (Wave->GetPrecacheState() == ESoundWavePrecacheState::Done)
913             Вызывает UE_LOGF(LogAudio, Warning, "Attempted to precache decoded audio multiple times.")
917     Иначе
919       Вызывает LLM_SCOPE(ELLMTag::AudioFullDecompress)
921       Записывает в Wave->RawPCMDataSize значение QualityInfo.SampleDataSize
922       Вызывает check(Wave->RawPCMData == nullptr)
923       Записывает в Wave->RawPCMData значение ( uint8* )FMemory::Malloc( Wave->RawPCMDataSize )
926       Вызывает AudioInfo->ExpandFile(Wave->RawPCMData, &QualityInfo)
930       Обновляет Wave->TrackedMemoryUsage операцией += с Wave->RawPCMDataSize
931       Вызывает INC_DWORD_STAT_BY(STAT_AudioMemorySize, Wave->RawPCMDataSize)
932       Вызывает INC_DWORD_STAT_BY(STAT_AudioMemory, Wave->RawPCMDataSize)
935   Иначе
935     Если (Wave->DecompressionType == DTYPE_RealTime)
937       Записывает в Wave->DecompressionType значение DTYPE_Invalid
938       Записывает в Wave->NumChannels значение 0
940       Вызывает Wave->RemoveAudioResource()
943   Операция — delete AudioInfo
```

<a id="sym-1317322"></a>

## ShouldUseBackgroundPoolFor_FAsyncRealtimeAudioTask

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 952 · function

```
bool ShouldUseBackgroundPoolFor_FAsyncRealtimeAudioTask()
```

AST · строки 952–955

```
954 Возвращает !!CVarShouldUseBackgroundPoolFor_FAsyncRealtimeAudioTask.GetValueOnAnyThread()
```

<a id="sym-1317323"></a>

## ICompressedAudioInfo::StreamCompressedInfo

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 959 · function

```
bool ICompressedAudioInfo::StreamCompressedInfo(USoundWave * Wave,FSoundQualityInfo * QualityInfo)
```

AST · строки 959–977

```
961 Если (!Wave)
963   Возвращает false
967 Объявляет — TSharedRef<const FSoundWaveProxy> Proxy = Wave->GetSoundWaveProxy();
969 Записывает в StreamingSoundWaveData значение Proxy->GetSoundWaveDataRef()
970 Вызывает check(StreamingSoundWaveData.IsValid())
972 Ветка препроцессора — #if !UE_BUILD_SHIPPING
973   Записывает в bWantsFilteredLogging значение Audio::MatchesLogFilter(*GetNameSafe(Wave))
976 Возвращает StreamCompressedInfoInternal(StreamingSoundWaveData.ToSharedRef(), QualityInfo)
```

<a id="sym-1317324"></a>

## ICompressedAudioInfo::StreamCompressedInfo

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 979 · function

```
bool ICompressedAudioInfo::StreamCompressedInfo(const FSoundWaveProxyPtr & Wave,FSoundQualityInfo * QualityInfo)
```

AST · строки 979–987

```
981 Если (ensure(Wave.IsValid()))
983   Возвращает StreamCompressedInfo(Wave->GetSoundWaveDataRef(), QualityInfo)
986 Возвращает false
```

<a id="sym-1317325"></a>

## ICompressedAudioInfo::StreamCompressedInfo

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 989 · function

```
bool ICompressedAudioInfo::StreamCompressedInfo(const TSharedRef<const FSoundWaveData> & Wave,struct FSoundQualityInfo * QualityInfo)
```

AST · строки 989–999

```
992 Записывает в StreamingSoundWaveData значение Wave
994 Ветка препроцессора — #if !UE_BUILD_SHIPPING
995   Записывает в bWantsFilteredLogging значение Audio::MatchesLogFilter(Wave->GetFName())
998 Возвращает StreamCompressedInfoInternal(StreamingSoundWaveData.ToSharedRef(), QualityInfo)
```

<a id="sym-1317326"></a>

## IAudioInfoFactoryRegistry::Get

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 1001 · function

```
IAudioInfoFactoryRegistry & IAudioInfoFactoryRegistry::Get()
```

Границы Ctags · строки 1001–1068

```
1003 Объявляет — static struct FConcreteRegistry : IAudioInfoFactoryRegistry { mutable FRWLock FactoriesRWLock; TMap<FName, IAudioInfoFactory*> Factories; TArray<IAudioDecoderOverride*> Overrides; void Register(IAudioInfoFactory* InFactory, FName InFormatName) override { FRWScopeLock Lock(FactoriesRWLock, FRWScopeLockType::SLT_Write); UE_LOGF(LogAudio, Display, "AudioInfo: '%ls' Registered", *InFormatName.ToString()); check(!Factories.Contains(InFormatName)); Factories.Add(InFormatName) = InFactory; } void Unregister(IAudioInfoFactory* InFactory, FName InFormatName) override { FRWScopeLock Lock(FactoriesRWLock, FRWScopeLockType::SLT_Write); Factories.Remove(InFormatName); } IAudioInfoFactory* Find(FName InFormat) const override { FRWScopeLock Lock(FactoriesRWLock, FRWScopeLockType::SLT_ReadOnly); if( IAudioInfoFactory* const* Factory = Factories.Find(InFormat)) { return *Factory; } return nullptr; } ICompressedAudioInfo* Create(FName InFormat, FName InAssetName) const override { if (!Overrides.IsEmpty() && !InAssetName.IsNone()) { // Check if we want to create an override decoder for this asset FRWScopeLock Lock(FactoriesRWLock, FRWScopeLockType::SLT_ReadOnly); for (IAudioDecoderOverride* Override : Overrides) { ICompressedAudioInfo* Info = Override->CreateOverrideDecoder(InAssetName); if (Info) { return Info; } } } if (IAudioInfoFactory* Factory = Find(InFormat)) { return Factory->Create(); } return nullptr; } virtual void RegisterOverride(IAudioDecoderOverride* Override) override { FRWScopeLock Lock(FactoriesRWLock, FRWScopeLockType::SLT_Write); Overrides.Add(Override); } virtual void UnregisterOverride(IAudioDecoderOverride* Override) override { FRWScopeLock Lock(FactoriesRWLock, FRWScopeLockType::SLT_Write); Overrides.Remove(Override); } } sInstance;
1067 Возвращает sInstance
```

<a id="sym-1317327"></a>

## IAudioInfoFactoryRegistry::Get::FConcreteRegistry::Register

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 1009 · function

```
void IAudioInfoFactoryRegistry::Get::FConcreteRegistry::Register(IAudioInfoFactory * InFactory,FName InFormatName)
```

AST · строки 1009–1015

```
1011 Объявляет — FRWScopeLock Lock(FactoriesRWLock, FRWScopeLockType::SLT_Write);
1012 Вызывает UE_LOGF(LogAudio, Display, "AudioInfo: '%ls' Registered", *InFormatName.ToString())
1013 Вызывает check(!Factories.Contains(InFormatName))
1014 Записывает в Factories.Add(InFormatName) значение InFactory
```

<a id="sym-1317328"></a>

## IAudioInfoFactoryRegistry::Get::FConcreteRegistry::Unregister

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 1016 · function

```
void IAudioInfoFactoryRegistry::Get::FConcreteRegistry::Unregister(IAudioInfoFactory * InFactory,FName InFormatName)
```

AST · строки 1016–1021

```
1018 Объявляет — FRWScopeLock Lock(FactoriesRWLock, FRWScopeLockType::SLT_Write);
1020 Вызывает Factories.Remove(InFormatName)
```

<a id="sym-1317329"></a>

## IAudioInfoFactoryRegistry::Get::FConcreteRegistry::Find

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 1022 · function

```
IAudioInfoFactory * IAudioInfoFactoryRegistry::Get::FConcreteRegistry::Find(FName InFormat) const
```

AST · строки 1022–1030

```
1024 Объявляет — FRWScopeLock Lock(FactoriesRWLock, FRWScopeLockType::SLT_ReadOnly);
1025 Если ( IAudioInfoFactory* const* Factory = Factories.Find(InFormat))
1027   Возвращает *Factory
1029 Возвращает nullptr
```

<a id="sym-1317330"></a>

## IAudioInfoFactoryRegistry::Get::FConcreteRegistry::Create

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 1032 · function

```
ICompressedAudioInfo * IAudioInfoFactoryRegistry::Get::FConcreteRegistry::Create(FName InFormat,FName InAssetName) const
```

AST · строки 1032–1052

```
1034 Если (!Overrides.IsEmpty() && !InAssetName.IsNone())
1037   Объявляет — FRWScopeLock Lock(FactoriesRWLock, FRWScopeLockType::SLT_ReadOnly);
1038   Перебор — for (IAudioDecoderOverride* Override : Overrides)
1040     Объявляет — ICompressedAudioInfo* Info = Override->CreateOverrideDecoder(InAssetName);
1041     Если (Info)
1043       Возвращает Info
1047 Если (IAudioInfoFactory* Factory = Find(InFormat))
1049   Возвращает Factory->Create()
1051 Возвращает nullptr
```

<a id="sym-1317331"></a>

## IAudioInfoFactoryRegistry::Get::FConcreteRegistry::RegisterOverride

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 1054 · function

```
void IAudioInfoFactoryRegistry::Get::FConcreteRegistry::RegisterOverride(IAudioDecoderOverride * Override)
```

AST · строки 1054–1058

```
1056 Объявляет — FRWScopeLock Lock(FactoriesRWLock, FRWScopeLockType::SLT_Write);
1057 Вызывает Overrides.Add(Override)
```

<a id="sym-1317332"></a>

## IAudioInfoFactoryRegistry::Get::FConcreteRegistry::UnregisterOverride

Source/Runtime/Engine/Private/AudioDecompress.cpp, строка 1060 · function

```
void IAudioInfoFactoryRegistry::Get::FConcreteRegistry::UnregisterOverride(IAudioDecoderOverride * Override)
```

AST · строки 1060–1064

```
1062 Объявляет — FRWScopeLock Lock(FactoriesRWLock, FRWScopeLockType::SLT_Write);
1063 Вызывает Overrides.Remove(Override)
```

<a id="sym-1317333"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 41 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAudioDerivedData,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1317334"></a>

## AudioCookStats::__anon3718c3470102

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 59 · function

```
AudioCookStats::__anon3718c3470102(FCookStatsManager::AddStatFuncRef AddStat)
```

Лямбда AST · строки 59–62

```
58 Захват лямбды — []
60 Вызывает UsageStats.LogStats(AddStat, TEXT("Audio.Usage"), TEXT("Inline"))
61 Вызывает StreamingChunkUsageStats.LogStats(AddStat, TEXT("Audio.Usage"), TEXT("Streaming"))
```

<a id="sym-1317335"></a>

## AudioDerivedDataPrivate::ArrayPcm16ToFloat

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 76 · function

```
void AudioDerivedDataPrivate::ArrayPcm16ToFloat(TArrayView<const int16> InView,TArrayView<float> OutView)
```

AST · строки 76–88

```
78 Вызывает check(InView.Num() == OutView.Num())
80 Объявляет — const int16* InData = InView.GetData();
81 Объявляет — float* OutData = OutView.GetData();
82 Объявляет — const uint32 Num = InView.Num();
84 Цикл — for (uint32 i = 0; i < Num; i++)
86   Записывает в OutData[i] значение (float)InData[i] / FloatToPcm16Scalar
```

<a id="sym-1317336"></a>

## AudioDerivedDataPrivate::ArrayFloatToPcm16

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 90 · function

```
void AudioDerivedDataPrivate::ArrayFloatToPcm16(TArrayView<const float> InView,TArrayView<int16> OutView)
```

AST · строки 90–102

```
92 Вызывает check(InView.Num() == OutView.Num())
94 Объявляет — const float* InData = InView.GetData();
95 Объявляет — int16* OutData = OutView.GetData();
96 Объявляет — const uint32 Num = InView.Num();
98 Цикл — for (uint32 i = 0; i < Num; i++)
100   Записывает в OutData[i] значение (int16)(InData[i] * FloatToPcm16Scalar)
```

<a id="sym-1317337"></a>

## FStreamedAudioBuildScope::FStreamedAudioBuildScope

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 112 · function

```
FStreamedAudioBuildScope::FStreamedAudioBuildScope(const FStreamedAudioPlatformData * PlatformData)
```

AST · строки 112–116

```
114 Записывает в PreviousScope значение PlatformDataBeingAsyncCompiled
115 Записывает в PlatformDataBeingAsyncCompiled значение PlatformData
```

<a id="sym-1317338"></a>

## FStreamedAudioBuildScope::~FStreamedAudioBuildScope

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 118 · function

```
FStreamedAudioBuildScope::~FStreamedAudioBuildScope()
```

AST · строки 118–122

```
120 Вызывает check(PlatformDataBeingAsyncCompiled)
121 Записывает в PlatformDataBeingAsyncCompiled значение PreviousScope
```

<a id="sym-1317339"></a>

## FStreamedAudioBuildScope::ShouldWaitOnIncompleteProperties

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 124 · function

```
bool FStreamedAudioBuildScope::ShouldWaitOnIncompleteProperties(const FStreamedAudioPlatformData * PlatformData)
```

Результат определяет оператор != для левого операнда PlatformDataBeingAsyncCompiled и правого операнда PlatformData.

AST · строки 124–127

```
126 Возвращает PlatformDataBeingAsyncCompiled != PlatformData
```

<a id="sym-1317340"></a>

## FStreamedAudioPlatformData::GetChunks

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 139 · function

```
TIndirectArray<struct FStreamedAudioChunk> & FStreamedAudioPlatformData::GetChunks() const
```

Границы Ctags · строки 139–149

```
141 Ветка препроцессора — #if WITH_EDITORONLY_DATA
142   Если (FStreamedAudioBuildScope::ShouldWaitOnIncompleteProperties(this))
145     Вызывает const_cast<FStreamedAudioPlatformData*>(this)->FinishCache()
148 Возвращает const_cast<FStreamedAudioPlatformData*>(this)->Chunks
```

<a id="sym-1317341"></a>

## FStreamedAudioPlatformData::GetNumChunks

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 151 · function

```
int32 FStreamedAudioPlatformData::GetNumChunks() const
```

AST · строки 151–162

```
153 Ветка препроцессора — #if WITH_EDITORONLY_DATA
154   Если (FStreamedAudioBuildScope::ShouldWaitOnIncompleteProperties(this))
157     Вызывает const_cast<FStreamedAudioPlatformData*>(this)->FinishCache()
161 Возвращает Chunks.Num()
```

<a id="sym-1317342"></a>

## FStreamedAudioPlatformData::GetAudioFormat

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 164 · function

```
FName FStreamedAudioPlatformData::GetAudioFormat() const
```

AST · строки 164–175

```
166 Ветка препроцессора — #if WITH_EDITORONLY_DATA
167   Если (FStreamedAudioBuildScope::ShouldWaitOnIncompleteProperties(this))
170     Вызывает const_cast<FStreamedAudioPlatformData*>(this)->FinishCache()
174 Возвращает AudioFormat
```

<a id="sym-1317343"></a>

## LexToString

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 193 · function

```
const TCHAR * LexToString(const ESoundwaveSampleRateSettings Enum)
```

AST с фрагментами · строки 193–200

```
195 Выбор ветви — switch (Enum)
197   Вызывает FOREACH_ENUM_ESOUNDWAVESAMPLERATESETTINGS(CASE_ENUM_TO_TEXT)
199 Возвращает TEXT("<Unknown ESoundwaveSampleRateSettings>")
```

<a id="sym-1317344"></a>

## GetSoundWaveHash

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 202 · function

```
FString GetSoundWaveHash(const USoundWave & InWave,const ITargetPlatform * InTargetPlatform)
```

AST · строки 202–232

```
208 Операция — using FPCU = FPlatformCompressionUtilities;
209 Объявляет — FString SoundWaveHash;
210 Вызывает FPCU::AppendHash(SoundWaveHash, TEXT("QLT"), InWave.GetCompressionQuality())
211 Вызывает FPCU::AppendHash(SoundWaveHash, TEXT("CHN"), InWave.NumChannels)
212 Вызывает FPCU::AppendHash(SoundWaveHash, TEXT("SRQ"), InWave.SampleRateQuality)
213 Вызывает FPCU::AppendHash(SoundWaveHash, TEXT("CK1"), InWave.GetSizeOfFirstAudioChunkInSeconds(InTargetPlatform))
216 Если (InWave.IsCloudStreamingEnabled())
218   Объявляет — IModularFeatures::FScopedLockModularFeatureList ScopedLockModularFeatureList;
219   Объявляет — TArray<Audio::ISoundWaveCloudStreamingFeature*> Features = IModularFeatures::Get().GetModularFeatureImplementations<Audio::ISoundWaveCloudStreamingFeature>(Audio::ISoundWaveCloudStreamingFeature::GetModularFeatureName());
220   Цикл — for(int32 i=0; i<Features.Num(); ++i)
222     Если (Features[i]->CanOverrideFormat(&InWave))
224       Объявляет — FString Hash = Features[i]->GetOverrideParameterDDCHash(&InWave);
225       Вызывает FPCU::AppendHash(SoundWaveHash, TEXT("CSP"), Hash)
226       Выходит из ближайшего цикла или switch — break;
231 Возвращает SoundWaveHash
```

<a id="sym-1317345"></a>

## GetSoundWaveRawDataHash

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 234 · function

```
FString GetSoundWaveRawDataHash(const USoundWave & InWave)
```

AST · строки 234–238

```
236 Объявляет — const USoundWave::FEditorAudioBulkData& RawData = InWave.RawData;
237 Возвращает LexToString(RawData.RawData.GetPayloadId())
```

<a id="sym-1317346"></a>

## GetWaveformTransformationHash

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 240 · function

```
FString GetWaveformTransformationHash(const USoundWave & InWave)
```

AST · строки 240–256

```
243 Объявляет — FString WaveformTransformationHash;
245 Объявляет — const TArray<TObjectPtr<UWaveformTransformationBase>>& Transformations = InWave.Transformations;
247 Перебор — for (const TObjectPtr<UWaveformTransformationBase>& Transformation : Transformations)
249   Если (Transformation)
251     Обновляет WaveformTransformationHash операцией += с Transformation->GetTransformationHash()
255 Возвращает WaveformTransformationHash
```

<a id="sym-1317347"></a>

## GetStreamedAudioDerivedDataKeySuffix

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 264 · function

```
void GetStreamedAudioDerivedDataKeySuffix(const USoundWave & SoundWave,FName AudioFormatName,const FPlatformAudioCookOverrides * CompressionOverrides,const ITargetPlatform * InTargetPlatform,FString & OutKeySuffix)
```

AST · строки 264–318

```
272 Объявляет — uint16 Version = 0;
273 Объявляет — bool bFormatUsingStreamingSeekTables = false;
276 Объявляет — ITargetPlatformManagerModule* TPM = GetTargetPlatformManager();
277 Если (TPM)
279   Объявляет — const IAudioFormat* AudioFormat = TPM->FindAudioFormat(AudioFormatName);
280   Если (AudioFormat)
282     Записывает в Version значение AudioFormat->GetVersion(AudioFormatName)
283     Записывает в bFormatUsingStreamingSeekTables значение AudioFormat->RequiresStreamingSeekTable()
287 Объявляет — FString AudioFormatNameString = AudioFormatName.ToString();
290 Если (CompressionOverrides)
292   Вызывает FPlatformAudioCookOverrides::GetHashSuffix(CompressionOverrides, AudioFormatNameString)
297 Если (const int16 SeekTableVersion = FStreamedAudioChunkSeekTable::GetVersion(); SeekTableVersion != 0 && bFormatUsingStreamingSeekTables)
299   Обновляет AudioFormatNameString операцией += с FString::Printf(TEXT("_STVER=%d"), SeekTableVersion)
302 Объявляет — const FString SoundWaveHash = GetSoundWaveHash(SoundWave, InTargetPlatform);
305 Записывает в OutKeySuffix значение FString::Printf(TEXT("%s_%d_%s_%s"), *AudioFormatNameString, Version, *SoundWaveHash, *SoundWave.CompressedDataGuid.ToString() )
312 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
316   Вызывает OutKeySuffix.Append(TEXT("_arm64"))
```

<a id="sym-1317348"></a>

## GetStreamedAudioDerivedDataKeyFromSuffix

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 325 · function

```
void GetStreamedAudioDerivedDataKeyFromSuffix(const FString & KeySuffix,FString & OutKey)
```

AST · строки 325–332

```
327 Записывает в OutKey значение FDerivedDataCacheInterface::BuildCacheKey( TEXT("STREAMEDAUDIO"), STREAMEDAUDIO_DERIVEDDATA_VER, *KeySuffix )
```

<a id="sym-1317349"></a>

## GetStreamedAudioDerivedChunkKey

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 340 · function

```
void GetStreamedAudioDerivedChunkKey(int32 ChunkIndex,const FStreamedAudioChunk & Chunk,const FString & KeySuffix,FString & OutKey)
```

AST · строки 340–352

```
347 Записывает в OutKey значение FDerivedDataCacheInterface::BuildCacheKey( TEXT("STREAMEDAUDIO"), STREAMEDAUDIO_DERIVEDDATA_VER, *FString::Printf(TEXT("%s_CHUNK%u_%d"), *KeySuffix, ChunkIndex, Chunk.DataSize) )
```

<a id="sym-1317350"></a>

## GetStreamedAudioDerivedDataKey

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 360 · function

```
void GetStreamedAudioDerivedDataKey(const USoundWave & SoundWave,FName AudioFormatName,const FPlatformAudioCookOverrides * CompressionOverrides,const ITargetPlatform * InTargetPlatform,FString & OutKey)
```

AST · строки 360–371

```
368 Объявляет — FString KeySuffix;
369 Вызывает GetStreamedAudioDerivedDataKeySuffix(SoundWave, AudioFormatName, CompressionOverrides, InTargetPlatform, KeySuffix)
370 Вызывает GetStreamedAudioDerivedDataKeyFromSuffix(KeySuffix, OutKey)
```

<a id="sym-1317351"></a>

## GetWaveFormatForRunningPlatform

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 377 · function

```
FName GetWaveFormatForRunningPlatform(USoundWave & SoundWave)
```

AST · строки 377–391

```
380 Объявляет — ITargetPlatformManagerModule* TPM = GetTargetPlatformManager();
381 Если (TPM)
383   Объявляет — ITargetPlatform* CurrentPlatform = TPM->GetRunningTargetPlatform();
385   Вызывает check( CurrentPlatform != nullptr )
387   Возвращает CurrentPlatform->GetWaveFormat(&SoundWave)
390 Возвращает NAME_None
```

<a id="sym-1317352"></a>

## GetCookOverridesForRunningPlatform

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 393 · function

```
const FPlatformAudioCookOverrides * GetCookOverridesForRunningPlatform()
```

Возвращает результат FPlatformCompressionUtilities::GetCookOverrides с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает FPlatformCompressionUtilities::GetCookOverrides(nullptr)
```

<a id="sym-1317353"></a>

## PutDerivedDataInCache

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 405 · function

```
uint32 PutDerivedDataInCache(FStreamedAudioPlatformData * DerivedData,const FString & DerivedDataKeySuffix,const FStringView & SoundWaveName)
```

AST с фрагментами · строки 405–456

```
411 Объявляет — TArray<uint8> RawDerivedData;
412 Объявляет — FString DerivedDataKey;
413 Объявляет — uint32 TotalBytesPut = 0;
416 Вызывает GetStreamedAudioDerivedDataKeyFromSuffix(DerivedDataKeySuffix, DerivedDataKey)
418 Объявляет — FString LogString;
419 Если (UE_LOG_ACTIVE(LogAudio,Verbose))
421   Записывает в LogString значение FString::Printf( TEXT("Storing Streamed Audio in DDC:\n  Key: %s\n  Format: %s\n"), *DerivedDataKey, *DerivedData->AudioFormat.ToString() )
429 Объявляет — const int32 ChunkCount = DerivedData->Chunks.Num();
430 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < ChunkCount; ++ChunkIndex)
432   Объявляет — FString ChunkDerivedDataKey;
433   Объявляет — FStreamedAudioChunk& Chunk = DerivedData->Chunks[ChunkIndex];
434   Вызывает GetStreamedAudioDerivedChunkKey(ChunkIndex, Chunk, DerivedDataKeySuffix, ChunkDerivedDataKey)
436   Если (UE_LOG_ACTIVE(LogAudio,Verbose))
438     Обновляет LogString операцией += с FString::Printf(TEXT("  Chunk%d %" INT64_FMT " bytes %s\n"), ChunkIndex, Chunk.BulkData.GetBulkDataSize(), *ChunkDerivedDataKey )
445   Обновляет TotalBytesPut операцией += с Chunk.StoreInDerivedDataCache(ChunkDerivedDataKey, SoundWaveName)
450 Объявляет — FMemoryWriter Ar(RawDerivedData, /*bIsPersistent=*/ true);
451 Вызывает DerivedData->Serialize(Ar, NULL)
452 Вызывает GetDerivedDataCacheRef().Put(*DerivedDataKey, RawDerivedData, SoundWaveName)
453 Обновляет TotalBytesPut операцией += с RawDerivedData.Num()
454 Вызывает UE_LOGF(LogAudio, Verbose, "%ls  Derived Data: %d bytes", *LogString, RawDerivedData.Num())
455 Возвращает TotalBytesPut
```

<a id="sym-1317354"></a>

## FStreamedAudioCacheDerivedDataWorker::GetCompressedData

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 509 · function

```
bool FStreamedAudioCacheDerivedDataWorker::GetCompressedData(FAudioCookOutputs & OutData)
```

AST · строки 509–526

```
511 Если (CompressedAudioHandle)
513   Вызывает GetDerivedDataCacheRef().WaitAsynchronousCompletion(CompressedAudioHandle)
514   Объявляет — TArray<uint8> ByteStream;
515   Объявляет — const bool bResult = GetDerivedDataCacheRef().GetAsynchronousResults(CompressedAudioHandle, ByteStream);
516   Если (bResult)
518     Объявляет — FMemoryReader Reader(ByteStream);
519     Вызывает ensure(OutData.Serialize(Reader))
521   Записывает в CompressedAudioHandle значение 0
522   Возвращает bResult && OutData.EncodedData.Num() > 0
525 Возвращает false
```

<a id="sym-1317355"></a>

## FStreamedAudioCacheDerivedDataWorker::MakeChunkSeekTable

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 528 · function

```
void FStreamedAudioCacheDerivedDataWorker::MakeChunkSeekTable(const IAudioFormat::FSeekTable & InTable,uint32 InChunkStart,uint32 InChunkEnd,FStreamedAudioChunkSeekTable & Out)
```

AST · строки 528–550

```
530 Объявляет — int32 SearchFrom = Algo::LowerBound(InTable.Offsets, InChunkStart);
531 Если (SearchFrom < 0)
533   Завершает вызов без значения
536 Цикл — for (int32 i=SearchFrom;i<InTable.Offsets.Num();++i)
538   Объявляет — uint32 Offset = InTable.Offsets[i];
539   Объявляет — uint32 TimeInAudioFrames = InTable.Times[i];
541   Если (Offset > InChunkEnd)
543     Выходит из ближайшего цикла или switch — break;
545   Если (Offset >= InChunkStart && Offset < InChunkEnd)
547     Вызывает Out.Add(TimeInAudioFrames,Offset - InChunkStart)
```

<a id="sym-1317356"></a>

## FStreamedAudioCacheDerivedDataWorker::PrefixChunkWithSeekTable

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 553 · function

```
int32 FStreamedAudioCacheDerivedDataWorker::PrefixChunkWithSeekTable(FStreamedAudioChunkSeekTable & InSeekTable,TArray<uint8> & InOutChunkBytes)
```

AST · строки 553–560

```
555 Объявляет — TArray<uint8> Bytes;
556 Объявляет — FMemoryWriter Writer(Bytes);
557 Вызывает InSeekTable.Serialize(Writer)
558 Вызывает InOutChunkBytes.Insert(Bytes,0)
559 Возвращает Bytes.Num()
```

<a id="sym-1317357"></a>

## FStreamedAudioCacheDerivedDataWorker::DetermineSeekTableMode

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 562 · function

```
EChunkSeekTableMode FStreamedAudioCacheDerivedDataWorker::DetermineSeekTableMode(const IAudioFormat::FSeekTable & InTable)
```

AST · строки 562–577

```
564 Объявляет — const TArray<uint32>& Times = InTable.Times;
565 Если (InTable.Times.Num()>2)
567   Объявляет — int32 Delta = Times[1] - Times[0];
568   Цикл — for (int32 i = 2; i < Times.Num(); ++i)
570     Если (Times[i] - Times[i - 1] != Delta)
572       Возвращает EChunkSeekTableMode::VariableSamplesPerEntry
576 Возвращает EChunkSeekTableMode::ConstantSamplesPerEntry
```

<a id="sym-1317358"></a>

## FStreamedAudioCacheDerivedDataWorker::CreateChunkSeektableAndPrefix

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 579 · function

```
void FStreamedAudioCacheDerivedDataWorker::CreateChunkSeektableAndPrefix(const EChunkSeekTableMode InMode,const IAudioFormat::FSeekTable & InTable,const uint32 InChunkStart,const uint32 InChunkEnd,TArray<uint8> & OutChunk,TArray<uint32> & OutChunkOffsets,const int32 InEstimatedSeekTableSize,const int32 InBlockCount,const uint32 InAudioSize,const int32 InBudget)
```

AST · строки 579–592

```
582 Объявляет — FStreamedAudioChunkSeekTable ChunkTable(InMode);
583 Вызывает MakeChunkSeekTable(InTable, InChunkStart, InChunkEnd, ChunkTable)
584 Объявляет — const int32 SeekTableSize = PrefixChunkWithSeekTable(ChunkTable, OutChunk);
586 Вызывает ensureMsgf(SeekTableSize == InEstimatedSeekTableSize, TEXT("FStreamedAudioChunkSeekTable:CalcSize doesn't match Serialize. SerializedSize=%d, CaclSize=%d"), SeekTableSize, InEstimatedSeekTableSize)
587 Вызывает ensureMsgf(OutChunk.Num() <= InBudget, TEXT("Chunk is over budget: Size=%d, Budget=%d"), OutChunk.Num(), InBudget)
588 Вызывает ensure(SeekTableSize + InAudioSize == OutChunk.Num())
589 Вызывает ensureMsgf(InBlockCount == ChunkTable.Num(), TEXT("Expecting to have same number of items in our table as we're budgeted for: Planned=%d, Table=%d"), InBlockCount, ChunkTable.Num())
591 Вызывает OutChunkOffsets.Add(ChunkTable.FindTime(0))
```

<a id="sym-1317359"></a>

## FStreamedAudioCacheDerivedDataWorker::SplitUsingSeekTable

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 594 · function

```
bool FStreamedAudioCacheDerivedDataWorker::SplitUsingSeekTable(const IAudioFormat::FSeekTable & InTable,const FAudioCookOutputs & InCookOuputs,TArray<TArray<uint8>> & OutBuffers,const int32 InFirstChunkMaxSize,const int32 InMaxChunkSize,TArray<uint32> & OutChunkOffsets,const uint32 InFirstAudioChunkMaxLengthInAudioFrames,const uint32 InMaxChunkLengthInFrames) const
```

AST · строки 594–738

```
606 Объявляет — const TArray<uint8>& InSrcBuffer = InCookOuputs.EncodedData;
607 Объявляет — const TArray<uint32>& Offsets = InTable.Offsets;
608 Объявляет — const TArray<uint32>& Times = InTable.Times;
611 Если (!ensure(Offsets.Num() == Times.Num()))
613   Возвращает false
617 Если (Offsets.IsEmpty() || InSrcBuffer.IsEmpty() || InFirstChunkMaxSize <= 0 || InMaxChunkSize <=0)
619   Возвращает false
622 Объявляет — const EChunkSeekTableMode Mode = DetermineSeekTableMode(InTable);
624 Объявляет — uint8 const* Source = InSrcBuffer.GetData();
625 Объявляет — const uint32 SourceLen = InSrcBuffer.Num();
626 Объявляет — uint8 const* SourceEnd = Source + SourceLen;
628 Объявляет — uint8 const* ChunkStart = Source;
629 Объявляет — uint8 const* Current = Source + Offsets[0];
631 Объявляет — int32 BlockCount = 0;
632 Объявляет — int32 CurrentBlock = 0;
633 Объявляет — int32 CurrentAudioFrameCount = 0;
635 Объявляет — uint32 Budget = InFirstChunkMaxSize;
636 Объявляет — uint32 AudioFrameBudget = InFirstAudioChunkMaxLengthInAudioFrames;
638 Цикл с условием — while (Current < SourceEnd)
641   Объявляет — const uint32 BlockStart = Offsets[CurrentBlock];
642   Объявляет — const uint32 BlockEnd = CurrentBlock < Offsets.Num() - 1 ? Offsets[CurrentBlock + 1] : SourceLen;
643   Если (!ensureMsgf(BlockStart < BlockEnd, TEXT("Malformed Table: BlockStart=%u, BlockEnd=%u"), BlockStart, BlockEnd))
645     Возвращает false
647   Объявляет — const uint32 BlockSize = BlockEnd - BlockStart;
648   Если (!ensureMsgf(BlockSize < 1024*1024, TEXT("Malformed Table: Block is too large to be real. BlockSize=%u"), BlockSize) )
650     Возвращает false
655   Объявляет — const uint32 BlockStartTime = Times[CurrentBlock];
656   Объявляет — const uint32 BlockEndTime = CurrentBlock + 1 < Times.Num()-1 ? Times[CurrentBlock + 1] : BlockStartTime;
657   Если (!ensureMsgf(BlockStartTime <= BlockEndTime, TEXT("Malformed Table: Block times out of order. BlockStartTime=%u, BlockEndTime=%u, CurrentBlock=%d"), BlockStartTime, BlockEnd, CurrentBlock))
659     Возвращает false
661   Объявляет — const uint32 BlockLengthAudioFrames = BlockEndTime - BlockStartTime;
664   Объявляет — const int32 CurrentTableSize = FStreamedAudioChunkSeekTable::CalcSize(BlockCount, Mode);
665   Вызывает checkf(CurrentTableSize >= 0, TEXT("CurrentTableSize=%d"), CurrentTableSize)
666   Объявляет — const uint32 CurrentChunkSize = (Current - ChunkStart) + CurrentTableSize;
669   Объявляет — const int32 NewTableSize = FStreamedAudioChunkSeekTable::CalcSize(BlockCount + 1, Mode);
670   Вызывает checkf(NewTableSize >= 0, TEXT("NewTableSize=%d"), NewTableSize)
671   Объявляет — const int32 TableDelta = NewTableSize - CurrentTableSize;
672   Вызывает checkf(TableDelta > 0, TEXT("Table should grow when we add a new entry: TableDelta=%d"), TableDelta)
675   Вызывает check(Budget > 0)
676   Объявляет — const bool bOverSize = (CurrentChunkSize + BlockSize + TableDelta) > Budget;
677   Объявляет — const bool bOverLength = AudioFrameBudget > 0 && CurrentAudioFrameCount > 0 && (CurrentAudioFrameCount + BlockLengthAudioFrames > AudioFrameBudget);
679   Если (bOverSize || bOverLength)
682     Объявляет — TArray<uint8> Chunk(ChunkStart, Current - ChunkStart);
683     Объявляет — const int32 AudioSize = Chunk.Num();
685     Вызывает CreateChunkSeektableAndPrefix(Mode, InTable, ChunkStart-Source, Current-Source, Chunk, OutChunkOffsets, CurrentTableSize, BlockCount, AudioSize, Budget)
687     Вызывает UE_LOGF(LogAudio, Verbose, "Adding Chunk %d because (%ls): Blocks=%d (%u bytes), AudioFrames=%u (%2.2f seconds), SeekTableEntries=%d (%d bytes), ChunkSize=%u bytes, PercentFull=%2.2f, Remaining=%u bytes", OutBuffers.Num(), bOverSize ? TEXT("Enough Bytes") : TEXT("Enough Samples"), BlockCount, AudioSize, CurrentAudioFrameCount, (float)CurrentAudioFrameCount / InCookOuputs.SampleRate, BlockCount, CurrentTableSize, Chunk.Num(), ((float)Chunk.Num() / Budget) * 100.f, Budget-Chunk.Num() )
692     Вызывает OutBuffers.Add(Chunk)
695     Записывает в ChunkStart значение Current
696     Записывает в BlockCount значение 0
697     Записывает в CurrentAudioFrameCount значение 0
700     Записывает в Budget значение InMaxChunkSize
704     Объявляет — const bool bIsFirstAudioChunk = OutBuffers.Num() == 1;
705     Записывает в AudioFrameBudget значение bIsFirstAudioChunk ? InFirstAudioChunkMaxLengthInAudioFrames : InMaxChunkLengthInFrames
708     Переходит к следующей итерации — continue;
712   Обновляет Current операцией += с BlockSize
713   Обновляет CurrentAudioFrameCount операцией += с BlockLengthAudioFrames
714   Операция — BlockCount++
715   Операция — CurrentBlock++
717   Вызывает UE_LOGF(LogAudio, VeryVerbose, "\tAdding Block: Chunk_Block_Count=%d, BlockSize=%d, ChunkSize=%lld", BlockCount, BlockSize, Current - ChunkStart)
721 Если (Current - ChunkStart)
724   Объявляет — TArray<uint8> Chunk(ChunkStart, Current - ChunkStart);
725   Объявляет — const int32 AudioSize = Chunk.Num();
726   Объявляет — const int32 CurrentTableSize = FStreamedAudioChunkSeekTable::CalcSize(BlockCount, Mode);
727   Вызывает CreateChunkSeektableAndPrefix(Mode, InTable, ChunkStart - Source, Current - Source, Chunk, OutChunkOffsets, CurrentTableSize, BlockCount, AudioSize, Budget)
729   Вызывает UE_LOGF(LogAudio, Verbose, "Adding FINAL Chunk %d because (%ls): Blocks=%d (%u bytes), AudioFrames=%u (%2.2f seconds), SeekTableEntries=%d (%d bytes), ChunkSize=%u bytes, PercentFull=%2.2f, Remaining=%u bytes", OutBuffers.Num(), TEXT("EOF"), BlockCount, AudioSize, CurrentAudioFrameCount, (float)CurrentAudioFrameCount / InCookOuputs.SampleRate, BlockCount, CurrentTableSize, Chunk.Num(), ((float)Chunk.Num() / Budget) * 100.f, Budget-Chunk.Num() )
734   Вызывает OutBuffers.Add(Chunk)
737 Возвращает true
```

<a id="sym-1317360"></a>

## FStreamedAudioCacheDerivedDataWorker::SplitDataForStreaming

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 740 · function

```
bool FStreamedAudioCacheDerivedDataWorker::SplitDataForStreaming(const IAudioFormat * InFormat,const FAudioCookOutputs & InCookOutputs,TArray<TArray<uint8>> & OutBuffers,const int32 InFirstChunkMaxSize,const int32 InMaxChunkSize,TArray<uint32> & OutChunkOffsets,const uint32 InFirstChunkMaxLengthAudioFrames,const uint32 InMaxChunkLengthAudioFrames) const
```

AST · строки 740–769

```
744 Если (const bool bRequiresSeekTable = InFormat->RequiresStreamingSeekTable())
748   Объявляет — FAudioCookOutputs InSrcBufferCopy = InCookOutputs;
750   Объявляет — IAudioFormat::FSeekTable Table;
751   Если (!ensureMsgf(InFormat->ExtractSeekTableForStreaming(InSrcBufferCopy.EncodedData, Table), TEXT("SoundWave: '%s' requires a Seektable, but doesn't contain one."), *SoundWaveFullName))
753     Возвращает false
758   Объявляет — int32 FirstChunkMaxLengthAudioFrames = InFirstChunkMaxLengthAudioFrames;
759   Если (FirstChunkMaxLengthAudioFrames > 0)
761     Записывает в FirstChunkMaxLengthAudioFrames значение FMath::Max(MONO_PCM_BUFFER_SAMPLES, FirstChunkMaxLengthAudioFrames)
764   Возвращает SplitUsingSeekTable(Table, InSrcBufferCopy,OutBuffers,InFirstChunkMaxSize,InMaxChunkSize, OutChunkOffsets, FirstChunkMaxLengthAudioFrames, InMaxChunkLengthAudioFrames)
768 Возвращает InFormat->SplitDataForStreaming(InCookOutputs.EncodedData, OutBuffers, InFirstChunkMaxSize, InMaxChunkSize)
```

<a id="sym-1317361"></a>

## FStreamedAudioCacheDerivedDataWorker::BuildStreamedAudio

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 772 · function

```
void FStreamedAudioCacheDerivedDataWorker::BuildStreamedAudio()
```

AST · строки 772–1004

```
774 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildStreamedAudio)
776 Если (bIsProcedural)
778   Завершает вызов без значения
781 Вызывает DerivedData->Chunks.Empty()
783 Объявляет — ITargetPlatformManagerModule* TPM = GetTargetPlatformManager();
784 Объявляет — const IAudioFormat* AudioFormat = NULL;
785 Если (TPM)
787   Записывает в AudioFormat значение TPM->FindAudioFormat(AudioFormatName)
790 Если (AudioFormat)
792   Записывает в DerivedData->AudioFormat значение AudioFormatName
794   Объявляет — FAudioCookOutputs CookOutputs;
795   Если (GetCompressedData(CookOutputs))
797     Объявляет — TArray<TArray<uint8>> ChunkBuffers;
800     Объявляет — int32 MaxChunkSizeForCurrentWave = 256 * 1024;
803     Объявляет — int32 ZerothChunkSize = MaxChunkSizeForCurrentWave;
805     Объявляет — const int32 MinimumChunkSize = AudioFormat->GetMinimumSizeForInitialChunk(AudioFormatName, CookOutputs.EncodedData);
806     Объявляет — const bool bForceLegacyStreamChunking = bIsStreaming && CompressionOverrides && CompressionOverrides->StreamCachingSettings.bForceLegacyStreamChunking;
809     Если (ZerothChunkSizeSoundWaveOverride > 0)
811       Записывает в ZerothChunkSize значение FMath::Max(MinimumChunkSize, ZerothChunkSizeSoundWaveOverride)
813     Иначе
816       Вызывает checkf(CookOutputs.EncodedData.Num() == 0 || MinimumChunkSize != 0, TEXT("To use Load On Demand, please override GetMinimumSizeForInitialChunk"))
819       Если (bForceLegacyStreamChunking)
821         Объявляет — int32 LegacyZerothChunkSize = CompressionOverrides->StreamCachingSettings.ZerothChunkSizeForLegacyStreamChunkingKB * 1024;
822         Если (LegacyZerothChunkSize == 0)
824           Записывает в LegacyZerothChunkSize значение MaxChunkSizeForCurrentWave
827         Записывает в ZerothChunkSize значение LegacyZerothChunkSize
829       Иначе
832         Записывает в ZerothChunkSize значение MinimumChunkSize
836     Если (!bForceLegacyStreamChunking)
839       Записывает в MaxChunkSizeForCurrentWave значение FPlatformCompressionUtilities::GetMaxChunkSizeForCookOverrides(CompressionOverrides)
842       Объявляет — const int32 MaxChunkSizeOverrideBytes = CompressionOverrides->StreamCachingSettings.MaxChunkSizeOverrideKB * 1024;
843       Если (MaxChunkSizeOverrideBytes > 0)
845         Записывает в MaxChunkSizeForCurrentWave значение FMath::Min(MaxChunkSizeOverrideBytes, MaxChunkSizeForCurrentWave)
851     Вызывает check(ZerothChunkSize != 0 && MaxChunkSizeForCurrentWave != 0)
855     Объявляет — const bool bInlineFirstAudioChunk = CompressionOverrides->bInlineFirstAudioChunk && !bForceLegacyStreamChunking;
856     Объявляет — uint32 MaxLengthOfFirstAudioChunkInFrames = MAX_uint32;
857     Если (bInlineFirstAudioChunk)
859       Записывает в MaxLengthOfFirstAudioChunkInFrames значение CookOutputs.SampleRate * SizeOfFirstAudioChunkInSeconds
862     Объявляет — TArray<uint32> ChunkOffsets;
863     Если (SplitDataForStreaming(AudioFormat, CookOutputs, ChunkBuffers, ZerothChunkSize, MaxChunkSizeForCurrentWave, ChunkOffsets, MaxLengthOfFirstAudioChunkInFrames, MAX_uint32))
867       Вызывает UE_LOGF(LogAudio, Display, "Chunk stats for (%ls: Duration=%2.2f secs, Channels=%d), Settings(FirstChunkSize=%u frames, InlineFirst=%ls, MaxChunkSize=%d), Chunks=%d, Chunk0=%d bytes, Chunk1=%d bytes, ChunkN=%d)", *SoundWaveFullName,(float)CookOutputs.NumFrames / CookOutputs.SampleRate, CookOutputs.NumChannels, MaxLengthOfFirstAudioChunkInFrames, ToCStr(LexToString(bInlineFirstAudioChunk)), MaxChunkSizeForCurrentWave, ChunkBuffers.Num(), ChunkBuffers.IsValidIndex(0) ? ChunkBuffers[0].Num() : 0, ChunkBuffers.IsValidIndex(1) ? ChunkBuffers[1].Num() : 0, ChunkBuffers.IsValidIndex(2) ? ChunkBuffers[2].Num() : 0 )
876       Если (ChunkBuffers.Num() > 32)
878         Вызывает UE_LOGF(LogAudio, Display, "Sound Wave %ls is very large, requiring %d chunks.", *SoundWaveFullName, ChunkBuffers.Num())
881       Если (ChunkBuffers.Num() > 0)
884         Объявляет — int32 AudioDataSize = ChunkBuffers[0].Num();
887         Объявляет — int32 ChunkIndex = DerivedData->Chunks.Add(new FStreamedAudioChunk());
888         Объявляет — FStreamedAudioChunk* NewChunk = &(DerivedData->Chunks[ChunkIndex]);
891         Записывает в NewChunk->AudioDataSize значение AudioDataSize
892         Записывает в NewChunk->DataSize значение AudioDataSize
893         Записывает в NewChunk->SeekOffsetInAudioFrames значение ChunkOffsets.IsValidIndex(ChunkIndex) ? ChunkOffsets[ChunkIndex] : INDEX_NONE
895         Если (NewChunk->BulkData.IsLocked())
897           Вызывает UE_LOGF(LogAudioDerivedData, Warning, "While building split chunk for streaming: Raw PCM data already being written to. Chunk Index: 0 SoundWave: %ls ", *SoundWaveFullName)
900         Вызывает NewChunk->BulkData.Lock(LOCK_READ_WRITE)
901         Объявляет — void* NewChunkData = NewChunk->BulkData.Realloc(NewChunk->AudioDataSize);
902         Вызывает FMemory::Memcpy(NewChunkData, ChunkBuffers[0].GetData(), AudioDataSize)
903         Вызывает NewChunk->BulkData.Unlock()
907       Цикл — for (int32 ChunkIndex = 1; ChunkIndex < ChunkBuffers.Num(); ++ChunkIndex)
910         Объявляет — int32 AudioDataSize = ChunkBuffers[ChunkIndex].Num();
911         Вызывает check(AudioDataSize != 0)
912         Вызывает ensureMsgf(AudioDataSize <= MaxChunkSizeForCurrentWave, TEXT("Chunk is overbudget by %d bytes"), AudioDataSize - MaxChunkSizeForCurrentWave)
914         Объявляет — int32 ZeroPadBytes = 0;
916         Если (bForceLegacyStreamChunking)
919           Записывает в ZeroPadBytes значение FMath::Max(MaxChunkSizeForCurrentWave - AudioDataSize, 0)
922         Объявляет — FStreamedAudioChunk* NewChunk = new FStreamedAudioChunk();
923         Вызывает DerivedData->Chunks.Add(NewChunk)
926         Записывает в NewChunk->AudioDataSize значение AudioDataSize
927         Записывает в NewChunk->DataSize значение AudioDataSize + ZeroPadBytes
928         Записывает в NewChunk->SeekOffsetInAudioFrames значение ChunkOffsets.IsValidIndex(ChunkIndex) ? ChunkOffsets[ChunkIndex] : INDEX_NONE
933         Объявляет — const bool bIsFirstAudioChunk = NewChunk->SeekOffsetInAudioFrames == 0;
934         Записывает в NewChunk->bInlineChunk значение bIsFirstAudioChunk && bInlineFirstAudioChunk && SizeOfFirstAudioChunkInSeconds > 0
936         Если (NewChunk->BulkData.IsLocked())
938           Вызывает UE_LOGF(LogAudioDerivedData, Warning, "While building split chunk for streaming: Raw PCM data already being written to. Chunk Index: %d SoundWave: %ls ", ChunkIndex, *SoundWaveFullName)
941         Вызывает NewChunk->BulkData.Lock(LOCK_READ_WRITE)
943         Объявляет — void* NewChunkData = NewChunk->BulkData.Realloc(NewChunk->DataSize);
944         Вызывает FMemory::Memcpy(NewChunkData, ChunkBuffers[ChunkIndex].GetData(), AudioDataSize)
947         Если (ZeroPadBytes > 0)
950           Вызывает FMemory::Memzero((uint8*)NewChunkData + AudioDataSize, ZeroPadBytes)
953         Вызывает NewChunk->BulkData.Unlock()
956     Иначе
959       Объявляет — FStreamedAudioChunk* NewChunk = new FStreamedAudioChunk();
960       Вызывает DerivedData->Chunks.Add(NewChunk)
961       Записывает в NewChunk->DataSize значение CookOutputs.EncodedData.Num()
962       Записывает в NewChunk->AudioDataSize значение NewChunk->DataSize
964       Если (NewChunk->BulkData.IsLocked())
966         Вызывает UE_LOGF(LogAudioDerivedData, Warning, "While building single-chunk streaming SoundWave: Raw PCM data already being written to. SoundWave: %ls ", *SoundWaveFullName)
969       Вызывает NewChunk->BulkData.Lock(LOCK_READ_WRITE)
970       Объявляет — void* NewChunkData = NewChunk->BulkData.Realloc(CookOutputs.EncodedData.Num());
971       Вызывает FMemory::Memcpy(NewChunkData, CookOutputs.EncodedData.GetData(), CookOutputs.EncodedData.Num())
972       Вызывает NewChunk->BulkData.Unlock()
979     Записывает в this->BytesCached значение PutDerivedDataInCache(DerivedData, KeySuffix, SoundWavePath)
981     Вызывает check(this->BytesCached != 0)
983   Иначе
985     Вызывает UE_LOGF(LogAudio, Display, "Failed to retrieve compressed data for format %ls and soundwave %ls.", *AudioFormatName.GetPlainNameString(), *SoundWavePath )
992 Если (DerivedData->Chunks.Num())
994   Объявляет — bool bInlineChunks = (CacheFlags & EStreamedAudioCacheFlags::InlineChunks) != 0;
995   Записывает в bSucceeded значение !bInlineChunks || DerivedData->TryInlineChunkData()
997 Иначе
999   Вызывает UE_LOGF(LogAudio, Display, "Failed to build %ls derived data for %ls", *AudioFormatName.GetPlainNameString(), *SoundWavePath )
```

<a id="sym-1317362"></a>

## FStreamedAudioCacheDerivedDataWorker::FStreamedAudioCacheDerivedDataWorker

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1008 · function

```
FStreamedAudioCacheDerivedDataWorker::FStreamedAudioCacheDerivedDataWorker(FStreamedAudioPlatformData * InDerivedData,USoundWave * InSoundWave,const FPlatformAudioCookOverrides * InCompressionOverrides,FName InAudioFormatName,uint32 InCacheFlags,const ITargetPlatform * InTargetPlatform=nullptr)
```

AST · строки 1008–1034

```
1016 Инициализирует — : DerivedData(InDerivedData) , SoundWavePath(InSoundWave->GetPathName()) , SoundWaveFullName(InSoundWave->GetFullName()) , AudioFormatName(InAudioFormatName) , CacheFlags(InCacheFlags) , CompressionOverrides(InCompressionOverrides) , bIsProcedural(InSoundWave->IsA<USoundWaveProcedural>()) , bIsStreaming(InSoundWave->bStreaming) , ZerothChunkSizeSoundWaveOverride(InSoundWave->InitialChunkSize_DEPRECATED) , SizeOfFirstAudioChunkInSeconds(InSoundWave->GetSizeOfFirstAudioChunkInSeconds(InTargetPlatform))
1028 Вызывает GetStreamedAudioDerivedDataKeySuffix(*InSoundWave, AudioFormatName, CompressionOverrides, InTargetPlatform, KeySuffix)
1029 Объявляет — const FName PlatformSpecificFormat = InSoundWave->GetPlatformSpecificFormat(InAudioFormatName, CompressionOverrides);
1032 Объявляет — FDerivedAudioDataCompressor* DeriveAudioData = new FDerivedAudioDataCompressor(InSoundWave, InAudioFormatName, PlatformSpecificFormat, CompressionOverrides, InTargetPlatform);
1033 Записывает в CompressedAudioHandle значение GetDerivedDataCacheRef().GetAsynchronous(DeriveAudioData)
```

<a id="sym-1317363"></a>

## FStreamedAudioCacheDerivedDataWorker::DoWork

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1037 · function

```
void FStreamedAudioCacheDerivedDataWorker::DoWork()
```

AST · строки 1037–1088

```
1039 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStreamedAudioCacheDerivedDataWorker::DoWork)
1043 Объявляет — FStreamedAudioBuildScope StreamedAudioBuildScope(DerivedData);
1045 Объявляет — TArray<uint8> RawDerivedData;
1046 Объявляет — bool bForceRebuild = (CacheFlags & EStreamedAudioCacheFlags::ForceRebuild) != 0;
1047 Объявляет — bool bInlineChunks = (CacheFlags & EStreamedAudioCacheFlags::InlineChunks) != 0;
1048 Объявляет — bool bForDDC = (CacheFlags & EStreamedAudioCacheFlags::ForDDCBuild) != 0;
1049 Объявляет — bool bAllowAsyncBuild = (CacheFlags & EStreamedAudioCacheFlags::AllowAsyncBuild) != 0;
1051 Если (!bForceRebuild && GetDerivedDataCacheRef().GetSynchronous(*DerivedData->DerivedDataKey, RawDerivedData, SoundWavePath))
1053   Записывает в BytesCached значение RawDerivedData.Num()
1054   Объявляет — FMemoryReader Ar(RawDerivedData, /*bIsPersistent=*/ true);
1055   Вызывает DerivedData->Serialize(Ar, NULL)
1056   Записывает в bSucceeded значение true
1058   Если (bForDDC)
1060     Цикл — for (int32 Index = 0; Index < DerivedData->Chunks.Num(); ++Index)
1062       Если (!DerivedData->GetChunkFromDDC(Index, NULL))
1064         Записывает в bSucceeded значение false
1065         Выходит из ближайшего цикла или switch — break;
1069   Иначе
1069     Если (bInlineChunks)
1071       Записывает в bSucceeded значение DerivedData->TryInlineChunkData()
1073     Иначе
1075       Записывает в bSucceeded значение DerivedData->AreDerivedChunksAvailable(SoundWavePath)
1077   Записывает в bLoadedFromDDC значение true
1082 Если (!bSucceeded && bAllowAsyncBuild)
1085   Записывает в bHasBeenBuilt значение true
1086   Вызывает BuildStreamedAudio()
```

<a id="sym-1317364"></a>

## FStreamedAudioCacheDerivedDataWorker::Finalize

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1091 · function

```
bool FStreamedAudioCacheDerivedDataWorker::Finalize()
```

AST · строки 1091–1105

```
1095 Если (!bSucceeded && !bHasBeenBuilt)
1097   Вызывает BuildStreamedAudio()
1101 Объявляет — FAudioCookOutputs DummyOutputs;
1102 Вызывает GetCompressedData(DummyOutputs)
1104 Возвращает bLoadedFromDDC
```

<a id="sym-1317365"></a>

## FStreamedAudioCacheDerivedDataWorker::GetBytesCached

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1108 · function

```
uint32 FStreamedAudioCacheDerivedDataWorker::GetBytesCached() const
```

AST · строки 1108–1111

```
1110 Возвращает BytesCached
```

<a id="sym-1317366"></a>

## FStreamedAudioCacheDerivedDataWorker::WasLoadedFromDDC

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1114 · function

```
bool FStreamedAudioCacheDerivedDataWorker::WasLoadedFromDDC() const
```

AST · строки 1114–1117

```
1116 Возвращает bLoadedFromDDC
```

<a id="sym-1317367"></a>

## FStreamedAudioCacheDerivedDataWorker::GetStatId

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1119 · function

```
TStatId FStreamedAudioCacheDerivedDataWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FStreamedAudioCacheDerivedDataWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 1119–1122

```
1121 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FStreamedAudioCacheDerivedDataWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1317368"></a>

## FStreamedAudioAsyncCacheDerivedDataTask::FStreamedAudioAsyncCacheDerivedDataTask

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1127 · function

```
FStreamedAudioAsyncCacheDerivedDataTask::FStreamedAudioAsyncCacheDerivedDataTask(FStreamedAudioPlatformData * InDerivedData,USoundWave * InSoundWave,const FPlatformAudioCookOverrides * CompressionSettings,FName InAudioFormatName,uint32 InCacheFlags,const ITargetPlatform * InTargetPlatform=nullptr)
```

AST · строки 1127–1144

```
1135 Инициализирует — : FAsyncTask<FStreamedAudioCacheDerivedDataWorker>( InDerivedData, InSoundWave, CompressionSettings, InAudioFormatName, InCacheFlags, InTargetPlatform )
1143 Пустое тело функции.
```

<a id="sym-1317369"></a>

## FStreamedAudioPlatformData::Cache

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1147 · function

```
void FStreamedAudioPlatformData::Cache(USoundWave & InSoundWave,const FPlatformAudioCookOverrides * CompressionOverrides,FName AudioFormatName,uint32 InFlags,const ITargetPlatform * InTargetPlatform)
```

AST с фрагментами · строки 1147–1210

```
1149 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStreamedAudioPlatformData::Cache)
1152 Вызывает FinishCache()
1154 Объявляет — uint32 Flags = InFlags;
1156 Объявляет — static bool bForDDC = FString(FCommandLine::Get()).Contains(TEXT("Run=DerivedDataCache"));
1157 Если (bForDDC)
1159   Обновляет Flags операцией |= с EStreamedAudioCacheFlags::ForDDCBuild
1162 Объявляет — bool bForceRebuild = (Flags & EStreamedAudioCacheFlags::ForceRebuild) != 0;
1163 Объявляет — bool bAsync = (Flags & EStreamedAudioCacheFlags::Async) != 0;
1164 Вызывает GetStreamedAudioDerivedDataKey(InSoundWave, AudioFormatName, CompressionOverrides, InTargetPlatform, DerivedDataKey)
1166 Если (bAsync && !bForceRebuild && FSoundWaveCompilingManager::Get().IsAsyncCompilationAllowed(&InSoundWave))
1168   Объявляет — FQueuedThreadPool* SoundWaveThreadPool = FSoundWaveCompilingManager::Get().GetThreadPool();
1169   Объявляет — EQueuedWorkPriority BasePriority = FSoundWaveCompilingManager::Get().GetBasePriority(&InSoundWave);
1172   Объявляет — FWriteScopeLock AsyncTaskScope(AsyncTaskLock.Get());
1173   Вызывает check(AsyncTask == nullptr)
1174   Записывает в AsyncTask значение new FStreamedAudioAsyncCacheDerivedDataTask(this, &InSoundWave, CompressionOverrides, AudioFormatName, Flags, InTargetPlatform)
1177   Объявляет — const int64 PayloadSize = InSoundWave.RawData.GetPayloadSize() * 3;
1179   Объявляет — const int64 RequiredMemory = PayloadSize > 0 ? PayloadSize : -1;
1181   Вызывает AsyncTask->StartBackgroundTask(SoundWaveThreadPool, BasePriority, EQueuedWorkFlags::DoNotRunInsideBusyWait, RequiredMemory, TEXT("AudioDerivedData") )
1184   Если (IsInAudioThread())
1186     Объявляет — TWeakObjectPtr<USoundWave> WeakSoundWavePtr(&InSoundWave);
1187     Вызывает FAudioThread::RunCommandOnGameThread([WeakSoundWavePtr]() { if (USoundWave* SoundWave = WeakSoundWavePtr.Get()) { FSoundWaveCompilingManager::Get().AddSoundWaves({SoundWave}); } })
1195   Иначе
1197     Вызывает FSoundWaveCompilingManager::Get().AddSoundWaves({&InSoundWave})
1200 Иначе
1202   Объявляет — FStreamedAudioCacheDerivedDataWorker Worker(this, &InSoundWave, CompressionOverrides, AudioFormatName, Flags, InTargetPlatform);
1204   Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = AudioCookStats::UsageStats.TimeSyncWork())
1204   Операция — ;
1205   Вызывает Worker.DoWork()
1206   Вызывает Worker.Finalize()
1207   Вызывает COOK_STAT(Timer.AddHitOrMiss(Worker.WasLoadedFromDDC() ? FCookStats::CallStats::EHitOrMiss::Hit : FCookStats::CallStats::EHitOrMiss::Miss, Worker.GetBytesCached()))
```

<a id="sym-1317370"></a>

## FStreamedAudioPlatformData::Cache::__anon3718c3470202

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1188 · function

```
FStreamedAudioPlatformData::Cache::__anon3718c3470202()
```

Лямбда AST · строки 1188–1193

```
1187 Захват лямбды — [WeakSoundWavePtr]
1189 Если (USoundWave* SoundWave = WeakSoundWavePtr.Get())
1191   Вызывает FSoundWaveCompilingManager::Get().AddSoundWaves({SoundWave})
```

<a id="sym-1317371"></a>

## FStreamedAudioPlatformData::IsCompiling

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1212 · function

```
bool FStreamedAudioPlatformData::IsCompiling() const
```

AST · строки 1212–1216

```
1214 Объявляет — FReadScopeLock AsyncTaskScope(AsyncTaskLock.Get());
1215 Возвращает AsyncTask != nullptr
```

<a id="sym-1317372"></a>

## FStreamedAudioPlatformData::IsAsyncWorkComplete

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1218 · function

```
bool FStreamedAudioPlatformData::IsAsyncWorkComplete() const
```

AST · строки 1218–1222

```
1220 Объявляет — FReadScopeLock AsyncTaskScope(AsyncTaskLock.Get());
1221 Возвращает AsyncTask == nullptr || AsyncTask->IsWorkDone()
```

<a id="sym-1317373"></a>

## FStreamedAudioPlatformData::IsFinishedCache

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1224 · function

```
bool FStreamedAudioPlatformData::IsFinishedCache() const
```

AST · строки 1224–1228

```
1226 Объявляет — FReadScopeLock AsyncTaskScope(AsyncTaskLock.Get());
1227 Возвращает AsyncTask == nullptr ? true : false
```

<a id="sym-1317374"></a>

## FStreamedAudioPlatformData::FinishCache

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1230 · function

```
void FStreamedAudioPlatformData::FinishCache()
```

AST с фрагментами · строки 1230–1246

```
1232 Объявляет — FWriteScopeLock AsyncTaskScope(AsyncTaskLock.Get());
1233 Если (AsyncTask)
1235   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStreamedAudioPlatformData::FinishCache)
1237   Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = AudioCookStats::UsageStats.TimeAsyncWait())
1237   Операция — ;
1238   Вызывает AsyncTask->EnsureCompletion()
1239   Объявляет — FStreamedAudioCacheDerivedDataWorker& Worker = AsyncTask->GetTask();
1240   Вызывает Worker.Finalize()
1241   Вызывает COOK_STAT(Timer.AddHitOrMiss(Worker.WasLoadedFromDDC() ? FCookStats::CallStats::EHitOrMiss::Hit : FCookStats::CallStats::EHitOrMiss::Miss, Worker.GetBytesCached()))
1243   Операция — delete AsyncTask
1244   Записывает в AsyncTask значение nullptr
```

<a id="sym-1317375"></a>

## FStreamedAudioPlatformData::RescheduleAsyncTask

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1248 · function

```
bool FStreamedAudioPlatformData::RescheduleAsyncTask(FQueuedThreadPool * InThreadPool,EQueuedWorkPriority InPriority)
```

AST · строки 1248–1252

```
1250 Объявляет — FReadScopeLock AsyncTaskScope(AsyncTaskLock.Get());
1251 Возвращает AsyncTask ? AsyncTask->Reschedule(InThreadPool, InPriority) : false
```

<a id="sym-1317376"></a>

## FStreamedAudioPlatformData::WaitAsyncTaskWithTimeout

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1254 · function

```
bool FStreamedAudioPlatformData::WaitAsyncTaskWithTimeout(float InTimeoutInSeconds)
```

AST · строки 1254–1258

```
1256 Объявляет — FReadScopeLock AsyncTaskScope(AsyncTaskLock.Get());
1257 Возвращает AsyncTask ? AsyncTask->WaitCompletionWithTimeout(InTimeoutInSeconds) : true
```

<a id="sym-1317377"></a>

## BeginLoadDerivedChunks

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1266 · function

```
void BeginLoadDerivedChunks(TIndirectArray<FStreamedAudioChunk> & Chunks,int32 FirstChunkToLoad,TArray<uint32> & OutHandles)
```

AST · строки 1266–1278

```
1268 Объявляет — FDerivedDataCacheInterface& DDC = GetDerivedDataCacheRef();
1269 Вызывает OutHandles.AddZeroed(Chunks.Num())
1270 Цикл — for (int32 ChunkIndex = FirstChunkToLoad; ChunkIndex < Chunks.Num(); ++ChunkIndex)
1272   Объявляет — const FStreamedAudioChunk& Chunk = Chunks[ChunkIndex];
1273   Если (!Chunk.DerivedDataKey.IsEmpty())
1275     Записывает в OutHandles[ChunkIndex] значение DDC.GetAsynchronous(*Chunk.DerivedDataKey, TEXTVIEW("Unknown SoundWave"))
```

<a id="sym-1317378"></a>

## FStreamedAudioPlatformData::TryInlineChunkData

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1280 · function

```
bool FStreamedAudioPlatformData::TryInlineChunkData()
```

AST с фрагментами · строки 1280–1325

```
1282 Объявляет — TArray<uint32> AsyncHandles;
1283 Объявляет — TArray<uint8> TempData;
1284 Объявляет — FDerivedDataCacheInterface& DDC = GetDerivedDataCacheRef();
1286 Вызывает BeginLoadDerivedChunks(Chunks, 0, AsyncHandles)
1287 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < Chunks.Num(); ++ChunkIndex)
1289   Объявляет — FStreamedAudioChunk& Chunk = Chunks[ChunkIndex];
1290   Если (Chunk.DerivedDataKey.IsEmpty() == false)
1292     Объявляет — uint32 AsyncHandle = AsyncHandles[ChunkIndex];
1293     Объявляет — bool bLoadedFromDDC = false;
1294     Фрагмент с неоднозначным синтаксисом — COOK_STAT(auto Timer = AudioCookStats::StreamingChunkUsageStats.TimeAsyncWait())
1294     Операция — ;
1295     Вызывает DDC.WaitAsynchronousCompletion(AsyncHandle)
1296     Записывает в bLoadedFromDDC значение DDC.GetAsynchronousResults(AsyncHandle, TempData)
1297     Вызывает COOK_STAT(Timer.AddHitOrMiss(bLoadedFromDDC ? FCookStats::CallStats::EHitOrMiss::Hit : FCookStats::CallStats::EHitOrMiss::Miss, TempData.Num()))
1298     Если (bLoadedFromDDC)
1300       Объявляет — int32 ChunkSize = 0;
1301       Объявляет — int32 AudioDataSize = 0;
1302       Объявляет — FMemoryReader Ar(TempData, /*bIsPersistent=*/ true);
1303       Операция — Ar << ChunkSize
1304       Операция — Ar << AudioDataSize
1306       Если (Chunk.BulkData.IsLocked())
1308         Вызывает UE_LOGF(LogAudioDerivedData, Warning, "In TryInlineChunkData: Raw PCM data already being written to. Chunk: %d DDC Key: %ls ", ChunkIndex, *DerivedDataKey)
1311       Вызывает Chunk.BulkData.Lock(LOCK_READ_WRITE)
1312       Объявляет — void* ChunkData = Chunk.BulkData.Realloc(ChunkSize);
1313       Вызывает Ar.Serialize(ChunkData, ChunkSize)
1314       Вызывает Chunk.BulkData.Unlock()
1315       Вызывает Chunk.DerivedDataKey.Empty()
1317     Иначе
1319       Возвращает false
1321     Вызывает TempData.Reset()
1324 Возвращает true
```

<a id="sym-1317379"></a>

## FStreamedAudioPlatformData::FStreamedAudioPlatformData

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1329 · function

```
FStreamedAudioPlatformData::FStreamedAudioPlatformData()
```

Границы Ctags · строки 1329–1334

```
1333 Пустое тело функции.
```

<a id="sym-1317380"></a>

## FStreamedAudioPlatformData::~FStreamedAudioPlatformData

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1336 · function

```
FStreamedAudioPlatformData::~FStreamedAudioPlatformData()
```

AST · строки 1336–1347

```
1338 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1339   Объявляет — FWriteScopeLock AsyncTaskScope(AsyncTaskLock.Get());
1340   Если (AsyncTask)
1342     Вызывает AsyncTask->EnsureCompletion()
1343     Операция — delete AsyncTask
1344     Записывает в AsyncTask значение nullptr
```

<a id="sym-1317381"></a>

## FStreamedAudioPlatformData::DeserializeChunkFromDDC

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1349 · function

```
int32 FStreamedAudioPlatformData::DeserializeChunkFromDDC(TArray<uint8> TempData,FStreamedAudioChunk & Chunk,int32 ChunkIndex,uint8 ** & OutChunkData)
```

AST · строки 1349–1380

```
1351 Объявляет — int32 ChunkSize = 0;
1352 Объявляет — FMemoryReader Ar(TempData, /*bIsPersistent=*/ true);
1353 Объявляет — int32 AudioDataSize = 0;
1354 Операция — Ar << ChunkSize
1355 Операция — Ar << AudioDataSize
1357 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1358   Вызывает ensureAlwaysMsgf((ChunkSize == Chunk.DataSize && AudioDataSize == Chunk.AudioDataSize), TEXT("Chunk %d of %s SoundWave has invalid data in the DDC. Got %d bytes, expected %d. Audio Data was %d bytes but we expected %d bytes. Key=%s"), ChunkIndex, *AudioFormat.ToString(), ChunkSize, Chunk.DataSize, AudioDataSize, Chunk.AudioDataSize, *Chunk.DerivedDataKey )
1370 Если (OutChunkData)
1372   Если (*OutChunkData == NULL)
1374     Записывает в *OutChunkData значение static_cast<uint8*>(FMemory::Malloc(ChunkSize))
1376   Вызывает Ar.Serialize(*OutChunkData, ChunkSize)
1379 Возвращает AudioDataSize
```

<a id="sym-1317382"></a>

## FStreamedAudioPlatformData::GetChunkFromDDC

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1382 · function

```
int32 FStreamedAudioPlatformData::GetChunkFromDDC(int32 ChunkIndex,uint8 ** OutChunkData,bool bMakeSureChunkIsLoaded)
```

AST · строки 1382–1456

```
1384 Если (GetNumChunks() == 0)
1386   Вызывает UE_LOGF(LogAudioDerivedData, Display, "No streamed audio chunks found!")
1387   Возвращает 0
1390 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStreamedAudioPlatformData::GetChunkFromDDC)
1394 Вызывает check(!bMakeSureChunkIsLoaded || (OutChunkData && (*OutChunkData == nullptr)))
1396 Объявляет — bool bCachedChunk = false;
1397 Вызывает check(ChunkIndex < GetNumChunks())
1398 Объявляет — FStreamedAudioChunk& Chunk = GetChunks()[ChunkIndex];
1400 Объявляет — int32 ChunkDataSize = 0;
1402 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1403   Объявляет — TArray<uint8> TempData;
1406   Объявляет — FDerivedDataCacheInterface& DDC = GetDerivedDataCacheRef();
1407   Объявляет — uint32 AsyncHandle = 0;
1408   Если (!Chunk.DerivedDataKey.IsEmpty())
1410     Если (bMakeSureChunkIsLoaded)
1412       Если (DDC.GetSynchronous(*Chunk.DerivedDataKey, TempData, TEXTVIEW("Unknown SoundWave")))
1414         Записывает в ChunkDataSize значение DeserializeChunkFromDDC(TempData, Chunk, ChunkIndex, OutChunkData)
1417     Иначе
1419       Записывает в AsyncHandle значение DDC.GetAsynchronous(*Chunk.DerivedDataKey, TEXTVIEW("Unknown SoundWave"))
1422   Иначе
1422     Если (Chunk.bLoadedFromCookedPackage)
1424       Если (Chunk.BulkData.IsBulkDataLoaded() || bMakeSureChunkIsLoaded)
1426         Если (OutChunkData)
1428           Записывает в ChunkDataSize значение Chunk.BulkData.GetBulkDataSize()
1429           Вызывает Chunk.GetCopy((void**)OutChunkData)
1436   Если (Chunk.DerivedDataKey.IsEmpty() == false && AsyncHandle)
1438     Вызывает DDC.WaitAsynchronousCompletion(AsyncHandle)
1439     Если (DDC.GetAsynchronousResults(AsyncHandle, TempData))
1441       Записывает в ChunkDataSize значение DeserializeChunkFromDDC(TempData, Chunk, ChunkIndex, OutChunkData)
1444   Ветка препроцессора — #else // #if WITH_EDITORONLY_DATA
1446     Если (Chunk.BulkData.IsBulkDataLoaded() || bMakeSureChunkIsLoaded)
1448       Если (OutChunkData)
1450         Записывает в ChunkDataSize значение Chunk.BulkData.GetBulkDataSize()
1451         Вызывает Chunk.GetCopy((void**)OutChunkData)
1455 Возвращает ChunkDataSize
```

<a id="sym-1317383"></a>

## FStreamedAudioPlatformData::AreDerivedChunksAvailable

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1459 · function

```
bool FStreamedAudioPlatformData::AreDerivedChunksAvailable(FStringView InContext) const
```

AST · строки 1459–1504

```
1461 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStreamedAudioPlatformData::AreDerivedChunksAvailable)
1463 Объявляет — TArray<FString> ChunkKeys;
1464 Перебор — for (const FStreamedAudioChunk& Chunk : Chunks)
1466   Если (!Chunk.DerivedDataKey.IsEmpty())
1468     Вызывает ChunkKeys.Add(Chunk.DerivedDataKey)
1472 Объявляет — const bool bAllCachedDataProbablyExists = GetDerivedDataCacheRef().AllCachedDataProbablyExists(ChunkKeys);
1474 Если (bAllCachedDataProbablyExists)
1478   Если (IsInGameThread())
1480     Если (GIOThreadPool)
1482       Объявляет — FString Context{ InContext };
1483       Вызывает AsyncPool( *GIOThreadPool, [ChunkKeys, Context]() { TRACE_CPUPROFILER_EVENT_SCOPE(PrefetchAudioChunks); GetDerivedDataCacheRef().TryToPrefetch(ChunkKeys, Context); }, nullptr, EQueuedWorkPriority::Low )
1495   Иначе
1498     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrefetchAudioChunks)
1499     Вызывает GetDerivedDataCacheRef().TryToPrefetch(ChunkKeys, InContext)
1503 Возвращает bAllCachedDataProbablyExists
```

<a id="sym-1317384"></a>

## FStreamedAudioPlatformData::AreDerivedChunksAvailable::__anon3718c3470302

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1486 · function

```
FStreamedAudioPlatformData::AreDerivedChunksAvailable::__anon3718c3470302()
```

Лямбда AST · строки 1486–1489

```
1485 Захват лямбды — [ChunkKeys, Context]
1487 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrefetchAudioChunks)
1488 Вызывает GetDerivedDataCacheRef().TryToPrefetch(ChunkKeys, Context)
```

<a id="sym-1317385"></a>

## FStreamedAudioPlatformData::AreDerivedChunksAvailable

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1506 · function

```
bool FStreamedAudioPlatformData::AreDerivedChunksAvailable() const
```

AST · строки 1506–1509

```
1508 Возвращает AreDerivedChunksAvailable(TEXTVIEW("DerivedAudioChunks"))
```

<a id="sym-1317386"></a>

## FStreamedAudioPlatformData::Serialize

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1513 · function

```
void FStreamedAudioPlatformData::Serialize(FArchive & Ar,USoundWave * Owner)
```

AST · строки 1513–1575

```
1515 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1516   Если (Owner)
1518     Вызывает Owner->RawDataCriticalSection.Lock()
1522 Объявляет — int32 NumChunks = 0;
1523 Если (Ar.IsSaving())
1525   Записывает в NumChunks значение Chunks.Num()
1528 Операция — Ar << NumChunks
1529 Операция — Ar << AudioFormat
1531 Ветка препроцессора — #if WITH_EDITOR
1532   Если (Ar.IsCooking() && Ar.IsSaving() && Ar.GetCookContext() && Ar.GetCookContext()->GetCookTagList() && Owner)
1534     Объявляет — FCookTagList* CookTags = Ar.GetCookContext()->GetCookTagList();
1535     Вызывает CookTags->Add(Owner, "StreamingFormat", LexToString(AudioFormat))
1537     Объявляет — const ITargetPlatform* CookingTarget = Ar.CookingTarget();
1538     Вызывает check(CookingTarget)
1540     Объявляет — const FName Format = CookingTarget->GetWaveFormat(Owner);
1543     Вызывает CookTags->Add(Owner, "Diff_10_RawDataHash", GetSoundWaveRawDataHash(*Owner))
1544     Вызывает CookTags->Add(Owner, "Diff_20_WaveTransformHash", FString(GetWaveformTransformationHash(*Owner)))
1545     Вызывает CookTags->Add(Owner, "Diff_30_FormatHash", Format.ToString())
1546     Вызывает CookTags->Add(Owner, "Diff_40_SoundWaveHash", FString(GetSoundWaveHash(*Owner, CookingTarget)))
1547     Вызывает CookTags->Add(Owner, "Diff_50_CompressedDataGuid", Owner->CompressedDataGuid.ToString())
1551 Если (Ar.IsLoading())
1553   Вызывает check(!AudioFormat.IsNone())
1554   Вызывает check(NumChunks >= 0)
1556   Вызывает Chunks.Empty(NumChunks)
1557   Цикл — for (int32 ChunkIndex = 0; ChunkIndex < NumChunks; ++ChunkIndex)
1559     Вызывает Chunks.Add(new FStreamedAudioChunk())
1563 Цикл — for (int32 ChunkIndex = 0; ChunkIndex < Chunks.Num(); ++ChunkIndex)
1565   Вызывает Chunks[ChunkIndex].Serialize(Ar, Owner, ChunkIndex)
1569 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1570   Если (Owner)
1572     Вызывает Owner->RawDataCriticalSection.Unlock()
```

<a id="sym-1317387"></a>

## FAudioStatusMessageContext::FAudioStatusMessageContext

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1587 · function

```
FAudioStatusMessageContext::FAudioStatusMessageContext(const FText & InMessage)
```

AST · строки 1587–1591

```
1588 Инициализирует — : FScopedSlowTask(1, InMessage, GIsEditor && !IsRunningCommandlet())
1590 Вызывает UE_LOGF(LogAudioDerivedData, Display, "%ls", *InMessage.ToString())
```

<a id="sym-1317388"></a>

## ResampleWaveData

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1597 · function

```
void ResampleWaveData(Audio::FAlignedFloatBuffer & WaveData,int32 NumChannels,float SourceSampleRate,float DestinationSampleRate)
```

AST · строки 1597–1636

```
1599 Объявляет — double StartTime = FPlatformTime::Seconds();
1602 Объявляет — Audio::FAlignedFloatBuffer ResamplerOutputData;
1604 Объявляет — int32 NumSamples = WaveData.Num();
1607 Объявляет — Audio::FResamplingParameters ResamplerParams = { Audio::EResamplingMethod::BestSinc, NumChannels, SourceSampleRate, DestinationSampleRate, WaveData };
1616 Вызывает ResamplerOutputData.AddUninitialized(Audio::GetOutputBufferSize(ResamplerParams))
1617 Объявляет — Audio::FResamplerResults ResamplerResults;
1618 Записывает в ResamplerResults.OutBuffer значение &ResamplerOutputData
1621 Если (Audio::Resample(ResamplerParams, ResamplerResults))
1624   Объявляет — int32 NumSamplesGenerated = ResamplerResults.OutputFramesGenerated * NumChannels;
1626   Вызывает WaveData.SetNum(NumSamplesGenerated)
1627   Вызывает FMemory::Memcpy(WaveData.GetData(), ResamplerOutputData.GetData(), NumSamplesGenerated * sizeof(float))
1629 Иначе
1631   Вызывает UE_LOGF(LogAudioDerivedData, Error, "Resampling operation failed.")
1634 Объявляет — double TimeDelta = FPlatformTime::Seconds() - StartTime;
1635 Вызывает UE_LOGF(LogAudioDerivedData, Display, "Resampling file from %d to %d took %2.2f seconds.", (int32)SourceSampleRate, (int32)DestinationSampleRate, TimeDelta)
```

<a id="sym-1317389"></a>

## FAudioCookInputs::FAudioCookInputs

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1667 · function

```
FAudioCookInputs::FAudioCookInputs(USoundWave * InSoundWave,FName InBaseFormat,FName InHashFormat,const FPlatformAudioCookOverrides * InCookOverrides,const ITargetPlatform * InTargetPlatform)
```

AST · строки 1667–1713

```
1668 Инициализирует — : SoundName(InSoundWave->GetName()) , BaseFormat(InBaseFormat) , HashedFormat(InHashFormat) , CompressedDataGuid(InSoundWave->CompressedDataGuid) #if WITH_EDITORONLY_DATA , SoundFullName(InSoundWave->GetFullName()) , ChannelOffsets(InSoundWave->ChannelOffsets) , ChannelSizes(InSoundWave->ChannelSizes) , bIsASourceBus(InSoundWave->IsA<USoundSourceBus>()) , bIsSoundWaveProcedural(InSoundWave->IsA<USoundWaveProcedural>()) , CompressionQuality(InSoundWave->GetCompressionQuality()) , CompressionQualityModifier(InCookOverrides ? InCookOverrides->CompressionQualityModifier : 1.0f) , SoundWaveHash(GetSoundWaveHash(*InSoundWave, InTargetPlatform)) , WaveTransformations(InSoundWave->CreateTransformations()) , BulkDataCriticalSection(InSoundWave->RawDataCriticalSection) , BulkData(InSoundWave->RawData)
1686 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1687   Вызывает checkf(IsInGameThread() || IsInAudioThread() || IsInAsyncLoadingThread(), TEXT("FAudioCookInputs creation must happen on the game-thread or audio-thread as it reads from many non-thread safe properties of USoundWave"))
1689   Ветка препроцессора — #if FORCE_RESAMPLE
1690     Объявляет — FPlatformAudioCookOverrides NewCompressionOverrides = FPlatformAudioCookOverrides();
1691     Записывает в NewCompressionOverrides.bResampleForDevice значение true
1692     Если (InCookOverrides == nullptr)
1694       Записывает в InCookOverrides значение &NewCompressionOverrides
1698   Если (InCookOverrides && InCookOverrides->bResampleForDevice)
1700     Записывает в SampleRateOverride значение InSoundWave->GetSampleRateForCompressionOverrides(InCookOverrides)
1705   Записывает в bIsStreaming значение InSoundWave->IsStreaming(InCookOverrides ? *InCookOverrides : FPlatformAudioCookOverrides())
1708 Объявляет — ITargetPlatformManagerModule* TPM = GetTargetPlatformManager();
1709 Если (TPM)
1711   Записывает в Compressor значение TPM->FindAudioFormat(InBaseFormat)
```

<a id="sym-1317390"></a>

## CalculateModifiedCompressionQuality

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1717 · function

```
int32 CalculateModifiedCompressionQuality(int32 InQuality,float InQualityModifier)
```

AST · строки 1717–1721

```
1719 Объявляет — float ModifiedCompressionQuality = (float)InQuality * InQualityModifier;
1720 Возвращает FMath::Clamp<int32>(FMath::FloorToInt(ModifiedCompressionQuality), 1, 100)
```

<a id="sym-1317391"></a>

## GetResampleRate

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1722 · function

```
TOptional<int32> GetResampleRate(const IAudioFormat * InCompressor,const int32 InSampleRateOverride,const FName InFormatName,const int32 InCurrentSampleRate)
```

AST · строки 1722–1798

```
1725 Объявляет — using namespace AudioDerivedDataPrivate;
1726 Если (!ensure(InCompressor))
1728   Возвращает {}
1732 Объявляет — int32 ResampleRate = InCurrentSampleRate;
1735 Если (InSampleRateOverride > 0 && InSampleRateOverride != InCurrentSampleRate)
1737   Записывает в ResampleRate значение InSampleRateOverride
1739   Объявляет — static bool bLogOnce = false;
1740   Если (!InCompressor->IsSampleRateSupported(ResampleRate) && !bLogOnce)
1742     Вызывает UE_LOGF(LogAudio, Warning, "SampleRate Override '%d' not supported by AudioFormat '%ls'", InSampleRateOverride, *InFormatName.ToString())
1743     Записывает в bLogOnce значение true
1748 Если (!InCompressor->IsSampleRateSupported(ResampleRate))
1751   Объявляет — TArray<int32> SupportedRates(InCompressor->GetSupportedSampleRates());
1754   Вызывает checkf(SupportedRates.Num() > 0, TEXT("AudioFormat=%s, returned no supported rates, but rejected our current rate=%d"), *InFormatName.ToString(), InCurrentSampleRate)
1758   Вызывает SupportedRates.Sort()
1760   Объявляет — const int32 MaxSupportedRate = SupportedRates.Last();
1761   Объявляет — const int32 MinSupportedRate = SupportedRates[0];
1764   Если (SupportedRates.Num() == 1)
1766     Записывает в ResampleRate значение SupportedRates.Last()
1769   Иначе
1769     Если (ResampleRate < MinSupportedRate)
1771       Записывает в ResampleRate значение MinSupportedRate
1774     Иначе
1774       Если (ResampleRate > MaxSupportedRate)
1776         Записывает в ResampleRate значение MaxSupportedRate
1779       Иначе
1781         Объявляет — const int32 Index = Algo::LowerBound(SupportedRates, ResampleRate);
1782         Вызывает check(SupportedRates.IsValidIndex(Index))
1783         Записывает в ResampleRate значение SupportedRates[Index]
1787   Вызывает ensure(InCompressor->IsSampleRateSupported(ResampleRate))
1791 Если (ResampleRate != InCurrentSampleRate && ResampleRate > 0)
1793   Возвращает ResampleRate
1797 Возвращает {}
```

<a id="sym-1317392"></a>

## CookSimpleWave

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1803 · function

```
void CookSimpleWave(const FAudioCookInputs & Inputs,FAudioCookOutputs & Outputs)
```

AST · строки 1803–1947

```
1809 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CookSimpleWave)
1811 Объявляет — FWaveModInfo WaveInfo;
1812 Объявляет — TArray<uint8> Input;
1813 Вызывает check(!Outputs.EncodedData.Num())
1815 Объявляет — bool bWasLocked = false;
1817 Объявляет — FScopeLock ScopeLock(&Inputs.BulkDataCriticalSection);
1819 Объявляет — TFuture<FSharedBuffer> FutureBuffer = Inputs.BulkData.GetPayload();
1821 Объявляет — const uint8* RawWaveData = (const uint8*)FutureBuffer.Get().GetData();
1822 Объявляет — int32 RawDataSize = FutureBuffer.Get().GetSize();
1824 Если (!Inputs.BulkData.HasPayloadData())
1826   Вызывает UE_LOGF(LogAudioDerivedData, Warning, "LPCM data failed to load for sound %ls", *Inputs.SoundFullName)
1828 Иначе
1828   Если (!WaveInfo.ReadWaveHeader(RawWaveData, RawDataSize, 0))
1831     Вызывает UE_LOGF(LogAudioDerivedData, Warning, "Only mono or stereo 16 bit waves allowed: %ls (%d bytes)", *Inputs.SoundFullName, RawDataSize)
1833   Иначе
1835     Вызывает Input.AddUninitialized(WaveInfo.SampleDataSize)
1836     Вызывает FMemory::Memcpy(Input.GetData(), WaveInfo.SampleDataStart, WaveInfo.SampleDataSize)
1839 Если (!Input.Num())
1841   Вызывает UE_LOGF(LogAudioDerivedData, Warning, "Can't cook %ls because there is no source LPCM data", *Inputs.SoundFullName )
1842   Завершает вызов без значения
1845 Объявляет — int32 WaveSampleRate = *WaveInfo.pSamplesPerSec;
1846 Объявляет — int32 NumChannels = *WaveInfo.pChannels;
1847 Объявляет — int32 NumBytes = Input.Num();
1848 Объявляет — int32 NumSamples = NumBytes / sizeof(int16);
1850 Объявляет — const TOptional<int32> ResampleRate = GetResampleRate(Inputs.Compressor, Inputs.SampleRateOverride, Inputs.BaseFormat, WaveSampleRate);
1851 Объявляет — const bool bNeedsResample = ResampleRate.IsSet();
1852 Объявляет — const bool bNeedsToApplyWaveTransformation = (Inputs.WaveTransformations.Num() > 0);
1856 Объявляет — const bool bNeedsFloatConversion = bNeedsResample || bNeedsToApplyWaveTransformation;
1858 Если (bNeedsFloatConversion)
1861   Объявляет — Audio::FAlignedFloatBuffer InputFloatBuffer;
1862   Вызывает InputFloatBuffer.SetNumUninitialized(NumSamples)
1864   Вызывает AudioDerivedDataPrivate::ArrayPcm16ToFloat(MakeArrayView((int16*)Input.GetData(), NumSamples), InputFloatBuffer)
1867   Если (bNeedsToApplyWaveTransformation)
1869     Объявляет — Audio::FWaveformTransformationWaveInfo TransformationInfo;
1871     Записывает в TransformationInfo.Audio значение &InputFloatBuffer
1872     Записывает в TransformationInfo.NumChannels значение NumChannels
1873     Записывает в TransformationInfo.SampleRate значение WaveSampleRate
1875     Перебор — for(const Audio::FTransformationPtr& Transformation : Inputs.WaveTransformations)
1877       Вызывает Transformation->ProcessAudio(TransformationInfo)
1880     Вызывает UE_CLOGF(WaveSampleRate != TransformationInfo.SampleRate, LogAudioDerivedData, Warning, "Wave transformations which alter the sample rate are not supported. Cooked audio for %ls may be incorrect", *Inputs.SoundFullName)
1881     Записывает в WaveSampleRate значение TransformationInfo.SampleRate
1883     Вызывает UE_CLOGF(NumChannels != TransformationInfo.NumChannels, LogAudioDerivedData, Error, "Wave transformations which alter number of channels are not supported. Cooked audio for %ls may be incorrect", *Inputs.SoundFullName)
1884     Записывает в NumChannels значение TransformationInfo.NumChannels
1886     Записывает в NumSamples значение InputFloatBuffer.Num()
1890   Если (bNeedsResample)
1892     Вызывает ResampleWaveData(InputFloatBuffer, NumChannels, WaveSampleRate, *ResampleRate)
1894     Записывает в WaveSampleRate значение *ResampleRate
1895     Записывает в NumSamples значение InputFloatBuffer.Num()
1899   Объявляет — const float MaxValue = Audio::ArrayMaxAbsValue(InputFloatBuffer);
1900   Если (MaxValue > 1.0f)
1902     Вызывает UE_LOGF(LogAudioDerivedData, Display, "Audio clipped during cook: This asset will be normalized by a factor of 1/%f. Consider attenuating the above asset.", MaxValue)
1904     Вызывает Audio::ArrayMultiplyByConstantInPlace(InputFloatBuffer, 1.f / MaxValue)
1908   Записывает в NumBytes значение NumSamples * sizeof(int16)
1909   Вызывает Input.SetNumUninitialized(NumBytes)
1911   Вызывает AudioDerivedDataPrivate::ArrayFloatToPcm16(InputFloatBuffer, MakeArrayView((int16*)Input.GetData(), NumSamples))
1915 Объявляет — FSoundQualityInfo QualityInfo = { 0 };
1916 Записывает в QualityInfo.Quality значение CalculateModifiedCompressionQuality(Inputs.CompressionQuality, Inputs.CompressionQualityModifier)
1918 Вызывает UE_CLOGF(Inputs.CompressionQuality != QualityInfo.Quality, LogAudioDerivedData, Display, "Compression Quality for %ls will be modified from %d to %d, with modifier [%.2f] ", *Inputs.SoundFullName, Inputs.CompressionQuality, QualityInfo.Quality, Inputs.CompressionQualityModifier)
1922 Записывает в QualityInfo.NumChannels значение NumChannels
1923 Записывает в QualityInfo.SampleRate значение WaveSampleRate
1924 Записывает в QualityInfo.SampleDataSize значение NumBytes
1926 Записывает в QualityInfo.bStreaming значение Inputs.bIsStreaming
1927 Записывает в QualityInfo.DebugName значение Inputs.SoundFullName
1929 Объявляет — static const FName NAME_BINKA("BINKA");
1930 Если (WaveSampleRate > 48000 && Inputs.BaseFormat == NAME_BINKA)
1934   Вызывает UE_LOGF(LogAudioDerivedData, Warning, "[%ls] High sample rate wave (%d) with Bink Audio - perf waste - high frequencies are discarded by Bink Audio (like most perceptual codecs).", *Inputs.SoundFullName, WaveSampleRate)
1938 Если (!Inputs.Compressor->Cook(Inputs.BaseFormat, Input, QualityInfo, Outputs.EncodedData))
1940   Вызывает UE_LOGF(LogAudioDerivedData, Warning, "Cooking sound failed: %ls", *Inputs.SoundFullName)
1944 Записывает в Outputs.NumChannels значение NumChannels
1945 Записывает в Outputs.SampleRate значение WaveSampleRate
1946 Записывает в Outputs.NumFrames значение NumSamples / NumChannels
```

<a id="sym-1317393"></a>

## CookSurroundWave

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 1952 · function

```
void CookSurroundWave(const FAudioCookInputs & Inputs,FAudioCookOutputs & Outputs)
```

AST · строки 1952–2198

```
1958 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CookSurroundWave)
1960 Вызывает check(!Outputs.EncodedData.Num())
1962 Объявляет — int32 i;
1963 Объявляет — size_t SampleDataSize = 0;
1964 Объявляет — FWaveModInfo WaveInfo;
1965 Объявляет — TArray<TArray<uint8> > SourceBuffers;
1966 Объявляет — TArray<int32> RequiredChannels;
1968 Объявляет — FScopeLock ScopeLock(&Inputs.BulkDataCriticalSection);
1970 Объявляет — TFuture<FSharedBuffer> FutureBuffer = Inputs.BulkData.GetPayload();
1971 Объявляет — const uint8* RawWaveData = (const uint8*)FutureBuffer.Get().GetData();
1972 Объявляет — int32 RawDataSize = FutureBuffer.Get().GetSize();
1974 Если (!RawWaveData || RawDataSize <=0 )
1976   Вызывает UE_LOGF(LogAudioDerivedData, Warning, "Cooking surround sound failed: %ls, Failed to load virtualized bulkdata payload", *Inputs.SoundFullName)
1977   Завершает вызов без значения
1981 Операция — static_assert(SPEAKER_FrontLeft == 0, "Front-left speaker must be first.");
1984 Цикл — for (i = 0; i < SPEAKER_Count; i++)
1986   Объявляет — FWaveModInfo WaveInfoInner;
1989   Если (WaveInfoInner.ReadWaveHeader(RawWaveData, Inputs.ChannelSizes[i], Inputs.ChannelOffsets[i]) && *WaveInfoInner.pChannels == 1)
1992     Если (SampleDataSize == 0)
1995       Записывает в WaveInfo значение WaveInfoInner
1996       Записывает в SampleDataSize значение WaveInfo.SampleDataSize
1998     Выбор ветви — switch (i)
2000       Ветка SPEAKER_FrontLeft
2001       Ветка SPEAKER_FrontRight
2002       Ветка SPEAKER_LeftSurround
2003       Ветка SPEAKER_RightSurround
2005         Вызывает RequiredChannels.AddUnique(SPEAKER_FrontLeft)
2006         Вызывает RequiredChannels.AddUnique(SPEAKER_FrontRight)
2007         Вызывает RequiredChannels.AddUnique(SPEAKER_LeftSurround)
2008         Вызывает RequiredChannels.AddUnique(SPEAKER_RightSurround)
2009         Выходит из ближайшего цикла или switch — break;
2010       Ветка SPEAKER_FrontCenter
2011       Ветка SPEAKER_LowFrequency
2013         Цикл — for (int32 Channel = SPEAKER_FrontLeft; Channel <= SPEAKER_RightSurround; Channel++)
2015           Вызывает RequiredChannels.AddUnique(Channel)
2017         Выходит из ближайшего цикла или switch — break;
2018       Ветка SPEAKER_LeftBack
2019       Ветка SPEAKER_RightBack
2021         Цикл — for (int32 Channel = 0; Channel < i; Channel++)
2023           Вызывает RequiredChannels.AddUnique(Channel)
2025         Выходит из ближайшего цикла или switch — break;
2026       Ветка default
2028         Выходит из ближайшего цикла или switch — break;
2033 Если (SampleDataSize == 0)
2035   Вызывает UE_LOGF(LogAudioDerivedData, Warning, "Cooking surround sound failed: %ls", *Inputs.SoundFullName )
2036   Завершает вызов без значения
2039 Объявляет — TArray<FWaveModInfo, TInlineAllocator<SPEAKER_Count>> ChannelInfos;
2041 Объявляет — int32 ChannelCount = 0;
2043 Цикл — for( i = 0; i < SPEAKER_Count; i++ )
2045   Объявляет — FWaveModInfo WaveInfoInner;
2046   Если ( WaveInfoInner.ReadWaveHeader( RawWaveData, Inputs.ChannelSizes[ i ], Inputs.ChannelOffsets[ i ] ) && *WaveInfoInner.pChannels == 1 )
2049     Операция — ChannelCount++
2050     Вызывает ChannelInfos.Add(WaveInfoInner)
2052     Записывает в SampleDataSize значение FMath::Max<uint32>(WaveInfoInner.SampleDataSize, SampleDataSize)
2054   Иначе
2054     Если (RequiredChannels.Contains(i))
2057       Операция — ChannelCount++
2058       Записывает в WaveInfoInner.SampleDataSize значение 0
2060       Вызывает ChannelInfos.Add(WaveInfoInner)
2065 Объявляет — const bool bChannelCountValidForPlayback = ChannelCount == 4 || ChannelCount == 6 || ChannelCount == 7 || ChannelCount == 8;
2067 Если ( bChannelCountValidForPlayback == false )
2069   Вызывает UE_LOGF(LogAudioDerivedData, Warning, "No format available for a %d channel surround sound: %ls", ChannelCount, *Inputs.SoundFullName )
2070   Завершает вызов без значения
2074 Перебор — for(const FWaveModInfo& ChannelInfo : ChannelInfos)
2076   Объявляет — TArray<uint8>& Input = *new (SourceBuffers) TArray<uint8>;
2077   Вызывает Input.AddZeroed(SampleDataSize)
2079   Если (ChannelInfo.SampleDataSize > 0)
2081     Вызывает FMemory::Memcpy(Input.GetData(), ChannelInfo.SampleDataStart, ChannelInfo.SampleDataSize)
2085 Объявляет — int32 WaveSampleRate = *WaveInfo.pSamplesPerSec;
2086 Объявляет — int32 NumFrames = SampleDataSize / sizeof(int16);
2090 Объявляет — const TOptional<int32> ResampleRate = GetResampleRate(Inputs.Compressor, Inputs.SampleRateOverride, Inputs.BaseFormat, WaveSampleRate);
2091 Объявляет — const bool bNeedsResample = ResampleRate.IsSet();
2093 Объявляет — const bool bContainsTransformations = Inputs.WaveTransformations.Num() > 0;
2094 Объявляет — const bool bNeedsDeinterleave = bNeedsResample || bContainsTransformations;
2096 Если (bNeedsDeinterleave)
2099   Объявляет — Audio::FAlignedFloatBuffer InterleavedFloatBuffer;
2101   Объявляет — Audio::FMultichannelBuffer InputMultichannelBuffer;
2103   Вызывает Audio::SetMultichannelBufferSize(ChannelCount, NumFrames, InputMultichannelBuffer)
2106   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelCount; ChannelIndex++)
2108     Вызывает AudioDerivedDataPrivate::ArrayPcm16ToFloat(MakeArrayView((const int16*)(SourceBuffers[ChannelIndex].GetData()), NumFrames), InputMultichannelBuffer[ChannelIndex])
2111   Вызывает Audio::ArrayInterleave(InputMultichannelBuffer, InterleavedFloatBuffer)
2114   Если (bContainsTransformations)
2116     Объявляет — Audio::FWaveformTransformationWaveInfo TransformationInfo;
2118     Записывает в TransformationInfo.Audio значение &InterleavedFloatBuffer
2119     Записывает в TransformationInfo.NumChannels значение ChannelCount
2120     Записывает в TransformationInfo.SampleRate значение WaveSampleRate
2122     Перебор — for(const Audio::FTransformationPtr& Transformation : Inputs.WaveTransformations)
2124       Вызывает Transformation->ProcessAudio(TransformationInfo)
2127     Вызывает UE_CLOGF(WaveSampleRate != TransformationInfo.SampleRate, LogAudioDerivedData, Warning, "Wave transformations which alter the sample rate are not supported. Cooked audio for %ls may be incorrect", *Inputs.SoundFullName)
2128     Вызывает UE_CLOGF(ChannelCount != TransformationInfo.NumChannels, LogAudioDerivedData, Error, "Wave transformations which alter number of channels are not supported. Cooked audio for %ls may be incorrect", *Inputs.SoundFullName)
2130     Записывает в NumFrames значение InterleavedFloatBuffer.Num() / ChannelCount
2133   Если (bNeedsResample)
2135     Вызывает ResampleWaveData(InterleavedFloatBuffer, ChannelCount, WaveSampleRate, *ResampleRate)
2137     Записывает в WaveSampleRate значение *ResampleRate
2138     Записывает в NumFrames значение InterleavedFloatBuffer.Num() / ChannelCount
2142   Объявляет — const float MaxValue = Audio::ArrayMaxAbsValue(InterleavedFloatBuffer);
2143   Если (MaxValue > 1.0f)
2145     Вызывает UE_LOGF(LogAudioDerivedData, Display, "Audio clipped during cook: This asset will be normalized by a factor of 1/%f. Consider attenuating the above asset.", MaxValue)
2147     Вызывает Audio::ArrayMultiplyByConstantInPlace(InterleavedFloatBuffer, 1.f / MaxValue)
2150   Вызывает Audio::ArrayDeinterleave(InterleavedFloatBuffer, InputMultichannelBuffer, ChannelCount)
2152   Записывает в SampleDataSize значение NumFrames * sizeof(int16)
2155   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < ChannelCount; ChannelIndex++)
2157     Объявляет — TArray<uint8>& PcmBuffer = SourceBuffers[ChannelIndex];
2159     Вызывает PcmBuffer.SetNum(SampleDataSize)
2161     Вызывает AudioDerivedDataPrivate::ArrayFloatToPcm16(InputMultichannelBuffer[ChannelIndex], MakeArrayView((int16*)PcmBuffer.GetData(), NumFrames))
2165 Вызывает UE_LOGF(LogAudioDerivedData, Display, "Cooking %d channels for: %ls", ChannelCount, *Inputs.SoundFullName)
2167 Объявляет — FSoundQualityInfo QualityInfo = { 0 };
2168 Записывает в QualityInfo.Quality значение CalculateModifiedCompressionQuality(Inputs.CompressionQuality,Inputs.CompressionQualityModifier)
2170 Вызывает UE_CLOGF(Inputs.CompressionQuality != QualityInfo.Quality, LogAudioDerivedData, Display, "Compression Quality for %ls will be modified from %d to %d, with modifier [%.2f] ", *Inputs.SoundFullName, Inputs.CompressionQuality, QualityInfo.Quality, Inputs.CompressionQualityModifier)
2174 Записывает в QualityInfo.NumChannels значение ChannelCount
2175 Записывает в QualityInfo.SampleRate значение WaveSampleRate
2176 Записывает в QualityInfo.SampleDataSize значение SampleDataSize
2177 Записывает в QualityInfo.bStreaming значение Inputs.bIsStreaming
2178 Записывает в QualityInfo.DebugName значение Inputs.SoundFullName
2180 Объявляет — static const FName NAME_BINKA("BINKA");
2181 Если (WaveSampleRate > 48000 && Inputs.BaseFormat == NAME_BINKA)
2185   Вызывает UE_LOGF(LogAudioDerivedData, Warning, "[%ls] High sample rate wave (%d) with Bink Audio - perf waste - high frequencies are discarded by Bink Audio (like most perceptual codecs).", *Inputs.SoundFullName, WaveSampleRate)
2189 Если (!Inputs.Compressor->CookSurround(Inputs.BaseFormat, SourceBuffers, QualityInfo, Outputs.EncodedData))
2191   Вызывает UE_LOGF(LogAudioDerivedData, Warning, "Cooking surround sound failed: %ls", *Inputs.SoundFullName)
2195 Записывает в Outputs.NumChannels значение ChannelCount
2196 Записывает в Outputs.SampleRate значение WaveSampleRate
2197 Записывает в Outputs.NumFrames значение NumFrames
```

<a id="sym-1317394"></a>

## FAudioCookOutputs::GetVersion

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2202 · function

```
int32 FAudioCookOutputs::GetVersion()
```

AST · строки 2202–2206

```
2204 Объявляет — static int32 Ver = 2;
2205 Возвращает Ver
```

<a id="sym-1317395"></a>

## FAudioCookOutputs::Serialize

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2208 · function

```
bool FAudioCookOutputs::Serialize(FArchive & Ar)
```

AST · строки 2208–2237

```
2210 Если (Ar.IsSaving())
2212   Записывает в Id значение GetId()
2213   Записывает в Version значение GetVersion()
2216 Операция — Ar << Id
2219 Если (Ar.IsLoading() && Id != GetId())
2221   Возвращает false
2225 Операция — Ar << Version
2226 Если (Ar.IsLoading() && Version != GetVersion())
2228   Возвращает false
2231 Операция — Ar << NumChannels
2232 Операция — Ar << SampleRate
2233 Операция — Ar << NumFrames
2234 Операция — Ar << EncodedData
2236 Возвращает true
```

<a id="sym-1317396"></a>

## FDerivedAudioDataCompressor::FDerivedAudioDataCompressor

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2239 · function

```
FDerivedAudioDataCompressor::FDerivedAudioDataCompressor(USoundWave * InSoundNode,FName InBaseFormat,FName InHashedFormat,const FPlatformAudioCookOverrides * InCompressionOverrides,const ITargetPlatform * InTargetPlatform)
```

AST · строки 2239–2242

```
2240 Инициализирует — : CookInputs(MakeUnique<FAudioCookInputs>(InSoundNode, InBaseFormat, InHashedFormat, InCompressionOverrides, InTargetPlatform))
2241 Пустое тело функции.
```

<a id="sym-1317397"></a>

## FDerivedAudioDataCompressor::GetVersionString

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2244 · function

```
const TCHAR * FDerivedAudioDataCompressor::GetVersionString() const
```

AST · строки 2244–2247

```
2246 Возвращает AUDIO_DERIVEDDATA_VER
```

<a id="sym-1317398"></a>

## FDerivedAudioDataCompressor::GetPluginSpecificCacheKeySuffix

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2249 · function

```
FString FDerivedAudioDataCompressor::GetPluginSpecificCacheKeySuffix() const
```

AST · строки 2249–2267

```
2251 Объявляет — int32 FormatVersion = 0xffff;
2252 Если (CookInputs->Compressor)
2254   Записывает в FormatVersion значение (int32)CookInputs->Compressor->GetVersion(CookInputs->BaseFormat)
2257 Вызывает check(CookInputs->CompressedDataGuid.IsValid())
2258 Объявляет — FString FormatHash = CookInputs->HashedFormat.ToString().ToUpper();
2259 Объявляет — FString SoundWaveHash;
2261 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2262   Записывает в SoundWaveHash значение CookInputs->SoundWaveHash
2265 Возвращает FString::Printf(TEXT("%s_%04X_%s%s%d"), *FormatHash, FormatVersion, *SoundWaveHash, *CookInputs->CompressedDataGuid.ToString(), FAudioCookOutputs::GetVersion())
```

<a id="sym-1317399"></a>

## FDerivedAudioDataCompressor::IsBuildThreadsafe

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2269 · function

```
bool FDerivedAudioDataCompressor::IsBuildThreadsafe() const
```

AST · строки 2269–2272

```
2271 Возвращает AllowAsyncCompression && CookInputs->Compressor ? CookInputs->Compressor->AllowParallelBuild() : false
```

<a id="sym-1317400"></a>

## FDerivedAudioDataCompressor::Build

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2274 · function

```
bool FDerivedAudioDataCompressor::Build(TArray<uint8> & OutData)
```

AST · строки 2274–2333

```
2276 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDerivedAudioDataCompressor::Build)
2278 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2279   Если (!CookInputs->Compressor)
2281     Вызывает UE_LOGF(LogAudioDerivedData, Warning, "Could not find audio format to cook: %ls", *CookInputs->BaseFormat.ToString())
2282     Возвращает false
2285   Объявляет — FFormatNamedArguments Args;
2286   Вызывает Args.Add(TEXT("AudioFormat"), FText::FromName(CookInputs->BaseFormat))
2287   Вызывает Args.Add(TEXT("Hash"), FText::FromName(CookInputs->HashedFormat))
2288   Вызывает Args.Add(TEXT("SoundNodeName"), FText::FromString(CookInputs->SoundName))
2289   Объявляет — FAudioStatusMessageContext StatusMessage(FText::Format(NSLOCTEXT("Engine", "BuildingCompressedAudioTaskStatus", "Building compressed audio format {AudioFormat} hash {Hash} wave {SoundNodeName}..."), Args));
2292   Если (CookInputs->bIsASourceBus || CookInputs->bIsSoundWaveProcedural)
2294     Возвращает false
2297   Объявляет — FAudioCookOutputs CookOutputs;
2298   Если (!CookInputs->ChannelSizes.Num())
2300     Вызывает check(!CookInputs->ChannelOffsets.Num())
2301     Вызывает CookSimpleWave(*CookInputs, CookOutputs)
2303   Иначе
2305     Вызывает check(CookInputs->ChannelOffsets.Num() == SPEAKER_Count)
2306     Вызывает check(CookInputs->ChannelSizes.Num() == SPEAKER_Count)
2307     Вызывает CookSurroundWave(*CookInputs, CookOutputs)
2311   Объявляет — FMemoryWriter Writer(OutData);
2312   Вызывает ensure(CookOutputs.Serialize(Writer))
2314   Объявляет — const uint64 BeforeSize = CookInputs->BulkData.GetPayloadSize();
2315   Объявляет — const uint64 AfterSize = CookOutputs.EncodedData.Num();
2316   Объявляет — const float Percent = BeforeSize > 0 ? ((float)AfterSize / BeforeSize) * 100.f : 0.0f;
2319   Объявляет — FFormatNamedArguments Args2;
2320   Вызывает Args2.Add(TEXT("AudioFormat"), FText::FromName(CookInputs->BaseFormat))
2321   Вызывает Args2.Add(TEXT("SoundNodeName"), FText::FromString(CookInputs->SoundName))
2322   Вызывает Args2.Add(TEXT("BeforeSize"), BeforeSize >> 10)
2323   Вызывает Args2.Add(TEXT("AfterSize"), AfterSize >> 10)
2324   Вызывает Args2.Add(TEXT("Percent"), FText::FromString(FString::Printf(TEXT("%2.2f"), Percent)))
2325   Вызывает Args2.Add(TEXT("Quality"), FText::FromString(LexToString(CookInputs->CompressionQuality)))
2326   Вызывает Args2.Add(TEXT("QualityMod"), FText::FromString(FString::Printf(TEXT("%2.2f"), CookInputs->CompressionQualityModifier)))
2328   Объявляет — FAudioStatusMessageContext CompressedMessage(FText::Format(NSLOCTEXT("Engine", "BuildingCompressedAudioTaskResults", "{SoundNodeName} compressed to {Percent}% (from {BeforeSize}KB to {AfterSize}KB) with {AudioFormat} at Quality {Quality} with Quality Modifier {QualityMod}"), Args2));
2332 Возвращает OutData.Num() > 0
```

<a id="sym-1317401"></a>

## FDerivedAudioDataCompressor::GetDebugContextString

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2335 · function

```
FString FDerivedAudioDataCompressor::GetDebugContextString() const
```

AST · строки 2335–2342

```
2337 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2338   Возвращает CookInputs->SoundFullName
2339   Ветка препроцессора — #else
2340     Возвращает CookInputs->SoundName
```

<a id="sym-1317402"></a>

## USoundWave::CleanupCachedRunningPlatformData

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2348 · function

```
void USoundWave::CleanupCachedRunningPlatformData()
```

AST · строки 2348–2351

```
2350 Записывает в GetWorkingSoundWaveData()->RunningPlatformData значение FStreamedAudioPlatformData()
```

<a id="sym-1317403"></a>

## USoundWave::SerializeCookedPlatformData

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2354 · function

```
void USoundWave::SerializeCookedPlatformData(FArchive & Ar)
```

AST с фрагментами · строки 2354–2397

```
2356 Если (IsTemplate())
2358   Завершает вызов без значения
2361 Вызывает DECLARE_SCOPE_CYCLE_COUNTER( TEXT("USoundWave::SerializeCookedPlatformData"), STAT_SoundWave_SerializeCookedPlatformData, STATGROUP_LoadTime )
2363 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2364   Если (Ar.IsCooking() && Ar.IsPersistent())
2366     Вызывает check(Ar.CookingTarget()->AllowAudioVisualData())
2368     Объявляет — FName PlatformFormat = Ar.CookingTarget()->GetWaveFormat(this);
2369     Объявляет — const FPlatformAudioCookOverrides* CompressionOverrides = FPlatformCompressionUtilities::GetCookOverrides(*Ar.CookingTarget()->IniPlatformName());
2370     Объявляет — FString DerivedDataKey;
2372     Вызывает GetStreamedAudioDerivedDataKeySuffix(*this, PlatformFormat, CompressionOverrides, Ar.CookingTarget(), DerivedDataKey)
2374     Объявляет — FStreamedAudioPlatformData *PlatformDataToSave = CookedPlatformData.FindRef(DerivedDataKey);
2376     Если (PlatformDataToSave == NULL)
2378       Записывает в PlatformDataToSave значение new FStreamedAudioPlatformData()
2379       Вызывает PlatformDataToSave->Cache(*this, CompressionOverrides, PlatformFormat, EStreamedAudioCacheFlags::InlineChunks | EStreamedAudioCacheFlags::Async, Ar.CookingTarget())
2381       Вызывает CookedPlatformData.Add(DerivedDataKey, PlatformDataToSave)
2384     Вызывает PlatformDataToSave->FinishCache()
2385     Вызывает PlatformDataToSave->Serialize(Ar, this)
2387   Фрагмент с неоднозначным синтаксисом — else
2390 Вызывает check(!FPlatformProperties::IsServerOnly())
2392 Вызывает CleanupCachedRunningPlatformData()
2395 Вызывает GetWorkingSoundWaveData()->RunningPlatformData.Serialize(Ar, this)
```

<a id="sym-1317404"></a>

## USoundWave::CachePlatformData

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2400 · function

```
void USoundWave::CachePlatformData(bool bAsyncCache)
```

AST · строки 2400–2418

```
2403 Если (bLoadedFromCookedData)
2405   Завершает вызов без значения
2408 Объявляет — FString DerivedDataKey;
2409 Объявляет — FName AudioFormat = GetWaveFormatForRunningPlatform(*this);
2410 Объявляет — const FPlatformAudioCookOverrides* CompressionOverrides = GetCookOverridesForRunningPlatform();
2411 Вызывает GetStreamedAudioDerivedDataKey(*this, AudioFormat, CompressionOverrides, GetRunningPlatform(), DerivedDataKey)
2413 Если (GetWorkingSoundWaveData()->RunningPlatformData.DerivedDataKey != DerivedDataKey)
2415   Объявляет — const uint32 CacheFlags = bAsyncCache ? (EStreamedAudioCacheFlags::Async | EStreamedAudioCacheFlags::AllowAsyncBuild) : EStreamedAudioCacheFlags::None;
2416   Вызывает GetWorkingSoundWaveData()->RunningPlatformData.Cache(*this, CompressionOverrides, AudioFormat, CacheFlags, GetRunningPlatform())
```

<a id="sym-1317405"></a>

## USoundWave::BeginCachePlatformData

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2420 · function

```
void USoundWave::BeginCachePlatformData()
```

AST · строки 2420–2437

```
2422 Вызывает CachePlatformData(true)
2424 Ветка препроцессора — #if WITH_EDITOR
2426   Объявляет — ITargetPlatformManagerModule* TPM = GetTargetPlatformManager();
2427   Если (TPM && (TPM->RestrictFormatsToRuntimeOnly() == false))
2429     Объявляет — TArray<ITargetPlatform*> Platforms = TPM->GetActiveTargetPlatforms();
2431     Цикл — for (int32 FormatIndex = 0; FormatIndex < Platforms.Num(); FormatIndex++)
2433       Вызывает BeginCacheForCookedPlatformData(Platforms[FormatIndex])
```

<a id="sym-1317406"></a>

## USoundWave::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2440 · function

```
void USoundWave::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 2440–2482

```
2442 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USoundWave::BeginCacheForCookedPlatformData)
2444 Объявляет — const FPlatformAudioCookOverrides* CompressionOverrides = FPlatformCompressionUtilities::GetCookOverrides(*TargetPlatform->IniPlatformName());
2446 Если (TargetPlatform->AllowAudioVisualData())
2449   Объявляет — FName PlatformFormat = TargetPlatform->GetWaveFormat(this);
2451   Если (TargetPlatform->SupportsFeature(ETargetPlatformFeatures::AudioStreaming) && IsStreaming(*CompressionOverrides))
2454     Объявляет — uint32 CacheFlags = EStreamedAudioCacheFlags::Async | EStreamedAudioCacheFlags::InlineChunks | EStreamedAudioCacheFlags::AllowAsyncBuild;
2457     Объявляет — FString DerivedDataKey;
2458     Вызывает GetStreamedAudioDerivedDataKeySuffix(*this, PlatformFormat, CompressionOverrides, TargetPlatform, DerivedDataKey)
2460     Объявляет — FStreamedAudioPlatformData *PlatformData = CookedPlatformData.FindRef(DerivedDataKey);
2462     Если (PlatformData == nullptr)
2464       Записывает в PlatformData значение new FStreamedAudioPlatformData()
2465       Вызывает PlatformData->Cache( *this, CompressionOverrides, PlatformFormat, CacheFlags, TargetPlatform )
2472       Вызывает CookedPlatformData.Add(DerivedDataKey, PlatformData)
2475   Иначе
2477     Вызывает BeginGetCompressedData(PlatformFormat, CompressionOverrides, TargetPlatform)
2481 Вызывает Super::BeginCacheForCookedPlatformData(TargetPlatform)
```

<a id="sym-1317407"></a>

## USoundWave::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2484 · function

```
bool USoundWave::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

AST · строки 2484–2522

```
2486 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USoundWave::IsCachedCookedPlatformDataLoaded)
2488 Объявляет — const FPlatformAudioCookOverrides* CompressionOverrides = FPlatformCompressionUtilities::GetCookOverrides(*TargetPlatform->IniPlatformName());
2490 Если (TargetPlatform->AllowAudioVisualData())
2493   Объявляет — FName PlatformFormat = TargetPlatform->GetWaveFormat(this);
2495   Если (TargetPlatform->SupportsFeature(ETargetPlatformFeatures::AudioStreaming) && IsStreaming(*CompressionOverrides))
2498     Объявляет — FString DerivedDataKey;
2499     Вызывает GetStreamedAudioDerivedDataKeySuffix(*this, PlatformFormat, CompressionOverrides, TargetPlatform, DerivedDataKey)
2501     Объявляет — FStreamedAudioPlatformData *PlatformData = CookedPlatformData.FindRef(DerivedDataKey);
2502     Если (PlatformData == nullptr)
2505       Возвращает false
2508     Если (PlatformData->IsAsyncWorkComplete())
2510       Вызывает PlatformData->FinishCache()
2513     Возвращает PlatformData->IsFinishedCache()
2515   Иначе
2517     Возвращает IsCompressedDataReady(PlatformFormat, CompressionOverrides)
2521 Возвращает true
```

<a id="sym-1317408"></a>

## USoundWave::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2529 · function

```
void USoundWave::ClearAllCachedCookedPlatformData()
```

AST · строки 2529–2541

```
2531 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USoundWave::ClearAllCachedCookedPlatformData)
2533 Вызывает Super::ClearAllCachedCookedPlatformData()
2535 Перебор — for (auto It : CookedPlatformData)
2537   Операция — delete It.Value
2540 Вызывает CookedPlatformData.Empty()
```

<a id="sym-1317409"></a>

## USoundWave::ClearCachedCookedPlatformData

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2543 · function

```
void USoundWave::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 2543–2567

```
2545 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USoundWave::ClearCachedCookedPlatformData)
2547 Вызывает Super::ClearCachedCookedPlatformData(TargetPlatform)
2549 Объявляет — const FPlatformAudioCookOverrides* CompressionOverrides = FPlatformCompressionUtilities::GetCookOverrides(*TargetPlatform->IniPlatformName());
2551 Если (TargetPlatform->SupportsFeature(ETargetPlatformFeatures::AudioStreaming) && IsStreaming(*CompressionOverrides))
2554   Объявляет — FName PlatformFormat = TargetPlatform->GetWaveFormat(this);
2557   Объявляет — FString DerivedDataKey;
2558   Вызывает GetStreamedAudioDerivedDataKeySuffix(*this, PlatformFormat, CompressionOverrides, TargetPlatform, DerivedDataKey)
2561   Если ( CookedPlatformData.Contains(DerivedDataKey) )
2563     Объявляет — FStreamedAudioPlatformData *PlatformData = CookedPlatformData.FindAndRemoveChecked( DerivedDataKey );
2564     Операция — delete PlatformData
```

<a id="sym-1317410"></a>

## USoundWave::WillNeverCacheCookedPlatformDataAgain

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2569 · function

```
void USoundWave::WillNeverCacheCookedPlatformDataAgain()
```

AST · строки 2569–2580

```
2571 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USoundWave::WillNeverCacheCookedPlatformDataAgain)
2573 Вызывает FinishCachePlatformData()
2577 Вызывает Super::WillNeverCacheCookedPlatformDataAgain()
2579 Вызывает GetWorkingSoundWaveData()->CompressedFormatData.FlushData()
```

<a id="sym-1317411"></a>

## USoundWave::FinishCachePlatformData

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2583 · function

```
void USoundWave::FinishCachePlatformData()
```

AST · строки 2583–2609

```
2585 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(USoundWave::FinishCachePlatformData)
2595 Вызывает GetWorkingSoundWaveData()->RunningPlatformData.FinishCache()
2597 Ветка препроцессора — #if DO_CHECK
2599   Если (!GAllowCookedDataInEditorBuilds && GetWorkingSoundWaveData()->RunningPlatformData.GetNumChunks())
2601     Объявляет — FString DerivedDataKey;
2602     Объявляет — FName AudioFormat = GetWaveFormatForRunningPlatform(*this);
2603     Объявляет — const FPlatformAudioCookOverrides* CompressionOverrides = GetCookOverridesForRunningPlatform();
2604     Вызывает GetStreamedAudioDerivedDataKey(*this, AudioFormat,CompressionOverrides, GetRunningPlatform(), DerivedDataKey)
2606     Вызывает UE_CLOGF(GetWorkingSoundWaveData()->RunningPlatformData.DerivedDataKey != DerivedDataKey, LogAudio, Warning, "Audio was cooked with the DDC key %ls but should've had the DDC key %ls. the cook overrides/codec used may be incorrect.", *GetWorkingSoundWaveData()->RunningPlatformData.DerivedDataKey, *DerivedDataKey)
```

<a id="sym-1317412"></a>

## USoundWave::ForceRebuildPlatformData

Source/Runtime/Engine/Private/AudioDerivedData.cpp, строка 2611 · function

```
void USoundWave::ForceRebuildPlatformData()
```

AST · строки 2611–2622

```
2613 Объявляет — const FPlatformAudioCookOverrides* CompressionOverrides = GetCookOverridesForRunningPlatform();
2615 Вызывает GetWorkingSoundWaveData()->RunningPlatformData.Cache( *this, CompressionOverrides, GetWaveFormatForRunningPlatform(*this), EStreamedAudioCacheFlags::ForceRebuild, GetRunningPlatform() )
```

<a id="sym-1317413"></a>

## __anon194c98ba0102

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 152 · function

```
__anon194c98ba0102(UWorld* InWorld)
```

Лямбда AST · строки 152–175

```
151 Захват лямбды — []
153 Если (InWorld)
155   Если (FAudioDeviceHandle AudioDevice = InWorld->GetAudioDevice())
157     Объявляет — const TArray<FName> PluginNames = AudioDevice->GetAvailableSpatializationPluginNames();
158     Объявляет — FName ActivePluginName = AudioDevice->GetCurrentSpatializationPluginInterfaceInfo().PluginName;
160     Если (GEngine)
162       Перебор — for (FName PluginName : PluginNames)
164         Объявляет — const bool bIsActive = PluginName == ActivePluginName;
165         Вызывает GEngine->AddOnScreenDebugMessage(-1, 15.0f, FColor::Yellow , PluginName.ToString() + (bIsActive? '*' : ' '))
168       Вызывает GEngine->AddOnScreenDebugMessage(-1, 15.0f, FColor::Yellow , FString::Printf(TEXT("-----------------------------------------")))
170       Вызывает GEngine->AddOnScreenDebugMessage(-1, 15.0f, FColor::Yellow , FString::Printf(TEXT("Available spatial plugins [count = %i] (* = Active)"), PluginNames.Num()))
```

<a id="sym-1317414"></a>

## __anon194c98ba0202

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 183 · function

```
__anon194c98ba0202(const TArray<FString>& PluginNameArray, UWorld* InWorld, FOutputDevice&)
```

Лямбда AST · строки 183–199

```
182 Захват лямбды — []
184 Объявляет — FString PluginName;
185 Перебор — for(const FString& Substring : PluginNameArray)
187   Обновляет PluginName операцией += с Substring
188   Обновляет PluginName операцией += с ' '
190 Вызывает PluginName.TrimStartAndEndInline()
192 Если (InWorld)
194   Если (FAudioDeviceHandle AudioDevice = InWorld->GetAudioDevice())
196     Вызывает AudioDevice->SetCurrentSpatializationPlugin(FName(PluginName))
```

<a id="sym-1317415"></a>

## Audio::CreateSoundAssetDecoder

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 255 · function

```
ICompressedAudioInfo * Audio::CreateSoundAssetDecoder(const FName & InRuntimeFormat)
```

AST · строки 255–266

```
258 Если (InRuntimeFormat == Audio::NAME_PLATFORM_SPECIFIC)
260   Возвращает nullptr
263 Объявляет — ICompressedAudioInfo* Decoder = IAudioInfoFactoryRegistry::Get().Create(InRuntimeFormat);
264 Вызывает ensureMsgf(Decoder, TEXT("Unknown runtime sound asset format type. '%s' "), *InRuntimeFormat.ToString())
265 Возвращает Decoder
```

<a id="sym-1317416"></a>

## Audio::GetTransmitterID

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 268 · function

```
uint64 Audio::GetTransmitterID(uint64 ComponentID,UPTRINT WaveInstanceHash,uint32 PlayOrder)
```

AST · строки 268–271

```
270 Возвращает HashCombineFast(static_cast<uint32>(ComponentID % TNumericLimits<uint32>::Max()), PlayOrder + WaveInstanceHash)
```

<a id="sym-1317417"></a>

## FAttenuationListenerData::Create

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 288 · function

```
FAttenuationListenerData FAttenuationListenerData::Create(const FAudioDevice & AudioDevice,int32 ListenerIndex,const FTransform & InSoundTransform,const FSoundAttenuationSettings & InAttenuationSettings)
```

AST · строки 288–319

```
290 Объявляет — FTransform ListenerTransform;
291 Вызывает AudioDevice.GetListenerTransform(ListenerIndex, ListenerTransform)
293 Объявляет — FAttenuationListenerData ListenerData(ListenerTransform, InSoundTransform, InAttenuationSettings);
295 Объявляет — const FVector SoundTranslation = InSoundTransform.GetTranslation();
296 Объявляет — FVector ListenerToSound = SoundTranslation - ListenerTransform.GetTranslation();
297 Вызывает ListenerToSound.ToDirectionAndLength(ListenerData.ListenerToSoundDir, ListenerData.ListenerToSoundDistance)
300 Записывает в ListenerData.ListenerToSoundDistanceForPanning значение ListenerData.ListenerToSoundDistance
304 Объявляет — FVector ListenerPosition;
305 Объявляет — const bool bAllowAttenuationOverride = true;
306 Если (AudioDevice.GetListenerPosition(ListenerIndex, ListenerPosition, bAllowAttenuationOverride))
308   Записывает в ListenerData.ListenerToSoundDistance значение (SoundTranslation - ListenerPosition).Size()
309   Вызывает ListenerData.ListenerTransform.SetTranslation(ListenerPosition)
312 Объявляет — const FSoundAttenuationSettings& AttenuationSettings = *ListenerData.AttenuationSettings;
313 Если ((AttenuationSettings.bAttenuate && AttenuationSettings.AttenuationShape == EAttenuationShape::Sphere) || AttenuationSettings.bAttenuateWithLPF)
315   Записывает в ListenerData.AttenuationDistance значение FMath::Max<float>(ListenerData.ListenerToSoundDistance - AttenuationSettings.AttenuationShapeExtents.X, 0.0f)
318 Возвращает MoveTemp(ListenerData)
```

<a id="sym-1317418"></a>

## FAudioDevice::FAudioDevice

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 326 · function

```
FAudioDevice::FAudioDevice()
```

AST · строки 326–384

```
327 Инициализирует — : NumStoppingSources(32) , SampleRate(0) , NumPrecacheFrames(MONO_PCM_BUFFER_SAMPLES) , DeviceID(static_cast<Audio::FDeviceId>(INDEX_NONE)) , SourceDataOverridePluginInterface(nullptr) , ReverbPluginInterface(nullptr) , OcclusionInterface(nullptr) , MaxSources(0) , MaxChannels(0) , MaxChannels_GameThread(0) , MaxChannelsScale(1.0f) , MaxChannelsScale_GameThread(1.0f) , CurrentTick(0) , TestAudioComponent(nullptr) , DebugState(DEBUGSTATE_None) , TransientPrimaryVolume(1.0f) , PrimaryVolume(1.0f) , GlobalPitchScale(1.0f) , LastUpdateTime(FPlatformTime::Seconds()) , NextResourceID(1) , BaseSoundMix(nullptr) , DefaultBaseSoundMix(nullptr) , Effects(nullptr) , CurrentReverbEffect(nullptr) , PlatformAudioHeadroom(1.0f) , DefaultReverbSendLevel(0.0f) , bHRTFEnabledForAll_OnGameThread(false) , bHRTFDisabled_OnGameThread(false) , bGameWasTicking(true) , bIsAudioDeviceHardwareInitialized(false) , bIsStoppingVoicesEnabled(false) , bIsBakedAnalysisEnabled(false) , bAudioMixerModuleLoaded(false) , bOcclusionIsExternalSend(false) , bReverbIsExternalSend(false) , bStartupSoundsPreCached(false) , bSpatializationInterfaceEnabled(false) , bOcclusionInterfaceEnabled(false) , bReverbInterfaceEnabled(false) , bSourceDataOverrideInterfaceEnabled(false) , bModulationInterfaceEnabled(false) , bPluginListenersInitialized(false) , bHRTFEnabledForAll(false) , bHRTFDisabled(false) , bIsDeviceMuted(false) , bIsInitialized(false) , AudioClock(0.0) , bAllowCenterChannel3DPanning(false) , DeviceDeltaTime(0.0f) , bHasActivatedReverb(false) , bAllowPlayWhenSilent(true) , bUseAttenuationForNonGameWorlds(false) , ConcurrencyManager(this) , OneShotCount(0) , GlobalMinPitch(0.4f) , GlobalMaxPitch(2.0f)
383 Пустое тело функции.
```

<a id="sym-1317419"></a>

## FAudioDevice::~FAudioDevice

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 387 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAudioDevice::~FAudioDevice()
```

Явное объявление · строки 387–387

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1317420"></a>

## FAudioDevice::GetMainAudioDevice

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 390 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FAudioDeviceHandle FAudioDevice::GetMainAudioDevice()
```

AST · строки 390–403

```
393 Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice();
396 Если (!AudioDevice)
399   Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
400   Возвращает DeviceManager->GetActiveAudioDevice()
402 Возвращает AudioDevice
```

<a id="sym-1317421"></a>

## FAudioDevice::GetAudioDeviceManager

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 405 · function

```
FAudioDeviceManager * FAudioDevice::GetAudioDeviceManager()
```

Возвращает результат GEngine->GetAudioDeviceManager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает GEngine->GetAudioDeviceManager()
```

<a id="sym-1317422"></a>

## FAudioDevice::CreateEffectsManager

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 410 · function

```
FAudioEffectsManager * FAudioDevice::CreateEffectsManager()
```

AST · строки 410–413

```
412 Возвращает new FAudioEffectsManager(this)
```

<a id="sym-1317423"></a>

## FAudioDevice::GetQualityLevelSettings

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 415 · function

```
const FAudioQualitySettings & FAudioDevice::GetQualityLevelSettings()
```

Границы Ctags · строки 415–420

```
417 Объявляет — const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>();
418 Объявляет — const int32 QualityLevel = GEngine ? GEngine->GetGameUserSettings()->GetAudioQualityLevel() : 0;
419 Возвращает AudioSettings->GetQualityLevelSettings(QualityLevel)
```

<a id="sym-1317424"></a>

## FAudioDevice::Init

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 422 · function

```
bool FAudioDevice::Init(Audio::FDeviceId InDeviceID,int32 InMaxSources,int32 InBufferSizeOverride,int32 InNumBuffersOverride)
```

AST · строки 422–662

```
424 Вызывает SCOPED_BOOT_TIMING("FAudioDevice::Init")
426 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
428 Если (bIsInitialized)
430   Возвращает true
433 Если (InDeviceID == INDEX_NONE)
435   Возвращает false
438 Записывает в DeviceID значение InDeviceID
440 Объявляет — bool bDeferStartupPrecache = false;
442 Вызывает PluginListeners.Reset()
446 Записывает в PlatformSettings значение GetPlatformSettings()
449 Если (FParse::Value(FCommandLine::Get(), TEXT("-AudioCallbackBufferFrameSize="), PlatformSettings.CallbackBufferFrameSize))
451   Вызывает UE_LOGF(LogAudioMixer, Display, "Command Line CallbackBufferFrameSize Override: %d", PlatformSettings.CallbackBufferFrameSize)
453 Если (FParse::Value(FCommandLine::Get(), TEXT("-AudioNumBuffersToEnqueue="), PlatformSettings.NumBuffers))
455   Вызывает UE_LOGF(LogAudioMixer, Display, "Command Line NumBuffersToEnqueue Override: %d", PlatformSettings.NumBuffers)
459 Если (InBufferSizeOverride != INDEX_NONE)
461   Записывает в PlatformSettings.CallbackBufferFrameSize значение InBufferSizeOverride
463 Если (InNumBuffersOverride != INDEX_NONE)
465   Записывает в PlatformSettings.NumBuffers значение InNumBuffersOverride
469 Записывает в PlatformSettings.CallbackBufferFrameSize значение FMath::Max(4, PlatformSettings.CallbackBufferFrameSize)
470 Записывает в PlatformSettings.CallbackBufferFrameSize значение PlatformSettings.CallbackBufferFrameSize - (PlatformSettings.CallbackBufferFrameSize % 4)
471 Записывает в PlatformSettings.NumBuffers значение FMath::Max(1, PlatformSettings.NumBuffers)
476 Объявляет — const int32 PlatformMaxSources = PlatformSettings.MaxChannels > 0 ? PlatformSettings.MaxChannels : InMaxSources;
477 Записывает в MaxSources значение FMath::Max(PlatformMaxSources, AudioChannelCountCVar)
478 Записывает в MaxSources значение FMath::Max(MaxSources, 1)
479 Вызывает UE_LOGF(LogAudio, Display, "AudioDevice MaxSources: %d", MaxSources)
481 Записывает в MaxChannels значение MaxSources
482 Записывает в MaxChannels_GameThread значение MaxSources
485 Записывает в SampleRate значение PlatformSettings.SampleRate
488 Вызывает GConfig->GetBool(TEXT("Audio"), TEXT("DeferStartupPrecache"), bDeferStartupPrecache, GEngineIni)
491 Объявляет — float Headroom = 0.0f;
492 Если (GConfig->GetFloat(TEXT("Audio"), TEXT("PlatformHeadroomDB"), Headroom, GEngineIni))
495   Записывает в PlatformAudioHeadroom значение FMath::Pow(10.0f, Headroom / 20.0f)
498 Объявляет — int32 NumPrecacheFramesSettings = 0;
499 Если (GConfig->GetInt(TEXT("Audio"), TEXT("NumPrecacheFrames"), NumPrecacheFramesSettings, GEngineIni))
501   Записывает в NumPrecacheFrames значение FMath::Min(128, NumPrecacheFramesSettings)
504 Записывает в bIsStoppingVoicesEnabled значение !DisableStoppingVoicesCvar
506 Записывает в bIsBakedAnalysisEnabled значение (BakedAnalysisEnabledCVar == 1)
508 Объявляет — const UAudioSettings* AudioSettings = GetDefault<UAudioSettings>();
510 Записывает в GlobalMinPitch значение FMath::Max(AudioSettings->GlobalMinPitchScale, 0.0001f)
511 Записывает в GlobalMaxPitch значение FMath::Max(AudioSettings->GlobalMaxPitchScale, 0.0001f)
512 Записывает в bAllowCenterChannel3DPanning значение AudioSettings->bAllowCenterChannel3DPanning
513 Записывает в bAllowPlayWhenSilent значение AudioSettings->bAllowPlayWhenSilent
514 Записывает в DefaultReverbSendLevel значение AudioSettings->DefaultReverbSendLevel_DEPRECATED
516 Объявляет — const FSoftObjectPath DefaultBaseSoundMixName = GetDefault<UAudioSettings>()->DefaultBaseSoundMix;
517 Если (DefaultBaseSoundMixName.IsValid())
519   Записывает в DefaultBaseSoundMix значение LoadObject<USoundMix>(nullptr, *DefaultBaseSoundMixName.ToString())
522 Вызывает GetDefault<USoundGroups>()->Initialize()
525 Вызывает InitSoundClasses()
528 Если (IsStoppingVoicesEnabled())
531   Записывает в Effects значение CreateEffectsManager()
533   Записывает в NumStoppingSources значение GetDefault<UAudioSettings>()->NumStoppingSources
535 Иначе
538   Записывает в NumStoppingSources значение 0
542 Вызывает LLM_SCOPE(ELLMTag::AudioMixerPlugins)
546 Объявляет — IAudioSpatializationFactory* SpatializationPluginFactory = AudioPluginUtilities::GetDesiredSpatializationPlugin();
547 Если (SpatializationPluginFactory != nullptr)
550   Объявляет — TArray<IAudioSpatializationFactory*> SpatializerFactories = AudioPluginUtilities::GetSpatialPluginArray();
551   Перебор — for(const auto& Factory : SpatializerFactories)
553     Если (!ensure(Factory))
555       Переходит к следующей итерации — continue;
558     Объявляет — const FName PluginName = FName(Factory->GetDisplayName());
559     Объявляет — FAudioSpatializationInterfaceInfo SpatPluginInfo(PluginName, /* InAudioDevice */ this, Factory);
561     Вызывает SpatializationInterfaces.Add(SpatPluginInfo)
564   Записывает в bSpatializationInterfaceEnabled значение true
566   Вызывает UE_LOGF(LogAudio, Display, "Audio Spatialization Plugin: %ls is external send: %d", *(SpatializationPluginFactory->GetDisplayName()), SpatializationPluginFactory->IsExternalSend())
568 Иначе
570   Вызывает UE_LOGF(LogAudio, Display, "Audio Spatialization Plugin: None (built-in).")
573 Объявляет — IAudioSourceDataOverrideFactory* SourceDataOverridePluginFactory = AudioPluginUtilities::GetDesiredSourceDataOverridePlugin();
574 Если (SourceDataOverridePluginFactory)
576   Записывает в SourceDataOverridePluginInterface значение SourceDataOverridePluginFactory->CreateNewSourceDataOverridePlugin(this)
577   Записывает в bSourceDataOverrideInterfaceEnabled значение true
578   Вызывает UE_LOGF(LogAudio, Display, "Audio Source Data Override Plugin: %ls", *(SourceDataOverridePluginFactory->GetDisplayName()))
582 Объявляет — IAudioReverbFactory* ReverbPluginFactory = AudioPluginUtilities::GetDesiredReverbPlugin();
583 Если (ReverbPluginFactory != nullptr)
585   Записывает в ReverbPluginInterface значение ReverbPluginFactory->CreateNewReverbPlugin(this)
586   Записывает в bReverbInterfaceEnabled значение true
587   Записывает в bReverbIsExternalSend значение ReverbPluginFactory->IsExternalSend()
588   Вызывает UE_LOGF(LogAudio, Display, "Audio Reverb Plugin: %ls", *(ReverbPluginFactory->GetDisplayName()))
590 Иначе
592   Вызывает UE_LOGF(LogAudio, Display, "Audio Reverb Plugin: None (built-in).")
596 Объявляет — IAudioOcclusionFactory* OcclusionPluginFactory = AudioPluginUtilities::GetDesiredOcclusionPlugin();
597 Если (OcclusionPluginFactory != nullptr)
599   Записывает в OcclusionInterface значение OcclusionPluginFactory->CreateNewOcclusionPlugin(this)
600   Записывает в bOcclusionInterfaceEnabled значение true
601   Записывает в bOcclusionIsExternalSend значение OcclusionPluginFactory->IsExternalSend()
602   Вызывает UE_LOGF(LogAudio, Display, "Audio Occlusion Plugin: %ls", *(OcclusionPluginFactory->GetDisplayName()))
604 Иначе
606   Вызывает UE_LOGF(LogAudio, Display, "Audio Occlusion Plugin: None (built-in).")
610 Если (IAudioModulationFactory* ModulationPluginFactory = AudioPluginUtilities::GetDesiredModulationPlugin())
612   Записывает в ModulationInterface значение ModulationPluginFactory->CreateNewModulationPlugin(this)
615   Записывает в PluginInitializationParams.SampleRate значение SampleRate
616   Записывает в PluginInitializationParams.NumSources значение GetMaxSources()
617   Записывает в PluginInitializationParams.BufferLength значение PlatformSettings.CallbackBufferFrameSize
618   Записывает в PluginInitializationParams.AudioDevicePtr значение this
619   Вызывает ModulationInterface->Initialize(PluginInitializationParams)
621   Записывает в bModulationInterfaceEnabled значение true
622   Вызывает UE_LOGF(LogAudio, Display, "Audio Modulation Plugin: %ls", *(ModulationPluginFactory->GetDisplayName().ToString()))
627 Если (!InitializeHardware())
630   Вызывает UE_LOGF(LogAudio, Warning, "Could not initialize hardware. Tearing down anything that was set up during initialization")
631   Вызывает Teardown()
633   Возвращает false
636 Вызывает InitSoundSources()
639 Вызывает Listeners.Add(FListener(this))
640 Вызывает ListenerProxies.AddDefaulted()
641 Объявляет — FMatrix Transform;
642 Вызывает Transform.SetIdentity()
643 Вызывает InverseListenerTransforms.Reset()
644 Вызывает InverseListenerTransforms.Add(Transform)
646 Если (!bDeferStartupPrecache)
648   Вызывает PrecacheStartupSounds()
651 Записывает в bIsInitialized значение true
653 Записывает в DeviceCreatedHandle значение FAudioDeviceManagerDelegates::OnAudioDeviceCreated.AddRaw(this, &FAudioDevice::OnDeviceCreated)
654 Записывает в DeviceDestroyedHandle значение FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.AddRaw(this, &FAudioDevice::OnDeviceDestroyed)
656 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddRaw(this, &FAudioDevice::OnPreGarbageCollect)
657 Вызывает FCoreUObjectDelegates::PreGarbageCollectConditionalBeginDestroy.AddRaw(this, &FAudioDevice::OnPreGarbageCollect)
659 Вызывает UE_LOGF(LogInit, Log, "FAudioDevice initialized with ID %d.", InDeviceID)
661 Возвращает true
```

<a id="sym-1317425"></a>

## FAudioDevice::OnDeviceCreated

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 664 · function

```
void FAudioDevice::OnDeviceCreated(Audio::FDeviceId InDeviceID)
```

AST · строки 664–675

```
666 Если (InDeviceID == DeviceID)
668   Вызывает InitializeSubsystemCollection()
669   Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceCreated.Remove(DeviceCreatedHandle)
671   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
672     Вызывает FTraceAuxiliary::OnTraceStarted.AddRaw(this, &FAudioDevice::OnTraceStarted)
```

<a id="sym-1317426"></a>

## FAudioDevice::OnDeviceDestroyed

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 677 · function

```
void FAudioDevice::OnDeviceDestroyed(Audio::FDeviceId InDeviceID)
```

AST · строки 677–687

```
679 Если (InDeviceID == DeviceID)
681   Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.Remove(DeviceDestroyedHandle)
683   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
684     Вызывает FTraceAuxiliary::OnTraceStarted.RemoveAll(this)
```

<a id="sym-1317427"></a>

## FAudioDevice::OnPreGarbageCollect

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 689 · function

```
void FAudioDevice::OnPreGarbageCollect()
```

AST · строки 689–695

```
691 Если (FlushAudioRenderThreadOnGCCVar)
693   Вызывает FlushAudioRenderingCommands()
```

<a id="sym-1317428"></a>

## FAudioDevice::GetLowPassFilterResonance

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 697 · function

```
float FAudioDevice::GetLowPassFilterResonance() const
```

AST · строки 697–701

```
700 Возвращает 0.9f
```

<a id="sym-1317429"></a>

## FAudioDevice::SetCurrentSpatializationPlugin

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 704 · function

```
bool FAudioDevice::SetCurrentSpatializationPlugin(FName PluginName)
```

AST · строки 704–731

```
706 Если (PluginName == CurrentSpatializationPluginInterfaceName)
708   Возвращает true
711 Вызывает StopAllSounds(false)
713 Перебор — for (FAudioSpatializationInterfaceInfo& Plugin : SpatializationInterfaces)
715   Если (Plugin.PluginName == PluginName)
717     Записывает в CurrentSpatializationPluginInterfaceName значение PluginName
718     Записывает в CurrentSpatializationInterfaceInfoPtr значение &Plugin
720     Если (!Plugin.bIsInitialized && Plugin.SpatializationPlugin)
722       Вызывает Plugin.SpatializationPlugin->Initialize(PluginInitializationParams)
723       Записывает в Plugin.bIsInitialized значение true
726     Возвращает true
730 Возвращает false
```

<a id="sym-1317430"></a>

## FAudioDevice::GetAvailableSpatializationPluginNames

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 733 · function

```
TArray<FName> FAudioDevice::GetAvailableSpatializationPluginNames() const
```

AST · строки 733–742

```
735 Объявляет — TArray<FName> SpatPluginNames;
736 Перебор — for(const auto& Plugin : SpatializationInterfaces)
738   Вызывает SpatPluginNames.Add(Plugin.PluginName)
741 Возвращает SpatPluginNames
```

<a id="sym-1317431"></a>

## FAudioDevice::GetCurrentSpatializationPluginInterfaceInfo

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 744 · function

```
FAudioDevice::FAudioSpatializationInterfaceInfo FAudioDevice::GetCurrentSpatializationPluginInterfaceInfo()
```

AST · строки 744–767

```
747 Если (!CurrentSpatializationInterfaceInfoPtr || CurrentSpatializationInterfaceInfoPtr->PluginName != CurrentSpatializationPluginInterfaceName)
749   Записывает в CurrentSpatializationInterfaceInfoPtr значение nullptr
750   Перебор — for (FAudioSpatializationInterfaceInfo& Plugin : SpatializationInterfaces)
752     Если (Plugin.PluginName == CurrentSpatializationPluginInterfaceName)
754       Записывает в CurrentSpatializationInterfaceInfoPtr значение &Plugin
755       Возвращает *CurrentSpatializationInterfaceInfoPtr
761 Если (CurrentSpatializationInterfaceInfoPtr)
763   Возвращает *CurrentSpatializationInterfaceInfoPtr
766 Возвращает {}
```

<a id="sym-1317432"></a>

## FAudioDevice::SpatializationPluginInterfacesAvailable

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 769 · function

```
bool FAudioDevice::SpatializationPluginInterfacesAvailable()
```

AST · строки 769–772

```
771 Возвращает GetCurrentSpatializationPluginInterfaceInfo().IsValid()
```

<a id="sym-1317433"></a>

## FAudioDevice::IsOcclusionPluginLoaded

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 774 · function

```
bool FAudioDevice::IsOcclusionPluginLoaded()
```

AST · строки 774–781

```
776 Если (FAudioDeviceHandle MainAudioDevice = GEngine->GetMainAudioDevice())
778   Возвращает MainAudioDevice->bOcclusionInterfaceEnabled
780 Возвращает false
```

<a id="sym-1317434"></a>

## FAudioDevice::IsReverbPluginLoaded

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 783 · function

```
bool FAudioDevice::IsReverbPluginLoaded()
```

AST · строки 783–790

```
785 Если (FAudioDeviceHandle MainAudioDevice = GEngine->GetMainAudioDevice())
787   Возвращает MainAudioDevice->bReverbInterfaceEnabled
789 Возвращает false
```

<a id="sym-1317435"></a>

## FAudioDevice::IsSourceDataOverridePluginLoaded

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 792 · function

```
bool FAudioDevice::IsSourceDataOverridePluginLoaded()
```

AST · строки 792–799

```
794 Если (FAudioDeviceHandle MainAudioDevice = GEngine->GetMainAudioDevice())
796   Возвращает MainAudioDevice->bSourceDataOverrideInterfaceEnabled
798 Возвращает false
```

<a id="sym-1317436"></a>

## FAudioDevice::PrecacheStartupSounds

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 801 · function

```
void FAudioDevice::PrecacheStartupSounds()
```

AST · строки 801–814

```
804 Если (!GIsEditor && GEngine && GEngine->UseSound() && DisableAutomaticPrecacheCvar == 0)
806   Цикл — for (TObjectIterator<USoundWave> It; It; ++It)
808     Объявляет — USoundWave* SoundWave = *It;
809     Вызывает Precache(SoundWave, false, false, false)
812   Записывает в bStartupSoundsPreCached значение true
```

<a id="sym-1317437"></a>

## FAudioDevice::SetMaxChannels

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 816 · function

```
void FAudioDevice::SetMaxChannels(int32 InMaxChannels)
```

AST · строки 816–849

```
818 Если (InMaxChannels <= 0)
820   Вызывает UE_LOGF(LogAudio, Warning, "MaxChannels must be set to a positive value.")
821   Завершает вызов без значения
824 Если (InMaxChannels > MaxSources)
826   Вызывает UE_LOGF(LogAudio, Warning, "Can't increase MaxChannels past MaxSources")
827   Завершает вызов без значения
830 Если (IsInAudioThread())
832   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetMaxChannelsGameThread"), STAT_AudioSetMaxChannelsGameThread, STATGROUP_AudioThreadCommands)
833   Вызывает FAudioThread::RunCommandOnGameThread([this, InMaxChannels]() { MaxChannels_GameThread = InMaxChannels; }, GET_STATID(STAT_AudioSetMaxChannelsGameThread))
840 Если (IsInGameThread())
842   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetMaxChannels"), STAT_AudioSetMaxChannels, STATGROUP_AudioThreadCommands)
844   Вызывает FAudioThread::RunCommandOnAudioThread([this, InMaxChannels]() { MaxChannels = InMaxChannels; }, GET_STATID(STAT_AudioSetMaxChannels))
```

<a id="sym-1317438"></a>

## FAudioDevice::SetMaxChannels::__anon194c98ba0302

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 834 · function

```
FAudioDevice::SetMaxChannels::__anon194c98ba0302()
```

Лямбда AST · строки 834–837

```
833 Захват лямбды — [this, InMaxChannels]
835 Записывает в MaxChannels_GameThread значение InMaxChannels
```

<a id="sym-1317439"></a>

## FAudioDevice::SetMaxChannels::__anon194c98ba0402

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 845 · function

```
FAudioDevice::SetMaxChannels::__anon194c98ba0402()
```

Лямбда AST · строки 845–847

```
844 Захват лямбды — [this, InMaxChannels]
846 Записывает в MaxChannels значение InMaxChannels
```

<a id="sym-1317440"></a>

## FAudioDevice::SetMaxChannelsScaled

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 851 · function

```
void FAudioDevice::SetMaxChannelsScaled(float InScaledChannelCount)
```

AST · строки 851–879

```
853 Если (!IsInAudioThread())
855   Записывает в MaxChannelsScale_GameThread значение InScaledChannelCount
857   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetMaxChannelsScaled"), STAT_AudioSetMaxChannelsScaled, STATGROUP_AudioThreadCommands)
859   Вызывает FAudioThread::RunCommandOnAudioThread([this, InScaledChannelCount]() { MaxChannelsScale = FMath::Clamp(InScaledChannelCount, 0.0f, 1.0f); }, GET_STATID(STAT_AudioSetMaxChannelsScaled))
865   Завершает вызов без значения
867 Иначе
869   Записывает в MaxChannelsScale значение FMath::Clamp(InScaledChannelCount, 0.0f, 1.0f)
871   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetMaxChannelsScaled"), STAT_AudioSetMaxChannelsScaled, STATGROUP_AudioThreadCommands)
873   Вызывает FAudioThread::RunCommandOnGameThread([this, InScaledChannelCount]() { MaxChannelsScale_GameThread = InScaledChannelCount; }, GET_STATID(STAT_AudioSetMaxChannelsScaled))
```

<a id="sym-1317441"></a>

## FAudioDevice::SetMaxChannelsScaled::__anon194c98ba0502

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 860 · function

```
FAudioDevice::SetMaxChannelsScaled::__anon194c98ba0502()
```

Лямбда AST · строки 860–863

```
859 Захват лямбды — [this, InScaledChannelCount]
861 Записывает в MaxChannelsScale значение FMath::Clamp(InScaledChannelCount, 0.0f, 1.0f)
```

<a id="sym-1317442"></a>

## FAudioDevice::SetMaxChannelsScaled::__anon194c98ba0602

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 874 · function

```
FAudioDevice::SetMaxChannelsScaled::__anon194c98ba0602()
```

Лямбда AST · строки 874–877

```
873 Захват лямбды — [this, InScaledChannelCount]
875 Записывает в MaxChannelsScale_GameThread значение InScaledChannelCount
```

<a id="sym-1317443"></a>

## FAudioDevice::GetMaxChannels

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 881 · function

```
int32 FAudioDevice::GetMaxChannels() const
```

AST · строки 881–897

```
884 Объявляет — float MaxChannelScalarToApply = IsInAudioThread() ? MaxChannelsScale : MaxChannelsScale_GameThread;
885 Обновляет MaxChannelScalarToApply операцией *= с AudioChannelCountScaleCVar
888 Объявляет — int32 OutMaxChannels = IsInAudioThread() ? MaxChannels : MaxChannels_GameThread;
889 Если (AudioChannelCountCVar > 0)
891   Записывает в OutMaxChannels значение AudioChannelCountCVar
895 Вызывает check(MaxSources > 0)
896 Возвращает FMath::Clamp(static_cast<int32>(OutMaxChannels * MaxChannelScalarToApply), 1, MaxSources)
```

<a id="sym-1317444"></a>

## FAudioDevice::GetMaxSources

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 899 · function

```
int32 FAudioDevice::GetMaxSources() const
```

AST · строки 899–902

```
901 Возвращает MaxSources + NumStoppingSources
```

<a id="sym-1317445"></a>

## FAudioDevice::GetGlobalPitchRange

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 904 · function

```
TRange<float> FAudioDevice::GetGlobalPitchRange() const
```

AST · строки 904–907

```
906 Возвращает TRange<float>(GlobalMinPitch, GlobalMaxPitch)
```

<a id="sym-1317446"></a>

## FAudioDevice::Teardown

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 909 · function

```
void FAudioDevice::Teardown()
```

AST с фрагментами · строки 909–1009

```
911 Ветка препроцессора — #if !UE_BUILD_SHIPPING
912   Объявляет — const bool bDidRemoveDelegate = FAudioDeviceManagerDelegates::OnAudioDeviceCreated.Remove(DeviceCreatedHandle);
913   Вызывает checkf(!bDidRemoveDelegate, TEXT("DelegateHandle not removed. Should be removed during FAudioDevice::OnDeviceDestroyed(...)"))
917 Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
920 Вызывает FadeOut()
923 Вызывает Flush(nullptr)
926 Если (Effects)
928   Операция — delete Effects
929   Записывает в Effects значение nullptr
932 Перебор — for (TAudioPluginListenerPtr PluginListener : PluginListeners)
934   Объявляет — AUDIO_SPATIALIZATION_PLUGIN_LLM_SCOPE PluginListener->OnListenerShutdown(this);
941 Вызывает TeardownHardware()
943 Вызывает SoundMixClassEffectOverrides.Empty()
948 Цикл — for (int32 Index = 0; Index < Sources.Num(); Index++)
951   Вызывает Sources[Index]->StopNow()
952   Операция — delete Sources[Index]
955 Вызывает Sources.Reset()
956 Вызывает FreeSources.Reset()
958 Вызывает LLM_SCOPE(ELLMTag::AudioMixerPlugins)
963 Перебор — for(const auto& Plugin : SpatializationInterfaces)
965   Если (TAudioSpatializationPtr SpatialPluginPtr = Plugin.SpatializationPlugin)
967     Вызывает SpatialPluginPtr->Shutdown()
971 Вызывает SpatializationInterfaces.Empty()
972 Записывает в bSpatializationInterfaceEnabled значение false
975 Если (ReverbPluginInterface.IsValid())
977   Вызывает ReverbPluginInterface->Shutdown()
978   Вызывает ReverbPluginInterface.Reset()
979   Записывает в bReverbInterfaceEnabled значение false
983 Если (SourceDataOverridePluginInterface.IsValid())
985   Вызывает SourceDataOverridePluginInterface.Reset()
986   Записывает в bSourceDataOverrideInterfaceEnabled значение false
990 Если (OcclusionInterface.IsValid())
992   Вызывает OcclusionInterface->Shutdown()
993   Вызывает OcclusionInterface.Reset()
994   Записывает в bOcclusionInterfaceEnabled значение false
998 Вызывает ModulationInterface.Reset()
999 Записывает в bModulationInterfaceEnabled значение false
1001 Вызывает PluginListeners.Reset()
1003 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
1004   Вызывает Audio::FAudioDebugger::RemoveDevice(*this)
1007 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().RemoveAll(this)
1008 Вызывает FCoreUObjectDelegates::PreGarbageCollectConditionalBeginDestroy.RemoveAll(this)
```

<a id="sym-1317447"></a>

## FAudioDevice::Deinitialize

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1011 · function

```
void FAudioDevice::Deinitialize()
```

AST · строки 1011–1015

```
1013 Вызывает SubsystemCollection.Deinitialize()
1014 Вызывает SubsystemCollectionRoot.Reset()
```

<a id="sym-1317448"></a>

## FAudioDevice::Suspend

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1017 · function

```
void FAudioDevice::Suspend(bool bGameTicking)
```

Передаёт управление HandlePause с аргументами bGameTicking, true. Сам вызов записан как отдельная инструкция.

AST · строки 1017–1020

```
1019 Вызывает HandlePause(bGameTicking, true)
```

<a id="sym-1317449"></a>

## FAudioDevice::CountBytes

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1022 · function

```
void FAudioDevice::CountBytes(FArchive & Ar)
```

AST · строки 1022–1032

```
1024 Вызывает Sources.CountBytes(Ar)
1027 Вызывает FreeSources.CountBytes(Ar)
1028 Вызывает WaveInstanceSourceMap.CountBytes(Ar)
1029 Вызывает Ar.CountBytes(sizeof(FWaveInstance) * WaveInstanceSourceMap.Num(), sizeof(FWaveInstance) * WaveInstanceSourceMap.Num())
1030 Вызывает SoundClasses.CountBytes(Ar)
1031 Вызывает SoundMixModifiers.CountBytes(Ar)
```

<a id="sym-1317450"></a>

## FAudioDevice::AddReferencedObjects

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1035 · function

```
void FAudioDevice::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1035–1112

```
1056 Вызывает Collector.AddReferencedObject(DefaultBaseSoundMix)
1057 Вызывает Collector.AddReferencedObjects(PrevPassiveSoundMixModifiers)
1058 Вызывает Collector.AddReferencedObjects(SoundMixModifiers)
1060 Перебор — for (TPair<FName, FActivatedReverb>& ActivatedReverbPair : ActivatedReverbs)
1062   Вызывает Collector.AddPropertyReferencesWithStructARO(FReverbSettings::StaticStruct(), &ActivatedReverbPair.Value.ReverbSettings)
1065 Если (PendingActivatedReverb)
1067   Вызывает Collector.AddPropertyReferencesWithStructARO(FReverbSettings::StaticStruct(), &PendingActivatedReverb->ReverbSettings)
1070 Если (Effects)
1072   Вызывает Effects->AddReferencedObjects(Collector)
1075 Перебор — for (FActiveSound* ActiveSound : ActiveSounds)
1077   Вызывает ActiveSound->AddReferencedObjects(Collector)
1080 Перебор — for (FActiveSound* ActiveSound : PendingSoundsToDelete)
1082   Вызывает ActiveSound->AddReferencedObjects(Collector)
1085 Перебор — for (AudioDeviceUtils::FVirtualLoopPair& Pair : VirtualLoops)
1087   Вызывает Pair.Key->AddReferencedObjects(Collector)
1091 Вызывает UpdateReferencedSoundWaves()
1094 Вызывает Collector.AddReferencedObjects(ReferencedSoundWaves)
1099 Объявляет — FScopeLock AudioThreadReferenceLock(&AudioThreadReferenceCritSec);
1101 Вызывает Collector.AddPropertyReferencesWithStructARO(FReverbSettings::StaticStruct(), &HighestPriorityActivatedReverb_AudioThread.ReverbSettings)
1103 Перебор — for (FAudioVolumeSubmixSendSettings& Settings : CurrentAudioVolumeSettings.SubmixSendSettings)
1105   Вызывает Collector.AddPropertyReferencesWithStructARO(FAudioVolumeSubmixSendSettings::StaticStruct(), &Settings)
1107 Перебор — for (FAudioVolumeSubmixOverrideSettings& Settings : CurrentAudioVolumeSettings.SubmixOverrideSettings)
1109   Вызывает Collector.AddPropertyReferencesWithStructARO(FAudioVolumeSubmixOverrideSettings::StaticStruct(), &Settings)
```

<a id="sym-1317451"></a>

## FAudioDevice::ResetInterpolation

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1114 · function

```
void FAudioDevice::ResetInterpolation()
```

AST · строки 1114–1151

```
1116 Вызывает check(IsInAudioThread())
1118 Перебор — for (FListener& Listener : Listeners)
1120   Записывает в Listener.InteriorStartTime значение 0.f
1121   Записывает в Listener.InteriorEndTime значение 0.f
1122   Записывает в Listener.ExteriorEndTime значение 0.f
1123   Записывает в Listener.InteriorLPFEndTime значение 0.f
1124   Записывает в Listener.ExteriorLPFEndTime значение 0.f
1126   Записывает в Listener.InteriorVolumeInterp значение 0.0f
1127   Записывает в Listener.InteriorLPFInterp значение 0.0f
1128   Записывает в Listener.ExteriorVolumeInterp значение 0.0f
1129   Записывает в Listener.ExteriorLPFInterp значение 0.0f
1133 Цикл — for (TMap<USoundClass*, FSoundClassProperties>::TIterator It(SoundClasses); It; ++It)
1135   Объявляет — USoundClass* SoundClass = It.Key();
1136   Если (SoundClass)
1138     Записывает в It.Value() значение SoundClass->Properties
1142 Вызывает SoundMixModifiers.Reset()
1143 Вызывает PrevPassiveSoundMixModifiers.Reset()
1144 Записывает в BaseSoundMix значение nullptr
1147 Если (Effects)
1149   Вызывает Effects->ResetInterpolation()
```

<a id="sym-1317452"></a>

## FAudioDevice::EnableRadioEffect

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1153 · function

```
void FAudioDevice::EnableRadioEffect(bool bEnable)
```

AST · строки 1153–1164

```
1155 Если (bEnable)
1157   Вызывает SetMixDebugState(DEBUGSTATE_None)
1159 Иначе
1161   Вызывает UE_LOGF(LogAudio, Log, "Radio disabled for all sources")
1162   Вызывает SetMixDebugState(DEBUGSTATE_DisableRadio)
```

<a id="sym-1317453"></a>

## FAudioDevice::GetTestComponent

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1167 · function

```
UAudioComponent * FAudioDevice::GetTestComponent(UWorld * InWorld)
```

AST · строки 1167–1181

```
1169 Если (InWorld)
1171   Если (!TestAudioComponent.IsValid() || TestAudioComponent->GetWorld() != InWorld)
1173     Записывает в TestAudioComponent значение TStrongObjectPtr<UAudioComponent>(NewObject<UAudioComponent>())
1174     Вызывает TestAudioComponent->RegisterComponentWithWorld(InWorld)
1177   Возвращает TestAudioComponent.Get()
1180 Возвращает nullptr
```

<a id="sym-1317454"></a>

## FAudioDevice::StopTestComponent

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1183 · function

```
void FAudioDevice::StopTestComponent()
```

AST · строки 1183–1189

```
1185 Если (TestAudioComponent.IsValid())
1187   Вызывает TestAudioComponent->Stop()
```

<a id="sym-1317455"></a>

## FAudioDevice::HandleShowSoundClassHierarchyCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1191 · function

```
bool FAudioDevice::HandleShowSoundClassHierarchyCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1191–1197

```
1193 Объявляет — FAudioThreadSuspendContext AudioThreadSuspend;
1195 Вызывает ShowSoundClassHierarchy(Ar)
1196 Возвращает true
```

<a id="sym-1317456"></a>

## FAudioDevice::HandleListWavesCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1199 · function

```
bool FAudioDevice::HandleListWavesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1199–1218

```
1201 Объявляет — FAudioThreadSuspendContext AudioThreadSuspend;
1203 Объявляет — TArray<FWaveInstance*> WaveInstances;
1204 Объявляет — int32 FirstActiveIndex = GetSortedActiveWaveInstances(WaveInstances, ESortedActiveWaveGetType::QueryOnly);
1206 Цикл — for (int32 InstanceIndex = FirstActiveIndex; InstanceIndex < WaveInstances.Num(); InstanceIndex++)
1208   Объявляет — FWaveInstance* WaveInstance = WaveInstances[ InstanceIndex ];
1209   Объявляет — FSoundSource* Source = WaveInstanceSourceMap.FindRef(WaveInstance);
1210   Объявляет — UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(WaveInstance->ActiveSound->GetAudioComponentID());
1211   Объявляет — AActor* SoundOwner = AudioComponent ? AudioComponent->GetOwner() : nullptr;
1212   Вызывает Ar.Logf(TEXT("%4i.    %s %6.2f %6.2f  %s   %s"), InstanceIndex, Source ? TEXT("Yes") : TEXT(" No"), WaveInstance->ActiveSound->PlaybackTime, WaveInstance->GetVolume(), *WaveInstance->WaveData->GetPathName(), SoundOwner ? *SoundOwner->GetName() : TEXT("None"))
1215 Вызывает Ar.Logf(TEXT("Total: %i"), WaveInstances.Num()-FirstActiveIndex)
1217 Возвращает true
```

<a id="sym-1317457"></a>

## FAudioDevice::GetSoundClassInfo

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1220 · function

```
void FAudioDevice::GetSoundClassInfo(TMap<FName,FAudioClassInfo> & AudioClassInfos)
```

AST · строки 1220–1300

```
1223 Объявляет — TMap<USoundWave*, FName> SoundWaveClasses;
1225 Цикл — for (TObjectIterator<USoundCue> CueIt; CueIt; ++CueIt)
1227   Объявляет — TArray<USoundNodeWavePlayer*> WavePlayers;
1229   Объявляет — USoundCue* SoundCue = *CueIt;
1230   Вызывает SoundCue->RecursiveFindNode<USoundNodeWavePlayer>(SoundCue->FirstNode, WavePlayers)
1232   Цикл — for (int32 WaveIndex = 0; WaveIndex < WavePlayers.Num(); ++WaveIndex)
1235     Объявляет — USoundWave *SoundWave = WavePlayers[ WaveIndex ]->GetSoundWave();
1236     Если (SoundWave && SoundCue->GetSoundClass())
1238       Вызывает SoundWaveClasses.Add(SoundWave, SoundCue->GetSoundClass()->GetFName())
1244 Цикл — for (TObjectIterator<USoundWave> WaveIt; WaveIt; ++WaveIt)
1246   Объявляет — USoundWave* SoundWave = *WaveIt;
1247   Если (SoundWaveClasses.Find(SoundWave) == nullptr)
1249     Вызывает SoundWaveClasses.Add(SoundWave, NAME_UnGrouped)
1254 Цикл — for (TMap<USoundWave*, FName>::TIterator MapIter(SoundWaveClasses); MapIter; ++MapIter)
1256   Объявляет — USoundWave* SoundWave = MapIter.Key();
1257   Объявляет — FName ClassName = MapIter.Value();
1259   Объявляет — FAudioClassInfo* AudioClassInfo = AudioClassInfos.Find(ClassName);
1260   Если (AudioClassInfo == nullptr)
1262     Объявляет — FAudioClassInfo NewAudioClassInfo;
1264     Записывает в NewAudioClassInfo.NumResident значение 0
1265     Записывает в NewAudioClassInfo.SizeResident значение 0
1266     Записывает в NewAudioClassInfo.NumRealTime значение 0
1267     Записывает в NewAudioClassInfo.SizeRealTime значение 0
1269     Вызывает AudioClassInfos.Add(ClassName, NewAudioClassInfo)
1271     Записывает в AudioClassInfo значение AudioClassInfos.Find(ClassName)
1272     Вызывает check(AudioClassInfo)
1275   Ветка препроцессора — #if !WITH_EDITOR
1276     Обновляет AudioClassInfo->SizeResident операцией += с SoundWave->GetCompressedDataSize(SoundWave->GetRuntimeFormat())
1277     Операция — AudioClassInfo->NumResident++
1278     Ветка препроцессора — #else
1279       Выбор ветви — switch(SoundWave->DecompressionType)
1281         Ветка DTYPE_RealTime
1282           Обновляет AudioClassInfo->SizeRealTime операцией += с SoundWave->GetCompressedDataSize(SoundWave->GetRuntimeFormat())
1283           Операция — AudioClassInfo->NumRealTime++
1284           Выходит из ближайшего цикла или switch — break;
1286         Ветка DTYPE_Streaming
1289           Обновляет AudioClassInfo->SizeRealTime операцией += с SoundWave->GetCompressedDataSize(SoundWave->GetRuntimeFormat())
1290           Операция — AudioClassInfo->NumRealTime++
1291           Выходит из ближайшего цикла или switch — break;
1293         Ветка DTYPE_Setup
1294         Ветка DTYPE_Invalid
1295         Ветка default
1296           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1317458"></a>

## FAudioDevice::HandleListSoundClassesCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1302 · function

```
bool FAudioDevice::HandleListSoundClassesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1302–1330

```
1304 Объявляет — TMap<FName, FAudioClassInfo> AudioClassInfos;
1306 Вызывает GetSoundClassInfo(AudioClassInfos)
1308 Вызывает Ar.Logf(TEXT("Listing all sound classes."))
1311 Объявляет — int32 TotalSounds = 0;
1312 Цикл — for (TMap<FName, FAudioClassInfo>::TIterator ACIIter(AudioClassInfos); ACIIter; ++ACIIter)
1314   Объявляет — FName ClassName = ACIIter.Key();
1315   Объявляет — FAudioClassInfo* ACI = AudioClassInfos.Find(ClassName);
1317   Объявляет — FString Line = FString::Printf(TEXT("Class '%s' has %d resident sounds taking %.2f kb"), *ClassName.ToString(), ACI->NumResident, ACI->SizeResident / 1024.0f);
1318   Обновляет TotalSounds операцией += с ACI->NumResident
1319   Если (ACI->NumRealTime > 0)
1321     Обновляет Line операцией += с FString::Printf(TEXT(", and %d real time sounds taking %.2f kb "), ACI->NumRealTime, ACI->SizeRealTime / 1024.0f)
1322     Обновляет TotalSounds операцией += с ACI->NumRealTime
1325   Вызывает Ar.Logf(TEXT("%s"), *Line)
1328 Вызывает Ar.Logf(TEXT("%d total sounds in %d classes"), TotalSounds, AudioClassInfos.Num())
1329 Возвращает true
```

<a id="sym-1317459"></a>

## FAudioDevice::ShowSoundClassHierarchy

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1332 · function

```
void FAudioDevice::ShowSoundClassHierarchy(FOutputDevice & Ar,USoundClass * InSoundClass,int32 Indent) const
```

AST · строки 1332–1370

```
1334 Объявляет — TArray<USoundClass*> SoundClassesToShow;
1335 Если (InSoundClass)
1337   Вызывает SoundClassesToShow.Add(InSoundClass)
1339 Иначе
1341   Цикл — for (TMap<USoundClass*, FSoundClassProperties>::TConstIterator It(SoundClasses); It; ++It)
1343     Объявляет — USoundClass* SoundClass = It.Key();
1344     Если (SoundClass && SoundClass->ParentClass == nullptr)
1346       Вызывает SoundClassesToShow.Add(SoundClass)
1351 Цикл — for (int32 Index=0; Index < SoundClassesToShow.Num(); ++Index)
1353   Объявляет — USoundClass* SoundClass = SoundClassesToShow[Index];
1354   Если (Indent > 0)
1356     Вызывает Ar.Logf(TEXT("%s|- %s"), FCString::Spc(Indent*2), *SoundClass->GetName())
1358   Иначе
1360     Вызывает Ar.Logf(TEXT("%s"), *SoundClass->GetName())
1362   Цикл — for (int32 i = 0; i < SoundClass->ChildClasses.Num(); ++i)
1364     Если (SoundClass->ChildClasses[i])
1366       Вызывает ShowSoundClassHierarchy(Ar, SoundClass->ChildClasses[i], Indent+1)
```

<a id="sym-1317460"></a>

## FAudioDevice::HandleDumpSoundInfoCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1372 · function

```
bool FAudioDevice::HandleDumpSoundInfoCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1372–1396

```
1374 Объявляет — using namespace AudioDeviceUtils;
1376 Объявляет — FAudioThreadSuspendContext AudioThreadSuspend;
1378 Вызывает Ar.Logf(TEXT("Native Count: %d\nRealtime Count: %d\n"), PrecachedNative, PrecachedRealtime)
1379 Объявляет — float AverageSize = 0.0f;
1380 Если (PrecachedNative != 0)
1382   Записывает в PrecachedNative значение TotalNativeSize / PrecachedNative
1384 Вызывает Ar.Logf(TEXT("Average Length: %.3g\nTotal Size: %d\nAverage Size: %.3g\n"), AverageNativeLength, TotalNativeSize, PrecachedNative)
1385 Вызывает Ar.Logf(TEXT("Channel counts:\n"))
1386 Цикл — for (auto CountIt = NativeChannelCount.CreateConstIterator(); CountIt; ++CountIt)
1388   Вызывает Ar.Logf(TEXT("\t%d: %d"),CountIt.Key(), CountIt.Value())
1390 Вызывает Ar.Logf(TEXT("Sample rate counts:\n"))
1391 Цикл — for (auto SampleRateIt = NativeSampleRateCount.CreateConstIterator(); SampleRateIt; ++SampleRateIt)
1393   Вызывает Ar.Logf(TEXT("\t%d: %d"), SampleRateIt.Key(), SampleRateIt.Value())
1395 Возвращает true
```

<a id="sym-1317461"></a>

## FAudioDevice::HandleListSoundClassVolumesCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1399 · function

```
bool FAudioDevice::HandleListSoundClassVolumesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1399–1417

```
1401 Объявляет — FAudioThreadSuspendContext AudioThreadSuspend;
1403 Вызывает Ar.Logf(TEXT("SoundClass Volumes: (Volume, Pitch)"))
1405 Цикл — for (TMap<USoundClass*, FSoundClassProperties>::TIterator It(SoundClasses); It; ++It)
1407   Объявляет — USoundClass* SoundClass = It.Key();
1408   Если (SoundClass)
1410     Объявляет — const FSoundClassProperties& CurClass = It.Value();
1412     Вызывает Ar.Logf(TEXT("Cur (%3.2f, %3.2f) for SoundClass %s"), CurClass.Volume, CurClass.Pitch, *SoundClass->GetName())
1416 Возвращает true
```

<a id="sym-1317462"></a>

## FAudioDevice::HandleListAudioComponentsCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1419 · function

```
bool FAudioDevice::HandleListAudioComponentsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1419–1469

```
1421 Объявляет — FAudioThreadSuspendContext AudioThreadSuspend;
1423 Объявляет — int32 Count = 0;
1424 Вызывает Ar.Logf(TEXT("AudioComponent Dump"))
1425 Цикл — for (TObjectIterator<UAudioComponent> It; It; ++It)
1427   Объявляет — UAudioComponent* AudioComponent = *It;
1428   Объявляет — UObject* Outer = It->GetOuter();
1429   Объявляет — UObject* Owner = It->GetOwner();
1430   Вызывает Ar.Logf(TEXT("    0x%p: %s, %s, %s, %s"), AudioComponent, *(It->GetPathName()), It->Sound ? *(It->Sound->GetPathName()) : TEXT("NO SOUND"), Outer ? *(Outer->GetPathName()) : TEXT("NO OUTER"), Owner ? *(Owner->GetPathName()) : TEXT("NO OWNER"))
1436   Вызывает Ar.Logf(TEXT("        bAutoDestroy....................%s"), AudioComponent->bAutoDestroy ? TEXT("true") : TEXT("false"))
1437   Вызывает Ar.Logf(TEXT("        bStopWhenOwnerDestroyed.........%s"), AudioComponent->bStopWhenOwnerDestroyed ? TEXT("true") : TEXT("false"))
1438   Вызывает Ar.Logf(TEXT("        bShouldRemainActiveIfDropped....%s"), AudioComponent->bShouldRemainActiveIfDropped ? TEXT("true") : TEXT("false"))
1439   Вызывает Ar.Logf(TEXT("        bIgnoreForFlushing..............%s"), AudioComponent->bIgnoreForFlushing ? TEXT("true") : TEXT("false"))
1440   Операция — Count++
1442 Вызывает Ar.Logf(TEXT("AudioComponent Total = %d"), Count)
1444 Вызывает Ar.Logf(TEXT("AudioDevice 0x%p has %d ActiveSounds"), this, ActiveSounds.Num())
1446 Цикл — for (int32 ASIndex = 0; ASIndex < ActiveSounds.Num(); ASIndex++)
1448   Объявляет — const FActiveSound* ActiveSound = ActiveSounds[ASIndex];
1449   Объявляет — UAudioComponent* AComp = UAudioComponent::GetAudioComponentFromID(ActiveSound->GetAudioComponentID());
1450   Если (AComp)
1452     Вызывает Ar.Logf(TEXT("    0x%p: %4d - %s, %s, %s, %s"), AComp, ASIndex, *(AComp->GetPathName()), ActiveSound->Sound ? *(ActiveSound->Sound->GetPathName()) : TEXT("NO SOUND"), AComp->GetOuter() ? *(AComp->GetOuter()->GetPathName()) : TEXT("NO OUTER"), AComp->GetOwner() ? *(AComp->GetOwner()->GetPathName()) : TEXT("NO OWNER"))
1460   Иначе
1462     Вызывает Ar.Logf(TEXT("    %4d - %s, %s"), ASIndex, ActiveSound->Sound ? *(ActiveSound->Sound->GetPathName()) : TEXT("NO SOUND"), TEXT("NO COMPONENT"))
1468 Возвращает true
```

<a id="sym-1317463"></a>

## FAudioDevice::HandleListSoundDurationsCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1471 · function

```
bool FAudioDevice::HandleListSoundDurationsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1471–1480

```
1473 Вызывает Ar.Logf(TEXT("Sound,Duration,Channels"))
1474 Цикл — for (TObjectIterator<USoundWave> It; It; ++It)
1476   Объявляет — USoundWave* SoundWave = *It;
1477   Вызывает Ar.Logf(TEXT("%s,%f,%i"), *SoundWave->GetPathName(), SoundWave->Duration, SoundWave->NumChannels)
1479 Возвращает true
```

<a id="sym-1317464"></a>

## FAudioDevice::HandleSetBaseSoundMixCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1482 · function

```
bool FAudioDevice::HandleSetBaseSoundMixCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1482–1506

```
1485 Объявляет — const FName NewMix = FName(Cmd);
1486 Объявляет — USoundMix* SoundMix = nullptr;
1488 Цикл — for (TObjectIterator<USoundMix> It; It; ++It)
1490   Если (NewMix == It->GetFName())
1492     Записывает в SoundMix значение *It
1493     Выходит из ближайшего цикла или switch — break;
1497 Если (SoundMix)
1499   Вызывает SetBaseSoundMix(SoundMix)
1501 Иначе
1503   Вызывает Ar.Logf(TEXT("Unknown SoundMix: %s"), *NewMix.ToString())
1505 Возвращает true
```

<a id="sym-1317465"></a>

## FAudioDevice::HandleIsolateDryAudioCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1508 · function

```
bool FAudioDevice::HandleIsolateDryAudioCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1508–1513

```
1510 Вызывает Ar.Logf(TEXT("Dry audio isolated"))
1511 Вызывает SetMixDebugState(DEBUGSTATE_IsolateDryAudio)
1512 Возвращает true
```

<a id="sym-1317466"></a>

## FAudioDevice::HandleIsolateReverbCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1515 · function

```
bool FAudioDevice::HandleIsolateReverbCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1515–1520

```
1517 Вызывает Ar.Logf(TEXT("Reverb audio isolated"))
1518 Вызывает SetMixDebugState(DEBUGSTATE_IsolateReverb)
1519 Возвращает true
```

<a id="sym-1317467"></a>

## FAudioDevice::HandleTestLPFCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1522 · function

```
bool FAudioDevice::HandleTestLPFCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1522–1527

```
1524 Вызывает Ar.Logf(TEXT("LPF set to max for all sources"))
1525 Вызывает SetMixDebugState(DEBUGSTATE_TestLPF)
1526 Возвращает true
```

<a id="sym-1317468"></a>

## FAudioDevice::HandleTestHPFCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1529 · function

```
bool FAudioDevice::HandleTestHPFCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1529–1534

```
1531 Вызывает Ar.Logf(TEXT("HPF set to max for all sources"))
1532 Вызывает SetMixDebugState(DEBUGSTATE_TestHPF)
1533 Возвращает true
```

<a id="sym-1317469"></a>

## FAudioDevice::HandleTestLFEBleedCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1536 · function

```
bool FAudioDevice::HandleTestLFEBleedCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1536–1541

```
1538 Вызывает Ar.Logf(TEXT("LFEBleed set to max for all sources"))
1539 Вызывает SetMixDebugState(DEBUGSTATE_TestLFEBleed)
1540 Возвращает true
```

<a id="sym-1317470"></a>

## FAudioDevice::HandleDisableLPFCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1543 · function

```
bool FAudioDevice::HandleDisableLPFCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1543–1548

```
1545 Вызывает Ar.Logf(TEXT("LPF disabled for all sources"))
1546 Вызывает SetMixDebugState(DEBUGSTATE_DisableLPF)
1547 Возвращает true
```

<a id="sym-1317471"></a>

## FAudioDevice::HandleDisableHPFCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1550 · function

```
bool FAudioDevice::HandleDisableHPFCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1550–1555

```
1552 Вызывает Ar.Logf(TEXT("HPF disabled for all sources"))
1553 Вызывает SetMixDebugState(DEBUGSTATE_DisableHPF)
1554 Возвращает true
```

<a id="sym-1317472"></a>

## FAudioDevice::HandleDisableRadioCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1557 · function

```
bool FAudioDevice::HandleDisableRadioCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1557–1561

```
1559 Вызывает EnableRadioEffect(false)
1560 Возвращает true
```

<a id="sym-1317473"></a>

## FAudioDevice::HandleEnableRadioCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1563 · function

```
bool FAudioDevice::HandleEnableRadioCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1563–1567

```
1565 Вызывает EnableRadioEffect(true)
1566 Возвращает true
```

<a id="sym-1317474"></a>

## FAudioDevice::HandleResetSoundStateCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1569 · function

```
bool FAudioDevice::HandleResetSoundStateCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1569–1574

```
1571 Вызывает Ar.Logf(TEXT("All volumes reset to their defaults; all test filters removed"))
1572 Вызывает SetMixDebugState(DEBUGSTATE_None)
1573 Возвращает true
```

<a id="sym-1317475"></a>

## FAudioDevice::HandleToggleSpatializationExtensionCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1576 · function

```
bool FAudioDevice::HandleToggleSpatializationExtensionCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1576–1581

```
1578 Вызывает SetSpatializationInterfaceEnabled(!bSpatializationInterfaceEnabled)
1580 Возвращает true
```

<a id="sym-1317476"></a>

## FAudioDevice::HandleEnableHRTFForAllCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1583 · function

```
bool FAudioDevice::HandleEnableHRTFForAllCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1583–1588

```
1585 Вызывает SetHRTFEnabledForAll(!bHRTFEnabledForAll_OnGameThread)
1587 Возвращает true
```

<a id="sym-1317477"></a>

## FAudioDevice::HandleSoloCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1590 · function

```
bool FAudioDevice::HandleSoloCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1590–1599

```
1593 Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
1594 Если (DeviceManager)
1596   Вызывает DeviceManager->SetSoloDevice(DeviceID)
1598 Возвращает true
```

<a id="sym-1317478"></a>

## FAudioDevice::HandleClearSoloCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1601 · function

```
bool FAudioDevice::HandleClearSoloCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1601–1609

```
1603 Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
1604 Если (DeviceManager)
1606   Вызывает DeviceManager->SetSoloDevice(INDEX_NONE)
1608 Возвращает true
```

<a id="sym-1317479"></a>

## FAudioDevice::HandlePlayAllPIEAudioCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1611 · function

```
bool FAudioDevice::HandlePlayAllPIEAudioCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1611–1619

```
1613 Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
1614 Если (DeviceManager)
1616   Вызывает DeviceManager->TogglePlayAllDeviceAudio()
1618 Возвращает true
```

<a id="sym-1317480"></a>

## FAudioDevice::HandleAudio3dVisualizeCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1621 · function

```
bool FAudioDevice::HandleAudio3dVisualizeCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1621–1629

```
1623 Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
1624 Если (DeviceManager)
1626   Вызывает DeviceManager->ToggleVisualize3dDebug()
1628 Возвращает true
```

<a id="sym-1317481"></a>

## FAudioDevice::HandleAudioSoloCommon

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1631 · function

```
void FAudioDevice::HandleAudioSoloCommon(const TCHAR * Cmd,FOutputDevice & Ar,FToggleSoloPtr FPtr)
```

AST · строки 1631–1653

```
1633 Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
1634 Если (DeviceManager)
1636   Объявляет — bool bExclusive = true;
1637   Если (FParse::Param(Cmd, TEXT("nonexclusive")))
1639     Записывает в bExclusive значение false
1641   Объявляет — TArray<FString> Args;
1642   Вызывает FString(Cmd).ParseIntoArray(Args, TEXT(" "))
1643   Если (Args.Num())
1645     Вызывает (DeviceManager->GetDebugger().*FPtr)(*Args[0], bExclusive)
1647   Иначе
1647     Если (bExclusive)
1650       Вызывает (DeviceManager->GetDebugger().*FPtr)(NAME_None, true)
```

<a id="sym-1317482"></a>

## FAudioDevice::HandleAudioSoloSoundClass

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1655 · function

```
bool FAudioDevice::HandleAudioSoloSoundClass(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1655–1659

```
1657 Вызывает HandleAudioSoloCommon(Cmd, Ar, &Audio::FAudioDebugger::ToggleSoloSoundClass)
1658 Возвращает true
```

<a id="sym-1317483"></a>

## FAudioDevice::HandleAudioSoloSoundWave

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1661 · function

```
bool FAudioDevice::HandleAudioSoloSoundWave(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1661–1665

```
1663 Вызывает HandleAudioSoloCommon(Cmd, Ar, &Audio::FAudioDebugger::ToggleSoloSoundWave)
1664 Возвращает true
```

<a id="sym-1317484"></a>

## FAudioDevice::HandleAudioSoloSoundCue

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1667 · function

```
bool FAudioDevice::HandleAudioSoloSoundCue(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1667–1671

```
1669 Вызывает HandleAudioSoloCommon(Cmd, Ar, &Audio::FAudioDebugger::ToggleSoloSoundCue)
1670 Возвращает true
```

<a id="sym-1317485"></a>

## FAudioDevice::HandleAudioMixerDebugSound

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1673 · function

```
bool FAudioDevice::HandleAudioMixerDebugSound(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1673–1681

```
1675 Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
1676 Если (DeviceManager)
1678   Вызывает DeviceManager->GetDebugger().SetAudioMixerDebugSound(Cmd)
1680 Возвращает true
```

<a id="sym-1317486"></a>

## FAudioDevice::HandleAudioDebugSound

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1683 · function

```
bool FAudioDevice::HandleAudioDebugSound(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1683–1691

```
1685 Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
1686 Если (DeviceManager)
1688   Вызывает DeviceManager->GetDebugger().SetAudioDebugSound(Cmd)
1690 Возвращает true
```

<a id="sym-1317487"></a>

## FAudioDevice::HandleSoundClassFixup

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1693 · function

```
bool FAudioDevice::HandleSoundClassFixup(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1693–1751

```
1695 Ветка препроцессора — #if WITH_EDITOR
1697   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1699   Объявляет — TArray<FAssetData> AssetDataArray;
1700   Вызывает AssetRegistryModule.Get().GetAssetsByClass(USoundClass::StaticClass()->GetClassPathName(), AssetDataArray)
1702   Объявляет — static const FString EngineDir = "/Engine/";
1703   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
1704   Объявляет — TArray<FAssetRenameData> RenameData;
1705   Перебор — for (FAssetData AssetData : AssetDataArray)
1707     Объявляет — USoundClass* SoundClass = Cast<USoundClass>(AssetData.GetAsset());
1708     Если (SoundClass != nullptr && !SoundClass->GetPathName().Contains(EngineDir))
1711       Объявляет — FString OutermostFullName = SoundClass->GetOutermost()->GetName();
1712       Объявляет — FString ExistingSoundClassFullName = SoundClass->GetPathName();
1713       Объявляет — int32 CharPos = INDEX_NONE;
1715       Объявляет — FString OutermostShortName = FPaths::GetCleanFilename(OutermostFullName);
1717       Записывает в OutermostShortName значение FString::Printf(TEXT("%s.%s"), *OutermostShortName, *OutermostShortName)
1719       Объявляет — FString ExistingSoundClassShortName = FPaths::GetCleanFilename(ExistingSoundClassFullName);
1720       Если (ExistingSoundClassShortName != OutermostShortName)
1723         Объявляет — FString ExistingSoundClassPath = ExistingSoundClassFullName.Left(CharPos);
1725         Вызывает ExistingSoundClassShortName.FindLastChar('.', CharPos)
1728         Объявляет — FString NewSoundClassName = ExistingSoundClassShortName.RightChop(CharPos + 1);
1730         Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(AssetData.GetAsset()->GetOutermost()->GetName());
1733         Объявляет — FString OutNewPackageName;
1734         Объявляет — FString OutAssetName;
1735         Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackagePath + "/" + NewSoundClassName, TEXT(""), OutNewPackageName, OutAssetName)
1737         Объявляет — const FString LongPackagePath = FPackageName::GetLongPackagePath(OutNewPackageName);
1741         Вызывает RenameData.Reset()
1742         Вызывает RenameData.Add(FAssetRenameData(AssetData.GetAsset(), LongPackagePath, OutAssetName))
1743         Вызывает AssetToolsModule.Get().RenameAssetsWithDialog(RenameData)
1747   Возвращает true
1748   Ветка препроцессора — #else
1749     Возвращает false
```

<a id="sym-1317488"></a>

## FAudioDevice::HandleAudioMemoryInfo

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1753 · function

```
bool FAudioDevice::HandleAudioMemoryInfo(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST с фрагментами · строки 1753–2045

```
1755 Операция — struct FSoundWaveInfo { USoundWave* SoundWave; FResourceSizeEx ResourceSize; FString SoundGroupName; float Duration; enum class ELoadingType : uint8 { CompressedInMemory, DecompressedInMemory, Streaming }; // Whether this audio is decompressed in memory, decompressed in realtime, or streamed. ELoadingType LoadingType; // This is the maximum amount of the cache this asset could take up at any given time, // that could potentially not be removed if the sound is retained or currently playing. uint32 MaxUnevictableSizeInCache; // This is the total amount of compressed audio data that could be loaded in the cache. uint32 PotentialTotalSizeInCache; FSoundWaveInfo(USoundWave* InSoundWave, FResourceSizeEx InResourceSize, const FString& InSoundGroupName, float InDuration, ELoadingType InLoadingType, uint32 InMaxUnevictableSizeInCache, uint32 InPotentialTotalSizeInCache) : SoundWave(InSoundWave) , ResourceSize(InResourceSize) , SoundGroupName(InSoundGroupName) , Duration(InDuration) , LoadingType(InLoadingType) , MaxUnevictableSizeInCache(InMaxUnevictableSizeInCache) , PotentialTotalSizeInCache(InPotentialTotalSizeInCache) {} }
1790 Операция — using ELoadingType = FSoundWaveInfo::ELoadingType;
1792 Операция — struct FSoundWaveGroupInfo { FResourceSizeEx ResourceSize; FResourceSizeEx CompressedResourceSize; FSoundWaveGroupInfo() : ResourceSize() , CompressedResourceSize() {} }
1804 Операция — struct FCompareSoundWave { FORCEINLINE bool operator()(const FSoundWaveInfo& A, const FSoundWaveInfo& B) const { return A.SoundWave->GetPathName() < B.SoundWave->GetPathName(); } }
1813 Объявляет — const bool bLogOutputToFile = !FParse::Param(Cmd, TEXT("LOG"));
1815 Объявляет — FOutputDevice* ReportAr = &Ar;
1816 Объявляет — FArchive* FileAr = nullptr;
1817 Объявляет — FOutputDeviceArchiveWrapper* FileArWrapper = nullptr;
1819 Если (bLogOutputToFile)
1821   Объявляет — const FString PathName = *(FPaths::ProfilingDir() + TEXT("MemReports/"));
1822   Вызывает IFileManager::Get().MakeDirectory(*PathName)
1824   Объявляет — const FString Filename = CreateProfileFilename(TEXT("_audio_memreport.csv"), true);
1825   Объявляет — const FString FilenameFull = PathName + Filename;
1827   Записывает в FileAr значение IFileManager::Get().CreateDebugFileWriter(*FilenameFull)
1828   Записывает в FileArWrapper значение new FOutputDeviceArchiveWrapper(FileAr)
1829   Записывает в ReportAr значение FileArWrapper
1831   Вызывает UE_LOGF(LogEngine, Log, "AudioMemReport: saving to %ls", *FilenameFull)
1833 Иначе
1835   Вызывает UE_LOGF(LogEngine, Log, "Use command \"AudioMemReport -log\" to output to client logs or the passed through FOutputDevice.")
1839 Объявляет — UClass* SoundWaveClass = nullptr;
1840 Вызывает ParseObject<UClass>(TEXT("class=SoundWave"), TEXT("CLASS="), SoundWaveClass, nullptr)
1842 Объявляет — TArray<FSoundWaveInfo> SoundWaveObjects;
1843 Объявляет — TMap<FString, FSoundWaveGroupInfo> SoundWaveGroupSizes;
1844 Объявляет — TArray<FString> SoundWaveGroupFolders;
1847 Объявляет — const FConfigSection* TrackedFolders = GConfig->GetSection(TEXT("AudioMemReportFolders"), 0, GEngineIni);
1848 Если (TrackedFolders)
1850   Цикл — for (FConfigSectionMap::TConstIterator It(*TrackedFolders); It; ++It)
1852     Объявляет — const FString& SoundFolder = *It.Value().GetValue();
1853     Вызывает SoundWaveGroupSizes.Add(SoundFolder, FSoundWaveGroupInfo())
1854     Вызывает SoundWaveGroupFolders.Add(SoundFolder)
1858 Объявляет — FResourceSizeEx TotalResourceSize;
1859 Объявляет — FResourceSizeEx CompressedResourceSize;
1860 Объявляет — FResourceSizeEx DecompressedResourceSize;
1861 Объявляет — int32 CompressedResourceCount = 0;
1863 Если (SoundWaveClass != nullptr)
1866   Цикл — for (TObjectIterator<USoundWave> It; It; ++It)
1868     Если (It->IsTemplate(RF_ClassDefaultObject))
1870       Переходит к следующей итерации — continue;
1874     Объявляет — FResourceSizeEx TrueResourceSize = FResourceSizeEx(EResourceSizeMode::Exclusive);
1875     Вызывает It->GetResourceSizeEx(TrueResourceSize)
1876     Если (TrueResourceSize.GetTotalMemoryBytes() == 0)
1878       Переходит к следующей итерации — continue;
1881     Объявляет — USoundWave* SoundWave = *It;
1883     Объявляет — const FSoundGroup& SoundGroup = GetDefault<USoundGroups>()->GetSoundGroup(SoundWave->SoundGroup);
1886     Объявляет — ELoadingType LoadType = SoundWave->IsStreaming()? ELoadingType::Streaming : ELoadingType::CompressedInMemory;
1888     Объявляет — FString SoundGroupName;
1889     Выбор ветви — switch (SoundWave->SoundGroup)
1891       Ветка ESoundGroup::SOUNDGROUP_Default
1892         Записывает в SoundGroupName значение TEXT("Default")
1893         Выходит из ближайшего цикла или switch — break;
1895       Ветка ESoundGroup::SOUNDGROUP_Effects
1896         Записывает в SoundGroupName значение TEXT("Effects")
1897         Выходит из ближайшего цикла или switch — break;
1899       Ветка ESoundGroup::SOUNDGROUP_UI
1900         Записывает в SoundGroupName значение TEXT("UI")
1901         Выходит из ближайшего цикла или switch — break;
1903       Ветка ESoundGroup::SOUNDGROUP_Music
1904         Записывает в SoundGroupName значение TEXT("Music")
1905         Выходит из ближайшего цикла или switch — break;
1907       Ветка ESoundGroup::SOUNDGROUP_Voice
1908         Записывает в SoundGroupName значение TEXT("Voice")
1909         Выходит из ближайшего цикла или switch — break;
1911       Ветка default
1912         Записывает в SoundGroupName значение SoundGroup.DisplayName
1913         Выходит из ближайшего цикла или switch — break;
1917     Объявляет — uint32 MaxSizeInCache = 0;
1918     Объявляет — uint32 MaxUnevictableSize = 0;
1919     Вызывает SoundWave->GetChunkSizeStats(MaxSizeInCache, MaxUnevictableSize)
1922     Вызывает SoundWaveObjects.Add(FSoundWaveInfo(SoundWave, TrueResourceSize, SoundGroupName, SoundWave->Duration, LoadType, MaxUnevictableSize, MaxSizeInCache))
1925     Обновляет TotalResourceSize операцией += с TrueResourceSize
1927     Если (LoadType == ELoadingType::DecompressedInMemory)
1929       Обновляет DecompressedResourceSize операцией += с TrueResourceSize
1930       Операция — ++CompressedResourceCount
1932     Иначе
1932       Если (LoadType == ELoadingType::CompressedInMemory)
1934         Обновляет CompressedResourceSize операцией += с TrueResourceSize
1938     Объявляет — FString SoundWavePath = SoundWave->GetPathName();
1941     Объявляет — FString SubDir;
1942     Объявляет — int32 Index = 0;
1944     Цикл — for (int32 i = 0; i < SoundWavePath.Len(); ++i)
1946       Если (SoundWavePath[i] == '/')
1948         Если (SubDir.Len() > 0)
1950           Объявляет — FSoundWaveGroupInfo* SubDirSize = SoundWaveGroupSizes.Find(SubDir);
1951           Если (SubDirSize)
1953             Обновляет SubDirSize->ResourceSize операцией += с TrueResourceSize
1954             Если (LoadType == ELoadingType::CompressedInMemory)
1956               Обновляет SubDirSize->CompressedResourceSize операцией += с TrueResourceSize
1960         Записывает в SubDir значение TEXT("")
1962       Иначе
1964         Вызывает SubDir.AppendChar(SoundWavePath[i])
1969   Вызывает ReportAr->Log(TEXT("Sound Wave Memory Report"))
1970   Вызывает ReportAr->Log(TEXT(""))
1972   Объявляет — FString StreamingMemoryReport = IStreamingManager::Get().GetAudioStreamingManager().GenerateMemoryReport();
1974   Вызывает ReportAr->Log(TEXT("\n/*******************/\n"))
1975   Вызывает ReportAr->Log(TEXT("Streaming Audio Info:"))
1976   Вызывает ReportAr->Log(*StreamingMemoryReport)
1977   Вызывает ReportAr->Log(TEXT("\n/*******************/\n"))
1979   Если (SoundWaveObjects.Num())
1982     Вызывает SoundWaveObjects.Sort(FCompareSoundWave())
1986     Вызывает ReportAr->Logf(TEXT("Memory (MB),Count"))
1987     Вызывает ReportAr->Logf(TEXT("Total,%.3f,%d"), TotalResourceSize.GetTotalMemoryBytes() / 1024.f / 1024.f, SoundWaveObjects.Num())
1988     Вызывает ReportAr->Logf(TEXT("Decompressed,%.3f,%d"), DecompressedResourceSize.GetTotalMemoryBytes() / 1024.f / 1024.f, CompressedResourceCount)
1989     Вызывает ReportAr->Logf(TEXT("Compressed,%.3f,%d"), CompressedResourceSize.GetTotalMemoryBytes() / 1024.f / 1024.f, SoundWaveObjects.Num() - CompressedResourceCount)
1991     Если (SoundWaveGroupFolders.Num())
1993       Вызывает ReportAr->Log(TEXT(""))
1994       Вызывает ReportAr->Log(TEXT("Memory Usage and Count for Specified Folders (Folders defined in [AudioMemReportFolders] section in DefaultEngine.ini file):"))
1995       Вызывает ReportAr->Log(TEXT(""))
1996       Вызывает ReportAr->Logf(TEXT("%s,%s,%s"), TEXT("Directory"), TEXT("Total (MB)"), TEXT("Compressed (MB)"))
1997       Перебор — for (const FString& SoundWaveGroupFolder : SoundWaveGroupFolders)
1999         Объявляет — FSoundWaveGroupInfo* SubDirSize = SoundWaveGroupSizes.Find(SoundWaveGroupFolder);
2000         Вызывает check(SubDirSize)
2001         Вызывает ReportAr->Logf(TEXT("%s,%.2f,%.2f"), *SoundWaveGroupFolder, SubDirSize->ResourceSize.GetTotalMemoryBytes() / 1024.0f / 1024.0f, SubDirSize->CompressedResourceSize.GetTotalMemoryBytes() / 1024.0f / 1024.0f)
2005     Вызывает ReportAr->Log(TEXT(""))
2006     Вызывает ReportAr->Log(TEXT("All Sound Wave Objects Sorted Alphebetically:"))
2007     Вызывает ReportAr->Log(TEXT(""))
2009     Вызывает ReportAr->Logf(TEXT("%s,%s,%s,%s,%s,%s,%s,%s"), TEXT("SoundWave"), TEXT("KB"), TEXT("MB"), TEXT("SoundGroup"), TEXT("Duration"), TEXT("CompressionState"), TEXT("Max Size in Cache (Unevictable KB)"), TEXT("Max Size In Cache (Total KB)"))
2010     Перебор — for (const FSoundWaveInfo& Info : SoundWaveObjects)
2012       Объявляет — float Kbytes = Info.ResourceSize.GetTotalMemoryBytes() / 1024.0f;
2014       Объявляет — FString LoadingTypeString;
2016       Выбор ветви — switch (Info.LoadingType)
2018         Ветка ELoadingType::CompressedInMemory
2019           Записывает в LoadingTypeString значение TEXT("Compressed")
2020           Выходит из ближайшего цикла или switch — break;
2021         Ветка ELoadingType::DecompressedInMemory
2022           Записывает в LoadingTypeString значение TEXT("Decompressed")
2023           Выходит из ближайшего цикла или switch — break;
2024         Ветка ELoadingType::Streaming
2025           Записывает в LoadingTypeString значение TEXT("Streaming")
2026         Ветка default
2027           Выходит из ближайшего цикла или switch — break;
2030       Вызывает ReportAr->Logf(TEXT("%s,%.2f,%.2f,%s,%.2f,%s,%.2f,%.2f"), *Info.SoundWave->GetPathName(), Kbytes, Kbytes / 1024.0f, *Info.SoundGroupName, Info.Duration, *LoadingTypeString, Info.MaxUnevictableSizeInCache / 1024.0f, Info.PotentialTotalSizeInCache / 1024.0f)
2036 Если (FileArWrapper != nullptr)
2039   Вызывает FileArWrapper->TearDown()
2041 Операция — delete FileArWrapper
2042 Операция — delete FileAr
2044 Возвращает true
```

<a id="sym-1317489"></a>

## FAudioDevice::HandleAudioMemoryInfo::FSoundWaveInfo::FSoundWaveInfo

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1779 · function

```
FAudioDevice::HandleAudioMemoryInfo::FSoundWaveInfo::FSoundWaveInfo(USoundWave * InSoundWave,FResourceSizeEx InResourceSize,const FString & InSoundGroupName,float InDuration,ELoadingType InLoadingType,uint32 InMaxUnevictableSizeInCache,uint32 InPotentialTotalSizeInCache)
```

AST · строки 1779–1787

```
1780 Инициализирует — : SoundWave(InSoundWave) , ResourceSize(InResourceSize) , SoundGroupName(InSoundGroupName) , Duration(InDuration) , LoadingType(InLoadingType) , MaxUnevictableSizeInCache(InMaxUnevictableSizeInCache) , PotentialTotalSizeInCache(InPotentialTotalSizeInCache)
1787 Пустое тело функции.
```

<a id="sym-1317490"></a>

## FAudioDevice::HandleAudioMemoryInfo::FSoundWaveGroupInfo::FSoundWaveGroupInfo

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1797 · function

```
FAudioDevice::HandleAudioMemoryInfo::FSoundWaveGroupInfo::FSoundWaveGroupInfo()
```

AST · строки 1797–1800

```
1798 Инициализирует — : ResourceSize() , CompressedResourceSize()
1800 Пустое тело функции.
```

<a id="sym-1317491"></a>

## FAudioDevice::HandleAudioMemoryInfo::FCompareSoundWave::operator ()

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 1806 · function

```
bool FAudioDevice::HandleAudioMemoryInfo::FCompareSoundWave::operator ()(const FSoundWaveInfo & A,const FSoundWaveInfo & B) const
```

AST · строки 1806–1809

```
1808 Возвращает A.SoundWave->GetPathName() < B.SoundWave->GetPathName()
```

<a id="sym-1317492"></a>

## FAudioDevice::HandleResetAllDynamicSoundVolumesCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2047 · function

```
bool FAudioDevice::HandleResetAllDynamicSoundVolumesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2047–2054

```
2049 Если (FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager())
2051   Вызывает DeviceManager->ResetAllDynamicSoundVolumes()
2053 Возвращает true
```

<a id="sym-1317493"></a>

## FAudioDevice::HandleResetDynamicSoundVolumeCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2056 · function

```
bool FAudioDevice::HandleResetDynamicSoundVolumeCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2056–2084

```
2058 Если (FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager())
2060   Объявляет — FName SoundName;
2061   Если (!FParse::Value(Cmd, TEXT("Name="), SoundName))
2063     Возвращает false
2067   Объявляет — FString SoundTypeStr;
2068   Объявляет — ESoundType SoundType = ESoundType::Cue;
2069   Если (FParse::Value(Cmd, TEXT("Type="), SoundTypeStr))
2071     Если (SoundTypeStr == TEXT("Wave"))
2073       Записывает в SoundType значение ESoundType::Wave
2075     Иначе
2075       Если (SoundTypeStr == TEXT("Class"))
2077         Записывает в SoundType значение ESoundType::Class
2081   Вызывает DeviceManager->ResetDynamicSoundVolume(SoundType, SoundName)
2083 Возвращает true
```

<a id="sym-1317494"></a>

## FAudioDevice::HandleGetDynamicSoundVolumeCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2086 · function

```
bool FAudioDevice::HandleGetDynamicSoundVolumeCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2086–2143

```
2088 Если (!GEngine)
2090   Возвращает false
2093 Если (const FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager())
2095   Объявляет — FName SoundName;
2096   Если (!FParse::Value(Cmd, TEXT("Name="), SoundName))
2098     Возвращает false
2102   Объявляет — FString SoundTypeStr;
2103   Объявляет — ESoundType SoundType = ESoundType::Cue;
2104   Если (FParse::Value(Cmd, TEXT("Type="), SoundTypeStr))
2106     Если (SoundTypeStr == TEXT("Wave"))
2108       Записывает в SoundType значение ESoundType::Wave
2110     Иначе
2110       Если (SoundTypeStr == TEXT("Class"))
2112         Записывает в SoundType значение ESoundType::Class
2116   Если (!IsInAudioThread())
2118     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.GetDynamicSoundVolume"), STAT_AudioGetDynamicSoundVolume, STATGROUP_AudioThreadCommands)
2120     Объявляет — const ESoundType InSoundType = SoundType;
2121     Объявляет — const FName InSoundName = SoundName;
2122     Вызывает FAudioThread::RunCommandOnAudioThread([InSoundType, InSoundName]() { if (!GEngine) { return; } if (const FAudioDeviceManager* InDeviceManager = GEngine->GetAudioDeviceManager()) { const float Volume = InDeviceManager->GetDynamicSoundVolume(InSoundType, InSoundName); UE_LOGF(LogAudio, Display, "'%ls' Dynamic Volume: %.4f", *InSoundName.GetPlainNameString(), Volume); } }, GET_STATID(STAT_AudioGetDynamicSoundVolume))
2135   Иначе
2137     Объявляет — const float Volume = DeviceManager->GetDynamicSoundVolume(SoundType, SoundName);
2138     Объявляет — FString Msg = FString::Printf(TEXT("'%s' Dynamic Volume: %.4f"), *SoundName.GetPlainNameString(), Volume);
2139     Вызывает Ar.Logf(TEXT("%s"), *Msg)
2142 Возвращает true
```

<a id="sym-1317495"></a>

## FAudioDevice::HandleGetDynamicSoundVolumeCommand::__anon194c98ba0702

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2123 · function

```
FAudioDevice::HandleGetDynamicSoundVolumeCommand::__anon194c98ba0702()
```

Лямбда AST · строки 2123–2133

```
2122 Захват лямбды — [InSoundType, InSoundName]
2124 Если (!GEngine)
2126   Завершает вызов без значения
2128 Если (const FAudioDeviceManager* InDeviceManager = GEngine->GetAudioDeviceManager())
2130   Объявляет — const float Volume = InDeviceManager->GetDynamicSoundVolume(InSoundType, InSoundName);
2131   Вызывает UE_LOGF(LogAudio, Display, "'%ls' Dynamic Volume: %.4f", *InSoundName.GetPlainNameString(), Volume)
```

<a id="sym-1317496"></a>

## FAudioDevice::HandleSetDynamicSoundCommand

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2145 · function

```
bool FAudioDevice::HandleSetDynamicSoundCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2145–2179

```
2147 Если (FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager())
2149   Объявляет — FName SoundName;
2150   Если (!FParse::Value(Cmd, TEXT("Name="), SoundName))
2152     Возвращает false
2156   Объявляет — FString SoundTypeStr;
2157   Объявляет — ESoundType SoundType = ESoundType::Cue;
2158   Если (FParse::Value(Cmd, TEXT("Type="), SoundTypeStr))
2160     Если (SoundTypeStr == TEXT("Wave"))
2162       Записывает в SoundType значение ESoundType::Wave
2164     Иначе
2164       Если (SoundTypeStr == TEXT("Class"))
2166         Записывает в SoundType значение ESoundType::Class
2170   Объявляет — float Volume;
2171   Если (!FParse::Value(Cmd, TEXT("Vol="), Volume))
2173     Возвращает false
2176   Вызывает DeviceManager->SetDynamicSoundVolume(SoundType, SoundName, Volume)
2178 Возвращает true
```

<a id="sym-1317497"></a>

## FAudioDevice::OnTraceStarted

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2183 · function

```
void FAudioDevice::OnTraceStarted(FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

AST · строки 2183–2199

```
2185 Перебор — for (const FActiveSound* ActiveSound : ActiveSounds)
2187   Если (ActiveSound == nullptr)
2189     Переходит к следующей итерации — continue;
2192   Вызывает SendSoundIsAlivePingTraceMessage(*ActiveSound)
2195 Перебор — for (auto& [ActiveSound, VirtualLoop] : VirtualLoops)
2197   Вызывает VirtualLoop.OnTraceStarted()
```

<a id="sym-1317498"></a>

## FAudioDevice::IsHRTFEnabledForAll

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2202 · function

```
bool FAudioDevice::IsHRTFEnabledForAll() const
```

AST · строки 2202–2211

```
2204 Если (IsInAudioThread())
2206   Возвращает (bHRTFEnabledForAll || EnableBinauralAudioForAllSpatialSoundsCVar == 1) && IsSpatializationPluginEnabled()
2209 Вызывает check(IsInGameThread())
2210 Возвращает (bHRTFEnabledForAll_OnGameThread || EnableBinauralAudioForAllSpatialSoundsCVar == 1) && IsSpatializationPluginEnabled()
```

<a id="sym-1317499"></a>

## FAudioDevice::IsHRTFDisabled

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2213 · function

```
bool FAudioDevice::IsHRTFDisabled() const
```

AST · строки 2213–2222

```
2215 Если (IsInAudioThread())
2217   Возвращает (bHRTFDisabled || DisableBinauralSpatializationCVar == 1)
2220 Вызывает check(IsInGameThread())
2221 Возвращает (bHRTFDisabled_OnGameThread || DisableBinauralSpatializationCVar == 1)
```

<a id="sym-1317500"></a>

## FAudioDevice::SetMixDebugState

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2224 · function

```
void FAudioDevice::SetMixDebugState(EDebugState InDebugState)
```

AST · строки 2224–2241

```
2226 Если (!IsInAudioThread())
2228   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetMixDebugState"), STAT_AudioSetMixDebugState, STATGROUP_AudioThreadCommands)
2230   Объявляет — FAudioDevice* AudioDevice = this;
2231   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, InDebugState]() { AudioDevice->SetMixDebugState(InDebugState); }, GET_STATID(STAT_AudioSetMixDebugState))
2237   Завершает вызов без значения
2240 Записывает в DebugState значение InDebugState
```

<a id="sym-1317501"></a>

## FAudioDevice::SetMixDebugState::__anon194c98ba0802

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2232 · function

```
FAudioDevice::SetMixDebugState::__anon194c98ba0802()
```

Лямбда AST · строки 2232–2235

```
2231 Захват лямбды — [AudioDevice, InDebugState]
2233 Вызывает AudioDevice->SetMixDebugState(InDebugState)
```

<a id="sym-1317502"></a>

## FAudioDevice::Exec

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2244 · function

```
bool FAudioDevice::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2244–2398

```
2246 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2247   Объявляет — auto ParseAudioExecCmd = [](const TCHAR** InCmd, const TCHAR* InMatch) { if (FParse::Command(InCmd, InMatch)) { UE_LOGF(LogAudio, Warning, "The Exec command '%ls' is deprecated. Use 'au.Debug.%ls' instead", InMatch, InMatch); return true; } const FString InMatchFull = FString::Printf(TEXT("au.Debug.%s"), InMatch); return FParse::Command(InCmd, *InMatchFull); };
2259   Если (ParseAudioExecCmd(&Cmd, TEXT("DumpSoundInfo")))
2261     Возвращает HandleDumpSoundInfoCommand(Cmd, Ar)
2263   Иначе
2263     Если (ParseAudioExecCmd(&Cmd, TEXT("ListWaves")))
2265       Возвращает HandleListWavesCommand(Cmd, Ar)
2267     Иначе
2267       Если (ParseAudioExecCmd(&Cmd, TEXT("ListSoundClasses")))
2269         Возвращает HandleListSoundClassesCommand(Cmd, Ar)
2271       Иначе
2271         Если (ParseAudioExecCmd(&Cmd, TEXT("ShowSoundClassHierarchy")))
2273           Возвращает HandleShowSoundClassHierarchyCommand(Cmd, Ar)
2275         Иначе
2275           Если (ParseAudioExecCmd(&Cmd, TEXT("ListSoundClassVolumes")))
2277             Возвращает HandleListSoundClassVolumesCommand(Cmd, Ar)
2279           Иначе
2279             Если (ParseAudioExecCmd(&Cmd, TEXT("ListAudioComponents")))
2281               Возвращает HandleListAudioComponentsCommand(Cmd, Ar)
2283             Иначе
2283               Если (ParseAudioExecCmd(&Cmd, TEXT("ListSoundDurations")))
2285                 Возвращает HandleListSoundDurationsCommand(Cmd, Ar)
2287               Иначе
2287                 Если (ParseAudioExecCmd(&Cmd, TEXT("SetBaseSoundMix")))
2289                   Возвращает HandleSetBaseSoundMixCommand(Cmd, Ar)
2291                 Иначе
2291                   Если (ParseAudioExecCmd(&Cmd, TEXT("IsolateDryAudio")))
2293                     Возвращает HandleIsolateDryAudioCommand(Cmd, Ar)
2295                   Иначе
2295                     Если (ParseAudioExecCmd(&Cmd, TEXT("IsolateReverb")))
2297                       Возвращает HandleIsolateReverbCommand(Cmd, Ar)
2299                     Иначе
2299                       Если (ParseAudioExecCmd(&Cmd, TEXT("TestLPF")))
2301                         Возвращает HandleTestLPFCommand(Cmd, Ar)
2303                       Иначе
2303                         Если (ParseAudioExecCmd(&Cmd, TEXT("TestLFEBleed")))
2305                           Возвращает HandleTestLPFCommand(Cmd, Ar)
2307                         Иначе
2307                           Если (ParseAudioExecCmd(&Cmd, TEXT("DisableLPF")))
2309                             Возвращает HandleDisableLPFCommand(Cmd, Ar)
2311                           Иначе
2311                             Если (ParseAudioExecCmd(&Cmd, TEXT("DisableHPF")))
2313                               Возвращает HandleDisableHPFCommand(Cmd, Ar)
2315                             Иначе
2315                               Если (ParseAudioExecCmd(&Cmd, TEXT("DisableRadio")))
2317                                 Возвращает HandleDisableRadioCommand(Cmd, Ar)
2319                               Иначе
2319                                 Если (ParseAudioExecCmd(&Cmd, TEXT("EnableRadio")))
2321                                   Возвращает HandleEnableRadioCommand(Cmd, Ar)
2323                                 Иначе
2323                                   Если (ParseAudioExecCmd(&Cmd, TEXT("ResetSoundState")))
2325                                     Возвращает HandleResetSoundStateCommand(Cmd, Ar)
2327                                   Иначе
2327                                     Если (ParseAudioExecCmd(&Cmd, TEXT("ToggleSpatExt")))
2329                                       Возвращает HandleToggleSpatializationExtensionCommand(Cmd, Ar)
2331                                     Иначе
2331                                       Если (ParseAudioExecCmd(&Cmd, TEXT("ToggleHRTFForAll")))
2333                                         Возвращает HandleEnableHRTFForAllCommand(Cmd, Ar)
2335                                       Иначе
2335                                         Если (ParseAudioExecCmd(&Cmd, TEXT("SoloAudio")))
2337                                           Возвращает HandleSoloCommand(Cmd, Ar)
2339                                         Иначе
2339                                           Если (ParseAudioExecCmd(&Cmd, TEXT("ClearSoloAudio")))
2341                                             Возвращает HandleClearSoloCommand(Cmd, Ar)
2343                                           Иначе
2343                                             Если (ParseAudioExecCmd(&Cmd, TEXT("PlayAllPIEAudio")))
2345                                               Возвращает HandlePlayAllPIEAudioCommand(Cmd, Ar)
2347                                             Иначе
2347                                               Если (ParseAudioExecCmd(&Cmd, TEXT("Audio3dVisualize")))
2349                                                 Возвращает HandleAudio3dVisualizeCommand(Cmd, Ar)
2351                                               Иначе
2351                                                 Если (ParseAudioExecCmd(&Cmd, TEXT("AudioSoloSoundClass")))
2353                                                   Возвращает HandleAudioSoloSoundClass(Cmd, Ar)
2355                                                 Иначе
2355                                                   Если (ParseAudioExecCmd(&Cmd, TEXT("AudioSoloSoundWave")))
2357                                                     Возвращает HandleAudioSoloSoundWave(Cmd, Ar)
2359                                                   Иначе
2359                                                     Если (ParseAudioExecCmd(&Cmd, TEXT("AudioSoloSoundCue")))
2361                                                       Возвращает HandleAudioSoloSoundCue(Cmd, Ar)
2363                                                     Иначе
2363                                                       Если (ParseAudioExecCmd(&Cmd, TEXT("AudioMemReport")))
2365                                                         Возвращает HandleAudioMemoryInfo(Cmd, Ar)
2367                                                       Иначе
2367                                                         Если (ParseAudioExecCmd(&Cmd, TEXT("AudioMixerDebugSound")))
2369                                                           Возвращает HandleAudioMixerDebugSound(Cmd, Ar)
2371                                                         Иначе
2371                                                           Если (ParseAudioExecCmd(&Cmd, TEXT("AudioDebugSound")))
2373                                                             Возвращает HandleAudioDebugSound(Cmd, Ar)
2375                                                           Иначе
2375                                                             Если (ParseAudioExecCmd(&Cmd, TEXT("SoundClassFixup")))
2377                                                               Возвращает HandleSoundClassFixup(Cmd, Ar)
2379                                                             Иначе
2379                                                               Если (ParseAudioExecCmd(&Cmd, TEXT("AudioResetDynamicSoundVolume")))
2381                                                                 Возвращает HandleResetDynamicSoundVolumeCommand(Cmd, Ar)
2383                                                               Иначе
2383                                                                 Если (ParseAudioExecCmd(&Cmd, TEXT("AudioResetAllDynamicSoundVolumes")))
2385                                                                   Возвращает HandleResetAllDynamicSoundVolumesCommand(Cmd, Ar)
2387                                                                 Иначе
2387                                                                   Если (ParseAudioExecCmd(&Cmd, TEXT("AudioGetDynamicSoundVolume")))
2389                                                                     Возвращает HandleGetDynamicSoundVolumeCommand(Cmd, Ar)
2391                                                                   Иначе
2391                                                                     Если (ParseAudioExecCmd(&Cmd, TEXT("AudioSetDynamicSoundVolume")))
2393                                                                       Возвращает HandleSetDynamicSoundCommand(Cmd, Ar)
2397 Возвращает false
```

<a id="sym-1317503"></a>

## FAudioDevice::Exec::__anon194c98ba0902

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2248 · function

```
FAudioDevice::Exec::__anon194c98ba0902(const TCHAR** InCmd, const TCHAR* InMatch)
```

Лямбда AST · строки 2248–2257

```
2247 Захват лямбды — []
2249 Если (FParse::Command(InCmd, InMatch))
2251   Вызывает UE_LOGF(LogAudio, Warning, "The Exec command '%ls' is deprecated. Use 'au.Debug.%ls' instead", InMatch, InMatch)
2252   Возвращает true
2255 Объявляет — const FString InMatchFull = FString::Printf(TEXT("au.Debug.%s"), InMatch);
2256 Возвращает FParse::Command(InCmd, *InMatchFull)
```

<a id="sym-1317504"></a>

## FAudioDevice::InitSoundClasses

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2401 · function

```
void FAudioDevice::InitSoundClasses()
```

AST · строки 2401–2418

```
2404 Цикл — for (TObjectIterator<USoundClass> It; It; ++It)
2406   Объявляет — USoundClass* SoundClass = *It;
2407   Вызывает SoundClasses.Add(SoundClass, SoundClass->Properties)
2410   Объявляет — FSoundClassDynamicProperties DynamicProperty;
2411   Вызывает DynamicProperty.AttenuationScaleParam.Set(SoundClass->Properties.AttenuationDistanceScale, 0.0f)
2413   Вызывает DynamicSoundClassProperties.Add(SoundClass, DynamicProperty)
2417 Вызывает ParseSoundClasses(0.0f)
```

<a id="sym-1317505"></a>

## FAudioDevice::InitSoundSources

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2420 · function

```
void FAudioDevice::InitSoundSources()
```

AST · строки 2420–2435

```
2422 Если (Sources.Num() == 0)
2425   Объявляет — const int32 SourceMax = GetMaxSources();
2426   Цикл — for (int32 SourceIndex = 0; SourceIndex < SourceMax; SourceIndex++)
2428     Объявляет — FSoundSource* Source = CreateSoundSource();
2429     Вызывает Source->InitializeSourceEffects(SourceIndex)
2431     Вызывает Sources.Add(Source)
2432     Вызывает FreeSources.Add(Source)
```

<a id="sym-1317506"></a>

## FAudioDevice::InitializeSubsystemCollection

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2437 · function

```
void FAudioDevice::InitializeSubsystemCollection()
```

AST · строки 2437–2446

```
2439 Вызывает UE_LOGF(LogAudio, Log, "Initializing audio subsystem collection for audio device with id %d", DeviceID)
2441 Вызывает SubsystemCollectionRoot.Reset(NewObject<UAudioSubsystemCollectionRoot>(GetTransientPackage()))
2442 Вызывает check(SubsystemCollectionRoot.IsValid())
2444 Вызывает SubsystemCollectionRoot->SetAudioDeviceID(DeviceID)
2445 Вызывает SubsystemCollection.Initialize(SubsystemCollectionRoot.Get())
```

<a id="sym-1317507"></a>

## FAudioDevice::SetDefaultBaseSoundMix

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2448 · function

```
void FAudioDevice::SetDefaultBaseSoundMix(USoundMix * SoundMix)
```

AST · строки 2448–2475

```
2450 Если (IsInGameThread() && SoundMix == nullptr)
2452   Объявляет — const FSoftObjectPath DefaultBaseSoundMixName = GetDefault<UAudioSettings>()->DefaultBaseSoundMix;
2453   Если (DefaultBaseSoundMixName.IsValid())
2455     Записывает в SoundMix значение LoadObject<USoundMix>(nullptr, *DefaultBaseSoundMixName.ToString())
2459 Если (!IsInAudioThread())
2461   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetDefaultBaseSoundMix"), STAT_AudioSetDefaultBaseSoundMix, STATGROUP_AudioThreadCommands)
2463   Объявляет — FAudioDevice* AudioDevice = this;
2464   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, SoundMix]() { AudioDevice->SetDefaultBaseSoundMix(SoundMix); }, GET_STATID(STAT_AudioSetDefaultBaseSoundMix))
2470   Завершает вызов без значения
2473 Записывает в DefaultBaseSoundMix значение SoundMix
2474 Вызывает SetBaseSoundMix(SoundMix)
```

<a id="sym-1317508"></a>

## FAudioDevice::SetDefaultBaseSoundMix::__anon194c98ba0a02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2465 · function

```
FAudioDevice::SetDefaultBaseSoundMix::__anon194c98ba0a02()
```

Лямбда AST · строки 2465–2468

```
2464 Захват лямбды — [AudioDevice, SoundMix]
2466 Вызывает AudioDevice->SetDefaultBaseSoundMix(SoundMix)
```

<a id="sym-1317509"></a>

## FAudioDevice::RemoveSoundMix

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2477 · function

```
void FAudioDevice::RemoveSoundMix(USoundMix * SoundMix)
```

AST · строки 2477–2497

```
2479 Вызывает check(IsInAudioThread())
2481 Если (SoundMix)
2484   Если (SoundMix == DefaultBaseSoundMix)
2486     Записывает в DefaultBaseSoundMix значение nullptr
2489   Вызывает ClearSoundMix(SoundMix)
2492   Если (BaseSoundMix == nullptr)
2494     Вызывает SetBaseSoundMix(DefaultBaseSoundMix)
```

<a id="sym-1317510"></a>

## FAudioDevice::RecurseIntoSoundClasses

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2499 · function

```
void FAudioDevice::RecurseIntoSoundClasses(USoundClass * CurrentClass,FSoundClassProperties & ParentProperties)
```

AST · строки 2499–2529

```
2502 Перебор — for (USoundClass* ChildClass : CurrentClass->ChildClasses)
2505   Объявляет — FSoundClassProperties* Properties = SoundClasses.Find(ChildClass);
2508   Если (ChildClass)
2510     Если (Properties)
2512       Обновляет Properties->Volume операцией *= с ParentProperties.Volume
2513       Обновляет Properties->Pitch операцией *= с ParentProperties.Pitch
2514       Обновляет Properties->bIsUISound операцией |= с ParentProperties.bIsUISound
2515       Обновляет Properties->bIsMusic операцией |= с ParentProperties.bIsMusic
2521       Вызывает RecurseIntoSoundClasses(ChildClass, *Properties)
2523     Иначе
2525       Вызывает UE_LOGF(LogAudio, Warning, "Couldn't find child class properties - sound class functionality will not work correctly! CurrentClass: %ls ChildClass: %ls", *CurrentClass->GetFullName(), *ChildClass->GetFullName())
```

<a id="sym-1317511"></a>

## FAudioDevice::UpdateHighestPriorityReverb

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2531 · function

```
void FAudioDevice::UpdateHighestPriorityReverb()
```

AST · строки 2531–2565

```
2533 Вызывает check(IsInGameThread())
2535 Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.UpdateHighestPriorityReverb"), STAT_AudioUpdateHighestPriorityReverb, STATGROUP_AudioThreadCommands)
2537 Объявляет — FAudioDevice* AudioDevice = this;
2539 Если (ActivatedReverbs.Num() > 0)
2541   Вызывает ActivatedReverbs.ValueSort([](const FActivatedReverb& A, const FActivatedReverb& B) { return A.Priority > B.Priority; })
2544   Записывает в PendingActivatedReverb значение MakeShared<FActivatedReverb>(ActivatedReverbs.CreateConstIterator().Value())
2545   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, NewActivatedReverbWeakPtr = TWeakPtr<FActivatedReverb>(PendingActivatedReverb)]() { if (TSharedPtr<FActivatedReverb> NewActivatedReverb = NewActivatedReverbWeakPtr.Pin()) { FScopeLock AudioThreadReferenceLock(&AudioDevice->AudioThreadReferenceCritSec); AudioDevice->bHasActivatedReverb = true; AudioDevice->HighestPriorityActivatedReverb_AudioThread = *NewActivatedReverb; } }, GET_STATID(STAT_AudioUpdateHighestPriorityReverb))
2555 Иначе
2557   Вызывает PendingActivatedReverb.Reset()
2558   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice]() { FScopeLock AudioThreadReferenceLock(&AudioDevice->AudioThreadReferenceCritSec); AudioDevice->bHasActivatedReverb = false; AudioDevice->HighestPriorityActivatedReverb_AudioThread = FActivatedReverb(); }, GET_STATID(STAT_AudioUpdateHighestPriorityReverb))
```

<a id="sym-1317512"></a>

## FAudioDevice::UpdateHighestPriorityReverb::__anon194c98ba0b02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2541 · function

```
FAudioDevice::UpdateHighestPriorityReverb::__anon194c98ba0b02(const FActivatedReverb& A, const FActivatedReverb& B)
```

Лямбда AST · строки 2541–2541

```
2541 Захват лямбды — []
2541 Возвращает A.Priority > B.Priority
```

<a id="sym-1317513"></a>

## FAudioDevice::UpdateHighestPriorityReverb::__anon194c98ba0c02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2546 · function

```
FAudioDevice::UpdateHighestPriorityReverb::__anon194c98ba0c02()
```

Лямбда AST · строки 2546–2553

```
2545 Захват лямбды — [AudioDevice, NewActivatedReverbWeakPtr = TWeakPtr<FActivatedReverb>(PendingActivatedReverb)]
2547 Если (TSharedPtr<FActivatedReverb> NewActivatedReverb = NewActivatedReverbWeakPtr.Pin())
2549   Объявляет — FScopeLock AudioThreadReferenceLock(&AudioDevice->AudioThreadReferenceCritSec);
2550   Записывает в AudioDevice->bHasActivatedReverb значение true
2551   Записывает в AudioDevice->HighestPriorityActivatedReverb_AudioThread значение *NewActivatedReverb
```

<a id="sym-1317514"></a>

## FAudioDevice::UpdateHighestPriorityReverb::__anon194c98ba0d02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2559 · function

```
FAudioDevice::UpdateHighestPriorityReverb::__anon194c98ba0d02()
```

Лямбда AST · строки 2559–2563

```
2558 Захват лямбды — [AudioDevice]
2560 Объявляет — FScopeLock AudioThreadReferenceLock(&AudioDevice->AudioThreadReferenceCritSec);
2561 Записывает в AudioDevice->bHasActivatedReverb значение false
2562 Записывает в AudioDevice->HighestPriorityActivatedReverb_AudioThread значение FActivatedReverb()
```

<a id="sym-1317515"></a>

## FAudioDevice::ParseSoundClasses

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2567 · function

```
void FAudioDevice::ParseSoundClasses(float InDeltaTime)
```

AST · строки 2567–2602

```
2569 Объявляет — TArray<USoundClass*> RootSoundClasses;
2572 Цикл — for (TMap<USoundClass*, FSoundClassProperties>::TIterator It(SoundClasses); It; ++It)
2574   Объявляет — USoundClass* SoundClass = It.Key();
2575   Если (SoundClass)
2577     Если (FSoundClassDynamicProperties* DynamicProperties = DynamicSoundClassProperties.Find(SoundClass))
2579       Вызывает DynamicProperties->AttenuationScaleParam.Update(InDeltaTime)
2583     Записывает в It.Value() значение SoundClass->Properties
2584     Если (SoundClass->ParentClass == NULL)
2586       Вызывает RootSoundClasses.Add(SoundClass)
2591 Цикл — for (int32 RootIndex = 0; RootIndex < RootSoundClasses.Num(); ++RootIndex)
2593   Объявляет — USoundClass* RootSoundClass = RootSoundClasses[RootIndex];
2595   Объявляет — FSoundClassProperties* RootSoundClassProperties = SoundClasses.Find(RootSoundClass);
2596   Если (RootSoundClass && RootSoundClassProperties)
2599     Вызывает RecurseIntoSoundClasses(RootSoundClass, *RootSoundClassProperties)
```

<a id="sym-1317516"></a>

## FAudioDevice::RecursiveApplyAdjuster

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2604 · function

```
void FAudioDevice::RecursiveApplyAdjuster(const FSoundClassAdjuster & InAdjuster,USoundClass * InSoundClass)
```

AST · строки 2604–2635

```
2608 Объявляет — FSoundClassProperties* Properties = SoundClasses.Find(InSoundClass);
2609 Если (InSoundClass && Properties)
2612   Обновляет Properties->Volume операцией *= с InAdjuster.VolumeAdjuster
2613   Обновляет Properties->Pitch операцией *= с InAdjuster.PitchAdjuster
2614   Обновляет Properties->VoiceCenterChannelVolume операцией *= с InAdjuster.VoiceCenterChannelVolumeAdjuster
2617   Если (InAdjuster.LowPassFilterFrequency < Properties->LowPassFilterFrequency)
2619     Записывает в Properties->LowPassFilterFrequency значение InAdjuster.LowPassFilterFrequency
2623   Цикл — for (int32 ChildIdx = 0; ChildIdx < InSoundClass->ChildClasses.Num(); ++ChildIdx)
2625     Если (InSoundClass->ChildClasses[ ChildIdx ])
2627       Вызывает RecursiveApplyAdjuster(InAdjuster, InSoundClass->ChildClasses[ ChildIdx ])
2631 Иначе
2633   Вызывает UE_LOGF(LogAudio, Display, "RecursiveApplyAdjuster failed, likely because we are clearing the level.")
```

<a id="sym-1317517"></a>

## FAudioDevice::UpdateConcurrency

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2637 · function

```
void FAudioDevice::UpdateConcurrency(TArray<FWaveInstance * > & WaveInstances,TArray<FActiveSound * > & ActiveSoundsCopy)
```

AST · строки 2637–2690

```
2641 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioEvaluateConcurrency)
2642 Вызывает ConcurrencyManager.UpdateSoundsToCull()
2643 Вызывает ConcurrencyManager.UpdateVolumeScaleGenerations()
2646 Цикл — for (int32 i = ActiveSoundsCopy.Num() - 1; i >= 0; --i)
2648   Если (FActiveSound* ActiveSound = ActiveSoundsCopy[i])
2650     Если (!ActiveSound->bShouldStopDueToMaxConcurrency)
2652       Переходит к следующей итерации — continue;
2655     Если (ActiveSound->FadeOut == FActiveSound::EFadeOut::Concurrency)
2657       Переходит к следующей итерации — continue;
2660     Если (IsPendingStop(ActiveSound))
2662       Переходит к следующей итерации — continue;
2665     Вызывает ConcurrencyManager.StopDueToVoiceStealing(*ActiveSound)
2672 Цикл — for (int32 i = WaveInstances.Num() - 1; i >= 0; --i)
2674   Если (WaveInstances[i]->ShouldStopDueToMaxConcurrency())
2676     Вызывает WaveInstances.RemoveAtSwap(i, EAllowShrinking::No)
2683 Цикл — for (int32 i = 0; i < ActiveSoundsCopy.Num(); ++i)
2685   Если (FActiveSound* ActiveSound = ActiveSoundsCopy[i])
2687     Вызывает ActiveSound->UpdateConcurrencyVolumeScalars(GetGameDeltaTime())
```

<a id="sym-1317518"></a>

## FAudioDevice::ApplySoundMix

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2692 · function

```
bool FAudioDevice::ApplySoundMix(USoundMix * NewMix,FSoundMixState * SoundMixState)
```

AST · строки 2692–2719

```
2694 Если (NewMix && SoundMixState)
2696   Вызывает UE_LOGF(LogAudio, Log, "FAudioDevice::ApplySoundMix(): %ls", *NewMix->GetName())
2698   Записывает в SoundMixState->StartTime значение GetAudioClock()
2699   Записывает в SoundMixState->FadeInStartTime значение SoundMixState->StartTime + NewMix->InitialDelay
2700   Записывает в SoundMixState->FadeInEndTime значение SoundMixState->FadeInStartTime + NewMix->FadeInTime
2701   Записывает в SoundMixState->FadeOutStartTime значение -1.0
2702   Записывает в SoundMixState->EndTime значение -1.0
2703   Если (NewMix->Duration >= 0.0f)
2705     Записывает в SoundMixState->FadeOutStartTime значение SoundMixState->FadeInEndTime + NewMix->Duration
2706     Записывает в SoundMixState->EndTime значение SoundMixState->FadeOutStartTime + NewMix->FadeOutTime
2708   Записывает в SoundMixState->InterpValue значение 0.0f
2711   Объявляет — const float InitDeltaTime = 0.0f;
2713   Вызывает ApplyClassAdjusters(NewMix, SoundMixState->InterpValue, InitDeltaTime)
2715   Возвращает (true)
2718 Возвращает (false)
```

<a id="sym-1317519"></a>

## FAudioDevice::UpdateSoundMix

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2721 · function

```
void FAudioDevice::UpdateSoundMix(USoundMix * SoundMix,FSoundMixState * SoundMixState)
```

AST · строки 2721–2773

```
2724 Если (SoundMixState->FadeOutStartTime >= 0.f)
2726   Записывает в SoundMixState->StartTime значение GetAudioClock()
2730   Если (SoundMixState->CurrentState != ESoundMixState::Inactive)
2732     Записывает в SoundMixState->FadeOutStartTime значение -1.0
2733     Записывает в SoundMixState->EndTime значение -1.0
2735     Если (SoundMix->Duration >= 0.0f)
2737       Если (SoundMixState->CurrentState == ESoundMixState::FadingIn || SoundMixState->CurrentState == ESoundMixState::Active)
2739         Записывает в SoundMixState->FadeOutStartTime значение SoundMixState->StartTime + SoundMix->FadeInTime + SoundMix->Duration
2740         Записывает в SoundMixState->EndTime значение SoundMixState->FadeOutStartTime + SoundMix->FadeOutTime
2743       Иначе
2743         Если (SoundMixState->CurrentState == ESoundMixState::FadingOut || SoundMixState->CurrentState == ESoundMixState::AwaitingRemoval)
2746           Записывает в SoundMixState->CurrentState значение ESoundMixState::FadingIn
2748           Записывает в SoundMixState->InterpValue значение 0.0f
2750           Записывает в SoundMixState->FadeInStartTime значение GetAudioClock() - SoundMixState->InterpValue * SoundMix->FadeInTime
2751           Записывает в SoundMixState->StartTime значение SoundMixState->FadeInStartTime
2753           Записывает в SoundMixState->FadeOutStartTime значение GetAudioClock() + SoundMix->FadeInTime + SoundMix->Duration
2754           Записывает в SoundMixState->EndTime значение SoundMixState->FadeOutStartTime + SoundMix->FadeOutTime
2757     Иначе
2757       Если (SoundMixState->CurrentState == ESoundMixState::FadingOut || SoundMixState->CurrentState == ESoundMixState::AwaitingRemoval)
2760         Записывает в SoundMixState->StartTime значение GetAudioClock()
2763         Объявляет — float TargetInterpValue = 1.0f - SoundMixState->InterpValue;
2766         Записывает в SoundMixState->FadeInStartTime значение SoundMixState->StartTime - TargetInterpValue * SoundMix->FadeInTime
2768         Записывает в SoundMixState->CurrentState значение ESoundMixState::FadingIn
2769         Записывает в SoundMixState->FadeInEndTime значение SoundMixState->FadeInStartTime + SoundMix->FadeInTime
```

<a id="sym-1317520"></a>

## FAudioDevice::UpdatePassiveSoundMixModifiers

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2775 · function

```
void FAudioDevice::UpdatePassiveSoundMixModifiers(TArray<FWaveInstance * > & WaveInstances,int32 FirstActiveIndex)
```

AST · строки 2775–2830

```
2777 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioDevice_UpdatePassiveSoundMixModifiers)
2779 Объявляет — TArray<USoundMix*> CurrPassiveSoundMixModifiers;
2782 Цикл — for (int32 WaveIndex = FirstActiveIndex; WaveIndex < WaveInstances.Num(); WaveIndex++)
2784   Объявляет — FWaveInstance* WaveInstance = WaveInstances[WaveIndex];
2785   Если (WaveInstance)
2787     Объявляет — USoundClass* SoundClass = WaveInstance->SoundClass;
2788     Если (SoundClass)
2790       Объявляет — const float WaveInstanceActualVolume = WaveInstance->GetVolumeWithDistanceAndOcclusionAttenuation() * WaveInstance->GetDynamicVolume();
2792       Перебор — for (const FPassiveSoundMixModifier& PassiveSoundMixModifier : SoundClass->PassiveSoundMixModifiers)
2794         Если (WaveInstanceActualVolume >= PassiveSoundMixModifier.MinVolumeThreshold && WaveInstanceActualVolume <= PassiveSoundMixModifier.MaxVolumeThreshold)
2797           Если (WaveInstance->ActiveSound->PlaybackTime == 0.0f && PassiveSoundMixModifier.SoundMix)
2799             Вызывает PushSoundMixModifier(PassiveSoundMixModifier.SoundMix, true, true)
2803           Вызывает CurrPassiveSoundMixModifiers.AddUnique(PassiveSoundMixModifier.SoundMix)
2811 Перебор — for (USoundMix* CurrPassiveSoundMixModifier : CurrPassiveSoundMixModifiers)
2813   Если (PrevPassiveSoundMixModifiers.Find(CurrPassiveSoundMixModifier) == INDEX_NONE)
2815     Вызывает PushSoundMixModifier(CurrPassiveSoundMixModifier, true)
2820 Цикл — for (int32 MixIdx = PrevPassiveSoundMixModifiers.Num() - 1; MixIdx >= 0; MixIdx--)
2822   Объявляет — USoundMix* PrevPassiveSoundMixModifier = PrevPassiveSoundMixModifiers[MixIdx];
2823   Если (CurrPassiveSoundMixModifiers.Find(PrevPassiveSoundMixModifier) == INDEX_NONE)
2825     Вызывает PopSoundMixModifier(PrevPassiveSoundMixModifier, true)
2829 Записывает в PrevPassiveSoundMixModifiers значение ObjectPtrWrap(CurrPassiveSoundMixModifiers)
```

<a id="sym-1317521"></a>

## FAudioDevice::TryClearingSoundMix

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2832 · function

```
bool FAudioDevice::TryClearingSoundMix(USoundMix * SoundMix,FSoundMixState * SoundMixState)
```

AST · строки 2832–2879

```
2834 Если (SoundMix && SoundMixState)
2838   Если (SoundMix->Duration < 0.0f && SoundMixState->ActiveRefCount == 0 && SoundMixState->PassiveRefCount == 0 && SoundMixState->IsBaseSoundMix == false)
2841     Если (SoundMix->FadeOutTime > 0.f)
2843       Если (SoundMixState->CurrentState == ESoundMixState::Inactive)
2846         Вызывает ClearSoundMix(SoundMix)
2848       Иначе
2848         Если (SoundMixState->CurrentState == ESoundMixState::FadingIn)
2851           Записывает в SoundMixState->FadeOutStartTime значение GetAudioClock() - ((1.0f - SoundMixState->InterpValue) * SoundMix->FadeOutTime)
2852           Записывает в SoundMixState->EndTime значение SoundMixState->FadeOutStartTime + SoundMix->FadeOutTime
2853           Записывает в SoundMixState->StartTime значение SoundMixState->FadeInStartTime = SoundMixState->FadeInEndTime = SoundMixState->FadeOutStartTime - 1.0
2855           Вызывает TryClearingEQSoundMix(SoundMix)
2857         Иначе
2857           Если (SoundMixState->CurrentState == ESoundMixState::Active)
2860             Записывает в SoundMixState->FadeOutStartTime значение GetAudioClock()
2861             Записывает в SoundMixState->EndTime значение SoundMixState->FadeOutStartTime + SoundMix->FadeOutTime
2863             Вызывает TryClearingEQSoundMix(SoundMix)
2865           Иначе
2870     Иначе
2872       Вызывает ClearSoundMix(SoundMix)
2874     Возвращает true
2878 Возвращает false
```

<a id="sym-1317522"></a>

## FAudioDevice::TryClearingEQSoundMix

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2881 · function

```
bool FAudioDevice::TryClearingEQSoundMix(USoundMix * SoundMix)
```

AST · строки 2881–2900

```
2883 Если (SoundMix && Effects && Effects->GetCurrentEQMix() == SoundMix)
2885   Объявляет — USoundMix* NextEQMix = FindNextHighestEQPrioritySoundMix(SoundMix);
2886   Если (NextEQMix)
2889     Вызывает Effects->SetMixSettings(NextEQMix, true)
2891   Иначе
2893     Вызывает Effects->ClearMixSettings()
2896   Возвращает true
2899 Возвращает false
```

<a id="sym-1317523"></a>

## FAudioDevice::FindNextHighestEQPrioritySoundMix

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2902 · function

```
USoundMix * FAudioDevice::FindNextHighestEQPrioritySoundMix(USoundMix * IgnoredSoundMix)
```

AST · строки 2902–2925

```
2905 Объявляет — USoundMix* NextEQMix = NULL;
2906 Объявляет — FSoundMixState* NextState = NULL;
2908 Цикл — for (decltype(SoundMixModifiers)::TIterator It(SoundMixModifiers); It; ++It)
2910   Если (It.Key() != IgnoredSoundMix && It.Value().CurrentState < ESoundMixState::FadingOut && (NextEQMix == NULL || (It.Key()->EQPriority > NextEQMix->EQPriority || (It.Key()->EQPriority == NextEQMix->EQPriority && It.Value().StartTime < NextState->StartTime) ) ) )
2919     Записывает в NextEQMix значение It.Key()
2920     Записывает в NextState значение &(It.Value())
2924 Возвращает NextEQMix
```

<a id="sym-1317524"></a>

## FAudioDevice::ClearSoundMix

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2927 · function

```
void FAudioDevice::ClearSoundMix(USoundMix * SoundMix)
```

AST · строки 2927–2952

```
2929 Если (SoundMix == nullptr)
2931   Завершает вызов без значения
2934 Если (SoundMix == BaseSoundMix)
2936   Записывает в BaseSoundMix значение nullptr
2938 Вызывает SoundMixModifiers.Remove(SoundMix)
2939 Вызывает PrevPassiveSoundMixModifiers.Remove(SoundMix)
2942 Объявляет — FSoundMixClassOverrideMap* SoundMixOverrideMap = SoundMixClassEffectOverrides.Find(SoundMix);
2943 Если (SoundMixOverrideMap)
2945   Перебор — for (TPair<USoundClass*, FSoundMixClassOverride>& Entry : *SoundMixOverrideMap)
2947     Записывает в Entry.Value.bOverrideApplied значение false
2951 Вызывает TryClearingEQSoundMix(SoundMix)
```

<a id="sym-1317525"></a>

## UpdateClassAdjustorOverrideEntry

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 2955 · function

```
void UpdateClassAdjustorOverrideEntry(FSoundClassAdjuster & ClassAdjustor,FSoundMixClassOverride & ClassAdjusterOverride,float DeltaTime)
```

AST · строки 2955–3013

```
2958 Если (ClassAdjusterOverride.bOverrideApplied)
2962   Если (ClassAdjusterOverride.bOverrideChanged)
2964     Вызывает ClassAdjusterOverride.PitchOverride.Set(ClassAdjusterOverride.SoundClassAdjustor.PitchAdjuster, ClassAdjusterOverride.FadeInTime)
2965     Вызывает ClassAdjusterOverride.VolumeOverride.Set(ClassAdjusterOverride.SoundClassAdjustor.VolumeAdjuster, ClassAdjusterOverride.FadeInTime)
2967   Иначе
2970     Вызывает ClassAdjusterOverride.PitchOverride.Update(DeltaTime)
2971     Вызывает ClassAdjusterOverride.VolumeOverride.Update(DeltaTime)
2974 Иначе
2979   Вызывает ClassAdjusterOverride.VolumeOverride.Set(ClassAdjustor.VolumeAdjuster, 0.0f)
2980   Вызывает ClassAdjusterOverride.VolumeOverride.Set(ClassAdjusterOverride.SoundClassAdjustor.VolumeAdjuster, ClassAdjusterOverride.FadeInTime)
2982   Вызывает ClassAdjusterOverride.PitchOverride.Set(ClassAdjustor.PitchAdjuster, 0.0f)
2983   Вызывает ClassAdjusterOverride.PitchOverride.Set(ClassAdjusterOverride.SoundClassAdjustor.PitchAdjuster, ClassAdjusterOverride.FadeInTime)
2986 Если (!ClassAdjustor.SoundClassObject)
2988   Записывает в ClassAdjustor.SoundClassObject значение ClassAdjusterOverride.SoundClassAdjustor.SoundClassObject
2991 Вызывает check(ClassAdjustor.SoundClassObject == ClassAdjusterOverride.SoundClassAdjustor.SoundClassObject)
2994 Записывает в ClassAdjustor.PitchAdjuster значение ClassAdjusterOverride.PitchOverride.GetValue()
2995 Записывает в ClassAdjustor.VolumeAdjuster значение ClassAdjusterOverride.VolumeOverride.GetValue()
2998 Записывает в ClassAdjustor.bApplyToChildren значение ClassAdjusterOverride.SoundClassAdjustor.bApplyToChildren
3001 Записывает в ClassAdjusterOverride.bOverrideApplied значение true
3002 Записывает в ClassAdjusterOverride.bOverrideChanged значение false
3005 Если (ClassAdjusterOverride.bIsClearing)
3008   Если (ClassAdjusterOverride.VolumeOverride.IsDone())
3010     Записывает в ClassAdjusterOverride.bIsCleared значение true
```

<a id="sym-1317526"></a>

## FAudioDevice::GetInterpolatedFrequency

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3015 · function

```
float FAudioDevice::GetInterpolatedFrequency(const float InFrequency,const float InterpValue) const
```

AST · строки 3015–3019

```
3017 Объявляет — const float NormFrequency = InterpolateAdjuster(Audio::GetLinearFrequencyClamped(InFrequency, FVector2D(0.0f, 1.0f), FVector2D(MIN_FILTER_FREQUENCY, MAX_FILTER_FREQUENCY)), InterpValue);
3018 Возвращает Audio::GetLogFrequencyClamped(NormFrequency, FVector2D(0.0f, 1.0f), FVector2D(MIN_FILTER_FREQUENCY, MAX_FILTER_FREQUENCY))
```

<a id="sym-1317527"></a>

## FAudioDevice::ApplyClassAdjusters

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3021 · function

```
void FAudioDevice::ApplyClassAdjusters(USoundMix * SoundMix,float InterpValue,float DeltaTime)
```

AST · строки 3021–3179

```
3023 Если (!SoundMix)
3025   Завершает вызов без значения
3028 Записывает в InterpValue значение FMath::Clamp(InterpValue, 0.0f, 1.0f)
3031 Объявляет — FSoundMixClassOverrideMap* SoundMixOverrideMap = SoundMixClassEffectOverrides.Find(SoundMix);
3034 Объявляет — TArray<FSoundClassAdjuster>* SoundClassAdjusters = &SoundMix->SoundClassEffects;
3036 Объявляет — bool bUsingOverride = false;
3039 Если (SoundMixOverrideMap)
3042   Записывает в SoundClassAdjustersCopy значение SoundMix->SoundClassEffects
3045   Записывает в SoundClassAdjusters значение &SoundClassAdjustersCopy
3047   Записывает в bUsingOverride значение true
3050   Перебор — for (FSoundClassAdjuster& Entry : *SoundClassAdjusters)
3052     Если (Entry.SoundClassObject)
3054       Записывает в Entry.VolumeAdjuster значение InterpolateAdjuster(Entry.VolumeAdjuster, InterpValue)
3055       Записывает в Entry.PitchAdjuster значение InterpolateAdjuster(Entry.PitchAdjuster, InterpValue)
3056       Записывает в Entry.VoiceCenterChannelVolumeAdjuster значение InterpolateAdjuster(Entry.VoiceCenterChannelVolumeAdjuster, InterpValue)
3057       Записывает в Entry.LowPassFilterFrequency значение GetInterpolatedFrequency(Entry.LowPassFilterFrequency, InterpValue)
3061   Объявляет — TArray<USoundClass*> SoundClassesToRemove;
3062   Перебор — for (TPair<USoundClass*, FSoundMixClassOverride>& SoundMixOverrideEntry : *SoundMixOverrideMap)
3065     Объявляет — FSoundMixClassOverride& ClassAdjusterOverride = SoundMixOverrideEntry.Value;
3066     Объявляет — USoundClass* SoundClassObject = ClassAdjusterOverride.SoundClassAdjustor.SoundClassObject;
3069     Если (ClassAdjusterOverride.bIsCleared)
3071       Вызывает SoundClassesToRemove.Add(SoundClassObject)
3072       Переходит к следующей итерации — continue;
3076     Объявляет — bool bSoundClassAdjustorExisted = false;
3077     Перебор — for (FSoundClassAdjuster& Entry : *SoundClassAdjusters)
3080       Если (Entry.SoundClassObject == SoundClassObject)
3083         Записывает в bSoundClassAdjustorExisted значение true
3085         Вызывает UpdateClassAdjustorOverrideEntry(Entry, ClassAdjusterOverride, DeltaTime)
3086         Выходит из ближайшего цикла или switch — break;
3091     Если (!bSoundClassAdjustorExisted)
3094       Объявляет — FSoundClassAdjuster NewEntry;
3097       Вызывает UpdateClassAdjustorOverrideEntry(NewEntry, ClassAdjusterOverride, DeltaTime)
3100       Вызывает SoundClassAdjusters->Add(NewEntry)
3104   Перебор — for (USoundClass* SoundClassToRemove : SoundClassesToRemove)
3106     Вызывает SoundMixOverrideMap->Remove(SoundClassToRemove)
3109     Если (SoundMixOverrideMap->Num() == 0)
3111       Вызывает SoundMixClassEffectOverrides.Remove(SoundMix)
3117 Перебор — for (FSoundClassAdjuster& Entry : *SoundClassAdjusters)
3119   Если (Entry.SoundClassObject)
3121     Если (Entry.bApplyToChildren)
3124       Если (bUsingOverride)
3126         Вызывает RecursiveApplyAdjuster(Entry, Entry.SoundClassObject)
3128       Иначе
3131         Объявляет — FSoundClassAdjuster EntryCopy = Entry;
3132         Записывает в EntryCopy.VolumeAdjuster значение InterpolateAdjuster(Entry.VolumeAdjuster, InterpValue)
3133         Записывает в EntryCopy.PitchAdjuster значение InterpolateAdjuster(Entry.PitchAdjuster, InterpValue)
3134         Записывает в EntryCopy.VoiceCenterChannelVolumeAdjuster значение InterpolateAdjuster(Entry.VoiceCenterChannelVolumeAdjuster, InterpValue)
3135         Записывает в EntryCopy.LowPassFilterFrequency значение GetInterpolatedFrequency(Entry.LowPassFilterFrequency, InterpValue)
3137         Вызывает RecursiveApplyAdjuster(EntryCopy, Entry.SoundClassObject)
3140     Иначе
3143       Объявляет — FSoundClassProperties* Properties = SoundClasses.Find(Entry.SoundClassObject);
3144       Если (Properties)
3147         Если (bUsingOverride)
3149           Обновляет Properties->Volume операцией *= с Entry.VolumeAdjuster
3150           Обновляет Properties->Pitch операцией *= с Entry.PitchAdjuster
3151           Обновляет Properties->VoiceCenterChannelVolume операцией *= с Entry.VoiceCenterChannelVolumeAdjuster
3153           Если (Entry.LowPassFilterFrequency < Properties->LowPassFilterFrequency)
3155             Записывает в Properties->LowPassFilterFrequency значение Entry.LowPassFilterFrequency
3159         Иначе
3161           Обновляет Properties->Volume операцией *= с InterpolateAdjuster(Entry.VolumeAdjuster, InterpValue)
3162           Обновляет Properties->Pitch операцией *= с InterpolateAdjuster(Entry.PitchAdjuster, InterpValue)
3163           Обновляет Properties->VoiceCenterChannelVolume операцией *= с InterpolateAdjuster(Entry.VoiceCenterChannelVolumeAdjuster, InterpValue)
3165           Объявляет — const float NewLPF = GetInterpolatedFrequency(Entry.LowPassFilterFrequency, InterpValue);
3166           Если (NewLPF < Properties->LowPassFilterFrequency)
3168             Записывает в Properties->LowPassFilterFrequency значение NewLPF
3172       Иначе
3174         Вызывает UE_LOGF(LogAudio, Warning, "Sound class '%ls' does not exist", *Entry.SoundClassObject->GetName())
```

<a id="sym-1317528"></a>

## FAudioDevice::UpdateSoundClassProperties

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3181 · function

```
void FAudioDevice::UpdateSoundClassProperties(float DeltaTime)
```

AST · строки 3181–3248

```
3183 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioDevice_UpdateSoundClasses)
3186 Вызывает ParseSoundClasses(DeltaTime)
3188 Объявляет — TArray<TObjectPtr<USoundMix>, TInlineAllocator<32>> SoundMixesToClear;
3190 Перебор — for (TPair<TObjectPtr<USoundMix>, FSoundMixState>& SoundMix :SoundMixModifiers)
3192   Объявляет — FSoundMixState* SoundMixState = &SoundMix.Value;
3195   Объявляет — const double AudioTime = GetAudioClock();
3197   Если (AudioTime >= SoundMixState->StartTime && AudioTime < SoundMixState->FadeInStartTime)
3199     Записывает в SoundMixState->InterpValue значение 0.0f
3200     Записывает в SoundMixState->CurrentState значение ESoundMixState::Inactive
3202   Иначе
3202     Если (AudioTime >= SoundMixState->FadeInStartTime && AudioTime < SoundMixState->FadeInEndTime)
3205       Записывает в SoundMixState->InterpValue значение (float)((AudioTime - SoundMixState->FadeInStartTime) / (SoundMixState->FadeInEndTime - SoundMixState->FadeInStartTime))
3206       Записывает в SoundMixState->CurrentState значение ESoundMixState::FadingIn
3208     Иначе
3208       Если (AudioTime >= SoundMixState->FadeInEndTime && (SoundMixState->IsBaseSoundMix || ((SoundMixState->PassiveRefCount > 0 || SoundMixState->ActiveRefCount > 0) && SoundMixState->FadeOutStartTime < 0.f) || AudioTime < SoundMixState->FadeOutStartTime))
3215         Записывает в SoundMixState->InterpValue значение 1.0f
3216         Записывает в SoundMixState->CurrentState значение ESoundMixState::Active
3218       Иначе
3218         Если (AudioTime >= SoundMixState->FadeOutStartTime && AudioTime < SoundMixState->EndTime)
3221           Записывает в SoundMixState->InterpValue значение 1.0f - (float)((AudioTime - SoundMixState->FadeOutStartTime) / (SoundMixState->EndTime - SoundMixState->FadeOutStartTime))
3222           Если (SoundMixState->CurrentState != ESoundMixState::FadingOut)
3225             Записывает в SoundMixState->CurrentState значение ESoundMixState::FadingOut
3226             Вызывает TryClearingEQSoundMix(SoundMix.Key)
3229         Иначе
3232           Записывает в SoundMixState->InterpValue значение 0.0f
3233           Записывает в SoundMixState->CurrentState значение ESoundMixState::AwaitingRemoval
3236   Вызывает ApplyClassAdjusters(SoundMix.Key, SoundMixState->InterpValue, DeltaTime)
3238   Если (SoundMixState->CurrentState == ESoundMixState::AwaitingRemoval && SoundMixState->PassiveRefCount == 0)
3240     Вызывает SoundMixesToClear.Add(SoundMix.Key)
3244 Перебор — for (USoundMix* SoundMix : SoundMixesToClear)
3246   Вызывает ClearSoundMix(SoundMix)
```

<a id="sym-1317529"></a>

## FAudioDevice::VirtualizeInactiveLoops

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3250 · function

```
void FAudioDevice::VirtualizeInactiveLoops()
```

AST · строки 3250–3303

```
3253 Если (!FAudioVirtualLoop::IsEnabled())
3255   Завершает вызов без значения
3258 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioDevice_VirtualizeLoops)
3260 Объявляет — const bool bDoRangeCheck = true;
3264 Объявляет — TArray<FActiveSound*> ActiveSoundsToVirtualize;
3265 Перебор — for (FActiveSound* ActiveSound : ActiveSounds)
3268   Если (ActiveSound->FadeOut != FActiveSound::EFadeOut::None)
3270     Переходит к следующей итерации — continue;
3274   Если (IsPendingStop(ActiveSound))
3276     Переходит к следующей итерации — continue;
3279   Если (!ActiveSound->Sound)
3281     Переходит к следующей итерации — continue;
3284   Вызывает ActiveSoundsToVirtualize.Add(ActiveSound)
3287 Перебор — for (FActiveSound* ActiveSoundToVirtualize : ActiveSoundsToVirtualize)
3289   Объявляет — FAudioVirtualLoop VirtualLoop;
3290   Если (FAudioVirtualLoop::Virtualize(*ActiveSoundToVirtualize, bDoRangeCheck, VirtualLoop))
3292     Вызывает AddSoundToStop(ActiveSoundToVirtualize)
3295     Вызывает ActiveSoundToVirtualize->ClearAudioComponent()
3296     Если (USoundBase* Sound = ActiveSoundToVirtualize->GetSound())
3298       Вызывает UE_LOGF(LogAudio, Verbose, "Playing ActiveSound %ls Virtualizing: Out of audible range.", *Sound->GetName())
3300     Вызывает AddVirtualLoop(VirtualLoop)
```

<a id="sym-1317530"></a>

## FListener::GetPosition

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3305 · function

```
FVector FListener::GetPosition(bool bAllowOverride) const
```

AST · строки 3305–3313

```
3307 Если (bAllowOverride && bUseAttenuationOverride)
3309   Возвращает AttenuationOverride
3312 Возвращает Transform.GetTranslation()
```

<a id="sym-1317531"></a>

## FListener::Interpolate

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3315 · function

```
float FListener::Interpolate(const double EndTime)
```

AST · строки 3315–3329

```
3317 Если (FApp::GetCurrentTime() < InteriorStartTime)
3319   Возвращает 0.0f
3322 Если (FApp::GetCurrentTime() >= EndTime)
3324   Возвращает 1.0f
3327 Объявляет — float InterpValue = (float)((FApp::GetCurrentTime() - InteriorStartTime) / (EndTime - InteriorStartTime));
3328 Возвращает FMath::Clamp(InterpValue, 0.0f, 1.0f)
```

<a id="sym-1317532"></a>

## FListener::UpdateCurrentInteriorSettings

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3331 · function

```
void FListener::UpdateCurrentInteriorSettings()
```

AST · строки 3331–3338

```
3334 Записывает в InteriorVolumeInterp значение Interpolate(InteriorEndTime)
3335 Записывает в ExteriorVolumeInterp значение Interpolate(ExteriorEndTime)
3336 Записывает в InteriorLPFInterp значение Interpolate(InteriorLPFEndTime)
3337 Записывает в ExteriorLPFInterp значение Interpolate(ExteriorLPFEndTime)
```

<a id="sym-1317533"></a>

## FAudioDevice::InvalidateCachedInteriorVolumes

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3340 · function

```
void FAudioDevice::InvalidateCachedInteriorVolumes() const
```

AST · строки 3340–3348

```
3342 Вызывает check(IsInAudioThread())
3344 Перебор — for (FActiveSound* ActiveSound : ActiveSounds)
3346   Записывает в ActiveSound->bGotInteriorSettings значение false
```

<a id="sym-1317534"></a>

## FListener::ApplyInteriorSettings

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3350 · function

```
void FListener::ApplyInteriorSettings(const uint32 InAudioVolumeID,const FInteriorSettings & Settings)
```

AST · строки 3350–3364

```
3352 Если (InAudioVolumeID != AudioVolumeID || Settings != InteriorSettings)
3355   Записывает в InteriorStartTime значение FApp::GetCurrentTime()
3356   Записывает в InteriorEndTime значение InteriorStartTime + (Settings.bIsWorldSettings ? InteriorSettings.InteriorTime : Settings.InteriorTime)
3357   Записывает в ExteriorEndTime значение InteriorStartTime + (Settings.bIsWorldSettings ? InteriorSettings.ExteriorTime : Settings.ExteriorTime)
3358   Записывает в InteriorLPFEndTime значение InteriorStartTime + (Settings.bIsWorldSettings ? InteriorSettings.InteriorLPFTime : Settings.InteriorLPFTime)
3359   Записывает в ExteriorLPFEndTime значение InteriorStartTime + (Settings.bIsWorldSettings ? InteriorSettings.ExteriorLPFTime : Settings.ExteriorLPFTime)
3361   Записывает в AudioVolumeID значение InAudioVolumeID
3362   Записывает в InteriorSettings значение Settings
```

<a id="sym-1317535"></a>

## FListenerProxy::GetPosition

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3366 · function

```
FVector FListenerProxy::GetPosition(bool bAllowOverride) const
```

AST · строки 3366–3374

```
3368 Если (bAllowOverride && bUseAttenuationOverride)
3370   Возвращает AttenuationOverride
3373 Возвращает Transform.GetTranslation()
```

<a id="sym-1317536"></a>

## FAudioDevice::SetListener

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3376 · function

```
void FAudioDevice::SetListener(UWorld * World,const int32 InViewportIndex,const FTransform & ListenerTransform,const float InDeltaSeconds)
```

AST с фрагментами · строки 3376–3493

```
3378 Вызывает check(IsInGameThread())
3380 Объявляет — uint32 WorldID = INDEX_NONE;
3382 Если (World != nullptr)
3384   Записывает в WorldID значение World->GetUniqueID()
3389 Если (World)
3391   Если (!bPluginListenersInitialized)
3393     Вызывает InitializePluginListeners(World)
3394     Записывает в bPluginListenersInitialized значение true
3396   Иначе
3399     Если (InViewportIndex < ListenerProxies.Num())
3401       Если (ListenerProxies[InViewportIndex].WorldID != WorldID)
3403         Вызывает NotifyPluginListenersWorldChanged(World)
3410 Объявляет — FTransform ListenerTransformCopy = ListenerTransform;
3412 Если (!ensureMsgf(ListenerTransformCopy.IsValid(), TEXT("Invalid listener transform provided to AudioDevice")))
3415   Записывает в ListenerTransformCopy значение FTransform::Identity
3418 Если (InViewportIndex >= ListenerProxies.Num())
3420   Вызывает ListenerProxies.AddDefaulted(InViewportIndex - ListenerProxies.Num() + 1)
3423 Записывает в ListenerProxies[InViewportIndex].Transform значение ListenerTransformCopy
3424 Записывает в ListenerProxies[InViewportIndex].WorldID значение WorldID
3426 Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetListener"), STAT_AudioSetListener, STATGROUP_AudioThreadCommands)
3428 Если (World)
3430   Вложенное определение — AUDIO_SPATIALIZATION_PLUGIN_LLM_SCOPE
3438 Вызывает FAudioThread::RunCommandOnAudioThread([this, WorldID, InViewportIndex, ListenerTransformCopy, InDeltaSeconds]() { // Broadcast to a 3rd party plugin listener observer if enabled for (TAudioPluginListenerPtr PluginManager : PluginListeners) { AUDIO_SPATIALIZATION_PLUGIN_LLM_SCOPE PluginManager->OnListenerUpdated(this, InViewportIndex, ListenerTransformCopy, InDeltaSeconds); } const int32 StartingListenerCount = Listeners.Num(); TArray<FListener>& AudioThreadListeners = Listeners; if (InViewportIndex >= AudioThreadListeners.Num()) { const int32 NumListenersToAdd = InViewportIndex - AudioThreadListeners.Num() + 1; for (int32 i = 0; i < NumListenersToAdd; ++i) { AudioThreadListeners.Add(FListener(this)); // While we're going through the process of moving from raw listener access to access by index, 
				// we're going to store our current index inside the listener to help in deprecation and backwards compat. const int32 CurrentIndex = i + StartingListenerCount; if (ensure(AudioThreadListeners.IsValidIndex(CurrentIndex))) { AudioThreadListeners[CurrentIndex].ListenerIndex = CurrentIndex; } } } FListener& Listener = AudioThreadListeners[InViewportIndex]; Listener.Velocity = InDeltaSeconds > 0.f ? (ListenerTransformCopy.GetTranslation() - Listener.Transform.GetTranslation()) / InDeltaSeconds : FVector::ZeroVector; #if ENABLE_NAN_DIAGNOSTIC if (Listener.Velocity.ContainsNaN()) { logOrEnsureNanError(TEXT("FAudioDevice::SetListener has detected a NaN in Listener Velocity")); } #endif const bool bShouldListenerForceUpdate = FAudioVirtualLoop::ShouldListenerMoveForceUpdate(Listener.Transform, ListenerTransformCopy); Listener.WorldID = WorldID; Listener.Transform = ListenerTransformCopy; if (bShouldListenerForceUpdate) { const bool bForceUpdate = true; UpdateVirtualLoops(bForceUpdate); } OnListenerUpdated(AudioThreadListeners); }, GET_STATID(STAT_AudioSetListener))
```

<a id="sym-1317537"></a>

## FAudioDevice::SetListener::__anon194c98ba0e02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3439 · function

```
FAudioDevice::SetListener::__anon194c98ba0e02()
```

Лямбда AST с фрагментами · строки 3439–3492

```
3438 Захват лямбды — [this, WorldID, InViewportIndex, ListenerTransformCopy, InDeltaSeconds]
3441 Перебор — for (TAudioPluginListenerPtr PluginManager : PluginListeners)
3443   Объявляет — AUDIO_SPATIALIZATION_PLUGIN_LLM_SCOPE PluginManager->OnListenerUpdated(this, InViewportIndex, ListenerTransformCopy, InDeltaSeconds);
3448 Объявляет — const int32 StartingListenerCount = Listeners.Num();
3450 Объявляет — TArray<FListener>& AudioThreadListeners = Listeners;
3451 Если (InViewportIndex >= AudioThreadListeners.Num())
3453   Объявляет — const int32 NumListenersToAdd = InViewportIndex - AudioThreadListeners.Num() + 1;
3454   Цикл — for (int32 i = 0; i < NumListenersToAdd; ++i)
3456     Вызывает AudioThreadListeners.Add(FListener(this))
3460     Объявляет — const int32 CurrentIndex = i + StartingListenerCount;
3461     Если (ensure(AudioThreadListeners.IsValidIndex(CurrentIndex)))
3463       Записывает в AudioThreadListeners[CurrentIndex].ListenerIndex значение CurrentIndex
3468 Объявляет — FListener& Listener = AudioThreadListeners[InViewportIndex];
3469 Записывает в Listener.Velocity значение InDeltaSeconds > 0.f ? (ListenerTransformCopy.GetTranslation() - Listener.Transform.GetTranslation()) / InDeltaSeconds : FVector::ZeroVector
3473 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
3474   Если (Listener.Velocity.ContainsNaN())
3476     Вызывает logOrEnsureNanError(TEXT("FAudioDevice::SetListener has detected a NaN in Listener Velocity"))
3479 Объявляет — const bool bShouldListenerForceUpdate = FAudioVirtualLoop::ShouldListenerMoveForceUpdate(Listener.Transform, ListenerTransformCopy);
3481 Записывает в Listener.WorldID значение WorldID
3482 Записывает в Listener.Transform значение ListenerTransformCopy
3484 Если (bShouldListenerForceUpdate)
3486   Объявляет — const bool bForceUpdate = true;
3487   Вызывает UpdateVirtualLoops(bForceUpdate)
3490 Вызывает OnListenerUpdated(AudioThreadListeners)
```

<a id="sym-1317538"></a>

## FAudioDevice::SetListenerAttenuationOverride

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3495 · function

```
void FAudioDevice::SetListenerAttenuationOverride(int32 ListenerIndex,const FVector AttenuationPosition)
```

AST · строки 3495–3536

```
3497 Если (ListenerIndex == INDEX_NONE)
3499   Завершает вызов без значения
3502 Если (!IsInAudioThread())
3504   Если (ListenerIndex >= ListenerProxies.Num())
3506     Завершает вызов без значения
3509   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetListenerAttenuationOverride"), STAT_AudioSetListenerAttenuationOverride, STATGROUP_AudioThreadCommands)
3511   Записывает в ListenerProxies[ListenerIndex].AttenuationOverride значение AttenuationPosition
3512   Записывает в ListenerProxies[ListenerIndex].bUseAttenuationOverride значение true
3514   Объявляет — FAudioDevice* AudioDevice = this;
3515   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, ListenerIndex, AttenuationPosition]() { AudioDevice->SetListenerAttenuationOverride(ListenerIndex, AttenuationPosition); }, GET_STATID(STAT_AudioSetListenerAttenuationOverride))
3520 Иначе
3522   Если (ensureMsgf(ListenerIndex < Listeners.Num(), TEXT("Listener Index %u out of range of available Listeners!"), ListenerIndex))
3524     Объявляет — FListener& Listener = Listeners[ListenerIndex];
3525     Объявляет — const bool bPrevAttenuationOverride = Listener.bUseAttenuationOverride;
3527     Записывает в Listener.bUseAttenuationOverride значение true
3528     Записывает в Listener.AttenuationOverride значение AttenuationPosition
3530     Если (!bPrevAttenuationOverride)
3532       Вызывает UpdateVirtualLoops(true)
```

<a id="sym-1317539"></a>

## FAudioDevice::SetListenerAttenuationOverride::__anon194c98ba0f02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3516 · function

```
FAudioDevice::SetListenerAttenuationOverride::__anon194c98ba0f02()
```

Лямбда AST · строки 3516–3518

```
3515 Захват лямбды — [AudioDevice, ListenerIndex, AttenuationPosition]
3517 Вызывает AudioDevice->SetListenerAttenuationOverride(ListenerIndex, AttenuationPosition)
```

<a id="sym-1317540"></a>

## FAudioDevice::ClearListenerAttenuationOverride

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3538 · function

```
void FAudioDevice::ClearListenerAttenuationOverride(int32 ListenerIndex)
```

AST · строки 3538–3575

```
3540 Если (ListenerIndex == INDEX_NONE)
3542   Завершает вызов без значения
3545 Если (!IsInAudioThread())
3547   Если (ListenerIndex >= ListenerProxies.Num())
3549     Завершает вызов без значения
3552   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.ClearListenerAttenuationOverride"), STAT_AudioClearListenerAttenuationOverride, STATGROUP_AudioThreadCommands)
3554   Записывает в ListenerProxies[ListenerIndex].AttenuationOverride значение FVector::ZeroVector
3555   Записывает в ListenerProxies[ListenerIndex].bUseAttenuationOverride значение false
3557   Объявляет — FAudioDevice* AudioDevice = this;
3558   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, ListenerIndex]() { AudioDevice->ClearListenerAttenuationOverride(ListenerIndex); }, GET_STATID(STAT_AudioClearListenerAttenuationOverride))
3563 Иначе
3565   Если (ensureMsgf(ListenerIndex < Listeners.Num(), TEXT("Listener Index %u out of range of available Listeners!"), ListenerIndex))
3567     Объявляет — FListener& Listener = Listeners[ListenerIndex];
3568     Если (Listener.bUseAttenuationOverride)
3570       Записывает в Listener.bUseAttenuationOverride значение false
3571       Вызывает UpdateVirtualLoops(true)
```

<a id="sym-1317541"></a>

## FAudioDevice::ClearListenerAttenuationOverride::__anon194c98ba1002

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3559 · function

```
FAudioDevice::ClearListenerAttenuationOverride::__anon194c98ba1002()
```

Лямбда AST · строки 3559–3561

```
3558 Захват лямбды — [AudioDevice, ListenerIndex]
3560 Вызывает AudioDevice->ClearListenerAttenuationOverride(ListenerIndex)
```

<a id="sym-1317542"></a>

## FAudioDevice::GetDefaultAudioSettings

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3577 · function

```
bool FAudioDevice::GetDefaultAudioSettings(uint32 WorldID,FReverbSettings & OutReverbSettings,FInteriorSettings & OutInteriorSettings) const
```

AST · строки 3577–3590

```
3579 Вызывает check(IsInAudioThread())
3581 Объявляет — const TPair<FReverbSettings, FInteriorSettings>* DefaultAudioSettings = WorldIDToDefaultAudioVolumeSettingsMap.Find(WorldID);
3582 Если (DefaultAudioSettings)
3584   Записывает в OutReverbSettings значение DefaultAudioSettings->Key
3585   Записывает в OutInteriorSettings значение DefaultAudioSettings->Value
3586   Возвращает true
3589 Возвращает false
```

<a id="sym-1317543"></a>

## FAudioDevice::SetDefaultAudioSettings

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3592 · function

```
void FAudioDevice::SetDefaultAudioSettings(UWorld * World,const FReverbSettings & DefaultReverbSettings,const FInteriorSettings & DefaultInteriorSettings)
```

AST · строки 3592–3605

```
3594 Вызывает check(IsInGameThread())
3596 Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetDefaultAudioSettings"), STAT_AudioSetDefaultAudioSettings, STATGROUP_AudioThreadCommands)
3598 Объявляет — FAudioDevice* AudioDevice = this;
3599 Объявляет — const uint32 WorldID = World->GetUniqueID();
3600 Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, WorldID, DefaultReverbSettings, DefaultInteriorSettings]() { AudioDevice->WorldIDToDefaultAudioVolumeSettingsMap.Add(WorldID, TPair<FReverbSettings,FInteriorSettings>(DefaultReverbSettings,DefaultInteriorSettings)); }, GET_STATID(STAT_AudioSetDefaultAudioSettings))
```

<a id="sym-1317544"></a>

## FAudioDevice::SetDefaultAudioSettings::__anon194c98ba1102

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3601 · function

```
FAudioDevice::SetDefaultAudioSettings::__anon194c98ba1102()
```

Лямбда AST · строки 3601–3604

```
3600 Захват лямбды — [AudioDevice, WorldID, DefaultReverbSettings, DefaultInteriorSettings]
3602 Вызывает AudioDevice->WorldIDToDefaultAudioVolumeSettingsMap.Add(WorldID, TPair<FReverbSettings,FInteriorSettings>(DefaultReverbSettings,DefaultInteriorSettings))
```

<a id="sym-1317545"></a>

## FAudioDevice::ResetAudioVolumeProxyChangedState

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3607 · function

```
void FAudioDevice::ResetAudioVolumeProxyChangedState()
```

AST · строки 3607–3614

```
3609 Перебор — for (TPair<uint32, FAudioVolumeProxy>& AudioVolumePair : AudioVolumeProxies)
3611   Объявляет — FAudioVolumeProxy& Proxy = AudioVolumePair.Value;
3612   Записывает в Proxy.bChanged значение false
```

<a id="sym-1317546"></a>

## FAudioDevice::GetAudioVolumeSettings

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3616 · function

```
void FAudioDevice::GetAudioVolumeSettings(const uint32 WorldID,const FVector & Location,FAudioVolumeSettings & OutSettings) const
```

AST · строки 3616–3647

```
3618 Вызывает check(IsInAudioThread())
3620 Перебор — for (const TPair<uint32,FAudioVolumeProxy>& AudioVolumePair : AudioVolumeProxies)
3622   Объявляет — const FAudioVolumeProxy& Proxy = AudioVolumePair.Value;
3623   Если (Proxy.WorldID == WorldID)
3625     Объявляет — FVector Dummy;
3626     Объявляет — float DistanceSqr = 0.f;
3627     Если (Proxy.BodyInstance->GetSquaredDistanceToBody(Location, DistanceSqr, Dummy) && DistanceSqr == 0.f)
3629       Записывает в OutSettings.AudioVolumeID значение Proxy.AudioVolumeID
3630       Записывает в OutSettings.Priority значение Proxy.Priority
3631       Записывает в OutSettings.ReverbSettings значение Proxy.ReverbSettings
3632       Записывает в OutSettings.InteriorSettings значение Proxy.InteriorSettings
3633       Записывает в OutSettings.SubmixSendSettings значение Proxy.SubmixSendSettings
3634       Записывает в OutSettings.SubmixOverrideSettings значение Proxy.SubmixOverrideSettings
3635       Записывает в OutSettings.bChanged значение Proxy.bChanged
3636       Завершает вызов без значения
3641 Записывает в OutSettings.AudioVolumeID значение 0
3643 Если (GetDefaultAudioSettings(WorldID, OutSettings.ReverbSettings, OutSettings.InteriorSettings))
3645   Вызывает OutSettings.SubmixSendSettings.Reset()
```

<a id="sym-1317547"></a>

## FAudioDevice::GatherInteriorData

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3649 · function

```
void FAudioDevice::GatherInteriorData(FActiveSound & ActiveSound,FSoundParseParameters & ParseParams) const
```

AST · строки 3649–3656

```
3651 Вызывает SubsystemCollection.ForEachSubsystem<IActiveSoundUpdateInterface>([&ActiveSound, &ParseParams](IActiveSoundUpdateInterface* ActiveSoundUpdate) { ActiveSoundUpdate->GatherInteriorData(ActiveSound, ParseParams); return true; })
```

<a id="sym-1317548"></a>

## FAudioDevice::GatherInteriorData::__anon194c98ba1202

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3652 · function

```
FAudioDevice::GatherInteriorData::__anon194c98ba1202(IActiveSoundUpdateInterface* ActiveSoundUpdate)
```

Лямбда AST · строки 3652–3655

```
3651 Захват лямбды — [&ActiveSound, &ParseParams]
3653 Вызывает ActiveSoundUpdate->GatherInteriorData(ActiveSound, ParseParams)
3654 Возвращает true
```

<a id="sym-1317549"></a>

## FAudioDevice::ApplyInteriorSettings

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3658 · function

```
void FAudioDevice::ApplyInteriorSettings(FActiveSound & ActiveSound,FSoundParseParameters & ParseParams) const
```

AST · строки 3658–3665

```
3660 Вызывает SubsystemCollection.ForEachSubsystem<IActiveSoundUpdateInterface>([&ActiveSound, &ParseParams](IActiveSoundUpdateInterface* ActiveSoundUpdate) { ActiveSoundUpdate->ApplyInteriorSettings(ActiveSound, ParseParams); return true; })
```

<a id="sym-1317550"></a>

## FAudioDevice::ApplyInteriorSettings::__anon194c98ba1302

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3661 · function

```
FAudioDevice::ApplyInteriorSettings::__anon194c98ba1302(IActiveSoundUpdateInterface* ActiveSoundUpdate)
```

Лямбда AST · строки 3661–3664

```
3660 Захват лямбды — [&ActiveSound, &ParseParams]
3662 Вызывает ActiveSoundUpdate->ApplyInteriorSettings(ActiveSound, ParseParams)
3663 Возвращает true
```

<a id="sym-1317551"></a>

## FAudioDevice::SubsystemsAdjustParseParams

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3667 · function

```
void FAudioDevice::SubsystemsAdjustParseParams(FActiveSound & ActiveSound,FSoundParseParameters & ParseParams) const
```

AST · строки 3667–3674

```
3669 Вызывает SubsystemCollection.ForEachSubsystem<IActiveSoundUpdateInterface>([&ActiveSound, &ParseParams](IActiveSoundUpdateInterface* ActiveSoundUpdate) { ActiveSoundUpdate->SubsystemsAdjustParseParams(ActiveSound, ParseParams); return true; })
```

<a id="sym-1317552"></a>

## FAudioDevice::SubsystemsAdjustParseParams::__anon194c98ba1402

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3670 · function

```
FAudioDevice::SubsystemsAdjustParseParams::__anon194c98ba1402(IActiveSoundUpdateInterface* ActiveSoundUpdate)
```

Лямбда AST · строки 3670–3673

```
3669 Захват лямбды — [&ActiveSound, &ParseParams]
3671 Вызывает ActiveSoundUpdate->SubsystemsAdjustParseParams(ActiveSound, ParseParams)
3672 Возвращает true
```

<a id="sym-1317553"></a>

## FAudioDevice::NotifySubsystemsActiveSoundCreated

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3676 · function

```
void FAudioDevice::NotifySubsystemsActiveSoundCreated(FActiveSound & ActiveSound) const
```

AST с фрагментами · строки 3676–3688

```
3678 Вызывает SubsystemCollection.ForEachSubsystem<IActiveSoundUpdateInterface>([&ActiveSound](IActiveSoundUpdateInterface* ActiveSoundUpdate) { ActiveSoundUpdate->NotifyActiveSoundCreated(ActiveSound); PRAGMA_DISABLE_DEPRECATION_WARNINGS ActiveSoundUpdate->OnNotifyAddActiveSound(ActiveSound); PRAGMA_ENABLE_DEPRECATION_WARNINGS return true; })
```

<a id="sym-1317554"></a>

## FAudioDevice::NotifySubsystemsActiveSoundCreated::__anon194c98ba1502

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3679 · function

```
FAudioDevice::NotifySubsystemsActiveSoundCreated::__anon194c98ba1502(IActiveSoundUpdateInterface* ActiveSoundUpdate)
```

Лямбда AST с фрагментами · строки 3679–3687

```
3678 Захват лямбды — [&ActiveSound]
3680 Вызывает ActiveSoundUpdate->NotifyActiveSoundCreated(ActiveSound)
3682 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ActiveSoundUpdate->OnNotifyAddActiveSound(ActiveSound);
3684 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
```

<a id="sym-1317555"></a>

## FAudioDevice::NotifySubsystemsActiveSoundDeleting

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3690 · function

```
void FAudioDevice::NotifySubsystemsActiveSoundDeleting(FActiveSound & ActiveSound) const
```

AST с фрагментами · строки 3690–3702

```
3692 Вызывает SubsystemCollection.ForEachSubsystem<IActiveSoundUpdateInterface>([&ActiveSound](IActiveSoundUpdateInterface* ActiveSoundUpdate) { ActiveSoundUpdate->NotifyActiveSoundDeleting(ActiveSound); PRAGMA_DISABLE_DEPRECATION_WARNINGS ActiveSoundUpdate->OnNotifyPendingDelete(ActiveSound); PRAGMA_ENABLE_DEPRECATION_WARNINGS return true; })
```

<a id="sym-1317556"></a>

## FAudioDevice::NotifySubsystemsActiveSoundDeleting::__anon194c98ba1602

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3693 · function

```
FAudioDevice::NotifySubsystemsActiveSoundDeleting::__anon194c98ba1602(IActiveSoundUpdateInterface* ActiveSoundUpdate)
```

Лямбда AST с фрагментами · строки 3693–3701

```
3692 Захват лямбды — [&ActiveSound]
3694 Вызывает ActiveSoundUpdate->NotifyActiveSoundDeleting(ActiveSound)
3696 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ActiveSoundUpdate->OnNotifyPendingDelete(ActiveSound);
3698 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
```

<a id="sym-1317557"></a>

## FAudioDevice::NotifySubsystemsVirtualizedSoundCreated

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3704 · function

```
void FAudioDevice::NotifySubsystemsVirtualizedSoundCreated(FActiveSound & ActiveSound) const
```

AST · строки 3704–3711

```
3706 Вызывает SubsystemCollection.ForEachSubsystem<IActiveSoundUpdateInterface>([&ActiveSound](IActiveSoundUpdateInterface* ActiveSoundUpdate) { ActiveSoundUpdate->NotifyVirtualizedSoundCreated(ActiveSound); return true; })
```

<a id="sym-1317558"></a>

## FAudioDevice::NotifySubsystemsVirtualizedSoundCreated::__anon194c98ba1702

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3707 · function

```
FAudioDevice::NotifySubsystemsVirtualizedSoundCreated::__anon194c98ba1702(IActiveSoundUpdateInterface* ActiveSoundUpdate)
```

Лямбда AST · строки 3707–3710

```
3706 Захват лямбды — [&ActiveSound]
3708 Вызывает ActiveSoundUpdate->NotifyVirtualizedSoundCreated(ActiveSound)
3709 Возвращает true
```

<a id="sym-1317559"></a>

## FAudioDevice::NotifySubsystemsVirtualizedSoundDeleting

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3713 · function

```
void FAudioDevice::NotifySubsystemsVirtualizedSoundDeleting(FActiveSound & ActiveSound) const
```

AST с фрагментами · строки 3713–3725

```
3715 Вызывает SubsystemCollection.ForEachSubsystem<IActiveSoundUpdateInterface>([&ActiveSound](IActiveSoundUpdateInterface* ActiveSoundUpdate) { ActiveSoundUpdate->NotifyVirtualizedSoundDeleting(ActiveSound); PRAGMA_DISABLE_DEPRECATION_WARNINGS ActiveSoundUpdate->OnNotifyPendingDelete(ActiveSound); PRAGMA_ENABLE_DEPRECATION_WARNINGS return true; })
```

<a id="sym-1317560"></a>

## FAudioDevice::NotifySubsystemsVirtualizedSoundDeleting::__anon194c98ba1802

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3716 · function

```
FAudioDevice::NotifySubsystemsVirtualizedSoundDeleting::__anon194c98ba1802(IActiveSoundUpdateInterface* ActiveSoundUpdate)
```

Лямбда AST с фрагментами · строки 3716–3724

```
3715 Захват лямбды — [&ActiveSound]
3717 Вызывает ActiveSoundUpdate->NotifyVirtualizedSoundDeleting(ActiveSound)
3719 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ActiveSoundUpdate->OnNotifyPendingDelete(ActiveSound);
3721 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
```

<a id="sym-1317561"></a>

## FAudioDevice::NotifySubsystemsSetOwner

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3727 · function

```
void FAudioDevice::NotifySubsystemsSetOwner(FActiveSound & ActiveSound,const UObject * Owner) const
```

AST · строки 3727–3733

```
3728 Пустое тело функции.
```

<a id="sym-1317562"></a>

## FAudioDevice::SetBaseSoundMix

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3735 · function

```
void FAudioDevice::SetBaseSoundMix(USoundMix * NewMix)
```

AST · строки 3735–3783

```
3737 Если (!IsInAudioThread())
3739   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetBaseSoundMix"), STAT_AudioSetBaseSoundMix, STATGROUP_AudioThreadCommands)
3741   Объявляет — FAudioDevice* AudioDevice = this;
3742   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, NewMix]() { AudioDevice->SetBaseSoundMix(NewMix); }, GET_STATID(STAT_AudioSetBaseSoundMix))
3748   Завершает вызов без значения
3751 Если (NewMix && NewMix != BaseSoundMix)
3753   Объявляет — USoundMix* OldBaseSoundMix = BaseSoundMix;
3754   Записывает в BaseSoundMix значение NewMix
3756   Если (OldBaseSoundMix)
3758     Объявляет — FSoundMixState* OldBaseState = SoundMixModifiers.Find(OldBaseSoundMix);
3759     Вызывает check(OldBaseState)
3760     Записывает в OldBaseState->IsBaseSoundMix значение false
3761     Вызывает TryClearingSoundMix(OldBaseSoundMix, OldBaseState)
3765   Объявляет — FSoundMixState* ExistingState = SoundMixModifiers.Find(NewMix);
3766   Если (!ExistingState)
3769     Записывает в ExistingState значение &SoundMixModifiers.Add(NewMix, FSoundMixState())
3772     Вызывает ApplySoundMix(NewMix, ExistingState)
3775     Если (Effects)
3777       Вызывает Effects->SetMixSettings(NewMix)
3781   Записывает в ExistingState->IsBaseSoundMix значение true
```

<a id="sym-1317563"></a>

## FAudioDevice::SetBaseSoundMix::__anon194c98ba1902

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3743 · function

```
FAudioDevice::SetBaseSoundMix::__anon194c98ba1902()
```

Лямбда AST · строки 3743–3746

```
3742 Захват лямбды — [AudioDevice, NewMix]
3744 Вызывает AudioDevice->SetBaseSoundMix(NewMix)
```

<a id="sym-1317564"></a>

## FAudioDevice::PushSoundMixModifier

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3785 · function

```
void FAudioDevice::PushSoundMixModifier(USoundMix * SoundMix,bool bIsPassive,bool bIsRetrigger)
```

AST · строки 3785–3837

```
3787 Если (SoundMix)
3789   Если (!IsInAudioThread())
3791     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.PushSoundMixModifier"), STAT_AudioPushSoundMixModifier, STATGROUP_AudioThreadCommands)
3793     Объявляет — FAudioDevice* AudioDevice = this;
3794     Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, SoundMix, bIsPassive]() { AudioDevice->PushSoundMixModifier(SoundMix, bIsPassive); }, GET_STATID(STAT_AudioPushSoundMixModifier))
3800     Завершает вызов без значения
3803   Объявляет — FSoundMixState* SoundMixState = SoundMixModifiers.Find(SoundMix);
3805   Если (!SoundMixState)
3808     Записывает в SoundMixState значение &SoundMixModifiers.Add(SoundMix, FSoundMixState())
3811     Вызывает ApplySoundMix(SoundMix, SoundMixState)
3814     Если (Effects)
3816       Вызывает Effects->SetMixSettings(SoundMix)
3819   Иначе
3821     Вызывает UpdateSoundMix(SoundMix, SoundMixState)
3825   Если (!bIsRetrigger)
3827     Если (bIsPassive)
3829       Операция — SoundMixState->PassiveRefCount++
3831     Иначе
3833       Операция — SoundMixState->ActiveRefCount++
```

<a id="sym-1317565"></a>

## FAudioDevice::PushSoundMixModifier::__anon194c98ba1a02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3795 · function

```
FAudioDevice::PushSoundMixModifier::__anon194c98ba1a02()
```

Лямбда AST · строки 3795–3798

```
3794 Захват лямбды — [AudioDevice, SoundMix, bIsPassive]
3796 Вызывает AudioDevice->PushSoundMixModifier(SoundMix, bIsPassive)
```

<a id="sym-1317566"></a>

## FAudioDevice::SetSoundMixClassOverride

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3839 · function

```
void FAudioDevice::SetSoundMixClassOverride(USoundMix * InSoundMix,USoundClass * InSoundClass,float Volume,float Pitch,float FadeInTime,bool bApplyToChildren)
```

AST · строки 3839–3889

```
3841 Если (!InSoundMix || !InSoundClass)
3843   Завершает вызов без значения
3846 Если (!IsInAudioThread())
3848   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetSoundMixClassOverride"), STAT_AudioSetSoundMixClassOverride, STATGROUP_AudioThreadCommands)
3850   Объявляет — FAudioDevice* AudioDevice = this;
3851   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, InSoundMix, InSoundClass, Volume, Pitch, FadeInTime, bApplyToChildren]() { AudioDevice->SetSoundMixClassOverride(InSoundMix, InSoundClass, Volume, Pitch, FadeInTime, bApplyToChildren); }, GET_STATID(STAT_AudioSetSoundMixClassOverride))
3857   Завершает вызов без значения
3860 Объявляет — FSoundMixClassOverrideMap& SoundMixClassOverrideMap = SoundMixClassEffectOverrides.FindOrAdd(InSoundMix);
3863 Объявляет — FSoundMixClassOverride* ClassOverride = SoundMixClassOverrideMap.Find(InSoundClass);
3864 Если (ClassOverride)
3867   Записывает в ClassOverride->SoundClassAdjustor.SoundClassObject значение InSoundClass
3868   Записывает в ClassOverride->SoundClassAdjustor.VolumeAdjuster значение Volume
3869   Записывает в ClassOverride->SoundClassAdjustor.PitchAdjuster значение Pitch
3870   Записывает в ClassOverride->SoundClassAdjustor.bApplyToChildren значение bApplyToChildren
3873   Записывает в ClassOverride->bOverrideChanged значение true
3874   Записывает в ClassOverride->bIsClearing значение false
3875   Записывает в ClassOverride->FadeInTime значение FadeInTime
3877 Иначе
3880   Объявляет — FSoundMixClassOverride NewClassOverride;
3881   Записывает в NewClassOverride.SoundClassAdjustor.SoundClassObject значение InSoundClass
3882   Записывает в NewClassOverride.SoundClassAdjustor.VolumeAdjuster значение Volume
3883   Записывает в NewClassOverride.SoundClassAdjustor.PitchAdjuster значение Pitch
3884   Записывает в NewClassOverride.SoundClassAdjustor.bApplyToChildren значение bApplyToChildren
3885   Записывает в NewClassOverride.FadeInTime значение FadeInTime
3887   Вызывает SoundMixClassOverrideMap.Add(InSoundClass, NewClassOverride)
```

<a id="sym-1317567"></a>

## FAudioDevice::SetSoundMixClassOverride::__anon194c98ba1b02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3852 · function

```
FAudioDevice::SetSoundMixClassOverride::__anon194c98ba1b02()
```

Лямбда AST · строки 3852–3855

```
3851 Захват лямбды — [AudioDevice, InSoundMix, InSoundClass, Volume, Pitch, FadeInTime, bApplyToChildren]
3853 Вызывает AudioDevice->SetSoundMixClassOverride(InSoundMix, InSoundClass, Volume, Pitch, FadeInTime, bApplyToChildren)
```

<a id="sym-1317568"></a>

## FAudioDevice::ClearSoundMixClassOverride

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3891 · function

```
void FAudioDevice::ClearSoundMixClassOverride(USoundMix * InSoundMix,USoundClass * InSoundClass,float FadeOutTime)
```

AST · строки 3891–3964

```
3893 Если (!InSoundMix || !InSoundClass)
3895   Завершает вызов без значения
3898 Если (!IsInAudioThread())
3900   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.ClearSoundMixClassOverride"), STAT_AudioClearSoundMixClassOverride, STATGROUP_AudioThreadCommands)
3902   Объявляет — FAudioDevice* AudioDevice = this;
3903   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, InSoundMix, InSoundClass, FadeOutTime]() { AudioDevice->ClearSoundMixClassOverride(InSoundMix, InSoundClass, FadeOutTime); }, GET_STATID(STAT_AudioClearSoundMixClassOverride))
3909   Завершает вызов без значения
3913 Объявляет — FSoundMixClassOverrideMap* SoundMixClassOverrideMap = SoundMixClassEffectOverrides.Find(InSoundMix);
3914 Если (!SoundMixClassOverrideMap)
3916   Завершает вызов без значения
3920 Объявляет — FSoundMixClassOverride* SoundClassOverride = SoundMixClassOverrideMap->Find(InSoundClass);
3921 Если (!SoundClassOverride)
3923   Завершает вызов без значения
3927 Если (SoundClassOverride->bOverrideApplied)
3931   Объявляет — float VolumeAdjuster = 1.0f;
3932   Объявляет — float PitchAdjuster = 1.0f;
3935   Перебор — for (const FSoundClassAdjuster& Adjustor : InSoundMix->SoundClassEffects)
3937     Если (Adjustor.SoundClassObject == InSoundClass)
3939       Записывает в VolumeAdjuster значение Adjustor.VolumeAdjuster
3940       Записывает в PitchAdjuster значение Adjustor.PitchAdjuster
3941       Выходит из ближайшего цикла или switch — break;
3945   Записывает в SoundClassOverride->bIsClearing значение true
3946   Записывает в SoundClassOverride->bIsCleared значение false
3947   Записывает в SoundClassOverride->bOverrideChanged значение true
3948   Записывает в SoundClassOverride->FadeInTime значение FadeOutTime
3949   Записывает в SoundClassOverride->SoundClassAdjustor.VolumeAdjuster значение VolumeAdjuster
3950   Записывает в SoundClassOverride->SoundClassAdjustor.PitchAdjuster значение PitchAdjuster
3952 Иначе
3955   Вызывает SoundMixClassOverrideMap->Remove(InSoundClass)
3958   Если (!SoundMixClassOverrideMap->Num())
3960     Вызывает SoundMixClassEffectOverrides.Remove(InSoundMix)
```

<a id="sym-1317569"></a>

## FAudioDevice::ClearSoundMixClassOverride::__anon194c98ba1c02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3904 · function

```
FAudioDevice::ClearSoundMixClassOverride::__anon194c98ba1c02()
```

Лямбда AST · строки 3904–3907

```
3903 Захват лямбды — [AudioDevice, InSoundMix, InSoundClass, FadeOutTime]
3905 Вызывает AudioDevice->ClearSoundMixClassOverride(InSoundMix, InSoundClass, FadeOutTime)
```

<a id="sym-1317570"></a>

## FAudioDevice::PopSoundMixModifier

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3966 · function

```
void FAudioDevice::PopSoundMixModifier(USoundMix * SoundMix,bool bIsPassive)
```

AST · строки 3966–4000

```
3968 Если (SoundMix)
3970   Если (!IsInAudioThread())
3972     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.PopSoundMixModifier"), STAT_AudioPopSoundMixModifier, STATGROUP_AudioThreadCommands)
3974     Объявляет — FAudioDevice* AudioDevice = this;
3975     Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, SoundMix, bIsPassive]() { AudioDevice->PopSoundMixModifier(SoundMix, bIsPassive); }, GET_STATID(STAT_AudioPopSoundMixModifier))
3981     Завершает вызов без значения
3984   Объявляет — FSoundMixState* SoundMixState = SoundMixModifiers.Find(SoundMix);
3986   Если (SoundMixState)
3988     Если (bIsPassive && SoundMixState->PassiveRefCount > 0)
3990       Операция — SoundMixState->PassiveRefCount--
3992     Иначе
3992       Если (!bIsPassive && SoundMixState->ActiveRefCount > 0)
3994         Операция — SoundMixState->ActiveRefCount--
3997     Вызывает TryClearingSoundMix(SoundMix, SoundMixState)
```

<a id="sym-1317571"></a>

## FAudioDevice::PopSoundMixModifier::__anon194c98ba1d02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 3976 · function

```
FAudioDevice::PopSoundMixModifier::__anon194c98ba1d02()
```

Лямбда AST · строки 3976–3979

```
3975 Захват лямбды — [AudioDevice, SoundMix, bIsPassive]
3977 Вызывает AudioDevice->PopSoundMixModifier(SoundMix, bIsPassive)
```

<a id="sym-1317572"></a>

## FAudioDevice::ClearSoundMixModifier

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4002 · function

```
void FAudioDevice::ClearSoundMixModifier(USoundMix * SoundMix)
```

AST · строки 4002–4029

```
4004 Если (SoundMix)
4006   Если (!IsInAudioThread())
4008     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.ClearSoundMixModifier"), STAT_AudioClearSoundMixModifier, STATGROUP_AudioThreadCommands)
4010     Объявляет — FAudioDevice* AudioDevice = this;
4011     Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, SoundMix]() { AudioDevice->ClearSoundMixModifier(SoundMix); }, GET_STATID(STAT_AudioClearSoundMixModifier))
4017     Завершает вызов без значения
4020   Объявляет — FSoundMixState* SoundMixState = SoundMixModifiers.Find(SoundMix);
4022   Если (SoundMixState)
4024     Записывает в SoundMixState->ActiveRefCount значение 0
4026     Вызывает TryClearingSoundMix(SoundMix, SoundMixState)
```

<a id="sym-1317573"></a>

## FAudioDevice::ClearSoundMixModifier::__anon194c98ba1e02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4012 · function

```
FAudioDevice::ClearSoundMixModifier::__anon194c98ba1e02()
```

Лямбда AST · строки 4012–4015

```
4011 Захват лямбды — [AudioDevice, SoundMix]
4013 Вызывает AudioDevice->ClearSoundMixModifier(SoundMix)
```

<a id="sym-1317574"></a>

## FAudioDevice::ClearSoundMixModifiers

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4031 · function

```
void FAudioDevice::ClearSoundMixModifiers()
```

AST · строки 4031–4056

```
4033 Если (!IsInAudioThread())
4035   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.ClearSoundMixModifiers"), STAT_AudioClearSoundMixModifiers, STATGROUP_AudioThreadCommands)
4037   Объявляет — FAudioDevice* AudioDevice = this;
4038   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice]() { AudioDevice->ClearSoundMixModifiers(); }, GET_STATID(STAT_AudioClearSoundMixModifiers))
4044   Завершает вызов без значения
4048 Объявляет — TArray<TObjectPtr<USoundMix>, TInlineAllocator<32>> Keys;
4049 Вызывает SoundMixModifiers.GenerateKeyArray(Keys)
4052 Перебор — for (USoundMix* Key : Keys)
4054   Вызывает ClearSoundMixModifier(Key)
```

<a id="sym-1317575"></a>

## FAudioDevice::ClearSoundMixModifiers::__anon194c98ba1f02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4039 · function

```
FAudioDevice::ClearSoundMixModifiers::__anon194c98ba1f02()
```

Лямбда AST · строки 4039–4042

```
4038 Захват лямбды — [AudioDevice]
4040 Вызывает AudioDevice->ClearSoundMixModifiers()
```

<a id="sym-1317576"></a>

## FAudioDevice::ActivateReverbEffect

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4058 · function

```
void FAudioDevice::ActivateReverbEffect(UReverbEffect * ReverbEffect,FName TagName,float Priority,float Volume,float FadeTime)
```

AST · строки 4058–4070

```
4060 Вызывает check(IsInGameThread())
4062 Объявляет — FActivatedReverb& ActivatedReverb = ActivatedReverbs.FindOrAdd(TagName);
4064 Записывает в ActivatedReverb.ReverbSettings.ReverbEffect значение ReverbEffect
4065 Записывает в ActivatedReverb.ReverbSettings.Volume значение Volume
4066 Записывает в ActivatedReverb.ReverbSettings.FadeTime значение FadeTime
4067 Записывает в ActivatedReverb.Priority значение Priority
4069 Вызывает UpdateHighestPriorityReverb()
```

<a id="sym-1317577"></a>

## FAudioDevice::DeactivateReverbEffect

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4072 · function

```
void FAudioDevice::DeactivateReverbEffect(FName TagName)
```

AST · строки 4072–4080

```
4074 Вызывает check(IsInGameThread())
4076 Если (ActivatedReverbs.Remove(TagName) > 0)
4078   Вызывает UpdateHighestPriorityReverb()
```

<a id="sym-1317578"></a>

## FAudioDevice::InitEffect

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4082 · function

```
void * FAudioDevice::InitEffect(FSoundSource * Source)
```

AST · строки 4082–4090

```
4084 Вызывает check(IsInAudioThread())
4085 Если (Effects)
4087   Возвращает Effects->InitEffect(Source)
4089 Возвращает nullptr
```

<a id="sym-1317579"></a>

## FAudioDevice::UpdateEffect

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4092 · function

```
void * FAudioDevice::UpdateEffect(FSoundSource * Source)
```

AST · строки 4092–4102

```
4094 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioUpdateEffects)
4096 Вызывает check(IsInAudioThread())
4097 Если (Effects)
4099   Возвращает Effects->UpdateEffect(Source)
4101 Возвращает nullptr
```

<a id="sym-1317580"></a>

## FAudioDevice::DestroyEffect

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4104 · function

```
void FAudioDevice::DestroyEffect(FSoundSource * Source)
```

AST · строки 4104–4111

```
4106 Вызывает check(IsInAudioThread())
4107 Если (Effects)
4109   Вызывает Effects->DestroyEffect(Source)
```

<a id="sym-1317581"></a>

## FAudioDevice::HandlePause

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4113 · function

```
void FAudioDevice::HandlePause(bool bGameTicking,bool bGlobalPause)
```

AST · строки 4113–4157

```
4115 Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.HandlePause"), STAT_AudioHandlePause, STATGROUP_AudioThreadCommands)
4118 Если (!IsInAudioThread())
4120   Объявляет — FAudioDevice* AudioDevice = this;
4121   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, bGameTicking, bGlobalPause]() { AudioDevice->HandlePause(bGameTicking, bGlobalPause); }, GET_STATID(STAT_AudioHandlePause))
4126   Завершает вызов без значения
4132 Если (!bGameTicking && (bGameWasTicking || bGlobalPause))
4134   Цикл — for (int32 i = 0; i < Sources.Num(); i++)
4136     Объявляет — FSoundSource* Source = Sources[ i ];
4137     Если (!Source->IsPausedByGame() && (bGlobalPause || Source->IsGameOnly()))
4139       Вызывает Source->SetPauseByGame(true)
4144 Иначе
4144   Если (bGameTicking && (!bGameWasTicking || bGlobalPause))
4146     Цикл — for (int32 i = 0; i < Sources.Num(); i++)
4148       Объявляет — FSoundSource* Source = Sources[ i ];
4149       Если (Source->IsPausedByGame() && (bGlobalPause || Source->IsGameOnly()))
4151         Вызывает Source->SetPauseByGame(false)
4156 Записывает в bGameWasTicking значение bGameTicking
```

<a id="sym-1317582"></a>

## FAudioDevice::HandlePause::__anon194c98ba2002

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4122 · function

```
FAudioDevice::HandlePause::__anon194c98ba2002()
```

Лямбда AST · строки 4122–4124

```
4121 Захват лямбды — [AudioDevice, bGameTicking, bGlobalPause]
4123 Вызывает AudioDevice->HandlePause(bGameTicking, bGlobalPause)
```

<a id="sym-1317583"></a>

## FAudioDevice::GetSortedActiveWaveInstances

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4159 · function

```
int32 FAudioDevice::GetSortedActiveWaveInstances(TArray<FWaveInstance * > & WaveInstances,const ESortedActiveWaveGetType::Type GetType)
```

AST с фрагментами · строки 4159–4292

```
4161 Вызывает check(IsInAudioThread())
4163 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioGatherWaveInstances)
4167 Объявляет — TArray<FActiveSound*> ActiveSoundsCopy = ActiveSounds;
4168 Цикл — for (int32 i = 0; i < ActiveSoundsCopy.Num(); ++i)
4170   Объявляет — FActiveSound* ActiveSound = ActiveSoundsCopy[i];
4172   Если (!ActiveSound)
4174     Вызывает UE_LOGF(LogAudio, Error, "Null sound at index %d in ActiveSounds Array!", i)
4175     Переходит к следующей итерации — continue;
4178   Если (!ActiveSound->Sound)
4181     Вызывает AddSoundToStop(ActiveSound)
4184   Иначе
4186     Объявляет — UWorld* ActiveSoundWorldPtr = ActiveSound->World.Get();
4187     Если (ActiveSoundWorldPtr == nullptr || ActiveSoundWorldPtr->AllowAudioPlayback())
4189       Объявляет — bool bStopped = false;
4191       Если (ActiveSound->IsOneShot() && !ActiveSound->bIsPreviewSound)
4194         Объявляет — USoundEffectSourcePresetChain* ActiveSourceEffectChain = ActiveSound->GetSourceEffectChain();
4195         Если (!ActiveSourceEffectChain || !ActiveSourceEffectChain->bPlayEffectChainTails || ActiveSourceEffectChain->Chain.Num() == 0)
4197           Объявляет — const float Duration = ActiveSound->Sound->GetDuration();
4198           Если ((ActiveSound->Sound->HasDelayNode() || ActiveSound->Sound->HasConcatenatorNode()))
4200             Объявляет — static const float TimeFudgeFactor = 1.0f;
4201             Если (Duration > TimeFudgeFactor && ActiveSound->PlaybackTime > Duration + TimeFudgeFactor)
4203               Записывает в bStopped значение true
4206           Иначе
4206             Если (!ActiveSound->bIsPlayingAudio && ActiveSound->bFinished)
4208               Записывает в bStopped значение true
4211           Если (bStopped)
4213             Вызывает UE_LOGF(LogAudio, Log, "One-shot active sound stopped due to duration or because it didn't generate any audio: %g > %g : %ls %ls", ActiveSound->PlaybackTime, Duration, *ActiveSound->Sound->GetName(), *ActiveSound->GetAudioComponentName())
4219             Вызывает AddSoundToStop(ActiveSound)
4224       Если (!bStopped)
4227         Объявляет — float UsedDeltaTime = GetGameDeltaTime();
4228         Если (GetType == ESortedActiveWaveGetType::QueryOnly || (GetType == ESortedActiveWaveGetType::PausedUpdate && !ActiveSound->bIsUISound))
4230           Записывает в UsedDeltaTime значение 0.0f
4233         Вызывает ActiveSound->CacheClosestListener()
4234         Вызывает ActiveSound->UpdateWaveInstances(WaveInstances, UsedDeltaTime)
4235         Вызывает ActiveSound->UpdateInterfaceParameters(Listeners)
4241 Если (GetType != ESortedActiveWaveGetType::QueryOnly)
4243   Вызывает UpdateConcurrency(WaveInstances, ActiveSoundsCopy)
4246 Объявляет — int32 FirstActiveIndex = 0;
4248 Если (WaveInstances.Num() > 0)
4251   Операция — struct FCompareFWaveInstanceByPlayPriority { FORCEINLINE bool operator()(const FWaveInstance& A, const FWaveInstance& B) const { return A.GetVolumeWeightedPriority() < B.GetVolumeWeightedPriority(); } }
4260   Вызывает WaveInstances.Sort(FCompareFWaveInstanceByPlayPriority())
4263   Если (EnableRelativeRenderCostVoiceLimitCVar)
4266     Объявляет — float RemainingRenderCost = (float)GetMaxChannels();
4268     Записывает в FirstActiveIndex значение WaveInstances.Num()
4269     Перебор — for (const FWaveInstance* WaveInstance : ReverseIterate(WaveInstances))
4271       Обновляет RemainingRenderCost операцией -= с WaveInstance->GetRelativeRenderCost()
4273       Если (RemainingRenderCost >= 0.f)
4275         Операция — FirstActiveIndex--
4277       Иначе
4279         Выходит из ближайшего цикла или switch — break;
4283   Иначе
4286     Объявляет — int32 CurrentMaxChannels = GetMaxChannels();
4287     Записывает в FirstActiveIndex значение FMath::Max(WaveInstances.Num() - CurrentMaxChannels, 0)
4291 Возвращает FirstActiveIndex
```

<a id="sym-1317584"></a>

## FAudioDevice::GetSortedActiveWaveInstances::FCompareFWaveInstanceByPlayPriority::operator ()

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4253 · function

```
bool FAudioDevice::GetSortedActiveWaveInstances::FCompareFWaveInstanceByPlayPriority::operator ()(const FWaveInstance & A,const FWaveInstance & B) const
```

AST · строки 4253–4256

```
4255 Возвращает A.GetVolumeWeightedPriority() < B.GetVolumeWeightedPriority()
```

<a id="sym-1317585"></a>

## FAudioDevice::UpdateActiveSoundPlaybackTime

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4294 · function

```
void FAudioDevice::UpdateActiveSoundPlaybackTime(bool bIsGameTicking)
```

AST · строки 4294–4375

```
4296 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
4297   Объявляет — auto ShouldSendIsAliveTraceMessage = [](const FActiveSound& ActiveSound, const float DeltaTime) -> bool { if (ActiveSound.IsPlayingAudio()) { // Send a ping to Audio Insights every second to confirm the sound is still playing. // This is to ensure long duration sounds (such as ambiences) will still appear in snapshot files if their start action was before the snapshot start return FMath::Floor(ActiveSound.PlaybackTimeUnscaled + DeltaTime) - FMath::Floor(ActiveSound.PlaybackTimeUnscaled) > 0.0f; } return false; };
4310 Если (bIsGameTicking)
4312   Объявляет — const float DeltaTime = GetDeviceDeltaTime();
4314   Перебор — for (FActiveSound* ActiveSound : ActiveSounds)
4316     Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
4317       Если (ShouldSendIsAliveTraceMessage(*ActiveSound, DeltaTime))
4319         Вызывает SendSoundIsAlivePingTraceMessage(*ActiveSound)
4324     Объявляет — const float DeltaTimePitchCorrected = DeltaTime * ActiveSound->MinCurrentPitch;
4326     Обновляет ActiveSound->PlaybackTime операцией += с DeltaTimePitchCorrected
4327     Обновляет ActiveSound->PlaybackTimeUnscaled операцией += с DeltaTime
4328     Обновляет ActiveSound->PlaybackTimeNonVirtualized операцией += с DeltaTimePitchCorrected
4331 Иначе
4331   Если (GIsEditor)
4333     Объявляет — const float DeltaTime = GetDeviceDeltaTime();
4335     Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED && WITH_EDITOR
4336       Обновляет SoundIsAlivePingTimeSec операцией += с DeltaTime
4338       Объявляет — const bool bSendIsAlivePing = SoundIsAlivePingTimeSec >= SoundIsAlivePingWaitTimeSec;
4340       Если (bSendIsAlivePing)
4342         Записывает в SoundIsAlivePingTimeSec значение 0.0f
4346     Перебор — for (FActiveSound* ActiveSound : ActiveSounds)
4348       Если (ActiveSound->bIsPreviewSound)
4350         Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
4351           Если (ShouldSendIsAliveTraceMessage(*ActiveSound, DeltaTime))
4353             Вызывает SendSoundIsAlivePingTraceMessage(*ActiveSound)
4358         Объявляет — const float DeltaTimePitchCorrected = DeltaTime * ActiveSound->MinCurrentPitch;
4359         Обновляет ActiveSound->PlaybackTime операцией += с DeltaTimePitchCorrected
4360         Обновляет ActiveSound->PlaybackTimeUnscaled операцией += с DeltaTime
4361         Обновляет ActiveSound->PlaybackTimeNonVirtualized операцией += с DeltaTimePitchCorrected
4363       Иначе
4365         Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED && WITH_EDITOR
4366           Если (bSendIsAlivePing && ActiveSound->IsPlayingAudio())
4368             Вызывает SendSoundIsAlivePingTraceMessage(*ActiveSound)
```

<a id="sym-1317586"></a>

## FAudioDevice::UpdateActiveSoundPlaybackTime::__anon194c98ba2102

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4298 · function

```
bool FAudioDevice::UpdateActiveSoundPlaybackTime::__anon194c98ba2102(const FActiveSound& ActiveSound, const float DeltaTime)
```

Лямбда AST · строки 4298–4307

```
4297 Захват лямбды — []
4299 Если (ActiveSound.IsPlayingAudio())
4303   Возвращает FMath::Floor(ActiveSound.PlaybackTimeUnscaled + DeltaTime) - FMath::Floor(ActiveSound.PlaybackTimeUnscaled) > 0.0f
4306 Возвращает false
```

<a id="sym-1317587"></a>

## FAudioDevice::StopOldestStoppingSource

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4377 · function

```
void FAudioDevice::StopOldestStoppingSource()
```

AST · строки 4377–4453

```
4379 Вызывает check(!FreeSources.Num())
4381 Объявляет — FSoundSource* LowestPriStoppingSource = nullptr;
4382 Объявляет — FSoundSource* LowestPriSource = nullptr;
4383 Объявляет — FSoundSource* LowestPriNonLoopingSource = nullptr;
4385 Перебор — for (FSoundSource* Source : Sources)
4388   Если (Source->IsStopping())
4390     Если (!LowestPriStoppingSource)
4392       Записывает в LowestPriStoppingSource значение Source
4394     Иначе
4396       Если (Source->WaveInstance->GetVolumeWeightedPriority() < LowestPriStoppingSource->WaveInstance->GetVolumeWeightedPriority())
4398         Записывает в LowestPriStoppingSource значение Source
4402   Иначе
4402     Если (Source->WaveInstance)
4405       Если (Source->WaveInstance->LoopingMode != ELoopingMode::LOOP_Forever && !Source->WaveInstance->bIsUISound)
4407         Если (!LowestPriNonLoopingSource)
4409           Записывает в LowestPriNonLoopingSource значение Source
4411         Иначе
4413           Если (Source->WaveInstance->GetVolumeWeightedPriority() < LowestPriNonLoopingSource->WaveInstance->GetVolumeWeightedPriority())
4415             Записывает в LowestPriNonLoopingSource значение Source
4422       Если (!LowestPriSource)
4424         Записывает в LowestPriSource значение Source
4426       Иначе
4428         Если (Source->WaveInstance->GetVolumeWeightedPriority() < LowestPriSource->WaveInstance->GetVolumeWeightedPriority())
4430           Записывает в LowestPriSource значение Source
4437 Если (LowestPriStoppingSource)
4439   Вызывает LowestPriStoppingSource->StopNow()
4442 Иначе
4442   Если (LowestPriNonLoopingSource)
4444     Вызывает LowestPriNonLoopingSource->StopNow()
4447   Иначе
4449     Вызывает check(LowestPriSource)
4450     Вызывает LowestPriSource->StopNow()
4452 Вызывает check(FreeSources.Num() > 0)
```

<a id="sym-1317588"></a>

## FAudioDevice::StopSources

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4455 · function

```
void FAudioDevice::StopSources(TArray<FWaveInstance * > & WaveInstances,int32 FirstActiveIndex)
```

AST · строки 4455–4539

```
4457 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioDevice_StopSources)
4459 Цикл — for (int32 InstanceIndex = FirstActiveIndex; InstanceIndex < WaveInstances.Num(); InstanceIndex++)
4461   Объявляет — FWaveInstance& WaveInstance = *WaveInstances[InstanceIndex];
4465   Записывает в WaveInstance.ActiveSound->bIsPlayingAudio значение true
4468   Если (FSoundSource* Source = WaveInstanceSourceMap.FindRef(&WaveInstance))
4470     Записывает в Source->LastUpdate значение CurrentTick
4473     Объявляет — float VolumeWeightedPriority = WaveInstance.GetVolumeWithDistanceAndOcclusionAttenuation() * WaveInstance.GetDynamicVolume();
4474     Если (VolumeWeightedPriority > 0.0f)
4476       Записывает в Source->LastHeardUpdate значение CurrentTick
4483 Цикл — for (int32 SourceIndex = 0; SourceIndex < Sources.Num(); SourceIndex++)
4485   Объявляет — FSoundSource* Source = Sources[SourceIndex];
4487   Если (FWaveInstance* WaveInstance = Source->WaveInstance)
4490     Если (WaveInstance->ShouldStopDueToMaxConcurrency() || Source->LastUpdate != CurrentTick)
4492       Если (!Source->IsStopping())
4494         Вызывает Source->Stop()
4496       Иначе
4499         Вызывает Source->Update()
4502     Иначе
4505       Вызывает Source->SetPauseManually(WaveInstance->bIsPaused)
4510       Если (Source->WaveInstance != nullptr)
4514         Вызывает Source->NotifyPlaybackData()
4515         Вызывает Source->Update()
4519     Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
4520       Вызывает Audio::FAudioDebugger::DrawDebugInfo(*Source)
4528 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < FirstActiveIndex; InstanceIndex++)
4530   Если (FWaveInstance* WaveInstance = WaveInstances[InstanceIndex])
4532     Вызывает WaveInstance->StopWithoutNotification()
4536 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
4537   Вызывает Audio::FAudioDebugger::UpdateAudibleInactiveSounds(FirstActiveIndex, WaveInstances)
```

<a id="sym-1317589"></a>

## FAudioDevice::StartSources

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4541 · function

```
void FAudioDevice::StartSources(TArray<FWaveInstance * > & WaveInstances,int32 FirstActiveIndex,bool bGameTicking)
```

AST · строки 4541–4683

```
4543 Вызывает check(IsInAudioThread())
4545 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioStartSources)
4546 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioDevice_StartSources)
4548 Объявляет — TArray<USoundWave*> StartingSoundWaves;
4551 Цикл — for (int32 InstanceIndex = FirstActiveIndex; InstanceIndex < WaveInstances.Num(); InstanceIndex++)
4553   Объявляет — FWaveInstance* WaveInstance = WaveInstances[InstanceIndex];
4555   Объявляет — USoundWave* WaveData = WaveInstance->WaveData;
4556   Если (!WaveData)
4558     Переходит к следующей итерации — continue;
4562   Объявляет — ESoundWavePrecacheState PrecacheState = WaveData->GetPrecacheState();
4563   Объявляет — const bool bIsSoundWaveStillLoading = WaveData->HasAnyFlags(RF_NeedLoad);
4564   Если (PrecacheState == ESoundWavePrecacheState::InProgress || (WaitForSoundWaveToLoadCvar && bIsSoundWaveStillLoading))
4566     Переходит к следующей итерации — continue;
4570   Если (!WaveInstance->ShouldStopDueToMaxConcurrency() && (bGameTicking || WaveInstance->bIsUISound))
4572     Объявляет — FSoundSource* Source = WaveInstanceSourceMap.FindRef(WaveInstance);
4573     Если (!Source)
4576       Если (!FreeSources.Num())
4578         Вызывает StopOldestStoppingSource()
4581       Вызывает check(FreeSources.Num())
4582       Записывает в Source значение FreeSources.Pop()
4583       Вызывает check(Source)
4585       Вызывает StartingSoundWaves.AddUnique(WaveData)
4588       Объявляет — bool bSuccess = false;
4589       Если (Source->PrepareForInitialization(WaveInstance))
4592         Записывает в bSuccess значение true
4595         Если (Source->IsPreparedToInit())
4598           Записывает в bSuccess значение Source->Init(WaveInstance)
4601           Если (bSuccess)
4604             Вызывает Source->SetPauseManually(Source->WaveInstance->bIsPaused)
4606             Вызывает check(Source->IsInitialized())
4607             Вызывает Source->Update()
4610             Если (!Source->IsPaused())
4612               Вызывает Source->Play()
4616         Иначе
4619           Вызывает UpdateUnpreparedSound(WaveInstance, bGameTicking)
4624       Если (bSuccess)
4627         Вызывает WaveInstanceSourceMap.Add(WaveInstance, Source)
4629       Иначе
4634         Вызывает UE_LOGF(LogAudio, Log, "Failed to start sound source for %ls", (WaveInstance->ActiveSound && WaveInstance->ActiveSound->Sound) ? *WaveInstance->ActiveSound->Sound->GetName() : TEXT("UNKNOWN") )
4635         Вызывает AddSoundToStop(WaveInstance->ActiveSound)
4636         Вызывает WaveInstance->StopWithoutNotification()
4637         Записывает в Source->WaveInstance значение nullptr
4638         Вызывает FreeSources.Add(Source)
4639         Вызывает WaveInstanceSourceMap.Remove(WaveInstance)
4642     Иначе
4644       Если (!Source->IsInitialized() && Source->IsPreparedToInit())
4647         Если (Source->Init(WaveInstance))
4649           Вызывает Source->Update()
4652           Вызывает check(Source->IsInitialized())
4655           Если (!Source->IsPaused())
4657             Вызывает Source->Play()
4660         Иначе
4663           Вызывает WaveInstance->StopWithoutNotification()
4664           Вызывает FreeSources.Add(Source)
4671 Вызывает DECLARE_CYCLE_STAT(TEXT("FGameThreadAudioTask.AddReferencedSoundWaves"), STAT_AudioAddReferencedSoundWaves, STATGROUP_TaskGraphTasks)
4674 Если (StartingSoundWaves.Num() > 0)
4676   Объявляет — FScopeLock AudioThreadReferenceLock(&AudioThreadReferenceCritSec);
4678   Перебор — for (USoundWave* SoundWave : StartingSoundWaves)
4680     Вызывает ReferencedSoundWaves_AudioThread.AddUnique(SoundWave)
```

<a id="sym-1317590"></a>

## FAudioDevice::UpdateReferencedSoundWaves

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4685 · function

```
void FAudioDevice::UpdateReferencedSoundWaves()
```

AST · строки 4685–4723

```
4688 Объявляет — FScopeLock AudioThreadReferenceLock(&AudioThreadReferenceCritSec);
4690 Перебор — for (USoundWave* SoundWave : ReferencedSoundWaves_AudioThread)
4692   Вызывает ReferencedSoundWaves.AddUnique(SoundWave)
4695 Вызывает ReferencedSoundWaves_AudioThread.Reset()
4702 Цикл — for (int32 i = ReferencedSoundWaves.Num() - 1; i >= 0; --i)
4704   Объявляет — USoundWave* Wave = ReferencedSoundWaves[i];
4705   Объявляет — bool bRemove = true;
4707   Если (Wave)
4709     Объявляет — const bool bIsPrecacheDone = (Wave->GetPrecacheState() == ESoundWavePrecacheState::Done);
4710     Объявляет — const bool bIsGeneratingAudio = Wave->IsGeneratingAudio();
4712     Если (!bIsPrecacheDone || bIsGeneratingAudio)
4714       Записывает в bRemove значение false
4718   Если (bRemove)
4720     Вызывает ReferencedSoundWaves.RemoveAtSwap(i, EAllowShrinking::No)
```

<a id="sym-1317591"></a>

## FAudioDevice::Update

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4725 · function

```
void FAudioDevice::Update(bool bGameTicking)
```

AST · строки 4725–4921

```
4727 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
4729 Если (IsInGameThread())
4731   Вызывает UpdateGameThread()
4734   Вызывает UpdateReferencedSoundWaves()
4737 Если (!IsInAudioThread())
4739   Вызывает check(IsInGameThread())
4741   Объявляет — FAudioDevice* AudioDevice = this;
4742   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, bGameTicking]() { AudioDevice->Update(bGameTicking); })
4748   Вызывает FAudioThread::ProcessAllCommands()
4750   Завершает вызов без значения
4753 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioDevic_Update)
4755 Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.AudioUpdateTime"), STAT_AudioUpdateTime, STATGROUP_AudioThreadCommands)
4756 Объявляет — FScopeCycleCounter AudioUpdateTimeCounter(GET_STATID(STAT_AudioUpdateTime));
4760 Цикл — for (int32 i = PrecachingSoundWaves.Num() - 1; i >= 0; --i)
4762   Объявляет — USoundWave* Wave = PrecachingSoundWaves[i];
4763   Если (Wave->CleanupDecompressor())
4765     Вызывает PrecachingSoundWaves.RemoveAtSwap(i, EAllowShrinking::No)
4769 Записывает в bIsStoppingVoicesEnabled значение !DisableStoppingVoicesCvar
4772 Записывает в PrimaryVolume значение GetTransientPrimaryVolume()
4774 Если (!DisableAppVolumeCvar)
4776   Обновляет PrimaryVolume операцией *= с FApp::GetVolumeMultiplier()
4781 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioDevice_UpdateDeviceTiming)
4784 Вызывает UpdateHardwareTiming()
4787 Вызывает UpdateDeviceDeltaTime()
4791 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioDevice_UpdateVirtualLoops)
4794 Объявляет — const bool bForceUpdate = false;
4795 Вызывает UpdateVirtualLoops(bForceUpdate)
4799 Записывает в bIsBakedAnalysisEnabled значение (BakedAnalysisEnabledCVar == 1)
4801 Если (bGameTicking)
4803   Вызывает GlobalPitchScale.Update(GetDeviceDeltaTime())
4807 Операция — CurrentTick++
4810 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioDevice_HandlePause)
4813 Вызывает HandlePause(bGameTicking)
4816 Вызывает UpdateAudioVolumeEffects()
4819 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioDevice_UpdateAudioEngineSubsystems)
4822 Вызывает UpdateAudioEngineSubsystems()
4825 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
4826   Если (GEngine)
4828     Если (FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager())
4830       Объявляет — TArray<UWorld*> Worlds = DeviceManager->GetWorldsUsingAudioDevice(DeviceID);
4831       Перебор — for (UWorld* World : Worlds)
4833         Если (World)
4835           Вызывает Audio::FAudioDebugger::DrawDebugInfo(*World, Listeners)
4843 Вызывает UpdateSoundClassProperties(GetDeviceDeltaTime())
4846 Вызывает VirtualizeInactiveLoops()
4848 Вызывает ProcessingPendingActiveSoundStops()
4851 Если (Listeners.Num() != InverseListenerTransforms.Num())
4853   Вызывает InverseListenerTransforms.SetNum(Listeners.Num())
4856 Цикл — for (int32 ListenerIndex = 0; ListenerIndex < Listeners.Num(); ++ListenerIndex)
4860   Объявляет — const FListener& Listener = Listeners[ListenerIndex];
4861   Объявляет — FMatrix& InverseTransform = InverseListenerTransforms[ListenerIndex];
4863   Объявляет — const FVector Up = Listener.GetUp();
4864   Объявляет — const FVector Right = Listener.GetFront();
4865   Записывает в InverseTransform значение FMatrix(Up, Right, Up ^ Right, Listener.Transform.GetTranslation()).Inverse()
4866   Вызывает ensure(!InverseTransform.ContainsNaN())
4869 Объявляет — int32 FirstActiveIndex = INDEX_NONE;
4871 Если (Sources.Num())
4873   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioDevice_UpdateSources)
4876   Цикл — for (int32 SourceIndex = 0; SourceIndex < Sources.Num(); SourceIndex++)
4879     Если (Sources[ SourceIndex ]->IsFinished())
4881       Вызывает Sources[ SourceIndex ]->Stop()
4886   Вызывает ActiveWaveInstances.Reset()
4887   Записывает в FirstActiveIndex значение GetSortedActiveWaveInstances(ActiveWaveInstances, (bGameTicking ? ESortedActiveWaveGetType::FullUpdate : ESortedActiveWaveGetType::PausedUpdate))
4890   Вызывает StopSources(ActiveWaveInstances, FirstActiveIndex)
4893   Вызывает StartSources(ActiveWaveInstances, FirstActiveIndex, bGameTicking)
4896   Вызывает UpdatePassiveSoundMixModifiers(ActiveWaveInstances, FirstActiveIndex)
4901   Вызывает UpdateActiveSoundPlaybackTime(bGameTicking)
4903   Объявляет — const int32 Channels = GetMaxChannels();
4904   Вызывает SET_DWORD_STAT(STAT_WaveInstances, ActiveWaveInstances.Num())
4905   Вызывает SET_DWORD_STAT(STAT_AudioSources, Sources.Num() - FreeSources.Num())
4906   Вызывает SET_DWORD_STAT(STAT_WavesDroppedDueToPriority, FMath::Max(ActiveWaveInstances.Num() - Sources.Num(), 0))
4907   Вызывает SET_DWORD_STAT(STAT_ActiveSounds, ActiveSounds.Num())
4908   Вызывает SET_DWORD_STAT(STAT_AudioVirtualLoops, VirtualLoops.Num())
4909   Вызывает SET_DWORD_STAT(STAT_AudioMaxChannels, Channels)
4910   Вызывает SET_DWORD_STAT(STAT_AudioMaxStoppingSources, NumStoppingSources)
4915 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioDevice_UpdateHardware)
4916 Вызывает UpdateHardware()
4920 Вызывает SendUpdateResultsToGameThread(FirstActiveIndex)
```

<a id="sym-1317592"></a>

## FAudioDevice::Update::__anon194c98ba2202

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4743 · function

```
FAudioDevice::Update::__anon194c98ba2202()
```

Лямбда AST · строки 4743–4745

```
4742 Захват лямбды — [AudioDevice, bGameTicking]
4744 Вызывает AudioDevice->Update(bGameTicking)
```

<a id="sym-1317593"></a>

## FAudioDevice::UpdateAudioVolumeEffects

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 4923 · function

```
void FAudioDevice::UpdateAudioVolumeEffects()
```

AST с фрагментами · строки 4923–5047

```
4925 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioDevice_UpdateAudioVolumeEffects)
4927 Объявляет — bool bHasVolumeSettings = false;
4928 Объявляет — FAudioVolumeSettings PlayerAudioVolumeSettings;
4929 Объявляет — bool bUsingDefaultReverb = true;
4931 Объявляет — FAudioVolumeSettings PreviousPlayerAudioVolumeSettings = CurrentAudioVolumeSettings;
4934 Перебор — for (FListener& Listener : Listeners)
4936   Объявляет — FAudioVolumeSettings NewPlayerAudioVolumeSettings;
4937   Вызывает GetAudioVolumeSettings(Listener.WorldID, Listener.Transform.GetLocation(), NewPlayerAudioVolumeSettings)
4939   Вызывает Listener.ApplyInteriorSettings(NewPlayerAudioVolumeSettings.AudioVolumeID, NewPlayerAudioVolumeSettings.InteriorSettings)
4940   Вызывает Listener.UpdateCurrentInteriorSettings()
4942   Если (!bHasVolumeSettings || (NewPlayerAudioVolumeSettings.AudioVolumeID > 0 && (bUsingDefaultReverb || NewPlayerAudioVolumeSettings.Priority > PlayerAudioVolumeSettings.Priority)))
4944     Записывает в bHasVolumeSettings значение true
4945     Записывает в PlayerAudioVolumeSettings значение NewPlayerAudioVolumeSettings
4947     Если (NewPlayerAudioVolumeSettings.AudioVolumeID > 0)
4949       Если (NewPlayerAudioVolumeSettings.ReverbSettings.bApplyReverb)
4951         Записывает в bUsingDefaultReverb значение false
4953       Иначе
4953         Если (GetDefaultAudioSettings(Listener.WorldID, NewPlayerAudioVolumeSettings.ReverbSettings, NewPlayerAudioVolumeSettings.InteriorSettings))
4956           Записывает в PlayerAudioVolumeSettings.ReverbSettings значение NewPlayerAudioVolumeSettings.ReverbSettings
4963 Вызывает ResetAudioVolumeProxyChangedState()
4966 Объявляет — bool bUpdateSubmixEffects = (PlayerAudioVolumeSettings.AudioVolumeID != CurrentAudioVolumeSettings.AudioVolumeID) || (PlayerAudioVolumeSettings.AudioVolumeID == CurrentAudioVolumeSettings.AudioVolumeID && PlayerAudioVolumeSettings.bChanged);
4971 Объявляет — FScopeLock AudioThreadReferenceLock(&AudioThreadReferenceCritSec);
4973 Записывает в CurrentAudioVolumeSettings значение PlayerAudioVolumeSettings
4975 Если (Effects)
4978   Если (bHasActivatedReverb && (HighestPriorityActivatedReverb_AudioThread.Priority > PlayerAudioVolumeSettings.Priority || bUsingDefaultReverb))
4980     Записывает в CurrentAudioVolumeSettings.ReverbSettings значение HighestPriorityActivatedReverb_AudioThread.ReverbSettings
4983   Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
4987     Объявляет — else if (bUsingDefaultReverb && !CurrentAudioVolumeSettings.ReverbSettings.bApplyReverb)
4989     Записывает в CurrentAudioVolumeSettings.ReverbSettings.bApplyReverb значение true
4990     Записывает в CurrentAudioVolumeSettings.ReverbSettings.ReverbEffect значение nullptr
4995   Если (CurrentAudioVolumeSettings.bChanged || (CurrentAudioVolumeSettings.ReverbSettings != PreviousPlayerAudioVolumeSettings.ReverbSettings))
4997     Вызывает Effects->SetReverbSettings(CurrentAudioVolumeSettings.ReverbSettings)
5001   Вызывает Effects->Update()
5004   Если (bUpdateSubmixEffects)
5007     Если (PreviousPlayerAudioVolumeSettings.SubmixOverrideSettings.Num() > 0)
5009       Перебор — for (FAudioVolumeSubmixOverrideSettings& OverrideSettings : PreviousPlayerAudioVolumeSettings.SubmixOverrideSettings)
5011         Вызывает ClearSubmixEffectChainOverride(OverrideSettings.Submix, OverrideSettings.CrossfadeTime)
5015     Если (CurrentAudioVolumeSettings.SubmixOverrideSettings.Num() > 0)
5017       Перебор — for (FAudioVolumeSubmixOverrideSettings& OverrideSettings : CurrentAudioVolumeSettings.SubmixOverrideSettings)
5019         Если (OverrideSettings.Submix && OverrideSettings.SubmixEffectChain.Num() > 0)
5022           Объявляет — FSoundEffectSubmixInitData InitData;
5023           Записывает в InitData.SampleRate значение GetSampleRate()
5025           Объявляет — TArray<FSoundEffectSubmixPtr> SubmixEffectPresetChainOverride;
5028           Перебор — for (USoundEffectSubmixPreset* SubmixEffectPreset : OverrideSettings.SubmixEffectChain)
5030             Если (SubmixEffectPreset)
5032               Записывает в InitData.ParentPresetUniqueId значение SubmixEffectPreset->GetUniqueID()
5034               Объявляет — TSoundEffectSubmixPtr SoundEffectSubmix = USoundEffectPreset::CreateInstance<FSoundEffectSubmixInitData, FSoundEffectSubmix>(InitData, *SubmixEffectPreset);
5035               Вызывает SoundEffectSubmix->SetEnabled(true)
5036               Вызывает SubmixEffectPresetChainOverride.Add(SoundEffectSubmix)
5040           Вызывает SetSubmixEffectChainOverride(OverrideSettings.Submix, SubmixEffectPresetChainOverride, OverrideSettings.CrossfadeTime)
```

<a id="sym-1317594"></a>

## FAudioDevice::UpdateAudioEngineSubsystems

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5049 · function

```
void FAudioDevice::UpdateAudioEngineSubsystems()
```

AST · строки 5049–5057

```
5051 Вызывает ForEachSubsystem<UAudioEngineSubsystem>([](UAudioEngineSubsystem* Subsystem){ if (Subsystem) { Subsystem->Update(); } })
```

<a id="sym-1317595"></a>

## FAudioDevice::UpdateAudioEngineSubsystems::__anon194c98ba2302

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5051 · function

```
FAudioDevice::UpdateAudioEngineSubsystems::__anon194c98ba2302(UAudioEngineSubsystem* Subsystem)
```

Лямбда AST · строки 5051–5056

```
5051 Захват лямбды — []
5052 Если (Subsystem)
5054   Вызывает Subsystem->Update()
```

<a id="sym-1317596"></a>

## FAudioDevice::SendSoundStartedTraceMessage

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5060 · function

```
void FAudioDevice::SendSoundStartedTraceMessage(const FActiveSound & InActiveSound) const
```

AST · строки 5060–5085

```
5062 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
5064 Если (bChannelEnabled)
5066   Объявляет — const TObjectPtr<UObject> SoundObjectPtr = Audio::Trace::Util::GetSoundObjectPointer(InActiveSound);
5067   Если (SoundObjectPtr == nullptr)
5069     Завершает вызов без значения
5072   Объявляет — const FString OwnerActorLabel = Audio::Trace::Util::GetOwnerActorLabel(InActiveSound);
5074   Операция — UE_TRACE_LOG(Audio, SoundStart, AudioChannel) << SoundStart.DeviceId(InActiveSound.AudioDevice->DeviceID) << SoundStart.Timestamp(FPlatformTime::Cycles64()) << SoundStart.PlayOrder(InActiveSound.PlayOrder) << SoundStart.AssetPath(*SoundObjectPtr->GetPathName()) << SoundStart.EventLogName(*Audio::Trace::EventLog::ID::SoundStart) << SoundStart.SoundClassName(*Audio::Trace::Util::GetSoundBaseAssetName(SoundObjectPtr->GetClass())) << SoundStart.ActorLabel(*Audio::Trace::Util::GetOwnerActorLabel(InActiveSound)) << SoundStart.ActorIconName(*Audio::Trace::Util::GetOwnerActorIconName(InActiveSound).ToString()) << SoundStart.AudioComponentName(*Audio::Trace::Util::GetAudioComponentName(InActiveSound))
```

<a id="sym-1317597"></a>

## FAudioDevice::SendSoundIsAlivePingTraceMessage

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5087 · function

```
void FAudioDevice::SendSoundIsAlivePingTraceMessage(const FActiveSound & InActiveSound) const
```

AST · строки 5087–5111

```
5089 Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
5091 Если (bChannelEnabled)
5093   Объявляет — const TObjectPtr<UObject> SoundObjectPtr = Audio::Trace::Util::GetSoundObjectPointer(InActiveSound);
5094   Если (SoundObjectPtr == nullptr)
5096     Завершает вызов без значения
5099   Объявляет — const FString SoundBaseAssetName = Audio::Trace::Util::GetSoundBaseAssetName(SoundObjectPtr->GetClass());
5100   Объявляет — const FString OwnerActorLabel = Audio::Trace::Util::GetOwnerActorLabel(InActiveSound);
5102   Операция — UE_TRACE_LOG(Audio, SoundIsAlivePing, AudioChannel) << SoundIsAlivePing.DeviceId(InActiveSound.AudioDevice->DeviceID) << SoundIsAlivePing.Timestamp(FPlatformTime::Cycles64()) << SoundIsAlivePing.PlayOrder(InActiveSound.PlayOrder) << SoundIsAlivePing.AssetPath(*SoundObjectPtr->GetPathName()) << SoundIsAlivePing.SoundClassName(*SoundBaseAssetName) << SoundIsAlivePing.ActorLabel(*OwnerActorLabel) << SoundIsAlivePing.AudioComponentName(*Audio::Trace::Util::GetAudioComponentName(InActiveSound))
```

<a id="sym-1317598"></a>

## FAudioDevice::AddPreRenderDelegate

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5114 · function

```
FDelegateHandle FAudioDevice::AddPreRenderDelegate(const FOnAudioDevicePreRender::FDelegate & InDelegate)
```

AST · строки 5114–5118

```
5116 Объявляет — FScopeLock LockCallbacks(&RenderStateCallbackListCritSec);
5117 Возвращает OnAudioDevicePreRender.Add(InDelegate)
```

<a id="sym-1317599"></a>

## FAudioDevice::RemovePreRenderDelegate

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5120 · function

```
bool FAudioDevice::RemovePreRenderDelegate(const FDelegateHandle & InHandle)
```

AST · строки 5120–5124

```
5122 Объявляет — FScopeLock LockCallbacks(&RenderStateCallbackListCritSec);
5123 Возвращает OnAudioDevicePreRender.Remove(InHandle)
```

<a id="sym-1317600"></a>

## FAudioDevice::NotifyAudioDevicePreRender

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5126 · function

```
void FAudioDevice::NotifyAudioDevicePreRender(const FAudioDeviceRenderInfo & InInfo)
```

AST · строки 5126–5130

```
5128 Объявляет — FScopeLock LockCallbacks(&RenderStateCallbackListCritSec);
5129 Вызывает OnAudioDevicePreRender.Broadcast(InInfo)
```

<a id="sym-1317601"></a>

## FAudioDevice::AddPostRenderDelegate

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5132 · function

```
FDelegateHandle FAudioDevice::AddPostRenderDelegate(const FOnAudioDevicePostRender::FDelegate & InDelegate)
```

AST · строки 5132–5136

```
5134 Объявляет — FScopeLock LockCallbacks(&RenderStateCallbackListCritSec);
5135 Возвращает OnAudioDevicePostRender.Add(InDelegate)
```

<a id="sym-1317602"></a>

## FAudioDevice::RemovePostRenderDelegate

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5138 · function

```
bool FAudioDevice::RemovePostRenderDelegate(const FDelegateHandle & InHandle)
```

AST · строки 5138–5142

```
5140 Объявляет — FScopeLock LockCallbacks(&RenderStateCallbackListCritSec);
5141 Возвращает OnAudioDevicePostRender.Remove(InHandle)
```

<a id="sym-1317603"></a>

## FAudioDevice::NotifyAudioDevicePostRender

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5144 · function

```
void FAudioDevice::NotifyAudioDevicePostRender(const FAudioDeviceRenderInfo & InInfo)
```

AST · строки 5144–5148

```
5146 Объявляет — FScopeLock LockCallbacks(&RenderStateCallbackListCritSec);
5147 Вызывает OnAudioDevicePostRender.Broadcast(InInfo)
```

<a id="sym-1317604"></a>

## FAudioDevice::SendUpdateResultsToGameThread

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5150 · function

```
void FAudioDevice::SendUpdateResultsToGameThread(const int32 FirstActiveIndex)
```

AST · строки 5150–5174

```
5152 Вызывает DECLARE_CYCLE_STAT(TEXT("FGameThreadAudioTask.AudioSendResults"), STAT_AudioSendResults, STATGROUP_TaskGraphTasks)
5154 Объявляет — const Audio::FDeviceId AudioDeviceID = DeviceID;
5155 Объявляет — UReverbEffect* ReverbEffect = Effects ? Effects->GetCurrentReverbEffect() : nullptr;
5156 Вызывает FAudioThread::RunCommandOnGameThread([AudioDeviceID, ReverbEffect]() { // At shutdown, GEngine may already be null if (GEngine) { if (FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager()) { if (FAudioDeviceHandle AudioDevice = AudioDeviceManager->GetAudioDevice(AudioDeviceID)) { AudioDevice->CurrentReverbEffect = ReverbEffect; } } } }, GET_STATID(STAT_AudioSendResults))
5171 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
5172   Вызывает Audio::FAudioDebugger::SendUpdateResultsToGameThread(*this, FirstActiveIndex)
```

<a id="sym-1317605"></a>

## FAudioDevice::SendUpdateResultsToGameThread::__anon194c98ba2402

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5157 · function

```
FAudioDevice::SendUpdateResultsToGameThread::__anon194c98ba2402()
```

Лямбда AST · строки 5157–5169

```
5156 Захват лямбды — [AudioDeviceID, ReverbEffect]
5159 Если (GEngine)
5161   Если (FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager())
5163     Если (FAudioDeviceHandle AudioDevice = AudioDeviceManager->GetAudioDevice(AudioDeviceID))
5165       Записывает в AudioDevice->CurrentReverbEffect значение ReverbEffect
```

<a id="sym-1317606"></a>

## FAudioDevice::StopAllSounds

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5176 · function

```
void FAudioDevice::StopAllSounds(bool bShouldStopUISounds)
```

AST · строки 5176–5227

```
5178 Если (!IsInAudioThread())
5180   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.StopAllSounds"), STAT_AudioStopAllSounds, STATGROUP_AudioThreadCommands)
5182   Вызывает FAudioThread::RunCommandOnAudioThread([this, bShouldStopUISounds]() { StopAllSounds(bShouldStopUISounds); }, GET_STATID(STAT_AudioStopAllSounds))
5187   Завершает вызов без значения
5190 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
5191   Вызывает Audio::Trace::EventLog::SendEvent(DeviceID, Audio::Trace::EventLog::ID::StopAllRequested)
5194 Цикл — for (int32 SoundIndex=ActiveSounds.Num() - 1; SoundIndex >= 0; --SoundIndex)
5196   Объявляет — FActiveSound* ActiveSound = ActiveSounds[SoundIndex];
5198   Если (bShouldStopUISounds)
5200     Вызывает AddSoundToStop(ActiveSound)
5203   Иначе
5203     Если (!ActiveSound->bIsUISound)
5208       Цикл — for (auto WaveInstanceIt(ActiveSound->WaveInstances.CreateConstIterator()); WaveInstanceIt; ++WaveInstanceIt)
5210         Объявляет — FWaveInstance* WaveInstance = WaveInstanceIt.Value();
5211         Если (WaveInstance && !WaveInstance->bIsUISound)
5213           Вызывает AddSoundToStop(ActiveSound)
5214           Выходит из ближайшего цикла или switch — break;
5220 Перебор — for (AudioDeviceUtils::FVirtualLoopPair& Pair : VirtualLoops)
5222   Вызывает AddSoundToStop(Pair.Key)
5226 Вызывает ProcessingPendingActiveSoundStops()
```

<a id="sym-1317607"></a>

## FAudioDevice::StopAllSounds::__anon194c98ba2502

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5183 · function

```
FAudioDevice::StopAllSounds::__anon194c98ba2502()
```

Лямбда AST · строки 5183–5185

```
5182 Захват лямбды — [this, bShouldStopUISounds]
5184 Вызывает StopAllSounds(bShouldStopUISounds)
```

<a id="sym-1317608"></a>

## FAudioDevice::InitializePluginListeners

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5229 · function

```
void FAudioDevice::InitializePluginListeners(UWorld * World)
```

AST с фрагментами · строки 5229–5240

```
5231 Вызывает check(IsInGameThread())
5232 Вызывает check(!bPluginListenersInitialized)
5234 Вложенное определение — AUDIO_SPATIALIZATION_PLUGIN_LLM_SCOPE
```

<a id="sym-1317609"></a>

## FAudioDevice::NotifyPluginListenersWorldChanged

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5242 · function

```
void FAudioDevice::NotifyPluginListenersWorldChanged(UWorld * World)
```

AST с фрагментами · строки 5242–5252

```
5244 Вызывает check(IsInGameThread())
5246 Вложенное определение — AUDIO_SPATIALIZATION_PLUGIN_LLM_SCOPE
```

<a id="sym-1317610"></a>

## FAudioDevice::AddNewActiveSound

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5254 · function

```
void FAudioDevice::AddNewActiveSound(const FActiveSound & ActiveSound,const TArray<FAudioParameter> * InDefaultParams,const FString * EventLogID)
```

AST · строки 5254–5265

```
5256 Объявляет — TArray<FAudioParameter> Params;
5257 Если (InDefaultParams)
5259   Вызывает Params.Append(*InDefaultParams)
5262 Объявляет — TSharedRef<FActiveSound> NewUniqueActiveSound = MakeShared<FActiveSound>(ActiveSound);
5264 Вызывает AddNewActiveSound(NewUniqueActiveSound, MoveTemp(Params), EventLogID)
```

<a id="sym-1317611"></a>

## FAudioDevice::AddNewActiveSound

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5267 · function

```
void FAudioDevice::AddNewActiveSound(TSharedRef<FActiveSound> ActiveSound,TArray<FAudioParameter> && InDefaultParams,const FString * EventLogID)
```

AST · строки 5267–5282

```
5269 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
5270   Если (EventLogID)
5272     Вызывает Audio::Trace::EventLog::SendActiveSoundEvent(ActiveSound.Get(), *EventLogID)
5276 Если (USoundBase* Sound = ActiveSound.Get().GetSound())
5278   Вызывает Sound->InitResources()
5280 Вызывает AddNewActiveSoundInternal(ActiveSound, MoveTemp(InDefaultParams))
```

<a id="sym-1317612"></a>

## FAudioDevice::AddNewActiveSound

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5284 · function

```
void FAudioDevice::AddNewActiveSound(const FActiveSound & NewActiveSound,TArray<FAudioParameter> && InDefaultParams)
```

AST · строки 5284–5290

```
5287 Объявляет — TSharedRef<FActiveSound> NewUniqueActiveSound = MakeShared<FActiveSound>(NewActiveSound);
5289 Вызывает AddNewActiveSound(NewUniqueActiveSound, MoveTemp(InDefaultParams))
```

<a id="sym-1317613"></a>

## FAudioDevice::AddNewActiveSoundInternal

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5292 · function

```
void FAudioDevice::AddNewActiveSoundInternal(TSharedRef<FActiveSound> NewActiveSound,TArray<FAudioParameter> && InDefaultParams,FAudioVirtualLoop * InVirtualLoopToRetrigger)
```

AST · строки 5292–5310

```
5294 Если (!IsInAudioThread())
5296   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.AddNewActiveSound"), STAT_AudioAddNewActiveSound, STATGROUP_AudioThreadCommands)
5298   Вызывает checkf(nullptr == InVirtualLoopToRetrigger, TEXT("Virtual loops can only be retrigger from the audio thread"))
5300   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice = this, NewActiveSound = MoveTemp(NewActiveSound), DefaultParams = MoveTemp(InDefaultParams)]() mutable { AudioDevice->AddNewActiveSoundInternal(NewActiveSound, MoveTemp(DefaultParams)); }, GET_STATID(STAT_AudioAddNewActiveSound))
5305   Завершает вызов без значения
5308 Вызывает AddNewActiveSoundInternal(NewActiveSound.Get(), MoveTemp(InDefaultParams), InVirtualLoopToRetrigger)
```

<a id="sym-1317614"></a>

## FAudioDevice::AddNewActiveSoundInternal::__anon194c98ba2602

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5301 · function

```
FAudioDevice::AddNewActiveSoundInternal::__anon194c98ba2602()
```

Лямбда AST · строки 5301–5303

```
5300 Захват лямбды — [AudioDevice = this, NewActiveSound = MoveTemp(NewActiveSound), DefaultParams = MoveTemp(InDefaultParams)]
5302 Вызывает AudioDevice->AddNewActiveSoundInternal(NewActiveSound, MoveTemp(DefaultParams))
```

<a id="sym-1317615"></a>

## FAudioDevice::AddNewActiveSoundInternal

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5312 · function

```
void FAudioDevice::AddNewActiveSoundInternal(const FActiveSound & InNewActiveSound,TArray<FAudioParameter> && InDefaultParams,FAudioVirtualLoop * InVirtualLoopToRetrigger)
```

AST · строки 5312–5515

```
5314 Вызывает LLM_SCOPE(ELLMTag::AudioMisc)
5316 Если (!IsInAudioThread())
5318   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.AddNewActiveSound"), STAT_AudioAddNewActiveSound, STATGROUP_AudioThreadCommands)
5320   Вызывает checkf(nullptr == InVirtualLoopToRetrigger, TEXT("Virtual loops can only be retrigger from the audio thread"))
5322   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice = this, InNewActiveSound, DefaultParams = MoveTemp(InDefaultParams)]() mutable { AudioDevice->AddNewActiveSoundInternal(InNewActiveSound, MoveTemp(DefaultParams)); }, GET_STATID(STAT_AudioAddNewActiveSound))
5327   Завершает вызов без значения
5330 Объявляет — USoundBase* Sound = InNewActiveSound.GetSound();
5332 Если (Sound == nullptr || !Sound->IsPlayable())
5334   Вызывает ReportSoundFailedToStart(InNewActiveSound.AudioComponentID, InVirtualLoopToRetrigger)
5336   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
5337     Вызывает Audio::Trace::EventLog::SendActiveSoundEvent(InNewActiveSound, Audio::Trace::EventLog::ID::PlayFailedNotPlayable)
5340   Завершает вызов без значения
5343 Если (Sound->GetDuration() <= FMath::Max(0.0f, SoundDistanceOptimizationLengthCVar))
5347   Если (!SoundIsAudible(InNewActiveSound))
5349     Вызывает UE_LOGF(LogAudio, Log, "New ActiveSound not created for out of range Sound %ls", *InNewActiveSound.Sound->GetName())
5351     Вызывает ReportSoundFailedToStart(InNewActiveSound.AudioComponentID, InVirtualLoopToRetrigger)
5353     Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
5354       Вызывает Audio::Trace::EventLog::SendActiveSoundEvent(InNewActiveSound, Audio::Trace::EventLog::ID::PlayFailedOutOfRange)
5357     Завершает вызов без значения
5363 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5364   Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
5366     Объявляет — FString DebugSound;
5367     Если (AudioDeviceManager->GetDebugger().GetAudioDebugSound(DebugSound))
5370       Объявляет — FString SoundName;
5371       Вызывает InNewActiveSound.Sound->GetName(SoundName)
5372       Если (!SoundName.Contains(DebugSound))
5374         Вызывает ReportSoundFailedToStart(InNewActiveSound.AudioComponentID, InVirtualLoopToRetrigger)
5376         Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
5377           Вызывает Audio::Trace::EventLog::SendActiveSoundEvent(InNewActiveSound, Audio::Trace::EventLog::ID::PlayFailedDebugFiltered)
5380         Завершает вызов без значения
5387 Если (!InVirtualLoopToRetrigger)
5389   Объявляет — const bool bDoRangeCheck = true;
5390   Объявляет — FAudioVirtualLoop VirtualLoop;
5391   Если (FAudioVirtualLoop::Virtualize(InNewActiveSound, *this, bDoRangeCheck, VirtualLoop))
5393     Вызывает UE_LOGF(LogAudio, Verbose, "New ActiveSound %ls Virtualizing: Failed to pass initial audible range check", *Sound->GetName())
5394     Объявляет — constexpr bool bIsVirtualLoopRealizing = false;
5395     Вызывает InitSoundParams(VirtualLoop.GetActiveSound(), MoveTemp(InDefaultParams), bIsVirtualLoopRealizing)
5396     Вызывает AddVirtualLoop(VirtualLoop)
5397     Завершает вызов без значения
5402 Объявляет — FActiveSound* ActiveSound = nullptr;
5405 Вызывает SCOPE_CYCLE_COUNTER(STAT_AudioEvaluateConcurrency)
5408 Записывает в ActiveSound значение ConcurrencyManager.CreateNewActiveSound(InNewActiveSound, InVirtualLoopToRetrigger != nullptr)
5412 Если (!ActiveSound)
5414   Если (!InVirtualLoopToRetrigger)
5416     Объявляет — const bool bDoRangeCheck = false;
5417     Объявляет — FAudioVirtualLoop VirtualLoop;
5418     Если (FAudioVirtualLoop::Virtualize(InNewActiveSound, *this, bDoRangeCheck, VirtualLoop))
5420       Вызывает UE_LOGF(LogAudioConcurrency, Verbose, "New ActiveSound %ls Virtualizing: Failed to pass concurrency", *Sound->GetName())
5421       Объявляет — constexpr bool bIsVirtualLoopRealizing = false;
5422       Вызывает InitSoundParams(VirtualLoop.GetActiveSound(), MoveTemp(InDefaultParams), bIsVirtualLoopRealizing)
5423       Вызывает AddVirtualLoop(VirtualLoop)
5425     Иначе
5427       Вызывает ReportSoundFailedToStart(InNewActiveSound.GetAudioComponentID(), InVirtualLoopToRetrigger)
5429       Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
5430         Вызывает Audio::Trace::EventLog::SendActiveSoundEvent(InNewActiveSound, Audio::Trace::EventLog::ID::PlayFailedConcurrency)
5434   Завершает вызов без значения
5437 Вызывает check(ActiveSound->Sound == Sound)
5439 Если (GIsEditor)
5442   Если (const UWorld* World = InNewActiveSound.GetWorld())
5444     Обновляет ActiveSound->bIsPreviewSound операцией |= с (World->WorldType == EWorldType::EditorPreview)
5448 Объявляет — int32* PlayCount = Sound->CurrentPlayCount.Find(DeviceID);
5449 Если (!PlayCount)
5451   Записывает в PlayCount значение &Sound->CurrentPlayCount.Add(DeviceID)
5453 Операция — (*PlayCount)++
5455 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
5456   Вызывает UE_LOGF(LogAudio, VeryVerbose, "New ActiveSound %ls Comp: %ls Loc: %ls", *Sound->GetName(), *InNewActiveSound.GetAudioComponentName(), *InNewActiveSound.Transform.GetTranslation().ToString())
5460 Если (ActiveSound->IsOneShot())
5462   Операция — OneShotCount++
5466 Записывает в ActiveSound->bIsPlayingAudio значение true
5468 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
5469   Если (!ensureMsgf(ActiveSound->Sound->GetFName() != NAME_None, TEXT("AddNewActiveSound with DESTROYED sound %s. AudioComponent=%s. IsValid=%d. BeginDestroy=%d"), *ActiveSound->Sound->GetPathName(), *ActiveSound->GetAudioComponentName(), (int32)IsValid(ActiveSound->Sound), (int32)ActiveSound->Sound->HasAnyFlags(RF_BeginDestroyed)))
5475     Объявляет — static FName InvalidSoundName("DESTROYED_Sound");
5483 Если (InVirtualLoopToRetrigger)
5485   Объявляет — FActiveSound& VirtualActiveSound = InVirtualLoopToRetrigger->GetActiveSound();
5486   Вызывает AddSoundToStop(&VirtualActiveSound)
5488   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
5489     Вызывает Audio::Trace::EventLog::SendActiveSoundEvent(VirtualActiveSound, Audio::Trace::EventLog::ID::SoundRealized)
5493   Вызывает VirtualActiveSound.ClearAudioComponent()
5496   Если (ActiveSound->GetVirtualizationMode() == EVirtualizationMode::SeekRestart)
5498     Записывает в ActiveSound->SeekRestartTimes значение InVirtualLoopToRetrigger->GetEffectivePlaybackTimes()
5502 Вызывает InitSoundParams(*ActiveSound, MoveTemp(InDefaultParams), InVirtualLoopToRetrigger != nullptr /*bIsVirtualLoopRealzing*/)
5503 Вызывает ActiveSounds.Add(ActiveSound)
5504 Если (ActiveSound->GetAudioComponentID() > 0)
5506   Объявляет — TArray<FActiveSound*>& ActiveSoundArray = AudioComponentIDToActiveSoundMap.FindOrAdd(ActiveSound->GetAudioComponentID());
5507   Вызывает ActiveSoundArray.AddUnique(ActiveSound)
5510 Вызывает NotifySubsystemsActiveSoundCreated(*ActiveSound)
5512 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
5513   Вызывает SendSoundStartedTraceMessage(*ActiveSound)
```

<a id="sym-1317616"></a>

## FAudioDevice::AddNewActiveSoundInternal::__anon194c98ba2702

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5323 · function

```
FAudioDevice::AddNewActiveSoundInternal::__anon194c98ba2702()
```

Лямбда AST · строки 5323–5325

```
5322 Захват лямбды — [AudioDevice = this, InNewActiveSound, DefaultParams = MoveTemp(InDefaultParams)]
5324 Вызывает AudioDevice->AddNewActiveSoundInternal(InNewActiveSound, MoveTemp(DefaultParams))
```

<a id="sym-1317617"></a>

## FAudioDevice::InitSoundParams

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5517 · function

```
void FAudioDevice::InitSoundParams(FActiveSound & InOutActiveSound,TArray<FAudioParameter> InDefaultParams,bool bInIsVirtualLoopRealizing) const
```

AST · строки 5517–5549

```
5519 Вызывает check(IsInAudioThread())
5523 Если (!InOutActiveSound.InstanceTransmitter.IsValid())
5525   Объявляет — const USoundBase* Sound = InOutActiveSound.GetSound();
5526   Если (ensure(Sound))
5528     Объявляет — Audio::FParameterTransmitterInitParams TransmitterInitParams { Audio::GetTransmitterID(InOutActiveSound.GetAudioComponentID(), 0, InOutActiveSound.GetPlayOrder()), GetSampleRate(), MoveTemp(InDefaultParams), DeviceID };
5536     Записывает в InOutActiveSound.InstanceTransmitter значение Sound->CreateParameterTransmitter(MoveTemp(TransmitterInitParams))
5539 Иначе
5539   Если (bInIsVirtualLoopRealizing)
5543     Вызывает InOutActiveSound.InstanceTransmitter->OnRealizeVirtualizedActiveSound(MoveTemp(InDefaultParams))
5545   Иначе
5547     Вызывает InOutActiveSound.InstanceTransmitter->SetParameters(MoveTemp(InDefaultParams))
```

<a id="sym-1317618"></a>

## FAudioDevice::ReportSoundFailedToStart

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5551 · function

```
void FAudioDevice::ReportSoundFailedToStart(const uint64 AudioComponentID,FAudioVirtualLoop * VirtualLoop)
```

AST · строки 5551–5565

```
5553 Вызывает check(IsInAudioThread())
5555 Если (VirtualLoop)
5557   Объявляет — FActiveSound& VirtualActiveSound = VirtualLoop->GetActiveSound();
5558   Вызывает AddSoundToStop(&VirtualActiveSound)
5560 Иначе
5562   Объявляет — const bool bFailedToStart = true;
5563   Вызывает UAudioComponent::PlaybackCompleted(AudioComponentID, bFailedToStart)
```

<a id="sym-1317619"></a>

## FAudioDevice::RetriggerVirtualLoop

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5567 · function

```
void FAudioDevice::RetriggerVirtualLoop(FAudioVirtualLoop & VirtualLoopToRetrigger)
```

AST · строки 5567–5572

```
5569 Вызывает check(IsInAudioThread())
5571 Вызывает AddNewActiveSoundInternal(VirtualLoopToRetrigger.GetActiveSound(), { }, &VirtualLoopToRetrigger)
```

<a id="sym-1317620"></a>

## FAudioDevice::AddEnvelopeFollowerDelegate

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5574 · function

```
void FAudioDevice::AddEnvelopeFollowerDelegate(USoundSubmix * InSubmix,const FOnSubmixEnvelopeBP & OnSubmixEnvelopeBP)
```

Передаёт управление UE_LOGF с аргументами LogAudio, Error, "Envelope following submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.". Сам вызов записан как отдельная инструкция.

AST · строки 5574–5577

```
5576 Вызывает UE_LOGF(LogAudio, Error, "Envelope following submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.")
```

<a id="sym-1317621"></a>

## FAudioDevice::RemoveEnvelopeFollowerDelegate

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5579 · function

```
void FAudioDevice::RemoveEnvelopeFollowerDelegate(USoundSubmix * InSubmix,const FOnSubmixEnvelopeBP & OnSubmixEnvelopeBP)
```

Передаёт управление UE_LOGF с аргументами LogAudio, Error, "Envelope following submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.". Сам вызов записан как отдельная инструкция.

AST · строки 5579–5582

```
5581 Вызывает UE_LOGF(LogAudio, Error, "Envelope following submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.")
```

<a id="sym-1317622"></a>

## FAudioDevice::StartSpectrumAnalysis

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5584 · function

```
void FAudioDevice::StartSpectrumAnalysis(USoundSubmix * InSubmix,const FSoundSpectrumAnalyzerSettings & InSettings)
```

Передаёт управление UE_LOGF с аргументами LogAudio, Error, "Spectrum analysis of submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.". Сам вызов записан как отдельная инструкция.

AST · строки 5584–5587

```
5586 Вызывает UE_LOGF(LogAudio, Error, "Spectrum analysis of submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.")
```

<a id="sym-1317623"></a>

## FAudioDevice::StopSpectrumAnalysis

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5589 · function

```
void FAudioDevice::StopSpectrumAnalysis(USoundSubmix * InSubmix)
```

Передаёт управление UE_LOGF с аргументами LogAudio, Error, "Spectrum analysis of submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.". Сам вызов записан как отдельная инструкция.

AST · строки 5589–5592

```
5591 Вызывает UE_LOGF(LogAudio, Error, "Spectrum analysis of submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.")
```

<a id="sym-1317624"></a>

## FAudioDevice::GetMagnitudesForFrequencies

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5594 · function

```
void FAudioDevice::GetMagnitudesForFrequencies(USoundSubmix * InSubmix,const TArray<float> & InFrequencies,TArray<float> & OutMagnitudes)
```

Передаёт управление UE_LOGF с аргументами LogAudio, Error, "Spectrum analysis of submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.". Сам вызов записан как отдельная инструкция.

AST · строки 5594–5597

```
5596 Вызывает UE_LOGF(LogAudio, Error, "Spectrum analysis of submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.")
```

<a id="sym-1317625"></a>

## FAudioDevice::GetPhasesForFrequencies

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5599 · function

```
void FAudioDevice::GetPhasesForFrequencies(USoundSubmix * InSubmix,const TArray<float> & InFrequencies,TArray<float> & OutPhases)
```

Передаёт управление UE_LOGF с аргументами LogAudio, Error, "Spectrum analysis of submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.". Сам вызов записан как отдельная инструкция.

AST · строки 5599–5602

```
5601 Вызывает UE_LOGF(LogAudio, Error, "Spectrum analysis of submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.")
```

<a id="sym-1317626"></a>

## FAudioDevice::AddSpectralAnalysisDelegate

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5604 · function

```
void FAudioDevice::AddSpectralAnalysisDelegate(USoundSubmix * InSubmix,const FSoundSpectrumAnalyzerDelegateSettings & InDelegateSettings,const FOnSubmixSpectralAnalysisBP & OnSubmixSpectralAnalysisBP)
```

Передаёт управление UE_LOGF с аргументами LogAudio, Error, "Spectrum analysis of submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.". Сам вызов записан как отдельная инструкция.

AST · строки 5604–5607

```
5606 Вызывает UE_LOGF(LogAudio, Error, "Spectrum analysis of submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.")
```

<a id="sym-1317627"></a>

## FAudioDevice::RemoveSpectralAnalysisDelegate

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5609 · function

```
void FAudioDevice::RemoveSpectralAnalysisDelegate(USoundSubmix * InSubmix,const FOnSubmixSpectralAnalysisBP & OnSubmixSpectralAnalysisBP)
```

Передаёт управление UE_LOGF с аргументами LogAudio, Error, "Spectrum analysis of submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.". Сам вызов записан как отдельная инструкция.

AST · строки 5609–5612

```
5611 Вызывает UE_LOGF(LogAudio, Error, "Spectrum analysis of submixes only works with the audio mixer. Please run using -audiomixer or set INI file to use submix recording.")
```

<a id="sym-1317628"></a>

## FAudioDevice::AddVirtualLoop

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5614 · function

```
void FAudioDevice::AddVirtualLoop(const FAudioVirtualLoop & InVirtualLoop)
```

AST · строки 5614–5671

```
5616 Объявляет — FAudioVirtualLoop VirtualLoop = InVirtualLoop;
5618 Объявляет — FActiveSound& ActiveSound = VirtualLoop.GetActiveSound();
5619 Вызывает check(!VirtualLoops.Contains(&ActiveSound))
5621 Если (Audio::IParameterTransmitter* ParameterTransmitter = ActiveSound.GetTransmitter())
5623   Вызывает ParameterTransmitter->OnVirtualizeActiveSound()
5628 Объявляет — const int64 ComponentID = ActiveSound.GetAudioComponentID();
5629 Если (ComponentID > 0)
5631   Если (TArray<FActiveSound*>* ExistingSounds = AudioComponentIDToActiveSoundMap.Find(ComponentID))
5634     Цикл — for (int32 i = ExistingSounds->Num() - 1; i >= 0; --i)
5636       Объявляет — const FActiveSound* ExistingSound = (*ExistingSounds)[i];
5637       Если (ensure(ExistingSound))
5639         Вызывает UE_LOGF(LogAudio, Warning, "Attempting to add Sound '%ls' to ComponentID when map already contains ID for Sound '%ls'. " "Associated AudioComponent can only play a single sound instance at one time. This may indicate a leak of FActiveSounds.", ActiveSound.Sound ? *ActiveSound.Sound->GetName() : TEXT("N/A"), ExistingSound->Sound ? *ExistingSound->Sound->GetName() : TEXT("N/A") )
5644         Вызывает ExistingSounds->RemoveAtSwap(i, EAllowShrinking::No)
5647     Вызывает ExistingSounds->AddUnique(&ActiveSound)
5649   Иначе
5651     Объявляет — TArray<FActiveSound*>& NewActiveSoundArray = AudioComponentIDToActiveSoundMap.Add(ComponentID);
5652     Вызывает NewActiveSoundArray.Add(&ActiveSound)
5656 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
5657   Если (ActiveSound.Sound)
5659     Объявляет — const FVector Location = ActiveSound.Transform.GetLocation();
5660     Вызывает UE_LOGF(LogAudio, Verbose, "Adding virtual looping sound '%ls' at location %ls.", *ActiveSound.Sound->GetName(), *Location.ToCompactString())
5664 Вызывает VirtualLoops.Add(&ActiveSound, MoveTemp(VirtualLoop))
5666 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
5667   Вызывает Audio::Trace::EventLog::SendActiveSoundEvent(ActiveSound, Audio::Trace::EventLog::ID::SoundVirtualized)
5670 Вызывает NotifySubsystemsVirtualizedSoundCreated(ActiveSound)
```

<a id="sym-1317629"></a>

## FAudioDevice::RemoveVirtualLoop

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5673 · function

```
bool FAudioDevice::RemoveVirtualLoop(FActiveSound & InActiveSound)
```

AST · строки 5673–5707

```
5675 Вызывает check(IsInAudioThread())
5677 Если (FAudioVirtualLoop* VirtualLoop = VirtualLoops.Find(&InActiveSound))
5679   Вызывает check(InActiveSound.bIsStopping)
5681   Объявляет — const uint64 ComponentID = InActiveSound.GetAudioComponentID();
5682   Вызывает UAudioComponent::PlaybackCompleted(ComponentID, false)
5684   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
5685     Если (InActiveSound.Sound)
5687       Объявляет — const FVector Location = InActiveSound.Transform.GetLocation();
5688       Вызывает UE_LOGF(LogAudio, Verbose, "Removing virtual looping sound '%ls' with play order %d at location %ls.", *InActiveSound.Sound->GetName(), InActiveSound.GetPlayOrder(), *Location.ToCompactString())
5692   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
5693     Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
5694     Если (bChannelEnabled)
5696       Операция — UE_TRACE_LOG(Audio, VirtualLoopStopOrRealize, AudioChannel) << VirtualLoopStopOrRealize.DeviceId(static_cast<uint32>(DeviceID)) << VirtualLoopStopOrRealize.Timestamp(FPlatformTime::Cycles64()) << VirtualLoopStopOrRealize.PlayOrder(InActiveSound.GetPlayOrder())
5702   Вызывает VirtualLoops.Remove(&InActiveSound)
5703   Возвращает true
5706 Возвращает false
```

<a id="sym-1317630"></a>

## FAudioDevice::ProcessingPendingActiveSoundStops

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5709 · function

```
void FAudioDevice::ProcessingPendingActiveSoundStops(bool bForceDelete)
```

AST · строки 5709–5850

```
5711 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioDevice_PendingActiveSoundStops)
5715 Цикл — for (int32 i = PendingSoundsToDelete.Num() - 1; i >= 0; --i)
5717   Объявляет — FActiveSound* ActiveSound = PendingSoundsToDelete[i];
5718   Если (ActiveSound)
5720     Объявляет — uint32 NumSourcesStopped = 0;
5722     Объявляет — bool bDeleteActiveSound = false;
5723     Если (bForceDelete)
5725       Записывает в bDeleteActiveSound значение true
5727       Если (ActiveSound->IsStopping())
5730         Объявляет — bool bIsNowStopped = ActiveSound->UpdateStoppingSources(CurrentTick, true);
5731         Вызывает check(bIsNowStopped)
5734     Иначе
5734       Если (ActiveSound->IsStopping())
5737         Записывает в bDeleteActiveSound значение ActiveSound->UpdateStoppingSources(CurrentTick, false)
5740         Если (bDeleteActiveSound)
5743           Записывает в bDeleteActiveSound значение ActiveSound->CanDelete()
5746       Иначе
5746         Если (ActiveSound->CanDelete())
5748           Записывает в bDeleteActiveSound значение true
5751     Если (bDeleteActiveSound)
5753       Если (ActiveSound->bIsPreviewSound && bModulationInterfaceEnabled && ModulationInterface.IsValid())
5755         Вызывает ModulationInterface->OnAuditionEnd()
5757       Записывает в ActiveSound->bAsyncOcclusionPending значение false
5758       Вызывает PendingSoundsToDelete.RemoveAtSwap(i, EAllowShrinking::No)
5760       Если (Audio::IParameterTransmitter* Transmitter = ActiveSound->GetTransmitter())
5762         Вызывает Transmitter->OnDeleteActiveSound()
5764       Вызывает ActiveSound->ClearTransmitter()
5766       Вызывает NotifySubsystemsActiveSoundDeleting(*ActiveSound)
5767       Операция — delete ActiveSound
5772 Цикл с условием — while (PendingSoundsToStop.Num() > 0)
5775   Объявляет — TSet<FActiveSound*> PendingSoundsToStopCopy = PendingSoundsToStop;
5778   Перебор — for (FActiveSound* ActiveSound : PendingSoundsToStopCopy)
5780     Вызывает check(ActiveSound)
5781     Объявляет — bool bDeleteActiveSound = false;
5782     Объявляет — bool bWasVirtualized = false;
5787     Если (RemoveVirtualLoop(*ActiveSound))
5789       Записывает в bDeleteActiveSound значение true
5790       Записывает в bWasVirtualized значение true
5792     Иначе
5794       Вызывает ActiveSound->MarkPendingDestroy(bForceDelete)
5796       Объявляет — USoundBase* Sound = ActiveSound->GetSound();
5799       Если (Sound && !Sound->IsLooping())
5801         Операция — OneShotCount--
5804       Объявляет — const bool bIsStopping = ActiveSound->IsStopping();
5807       Если (bForceDelete || (ActiveSound->CanDelete() && !bIsStopping))
5809         Записывает в ActiveSound->bAsyncOcclusionPending значение false
5811         Записывает в bDeleteActiveSound значение true
5813       Иначе
5816         Вызывает PendingSoundsToDelete.AddUnique(ActiveSound)
5820     Если (bDeleteActiveSound)
5822       Если (Audio::IParameterTransmitter* Transmitter = ActiveSound->GetTransmitter())
5824         Вызывает Transmitter->OnDeleteActiveSound()
5826       Вызывает ActiveSound->ClearTransmitter()
5828       Если (bWasVirtualized)
5830         Вызывает NotifySubsystemsVirtualizedSoundDeleting(*ActiveSound)
5832       Иначе
5834         Вызывает NotifySubsystemsActiveSoundDeleting(*ActiveSound)
5839       Вызывает PendingSoundsToStop.Remove(ActiveSound)
5841       Операция — delete ActiveSound
5843     Иначе
5846       Вызывает PendingSoundsToStop.Remove(ActiveSound)
```

<a id="sym-1317631"></a>

## FAudioDevice::AddSoundToStop

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5852 · function

```
void FAudioDevice::AddSoundToStop(FActiveSound * SoundToStop)
```

AST · строки 5852–5883

```
5854 Вызывает check(IsInAudioThread())
5855 Вызывает check(SoundToStop)
5857 Объявляет — bool bAlreadyPending = false;
5858 Вызывает PendingSoundsToStop.Add(SoundToStop, &bAlreadyPending)
5859 Если (!bAlreadyPending)
5861   Объявляет — const bool bIsVirtual = VirtualLoops.Contains(SoundToStop);
5862   Если (bIsVirtual)
5864     Вызывает FAudioThread::RunCommandOnGameThread([AudioComponentID = SoundToStop->GetAudioComponentID()]() { if (UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(AudioComponentID)) { AudioComponent->SetIsVirtualized(false); } })
5872   Вызывает UnlinkActiveSoundFromComponent(*SoundToStop)
5874   Если (bIsVirtual)
5876     Записывает в SoundToStop->bIsStopping значение true
5878   Иначе
5880     Вызывает ConcurrencyManager.RemoveActiveSound(*SoundToStop)
```

<a id="sym-1317632"></a>

## FAudioDevice::AddSoundToStop::__anon194c98ba2802

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5865 · function

```
FAudioDevice::AddSoundToStop::__anon194c98ba2802()
```

Лямбда AST · строки 5865–5870

```
5864 Захват лямбды — [AudioComponentID = SoundToStop->GetAudioComponentID()]
5866 Если (UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(AudioComponentID))
5868   Вызывает AudioComponent->SetIsVirtualized(false)
```

<a id="sym-1317633"></a>

## FAudioDevice::IsPendingStop

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5885 · function

```
bool FAudioDevice::IsPendingStop(FActiveSound * ActiveSound)
```

AST · строки 5885–5891

```
5887 Вызывает check(IsInAudioThread())
5888 Вызывает check(ActiveSound)
5890 Возвращает PendingSoundsToStop.Contains(ActiveSound) || PendingSoundsToDelete.Contains(ActiveSound)
```

<a id="sym-1317634"></a>

## FAudioDevice::StopActiveSound

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5893 · function

```
void FAudioDevice::StopActiveSound(const uint64 AudioComponentID,const FString * EventLogID)
```

AST · строки 5893–5930

```
5895 Если (!IsInAudioThread())
5897   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.StopActiveSound"), STAT_AudioStopActiveSound, STATGROUP_AudioThreadCommands)
5899   Объявляет — FAudioDevice* AudioDevice = this;
5900   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, AudioComponentID, EventLogID]() { AudioDevice->StopActiveSound(AudioComponentID, EventLogID); }, GET_STATID(STAT_AudioStopActiveSound))
5905   Завершает вызов без значения
5908 Объявляет — const Audio::FDeviceId AudioDeviceID = DeviceID;
5910 Вызывает SendCommandToActiveSounds(AudioComponentID, [AudioDeviceID, EventLogID](FActiveSound& ActiveSound) { FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager(); if (AudioDeviceManager) { FAudioDeviceHandle AudioDevice = AudioDeviceManager->GetAudioDevice(AudioDeviceID); if (AudioDevice.IsValid()) { #if UE_AUDIO_PROFILERTRACE_ENABLED if (EventLogID) { Audio::Trace::EventLog::SendActiveSoundEvent(ActiveSound, *EventLogID); } #endif // UE_AUDIO_PROFILERTRACE_ENABLED AudioDevice->AddSoundToStop(&ActiveSound); } } })
```

<a id="sym-1317635"></a>

## FAudioDevice::StopActiveSound::__anon194c98ba2902

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5901 · function

```
FAudioDevice::StopActiveSound::__anon194c98ba2902()
```

Лямбда AST · строки 5901–5903

```
5900 Захват лямбды — [AudioDevice, AudioComponentID, EventLogID]
5902 Вызывает AudioDevice->StopActiveSound(AudioComponentID, EventLogID)
```

<a id="sym-1317636"></a>

## FAudioDevice::StopActiveSound::__anon194c98ba2a02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5911 · function

```
FAudioDevice::StopActiveSound::__anon194c98ba2a02(FActiveSound& ActiveSound)
```

Лямбда AST · строки 5911–5929

```
5910 Захват лямбды — [AudioDeviceID, EventLogID]
5912 Объявляет — FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager();
5914 Если (AudioDeviceManager)
5916   Объявляет — FAudioDeviceHandle AudioDevice = AudioDeviceManager->GetAudioDevice(AudioDeviceID);
5917   Если (AudioDevice.IsValid())
5919     Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
5920       Если (EventLogID)
5922         Вызывает Audio::Trace::EventLog::SendActiveSoundEvent(ActiveSound, *EventLogID)
5926     Вызывает AudioDevice->AddSoundToStop(&ActiveSound)
```

<a id="sym-1317637"></a>

## FAudioDevice::StopActiveSound

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5932 · function

```
void FAudioDevice::StopActiveSound(FActiveSound * ActiveSound,const FString * EventLogID)
```

AST · строки 5932–5944

```
5934 Вызывает check(IsInAudioThread())
5936 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
5937   Если (ActiveSound && EventLogID)
5939     Вызывает Audio::Trace::EventLog::SendActiveSoundEvent(*ActiveSound, *EventLogID)
5943 Вызывает AddSoundToStop(ActiveSound)
```

<a id="sym-1317638"></a>

## FAudioDevice::PauseActiveSound

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5946 · function

```
void FAudioDevice::PauseActiveSound(const uint64 AudioComponentID,const bool bInIsPaused)
```

AST · строки 5946–5972

```
5948 Вызывает check(IsInAudioThread())
5950 Объявляет — const Audio::FDeviceId AudioDeviceID = DeviceID;
5952 Вызывает SendCommandToActiveSounds(AudioComponentID, [bInIsPaused, AudioDeviceID](FActiveSound& ActiveSound) { ActiveSound.bIsPaused = bInIsPaused; #if UE_AUDIO_PROFILERTRACE_ENABLED if (GEngine) { FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager(); if (AudioDeviceManager) { FAudioDeviceHandle AudioDevice = AudioDeviceManager->GetAudioDevice(AudioDeviceID); if (AudioDevice.IsValid()) { Audio::Trace::EventLog::SendActiveSoundEvent(ActiveSound, bInIsPaused ? Audio::Trace::EventLog::ID::PauseSoundRequested : Audio::Trace::EventLog::ID::ResumeSoundRequested); } } } #endif // UE_AUDIO_PROFILERTRACE_ENABLED })
```

<a id="sym-1317639"></a>

## FAudioDevice::PauseActiveSound::__anon194c98ba2b02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5953 · function

```
FAudioDevice::PauseActiveSound::__anon194c98ba2b02(FActiveSound& ActiveSound)
```

Лямбда AST · строки 5953–5971

```
5952 Захват лямбды — [bInIsPaused, AudioDeviceID]
5954 Записывает в ActiveSound.bIsPaused значение bInIsPaused
5956 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
5957   Если (GEngine)
5959     Объявляет — FAudioDeviceManager* AudioDeviceManager = GEngine->GetAudioDeviceManager();
5961     Если (AudioDeviceManager)
5963       Объявляет — FAudioDeviceHandle AudioDevice = AudioDeviceManager->GetAudioDevice(AudioDeviceID);
5964       Если (AudioDevice.IsValid())
5966         Вызывает Audio::Trace::EventLog::SendActiveSoundEvent(ActiveSound, bInIsPaused ? Audio::Trace::EventLog::ID::PauseSoundRequested : Audio::Trace::EventLog::ID::ResumeSoundRequested)
```

<a id="sym-1317640"></a>

## FAudioDevice::NotifyActiveSoundOcclusionTraceDone

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5974 · function

```
void FAudioDevice::NotifyActiveSoundOcclusionTraceDone(FActiveSound * InActiveSound,bool bIsOccluded)
```

AST · строки 5974–5982

```
5977 Если (ActiveSounds.Contains(InActiveSound) || PendingSoundsToStop.Contains(InActiveSound) || PendingSoundsToDelete.Contains(InActiveSound))
5979   Записывает в InActiveSound->bIsOccluded значение bIsOccluded
5980   Записывает в InActiveSound->bAsyncOcclusionPending значение false
```

<a id="sym-1317641"></a>

## FAudioDevice::FindActiveSound

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 5984 · function

```
FActiveSound * FAudioDevice::FindActiveSound(const uint64 AudioComponentID)
```

AST · строки 5984–5998

```
5986 Вызывает ensure(IsInAudioThread())
5988 Если (TArray<FActiveSound*>* ActiveSoundsInComponent = AudioComponentIDToActiveSoundMap.Find(AudioComponentID))
5991   Если (!ActiveSoundsInComponent->IsEmpty())
5993     Возвращает (*ActiveSoundsInComponent)[0]
5997 Возвращает nullptr
```

<a id="sym-1317642"></a>

## FAudioDevice::SendCommandToActiveSounds

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6000 · function

```
void FAudioDevice::SendCommandToActiveSounds(uint64 InAudioComponentID,TUniqueFunction<void (FActiveSound &)> InFunc,const TStatId InStatId)
```

AST · строки 6000–6022

```
6002 Если (!IsInAudioThread())
6004   Вызывает FAudioThread::RunCommandOnAudioThread([this, InAudioComponentID, Func = MoveTemp(InFunc)]() mutable { SendCommandToActiveSounds(InAudioComponentID, MoveTemp(Func)); }, InStatId)
6008   Завершает вызов без значения
6013 Объявляет — const TArray<FActiveSound*> CachedActiveSounds = AudioComponentIDToActiveSoundMap.FindRef(InAudioComponentID);
6014 Перебор — for (FActiveSound* ActiveSound : CachedActiveSounds)
6017   Если (ensure(ActiveSound))
6019     Вызывает InFunc(*ActiveSound)
```

<a id="sym-1317643"></a>

## FAudioDevice::SendCommandToActiveSounds::__anon194c98ba2c02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6005 · function

```
FAudioDevice::SendCommandToActiveSounds::__anon194c98ba2c02()
```

Лямбда AST · строки 6005–6007

```
6004 Захват лямбды — [this, InAudioComponentID, Func = MoveTemp(InFunc)]
6006 Вызывает SendCommandToActiveSounds(InAudioComponentID, MoveTemp(Func))
```

<a id="sym-1317644"></a>

## FAudioDevice::CanHaveMultipleActiveSounds

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6024 · function

```
bool FAudioDevice::CanHaveMultipleActiveSounds(uint64 AudioComponentID) const
```

AST · строки 6024–6034

```
6026 Вызывает ensure(IsInAudioThread())
6028 Если (const bool* bCanHaveMultipleActiveSounds = AudioComponentIDToCanHaveMultipleActiveSoundsMap.Find(AudioComponentID))
6030   Возвращает *bCanHaveMultipleActiveSounds
6033 Возвращает false
```

<a id="sym-1317645"></a>

## FAudioDevice::SetCanHaveMultipleActiveSounds

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6036 · function

```
void FAudioDevice::SetCanHaveMultipleActiveSounds(uint64 InAudioComponentID,bool InCanHaveMultipleActiveSounds)
```

AST · строки 6036–6053

```
6038 Если (!IsInAudioThread())
6040   Вызывает FAudioThread::RunCommandOnAudioThread([this, ComponentID = InAudioComponentID, bNewValue = InCanHaveMultipleActiveSounds]() { SetCanHaveMultipleActiveSounds(ComponentID, bNewValue); })
6045   Завершает вызов без значения
6048 Объявляет — bool& bCanHaveMultipleActiveSounds = AudioComponentIDToCanHaveMultipleActiveSoundsMap.FindOrAdd(InAudioComponentID, InCanHaveMultipleActiveSounds);
6052 Обновляет bCanHaveMultipleActiveSounds операцией |= с InCanHaveMultipleActiveSounds
```

<a id="sym-1317646"></a>

## FAudioDevice::SetCanHaveMultipleActiveSounds::__anon194c98ba2d02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6041 · function

```
FAudioDevice::SetCanHaveMultipleActiveSounds::__anon194c98ba2d02()
```

Лямбда AST · строки 6041–6043

```
6040 Захват лямбды — [this, ComponentID = InAudioComponentID, bNewValue = InCanHaveMultipleActiveSounds]
6042 Вызывает SetCanHaveMultipleActiveSounds(ComponentID, bNewValue)
```

<a id="sym-1317647"></a>

## FAudioDevice::RemoveActiveSound

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6055 · function

```
void FAudioDevice::RemoveActiveSound(FActiveSound * ActiveSound)
```

AST · строки 6055–6091

```
6057 Вызывает check(IsInAudioThread())
6060 Объявляет — const uint64 ComponentID = ActiveSound->GetAudioComponentID();
6061 Вызывает UAudioComponent::PlaybackCompleted(ComponentID, false)
6063 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
6064   Объявляет — const bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(AudioChannel);
6065   Если (bChannelEnabled)
6067     Объявляет — const TObjectPtr<UObject> SoundObjectPtr = Audio::Trace::Util::GetSoundObjectPointer(*ActiveSound);
6068     Если (SoundObjectPtr)
6070       Операция — UE_TRACE_LOG(Audio, SoundStop, AudioChannel) << SoundStop.DeviceId(ActiveSound->AudioDevice->DeviceID) << SoundStop.Timestamp(FPlatformTime::Cycles64()) << SoundStop.PlayOrder(ActiveSound->PlayOrder) << SoundStop.AssetPath(*SoundObjectPtr->GetPathName()) << SoundStop.EventLogName(*Audio::Trace::EventLog::ID::SoundStop) << SoundStop.SoundClassName(*Audio::Trace::Util::GetSoundBaseAssetName(SoundObjectPtr->GetClass())) << SoundStop.ActorLabel(*Audio::Trace::Util::GetOwnerActorLabel(*ActiveSound)) << SoundStop.ActorIconName(*Audio::Trace::Util::GetOwnerActorIconName(*ActiveSound).ToString()) << SoundStop.AudioComponentName(*Audio::Trace::Util::GetAudioComponentName(*ActiveSound))
6084 Объявляет — const int32 NumRemoved = ActiveSounds.RemoveSwap(ActiveSound);
6085 Если (!ensureMsgf(NumRemoved > 0, TEXT("Attempting to remove an already removed ActiveSound '%s'"), ActiveSound->Sound ? *ActiveSound->Sound->GetName() : TEXT("N/A")))
6087   Завершает вызов без значения
6090 Вызывает check(NumRemoved == 1)
```

<a id="sym-1317648"></a>

## FAudioDevice::LocationIsAudible

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6093 · function

```
bool FAudioDevice::LocationIsAudible(const FVector & Location,const float MaxDistance) const
```

AST · строки 6093–6115

```
6095 Если (MaxDistance >= MaxWorldDistanceCVar)
6097   Возвращает true
6100 Объявляет — const bool bInAudioThread = IsInAudioThread();
6101 Объявляет — const bool bInGameThread = IsInGameThread();
6103 Вызывает check(bInAudioThread || bInGameThread)
6105 Объявляет — const int32 ListenerCount = bInAudioThread ? Listeners.Num() : ListenerProxies.Num();
6106 Цикл — for (int32 i = 0; i < ListenerCount; ++i)
6108   Если (LocationIsAudible(Location, i, MaxDistance))
6110     Возвращает true
6114 Возвращает false
```

<a id="sym-1317649"></a>

## FAudioDevice::LocationIsAudible

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6117 · function

```
bool FAudioDevice::LocationIsAudible(const FVector & Location,int32 ListenerIndex,float MaxDistance) const
```

AST · строки 6117–6133

```
6119 Если (MaxDistance >= MaxWorldDistanceCVar)
6121   Возвращает true
6124 Объявляет — FVector ListenerTranslation;
6125 Объявляет — const bool bAllowOverride = true;
6126 Если (ListenerIndex == INDEX_NONE || !GetListenerPosition(ListenerIndex, ListenerTranslation, bAllowOverride))
6128   Возвращает false
6131 Объявляет — const float MaxDistanceSquared = MaxDistance * MaxDistance;
6132 Возвращает (ListenerTranslation - Location).SizeSquared() < MaxDistanceSquared
```

<a id="sym-1317650"></a>

## FAudioDevice::GetDistanceToNearestListener

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6135 · function

```
float FAudioDevice::GetDistanceToNearestListener(const FVector & Location) const
```

AST · строки 6135–6144

```
6137 Объявляет — float DistSquared = 0.0f;
6138 Если (GetDistanceSquaredToNearestListener(Location, DistSquared))
6140   Возвращает FMath::Sqrt(DistSquared)
6143 Возвращает MaxWorldDistanceCVar
```

<a id="sym-1317651"></a>

## FAudioDevice::GetDistanceSquaredToListener

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6146 · function

```
bool FAudioDevice::GetDistanceSquaredToListener(const FVector & Location,int32 ListenerIndex,float & OutSqDistance) const
```

AST · строки 6146–6165

```
6148 Записывает в OutSqDistance значение TNumericLimits<float>::Max()
6149 Объявляет — const int32 ListenerCount = IsInAudioThread() ? Listeners.Num() : ListenerProxies.Num();
6151 Если (ListenerIndex >= ListenerCount)
6153   Возвращает false
6156 Объявляет — FVector ListenerTranslation;
6157 Объявляет — const bool bAllowOverride = true;
6158 Если (!GetListenerPosition(ListenerIndex, ListenerTranslation, bAllowOverride))
6160   Возвращает false
6163 Записывает в OutSqDistance значение (ListenerTranslation - Location).SizeSquared()
6164 Возвращает true
```

<a id="sym-1317652"></a>

## FAudioDevice::GetDistanceSquaredToNearestListener

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6167 · function

```
bool FAudioDevice::GetDistanceSquaredToNearestListener(const FVector & Location,float & OutSqDistance) const
```

AST · строки 6167–6185

```
6169 Записывает в OutSqDistance значение TNumericLimits<float>::Max()
6170 Объявляет — const bool bInAudioThread = IsInAudioThread();
6171 Объявляет — const bool bInGameThread = IsInGameThread();
6173 Вызывает check(bInAudioThread || bInGameThread)
6175 Объявляет — float DistSquared;
6176 Объявляет — const bool bAllowAttenuationOverrides = true;
6177 Если (FindClosestListenerIndex(Location, DistSquared, bAllowAttenuationOverrides) == INDEX_NONE)
6179   Записывает в OutSqDistance значение MaxWorldDistanceCVar
6180   Возвращает false
6183 Записывает в OutSqDistance значение DistSquared
6184 Возвращает true
```

<a id="sym-1317653"></a>

## FAudioDevice::GetMaxWorldDistance

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6187 · function

```
float FAudioDevice::GetMaxWorldDistance()
```

AST · строки 6187–6190

```
6189 Возвращает MaxWorldDistanceCVar
```

<a id="sym-1317654"></a>

## FAudioDevice::GetListenerPosition

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6192 · function

```
bool FAudioDevice::GetListenerPosition(int32 ListenerIndex,FVector & OutPosition,bool bAllowOverride) const
```

AST · строки 6192–6214

```
6194 Записывает в OutPosition значение FVector::ZeroVector
6195 Если (ListenerIndex == INDEX_NONE)
6197   Возвращает false
6200 Если (IsInAudioThread())
6202   Вызывает checkf(ListenerIndex < Listeners.Num(), TEXT("Listener Index %u out of range of available Listeners!"), ListenerIndex)
6203   Объявляет — const FListener& Listener = Listeners[ListenerIndex];
6204   Записывает в OutPosition значение Listener.GetPosition(bAllowOverride)
6205   Возвращает true
6207 Иначе
6209   Вызывает checkf(ListenerIndex < ListenerProxies.Num(), TEXT("Listener Index %u out of range of available Listeners!"), ListenerIndex)
6210   Объявляет — const FListenerProxy& Proxy = ListenerProxies[ListenerIndex];
6211   Записывает в OutPosition значение Proxy.GetPosition(bAllowOverride)
6212   Возвращает true
```

<a id="sym-1317655"></a>

## FAudioDevice::GetListenerTransform

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6216 · function

```
bool FAudioDevice::GetListenerTransform(int32 ListenerIndex,FTransform & OutTransform) const
```

AST · строки 6216–6242

```
6218 Вызывает OutTransform.SetIdentity()
6219 Если (ListenerIndex == INDEX_NONE)
6221   Возвращает false
6224 Если (IsInAudioThread())
6226   Если (ListenerIndex < Listeners.Num())
6228     Записывает в OutTransform значение Listeners[ListenerIndex].Transform
6229     Возвращает true
6232 Иначе
6234   Если (ListenerIndex < ListenerProxies.Num())
6236     Записывает в OutTransform значение ListenerProxies[ListenerIndex].Transform
6237     Возвращает true
6241 Возвращает false
```

<a id="sym-1317656"></a>

## FAudioDevice::GetListenerWorldID

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6244 · function

```
bool FAudioDevice::GetListenerWorldID(int32 ListenerIndex,uint32 & OutWorldID) const
```

AST · строки 6244–6270

```
6246 Записывает в OutWorldID значение INDEX_NONE
6247 Если (ListenerIndex == INDEX_NONE)
6249   Возвращает false
6252 Если (IsInAudioThread())
6254   Если (ListenerIndex < Listeners.Num())
6256     Записывает в OutWorldID значение Listeners[ListenerIndex].WorldID
6257     Возвращает true
6260 Иначе
6262   Если (ListenerIndex < ListenerProxies.Num())
6264     Записывает в OutWorldID значение ListenerProxies[ListenerIndex].WorldID
6265     Возвращает true
6269 Возвращает false
```

<a id="sym-1317657"></a>

## FAudioDevice::GetMaxDistanceAndFocusFactor

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6272 · function

```
void FAudioDevice::GetMaxDistanceAndFocusFactor(USoundBase * Sound,const UWorld * World,const FVector & Location,const FSoundAttenuationSettings * AttenuationSettingsToApply,float & OutMaxDistance,float & OutFocusFactor)
```

AST · строки 6272–6316

```
6274 Вызывает check(IsInGameThread())
6275 Вызывает check(Sound)
6277 Объявляет — const bool bHasAttenuationSettings = ShouldUseAttenuation(World) && AttenuationSettingsToApply;
6279 Записывает в OutFocusFactor значение 1.0f
6281 Если (bHasAttenuationSettings)
6283   Объявляет — FTransform SoundTransform;
6284   Вызывает SoundTransform.SetTranslation(Location)
6286   Записывает в OutMaxDistance значение AttenuationSettingsToApply->GetMaxDimension()
6287   Если (AttenuationSettingsToApply->AttenuationShape == EAttenuationShape::Box)
6289     Объявляет — static const float Sqrt2 = 1.4142135f;
6290     Обновляет OutMaxDistance операцией *= с Sqrt2
6293   Если (AttenuationSettingsToApply->bSpatialize && AttenuationSettingsToApply->bEnableListenerFocus)
6295     Объявляет — const int32 ClosestListenerIndex = FindClosestListenerIndex(SoundTransform);
6296     Если (ClosestListenerIndex == INDEX_NONE)
6298       Вызывает UE_LOGF(LogAudio, Warning, "Invalid ClosestListenerIndex. Sound max distance and focus factor calculation failed.")
6299       Завершает вызов без значения
6303     Объявляет — FAttenuationListenerData ListenerData = FAttenuationListenerData::Create(*this, ClosestListenerIndex, SoundTransform, *AttenuationSettingsToApply);
6305     Объявляет — float Azimuth = 0.0f;
6306     Объявляет — float AbsoluteAzimuth = 0.0f;
6307     Вызывает GetAzimuth(ListenerData, Azimuth, AbsoluteAzimuth)
6308     Записывает в OutFocusFactor значение GetFocusFactor(Azimuth, *AttenuationSettingsToApply)
6311 Иначе
6314   Записывает в OutMaxDistance значение Sound->GetMaxDistance()
```

<a id="sym-1317658"></a>

## FAudioDevice::SoundIsAudible

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6318 · function

```
bool FAudioDevice::SoundIsAudible(USoundBase * Sound,const UWorld * World,const FVector & Location,const FSoundAttenuationSettings * AttenuationSettingsToApply,float MaxDistance,float FocusFactor) const
```

AST · строки 6318–6337

```
6320 Вызывает check(IsInGameThread())
6322 Объявляет — const bool bHasAttenuationSettings = ShouldUseAttenuation(World) && AttenuationSettingsToApply;
6323 Объявляет — float DistanceScale = 1.0f;
6324 Если (bHasAttenuationSettings)
6327   Если (!AttenuationSettingsToApply->bAttenuate)
6329     Возвращает true
6332   Записывает в DistanceScale значение AttenuationSettingsToApply->GetFocusDistanceScale(GetGlobalFocusSettings(), FocusFactor)
6335 Записывает в DistanceScale значение FMath::Max(DistanceScale, 0.0001f)
6336 Возвращает LocationIsAudible(Location, MaxDistance / DistanceScale)
```

<a id="sym-1317659"></a>

## FAudioDevice::SoundIsAudible

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6339 · function

```
bool FAudioDevice::SoundIsAudible(const FActiveSound & NewActiveSound)
```

AST · строки 6339–6385

```
6341 Вызывает check(NewActiveSound.Sound)
6346 Если (NewActiveSound.Sound->HasAttenuationNode())
6348   Возвращает true
6351 Если (PlayWhenSilentEnabled() && (NewActiveSound.Sound->SupportsSubtitles() || (NewActiveSound.bHandleSubtitles && NewActiveSound.bHasExternalSubtitles)))
6353   Возвращает true
6356 Если (NewActiveSound.Sound->IsPlayWhenSilent())
6358   Возвращает true
6362 Объявляет — const FSoundAttenuationSettings& Attenuation = NewActiveSound.AttenuationSettings;
6363 Объявляет — const bool bHasFocusScaling = Attenuation.FocusDistanceScale != 1.0f || Attenuation.NonFocusDistanceScale != 1.0f;
6364 Если (!NewActiveSound.bHasAttenuationSettings || (NewActiveSound.bHasAttenuationSettings && (!Attenuation.bAttenuate || bHasFocusScaling)))
6367   Возвращает true
6372 Объявляет — const FGlobalFocusSettings& FocusSettings = GetGlobalFocusSettings();
6373 Если (FocusSettings.FocusDistanceScale != 1.0f || FocusSettings.NonFocusDistanceScale != 1.0f)
6375   Возвращает true
6378 Объявляет — const float ApparentMaxDistance = NewActiveSound.MaxDistance * NewActiveSound.FocusData.DistanceScale;
6379 Если (LocationIsAudible(NewActiveSound.Transform.GetLocation(), ApparentMaxDistance))
6381   Возвращает true
6384 Возвращает false
```

<a id="sym-1317660"></a>

## FAudioDevice::FindClosestListenerIndex

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6387 · function

```
int32 FAudioDevice::FindClosestListenerIndex(const FTransform & SoundTransform,const TArray<FListener> & InListeners)
```

AST · строки 6387–6408

```
6389 Вызывает check(IsInAudioThread())
6390 Объявляет — int32 ClosestListenerIndex = 0;
6391 Объявляет — const bool bAllowAttenuationOverride = true;
6392 Если (InListeners.Num() > 0)
6394   Объявляет — float ClosestDistSq = FVector::DistSquared(SoundTransform.GetTranslation(), InListeners[0].GetPosition(bAllowAttenuationOverride));
6396   Цикл — for (int32 i = 1; i < InListeners.Num(); i++)
6398     Объявляет — const float DistSq = FVector::DistSquared(SoundTransform.GetTranslation(), InListeners[i].GetPosition(bAllowAttenuationOverride));
6399     Если (DistSq < ClosestDistSq)
6401       Записывает в ClosestListenerIndex значение i
6402       Записывает в ClosestDistSq значение DistSq
6407 Возвращает ClosestListenerIndex
```

<a id="sym-1317661"></a>

## FAudioDevice::FindClosestListenerIndex

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6410 · function

```
int32 FAudioDevice::FindClosestListenerIndex(const FTransform & SoundTransform) const
```

AST · строки 6410–6415

```
6412 Объявляет — float UnusedDistSq;
6413 Объявляет — const bool bAllowOverrides = true;
6414 Возвращает FindClosestListenerIndex(SoundTransform.GetTranslation(), UnusedDistSq, bAllowOverrides)
```

<a id="sym-1317662"></a>

## FAudioDevice::FindClosestListenerIndex

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6417 · function

```
int32 FAudioDevice::FindClosestListenerIndex(const FVector & Position,float & OutDistanceSq,bool bAllowAttenuationOverrides) const
```

AST · строки 6417–6447

```
6419 Объявляет — int32 ClosestListenerIndex = 0;
6420 Записывает в OutDistanceSq значение 0.f
6421 Объявляет — FVector ListenerPosition;
6423 Если (!GetListenerPosition(0, ListenerPosition, bAllowAttenuationOverrides))
6425   Возвращает INDEX_NONE
6428 Записывает в OutDistanceSq значение FVector::DistSquared(Position, ListenerPosition)
6430 Объявляет — const int32 ListenerCount = IsInAudioThread() ? Listeners.Num() : ListenerProxies.Num();
6431 Цикл — for (int32 i = 1; i < ListenerCount; ++i)
6433   Если (!GetListenerPosition(i, ListenerPosition, bAllowAttenuationOverrides))
6435     Переходит к следующей итерации — continue;
6438   Объявляет — const float DistSq = FVector::DistSquared(Position, ListenerPosition);
6439   Если (DistSq < OutDistanceSq)
6441     Записывает в OutDistanceSq значение DistSq
6442     Записывает в ClosestListenerIndex значение i
6446 Возвращает ClosestListenerIndex
```

<a id="sym-1317663"></a>

## FAudioDevice::UnlinkActiveSoundFromComponent

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6449 · function

```
void FAudioDevice::UnlinkActiveSoundFromComponent(const FActiveSound & InActiveSound)
```

AST · строки 6449–6477

```
6451 Объявляет — const uint64 AudioComponentID = InActiveSound.GetAudioComponentID();
6452 Если (AudioComponentID > 0)
6454   Если (TArray<FActiveSound*>* ActiveSoundsInComponent = AudioComponentIDToActiveSoundMap.Find(AudioComponentID))
6456     Цикл — for (int32 i = ActiveSoundsInComponent->Num() - 1; i >= 0; --i)
6458       Объявляет — FActiveSound* ActiveSound = (*ActiveSoundsInComponent)[i];
6459       Если (ensure(ActiveSound))
6461         Если (ActiveSound->GetInstanceID() == InActiveSound.GetInstanceID())
6463           Вызывает ActiveSoundsInComponent->RemoveAtSwap(i, EAllowShrinking::No)
6464           Выходит из ближайшего цикла или switch — break;
6469     Если (ActiveSoundsInComponent->IsEmpty())
6471       Вызывает AudioComponentIDToActiveSoundMap.Remove(AudioComponentID)
6472       Вызывает AudioComponentIDToCanHaveMultipleActiveSoundsMap.Remove(AudioComponentID)
```

<a id="sym-1317664"></a>

## FAudioDevice::GetAzimuth

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6479 · function

```
void FAudioDevice::GetAzimuth(const FAttenuationListenerData & ListenerData,float & OutAzimuth,float & OutAbsoluteAzimuth) const
```

AST · строки 6479–6511

```
6481 Объявляет — const FVector& ListenerForwardDir = ListenerData.ListenerTransform.GetUnitAxis(EAxis::X);
6483 Объявляет — const float SoundToListenerForwardDotProduct = FVector::DotProduct(ListenerForwardDir, ListenerData.ListenerToSoundDir);
6484 Объявляет — const float SoundListenerAngleRadians = FMath::Acos(SoundToListenerForwardDotProduct);
6487 Записывает в OutAzimuth значение FMath::RadiansToDegrees(SoundListenerAngleRadians)
6489 Объявляет — const FVector& ListenerRightDir = ListenerData.ListenerTransform.GetUnitAxis(EAxis::Y);
6490 Объявляет — const float SoundToListenerRightDotProduct = FVector::DotProduct(ListenerRightDir, ListenerData.ListenerToSoundDir);
6492 Объявляет — FVector AbsAzimuthVector2D = FVector(SoundToListenerForwardDotProduct, SoundToListenerRightDotProduct, 0.0f);
6493 Вызывает AbsAzimuthVector2D.Normalize()
6495 Записывает в OutAbsoluteAzimuth значение FMath::IsNearlyZero(AbsAzimuthVector2D.X) ? UE_HALF_PI : FMath::Atan(AbsAzimuthVector2D.Y / AbsAzimuthVector2D.X)
6496 Записывает в OutAbsoluteAzimuth значение FMath::RadiansToDegrees(OutAbsoluteAzimuth)
6497 Записывает в OutAbsoluteAzimuth значение FMath::Abs(OutAbsoluteAzimuth)
6499 Если (AbsAzimuthVector2D.X > 0.0f && AbsAzimuthVector2D.Y < 0.0f)
6501   Записывает в OutAbsoluteAzimuth значение 360.0f - OutAbsoluteAzimuth
6503 Иначе
6503   Если (AbsAzimuthVector2D.X < 0.0f && AbsAzimuthVector2D.Y < 0.0f)
6505     Обновляет OutAbsoluteAzimuth операцией += с 180.0f
6507   Иначе
6507     Если (AbsAzimuthVector2D.X < 0.0f && AbsAzimuthVector2D.Y > 0.0f)
6509       Записывает в OutAbsoluteAzimuth значение 180.0f - OutAbsoluteAzimuth
```

<a id="sym-1317665"></a>

## FAudioDevice::GetFocusFactor

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6513 · function

```
float FAudioDevice::GetFocusFactor(const float Azimuth,const FSoundAttenuationSettings & AttenuationSettings) const
```

AST · строки 6513–6532

```
6516 Объявляет — float FocusFactor = 0.0f;
6518 Объявляет — const float FocusAzimuth = FMath::Clamp(GlobalFocusSettings.FocusAzimuthScale * AttenuationSettings.FocusAzimuth, 0.0f, 180.0f);
6519 Объявляет — const float NonFocusAzimuth = FMath::Clamp(GlobalFocusSettings.NonFocusAzimuthScale * AttenuationSettings.NonFocusAzimuth, 0.0f, 180.0f);
6521 Если (FocusAzimuth != NonFocusAzimuth)
6523   Записывает в FocusFactor значение (Azimuth - FocusAzimuth) / (NonFocusAzimuth - FocusAzimuth)
6524   Записывает в FocusFactor значение FMath::Clamp(FocusFactor, 0.0f, 1.0f)
6526 Иначе
6526   Если (Azimuth >= FocusAzimuth)
6528     Записывает в FocusFactor значение 1.0f
6531 Возвращает FocusFactor
```

<a id="sym-1317666"></a>

## FAudioDevice::FCreateComponentParams::FCreateComponentParams

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6534 · function

```
FAudioDevice::FCreateComponentParams::FCreateComponentParams()
```

Границы Ctags · строки 6534–6540

```
6538 Записывает в AudioDevice значение (GEngine ? GEngine->GetMainAudioDeviceRaw() : nullptr)
6539 Вызывает CommonInit()
```

<a id="sym-1317667"></a>

## FAudioDevice::FCreateComponentParams::FCreateComponentParams

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6542 · function

```
FAudioDevice::FCreateComponentParams::FCreateComponentParams(UWorld * InWorld,AActor * InActor)
```

Границы Ctags · строки 6542–6564

```
6545 Если (InActor)
6547   Вызывает check(InActor->GetWorld() == InWorld)
6548   Записывает в Actor значение InActor
6550 Иначе
6552   Записывает в Actor значение (World ? World->GetWorldSettings() : nullptr)
6555 Записывает в AudioDevice значение (World ? World->GetAudioDeviceRaw() : nullptr)
6558 Если (!AudioDevice)
6560   Записывает в AudioDevice значение (GEngine ? GEngine->GetMainAudioDeviceRaw() : nullptr)
6563 Вызывает CommonInit()
```

<a id="sym-1317668"></a>

## FAudioDevice::FCreateComponentParams::FCreateComponentParams

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6566 · function

```
FAudioDevice::FCreateComponentParams::FCreateComponentParams(AActor * InActor)
```

Границы Ctags · строки 6566–6579

```
6569 Записывает в World значение (Actor ? Actor->GetWorld() : nullptr)
6570 Записывает в AudioDevice значение (World ? World->GetAudioDeviceRaw() : nullptr)
6573 Если (!AudioDevice)
6575   Записывает в AudioDevice значение (GEngine ? GEngine->GetMainAudioDeviceRaw() : nullptr)
6578 Вызывает CommonInit()
```

<a id="sym-1317669"></a>

## FAudioDevice::FCreateComponentParams::FCreateComponentParams

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6581 · function

```
FAudioDevice::FCreateComponentParams::FCreateComponentParams(FAudioDevice * InAudioDevice)
```

Передаёт управление CommonInit без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 6581–6587

```
6586 Вызывает CommonInit()
```

<a id="sym-1317670"></a>

## FAudioDevice::FCreateComponentParams::CommonInit

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6589 · function

```
void FAudioDevice::FCreateComponentParams::CommonInit()
```

Границы Ctags · строки 6589–6598

```
6591 Записывает в bAutoDestroy значение true
6592 Записывает в bPlay значение false
6593 Записывает в bStopWhenOwnerDestroyed значение true
6594 Записывает в bLocationSet значение false
6595 Записывает в AttenuationSettings значение nullptr
6596 Вызывает ConcurrencySet.Reset()
6597 Записывает в Location значение FVector::ZeroVector
```

<a id="sym-1317671"></a>

## FAudioDevice::FCreateComponentParams::SetLocation

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6600 · function

```
void FAudioDevice::FCreateComponentParams::SetLocation(const FVector InLocation)
```

Границы Ctags · строки 6600–6611

```
6602 Если (World)
6604   Записывает в bLocationSet значение true
6605   Записывает в Location значение InLocation
6607 Иначе
6609   Вызывает UE_LOGF(LogAudio, Warning, "AudioComponents created without a World cannot have a location.")
```

<a id="sym-1317672"></a>

## FAudioDevice::FCreateComponentParams::ShouldUseAttenuation

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6613 · function

```
bool FAudioDevice::FCreateComponentParams::ShouldUseAttenuation() const
```

Границы Ctags · строки 6613–6621

```
6615 Если (AudioDevice)
6617   Возвращает AudioDevice->ShouldUseAttenuation(World)
6620 Возвращает true
```

<a id="sym-1317673"></a>

## FAudioDevice::CreateComponent

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6623 · function

```
UAudioComponent * FAudioDevice::CreateComponent(USoundBase * Sound,const FCreateComponentParams & Params)
```

AST · строки 6623–6703

```
6625 Вызывает check(IsInGameThread())
6627 Объявляет — UAudioComponent* AudioComponent = nullptr;
6629 Если (Sound && Params.AudioDevice && GEngine && GEngine->UseSound())
6632   Если (Params.Actor == nullptr || IsValid(Params.Actor))
6635     Объявляет — const FSoundAttenuationSettings* AttenuationSettingsToApply = (Params.AttenuationSettings ? &Params.AttenuationSettings->Attenuation : Sound->GetAttenuationSettingsToApply());
6637     Объявляет — bool bIsAudible = true;
6639     Если (Params.bLocationSet && Sound->GetDuration() <= FMath::Max(0.0f, SoundDistanceOptimizationLengthCVar))
6641       Объявляет — float MaxDistance = 0.0f;
6642       Объявляет — float FocusFactor = 0.0f;
6643       Вызывает Params.AudioDevice->GetMaxDistanceAndFocusFactor(Sound, Params.World, Params.Location, AttenuationSettingsToApply, MaxDistance, FocusFactor)
6644       Записывает в bIsAudible значение Params.AudioDevice->SoundIsAudible(Sound, Params.World, Params.Location, AttenuationSettingsToApply, MaxDistance, FocusFactor)
6647     Если (bIsAudible)
6650       Если (Params.Actor)
6652         Записывает в AudioComponent значение NewObject<UAudioComponent>(Params.Actor, (Params.AudioComponentClass != nullptr) ? (UClass*)Params.AudioComponentClass : UAudioComponent::StaticClass())
6655       Иначе
6657         Записывает в AudioComponent значение NewObject<UAudioComponent>(GetTransientPackage(), (Params.AudioComponentClass != nullptr) ? (UClass*)Params.AudioComponentClass : UAudioComponent::StaticClass())
6660       Вызывает check(AudioComponent)
6662       Записывает в AudioComponent->Sound значение Sound
6663       Записывает в AudioComponent->bAutoActivate значение false
6664       Записывает в AudioComponent->bIsUISound значение false
6665       Записывает в AudioComponent->bAutoDestroy значение Params.bPlay && Params.bAutoDestroy
6666       Записывает в AudioComponent->bStopWhenOwnerDestroyed значение Params.bStopWhenOwnerDestroyed
6667       Ветка препроцессора — #if WITH_EDITORONLY_DATA
6668         Записывает в AudioComponent->bVisualizeComponent значение false
6670       Записывает в AudioComponent->AttenuationSettings значение Params.AttenuationSettings
6671       Записывает в AudioComponent->ConcurrencySet значение Params.ConcurrencySet
6673       Если (Params.bLocationSet)
6675         Вызывает AudioComponent->SetWorldLocation(Params.Location)
6680       Если (Params.World)
6682         Вызывает AudioComponent->RegisterComponentWithWorld(Params.World)
6684       Иначе
6686         Записывает в AudioComponent->AudioDeviceID значение Params.AudioDevice->DeviceID
6689       Если (Params.bPlay)
6691         Вызывает AudioComponent->Play()
6694     Иначе
6697       Вызывает UE_LOGF(LogAudio, Log, "AudioComponent not created for out of range Sound %ls", *Sound->GetName())
6702 Возвращает AudioComponent
```

<a id="sym-1317674"></a>

## FAudioDevice::PlaySoundAtLocation

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6705 · function

```
void FAudioDevice::PlaySoundAtLocation(USoundBase * Sound,UWorld * World,float VolumeMultiplier,float PitchMultiplier,float StartTime,const FVector & Location,const FRotator & Rotation,USoundAttenuation * AttenuationSettings,USoundConcurrency * Concurrency,TArray<FAudioParameter> && Params,const AActor * OwningActor)
```

AST · строки 6705–6776

```
6707 Вызывает check(IsInGameThread())
6709 Если (!Sound || !World)
6711   Завершает вызов без значения
6715 Если (World && World->GetActiveLevelCollection() && !World->GetActiveLevelCollection()->IsVisible())
6717   Завершает вызов без значения
6720 Объявляет — const FSoundAttenuationSettings* AttenuationSettingsToApply = (AttenuationSettings ? &AttenuationSettings->Attenuation : Sound->GetAttenuationSettingsToApply());
6721 Объявляет — float MaxDistance = 0.0f;
6722 Объявляет — float FocusFactor = 1.0f;
6724 Вызывает GetMaxDistanceAndFocusFactor(Sound, World, Location, AttenuationSettingsToApply, MaxDistance, FocusFactor)
6726 Если (Sound->IsLooping() || Sound->IsPlayWhenSilent() || SoundIsAudible(Sound, World, Location, AttenuationSettingsToApply, MaxDistance, FocusFactor))
6728   Объявляет — const bool bIsInGameWorld = World->IsGameWorld();
6729   Объявляет — TSharedRef<FActiveSound> NewSharedActiveSound = MakeShared<FActiveSound>();
6730   Объявляет — FActiveSound& NewActiveSound = NewSharedActiveSound.Get();
6731   Вызывает NewActiveSound.SetWorld(World)
6732   Вызывает NewActiveSound.SetSound(Sound)
6733   Вызывает NewActiveSound.SetVolume(VolumeMultiplier)
6734   Вызывает NewActiveSound.SetPitch(PitchMultiplier)
6735   Записывает в NewActiveSound.RequestedStartTime значение FMath::Max(0.0f, StartTime)
6736   Записывает в NewActiveSound.bLocationDefined значение true
6737   Вызывает NewActiveSound.Transform.SetTranslation(Location)
6738   Вызывает NewActiveSound.Transform.SetRotation(FQuat(Rotation))
6739   Записывает в NewActiveSound.bIsUISound значение !bIsInGameWorld
6740   Записывает в NewActiveSound.SubtitlePriority значение Sound->GetSubtitlePriority()
6742   Записывает в NewActiveSound.bHasAttenuationSettings значение (ShouldUseAttenuation(World) && AttenuationSettingsToApply)
6743   Если (NewActiveSound.bHasAttenuationSettings)
6745     Объявляет — const FGlobalFocusSettings& FocusSettings = GetGlobalFocusSettings();
6747     Записывает в NewActiveSound.AttenuationSettings значение *AttenuationSettingsToApply
6748     Записывает в NewActiveSound.FocusData.PriorityScale значение AttenuationSettingsToApply->GetFocusPriorityScale(FocusSettings, FocusFactor)
6749     Записывает в NewActiveSound.FocusData.DistanceScale значение AttenuationSettingsToApply->GetFocusDistanceScale(FocusSettings, FocusFactor)
6752   Записывает в NewActiveSound.MaxDistance значение MaxDistance
6754   Если (Concurrency)
6756     Вызывает NewActiveSound.ConcurrencySet.Add(Concurrency)
6759   Записывает в NewActiveSound.Priority значение Sound->Priority
6761   Вызывает NewActiveSound.SetOwner(OwningActor)
6763   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
6764     Объявляет — const FString* EventLogID = &Audio::Trace::EventLog::ID::PlayRequestSoundAtLocation;
6765     Ветка препроцессора — #else
6766       Объявляет — const FString* EventLogID = nullptr;
6769   Вызывает AddNewActiveSound(MoveTemp(NewSharedActiveSound), MoveTemp(Params), EventLogID)
6771 Иначе
6774   Вызывает UE_LOGF(LogAudio, Log, "Sound not played for out of range Sound %ls", *Sound->GetName())
```

<a id="sym-1317675"></a>

## FAudioDevice::PlaySoundAtLocation

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6779 · function

```
void FAudioDevice::PlaySoundAtLocation(USoundBase * Sound,UWorld * World,float VolumeMultiplier,float PitchMultiplier,float StartTime,const FVector & Location,const FRotator & Rotation,USoundAttenuation * AttenuationSettings,USoundConcurrency * Concurrency,const TArray<FAudioParameter> * Params,const AActor * OwningActor)
```

AST · строки 6779–6790

```
6781 Вызывает check(IsInGameThread())
6783 Объявляет — TArray<FAudioParameter> ParamsCopy;
6784 Если (Params)
6786   Вызывает ParamsCopy.Append(*Params)
6789 Вызывает PlaySoundAtLocation(Sound, World, VolumeMultiplier, PitchMultiplier, StartTime, Location, Rotation, AttenuationSettings, Concurrency, MoveTemp(ParamsCopy), OwningActor)
```

<a id="sym-1317676"></a>

## FAudioDevice::Flush

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6792 · function

```
void FAudioDevice::Flush(UWorld * WorldToFlush,bool bClearActivatedReverb)
```

AST · строки 6792–6925

```
6794 Если (!IsInAudioThread())
6796   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.Flush"), STAT_AudioFlush, STATGROUP_AudioThreadCommands)
6798   Объявляет — FAudioDevice* AudioDevice = this;
6799   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, WorldToFlush]() { AudioDevice->Flush(WorldToFlush); }, GET_STATID(STAT_AudioFlush))
6804   Объявляет — FAudioCommandFence AudioFence;
6805   Вызывает AudioFence.BeginFence()
6806   Вызывает AudioFence.Wait()
6809   Вызывает ListenerProxies.Reset()
6810   Вызывает ListenerProxies.AddDefaulted()
6812   Завершает вызов без значения
6815 Цикл — for (int32 i = PrecachingSoundWaves.Num() - 1; i >= 0; --i)
6817   Объявляет — USoundWave* Wave = PrecachingSoundWaves[i];
6818   Если (Wave->CleanupDecompressor(true))
6820     Вызывает PrecachingSoundWaves.RemoveAtSwap(i, EAllowShrinking::No)
6825 Если (WorldToFlush == nullptr)
6827   Вызывает FadeOut()
6830 Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
6831   Вызывает Audio::Trace::EventLog::SendEvent(DeviceID, Audio::Trace::EventLog::ID::FlushAudioDeviceRequested)
6835 Объявляет — bool bFoundIgnoredComponent = false;
6836 Цикл — for (int32 Index = ActiveSounds.Num() - 1; Index >= 0; --Index)
6838   Объявляет — FActiveSound* ActiveSound = ActiveSounds[Index];
6840   Если (WorldToFlush && ActiveSound->bIgnoreForFlushing)
6842     Записывает в bFoundIgnoredComponent значение true
6844   Иначе
6846     Если (WorldToFlush == nullptr)
6848       Вызывает AddSoundToStop(ActiveSound)
6850     Иначе
6852       Объявляет — UWorld* ActiveSoundWorld = ActiveSound->World.Get();
6853       Если (ActiveSoundWorld == nullptr || ActiveSoundWorld == WorldToFlush)
6855         Вызывает AddSoundToStop(ActiveSound)
6863 Объявляет — TMap<FActiveSound*, FAudioVirtualLoop> VirtualLoopsCopy = VirtualLoops;
6864 Перебор — for (AudioDeviceUtils::FVirtualLoopPair& Pair : VirtualLoopsCopy)
6866   Вызывает AddSoundToStop(Pair.Key)
6871 Вызывает ProcessingPendingActiveSoundStops(WorldToFlush == nullptr || WorldToFlush->bIsTearingDown)
6874 Вызывает Listeners.Reset()
6875 Вызывает Listeners.Add(FListener(this))
6878 Если (bClearActivatedReverb)
6880   Вызывает ActivatedReverbs.Reset()
6881   Записывает в bHasActivatedReverb значение false
6884 Если (WorldToFlush == nullptr)
6887   Если (bFoundIgnoredComponent)
6892     Цикл — for (int32 SourceIndex = 0; SourceIndex < Sources.Num(); SourceIndex++)
6894       Объявляет — const FWaveInstance* WaveInstance = Sources[SourceIndex]->GetWaveInstance();
6895       Если (WaveInstance == nullptr || !WaveInstance->ActiveSound->bIgnoreForFlushing)
6897         Вызывает Sources[ SourceIndex ]->Stop()
6901   Иначе
6904     Цикл — for (int32 SourceIndex = 0; SourceIndex < Sources.Num(); SourceIndex++)
6906       Вызывает Sources[ SourceIndex ]->Stop()
6909     Вызывает WaveInstanceSourceMap.Reset()
6913 Если (WorldToFlush == nullptr)
6915   Вызывает ReferencedSoundWaves.Reset()
6919 Вызывает UpdateHardware()
6922 Вызывает FlushAudioRenderingCommands()
6924 Вызывает FlushExtended(WorldToFlush, bClearActivatedReverb)
```

<a id="sym-1317677"></a>

## FAudioDevice::Flush::__anon194c98ba2e02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6800 · function

```
FAudioDevice::Flush::__anon194c98ba2e02()
```

Лямбда AST · строки 6800–6802

```
6799 Захват лямбды — [AudioDevice, WorldToFlush]
6801 Вызывает AudioDevice->Flush(WorldToFlush)
```

<a id="sym-1317678"></a>

## FAudioDevice::FlushExtended

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6927 · function

```
void FAudioDevice::FlushExtended(UWorld * WorldToFlush,bool bClearActivatedReverb)
```

AST · строки 6927–6929

```
6928 Пустое тело функции.
```

<a id="sym-1317679"></a>

## FAudioDevice::Precache

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6937 · function

```
void FAudioDevice::Precache(USoundWave * SoundWave,bool bSynchronous,bool bTrackMemory,bool bForceFullDecompression)
```

AST · строки 6937–7083

```
6939 Объявляет — using namespace AudioDeviceUtils;
6941 Вызывает LLM_SCOPE(ELLMTag::AudioPrecache)
6943 Если (SoundWave == nullptr)
6945   Завершает вызов без значения
6950 Если (SoundWave->DecompressionType != DTYPE_Setup && !bForceFullDecompression)
6952   Завершает вызов без значения
6955 Если (bForceFullDecompression)
6957   Вызывает SoundWave->SetPrecacheState(ESoundWavePrecacheState::NotStarted)
6960 Если (!bSynchronous && SoundWave->GetPrecacheState() == ESoundWavePrecacheState::NotStarted)
6962   Если (!bForceFullDecompression && DisableAutomaticPrecacheCvar == 1)
6965     Завершает вызов без значения
6968   Если (IsInGameThread())
6971     Вызывает SoundWave->SetPrecacheState(ESoundWavePrecacheState::InProgress)
6972     Вызывает ReferencedSoundWaves.AddUnique(SoundWave)
6976   Если (!IsInAudioThread())
6978     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.Precache"), STAT_AudioPrecache, STATGROUP_AudioThreadCommands)
6980     Объявляет — FAudioDevice* AudioDevice = this;
6981     Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, SoundWave, bSynchronous, bTrackMemory, bForceFullDecompression]() { AudioDevice->Precache(SoundWave, bSynchronous, bTrackMemory, bForceFullDecompression); }, GET_STATID(STAT_AudioPrecache))
6986     Завершает вызов без значения
6992 Если (SoundWave->NumChannels == 0)
6995   Записывает в SoundWave->DecompressionType значение DTYPE_Invalid
6997 Иначе
6997   Если (SoundWave->bProcedural)
7000     Записывает в SoundWave->DecompressionType значение DTYPE_Procedural
7002   Иначе
7002     Если (SoundWave->bIsSourceBus)
7005       Записывает в SoundWave->DecompressionType значение DTYPE_Procedural
7007     Иначе
7009       Вызывает check(HasCompressedAudioInfoClass(SoundWave))
7010       Объявляет — const FSoundGroup& SoundGroup = GetDefault<USoundGroups>()->GetSoundGroup(SoundWave->SoundGroup);
7012       Если (SoundWave->Duration <= 0.0f)
7014         Вызывает UE_LOGF(LogAudio, Warning, "Sound Wave reported a duration of zero. This will likely result in incorrect decoding.")
7017       Объявляет — static FName NAME_OGG("OGG");
7018       Записывает в SoundWave->bDecompressedFromOgg значение SoundWave->GetRuntimeFormat() == NAME_OGG
7019       Объявляет — bool bDecompressToPCM = false;
7022       Если (FPlatformProperties::SupportsAudioStreaming() && SoundWave->IsStreaming(nullptr))
7024         Записывает в SoundWave->DecompressionType значение DTYPE_Streaming
7025         Записывает в SoundWave->bCanProcessAsync значение false
7027       Иначе
7027         Если (!bForceFullDecompression)
7030           Записывает в SoundWave->DecompressionType значение DTYPE_RealTime
7031           Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
7032             Операция — ++PrecachedRealtime
7035         Иначе
7038           Записывает в bDecompressToPCM значение true
7042           Записывает в SoundWave->DecompressionType значение DTYPE_Setup
7046       Вызывает SoundWave->InitAudioResource(SoundWave->GetRuntimeFormat())
7048       Если (SoundWave->AudioDecompressor == nullptr && (bDecompressToPCM || SoundWave->DecompressionType == DTYPE_RealTime))
7051         Если (bSynchronous)
7054           Объявляет — FAsyncAudioDecompress TempDecompress(SoundWave, GetNumPrecacheFrames(), this);
7055           Вызывает TempDecompress.StartSynchronousTask()
7057         Иначе
7060           Вызывает checkf(SoundWave->GetPrecacheState() == ESoundWavePrecacheState::InProgress, TEXT("Bad PrecacheState %d on SoundWave %s"), static_cast<uint8>(SoundWave->GetPrecacheState()), *GetPathNameSafe(SoundWave))
7061           Записывает в SoundWave->AudioDecompressor значение new FAsyncAudioDecompress(SoundWave, GetNumPrecacheFrames(), this)
7062           Вызывает SoundWave->AudioDecompressor->StartBackgroundTask()
7063           Вызывает PrecachingSoundWaves.Add(SoundWave)
7069 Если (!SoundWave->AudioDecompressor)
7071   Вызывает SoundWave->SetPrecacheState(ESoundWavePrecacheState::Done)
7074 Если (bTrackMemory)
7076   Объявляет — const int32 ResourceSize = SoundWave->GetResourceSizeBytes(EResourceSizeMode::Exclusive);
7077   Обновляет SoundWave->TrackedMemoryUsage операцией += с ResourceSize
7080   Вызывает INC_DWORD_STAT_BY(STAT_AudioMemorySize, ResourceSize)
7081   Вызывает INC_DWORD_STAT_BY(STAT_AudioMemory, ResourceSize)
```

<a id="sym-1317680"></a>

## FAudioDevice::Precache::__anon194c98ba2f02

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 6982 · function

```
FAudioDevice::Precache::__anon194c98ba2f02()
```

Лямбда AST · строки 6982–6984

```
6981 Захват лямбды — [AudioDevice, SoundWave, bSynchronous, bTrackMemory, bForceFullDecompression]
6983 Вызывает AudioDevice->Precache(SoundWave, bSynchronous, bTrackMemory, bForceFullDecompression)
```

<a id="sym-1317681"></a>

## FAudioDevice::GetCompressionDurationThreshold

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7085 · function

```
float FAudioDevice::GetCompressionDurationThreshold(const FSoundGroup & SoundGroup)
```

AST · строки 7085–7103

```
7088 Объявляет — float CompressedDurationThreshold = 0.f;
7091 Если (CompressedDurationThreshold <= 0.0f)
7093   Записывает в CompressedDurationThreshold значение FPlatformCompressionUtilities::GetCompressionDurationForCurrentPlatform()
7097 Если (CompressedDurationThreshold < 0.0f)
7099   Записывает в CompressedDurationThreshold значение SoundGroup.DecompressedDuration
7102 Возвращает CompressedDurationThreshold
```

<a id="sym-1317682"></a>

## FAudioDevice::ShouldUseRealtimeDecompression

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7106 · function

```
bool FAudioDevice::ShouldUseRealtimeDecompression(bool bForceFullDecompression,const FSoundGroup & SoundGroup,USoundWave * SoundWave,float CompressedDurationThreshold) const
```

Возвращает результат применения оператора ! к bForceFullDecompression.

AST · строки 7106–7109

```
7108 Возвращает !bForceFullDecompression
```

<a id="sym-1317683"></a>

## FAudioDevice::StopSourcesUsingBuffer

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7112 · function

```
void FAudioDevice::StopSourcesUsingBuffer(FSoundBuffer * SoundBuffer)
```

AST · строки 7112–7131

```
7114 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAudioDevice_StopSourcesUsingBuffer)
7116 Вызывает check(IsInAudioThread())
```

<a id="sym-1317684"></a>

## FAudioDevice::RegisterSoundClass

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7133 · function

```
void FAudioDevice::RegisterSoundClass(USoundClass * InSoundClass)
```

AST · строки 7133–7160

```
7135 Если (InSoundClass)
7137   Если (!IsInAudioThread())
7139     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.RegisterSoundClass"), STAT_AudioRegisterSoundClass, STATGROUP_AudioThreadCommands)
7141     Объявляет — FAudioDevice* AudioDevice = this;
7142     Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, InSoundClass]() { AudioDevice->RegisterSoundClass(InSoundClass); }, GET_STATID(STAT_AudioRegisterSoundClass))
7147     Завершает вызов без значения
7151   Если (!SoundClasses.Contains(InSoundClass))
7153     Вызывает SoundClasses.Add(InSoundClass, FSoundClassProperties())
7155     Объявляет — FSoundClassDynamicProperties NewDynamicProperties;
7156     Вызывает NewDynamicProperties.AttenuationScaleParam.Set(InSoundClass->Properties.AttenuationDistanceScale, 0.0f)
7157     Вызывает DynamicSoundClassProperties.Add(InSoundClass, NewDynamicProperties)
```

<a id="sym-1317685"></a>

## FAudioDevice::RegisterSoundClass::__anon194c98ba3002

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7143 · function

```
FAudioDevice::RegisterSoundClass::__anon194c98ba3002()
```

Лямбда AST · строки 7143–7145

```
7142 Захват лямбды — [AudioDevice, InSoundClass]
7144 Вызывает AudioDevice->RegisterSoundClass(InSoundClass)
```

<a id="sym-1317686"></a>

## FAudioDevice::UnregisterSoundClass

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7162 · function

```
void FAudioDevice::UnregisterSoundClass(USoundClass * InSoundClass)
```

AST · строки 7162–7182

```
7164 Если (InSoundClass)
7166   Если (!IsInAudioThread())
7168     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.UnregisterSoundClass"), STAT_AudioUnregisterSoundClass, STATGROUP_AudioThreadCommands)
7170     Объявляет — FAudioDevice* AudioDevice = this;
7171     Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, InSoundClass]() { AudioDevice->UnregisterSoundClass(InSoundClass); }, GET_STATID(STAT_AudioUnregisterSoundClass))
7176     Завершает вызов без значения
7179   Вызывает SoundClasses.Remove(InSoundClass)
7180   Вызывает DynamicSoundClassProperties.Remove(InSoundClass)
```

<a id="sym-1317687"></a>

## FAudioDevice::UnregisterSoundClass::__anon194c98ba3102

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7172 · function

```
FAudioDevice::UnregisterSoundClass::__anon194c98ba3102()
```

Лямбда AST · строки 7172–7174

```
7171 Захват лямбды — [AudioDevice, InSoundClass]
7173 Вызывает AudioDevice->UnregisterSoundClass(InSoundClass)
```

<a id="sym-1317688"></a>

## FAudioDevice::GetMainSubmixObject

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7184 · function

```
USoundSubmix & FAudioDevice::GetMainSubmixObject() const
```

Границы Ctags · строки 7184–7190

```
7186 Вызывает UE_LOGF(LogAudio, Error, "Main submix accessor only supported with the audio mixer. Run with audio mixer enabled. Class Default Object returned.")
7187 Объявляет — USoundSubmix* CDO = USoundSubmix::StaticClass()->GetDefaultObject<USoundSubmix>();
7188 Вызывает check(CDO)
7189 Возвращает *CDO
```

<a id="sym-1317689"></a>

## FAudioDevice::RegisterSubmixBufferListener

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7192 · function

```
void FAudioDevice::RegisterSubmixBufferListener(ISubmixBufferListener * InSubmixBufferListener,USoundSubmix * SoundSubmix)
```

Передаёт управление UE_LOGF с аргументами LogAudio, Error, "Submix buffer listener only works with the audio mixer. Please run with audio mixer enabled.". Сам вызов записан как отдельная инструкция.

AST · строки 7192–7195

```
7194 Вызывает UE_LOGF(LogAudio, Error, "Submix buffer listener only works with the audio mixer. Please run with audio mixer enabled.")
```

<a id="sym-1317690"></a>

## FAudioDevice::RegisterSubmixBufferListener

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7197 · function

```
void FAudioDevice::RegisterSubmixBufferListener(TSharedRef<ISubmixBufferListener,ESPMode::ThreadSafe>,USoundSubmix & SoundSubmix)
```

Передаёт управление UE_LOGF с аргументами LogAudio, Error, "Submix buffer listener only works with the audio mixer. Please run with audio mixer enabled.". Сам вызов записан как отдельная инструкция.

AST · строки 7197–7200

```
7199 Вызывает UE_LOGF(LogAudio, Error, "Submix buffer listener only works with the audio mixer. Please run with audio mixer enabled.")
```

<a id="sym-1317691"></a>

## FAudioDevice::UnregisterSubmixBufferListener

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7202 · function

```
void FAudioDevice::UnregisterSubmixBufferListener(ISubmixBufferListener * InSubmixBufferListener,USoundSubmix * SoundSubmix)
```

Передаёт управление UE_LOGF с аргументами LogAudio, Error, "Submix buffer listener only works with the audio mixer. Please run with audio mixer enabled.". Сам вызов записан как отдельная инструкция.

AST · строки 7202–7205

```
7204 Вызывает UE_LOGF(LogAudio, Error, "Submix buffer listener only works with the audio mixer. Please run with audio mixer enabled.")
```

<a id="sym-1317692"></a>

## FAudioDevice::UnregisterSubmixBufferListener

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7207 · function

```
void FAudioDevice::UnregisterSubmixBufferListener(TSharedRef<ISubmixBufferListener,ESPMode::ThreadSafe>,USoundSubmix & SoundSubmix)
```

Передаёт управление UE_LOGF с аргументами LogAudio, Error, "Submix buffer listener only works with the audio mixer. Please run with audio mixer enabled.". Сам вызов записан как отдельная инструкция.

AST · строки 7207–7210

```
7209 Вызывает UE_LOGF(LogAudio, Error, "Submix buffer listener only works with the audio mixer. Please run with audio mixer enabled.")
```

<a id="sym-1317693"></a>

## FAudioDevice::AddPatchForSubmix

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7212 · function

```
Audio::FPatchOutputStrongPtr FAudioDevice::AddPatchForSubmix(uint32 InObjectId,float InPatchGain)
```

AST · строки 7212–7216

```
7214 Вызывает UE_LOGF(LogAudio, Error, "Submix patching only works with the audio mixer. Please run with audio mixer enabled.")
7215 Возвращает nullptr
```

<a id="sym-1317694"></a>

## FAudioDevice::AddPatchInputForAudioBus

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7218 · function

```
Audio::FPatchInput FAudioDevice::AddPatchInputForAudioBus(uint32 InAudioBusId,int32 InFrames,int32 InChannels,float InGain)
```

Возвращает результат Audio::FPatchInput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7218–7221

```
7220 Возвращает Audio::FPatchInput()
```

<a id="sym-1317695"></a>

## FAudioDevice::AddPatchOutputForAudioBus

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7223 · function

```
Audio::FPatchOutputStrongPtr FAudioDevice::AddPatchOutputForAudioBus(uint32 InAudioBusId,int32 InFrames,int32 InChannels,float InGain)
```

Возвращает результат Audio::FPatchOutputStrongPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7223–7226

```
7225 Возвращает Audio::FPatchOutputStrongPtr()
```

<a id="sym-1317696"></a>

## FAudioDevice::GetSoundClassCurrentProperties

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7228 · function

```
FSoundClassProperties * FAudioDevice::GetSoundClassCurrentProperties(USoundClass * InSoundClass)
```

AST · строки 7228–7238

```
7230 Если (InSoundClass)
7232   Вызывает check(IsInAudioThread())
7234   Объявляет — FSoundClassProperties* Properties = SoundClasses.Find(InSoundClass);
7235   Возвращает Properties
7237 Возвращает nullptr
```

<a id="sym-1317697"></a>

## FAudioDevice::GetSoundClassDynamicProperties

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7240 · function

```
FSoundClassDynamicProperties * FAudioDevice::GetSoundClassDynamicProperties(USoundClass * InSoundClass)
```

AST · строки 7240–7250

```
7242 Если (InSoundClass)
7244   Вызывает check(IsInAudioThread())
7246   Объявляет — FSoundClassDynamicProperties* Properties = DynamicSoundClassProperties.Find(InSoundClass);
7247   Возвращает Properties
7249 Возвращает nullptr
```

<a id="sym-1317698"></a>

## FAudioDevice::StopSoundsUsingResource

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7252 · function

```
void FAudioDevice::StopSoundsUsingResource(USoundWave * SoundWave,TArray<UAudioComponent * > * StoppedComponents)
```

AST · строки 7252–7311

```
7254 Если (StoppedComponents == nullptr && !IsInAudioThread())
7256   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.StopSoundsUsingResource"), STAT_AudioStopSoundsUsingResource, STATGROUP_AudioThreadCommands)
7258   Объявляет — FAudioDevice* AudioDevice = this;
7259   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, SoundWave]() { AudioDevice->StopSoundsUsingResource(SoundWave); }, GET_STATID(STAT_AudioStopSoundsUsingResource))
7264   Завершает вызов без значения
7266 Иначе
7266   Если (StoppedComponents)
7268     Вызывает check(IsInGameThread())
7269     Объявляет — FAudioCommandFence AudioFence;
7270     Вызывает AudioFence.BeginFence()
7271     Вызывает AudioFence.Wait()
7274 Объявляет — bool bStoppedSounds = false;
7276 Цикл — for (int32 ActiveSoundIndex = ActiveSounds.Num() - 1; ActiveSoundIndex >= 0; --ActiveSoundIndex)
7278   Объявляет — FActiveSound* ActiveSound = ActiveSounds[ActiveSoundIndex];
7279   Перебор — for (const TPair<UPTRINT, FWaveInstance*>& WaveInstancePair : ActiveSound->WaveInstances)
7282     Объявляет — FWaveInstance* WaveInstance = WaveInstancePair.Value;
7283     Если (WaveInstance && WaveInstance->WaveData == SoundWave)
7285       Если (StoppedComponents)
7287         Если (UAudioComponent* AudioComponent = UAudioComponent::GetAudioComponentFromID(ActiveSound->GetAudioComponentID()))
7289           Вызывает StoppedComponents->Add(AudioComponent)
7293       Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
7294         Вызывает Audio::Trace::EventLog::SendActiveSoundEvent(*ActiveSound, Audio::Trace::EventLog::ID::StopRequestSoundsUsingResource)
7297       Вызывает AddSoundToStop(ActiveSound)
7298       Записывает в bStoppedSounds значение true
7299       Выходит из ближайшего цикла или switch — break;
7305 Вызывает ProcessingPendingActiveSoundStops()
7307 Если (!GIsEditor && bStoppedSounds)
7309   Вызывает UE_LOGF(LogAudio, Verbose, "All Sounds using SoundWave '%ls' have been stopped", *SoundWave->GetName())
```

<a id="sym-1317699"></a>

## FAudioDevice::StopSoundsUsingResource::__anon194c98ba3202

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7260 · function

```
FAudioDevice::StopSoundsUsingResource::__anon194c98ba3202()
```

Лямбда AST · строки 7260–7262

```
7259 Захват лямбды — [AudioDevice, SoundWave]
7261 Вызывает AudioDevice->StopSoundsUsingResource(SoundWave)
```

<a id="sym-1317700"></a>

## FAudioDevice::LegacyReverbDisabled

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7313 · function

```
bool FAudioDevice::LegacyReverbDisabled()
```

Результат определяет оператор != для левого операнда DisableLegacyReverb и правого операнда 0.

AST · строки 7313–7316

```
7315 Возвращает DisableLegacyReverb != 0
```

<a id="sym-1317701"></a>

## FAudioDevice::RegisterPluginListener

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7318 · function

```
void FAudioDevice::RegisterPluginListener(const TAudioPluginListenerPtr PluginListener)
```

Передаёт управление PluginListeners.AddUnique с аргументами PluginListener. Сам вызов записан как отдельная инструкция.

AST · строки 7318–7321

```
7320 Вызывает PluginListeners.AddUnique(PluginListener)
```

<a id="sym-1317702"></a>

## FAudioDevice::UnregisterPluginListener

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7323 · function

```
void FAudioDevice::UnregisterPluginListener(const TAudioPluginListenerPtr PluginListener)
```

Передаёт управление PluginListeners.RemoveSingle с аргументами PluginListener. Сам вызов записан как отдельная инструкция.

AST · строки 7323–7326

```
7325 Вызывает PluginListeners.RemoveSingle(PluginListener)
```

<a id="sym-1317703"></a>

## FAudioDevice::IsAudioDeviceMuted

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7328 · function

```
bool FAudioDevice::IsAudioDeviceMuted() const
```

AST · строки 7328–7352

```
7330 Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
7331 Если (DeviceManager)
7334   Объявляет — const bool bIsPlayAllDeviceAudio = DeviceManager->IsPlayAllDeviceAudio();
7337   Объявляет — const bool bIsAlwaysPlayNonRealtime = DeviceManager->IsAlwaysPlayNonRealtimeDeviceAudio() && IsNonRealtime();
7339   Если (bIsPlayAllDeviceAudio || bIsAlwaysPlayNonRealtime)
7341     Возвращает false
7345   Если (DeviceManager->GetNumActiveAudioDevices() == 1)
7347     Возвращает false
7351 Возвращает bIsDeviceMuted
```

<a id="sym-1317704"></a>

## FAudioDevice::SetDeviceMuted

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7354 · function

```
void FAudioDevice::SetDeviceMuted(const bool bMuted)
```

AST · строки 7354–7371

```
7356 Если (!IsInAudioThread())
7358   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetDeviceMuted"), STAT_SetDeviceMuted, STATGROUP_AudioThreadCommands)
7360   Объявляет — FAudioDevice* AudioDevice = this;
7361   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, bMuted]() { AudioDevice->SetDeviceMuted(bMuted); }, GET_STATID(STAT_SetDeviceMuted))
7367   Завершает вызов без значения
7370 Записывает в bIsDeviceMuted значение bMuted
```

<a id="sym-1317705"></a>

## FAudioDevice::SetDeviceMuted::__anon194c98ba3302

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7362 · function

```
FAudioDevice::SetDeviceMuted::__anon194c98ba3302()
```

Лямбда AST · строки 7362–7365

```
7361 Захват лямбды — [AudioDevice, bMuted]
7363 Вызывает AudioDevice->SetDeviceMuted(bMuted)
```

<a id="sym-1317706"></a>

## FAudioDevice::GetListenerTransformedDirection

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7373 · function

```
FVector FAudioDevice::GetListenerTransformedDirection(const FVector & Position,float * OutDistance)
```

AST · строки 7373–7392

```
7375 Объявляет — float DistSquared;
7376 Объявляет — const bool bAllowAttenuationOverrides = true;
7378 Объявляет — int32 ClosestListenerIndex = FindClosestListenerIndex(Position, DistSquared, bAllowAttenuationOverrides);
7379 Если (ClosestListenerIndex == INDEX_NONE || ClosestListenerIndex >= InverseListenerTransforms.Num())
7381   Вызывает UE_LOGF(LogAudioMixer, Display, "Invalid listener index (%d) when trying to find listener-transformed direction", ClosestListenerIndex)
7382   Возвращает FVector::ForwardVector
7385 Вызывает check(IsInAudioThread())
7386 Объявляет — FVector UnnormalizedDirection = InverseListenerTransforms[ClosestListenerIndex].TransformPosition(Position);
7387 Если (OutDistance)
7389   Записывает в *OutDistance значение UnnormalizedDirection.Size()
7391 Возвращает UnnormalizedDirection.GetSafeNormal()
```

<a id="sym-1317707"></a>

## FAudioDevice::GetDeviceDeltaTime

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7394 · function

```
float FAudioDevice::GetDeviceDeltaTime() const
```

Возвращает результат FMath::Min с аргументами DeviceDeltaTime, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7394–7398

```
7397 Возвращает FMath::Min(DeviceDeltaTime, 0.5f)
```

<a id="sym-1317708"></a>

## FAudioDevice::GetGameDeltaTime

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7400 · function

```
float FAudioDevice::GetGameDeltaTime() const
```

AST · строки 7400–7406

```
7402 Объявляет — float DeltaTime = FApp::GetDeltaTime();
7405 Возвращает FMath::Min(DeltaTime, 0.5f)
```

<a id="sym-1317709"></a>

## FAudioDevice::IsUsingListenerAttenuationOverride

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7408 · function

```
bool FAudioDevice::IsUsingListenerAttenuationOverride(int32 ListenerIndex) const
```

AST · строки 7408–7423

```
7410 Объявляет — const bool bInAudioThread = IsInAudioThread();
7411 Объявляет — const int32 ListenerCount = bInAudioThread ? Listeners.Num() : ListenerProxies.Num();
7412 Если (ListenerIndex >= ListenerCount)
7414   Возвращает false
7417 Если (bInAudioThread)
7419   Возвращает Listeners[ListenerIndex].bUseAttenuationOverride
7422 Возвращает ListenerProxies[ListenerIndex].bUseAttenuationOverride
```

<a id="sym-1317710"></a>

## FAudioDevice::GetListenerAttenuationOverride

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7425 · function

```
const FVector & FAudioDevice::GetListenerAttenuationOverride(int32 ListenerIndex) const
```

Границы Ctags · строки 7425–7437

```
7427 Объявляет — const bool bInAudioThread = IsInAudioThread();
7428 Объявляет — const int32 ListenerCount = bInAudioThread ? Listeners.Num() : ListenerProxies.Num();
7429 Вызывает check(ListenerIndex < ListenerCount)
7431 Если (bInAudioThread)
7433   Возвращает Listeners[ListenerIndex].AttenuationOverride
7436 Возвращает ListenerProxies[ListenerIndex].AttenuationOverride
```

<a id="sym-1317711"></a>

## FAudioDevice::UpdateVirtualLoops

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7439 · function

```
void FAudioDevice::UpdateVirtualLoops(bool bForceUpdate)
```

AST · строки 7439–7498

```
7441 Объявляет — using namespace AudioDeviceUtils;
7443 Вызывает check(IsInAudioThread())
7445 Если (FAudioVirtualLoop::IsEnabled())
7447   Объявляет — TArray<FAudioVirtualLoop> VirtualLoopsToRetrigger;
7449   Перебор — for (FVirtualLoopPair& Pair : VirtualLoops)
7451     Объявляет — FAudioVirtualLoop& VirtualLoop = Pair.Value;
7452     Объявляет — FActiveSound& ActiveSound = VirtualLoop.GetActiveSound();
7455     Если (ActiveSound.bIsStopping)
7457       Переходит к следующей итерации — continue;
7461     Если (ActiveSound.FadeOut != FActiveSound::EFadeOut::None)
7463       Вызывает AddSoundToStop(&ActiveSound)
7464       Переходит к следующей итерации — continue;
7469     Если (VirtualLoop.Update(GetDeviceDeltaTime(), bForceUpdate))
7471       Вызывает VirtualLoopsToRetrigger.Add(VirtualLoop)
7475   Перебор — for (FAudioVirtualLoop& RetriggerLoop : VirtualLoopsToRetrigger)
7477     Вызывает RetriggerVirtualLoop(RetriggerLoop)
7483 Иначе
7486   Перебор — for (FVirtualLoopPair& Pair : VirtualLoops)
7488     Объявляет — FActiveSound* ActiveSound = Pair.Key;
7489     Вызывает check(ActiveSound)
7491     Вызывает UnlinkActiveSoundFromComponent(*ActiveSound)
7492     Вызывает AddNewActiveSound(*ActiveSound)
7494     Вызывает ActiveSound->ClearAudioComponent()
7495     Вызывает AddSoundToStop(ActiveSound)
```

<a id="sym-1317712"></a>

## FAudioDevice::OnBeginPIE

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7501 · function

```
void FAudioDevice::OnBeginPIE(const bool bIsSimulating)
```

AST · строки 7501–7512

```
7503 Цикл — for (TObjectIterator<USoundNode> It; It; ++It)
7505   Объявляет — USoundNode* SoundNode = *It;
7506   Вызывает SoundNode->OnBeginPIE(bIsSimulating)
7509 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
7510   Вызывает Audio::FAudioDebugger::OnBeginPIE()
```

<a id="sym-1317713"></a>

## FAudioDevice::OnEndPIE

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7514 · function

```
void FAudioDevice::OnEndPIE(const bool bIsSimulating)
```

AST · строки 7514–7525

```
7516 Цикл — for (TObjectIterator<USoundNode> It; It; ++It)
7518   Объявляет — USoundNode* SoundNode = *It;
7519   Вызывает SoundNode->OnEndPIE(bIsSimulating)
7522 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
7523   Вызывает Audio::FAudioDebugger::OnEndPIE()
```

<a id="sym-1317714"></a>

## FAudioDevice::CanUseVRAudioDevice

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7528 · function

```
bool FAudioDevice::CanUseVRAudioDevice()
```

AST с фрагментами · строки 7528–7541

```
7530 Ветка препроцессора — #if WITH_EDITOR
7531   Если (GIsEditor)
7533     Объявляет — UEditorEngine* EdEngine = Cast<UEditorEngine>(GEngine);
7534     Возвращает EdEngine ? EdEngine->IsVRPreviewActive() : false
7536   Фрагмент с неоднозначным синтаксисом — else
7539 Возвращает IStereoRendering::IsStartInVR()
```

<a id="sym-1317715"></a>

## FAudioDevice::SetTransientPrimaryVolume

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7543 · function

```
void FAudioDevice::SetTransientPrimaryVolume(const float InTransientPrimaryVolume)
```

AST · строки 7543–7559

```
7545 Если (!IsInAudioThread())
7547   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetTransientPrimaryVolume"), STAT_SetTransientPrimaryVolume, STATGROUP_AudioThreadCommands)
7549   Объявляет — FAudioDevice* AudioDevice = this;
7550   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, InTransientPrimaryVolume]() { AudioDevice->SetTransientPrimaryVolume(InTransientPrimaryVolume); }, GET_STATID(STAT_SetTransientPrimaryVolume))
7555   Завершает вызов без значения
7558 Записывает в TransientPrimaryVolume значение InTransientPrimaryVolume
```

<a id="sym-1317716"></a>

## FAudioDevice::SetTransientPrimaryVolume::__anon194c98ba3402

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7551 · function

```
FAudioDevice::SetTransientPrimaryVolume::__anon194c98ba3402()
```

Лямбда AST · строки 7551–7553

```
7550 Захват лямбды — [AudioDevice, InTransientPrimaryVolume]
7552 Вызывает AudioDevice->SetTransientPrimaryVolume(InTransientPrimaryVolume)
```

<a id="sym-1317717"></a>

## FAudioDevice::GetSoundSource

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7561 · function

```
FSoundSource * FAudioDevice::GetSoundSource(FWaveInstance * WaveInstance) const
```

AST · строки 7561–7565

```
7563 Вызывает check(IsInAudioThread())
7564 Возвращает WaveInstanceSourceMap.FindRef( WaveInstance )
```

<a id="sym-1317718"></a>

## FAudioDevice::GetGlobalFocusSettings

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7567 · function

```
const FGlobalFocusSettings & FAudioDevice::GetGlobalFocusSettings() const
```

Границы Ctags · строки 7567–7576

```
7569 Если (IsInAudioThread())
7571   Возвращает GlobalFocusSettings
7574 Вызывает check(IsInGameThread())
7575 Возвращает GlobalFocusSettings_GameThread
```

<a id="sym-1317719"></a>

## FAudioDevice::SetGlobalFocusSettings

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7578 · function

```
void FAudioDevice::SetGlobalFocusSettings(const FGlobalFocusSettings & NewFocusSettings)
```

AST · строки 7578–7589

```
7580 Вызывает check(IsInGameThread())
7582 Записывает в GlobalFocusSettings_GameThread значение NewFocusSettings
7584 Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetGlobalListenerFocusParameters"), STAT_AudioSetGlobalListenerFocusParameters, STATGROUP_TaskGraphTasks)
7585 Вызывает FAudioThread::RunCommandOnAudioThread([this, NewFocusSettings]() { GlobalFocusSettings = NewFocusSettings; }, GET_STATID(STAT_AudioSetGlobalListenerFocusParameters))
```

<a id="sym-1317720"></a>

## FAudioDevice::SetGlobalFocusSettings::__anon194c98ba3502

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7586 · function

```
FAudioDevice::SetGlobalFocusSettings::__anon194c98ba3502()
```

Лямбда AST · строки 7586–7588

```
7585 Захват лямбды — [this, NewFocusSettings]
7587 Записывает в GlobalFocusSettings значение NewFocusSettings
```

<a id="sym-1317721"></a>

## FAudioDevice::SetGlobalPitchModulation

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7591 · function

```
void FAudioDevice::SetGlobalPitchModulation(float PitchModulation,float TimeSec)
```

AST · строки 7591–7606

```
7593 Если (!IsInAudioThread())
7595   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetGlobalPitchModulation"), STAT_AudioSetGlobalPitchModulation, STATGROUP_TaskGraphTasks)
7597   Вызывает FAudioThread::RunCommandOnAudioThread([this, PitchModulation, TimeSec]() { SetGlobalPitchModulation(PitchModulation, TimeSec); }, GET_STATID(STAT_AudioSetGlobalPitchModulation))
7602   Завершает вызов без значения
7605 Вызывает GlobalPitchScale.Set(PitchModulation, TimeSec)
```

<a id="sym-1317722"></a>

## FAudioDevice::SetGlobalPitchModulation::__anon194c98ba3602

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7598 · function

```
FAudioDevice::SetGlobalPitchModulation::__anon194c98ba3602()
```

Лямбда AST · строки 7598–7600

```
7597 Захват лямбды — [this, PitchModulation, TimeSec]
7599 Вызывает SetGlobalPitchModulation(PitchModulation, TimeSec)
```

<a id="sym-1317723"></a>

## FAudioDevice::SetSoundClassDistanceScale

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7608 · function

```
void FAudioDevice::SetSoundClassDistanceScale(USoundClass * InSoundClass,float DistanceScale,float TimeSec)
```

AST · строки 7608–7628

```
7610 Вызывает check(InSoundClass)
7612 Если (!IsInAudioThread())
7614   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetSoundClassDistanceScale"), STAT_AudioSetSoundClassDistanceScale, STATGROUP_TaskGraphTasks)
7616   Вызывает FAudioThread::RunCommandOnAudioThread([this, InSoundClass, DistanceScale, TimeSec]() { SetSoundClassDistanceScale(InSoundClass, DistanceScale, TimeSec); }, GET_STATID(STAT_AudioSetSoundClassDistanceScale))
7621   Завершает вызов без значения
7624 Если (FSoundClassDynamicProperties* DynamicProperties = DynamicSoundClassProperties.Find(InSoundClass))
7626   Вызывает DynamicProperties->AttenuationScaleParam.Set(DistanceScale, TimeSec)
```

<a id="sym-1317724"></a>

## FAudioDevice::SetSoundClassDistanceScale::__anon194c98ba3702

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7617 · function

```
FAudioDevice::SetSoundClassDistanceScale::__anon194c98ba3702()
```

Лямбда AST · строки 7617–7619

```
7616 Захват лямбды — [this, InSoundClass, DistanceScale, TimeSec]
7618 Вызывает SetSoundClassDistanceScale(InSoundClass, DistanceScale, TimeSec)
```

<a id="sym-1317725"></a>

## FAudioDevice::ClampPitch

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7630 · function

```
float FAudioDevice::ClampPitch(float InPitchScale) const
```

Возвращает результат FMath::Clamp с аргументами InPitchScale, GlobalMinPitch, GlobalMaxPitch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7630–7633

```
7632 Возвращает FMath::Clamp(InPitchScale, GlobalMinPitch, GlobalMaxPitch)
```

<a id="sym-1317726"></a>

## FAudioDevice::SetPlatformAudioHeadroom

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7635 · function

```
void FAudioDevice::SetPlatformAudioHeadroom(const float InPlatformHeadRoom)
```

AST · строки 7635–7651

```
7637 Если (!IsInAudioThread())
7639   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetPlatformAudioHeadroom"), STAT_SetPlatformAudioHeadroom, STATGROUP_AudioThreadCommands)
7641   Объявляет — FAudioDevice* AudioDevice = this;
7642   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, InPlatformHeadRoom]() { AudioDevice->SetPlatformAudioHeadroom(InPlatformHeadRoom); }, GET_STATID(STAT_SetPlatformAudioHeadroom))
7647   Завершает вызов без значения
7650 Записывает в PlatformAudioHeadroom значение InPlatformHeadRoom
```

<a id="sym-1317727"></a>

## FAudioDevice::SetPlatformAudioHeadroom::__anon194c98ba3802

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7643 · function

```
FAudioDevice::SetPlatformAudioHeadroom::__anon194c98ba3802()
```

Лямбда AST · строки 7643–7645

```
7642 Захват лямбды — [AudioDevice, InPlatformHeadRoom]
7644 Вызывает AudioDevice->SetPlatformAudioHeadroom(InPlatformHeadRoom)
```

<a id="sym-1317728"></a>

## FAudioDevice::IsMainAudioDevice

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7653 · function

```
bool FAudioDevice::IsMainAudioDevice() const
```

AST · строки 7653–7657

```
7655 Объявляет — FAudioDeviceHandle MainAudioDevice = GEngine->GetMainAudioDevice();
7656 Возвращает (!MainAudioDevice || MainAudioDevice.GetAudioDevice() == this)
```

<a id="sym-1317729"></a>

## FAudioDevice::GetActiveWaveInstances

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7659 · function

```
const TArray<FWaveInstance * > & FAudioDevice::GetActiveWaveInstances() const
```

Границы Ctags · строки 7659–7663

```
7661 Вызывает check(IsInAudioThread())
7662 Возвращает ActiveWaveInstances
```

<a id="sym-1317730"></a>

## FAudioDevice::GetActiveReverb

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7665 · function

```
const TMap<FName,FActivatedReverb> & FAudioDevice::GetActiveReverb() const
```

Границы Ctags · строки 7665–7668

```
7667 Возвращает ActivatedReverbs
```

<a id="sym-1317731"></a>

## FAudioDevice::GetWaveInstanceSourceMap

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7670 · function

```
const TMap<FWaveInstance *,FSoundSource * > & FAudioDevice::GetWaveInstanceSourceMap() const
```

Границы Ctags · строки 7670–7673

```
7672 Возвращает WaveInstanceSourceMap
```

<a id="sym-1317732"></a>

## FAudioDevice::GetAudioStateProperty

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7675 · function

```
FName FAudioDevice::GetAudioStateProperty(const FName & PropertyName) const
```

AST · строки 7675–7684

```
7677 Вызывает check(IsInAudioThread())
7678 Если (const FName* Property = AudioStateProperties.Find(PropertyName))
7680   Возвращает *Property
7683 Возвращает FName()
```

<a id="sym-1317733"></a>

## FAudioDevice::SetAudioStateProperty

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7686 · function

```
void FAudioDevice::SetAudioStateProperty(const FName & PropertyName,const FName & PropertyValue)
```

AST · строки 7686–7703

```
7688 Если (!IsInAudioThread())
7690   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetAudioStateProperty"), STAT_SetAudioStateProperty, STATGROUP_AudioThreadCommands)
7692   Объявляет — FAudioDevice* AudioDevice = this;
7693   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDevice, PropertyName, PropertyValue]() { AudioDevice->SetAudioStateProperty(PropertyName, PropertyValue); }, GET_STATID(STAT_SetAudioStateProperty))
7698   Завершает вызов без значения
7701 Объявляет — FName& Property = AudioStateProperties.FindOrAdd(PropertyName);
7702 Записывает в Property значение PropertyValue
```

<a id="sym-1317734"></a>

## FAudioDevice::SetAudioStateProperty::__anon194c98ba3902

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7694 · function

```
FAudioDevice::SetAudioStateProperty::__anon194c98ba3902()
```

Лямбда AST · строки 7694–7696

```
7693 Захват лямбды — [AudioDevice, PropertyName, PropertyValue]
7695 Вызывает AudioDevice->SetAudioStateProperty(PropertyName, PropertyValue)
```

<a id="sym-1317735"></a>

## FAudioDevice::FAudioSpatializationInterfaceInfo::FAudioSpatializationInterfaceInfo

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7706 · function

```
FAudioDevice::FAudioSpatializationInterfaceInfo::FAudioSpatializationInterfaceInfo(FName InPluginName,FAudioDevice * InAudioDevice,IAudioSpatializationFactory * InAudioSpatializationFactoryPtr)
```

Границы Ctags · строки 7706–7722

```
7710 Если (!ensure(InAudioDevice && InAudioSpatializationFactoryPtr))
7712   Завершает вызов без значения
7716 Записывает в SpatializationPlugin значение InAudioSpatializationFactoryPtr->CreateNewSpatializationPlugin(InAudioDevice)
7719 Записывает в bSpatializationIsExternalSend значение InAudioSpatializationFactoryPtr->IsExternalSend()
7720 Записывает в MaxChannelsSupportedBySpatializationPlugin значение InAudioSpatializationFactoryPtr->GetMaxSupportedChannels()
7721 Записывает в bReturnsToSubmixGraph значение InAudioSpatializationFactoryPtr->ReturnsToSubmixGraph()
```

<a id="sym-1317736"></a>

## FAudioDevice::FAudioSpatializationInterfaceInfo::IsValid

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7724 · function

```
bool FAudioDevice::FAudioSpatializationInterfaceInfo::IsValid() const
```

Границы Ctags · строки 7724–7727

```
7726 Возвращает SpatializationPlugin.IsValid() || !PluginName.IsNone()
```

<a id="sym-1317737"></a>

## FAudioDevice::ShouldUseAttenuation

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7730 · function

```
bool FAudioDevice::ShouldUseAttenuation(const UWorld * World) const
```

AST · строки 7730–7738

```
7736 Объявляет — const bool bIsInGameWorld = World ? World->IsGameWorld() : true;
7737 Возвращает (bIsInGameWorld || bUseAttenuationForNonGameWorlds)
```

<a id="sym-1317738"></a>

## FAudioDevice::GetNumPrecacheFrames

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7740 · function

```
int32 FAudioDevice::GetNumPrecacheFrames() const
```

AST · строки 7740–7749

```
7743 Если (NumPrecacheFramesCvar > 0)
7745   Возвращает NumPrecacheFramesCvar
7748 Возвращает NumPrecacheFrames
```

<a id="sym-1317739"></a>

## FAudioDevice::UpdateUnpreparedSound

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7751 · function

```
void FAudioDevice::UpdateUnpreparedSound(FWaveInstance * WaveInstance,bool bGameTicking) const
```

Передаёт управление UpdateSoundDuration с аргументами WaveInstance, bGameTicking. Сам вызов записан как отдельная инструкция.

AST · строки 7751–7756

```
7755 Вызывает UpdateSoundDuration(WaveInstance, bGameTicking)
```

<a id="sym-1317740"></a>

## FAudioDevice::UpdateSoundDuration

Source/Runtime/Engine/Private/AudioDevice.cpp, строка 7758 · function

```
void FAudioDevice::UpdateSoundDuration(FWaveInstance * WaveInstance,bool bGameTicking) const
```

AST · строки 7758–7774

```
7760 Если (FActiveSound* ActiveSound = WaveInstance->ActiveSound)
7762   Если (bGameTicking || ActiveSound->bIsUISound)
7764     Объявляет — float ActiveDuration = ActiveSound->ComponentVolumeFader.GetActiveDuration();
7765     Если (ActiveDuration > 0.0f)
7767       Объявляет — float DeltaTime = GetGameDeltaTime();
7770       Вызывает ActiveSound->ComponentVolumeFader.SetActiveDuration(ActiveDuration + DeltaTime)
```

<a id="sym-1317741"></a>

## __anon33c808f50102

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 94 · function

```
__anon33c808f50102()
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — []
95 Вызывает FAudioDeviceManager::Get()->LogListOfAudioDevices()
```

<a id="sym-1317742"></a>

## AudioDeviceManagerUtils::PrintDeviceInfo

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 102 · function

```
FString AudioDeviceManagerUtils::PrintDeviceInfo(const Audio::FDeviceId InDeviceId,const EAudioDeviceScope InScope,const bool bInIsNonRealtime,const int32 * NumHandles=nullptr,const TMap<uint32,FString> * InStackWalk=nullptr)
```

AST · строки 102–147

```
104 Объявляет — FString ScopeStr;
105 Выбор ветви — switch (InScope)
107   Ветка EAudioDeviceScope::Shared
108     Записывает в ScopeStr значение TEXT("Shared")
109     Выходит из ближайшего цикла или switch — break;
111   Ветка EAudioDeviceScope::Unique
112     Записывает в ScopeStr значение TEXT("Unique")
113     Выходит из ближайшего цикла или switch — break;
115   Ветка EAudioDeviceScope::Default
116   Ветка default
117     Записывает в ScopeStr значение TEXT("Default")
118     Выходит из ближайшего цикла или switch — break;
121 Объявляет — FString DeviceInfo = FString::Printf( TEXT("                Id: %d, Scope: %s, Realtime: %s"), InDeviceId, *ScopeStr, bInIsNonRealtime ? TEXT("False") : TEXT("True"));
127 Если (!NumHandles)
129   Возвращает DeviceInfo
132 Обновляет DeviceInfo операцией += с FString::Printf(TEXT(", Num Handles: %d"), *NumHandles)
134 Ветка препроцессора — #if INSTRUMENT_AUDIODEVICE_HANDLES
135   Если (InStackWalk)
137     Обновляет DeviceInfo операцией += с TEXT("\n            Active Handles:\n\n")
138     Перебор — for (const TPair<uint32, FString>& StackWalkPairs : *InStackWalk)
140       Обновляет DeviceInfo операцией += с StackWalkPairs.Value
141       Обновляет DeviceInfo операцией += с TEXT("\n\n")
146 Возвращает DeviceInfo
```

<a id="sym-1317743"></a>

## __anon33c808f50202

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 160 · function

```
__anon33c808f50202()
```

Лямбда AST · строки 160–164

```
159 Захват лямбды — []
161 Объявляет — FAudioDeviceParams Params;
162 Записывает в Params.Scope значение EAudioDeviceScope::Unique
163 Вызывает IntentionallyLeakedHandles.Add(FAudioDeviceManager::Get()->RequestAudioDevice(Params))
```

<a id="sym-1317744"></a>

## __anon33c808f50302

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 172 · function

```
__anon33c808f50302()
```

Лямбда AST · строки 172–176

```
171 Захват лямбды — []
173 Объявляет — FAudioDeviceParams Params;
174 Записывает в Params.Scope значение EAudioDeviceScope::Shared
175 Вызывает IntentionallyLeakedHandles.Add(FAudioDeviceManager::Get()->RequestAudioDevice(Params))
```

<a id="sym-1317745"></a>

## __anon33c808f50402

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 184 · function

```
__anon33c808f50402()
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — []
185 Вызывает IntentionallyLeakedHandles.Reset()
```

<a id="sym-1317746"></a>

## FAudioDeviceManager::FAudioDeviceManager

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 196 · function

```
FAudioDeviceManager::FAudioDeviceManager()
```

AST · строки 196–216

```
197 Инициализирует — : AudioDeviceModule(nullptr) , DeviceIDCounter(0) , NextResourceID(1) , SoloDeviceHandle(INDEX_NONE) , ActiveAudioDeviceID(INDEX_NONE) , bPlayAllDeviceAudio(false)
205 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
206   Записывает в AudioDebugger значение MakeUnique<Audio::FAudioDebugger>()
209   Объявляет — FString DebugSound;
210   Если (FParse::Value(FCommandLine::Get(), TEXT("DebugSound="), DebugSound))
212     Вызывает GetDebugger().SetAudioDebugSound(*DebugSound)
```

<a id="sym-1317747"></a>

## FAudioDeviceManager::~FAudioDeviceManager

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 219 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAudioDeviceManager::~FAudioDeviceManager()
```

AST · строки 219–262

```
221 Вызывает UE_LOGF(LogAudio, Display, "Beginning Audio Device Manager Shutdown (Module: %ls)...", *AudioMixerModuleName)
223 Объявляет — TArray<Audio::FDeviceId> DeviceIds;
225 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
226 Вызывает Devices.GetKeys(DeviceIds)
229 Если (DeviceIds.Num() > 0)
231   Вызывает UE_LOGF(LogAudio, Display, "Destroying %d Remaining Audio Device(s)...", DeviceIds.Num())
234   Перебор — for (Audio::FDeviceId DeviceId : DeviceIds)
238     Вызывает FAudioDeviceManagerDelegates::OnPreAudioDeviceDestroyed.Broadcast(DeviceId)
239     Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.Broadcast(DeviceId)
243 Вызывает FAudioThread::StopAudioThread()
245 Объявляет — TMap<Audio::FDeviceId, FAudioDeviceContainer> DevicesToShutdown;
247 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
248 Записывает в DevicesToShutdown значение MoveTemp(Devices)
256 Вызывает DevicesToShutdown.Reset()
257 Вызывает MainAudioDeviceHandle.Reset()
259 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.RemoveAll(this)
261 Записывает в InitPhase значение EInitPhase::Constructed
```

<a id="sym-1317748"></a>

## FAudioDeviceManager::GetAudioDeviceFromWorldContext

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 265 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FAudioDevice * FAudioDeviceManager::GetAudioDeviceFromWorldContext(const UObject * WorldContextObject)
```

AST · строки 265–274

```
267 Объявляет — UWorld* ThisWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
268 Если (!ThisWorld || !ThisWorld->bAllowAudioPlayback || ThisWorld->GetNetMode() == NM_DedicatedServer)
270   Возвращает nullptr
273 Возвращает ThisWorld->GetAudioDeviceRaw()
```

<a id="sym-1317749"></a>

## FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 276 · function

```
Audio::FMixerDevice * FAudioDeviceManager::GetAudioMixerDeviceFromWorldContext(const UObject * WorldContextObject)
```

AST · строки 276–283

```
278 Если (FAudioDevice* AudioDevice = GetAudioDeviceFromWorldContext(WorldContextObject))
280   Возвращает static_cast<Audio::FMixerDevice*>(AudioDevice)
282 Возвращает nullptr
```

<a id="sym-1317750"></a>

## FAudioDeviceManager::GetAudioDeviceModule

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 285 · function

```
IAudioDeviceModule * FAudioDeviceManager::GetAudioDeviceModule()
```

AST · строки 285–288

```
287 Возвращает AudioDeviceModule
```

<a id="sym-1317751"></a>

## FAudioDeviceManager::GetDefaultParamsForNewWorld

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 290 · function

```
FAudioDeviceParams FAudioDeviceManager::GetDefaultParamsForNewWorld()
```

AST · строки 290–311

```
292 Объявляет — bool bCreateNewAudioDeviceForPlayInEditor = false;
294 Ветка препроцессора — #if WITH_EDITOR
296   Если (GIsEditor)
298     Записывает в bCreateNewAudioDeviceForPlayInEditor значение GetDefault<ULevelEditorMiscSettings>()->bCreateNewAudioDeviceForPlayInEditor
301   Если (GCVarForcePieClientsToShareAudio)
303     Записывает в bCreateNewAudioDeviceForPlayInEditor значение false
307 Объявляет — FAudioDeviceParams Params;
308 Записывает в Params.Scope значение bCreateNewAudioDeviceForPlayInEditor ? EAudioDeviceScope::Unique : EAudioDeviceScope::Shared
310 Возвращает Params
```

<a id="sym-1317752"></a>

## FAudioDeviceManager::RequestAudioDevice

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 313 · function

```
FAudioDeviceHandle FAudioDeviceManager::RequestAudioDevice(const FAudioDeviceParams & InParams)
```

AST · строки 313–338

```
315 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
319 Если (InParams.Scope == EAudioDeviceScope::Unique && AudioDeviceModule->IsAudioDeviceClassMulticlient())
321   Возвращает CreateNewDevice(InParams)
323 Иначе
326   Перебор — for (auto& Device : Devices)
328     Если (CanUseAudioDevice(InParams, Device.Value))
330       Вызывает RegisterWorld(InParams.AssociatedWorld, Device.Key)
331       Возвращает BuildNewHandle(Device.Value, Device.Key, InParams)
336   Возвращает CreateNewDevice(InParams)
```

<a id="sym-1317753"></a>

## FAudioDeviceManager::RegisterWorld

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 340 · function

```
void FAudioDeviceManager::RegisterWorld(UWorld * InWorld,Audio::FDeviceId DeviceId)
```

AST · строки 340–356

```
342 Если (!InWorld)
344   Завершает вызов без значения
347 Если (FAudioDeviceContainer* DeviceContainer = Devices.Find(DeviceId))
349   Если (!DeviceContainer->WorldsUsingThisDevice.Contains(InWorld))
351     Вызывает UE_LOGF(LogAudio, Display, "Audio Device (ID: %d) registered with world '%ls'.", DeviceId, *InWorld->GetName())
352     Вызывает DeviceContainer->WorldsUsingThisDevice.AddUnique(InWorld)
353     Вызывает FAudioDeviceWorldDelegates::OnWorldRegisteredToAudioDevice.Broadcast(InWorld, DeviceId)
```

<a id="sym-1317754"></a>

## FAudioDeviceManager::UnregisterWorld

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 358 · function

```
void FAudioDeviceManager::UnregisterWorld(UWorld * InWorld,Audio::FDeviceId DeviceId)
```

AST · строки 358–379

```
360 Если (!InWorld)
362   Завершает вызов без значения
365 Если (FAudioDeviceContainer* DeviceContainer = Devices.Find(DeviceId))
367   Если (DeviceContainer->WorldsUsingThisDevice.Contains(InWorld))
369     Вызывает UE_LOGF(LogAudio, Display, "Audio Device unregistered from world '%ls'.", *InWorld->GetName())
370     Вызывает DeviceContainer->WorldsUsingThisDevice.Remove(InWorld)
371     Вызывает FAudioDeviceWorldDelegates::OnWorldUnregisteredWithAudioDevice.Broadcast(InWorld, DeviceId)
374   Если (MainAudioDeviceHandle.World.Get() == InWorld)
376     Вызывает MainAudioDeviceHandle.World.Reset()
```

<a id="sym-1317755"></a>

## FAudioDeviceManager::RegisterAudioInfoFactories

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 381 · function

```
void FAudioDeviceManager::RegisterAudioInfoFactories()
```

AST · строки 381–417

```
384 Объявляет — TArray<FString> AudioInfoModules;
385 Если (!GConfig->GetArray(TEXT("Audio"), TEXT("AudioInfoModules"), AudioInfoModules, GEngineIni))
388   Объявляет — static const TCHAR* DefaultInfoModuleNames[] = { TEXT("OpusAudioDecoder"), TEXT("VorbisAudioDecoder"), TEXT("AdpcmAudioDecoder"), TEXT("BinkAudioDecoder"), TEXT("RadAudioDecoder") };
391   Вызывает AudioInfoModules.Append(DefaultInfoModuleNames)
392   Вызывает UE_LOGF(LogAudio, Warning, "Audio:AudioInfoModules is not defined, defaulting to built in formats. (%ls)", *FString::JoinBy(AudioInfoModules, TEXT(", "), [](const FString& i) { return i; }))
397 Перебор — for (const FString& i : AudioInfoModules)
399   Вызывает FModuleManager::Get().LoadModuleChecked(*i)
403 Объявляет — TArray<FName> AllFormats;
404 Вызывает GetAudioFormatSettings().GetAllWaveFormats(AllFormats)
406 Объявляет — FString FailedFormatsString;
407 Объявляет — int32 NumFailedFormats = 0;
408 Перебор — for (FName i : AllFormats)
410   Если (!IAudioInfoFactoryRegistry::Get().Find(i))
412     Обновляет FailedFormatsString операцией += с FString::Printf(TEXT("'%s' "), *i.ToString())
413     Операция — NumFailedFormats++
416 Вызывает checkf(NumFailedFormats == 0, TEXT("Failed to find these required AudioFormats: [ %s]"), *FailedFormatsString)
```

<a id="sym-1317756"></a>

## FAudioDeviceManager::RegisterAudioInfoFactories::__anon33c808f50502

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 393 · function

```
FAudioDeviceManager::RegisterAudioInfoFactories::__anon33c808f50502(const FString& i)
```

Лямбда AST · строки 393–393

```
393 Захват лямбды — []
393 Возвращает i
```

<a id="sym-1317757"></a>

## FAudioDeviceManager::PreInitializeManager

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 419 · function

```
bool FAudioDeviceManager::PreInitializeManager()
```

AST · строки 419–429

```
421 Если (InitPhase == EInitPhase::Constructed)
424   Записывает в AudioFormatSettings значение MakePimpl<Audio::FAudioFormatSettings>(GConfig, GEngineIni, FPlatformProperties::IniPlatformName())
425   Вызывает RegisterAudioInfoFactories()
426   Записывает в InitPhase значение EInitPhase::PreInitialized
428 Возвращает InitPhase >= EInitPhase::PreInitialized
```

<a id="sym-1317758"></a>

## FAudioDeviceManager::InitializeManager

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 431 · function

```
bool FAudioDeviceManager::InitializeManager()
```

AST · строки 431–469

```
434 Если (InitPhase < EInitPhase::PreInitialized)
436   Если (!PreInitializeManager())
438     Возвращает false
443 Если (InitPhase == EInitPhase::PreInitialized )
445   Если (LoadDefaultAudioDeviceModule())
447     Вызывает check(AudioDeviceModule)
449     Объявляет — UAudioSettings* AudioSettings = GetMutableDefault<UAudioSettings>();
450     Вызывает check(AudioSettings)
452     Вызывает AudioSettings->LoadDefaultObjects()
453     Вызывает AudioSettings->RegisterParameterInterfaces()
455     Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("AudioMixer"))
457     Ветка препроцессора — #if WITH_EDITOR
458       Объявляет — IAudioEditorModule* AudioEditorModule = &FModuleManager::LoadModuleChecked<IAudioEditorModule>("AudioEditor");
459       Вызывает AudioEditorModule->RegisterEffectPresetAssetActions()
462     Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddRaw(this, &FAudioDeviceManager::AppWillEnterBackground)
464     Записывает в InitPhase значение EInitPhase::Initialized
468 Возвращает IsInitialized()
```

<a id="sym-1317759"></a>

## FAudioDeviceManager::CreateMainAudioDevice

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 471 · function

```
bool FAudioDeviceManager::CreateMainAudioDevice()
```

AST · строки 471–497

```
473 Если (!MainAudioDeviceHandle)
476   Объявляет — FAudioDeviceParams MainDeviceParams;
477   Записывает в MainDeviceParams.Scope значение EAudioDeviceScope::Shared
478   Записывает в MainDeviceParams.bIsNonRealtime значение false
479   Записывает в MainDeviceParams.AssociatedWorld значение GWorld
481   Записывает в MainAudioDeviceHandle значение RequestAudioDevice(MainDeviceParams)
483   Если (!MainAudioDeviceHandle)
485     Вызывает UE_LOGF(LogAudio, Display, "Main audio device could not be initialized. Please check the value for AudioMixerModuleName in [Platform]Engine.ini.")
486     Возвращает false
489   Если (GWorld)
491     Вызывает GWorld->SetAudioDevice(MainAudioDeviceHandle)
494   Вызывает FAudioThread::StartAudioThread()
496 Возвращает true
```

<a id="sym-1317760"></a>

## FAudioDeviceManager::LoadDefaultAudioDeviceModule

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 499 · function

```
bool FAudioDeviceManager::LoadDefaultAudioDeviceModule()
```

AST · строки 499–540

```
501 Вызывает check(!AudioDeviceModule)
503 Если (!AudioMixerModuleNameHotfixCVar.IsEmpty())
505   Вызывает UE_LOGF(LogAudio, Display, "Current AudioMixerModuleName hotfixed to be: %ls", *AudioMixerModuleNameHotfixCVar)
506   Записывает в AudioMixerModuleName значение AudioMixerModuleNameHotfixCVar
509 Объявляет — bool bForceNonRealtimeRenderer = FParse::Param(FCommandLine::Get(), TEXT("DeterministicAudio"));
511 Ветка препроцессора — #if WITH_EDITOR
513   Объявляет — FString TempMixerModuleName;
514   Вызывает GConfig->GetString(TEXT("/Script/AudioEditor.AudioEditorSettings"), TEXT("AudioMixerModuleName"), TempMixerModuleName, GEditorSettingsIni)
515   Если (!TempMixerModuleName.IsEmpty())
517     Записывает в AudioMixerModuleName значение TempMixerModuleName
522 Если (AudioMixerModuleName.IsEmpty())
525   Вызывает GConfig->GetString(TEXT("Audio"), TEXT("AudioMixerModuleName"), AudioMixerModuleName, GEngineIni)
528 Если (bForceNonRealtimeRenderer)
530   Записывает в AudioDeviceModule значение FModuleManager::LoadModulePtr<IAudioDeviceModule>(TEXT("NonRealtimeAudioRenderer"))
531   Возвращает AudioDeviceModule != nullptr
534 Если (AudioMixerModuleName.Len() > 0)
536   Записывает в AudioDeviceModule значение FModuleManager::LoadModulePtr<IAudioDeviceModule>(*AudioMixerModuleName)
539 Возвращает AudioDeviceModule != nullptr
```

<a id="sym-1317761"></a>

## FAudioDeviceManager::CreateNewDevice

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 542 · function

```
FAudioDeviceHandle FAudioDeviceManager::CreateNewDevice(const FAudioDeviceParams & InParams)
```

AST · строки 542–568

```
544 Объявляет — const Audio::FDeviceId DeviceID = GetNewDeviceID();
546 Объявляет — FString DeviceInfo = AudioDeviceManagerUtils::PrintDeviceInfo(DeviceID, InParams.Scope, InParams.bIsNonRealtime);
547 Вызывает UE_LOGF(LogAudio, Display, "Creating Audio Device: %ls", *DeviceInfo)
548 Вызывает Devices.Emplace(DeviceID, FAudioDeviceContainer(InParams, DeviceID, this))
550 Объявляет — FAudioDeviceContainer* ContainerPtr = Devices.Find(DeviceID);
551 Вызывает check(ContainerPtr)
552 Если (!ContainerPtr->Device)
554   Вызывает UE_LOGF(LogAudio, Display, "Destroying Audio Device %d: could not be initialized. Check AudioMixerModuleName in [Platform]Engine.ini.", DeviceID)
557   Вызывает Devices.Remove(DeviceID)
558   Возвращает FAudioDeviceHandle()
560 Иначе
562   Вызывает RegisterWorld(InParams.AssociatedWorld, DeviceID)
564   Объявляет — FAudioDeviceHandle Handle = BuildNewHandle(*ContainerPtr, DeviceID, InParams);
565   Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceCreated.Broadcast(DeviceID)
566   Возвращает Handle
```

<a id="sym-1317762"></a>

## FAudioDeviceManager::IsValidAudioDevice

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 570 · function

```
bool FAudioDeviceManager::IsValidAudioDevice(Audio::FDeviceId Handle) const
```

AST · строки 570–575

```
572 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
574 Возвращает Devices.Contains(Handle)
```

<a id="sym-1317763"></a>

## FAudioDeviceManager::IncrementDevice

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 577 · function

```
void FAudioDeviceManager::IncrementDevice(Audio::FDeviceId DeviceID)
```

AST · строки 577–586

```
579 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
582 Вызывает check(Devices.Contains(DeviceID))
584 Объявляет — FAudioDeviceContainer& Container = Devices[DeviceID];
585 Операция — Container.NumberOfHandlesToThisDevice++
```

<a id="sym-1317764"></a>

## FAudioDeviceManager::DecrementDevice

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 588 · function

```
void FAudioDeviceManager::DecrementDevice(Audio::FDeviceId DeviceID,UWorld * InWorld)
```

AST · строки 588–645

```
590 Объявляет — FAudioDevice* DeviceToTearDown = nullptr;
593 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
596 Если (Devices.Contains(DeviceID))
598   Объявляет — FAudioDeviceContainer& Container = Devices[DeviceID];
599   Вызывает check(Container.NumberOfHandlesToThisDevice > 0)
603   Объявляет — bool bDestroyingDevice = false;
604   Если (Container.NumberOfHandlesToThisDevice == 1)
606     Записывает в bDestroyingDevice значение true
609     Вызывает FAudioDeviceManagerDelegates::OnPreAudioDeviceDestroyed.Broadcast(DeviceID)
610     Вызывает FAudioDeviceManagerDelegates::OnAudioDeviceDestroyed.Broadcast(DeviceID)
613     Вызывает Container.Device->Deinitialize()
616     Если (DeviceID == ActiveAudioDeviceID)
618       Вызывает SetActiveDevice(MainAudioDeviceHandle.GetDeviceID())
621     Вызывает UnregisterWorld(InWorld, DeviceID)
624   Операция — Container.NumberOfHandlesToThisDevice--
627   Если (Container.NumberOfHandlesToThisDevice)
629     Вызывает ensureMsgf(!bDestroyingDevice, TEXT("AudioDevice Destruction Failure: 'OnAudioDeviceDestroyed' listener generated new persistent handle(s) to AudioDevice."))
631   Иначе
633     Вызывает Swap(DeviceToTearDown, Container.Device)
634     Вызывает Devices.Remove(DeviceID)
639 Если (DeviceToTearDown)
641   Вызывает DeviceToTearDown->FadeOut()
642   Вызывает DeviceToTearDown->Teardown()
643   Операция — delete DeviceToTearDown
```

<a id="sym-1317765"></a>

## FAudioDeviceManager::BuildNewHandle

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 647 · function

```
FAudioDeviceHandle FAudioDeviceManager::BuildNewHandle(FAudioDeviceContainer & Container,Audio::FDeviceId DeviceID,const FAudioDeviceParams & InParams)
```

AST · строки 647–651

```
649 Вызывает FAudioDeviceManager::Get()->IncrementDevice(DeviceID)
650 Возвращает FAudioDeviceHandle(Container.Device, DeviceID, InParams.AssociatedWorld)
```

<a id="sym-1317766"></a>

## FAudioDeviceManager::CanUseAudioDevice

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 653 · function

```
bool FAudioDeviceManager::CanUseAudioDevice(const FAudioDeviceParams & InParams,const FAudioDeviceContainer & InContainer)
```

AST · строки 653–658

```
655 Возвращает InContainer.Scope == EAudioDeviceScope::Shared && InParams.AudioModule == InContainer.SpecifiedModule && InParams.bIsNonRealtime == InContainer.bIsNonRealtime
```

<a id="sym-1317767"></a>

## FAudioDeviceManager::CreateUniqueStackWalkID

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 661 · function

```
uint32 FAudioDeviceManager::CreateUniqueStackWalkID()
```

AST · строки 661–665

```
663 Объявляет — static uint32 UniqueStackWalkID = 0;
664 Возвращает UniqueStackWalkID++
```

<a id="sym-1317768"></a>

## FAudioDeviceManager::GetAudioDevice

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 668 · function

```
FAudioDeviceHandle FAudioDeviceManager::GetAudioDevice(Audio::FDeviceId InDeviceID)
```

AST · строки 668–682

```
670 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
671 Объявляет — FAudioDeviceContainer* Container = Devices.Find(InDeviceID);
673 Если (Container)
675   Объявляет — FAudioDeviceParams Params = FAudioDeviceParams();
676   Возвращает BuildNewHandle(*Container, InDeviceID, Params)
678 Иначе
680   Возвращает FAudioDeviceHandle()
```

<a id="sym-1317769"></a>

## FAudioDeviceManager::GetAudioDeviceRaw

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 684 · function

```
FAudioDevice * FAudioDeviceManager::GetAudioDeviceRaw(Audio::FDeviceId InDeviceID)
```

AST · строки 684–696

```
686 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
687 Если (!IsValidAudioDevice(InDeviceID))
689   Возвращает nullptr
692 Объявляет — FAudioDevice* AudioDevice = Devices[InDeviceID].Device;
693 Вызывает check(AudioDevice != nullptr)
695 Возвращает AudioDevice
```

<a id="sym-1317770"></a>

## FAudioDeviceManager::GetAudioDeviceRaw

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 698 · function

```
const FAudioDevice * FAudioDeviceManager::GetAudioDeviceRaw(Audio::FDeviceId InDeviceID) const
```

AST · строки 698–710

```
700 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
701 Если (!IsValidAudioDevice(InDeviceID))
703   Возвращает nullptr
706 Объявляет — const FAudioDevice* AudioDevice = Devices[InDeviceID].Device;
707 Вызывает check(AudioDevice != nullptr)
709 Возвращает AudioDevice
```

<a id="sym-1317771"></a>

## FAudioDeviceManager::SetAudioDevice

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 712 · function

```
void FAudioDeviceManager::SetAudioDevice(UWorld & InWorld,Audio::FDeviceId InDeviceID)
```

AST · строки 712–729

```
714 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
716 Если (FAudioDeviceContainer* Container = Devices.Find(InDeviceID))
718   Объявляет — FAudioDeviceParams Params = FAudioDeviceParams();
719   Записывает в Params.AssociatedWorld значение &InWorld
720   Объявляет — FAudioDeviceHandle Handle = BuildNewHandle(*Container, InDeviceID, Params);
721   Вызывает InWorld.SetAudioDevice(Handle)
723 Иначе
725   Объявляет — static const FAudioDeviceHandle InvalidHandle;
726   Вызывает InWorld.SetAudioDevice(InvalidHandle)
```

<a id="sym-1317772"></a>

## FAudioDeviceManager::PreInitialize

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 731 · function

```
bool FAudioDeviceManager::PreInitialize()
```

AST · строки 731–752

```
737 Если (FAudioDeviceManager* Adm = GetOrCreate())
739   Вызывает UE_LOGF(LogAudio, Display, "Pre-Initializing Audio Device Manager...")
740   Если (Adm->PreInitializeManager())
742     Вызывает UE_LOGF(LogAudio, Display, "Audio Device Manager Pre-Initialized")
744   Иначе
746     Вызывает UE_LOGF(LogAudio, Warning, "Audio Device Manager Pre-Initialization Failed!")
747     Операция — delete Adm
748     Записывает в Singleton значение nullptr
751 Возвращает Singleton && Singleton->InitPhase >= EInitPhase::PreInitialized
```

<a id="sym-1317773"></a>

## FAudioDeviceManager::Initialize

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 754 · function

```
bool FAudioDeviceManager::Initialize()
```

AST · строки 754–771

```
756 Если (FAudioDeviceManager* Adm = GetOrCreate())
758   Вызывает UE_LOGF(LogAudio, Display, "Initializing Audio Device Manager...")
759   Если (Adm->InitializeManager())
761     Вызывает UE_LOGF(LogAudio, Display, "Audio Device Manager Initialized")
763   Иначе
765     Вызывает UE_LOGF(LogAudio, Warning, "Audio Device Manager Initialization Failed!")
766     Операция — delete Adm
767     Записывает в Singleton значение nullptr
770 Возвращает Singleton && Singleton->IsInitialized()
```

<a id="sym-1317774"></a>

## FAudioDeviceManager::Get

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 773 · function

```
FAudioDeviceManager * FAudioDeviceManager::Get()
```

AST · строки 773–780

```
775 Если (Singleton && Singleton->IsInitialized())
777   Возвращает Singleton
779 Возвращает nullptr
```

<a id="sym-1317775"></a>

## FAudioDeviceManager::GetOrCreate

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 782 · function

```
FAudioDeviceManager * FAudioDeviceManager::GetOrCreate()
```

AST · строки 782–803

```
784 Если (!Singleton)
786   Если (FApp::CanEverRenderAudio())
788     Записывает в Singleton значение new FAudioDeviceManager()
790   Иначе
792     Объявляет — static bool bDoOnce = false;
793     Если (!bDoOnce)
795       Вызывает UE_LOGF(LogAudio, Display, "Audio Device Manager not initializing due to all audio being disabled. If this is not intentional, please check command line arguments for \"-nosound\".")
797       Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("AllAudioDisabled"))
798       Записывает в bDoOnce значение true
802 Возвращает Singleton
```

<a id="sym-1317776"></a>

## FAudioDeviceManager::Shutdown

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 804 · function

```
void FAudioDeviceManager::Shutdown()
```

AST · строки 804–812

```
806 Если (Singleton)
808   Операция — delete Singleton
809   Записывает в Singleton значение nullptr
810   Вызывает UE_LOGF(LogAudio, Display, "Audio Device Manager Shutdown")
```

<a id="sym-1317777"></a>

## FAudioDeviceManager::GetActiveAudioDevice

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 814 · function

```
FAudioDeviceHandle FAudioDeviceManager::GetActiveAudioDevice()
```

AST · строки 814–827

```
816 Если (ActiveAudioDeviceID != INDEX_NONE)
818   Объявляет — FAudioDeviceHandle ActiveAudioDeviceHandle = GetAudioDevice(ActiveAudioDeviceID);
820   Если (ActiveAudioDeviceHandle)
822     Возвращает ActiveAudioDeviceHandle
826 Возвращает MainAudioDeviceHandle
```

<a id="sym-1317778"></a>

## FAudioDeviceManager::UpdateActiveAudioDevices

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 829 · function

```
void FAudioDeviceManager::UpdateActiveAudioDevices(bool bGameTicking)
```

AST · строки 829–848

```
832 Если (GCVarEnableAudioThreadWait)
834   Вызывает SyncFence.Wait()
837 Вызывает IterateOverAllDevices( [&bGameTicking](Audio::FDeviceId, FAudioDevice* InDevice) { InDevice->Update(bGameTicking); } )
844 Если (GCVarEnableAudioThreadWait)
846   Вызывает SyncFence.BeginFence()
```

<a id="sym-1317779"></a>

## FAudioDeviceManager::UpdateActiveAudioDevices::__anon33c808f50602

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 839 · function

```
FAudioDeviceManager::UpdateActiveAudioDevices::__anon33c808f50602(Audio::FDeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 839–841

```
838 Захват лямбды — [&bGameTicking]
840 Вызывает InDevice->Update(bGameTicking)
```

<a id="sym-1317780"></a>

## FAudioDeviceManager::IterateOverAllDevices

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 850 · function

```
void FAudioDeviceManager::IterateOverAllDevices(TUniqueFunction<void (Audio::FDeviceId,FAudioDevice *)> ForEachDevice)
```

AST · строки 850–866

```
852 Объявляет — TArray<Audio::FDeviceId> DeviceIDs;
854 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
855 Вызывает Devices.GetKeys(DeviceIDs)
858 Перебор — for (const Audio::FDeviceId DeviceID : DeviceIDs)
860   Объявляет — FAudioDeviceHandle DeviceHandle = GetAudioDevice(DeviceID);
861   Если (DeviceHandle.IsValid())
863     Вызывает ForEachDevice(DeviceID, DeviceHandle.GetAudioDevice())
```

<a id="sym-1317781"></a>

## FAudioDeviceManager::IterateOverAllDevices

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 868 · function

```
void FAudioDeviceManager::IterateOverAllDevices(TUniqueFunction<void (Audio::FDeviceId,const FAudioDevice *)> ForEachDevice) const
```

AST · строки 868–883

```
870 Объявляет — TArray<Audio::FDeviceId> DeviceIDs;
872 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
873 Вызывает Devices.GetKeys(DeviceIDs)
876 Перебор — for (const Audio::FDeviceId DeviceID : DeviceIDs)
878   Если (const FAudioDevice* Device = GetAudioDeviceRaw(DeviceID))
880     Вызывает ForEachDevice(DeviceID, Device)
```

<a id="sym-1317782"></a>

## FAudioDeviceManager::AddReferencedObjects

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 885 · function

```
void FAudioDeviceManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 885–910

```
887 Ветка препроцессора — #if !WITH_EDITORONLY_DATA
904 Вызывает IterateOverAllDevices( [&Collector](Audio::FDeviceId, FAudioDevice* InDevice) { InDevice->AddReferencedObjects(Collector); } )
```

<a id="sym-1317783"></a>

## FAudioDeviceManager::AddReferencedObjects::__anon33c808f50702

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 906 · function

```
FAudioDeviceManager::AddReferencedObjects::__anon33c808f50702(Audio::FDeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 906–908

```
905 Захват лямбды — [&Collector]
907 Вызывает InDevice->AddReferencedObjects(Collector)
```

<a id="sym-1317784"></a>

## FAudioDeviceManager::StopSoundsUsingResource

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 912 · function

```
void FAudioDeviceManager::StopSoundsUsingResource(USoundWave * InSoundWave,TArray<UAudioComponent * > * StoppedComponents)
```

AST · строки 912–920

```
914 Вызывает IterateOverAllDevices( [&InSoundWave, &StoppedComponents](Audio::FDeviceId, FAudioDevice* InDevice) { InDevice->StopSoundsUsingResource(InSoundWave, StoppedComponents); } )
```

<a id="sym-1317785"></a>

## FAudioDeviceManager::StopSoundsUsingResource::__anon33c808f50802

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 916 · function

```
FAudioDeviceManager::StopSoundsUsingResource::__anon33c808f50802(Audio::FDeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 916–918

```
915 Захват лямбды — [&InSoundWave, &StoppedComponents]
917 Вызывает InDevice->StopSoundsUsingResource(InSoundWave, StoppedComponents)
```

<a id="sym-1317786"></a>

## FAudioDeviceManager::RegisterSoundClass

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 922 · function

```
void FAudioDeviceManager::RegisterSoundClass(USoundClass * SoundClass)
```

AST · строки 922–930

```
924 Вызывает IterateOverAllDevices( [&SoundClass](Audio::FDeviceId, FAudioDevice* InDevice) { InDevice->RegisterSoundClass(SoundClass); } )
```

<a id="sym-1317787"></a>

## FAudioDeviceManager::RegisterSoundClass::__anon33c808f50902

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 926 · function

```
FAudioDeviceManager::RegisterSoundClass::__anon33c808f50902(Audio::FDeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 926–928

```
925 Захват лямбды — [&SoundClass]
927 Вызывает InDevice->RegisterSoundClass(SoundClass)
```

<a id="sym-1317788"></a>

## FAudioDeviceManager::UnregisterSoundClass

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 932 · function

```
void FAudioDeviceManager::UnregisterSoundClass(USoundClass * SoundClass)
```

AST · строки 932–940

```
934 Вызывает IterateOverAllDevices( [&SoundClass](Audio::FDeviceId, FAudioDevice* InDevice) { InDevice->UnregisterSoundClass(SoundClass); } )
```

<a id="sym-1317789"></a>

## FAudioDeviceManager::UnregisterSoundClass::__anon33c808f50a02

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 936 · function

```
FAudioDeviceManager::UnregisterSoundClass::__anon33c808f50a02(Audio::FDeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 936–938

```
935 Захват лямбды — [&SoundClass]
937 Вызывает InDevice->UnregisterSoundClass(SoundClass)
```

<a id="sym-1317790"></a>

## FAudioDeviceManager::InitSoundClasses

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 942 · function

```
void FAudioDeviceManager::InitSoundClasses()
```

AST · строки 942–950

```
944 Вызывает IterateOverAllDevices( [](Audio::FDeviceId, FAudioDevice* InDevice) { InDevice->InitSoundClasses(); } )
```

<a id="sym-1317791"></a>

## FAudioDeviceManager::InitSoundClasses::__anon33c808f50b02

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 946 · function

```
FAudioDeviceManager::InitSoundClasses::__anon33c808f50b02(Audio::FDeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 946–948

```
945 Захват лямбды — []
947 Вызывает InDevice->InitSoundClasses()
```

<a id="sym-1317792"></a>

## FAudioDeviceManager::RegisterSoundSubmix

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 952 · function

```
void FAudioDeviceManager::RegisterSoundSubmix(USoundSubmixBase * SoundSubmix)
```

AST · строки 952–960

```
954 Вызывает IterateOverAllDevices( [&SoundSubmix](Audio::FDeviceId, FAudioDevice* InDevice) { InDevice->RegisterSoundSubmix(SoundSubmix, true); } )
```

<a id="sym-1317793"></a>

## FAudioDeviceManager::RegisterSoundSubmix::__anon33c808f50c02

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 956 · function

```
FAudioDeviceManager::RegisterSoundSubmix::__anon33c808f50c02(Audio::FDeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 956–958

```
955 Захват лямбды — [&SoundSubmix]
957 Вызывает InDevice->RegisterSoundSubmix(SoundSubmix, true)
```

<a id="sym-1317794"></a>

## FAudioDeviceManager::UnregisterSoundSubmix

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 962 · function

```
void FAudioDeviceManager::UnregisterSoundSubmix(const USoundSubmixBase * SoundSubmix)
```

AST · строки 962–970

```
964 Вызывает IterateOverAllDevices( [&SoundSubmix](Audio::FDeviceId, FAudioDevice* InDevice) { InDevice->UnregisterSoundSubmix(SoundSubmix, true); } )
```

<a id="sym-1317795"></a>

## FAudioDeviceManager::UnregisterSoundSubmix::__anon33c808f50d02

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 966 · function

```
FAudioDeviceManager::UnregisterSoundSubmix::__anon33c808f50d02(Audio::FDeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 966–968

```
965 Захват лямбды — [&SoundSubmix]
967 Вызывает InDevice->UnregisterSoundSubmix(SoundSubmix, true)
```

<a id="sym-1317796"></a>

## FAudioDeviceManager::InitSoundSubmixes

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 972 · function

```
void FAudioDeviceManager::InitSoundSubmixes()
```

AST · строки 972–980

```
974 Вызывает IterateOverAllDevices( [](Audio::FDeviceId, FAudioDevice* InDevice) { InDevice->InitSoundSubmixes(); } )
```

<a id="sym-1317797"></a>

## FAudioDeviceManager::InitSoundSubmixes::__anon33c808f50e02

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 976 · function

```
FAudioDeviceManager::InitSoundSubmixes::__anon33c808f50e02(Audio::FDeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 976–978

```
975 Захват лямбды — []
977 Вызывает InDevice->InitSoundSubmixes()
```

<a id="sym-1317798"></a>

## FAudioDeviceManager::InitSoundEffectPresets

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 982 · function

```
void FAudioDeviceManager::InitSoundEffectPresets()
```

AST · строки 982–985

```
983 Пустое тело функции.
```

<a id="sym-1317799"></a>

## FAudioDeviceManager::UpdateSourceEffectChain

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 987 · function

```
void FAudioDeviceManager::UpdateSourceEffectChain(const uint32 SourceEffectChainId,const TArray<FSourceEffectChainEntry> & SourceEffectChain,const bool bPlayEffectChainTails)
```

AST · строки 987–995

```
989 Вызывает IterateOverAllDevices( [&SourceEffectChainId, &SourceEffectChain, &bPlayEffectChainTails](Audio::FDeviceId, FAudioDevice* InDevice) { InDevice->UpdateSourceEffectChain(SourceEffectChainId, SourceEffectChain, bPlayEffectChainTails); } )
```

<a id="sym-1317800"></a>

## FAudioDeviceManager::UpdateSourceEffectChain::__anon33c808f50f02

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 991 · function

```
FAudioDeviceManager::UpdateSourceEffectChain::__anon33c808f50f02(Audio::FDeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 991–993

```
990 Захват лямбды — [&SourceEffectChainId, &SourceEffectChain, &bPlayEffectChainTails]
992 Вызывает InDevice->UpdateSourceEffectChain(SourceEffectChainId, SourceEffectChain, bPlayEffectChainTails)
```

<a id="sym-1317801"></a>

## FAudioDeviceManager::UpdateSubmix

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 997 · function

```
void FAudioDeviceManager::UpdateSubmix(USoundSubmixBase * SoundSubmix)
```

AST · строки 997–1005

```
999 Вызывает IterateOverAllDevices( [&SoundSubmix](Audio::FDeviceId, FAudioDevice* InDevice) { InDevice->UpdateSubmixProperties(SoundSubmix); } )
```

<a id="sym-1317802"></a>

## FAudioDeviceManager::UpdateSubmix::__anon33c808f51002

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1001 · function

```
FAudioDeviceManager::UpdateSubmix::__anon33c808f51002(Audio::FDeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 1001–1003

```
1000 Захват лямбды — [&SoundSubmix]
1002 Вызывает InDevice->UpdateSubmixProperties(SoundSubmix)
```

<a id="sym-1317803"></a>

## FAudioDeviceManager::SetActiveDevice

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1007 · function

```
void FAudioDeviceManager::SetActiveDevice(uint32 InAudioDeviceHandle)
```

AST · строки 1007–1030

```
1010 Если (SoloDeviceHandle == INDEX_NONE)
1012   Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
1014   Перебор — for (auto& DeviceContainer : Devices)
1016     Вызывает check(DeviceContainer.Value.Device)
1017     Объявляет — FAudioDevice* AudioDevice = DeviceContainer.Value.Device;
1019     Если (DeviceContainer.Key == InAudioDeviceHandle)
1021       Записывает в ActiveAudioDeviceID значение InAudioDeviceHandle
1022       Вызывает AudioDevice->SetDeviceMuted(false)
1024     Иначе
1026       Вызывает AudioDevice->SetDeviceMuted(true)
```

<a id="sym-1317804"></a>

## FAudioDeviceManager::SetSoloDevice

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1032 · function

```
void FAudioDeviceManager::SetSoloDevice(Audio::FDeviceId InAudioDeviceHandle)
```

AST · строки 1032–1056

```
1034 Записывает в SoloDeviceHandle значение InAudioDeviceHandle
1035 Если (SoloDeviceHandle != INDEX_NONE)
1037   Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
1038   Перебор — for (auto& DeviceContainer : Devices)
1040     Вызывает check(DeviceContainer.Value.Device)
1041     Вызывает check(DeviceContainer.Key == DeviceContainer.Value.Device->DeviceID)
1042     Объявляет — FAudioDevice*& AudioDevice = DeviceContainer.Value.Device;
1045     Если (AudioDevice->DeviceID == InAudioDeviceHandle)
1047       Записывает в ActiveAudioDeviceID значение InAudioDeviceHandle
1048       Вызывает AudioDevice->SetDeviceMuted(false)
1050     Иначе
1052       Вызывает AudioDevice->SetDeviceMuted(true)
```

<a id="sym-1317805"></a>

## FAudioDeviceManager::GetNumActiveAudioDevices

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1059 · function

```
uint8 FAudioDeviceManager::GetNumActiveAudioDevices() const
```

AST · строки 1059–1063

```
1061 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
1062 Возвращает Devices.Num()
```

<a id="sym-1317806"></a>

## FAudioDeviceManager::GetNumMainAudioDeviceWorlds

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1065 · function

```
uint8 FAudioDeviceManager::GetNumMainAudioDeviceWorlds() const
```

AST · строки 1065–1078

```
1067 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
1069 Объявляет — const Audio::FDeviceId MainDeviceID = MainAudioDeviceHandle.GetDeviceID();
1070 Если (Devices.Contains(MainDeviceID))
1072   Возвращает Devices[MainDeviceID].WorldsUsingThisDevice.Num()
1074 Иначе
1076   Возвращает 0
```

<a id="sym-1317807"></a>

## FAudioDeviceManager::GetAudioDevices

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1080 · function

```
TArray<FAudioDevice * > FAudioDeviceManager::GetAudioDevices() const
```

AST · строки 1080–1093

```
1082 Объявляет — TArray<FAudioDevice*> DeviceList;
1085 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
1086 Вызывает Algo::Transform(Devices, DeviceList, [](const TPair<Audio::FDeviceId, FAudioDeviceContainer>& Pair) { return Pair.Value.Device; })
1092 Возвращает DeviceList
```

<a id="sym-1317808"></a>

## FAudioDeviceManager::GetAudioDevices::__anon33c808f51102

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1087 · function

```
FAudioDeviceManager::GetAudioDevices::__anon33c808f51102(const TPair<Audio::FDeviceId, FAudioDeviceContainer>& Pair)
```

Лямбда AST · строки 1087–1089

```
1086 Захват лямбды — []
1088 Возвращает Pair.Value.Device
```

<a id="sym-1317809"></a>

## FAudioDeviceManager::GetWorldsUsingAudioDevice

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1095 · function

```
TArray<UWorld * > FAudioDeviceManager::GetWorldsUsingAudioDevice(const Audio::FDeviceId & InID) const
```

AST · строки 1095–1106

```
1098 Объявляет — FScopeLock ScopeLock(&DeviceMapCriticalSection);
1099 Если (Devices.Contains(InID))
1101   Возвращает Devices[InID].WorldsUsingThisDevice
1105 Возвращает { }
```

<a id="sym-1317810"></a>

## FAudioDeviceManager::AddStackWalkForContainer

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1109 · function

```
void FAudioDeviceManager::AddStackWalkForContainer(Audio::FDeviceId InId,uint32 StackWalkID,FString && InStackWalk)
```

AST · строки 1109–1115

```
1111 Вызывает check(Devices.Contains(InId))
1112 Вызывает check(!Devices[InId].HandleCreationStackWalks.Contains(StackWalkID))
1113 Объявляет — FAudioDeviceContainer& Container = Devices[InId];
1114 Вызывает Container.HandleCreationStackWalks.Add(StackWalkID, MoveTemp(InStackWalk))
```

<a id="sym-1317811"></a>

## FAudioDeviceManager::RemoveStackWalkForContainer

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1117 · function

```
void FAudioDeviceManager::RemoveStackWalkForContainer(Audio::FDeviceId InId,uint32 StackWalkID)
```

AST · строки 1117–1127

```
1119 Если (!Devices.Contains(InId))
1121   Завершает вызов без значения
1124 Вызывает check(Devices[InId].HandleCreationStackWalks.Contains(StackWalkID))
1125 Объявляет — FAudioDeviceContainer& Container = Devices[InId];
1126 Вызывает Container.HandleCreationStackWalks.Remove(StackWalkID)
```

<a id="sym-1317812"></a>

## FAudioDeviceManager::LogListOfAudioDevices

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1130 · function

```
void FAudioDeviceManager::LogListOfAudioDevices()
```

AST с фрагментами · строки 1130–1148

```
1132 Объявляет — FString ListOfDevices;
1134 Перебор — for (const TPair<Audio::FDeviceId, FAudioDeviceContainer>& DevicePair : Devices)
1136   Обновляет ListOfDevices операцией += с AudioDeviceManagerUtils::PrintDeviceInfo( DevicePair.Key, DevicePair.Value.Scope, DevicePair.Value.bIsNonRealtime, &DevicePair.Value.NumberOfHandlesToThisDevice #if INSTRUMENT_AUDIODEVICE_HANDLES , &DevicePair.Value.HandleCreationStackWalks #endif )
1147 Вызывает UE_LOGF(LogAudio, Display, "Active Audio Devices:\n%ls", *ListOfDevices)
```

<a id="sym-1317813"></a>

## FAudioDeviceManager::GetAudioFormatSettings

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1150 · function

```
Audio::FAudioFormatSettings & FAudioDeviceManager::GetAudioFormatSettings() const
```

Границы Ctags · строки 1150–1154

```
1152 Вызывает check(AudioFormatSettings.IsValid())
1153 Возвращает *AudioFormatSettings
```

<a id="sym-1317814"></a>

## FAudioDeviceManager::GetNewDeviceID

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1156 · function

```
uint32 FAudioDeviceManager::GetNewDeviceID()
```

AST · строки 1156–1159

```
1158 Возвращает ++DeviceIDCounter
```

<a id="sym-1317815"></a>

## FAudioDeviceManager::StopSourcesUsingBuffer

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1162 · function

```
void FAudioDeviceManager::StopSourcesUsingBuffer(FSoundBuffer *)
```

AST · строки 1162–1164

```
1163 Пустое тело функции.
```

<a id="sym-1317816"></a>

## FAudioDeviceManager::TrackResource

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1167 · function

```
void FAudioDeviceManager::TrackResource(USoundWave * SoundWave,FSoundBuffer * Buffer)
```

AST · строки 1167–1178

```
1170 Объявляет — int32 ResourceID = NextResourceID++;
1171 Записывает в Buffer->ResourceID значение ResourceID
1172 Записывает в SoundWave->ResourceID значение ResourceID
1174 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1176   Записывает в Buffer->ResourceName значение SoundWave->GetPathName()
```

<a id="sym-1317817"></a>

## FAudioDeviceManager::FreeResource

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1180 · function

```
void FAudioDeviceManager::FreeResource(USoundWave * SoundWave)
```

AST · строки 1180–1190

```
1182 Если (SoundWave->ResourceID)
1185   Записывает в SoundWave->DecompressionType значение DTYPE_Setup
1186   Вызывает SoundWave->SetPrecacheState(ESoundWavePrecacheState::NotStarted)
1188   Записывает в SoundWave->ResourceID значение 0
```

<a id="sym-1317818"></a>

## FAudioDeviceManager::FreeBufferResource

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1193 · function

```
void FAudioDeviceManager::FreeBufferResource(FSoundBuffer * SoundBuffer)
```

AST · строки 1193–1202

```
1195 Если (SoundBuffer)
1198   Вызывает SoundBuffer->EnsureRealtimeTaskCompletion()
1199   Операция — delete SoundBuffer
1200   Записывает в SoundBuffer значение nullptr
```

<a id="sym-1317819"></a>

## FAudioDeviceManager::GetSoundBufferForResourceID

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1205 · function

```
FSoundBuffer * FAudioDeviceManager::GetSoundBufferForResourceID(uint32 ResourceID)
```

AST · строки 1205–1208

```
1207 Возвращает {}
```

<a id="sym-1317820"></a>

## FAudioDeviceManager::RemoveSoundBufferForResourceID

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1211 · function

```
void FAudioDeviceManager::RemoveSoundBufferForResourceID(uint32)
```

AST · строки 1211–1213

```
1212 Пустое тело функции.
```

<a id="sym-1317821"></a>

## FAudioDeviceManager::RemoveSoundMix

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1215 · function

```
void FAudioDeviceManager::RemoveSoundMix(USoundMix * SoundMix)
```

AST · строки 1215–1235

```
1217 Если (!IsInAudioThread())
1219   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.RemoveSoundMix"), STAT_AudioRemoveSoundMix, STATGROUP_AudioThreadCommands)
1221   Объявляет — FAudioDeviceManager* AudioDeviceManager = this;
1222   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDeviceManager, SoundMix]() { AudioDeviceManager->RemoveSoundMix(SoundMix); }, GET_STATID(STAT_AudioRemoveSoundMix))
1228   Завершает вызов без значения
1231 Вызывает IterateOverAllDevices([SoundMix](Audio::FDeviceId Id, FAudioDevice* Device) { Device->RemoveSoundMix(SoundMix); })
```

<a id="sym-1317822"></a>

## FAudioDeviceManager::RemoveSoundMix::__anon33c808f51202

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1223 · function

```
FAudioDeviceManager::RemoveSoundMix::__anon33c808f51202()
```

Лямбда AST · строки 1223–1226

```
1222 Захват лямбды — [AudioDeviceManager, SoundMix]
1224 Вызывает AudioDeviceManager->RemoveSoundMix(SoundMix)
```

<a id="sym-1317823"></a>

## FAudioDeviceManager::RemoveSoundMix::__anon33c808f51302

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1232 · function

```
FAudioDeviceManager::RemoveSoundMix::__anon33c808f51302(Audio::FDeviceId Id, FAudioDevice* Device)
```

Лямбда AST · строки 1232–1234

```
1231 Захват лямбды — [SoundMix]
1233 Вызывает Device->RemoveSoundMix(SoundMix)
```

<a id="sym-1317824"></a>

## FAudioDeviceManager::TogglePlayAllDeviceAudio

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1237 · function

```
void FAudioDeviceManager::TogglePlayAllDeviceAudio()
```

AST · строки 1237–1254

```
1239 Если (!IsInAudioThread())
1241   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.TogglePlayAllDeviceAudio"), STAT_TogglePlayAllDeviceAudio, STATGROUP_AudioThreadCommands)
1243   Объявляет — FAudioDeviceManager* AudioDeviceManager = this;
1244   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDeviceManager]() { AudioDeviceManager->TogglePlayAllDeviceAudio(); }, GET_STATID(STAT_TogglePlayAllDeviceAudio))
1250   Завершает вызов без значения
1253 Записывает в bPlayAllDeviceAudio значение !bPlayAllDeviceAudio
```

<a id="sym-1317825"></a>

## FAudioDeviceManager::TogglePlayAllDeviceAudio::__anon33c808f51402

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1245 · function

```
FAudioDeviceManager::TogglePlayAllDeviceAudio::__anon33c808f51402()
```

Лямбда AST · строки 1245–1248

```
1244 Захват лямбды — [AudioDeviceManager]
1246 Вызывает AudioDeviceManager->TogglePlayAllDeviceAudio()
```

<a id="sym-1317826"></a>

## FAudioDeviceManager::IsAlwaysPlayNonRealtimeDeviceAudio

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1256 · function

```
bool FAudioDeviceManager::IsAlwaysPlayNonRealtimeDeviceAudio() const
```

Результат определяет оператор != для левого операнда GCVarNeverMuteNonRealtimeAudioDevices и правого операнда 0.

AST · строки 1256–1259

```
1258 Возвращает GCVarNeverMuteNonRealtimeAudioDevices != 0
```

<a id="sym-1317827"></a>

## FAudioDeviceManager::IsVisualizeDebug3dEnabled

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1261 · function

```
bool FAudioDeviceManager::IsVisualizeDebug3dEnabled() const
```

AST · строки 1261–1268

```
1263 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
1264   Возвращает GetDebugger().IsVisualizeDebug3dEnabled() || CVarIsVisualizeEnabled
1265   Ветка препроцессора — #else // ENABLE_AUDIO_DEBUG
1266     Возвращает false
```

<a id="sym-1317828"></a>

## FAudioDeviceManager::ToggleVisualize3dDebug

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1270 · function

```
void FAudioDeviceManager::ToggleVisualize3dDebug()
```

AST · строки 1270–1289

```
1272 Ветка препроцессора — #if ENABLE_AUDIO_DEBUG
1273   Если (!IsInAudioThread())
1275     Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.ToggleVisualize3dDebug"), STAT_ToggleVisualize3dDebug, STATGROUP_AudioThreadCommands)
1277     Объявляет — FAudioDeviceManager* AudioDeviceManager = this;
1278     Вызывает FAudioThread::RunCommandOnAudioThread([AudioDeviceManager]() { AudioDeviceManager->ToggleVisualize3dDebug(); }, GET_STATID(STAT_ToggleVisualize3dDebug))
1284     Завершает вызов без значения
1287   Вызывает GetDebugger().ToggleVisualizeDebug3dEnabled()
```

<a id="sym-1317829"></a>

## FAudioDeviceManager::ToggleVisualize3dDebug::__anon33c808f51502

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1279 · function

```
FAudioDeviceManager::ToggleVisualize3dDebug::__anon33c808f51502()
```

Лямбда AST · строки 1279–1282

```
1278 Захват лямбды — [AudioDeviceManager]
1280 Вызывает AudioDeviceManager->ToggleVisualize3dDebug()
```

<a id="sym-1317830"></a>

## FAudioDeviceManager::GetDynamicSoundVolume

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1291 · function

```
float FAudioDeviceManager::GetDynamicSoundVolume(ESoundType SoundType,const FName & SoundName) const
```

AST · строки 1291–1302

```
1293 Вызывает check(IsInAudioThread())
1295 Объявляет — TTuple<ESoundType, FName> SoundKey(SoundType, SoundName);
1296 Если (const float* Volume = DynamicSoundVolumes.Find(SoundKey))
1298   Возвращает FMath::Max(0.0f, *Volume)
1301 Возвращает 1.0f
```

<a id="sym-1317831"></a>

## FAudioDeviceManager::ResetAllDynamicSoundVolumes

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1304 · function

```
void FAudioDeviceManager::ResetAllDynamicSoundVolumes()
```

AST · строки 1304–1321

```
1306 Если (!IsInAudioThread())
1308   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.ResetAllDynamicSoundVolumes"), STAT_ResetAllDynamicSoundVolumes, STATGROUP_AudioThreadCommands)
1310   Объявляет — FAudioDeviceManager* AudioDeviceManager = this;
1311   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDeviceManager]() { AudioDeviceManager->ResetAllDynamicSoundVolumes(); }, GET_STATID(STAT_ResetAllDynamicSoundVolumes))
1316   Завершает вызов без значения
1319 Вызывает DynamicSoundVolumes.Reset()
1320 Вызывает DynamicSoundVolumes.Shrink()
```

<a id="sym-1317832"></a>

## FAudioDeviceManager::ResetAllDynamicSoundVolumes::__anon33c808f51602

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1312 · function

```
FAudioDeviceManager::ResetAllDynamicSoundVolumes::__anon33c808f51602()
```

Лямбда AST · строки 1312–1315

```
1311 Захват лямбды — [AudioDeviceManager]
1313 Вызывает AudioDeviceManager->ResetAllDynamicSoundVolumes()
```

<a id="sym-1317833"></a>

## FAudioDeviceManager::ResetDynamicSoundVolume

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1323 · function

```
void FAudioDeviceManager::ResetDynamicSoundVolume(ESoundType SoundType,const FName & SoundName)
```

AST · строки 1323–1340

```
1325 Если (!IsInAudioThread())
1327   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.ResetSoundCueTrimVolume"), STAT_ResetSoundCueTrimVolume, STATGROUP_AudioThreadCommands)
1329   Объявляет — FAudioDeviceManager* AudioDeviceManager = this;
1330   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDeviceManager, SoundType, SoundName]() { AudioDeviceManager->ResetDynamicSoundVolume(SoundType, SoundName); }, GET_STATID(STAT_ResetSoundCueTrimVolume))
1335   Завершает вызов без значения
1338 Объявляет — TTuple<ESoundType, FName> Key(SoundType, SoundName);
1339 Вызывает DynamicSoundVolumes.Remove(Key)
```

<a id="sym-1317834"></a>

## FAudioDeviceManager::ResetDynamicSoundVolume::__anon33c808f51702

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1331 · function

```
FAudioDeviceManager::ResetDynamicSoundVolume::__anon33c808f51702()
```

Лямбда AST · строки 1331–1334

```
1330 Захват лямбды — [AudioDeviceManager, SoundType, SoundName]
1332 Вызывает AudioDeviceManager->ResetDynamicSoundVolume(SoundType, SoundName)
```

<a id="sym-1317835"></a>

## FAudioDeviceManager::SetDynamicSoundVolume

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1342 · function

```
void FAudioDeviceManager::SetDynamicSoundVolume(ESoundType SoundType,const FName & SoundName,float Volume)
```

AST · строки 1342–1359

```
1344 Если (!IsInAudioThread())
1346   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SetDynamicSoundVolume"), STAT_SetDynamicSoundVolume, STATGROUP_AudioThreadCommands)
1348   Объявляет — FAudioDeviceManager* AudioDeviceManager = this;
1349   Вызывает FAudioThread::RunCommandOnAudioThread([AudioDeviceManager, SoundType, SoundName, Volume]() { AudioDeviceManager->SetDynamicSoundVolume(SoundType, SoundName, Volume); }, GET_STATID(STAT_SetDynamicSoundVolume))
1354   Завершает вызов без значения
1357 Объявляет — TTuple<ESoundType, FName> Key(SoundType, SoundName);
1358 Записывает в DynamicSoundVolumes.FindOrAdd(Key) значение FMath::Clamp(Volume, 0.0f, MAX_VOLUME)
1358 Операция — ;
```

<a id="sym-1317836"></a>

## FAudioDeviceManager::SetDynamicSoundVolume::__anon33c808f51802

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1350 · function

```
FAudioDeviceManager::SetDynamicSoundVolume::__anon33c808f51802()
```

Лямбда AST · строки 1350–1353

```
1349 Захват лямбды — [AudioDeviceManager, SoundType, SoundName, Volume]
1351 Вызывает AudioDeviceManager->SetDynamicSoundVolume(SoundType, SoundName, Volume)
```

<a id="sym-1317837"></a>

## FAudioDeviceManager::EnableAggregateDeviceSupport

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1361 · function

```
void FAudioDeviceManager::EnableAggregateDeviceSupport(bool bInEnableAggregateDevice)
```

Выполняет присваивание bEnableAggregateDeviceSupport из bInEnableAggregateDevice. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1361–1364

```
1363 Записывает в bEnableAggregateDeviceSupport значение bInEnableAggregateDevice
```

<a id="sym-1317838"></a>

## FAudioDeviceManager::IsAggregateDeviceSupportEnabled

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1366 · function

```
bool FAudioDeviceManager::IsAggregateDeviceSupportEnabled()
```

AST · строки 1366–1369

```
1368 Возвращает bEnableAggregateDeviceSupport
```

<a id="sym-1317839"></a>

## FAudioDeviceManager::GetDebugger

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1372 · function

```
Audio::FAudioDebugger & FAudioDeviceManager::GetDebugger()
```

Границы Ctags · строки 1372–1377

```
1374 Вызывает check(AudioDebugger.IsValid())
1376 Возвращает *AudioDebugger
```

<a id="sym-1317840"></a>

## FAudioDeviceManager::GetDebugger

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1379 · function

```
const Audio::FAudioDebugger & FAudioDeviceManager::GetDebugger() const
```

Границы Ctags · строки 1379–1384

```
1381 Вызывает check(AudioDebugger.IsValid())
1383 Возвращает *AudioDebugger
```

<a id="sym-1317841"></a>

## FAudioDeviceManager::AppWillEnterBackground

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1389 · function

```
void FAudioDeviceManager::AppWillEnterBackground()
```

AST · строки 1389–1411

```
1391 Вызывает SCOPED_ENTER_BACKGROUND_EVENT(STAT_FAudioDeviceManager_AppWillEnterBackground)
1394 Если (GCVarFlushAudioRenderCommandsOnSuspend)
1396   Если (MainAudioDeviceHandle.IsValid())
1398     Вызывает FAudioThread::RunCommandOnAudioThread([this]() { if (MainAudioDeviceHandle.IsValid()) { MainAudioDeviceHandle->FlushAudioRenderingCommands(true); } }, TStatId())
1407   Объявляет — FAudioCommandFence AudioCommandFence;
1408   Вызывает AudioCommandFence.BeginFence()
1409   Вызывает AudioCommandFence.Wait()
```

<a id="sym-1317842"></a>

## FAudioDeviceManager::AppWillEnterBackground::__anon33c808f51902

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1399 · function

```
FAudioDeviceManager::AppWillEnterBackground::__anon33c808f51902()
```

Лямбда AST · строки 1399–1404

```
1398 Захват лямбды — [this]
1400 Если (MainAudioDeviceHandle.IsValid())
1402   Вызывает MainAudioDeviceHandle->FlushAudioRenderingCommands(true)
```

<a id="sym-1317843"></a>

## FAudioDeviceHandle::FAudioDeviceHandle

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1413 · function

```
FAudioDeviceHandle::FAudioDeviceHandle()
```

AST · строки 1413–1421

```
1414 Инициализирует — : World(nullptr) , Device(nullptr) , DeviceId(INDEX_NONE)
1418 Ветка препроцессора — #if INSTRUMENT_AUDIODEVICE_HANDLES
1419   Записывает в StackWalkID значение INDEX_NONE
```

<a id="sym-1317844"></a>

## FAudioDeviceHandle::FAudioDeviceHandle

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1423 · function

```
FAudioDeviceHandle::FAudioDeviceHandle(FAudioDevice * InDevice,Audio::FDeviceId InID,UWorld * InWorld)
```

AST · строки 1423–1431

```
1424 Инициализирует — : World(InWorld) , Device(InDevice) , DeviceId(InID)
1428 Ветка препроцессора — #if INSTRUMENT_AUDIODEVICE_HANDLES
1429   Вызывает AddStackDumpToAudioDeviceContainer()
```

<a id="sym-1317845"></a>

## FAudioDeviceHandle::FAudioDeviceHandle

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1433 · function

```
FAudioDeviceHandle::FAudioDeviceHandle(const FAudioDeviceHandle & Other)
```

AST · строки 1433–1437

```
1434 Инициализирует — : FAudioDeviceHandle()
1436 Записывает в *this значение Other
```

<a id="sym-1317846"></a>

## FAudioDeviceHandle::FAudioDeviceHandle

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1439 · function

```
FAudioDeviceHandle::FAudioDeviceHandle(FAudioDeviceHandle && Other)
```

AST · строки 1439–1443

```
1440 Инициализирует — : FAudioDeviceHandle()
1442 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1317847"></a>

## FAudioDeviceHandle::AddStackDumpToAudioDeviceContainer

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1446 · function

```
void FAudioDeviceHandle::AddStackDumpToAudioDeviceContainer()
```

AST · строки 1446–1466

```
1448 Объявляет — static const int32 MaxPlatformWalkStringCount = 1024 * 4;
1450 Объявляет — ANSICHAR PlatformDump[MaxPlatformWalkStringCount];
1451 Вызывает FMemory::Memzero(PlatformDump, MaxPlatformWalkStringCount * sizeof(ANSICHAR))
1453 Вызывает FPlatformStackWalk::StackWalkAndDump(PlatformDump, MaxPlatformWalkStringCount - 1, 2)
1455 Объявляет — FString FormattedDump = "New Handle Created:\n";
1457 Объявляет — int32 DumpLength = FCStringAnsi::Strlen(PlatformDump);
1460 Вызывает ensure(DumpLength < MaxPlatformWalkStringCount - 1)
1462 Вызывает FormattedDump.AppendChars(ANSI_TO_TCHAR(PlatformDump), DumpLength)
1463 Обновляет FormattedDump операцией += с TEXT("\n")
1464 Записывает в StackWalkID значение FAudioDeviceManager::Get()->CreateUniqueStackWalkID()
1465 Вызывает FAudioDeviceManager::Get()->AddStackWalkForContainer(DeviceId, StackWalkID, MoveTemp(FormattedDump))
```

<a id="sym-1317848"></a>

## FAudioDeviceHandle::~FAudioDeviceHandle

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1469 · function

```
FAudioDeviceHandle::~FAudioDeviceHandle()
```

AST · строки 1469–1484

```
1471 Если (IsValid())
1473   Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
1474   Если (ensure(AudioDeviceManager))
1476     Вызывает AudioDeviceManager->DecrementDevice(DeviceId, World.Get())
1478     Ветка препроцессора — #if INSTRUMENT_AUDIODEVICE_HANDLES
1479       Вызывает check(StackWalkID != INDEX_NONE)
1480       Вызывает AudioDeviceManager->RemoveStackWalkForContainer(DeviceId, StackWalkID)
```

<a id="sym-1317849"></a>

## FAudioDeviceHandle::GetAudioDevice

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1486 · function

```
FAudioDevice * FAudioDeviceHandle::GetAudioDevice() const
```

AST · строки 1486–1489

```
1488 Возвращает Device
```

<a id="sym-1317850"></a>

## FAudioDeviceHandle::GetWorld

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1491 · function

```
TWeakObjectPtr<UWorld> FAudioDeviceHandle::GetWorld() const
```

AST · строки 1491–1494

```
1493 Возвращает World
```

<a id="sym-1317851"></a>

## FAudioDeviceHandle::GetDeviceID

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1496 · function

```
Audio::FDeviceId FAudioDeviceHandle::GetDeviceID() const
```

AST · строки 1496–1499

```
1498 Возвращает DeviceId
```

<a id="sym-1317852"></a>

## FAudioDeviceHandle::IsValid

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1501 · function

```
bool FAudioDeviceHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Device и правого операнда nullptr.

AST · строки 1501–1504

```
1503 Возвращает Device != nullptr
```

<a id="sym-1317853"></a>

## FAudioDeviceHandle::Reset

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1506 · function

```
void FAudioDeviceHandle::Reset()
```

AST · строки 1506–1509

```
1508 Записывает в *this значение FAudioDeviceHandle()
```

<a id="sym-1317854"></a>

## FAudioDeviceHandle::operator =

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1511 · function

```
FAudioDeviceHandle & FAudioDeviceHandle::operator =(const FAudioDeviceHandle & Other)
```

Границы Ctags · строки 1511–1548

```
1513 Объявляет — const bool bWasValid = IsValid();
1514 Объявляет — const Audio::FDeviceId OldDeviceId = DeviceId;
1515 Объявляет — UWorld* OldWorld = World.Get();
1517 Ветка препроцессора — #if INSTRUMENT_AUDIODEVICE_HANDLES
1518   Объявляет — const uint32 OldStackWalkID = StackWalkID;
1521 Записывает в Device значение Other.Device
1522 Записывает в DeviceId значение Other.DeviceId
1523 Записывает в World значение Other.World
1525 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
1527   Если (IsValid())
1529     Вызывает AudioDeviceManager->IncrementDevice(DeviceId)
1531     Ветка препроцессора — #if INSTRUMENT_AUDIODEVICE_HANDLES
1532       Вызывает AddStackDumpToAudioDeviceContainer()
1536   Если (bWasValid)
1538     Вызывает AudioDeviceManager->DecrementDevice(OldDeviceId, OldWorld)
1540     Ветка препроцессора — #if INSTRUMENT_AUDIODEVICE_HANDLES
1541       Вызывает check(OldStackWalkID != INDEX_NONE)
1542       Вызывает AudioDeviceManager->RemoveStackWalkForContainer(OldDeviceId, OldStackWalkID)
1547 Возвращает *this
```

<a id="sym-1317855"></a>

## FAudioDeviceHandle::operator =

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1550 · function

```
FAudioDeviceHandle & FAudioDeviceHandle::operator =(FAudioDeviceHandle && Other)
```

Границы Ctags · строки 1550–1599

```
1552 Ветка препроцессора — #if INSTRUMENT_AUDIODEVICE_HANDLES
1553   Объявляет — const uint32 OldStackWalkID = StackWalkID;
1556 Объявляет — const bool bWasValid = IsValid();
1557 Объявляет — const Audio::FDeviceId OldDeviceId = DeviceId;
1558 Объявляет — UWorld* OldWorld = World.Get();
1560 Записывает в Device значение Other.Device
1561 Записывает в DeviceId значение Other.DeviceId
1562 Записывает в World значение Other.World
1564 Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
1565 Если (AudioDeviceManager && IsValid())
1567   Ветка препроцессора — #if INSTRUMENT_AUDIODEVICE_HANDLES
1568     Вызывает AddStackDumpToAudioDeviceContainer()
1572 Если (AudioDeviceManager && bWasValid)
1574   Ветка препроцессора — #if INSTRUMENT_AUDIODEVICE_HANDLES
1575     Вызывает check(OldStackWalkID != INDEX_NONE)
1576     Вызывает AudioDeviceManager->RemoveStackWalkForContainer(OldDeviceId, OldStackWalkID)
1579   Вызывает AudioDeviceManager->DecrementDevice(OldDeviceId, OldWorld)
1582 Если (AudioDeviceManager && Other.IsValid())
1584   Ветка препроцессора — #if INSTRUMENT_AUDIODEVICE_HANDLES
1585     Вызывает check(Other.StackWalkID != INDEX_NONE)
1586     Вызывает AudioDeviceManager->RemoveStackWalkForContainer(Other.DeviceId, Other.StackWalkID)
1590 Записывает в Other.Device значение nullptr
1591 Записывает в Other.DeviceId значение INDEX_NONE
1592 Вызывает Other.World.Reset()
1594 Ветка препроцессора — #if INSTRUMENT_AUDIODEVICE_HANDLES
1595   Записывает в Other.StackWalkID значение INDEX_NONE
1598 Возвращает *this
```

<a id="sym-1317856"></a>

## FAudioDeviceManager::FAudioDeviceContainer::FAudioDeviceContainer

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1601 · function

```
FAudioDeviceManager::FAudioDeviceContainer::FAudioDeviceContainer(const FAudioDeviceParams & InParams,Audio::FDeviceId InDeviceID,FAudioDeviceManager * DeviceManager)
```

Границы Ctags · строки 1601–1648

```
1608 Если (bIsNonRealtime)
1610   Объявляет — IAudioDeviceModule* NonRealtimeModule = FModuleManager::LoadModulePtr<IAudioDeviceModule>(TEXT("NonRealtimeAudioRenderer"));
1611   Вызывает check(NonRealtimeModule)
1612   Записывает в Device значение NonRealtimeModule->CreateAudioDevice()
1614 Иначе
1614   Если (SpecifiedModule != nullptr)
1616     Записывает в Device значение SpecifiedModule->CreateAudioDevice()
1618   Иначе
1620     Вызывает check(DeviceManager->AudioDeviceModule)
1621     Записывает в Device значение DeviceManager->AudioDeviceModule->CreateAudioDevice()
1623     Если (!Device)
1625       Записывает в Device значение new Audio::FMixerDevice(DeviceManager->AudioDeviceModule->CreateAudioMixerPlatformInterface())
1629 Вызывает check(Device)
1634 Объявляет — const int32 HighestMaxChannels = GetDefault<UAudioSettings>()->GetHighestMaxChannels();
1635 Если (Device->Init(InDeviceID, HighestMaxChannels, InParams.BufferSizeOverride, InParams.NumBuffersOverride))
1637   Объявляет — const FAudioQualitySettings& QualitySettings = Device->GetQualityLevelSettings();
1638   Вызывает Device->SetMaxChannels(QualitySettings.MaxChannels)
1639   Вызывает Device->FadeIn()
1641 Иначе
1643   Вызывает UE_LOGF(LogAudio, Warning, "FAudioDevice::Init Failed!")
1644   Вызывает Device->Teardown()
1645   Операция — delete Device
1646   Записывает в Device значение nullptr
```

<a id="sym-1317857"></a>

## FAudioDeviceManager::FAudioDeviceContainer::FAudioDeviceContainer

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1650 · function

```
FAudioDeviceManager::FAudioDeviceContainer::FAudioDeviceContainer()
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1650–1653

```
1652 Вызывает checkNoEntry()
```

<a id="sym-1317858"></a>

## FAudioDeviceManager::FAudioDeviceContainer::FAudioDeviceContainer

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1655 · function

```
FAudioDeviceManager::FAudioDeviceContainer::FAudioDeviceContainer(FAudioDeviceContainer && Other)
```

Границы Ctags · строки 1655–1677

```
1657 Записывает в Device значение Other.Device
1658 Записывает в Other.Device значение nullptr
1660 Записывает в NumberOfHandlesToThisDevice значение Other.NumberOfHandlesToThisDevice
1661 Записывает в Other.NumberOfHandlesToThisDevice значение 0
1663 Записывает в WorldsUsingThisDevice значение MoveTemp(Other.WorldsUsingThisDevice)
1665 Записывает в Scope значение Other.Scope
1666 Записывает в Other.Scope значение EAudioDeviceScope::Default
1668 Записывает в bIsNonRealtime значение Other.bIsNonRealtime
1669 Записывает в Other.bIsNonRealtime значение false
1671 Записывает в SpecifiedModule значение Other.SpecifiedModule
1672 Записывает в Other.SpecifiedModule значение nullptr
1674 Ветка препроцессора — #if INSTRUMENT_AUDIODEVICE_HANDLES
1675   Записывает в HandleCreationStackWalks значение MoveTemp(Other.HandleCreationStackWalks)
```

<a id="sym-1317859"></a>

## FAudioDeviceManager::FAudioDeviceContainer::~FAudioDeviceContainer

Source/Runtime/Engine/Private/AudioDeviceManager.cpp, строка 1679 · function

```
FAudioDeviceManager::FAudioDeviceContainer::~FAudioDeviceContainer()
```

Границы Ctags · строки 1679–1705

```
1682 Если (NumberOfHandlesToThisDevice != 0)
1684   Вызывает UE_LOGF(LogAudio, Display, "Shutting down audio device while %d references to it are still alive. For more information, compile with INSTRUMENT_AUDIODEVICE_HANDLES.", NumberOfHandlesToThisDevice)
1686   Ветка препроцессора — #if INSTRUMENT_AUDIODEVICE_HANDLES
1687     Объявляет — FString ActiveDeviceHandles;
1688     Перебор — for (auto& StackWalkString : HandleCreationStackWalks)
1690       Обновляет ActiveDeviceHandles операцией += с StackWalkString.Value
1691       Обновляет ActiveDeviceHandles операцией += с TEXT("\n\n")
1694     Вызывает UE_LOGF(LogAudio, Warning, "List Of Active Handles: \n%ls", *ActiveDeviceHandles)
1698 Если (Device)
1700   Вызывает Device->FadeOut()
1701   Вызывает Device->Teardown()
1702   Операция — delete Device
1703   Записывает в Device значение nullptr
```

<a id="sym-1317860"></a>

## FDynamicParameter::FDynamicParameter

Source/Runtime/Engine/Private/AudioDynamicParameter.cpp, строка 4 · function

```
FDynamicParameter::FDynamicParameter(float Value)
```

AST · строки 4–12

```
5 Инициализирует — : CurrValue(Value) , StartValue(Value) , DeltaValue(0.0f) , CurrTimeSec(0.0f) , DurationSec(0.0f) , LastTime(0.0f) , TargetValue(Value)
12 Пустое тело функции.
```

<a id="sym-1317861"></a>

## FDynamicParameter::Set

Source/Runtime/Engine/Private/AudioDynamicParameter.cpp, строка 14 · function

```
void FDynamicParameter::Set(float Value,float InDuration)
```

AST · строки 14–34

```
16 Если (TargetValue != Value || DurationSec != InDuration)
18   Записывает в TargetValue значение Value
19   Если (InDuration > 0.0f)
21     Записывает в DeltaValue значение Value - CurrValue
22     Записывает в StartValue значение CurrValue
23     Записывает в DurationSec значение InDuration
24     Записывает в CurrTimeSec значение 0.0f
26   Иначе
28     Записывает в StartValue значение Value
29     Записывает в DeltaValue значение 0.0f
30     Записывает в DurationSec значение 0.0f
31     Записывает в CurrValue значение Value
```

<a id="sym-1317862"></a>

## FDynamicParameter::Update

Source/Runtime/Engine/Private/AudioDynamicParameter.cpp, строка 36 · function

```
void FDynamicParameter::Update(float DeltaTime)
```

AST · строки 36–52

```
38 Если (DurationSec > 0.0f)
40   Объявляет — float TimeFraction = CurrTimeSec / DurationSec;
41   Если (TimeFraction < 1.0f)
43     Записывает в CurrValue значение DeltaValue * TimeFraction + StartValue
45   Иначе
47     Записывает в CurrValue значение StartValue + DeltaValue
48     Записывает в DurationSec значение 0.0f
50   Обновляет CurrTimeSec операцией += с DeltaTime
```

<a id="sym-1317863"></a>

## FAudioReverbEffect::FAudioReverbEffect

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 20 · function

```
FAudioReverbEffect::FAudioReverbEffect()
```

AST · строки 20–40

```
22 Записывает в Time значение 0.0
23 Записывает в Volume значение 0.0f
25 Записывает в Density значение 1.0f
26 Записывает в Diffusion значение 1.0f
27 Записывает в Gain значение 0.32f
28 Записывает в GainHF значение 0.89f
29 Записывает в DecayTime значение 1.49f
30 Записывает в DecayHFRatio значение 0.83f
31 Записывает в ReflectionsGain значение 0.05f
32 Записывает в ReflectionsDelay значение 0.007f
33 Записывает в LateGain значение 1.26f
34 Записывает в LateDelay значение 0.011f
35 Записывает в AirAbsorptionGainHF значение 0.994f
36 Записывает в RoomRolloffFactor значение 0.0f
38 Записывает в bBypassEarlyReflections значение true
39 Записывает в bBypassLateReflections значение false
```

<a id="sym-1317864"></a>

## FAudioReverbEffect::FAudioReverbEffect

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 45 · function

```
FAudioReverbEffect::FAudioReverbEffect(float InRoom,float InRoomHF,float InRoomRolloffFactor,float InDecayTime,float InDecayHFRatio,float InReflections,float InReflectionsDelay,float InReverb,float InReverbDelay,float InDiffusion,float InDensity,float InAirAbsorption,bool bInBypassEarlyReflections,bool bInBypassLateReflections)
```

AST · строки 45–80

```
62 Записывает в Time значение 0.0
63 Записывает в Volume значение 0.0f
65 Записывает в Density значение InDensity
66 Записывает в Diffusion значение InDiffusion
67 Записывает в Gain значение InRoom
68 Записывает в GainHF значение InRoomHF
69 Записывает в DecayTime значение InDecayTime
70 Записывает в DecayHFRatio значение InDecayHFRatio
71 Записывает в ReflectionsGain значение InReflections
72 Записывает в ReflectionsDelay значение InReflectionsDelay
73 Записывает в LateGain значение InReverb
74 Записывает в LateDelay значение InReverbDelay
75 Записывает в RoomRolloffFactor значение InRoomRolloffFactor
76 Записывает в AirAbsorptionGainHF значение InAirAbsorption
78 Записывает в bBypassEarlyReflections значение bInBypassEarlyReflections
79 Записывает в bBypassLateReflections значение bInBypassLateReflections
```

<a id="sym-1317865"></a>

## FAudioReverbEffect::operator =

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 82 · function

```
FAudioReverbEffect & FAudioReverbEffect::operator =(class UReverbEffect * InReverbEffect)
```

Границы Ctags · строки 82–103

```
84 Если ( InReverbEffect )
86   Записывает в Density значение InReverbEffect->Density
87   Записывает в Diffusion значение InReverbEffect->Diffusion
88   Записывает в Gain значение InReverbEffect->Gain
89   Записывает в GainHF значение InReverbEffect->GainHF
90   Записывает в DecayTime значение InReverbEffect->DecayTime
91   Записывает в DecayHFRatio значение InReverbEffect->DecayHFRatio
92   Записывает в ReflectionsGain значение InReverbEffect->ReflectionsGain
93   Записывает в ReflectionsDelay значение InReverbEffect->ReflectionsDelay
94   Записывает в LateGain значение InReverbEffect->LateGain
95   Записывает в LateDelay значение InReverbEffect->LateDelay
96   Записывает в AirAbsorptionGainHF значение InReverbEffect->AirAbsorptionGainHF
98   Записывает в bBypassEarlyReflections значение InReverbEffect->bBypassEarlyReflections
99   Записывает в bBypassLateReflections значение InReverbEffect->bBypassLateReflections
102 Возвращает *this
```

<a id="sym-1317866"></a>

## FAudioReverbEffect::PrintSettings

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 105 · function

```
void FAudioReverbEffect::PrintSettings() const
```

AST · строки 105–144

```
107 Ветка препроцессора — #if ENABLE_REVERB_SETTINGS_PRINTING
108   Объявляет — const char* FmtText = "\nVolume: %.4f\n" "Density: %.4f\n" "Diffusion: %.4f\n" "Gain: %.4f\n" "GainHF: %.4f\n" "DecayTime: %.4f\n" "DecayHFRatio: %.4f\n" "ReflectionsGain: %.4f\n" "ReflectionsDelay: %.4f\n" "LateGain: %.4f\n" "LateDelay: %.4f\n" "AirAbsorptionGainHF: %.4f\n" "RoomRolloffFactor: %.4f\n";
123   Объявляет — FString FmtString(FmtText);
125   Объявляет — FString Params = FString::Printf( *FmtString, Settings.Volume, Settings.Density, Settings.Diffusion, Settings.Gain, Settings.GainHF, Settings.DecayTime, Settings.DecayHFRatio, Settings.ReflectionsGain, Settings.ReflectionsDelay, Settings.LateGain, Settings.LateDelay, Settings.AirAbsorptionGainHF, Settings.RoomRolloffFactor );
142   Вызывает UE_LOGF(LogTemp, Log, "%ls", *Params)
```

<a id="sym-1317867"></a>

## FAudioReverbEffect::Interpolate

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 149 · function

```
bool FAudioReverbEffect::Interpolate(const FAudioEffectParameters & InStart,const FAudioEffectParameters & InEnd)
```

AST · строки 149–212

```
151 Объявляет — const FAudioReverbEffect& Start = static_cast<const FAudioReverbEffect&>(InStart);
152 Объявляет — const FAudioReverbEffect& End = static_cast<const FAudioReverbEffect&>(InEnd);
154 Объявляет — float InterpValue = 1.0f;
155 Если (End.Time - Start.Time > 0.0)
157   Записывает в InterpValue значение (float)((FApp::GetCurrentTime() - Start.Time) / (End.Time - Start.Time))
160 Если (InterpValue >= 1.0f)
162   Записывает в *this значение End
163   Возвращает true
166 Если (InterpValue <= 0.0f)
168   Записывает в *this значение Start
169   Возвращает false
172 Объявляет — float InvInterpValue = 1.0f - InterpValue;
173 Записывает в Time значение FApp::GetCurrentTime()
175 Объявляет — auto InterpolateWithBypass = [&](bool bInStartBypass, float InStartValue, bool bInEndBypass, float InEndValue, float InBypassValue) { if (bInStartBypass) { InStartValue = InBypassValue; } if (bInEndBypass) { InEndValue = InBypassValue; } return (InStartValue * InvInterpValue) + (InEndValue * InterpValue); };
189 Записывает в Volume значение (Start.Volume * InvInterpValue) + (End.Volume * InterpValue)
192 Записывает в GainHF значение InterpolateWithBypass(Start.bBypassEarlyReflections, Start.GainHF, End.bBypassEarlyReflections, End.GainHF, 0.f)
193 Записывает в ReflectionsGain значение InterpolateWithBypass(Start.bBypassEarlyReflections, Start.ReflectionsGain, End.bBypassEarlyReflections, End.ReflectionsGain, 0.f)
194 Записывает в ReflectionsDelay значение InterpolateWithBypass(Start.bBypassEarlyReflections, Start.ReflectionsDelay, End.bBypassEarlyReflections, End.ReflectionsDelay, 0.f)
197 Записывает в Density значение InterpolateWithBypass(Start.bBypassLateReflections, Start.Density, End.bBypassLateReflections, End.Density, 0.f)
198 Записывает в Diffusion значение InterpolateWithBypass(Start.bBypassLateReflections, Start.Diffusion, End.bBypassLateReflections, End.Diffusion, 0.f)
199 Записывает в Gain значение InterpolateWithBypass(Start.bBypassLateReflections, Start.Gain, End.bBypassLateReflections, End.Gain, 0.f)
200 Записывает в DecayTime значение InterpolateWithBypass(Start.bBypassLateReflections, Start.DecayTime, End.bBypassLateReflections, End.DecayTime, 0.f)
201 Записывает в DecayHFRatio значение InterpolateWithBypass(Start.bBypassLateReflections, Start.DecayHFRatio, End.bBypassLateReflections, End.DecayHFRatio, 0.f)
202 Записывает в LateGain значение InterpolateWithBypass(Start.bBypassLateReflections, Start.LateGain, End.bBypassLateReflections, End.LateGain, 0.f)
203 Записывает в LateDelay значение InterpolateWithBypass(Start.bBypassLateReflections, Start.LateDelay, End.bBypassLateReflections, End.LateDelay, 0.f)
204 Записывает в AirAbsorptionGainHF значение InterpolateWithBypass(Start.bBypassLateReflections, Start.AirAbsorptionGainHF, End.bBypassLateReflections, End.AirAbsorptionGainHF, 0.f)
205 Записывает в RoomRolloffFactor значение InterpolateWithBypass(Start.bBypassLateReflections, Start.RoomRolloffFactor, End.bBypassLateReflections, End.RoomRolloffFactor, 0.f)
208 Записывает в bBypassEarlyReflections значение Start.bBypassEarlyReflections && End.bBypassEarlyReflections
209 Записывает в bBypassLateReflections значение Start.bBypassLateReflections && End.bBypassLateReflections
211 Возвращает false
```

<a id="sym-1317868"></a>

## FAudioReverbEffect::Interpolate::__anon9adcc9570102

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 176 · function

```
FAudioReverbEffect::Interpolate::__anon9adcc9570102(bool bInStartBypass, float InStartValue, bool bInEndBypass, float InEndValue, float InBypassValue)
```

Лямбда AST · строки 176–187

```
175 Захват лямбды — [&]
177 Если (bInStartBypass)
179   Записывает в InStartValue значение InBypassValue
181 Если (bInEndBypass)
183   Записывает в InEndValue значение InBypassValue
186 Возвращает (InStartValue * InvInterpValue) + (InEndValue * InterpValue)
```

<a id="sym-1317869"></a>

## FAudioEQEffect::ClampValues

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 217 · function

```
void FAudioEQEffect::ClampValues(void)
```

AST · строки 217–234

```
219 Записывает в FrequencyCenter0 значение FMath::Clamp(FrequencyCenter0, MIN_FILTER_FREQUENCY, MAX_FILTER_FREQUENCY)
220 Записывает в FrequencyCenter1 значение FMath::Clamp(FrequencyCenter1, MIN_FILTER_FREQUENCY, MAX_FILTER_FREQUENCY)
221 Записывает в FrequencyCenter2 значение FMath::Clamp(FrequencyCenter2, MIN_FILTER_FREQUENCY, MAX_FILTER_FREQUENCY)
222 Записывает в FrequencyCenter3 значение FMath::Clamp(FrequencyCenter3, MIN_FILTER_FREQUENCY, MAX_FILTER_FREQUENCY)
224 Записывает в Gain0 значение FMath::Clamp(Gain0, 0.0f, MAX_FILTER_GAIN)
225 Записывает в Gain1 значение FMath::Clamp(Gain1, 0.0f, MAX_FILTER_GAIN)
226 Записывает в Gain2 значение FMath::Clamp(Gain2, 0.0f, MAX_FILTER_GAIN)
227 Записывает в Gain3 значение FMath::Clamp(Gain3, 0.0f, MAX_FILTER_GAIN)
229 Записывает в Bandwidth0 значение FMath::Clamp(Bandwidth0, MIN_FILTER_BANDWIDTH, MAX_FILTER_BANDWIDTH)
230 Записывает в Bandwidth1 значение FMath::Clamp(Bandwidth1, MIN_FILTER_BANDWIDTH, MAX_FILTER_BANDWIDTH)
231 Записывает в Bandwidth2 значение FMath::Clamp(Bandwidth2, MIN_FILTER_BANDWIDTH, MAX_FILTER_BANDWIDTH)
232 Записывает в Bandwidth3 значение FMath::Clamp(Bandwidth3, MIN_FILTER_BANDWIDTH, MAX_FILTER_BANDWIDTH)
```

<a id="sym-1317870"></a>

## FAudioEQEffect::PrintSettings

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 238 · function

```
void FAudioEQEffect::PrintSettings() const
```

AST · строки 238–275

```
240 Ветка препроцессора — #if ENABLE_EQ_SETTINGS_PRINTING
241   Объявляет — const char* FmtText = "\nFrequencyCenter0: %.4f\n" "Gain0: %.4f\n" "Bandwidth0: %.4f\n" "FrequencyCenter1: %.4f\n" "Gain1: %.4f\n" "Bandwidth1: %.4f\n" "FrequencyCenter2: %.4f\n" "Gain2: %.4f\n" "Bandwidth2: %.4f\n" "FrequencyCenter3: %.4f\n" "Gain3: %.4f\n" "Bandwidth3: %.4f\n";
255   Объявляет — FString FmtString(FmtText);
257   Объявляет — FString Params = FString::Printf( *FmtString, Settings.FrequencyCenter0, Settings.Gain0, Settings.Bandwidth0, Settings.FrequencyCenter1, Settings.Gain1, Settings.Bandwidth1, Settings.FrequencyCenter2, Settings.Gain2, Settings.Bandwidth2, Settings.FrequencyCenter3, Settings.Gain3, Settings.Bandwidth3 );
273   Вызывает UE_LOGF(LogTemp, Log, "%ls", *Params)
```

<a id="sym-1317871"></a>

## FAudioEQEffect::Interpolate

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 280 · function

```
bool FAudioEQEffect::Interpolate(const FAudioEffectParameters & InStart,const FAudioEffectParameters & InEnd)
```

AST · строки 280–321

```
282 Объявляет — const FAudioEQEffect& Start = static_cast<const FAudioEQEffect&>(InStart);
283 Объявляет — const FAudioEQEffect& End = static_cast<const FAudioEQEffect&>(InEnd);
285 Объявляет — float InterpValue = 1.0f;
286 Если (End.RootTime - Start.RootTime > 0.0)
288   Записывает в InterpValue значение (float)((FApp::GetCurrentTime() - Start.RootTime) / (End.RootTime - Start.RootTime))
291 Если (InterpValue >= 1.0f)
293   Записывает в *this значение End
294   Возвращает true
297 Если (InterpValue <= 0.0f)
299   Записывает в *this значение Start
300   Возвращает false
303 Записывает в RootTime значение FApp::GetCurrentTime()
305 Записывает в FrequencyCenter0 значение FMath::Lerp(Start.FrequencyCenter0, End.FrequencyCenter0, InterpValue)
306 Записывает в FrequencyCenter1 значение FMath::Lerp(Start.FrequencyCenter1, End.FrequencyCenter1, InterpValue)
307 Записывает в FrequencyCenter2 значение FMath::Lerp(Start.FrequencyCenter2, End.FrequencyCenter2, InterpValue)
308 Записывает в FrequencyCenter3 значение FMath::Lerp(Start.FrequencyCenter3, End.FrequencyCenter3, InterpValue)
310 Записывает в Gain0 значение FMath::Lerp(Start.Gain0, End.Gain0, InterpValue)
311 Записывает в Gain1 значение FMath::Lerp(Start.Gain1, End.Gain1, InterpValue)
312 Записывает в Gain2 значение FMath::Lerp(Start.Gain2, End.Gain2, InterpValue)
313 Записывает в Gain3 значение FMath::Lerp(Start.Gain3, End.Gain3, InterpValue)
315 Записывает в Bandwidth0 значение FMath::Lerp(Start.Bandwidth0, End.Bandwidth0, InterpValue)
316 Записывает в Bandwidth1 значение FMath::Lerp(Start.Bandwidth1, End.Bandwidth1, InterpValue)
317 Записывает в Bandwidth2 значение FMath::Lerp(Start.Bandwidth2, End.Bandwidth2, InterpValue)
318 Записывает в Bandwidth3 значение FMath::Lerp(Start.Bandwidth3, End.Bandwidth3, InterpValue)
320 Возвращает false
```

<a id="sym-1317872"></a>

## FAudioEffectsManager::VolumeToDeciBels

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 326 · function

```
int64 FAudioEffectsManager::VolumeToDeciBels(float Volume)
```

AST · строки 326–336

```
328 Объявляет — int64 DeciBels = -100;
330 Если ( Volume > 0.0f )
332   Записывает в DeciBels значение FMath::Clamp<int64>( ( int64 )( 20.0f * log10f( Volume ) ), -100, 0 )
335 Возвращает ( DeciBels )
```

<a id="sym-1317873"></a>

## FAudioEffectsManager::VolumeToMilliBels

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 342 · function

```
int64 FAudioEffectsManager::VolumeToMilliBels(float Volume,int32 MaxMilliBels)
```

AST · строки 342–352

```
344 Объявляет — int64 MilliBels = -10000;
346 Если ( Volume > 0.0f )
348   Записывает в MilliBels значение FMath::Clamp<int64>( ( int64)( 2000.0f * log10f( Volume ) ), -10000, MaxMilliBels )
351 Возвращает ( MilliBels )
```

<a id="sym-1317874"></a>

## FAudioEffectsManager::FAudioEffectsManager

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 357 · function

```
FAudioEffectsManager::FAudioEffectsManager(FAudioDevice * InDevice)
```

AST · строки 357–368

```
358 Инициализирует — : AudioDevice(InDevice) , bEffectsInitialised(false) , CurrentReverbAsset(nullptr) , CurrentEQMix(nullptr) , bReverbActive(false) , bEQActive(false) , bReverbChanged(false) , bEQChanged(false)
367 Вызывает InitAudioEffects()
```

<a id="sym-1317875"></a>

## FAudioEffectsManager::ResetInterpolation

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 370 · function

```
void FAudioEffectsManager::ResetInterpolation()
```

Передаёт управление InitAudioEffects без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает InitAudioEffects()
```

<a id="sym-1317876"></a>

## FAudioEffectsManager::InitAudioEffects

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 378 · function

```
void FAudioEffectsManager::InitAudioEffects(void)
```

AST · строки 378–383

```
380 Вызывает FMemory::Memzero(&PrevReverbEffect, sizeof(PrevReverbEffect))
382 Вызывает ClearMixSettings()
```

<a id="sym-1317877"></a>

## FAudioEffectsManager::AddReferencedObjects

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 385 · function

```
void FAudioEffectsManager::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами CurrentReverbAsset. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает Collector.AddReferencedObject(CurrentReverbAsset)
```

<a id="sym-1317878"></a>

## FAudioEffectsManager::SetReverbSettings

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 396 · function

```
void FAudioEffectsManager::SetReverbSettings(const FReverbSettings & ReverbSettings,bool bForce)
```

AST · строки 396–442

```
399 Объявляет — const bool bSetNewReverb = (ReverbSettings.bApplyReverb != CurrentReverbSettings.bApplyReverb) || (ReverbSettings.ReverbEffect != CurrentReverbAsset) || bForce || !FMath::IsNearlyEqual(ReverbSettings.Volume, CurrentReverbSettings.Volume);
404 Если (bSetNewReverb)
406   Объявляет — FString CurrentReverbName = CurrentReverbAsset ? CurrentReverbAsset->GetName() : TEXT("None");
407   Объявляет — FString NextReverbName = ReverbSettings.ReverbEffect ? ReverbSettings.ReverbEffect->GetName() : TEXT("None");
408   Вызывает UE_LOGF(LogAudio, Log, "FAudioDevice::SetReverbSettings(): Old - %ls  New - %ls:%f (%f)", *CurrentReverbName, *NextReverbName, ReverbSettings.Volume, ReverbSettings.FadeTime )
411   Если ( ReverbSettings.Volume > 1.0f )
413     Вызывает UE_LOGF(LogAudio, Warning, "FAudioDevice::SetReverbSettings(): Illegal volume %g (should be 0.0f <= Volume <= 1.0f)", ReverbSettings.Volume )
416   Записывает в CurrentReverbSettings значение ReverbSettings
418   Записывает в SourceReverbEffect значение CurrentReverbEffect
419   Записывает в SourceReverbEffect.Time значение FApp::GetCurrentTime()
421   Записывает в DestinationReverbEffect значение ReverbSettings.ReverbEffect
422   Записывает в bReverbChanged значение true
424   Если (bForce)
426     Записывает в DestinationReverbEffect.Time значение FApp::GetCurrentTime()
428   Иначе
430     Записывает в DestinationReverbEffect.Time значение FApp::GetCurrentTime() + ReverbSettings.FadeTime
433   Записывает в DestinationReverbEffect.Volume значение ReverbSettings.Volume
435   Если ((nullptr == ReverbSettings.ReverbEffect) || !ReverbSettings.bApplyReverb)
437     Записывает в DestinationReverbEffect.Volume значение 0.0f
440   Записывает в CurrentReverbAsset значение ReverbSettings.ReverbEffect
```

<a id="sym-1317879"></a>

## FAudioEffectsManager::SetMixSettings

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 448 · function

```
void FAudioEffectsManager::SetMixSettings(USoundMix * NewMix,bool bIgnorePriority,bool bForce)
```

AST · строки 448–478

```
450 Если (NewMix && (NewMix != CurrentEQMix || bForce))
453   Если (CurrentEQMix == NULL || bIgnorePriority || NewMix->EQPriority > CurrentEQMix->EQPriority)
455     Вызывает UE_LOGF(LogAudio, Log, "FAudioEffectsManager::SetMixSettings(): %ls", *NewMix->GetName() )
457     Записывает в SourceEQEffect значение CurrentEQEffect
458     Записывает в SourceEQEffect.RootTime значение FApp::GetCurrentTime()
460     Если ( NewMix->bApplyEQ )
462       Записывает в DestinationEQEffect значение NewMix->EQSettings
464     Иначе
467       Записывает в DestinationEQEffect значение FAudioEQEffect()
470     Записывает в DestinationEQEffect.RootTime значение FApp::GetCurrentTime() + NewMix->FadeInTime
471     Вызывает DestinationEQEffect.ClampValues()
473     Записывает в bEQChanged значение true
475     Записывает в CurrentEQMix значение NewMix
```

<a id="sym-1317880"></a>

## FAudioEffectsManager::ClearMixSettings

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 483 · function

```
void FAudioEffectsManager::ClearMixSettings()
```

AST · строки 483–499

```
485 Если (CurrentEQMix)
487   Вызывает UE_LOGF(LogAudio, Log, "FAudioEffectsManager::ClearMixSettings(): %ls", *CurrentEQMix->GetName() )
489   Записывает в SourceEQEffect значение CurrentEQEffect
490   Объявляет — double CurrentTime = FApp::GetCurrentTime();
491   Записывает в SourceEQEffect.RootTime значение CurrentTime
494   Записывает в DestinationEQEffect значение FAudioEQEffect()
495   Записывает в DestinationEQEffect.RootTime значение CurrentTime + CurrentEQMix->FadeOutTime
497   Записывает в CurrentEQMix значение NULL
```

<a id="sym-1317881"></a>

## operator ==

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 502 · function

```
bool operator ==(const FAudioReverbEffect & EffectA,const FAudioReverbEffect & EffectB)
```

AST · строки 502–521

```
504 Объявляет — bool bIsEqual = true;
506 Записывает в bIsEqual значение bIsEqual && FMath::IsNearlyEqual(EffectA.Volume, EffectB.Volume, UE_KINDA_SMALL_NUMBER)
507 Записывает в bIsEqual значение bIsEqual && FMath::IsNearlyEqual(EffectA.Density, EffectB.Density, UE_KINDA_SMALL_NUMBER)
508 Записывает в bIsEqual значение bIsEqual && FMath::IsNearlyEqual(EffectA.Diffusion, EffectB.Diffusion, UE_KINDA_SMALL_NUMBER)
509 Записывает в bIsEqual значение bIsEqual && FMath::IsNearlyEqual(EffectA.Gain, EffectB.Gain, UE_KINDA_SMALL_NUMBER)
510 Записывает в bIsEqual значение bIsEqual && FMath::IsNearlyEqual(EffectA.GainHF, EffectB.GainHF, UE_KINDA_SMALL_NUMBER)
511 Записывает в bIsEqual значение bIsEqual && FMath::IsNearlyEqual(EffectA.DecayTime, EffectB.DecayTime, UE_KINDA_SMALL_NUMBER)
512 Записывает в bIsEqual значение bIsEqual && FMath::IsNearlyEqual(EffectA.DecayHFRatio, EffectB.DecayHFRatio, UE_KINDA_SMALL_NUMBER)
513 Записывает в bIsEqual значение bIsEqual && FMath::IsNearlyEqual(EffectA.ReflectionsGain, EffectB.ReflectionsGain, UE_KINDA_SMALL_NUMBER)
514 Записывает в bIsEqual значение bIsEqual && FMath::IsNearlyEqual(EffectA.ReflectionsDelay, EffectB.ReflectionsDelay, UE_KINDA_SMALL_NUMBER)
515 Записывает в bIsEqual значение bIsEqual && FMath::IsNearlyEqual(EffectA.LateGain, EffectB.LateGain, UE_KINDA_SMALL_NUMBER)
516 Записывает в bIsEqual значение bIsEqual && FMath::IsNearlyEqual(EffectA.LateDelay, EffectB.LateDelay, UE_KINDA_SMALL_NUMBER)
517 Записывает в bIsEqual значение bIsEqual && FMath::IsNearlyEqual(EffectA.AirAbsorptionGainHF, EffectB.AirAbsorptionGainHF, UE_KINDA_SMALL_NUMBER)
518 Записывает в bIsEqual значение bIsEqual && FMath::IsNearlyEqual(EffectA.RoomRolloffFactor, EffectB.RoomRolloffFactor, UE_KINDA_SMALL_NUMBER)
520 Возвращает bIsEqual
```

<a id="sym-1317882"></a>

## operator !=

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 523 · function

```
bool operator !=(const FAudioReverbEffect & EffectA,const FAudioReverbEffect & EffectB)
```

AST · строки 523–526

```
525 Возвращает !(EffectA == EffectB)
```

<a id="sym-1317883"></a>

## FAudioEffectsManager::Update

Source/Runtime/Engine/Private/AudioEffect.cpp, строка 531 · function

```
void FAudioEffectsManager::Update()
```

AST · строки 531–574

```
534 Ветка препроцессора — #if WITH_EDITORONLY_DATA
535   Если (CurrentEQMix && CurrentEQMix->bChanged)
537     Записывает в CurrentEQMix->bChanged значение false
538     Вызывает SetMixSettings(CurrentEQMix, true, true)
541   Если (CurrentReverbAsset && CurrentReverbAsset->bChanged)
543     Записывает в CurrentReverbAsset->bChanged значение false
544     Объявляет — class FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
545     Объявляет — TArray<FAudioDevice*> AudioDevices = DeviceManager->GetAudioDevices();
546     Цикл — for (int32 i = 0; i < AudioDevices.Num(); ++i)
548       Если (AudioDevices[i])
550         Объявляет — FAudioEffectsManager* EffectsManager = AudioDevices[i]->GetEffects();
551         Вызывает EffectsManager->SetReverbSettings(CurrentReverbSettings, true)
558 Объявляет — const bool bIsReverbDone = CurrentReverbEffect.Interpolate(SourceReverbEffect, DestinationReverbEffect);
559 Если (!bIsReverbDone || bReverbActive || bReverbChanged)
561   Записывает в bReverbChanged значение false
562   Записывает в PrevReverbEffect значение CurrentReverbEffect
563   Записывает в bReverbActive значение !bIsReverbDone
564   Вызывает SetReverbEffectParameters(CurrentReverbEffect)
567 Объявляет — const bool bIsEQDone = CurrentEQEffect.Interpolate(SourceEQEffect, DestinationEQEffect);
568 Если (!bIsEQDone || bEQActive || bEQChanged)
570   Записывает в bEQChanged значение false
571   Записывает в bEQActive значение !bIsEQDone
572   Вызывает SetEQEffectParameters(CurrentEQEffect)
```

<a id="sym-1317884"></a>

## Audio::ShouldAllowHardwareFormats

Source/Runtime/Engine/Private/AudioFormatSettings.cpp, строка 14 · function

```
bool Audio::ShouldAllowHardwareFormats()
```

AST · строки 14–25

```
18 Объявляет — static bool IsAudioLinkEnabled = []() -> bool { const bool bAvailable = IModularFeatures::Get().IsModularFeatureAvailable(TEXT("AudioLink Factory")); UE_CLOGF(bAvailable,LogAudio, Display, "AudioLink is enabled, disabling hardware AudioFormats."); return bAvailable; }();
24 Возвращает !IsAudioLinkEnabled
```

<a id="sym-1317885"></a>

## Audio::ShouldAllowHardwareFormats::__anon42dfab440102

Source/Runtime/Engine/Private/AudioFormatSettings.cpp, строка 19 · function

```
bool Audio::ShouldAllowHardwareFormats::__anon42dfab440102()
```

Лямбда AST · строки 19–23

```
18 Захват лямбды — []
20 Объявляет — const bool bAvailable = IModularFeatures::Get().IsModularFeatureAvailable(TEXT("AudioLink Factory"));
21 Вызывает UE_CLOGF(bAvailable,LogAudio, Display, "AudioLink is enabled, disabling hardware AudioFormats.")
22 Возвращает bAvailable
```

<a id="sym-1317886"></a>

## Audio::GetCloudStreamingFormatOverride

Source/Runtime/Engine/Private/AudioFormatSettings.cpp, строка 27 · function

```
FName Audio::GetCloudStreamingFormatOverride(const FName & InCurrentFormat,const USoundWave * InWave)
```

AST · строки 27–51

```
29 Ветка препроцессора — #if WITH_EDITORONLY_DATA
31   Если (InWave->IsCloudStreamingEnabled())
33     Объявляет — IModularFeatures::FScopedLockModularFeatureList ScopedLockModularFeatureList;
34     Объявляет — TArray<Audio::ISoundWaveCloudStreamingFeature*> Features = IModularFeatures::Get().GetModularFeatureImplementations<Audio::ISoundWaveCloudStreamingFeature>(Audio::ISoundWaveCloudStreamingFeature::GetModularFeatureName());
36     Вызывает check(Features.Num() <= 1)
37     Цикл — for(int32 i=0; i<Features.Num(); ++i)
39       Если (Features[i]->CanOverrideFormat(InWave))
41         Объявляет — FName NewFormatName = Features[i]->GetOverrideFormatName(InWave);
42         Если (NewFormatName.GetStringLength())
44           Возвращает NewFormatName
50 Возвращает InCurrentFormat
```

<a id="sym-1317887"></a>

## Audio::FAudioFormatSettings::FAudioFormatSettings

Source/Runtime/Engine/Private/AudioFormatSettings.cpp, строка 53 · function

```
Audio::FAudioFormatSettings::FAudioFormatSettings(FConfigCacheIni * InConfigSystem,const FString & InConfigFile,const FString & InIniPlatformName)
```

AST · строки 53–57

```
54 Инициализирует — : IniPlatformName(*InIniPlatformName)
56 Вызывает ReadConfiguration(InConfigSystem, InConfigFile)
```

<a id="sym-1317888"></a>

## Audio::FAudioFormatSettings::FPlatformWaveState::FPlatformWaveState

Source/Runtime/Engine/Private/AudioFormatSettings.cpp, строка 68 · function

```
Audio::FAudioFormatSettings::FPlatformWaveState::FPlatformWaveState(const USoundWave * InWave,const FAudioFormatSettings * InFormatSettings)
```

AST · строки 68–91

```
69 Инициализирует — : FormatName(ToName(InWave->GetSoundAssetCompressionType())) , Name(InWave->GetName()) , SampleRate(InWave->GetImportedSampleRate()) , NumChannels(InWave->NumChannels)
75 Если (const FPlatformAudioCookOverrides* CookOverrides = FPlatformCompressionUtilities::GetCookOverrides(*InFormatSettings->IniPlatformName.ToString()) )
77   Если (const float SampleRateOverride = InWave->GetSampleRateForCompressionOverrides(CookOverrides); CookOverrides->bResampleForDevice && SampleRateOverride != -1.f)
79     Записывает в SampleRate значение SampleRateOverride
84 Если (FormatName == NAME_PLATFORM_SPECIFIC)
87   Записывает в FormatName значение InWave->IsStreaming() ? InFormatSettings->PlatformStreamingFormat : InFormatSettings->PlatformFormat
```

<a id="sym-1317889"></a>

## Audio::FAudioFormatSettings::FindFormat

Source/Runtime/Engine/Private/AudioFormatSettings.cpp, строка 94 · function

```
const IAudioFormat * Audio::FAudioFormatSettings::FindFormat(const FName & InFormatName) const
```

AST · строки 94–119

```
97 Объявляет — FScopeLock Lock(&AudioFormatCacheCs);
98 Если (const IAudioFormat* const* Found = AudioFormatCache.Find(InFormatName))
100   Возвращает *Found
104 Объявляет — const TArray<IAudioFormat*> AllFormats = IModularFeatures::Get().GetModularFeatureImplementations<IAudioFormat>(IAudioFormat::GetModularFeatureName());
105 Если (IAudioFormat* const * Found = AllFormats.FindByPredicate ([InFormatName](const IAudioFormat* InFormat) -> bool { TArray<FName> SupportedFormats; InFormat->GetSupportedFormats(SupportedFormats); return SupportedFormats.Contains(InFormatName); }))
113   Вызывает AudioFormatCache.Add(InFormatName, *Found)
114   Возвращает *Found
118 Возвращает nullptr
```

<a id="sym-1317890"></a>

## Audio::FAudioFormatSettings::FindFormat::__anon42dfab440202

Source/Runtime/Engine/Private/AudioFormatSettings.cpp, строка 107 · function

```
bool Audio::FAudioFormatSettings::FindFormat::__anon42dfab440202(const IAudioFormat* InFormat)
```

Лямбда AST · строки 107–111

```
106 Захват лямбды — [InFormatName]
108 Объявляет — TArray<FName> SupportedFormats;
109 Вызывает InFormat->GetSupportedFormats(SupportedFormats)
110 Возвращает SupportedFormats.Contains(InFormatName)
```

<a id="sym-1317891"></a>

## Audio::FAudioFormatSettings::IsFormatAllowed

Source/Runtime/Engine/Private/AudioFormatSettings.cpp, строка 121 · function

```
bool Audio::FAudioFormatSettings::IsFormatAllowed(const FPlatformWaveState & InWave) const
```

AST · строки 121–154

```
123 Если (const IAudioFormat* Format = FindFormat(InWave.FormatName))
126   Если (!Format->IsPlatformSupported(IniPlatformName))
128     Вызывает UE_LOGF(LogAudio, Verbose, "Wave '%ls', format '%ls' doesn't support platform '%ls'", *InWave.Name.ToString(), *InWave.FormatName.ToString(), *IniPlatformName.ToString())
130     Возвращает false
135   Если (!Format->IsChannelCountSupported(InWave.NumChannels))
137     Вызывает UE_LOGF(LogAudio, Verbose, "Wave '%ls', format '%ls' doesn't support channel count: '%d'", *InWave.Name.ToString(), *InWave.FormatName.ToString(), InWave.NumChannels)
139     Возвращает false
143   Если (Format->IsHardwareFormat() && !ShouldAllowHardwareFormats())
145     Возвращает false
149   Возвращает true
153 Возвращает false
```

<a id="sym-1317892"></a>

## Audio::FAudioFormatSettings::GetWaveFormat

Source/Runtime/Engine/Private/AudioFormatSettings.cpp, строка 156 · function

```
FName Audio::FAudioFormatSettings::GetWaveFormat(const USoundWave * Wave) const
```

AST · строки 156–168

```
158 Объявляет — FPlatformWaveState PlatformWave(Wave, this);
161 Если (!IsFormatAllowed(PlatformWave))
163   Записывает в PlatformWave.FormatName значение FallbackFormat
166 Записывает в PlatformWave.FormatName значение GetCloudStreamingFormatOverride(PlatformWave.FormatName, Wave)
167 Возвращает PlatformWave.FormatName
```

<a id="sym-1317893"></a>

## Audio::FAudioFormatSettings::GetAllWaveFormats

Source/Runtime/Engine/Private/AudioFormatSettings.cpp, строка 170 · function

```
void Audio::FAudioFormatSettings::GetAllWaveFormats(TArray<FName> & OutFormats) const
```

Выполняет присваивание OutFormats из AllWaveFormats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–173

```
172 Записывает в OutFormats значение AllWaveFormats
```

<a id="sym-1317894"></a>

## Audio::FAudioFormatSettings::GetWaveFormatModuleHints

Source/Runtime/Engine/Private/AudioFormatSettings.cpp, строка 175 · function

```
void Audio::FAudioFormatSettings::GetWaveFormatModuleHints(TArray<FName> & OutHints) const
```

Выполняет присваивание OutHints из WaveFormatModuleHints. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–178

```
177 Записывает в OutHints значение WaveFormatModuleHints
```

<a id="sym-1317895"></a>

## Audio::FAudioFormatSettings::ReadConfiguration

Source/Runtime/Engine/Private/AudioFormatSettings.cpp, строка 180 · function

```
void Audio::FAudioFormatSettings::ReadConfiguration(FConfigCacheIni * InConfigSystem,const FString & InConfigFilename)
```

AST · строки 180–273

```
182 Объявляет — auto MakePrettyArrayToString = [](const TArray<FName>& InNames) -> FString { return FString::JoinBy(InNames, TEXT(", "),[](const FName& i) -> FString { return i.GetPlainNameString(); }); };
187 Объявляет — auto ToFName = [](const FString& InName) -> FName { return { *InName }; };
189 Объявляет — using namespace Audio;
193 Объявляет — TArray<FString> FormatNames;
194 Если (InConfigSystem->GetArray(TEXT("Audio"), TEXT("AllWaveFormats"), FormatNames, InConfigFilename))
196   Вызывает Algo::Transform(FormatNames, AllWaveFormats, ToFName)
198 Иначе
200   Записывает в AllWaveFormats значение { NAME_BINKA, NAME_ADPCM, NAME_PCM, NAME_OPUS, NAME_RADA}
201   Вызывает UE_LOGF(LogAudio, Warning, "Audio:AllWaveFormats is not defined, defaulting to built in formats. (%ls)", *MakePrettyArrayToString(AllWaveFormats))
207 Объявляет — TArray<FString> FormatModuleHints;
208 Если (InConfigSystem->GetArray(TEXT("Audio"), TEXT("FormatModuleHints"), FormatModuleHints, InConfigFilename))
210   Вызывает Algo::Transform(FormatModuleHints, WaveFormatModuleHints, ToFName)
216 Объявляет — FString FallbackFormatString;
217 Если (InConfigSystem->GetString(TEXT("Audio"), TEXT("FallbackFormat"), FallbackFormatString, InConfigFilename))
219   Записывает в FallbackFormat значение *FallbackFormatString
221 Иначе
223   Записывает в FallbackFormat значение NAME_ADPCM
224   Вызывает UE_LOGF(LogAudio, Warning, "Audio:FallbackFormat is not defined, defaulting to '%ls'.", *FallbackFormat.GetPlainNameString())
226 Если (!AllWaveFormats.Contains(FallbackFormat) && AllWaveFormats.Num() > 0)
228   Вызывает UE_LOGF(LogAudio, Warning, "FallbackFormat '%ls' not defined in 'AllWaveFormats'. Using first format listed '%ls'", *FallbackFormatString, *AllWaveFormats[0].ToString())
229   Записывает в FallbackFormat значение AllWaveFormats[0]
235 Объявляет — FString PlatformFormatString;
236 Если (InConfigSystem->GetString(TEXT("Audio"), TEXT("PlatformFormat"), PlatformFormatString, InConfigFilename))
238   Записывает в PlatformFormat значение *PlatformFormatString
240 Иначе
242   Записывает в PlatformFormat значение NAME_ADPCM
243   Вызывает UE_LOGF(LogAudio, Warning, "Audio:PlatformFormat is not defined, defaulting to '%ls'.", *PlatformFormat.GetPlainNameString())
245 Если (!AllWaveFormats.Contains(PlatformFormat))
247   Вызывает UE_LOGF(LogAudio, Warning, "PlatformFormat '%ls' not defined in 'AllWaveFormats'. Using fallback format '%ls'", *PlatformFormatString, *FallbackFormat.ToString())
248   Записывает в PlatformFormat значение FallbackFormat
254 Объявляет — FString PlatformStreamingFormatString;
255 Если (InConfigSystem->GetString(TEXT("Audio"), TEXT("PlatformStreamingFormat"), PlatformStreamingFormatString, InConfigFilename))
257   Записывает в PlatformStreamingFormat значение *PlatformStreamingFormatString
259 Иначе
261   Записывает в PlatformStreamingFormat значение NAME_ADPCM
262   Вызывает UE_LOGF(LogAudio, Warning, "Audio:PlatformStreamingFormat is not defined, defaulting to '%ls'.", *PlatformStreamingFormat.GetPlainNameString())
264 Если (!AllWaveFormats.Contains(PlatformStreamingFormat))
266   Вызывает UE_LOGF(LogAudio, Warning, "PlatformStreamingFormat '%ls' not defined in 'AllWaveFormats'. Using fallback format '%ls'", *PlatformStreamingFormatString, *FallbackFormat.ToString())
267   Записывает в PlatformStreamingFormat значение FallbackFormat
271 Вызывает UE_LOGF(LogAudio, Verbose, "AudioFormatSettings: TargetName='%ls', AllWaveFormats=(%ls), Hints=(%ls), PlatformFormat='%ls', PlatformStreamingFormat='%ls', FallbackFormat='%ls'", *IniPlatformName.ToString(), *MakePrettyArrayToString(AllWaveFormats), *MakePrettyArrayToString(WaveFormatModuleHints), *PlatformFormat.ToString(), *PlatformStreamingFormat.ToString(), *FallbackFormat.ToString())
```

<a id="sym-1317896"></a>

## Audio::FAudioFormatSettings::ReadConfiguration::__anon42dfab440302

Source/Runtime/Engine/Private/AudioFormatSettings.cpp, строка 183 · function

```
FString Audio::FAudioFormatSettings::ReadConfiguration::__anon42dfab440302(const TArray<FName>& InNames)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — []
184 Возвращает FString::JoinBy(InNames, TEXT(", "),[](const FName& i) -> FString { return i.GetPlainNameString(); })
```

<a id="sym-1317897"></a>

## Audio::FAudioFormatSettings::ReadConfiguration::__anon42dfab440302::__anon42dfab440402

Source/Runtime/Engine/Private/AudioFormatSettings.cpp, строка 184 · function

```
FString Audio::FAudioFormatSettings::ReadConfiguration::__anon42dfab440302::__anon42dfab440402(const FName& i)
```

Лямбда AST · строки 184–184

```
184 Захват лямбды — []
184 Возвращает i.GetPlainNameString()
```

<a id="sym-1317898"></a>

## Audio::FAudioFormatSettings::ReadConfiguration::__anon42dfab440502

Source/Runtime/Engine/Private/AudioFormatSettings.cpp, строка 187 · function

```
FName Audio::FAudioFormatSettings::ReadConfiguration::__anon42dfab440502(const FString& InName)
```

Лямбда AST · строки 187–187

```
187 Захват лямбды — []
187 Возвращает { *InName }
```

<a id="sym-1317899"></a>

## GetPluginConfigName

Source/Runtime/Engine/Private/AudioPluginUtilities.cpp, строка 20 · function

```
const TCHAR * GetPluginConfigName(EAudioPlugin PluginType)
```

AST · строки 20–43

```
22 Выбор ветви — switch (PluginType)
24   Ветка EAudioPlugin::SPATIALIZATION
25     Возвращает TEXT("SpatializationPlugin")
27   Ветка EAudioPlugin::REVERB
28     Возвращает TEXT("ReverbPlugin")
30   Ветка EAudioPlugin::OCCLUSION
31     Возвращает TEXT("OcclusionPlugin")
33   Ветка EAudioPlugin::MODULATION
34     Возвращает TEXT("ModulationPlugin")
36   Ветка EAudioPlugin::SOURCEDATAOVERRIDE
37     Возвращает TEXT("SourceDataOverridePlugin")
39   Ветка default
40     Вызывает checkf(false, TEXT("Undefined audio plugin type."))
41     Возвращает TEXT("")
```

<a id="sym-1317900"></a>

## AudioPluginUtilities::GetDesiredSpatializationPluginName

Source/Runtime/Engine/Private/AudioPluginUtilities.cpp, строка 48 · function

```
FName AudioPluginUtilities::GetDesiredSpatializationPluginName()
```

AST · строки 48–51

```
50 Возвращает FName(GetDesiredPluginName(EAudioPlugin::SPATIALIZATION))
```

<a id="sym-1317901"></a>

## AudioPluginUtilities::GetSpatialPluginArray

Source/Runtime/Engine/Private/AudioPluginUtilities.cpp, строка 53 · function

```
TArray<IAudioSpatializationFactory * > AudioPluginUtilities::GetSpatialPluginArray()
```

AST · строки 53–57

```
55 Объявляет — IModularFeatures::FScopedLockModularFeatureList ScopedLockModularFeatureList;
56 Возвращает IModularFeatures::Get().GetModularFeatureImplementations<IAudioSpatializationFactory>(IAudioSpatializationFactory::GetModularFeatureName())
```

<a id="sym-1317902"></a>

## AudioPluginUtilities::GetDesiredSpatializationPlugin

Source/Runtime/Engine/Private/AudioPluginUtilities.cpp, строка 59 · function

```
IAudioSpatializationFactory * AudioPluginUtilities::GetDesiredSpatializationPlugin()
```

AST · строки 59–78

```
61 Объявляет — FString DesiredSpatializationPlugin = GetDesiredPluginName(EAudioPlugin::SPATIALIZATION);
63 Вызывает IModularFeatures::Get().LockModularFeatureList()
64 Объявляет — TArray<IAudioSpatializationFactory *> SpatializationPluginFactories = IModularFeatures::Get().GetModularFeatureImplementations<IAudioSpatializationFactory>(IAudioSpatializationFactory::GetModularFeatureName());
65 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
68 Перебор — for (IAudioSpatializationFactory* PluginFactory : SpatializationPluginFactories)
71   Если (PluginFactory->GetDisplayName().Equals(DesiredSpatializationPlugin))
73     Возвращает PluginFactory
77 Возвращает nullptr
```

<a id="sym-1317903"></a>

## AudioPluginUtilities::GetDesiredSourceDataOverridePlugin

Source/Runtime/Engine/Private/AudioPluginUtilities.cpp, строка 80 · function

```
IAudioSourceDataOverrideFactory * AudioPluginUtilities::GetDesiredSourceDataOverridePlugin()
```

AST · строки 80–99

```
82 Объявляет — FString DesiredSourceDataOverridePlugin = GetDesiredPluginName(EAudioPlugin::SOURCEDATAOVERRIDE);
84 Вызывает IModularFeatures::Get().LockModularFeatureList()
85 Объявляет — TArray<IAudioSourceDataOverrideFactory*> SourceDataOverridePluginFactories = IModularFeatures::Get().GetModularFeatureImplementations<IAudioSourceDataOverrideFactory>(IAudioSourceDataOverrideFactory::GetModularFeatureName());
86 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
89 Перебор — for (IAudioSourceDataOverrideFactory* PluginFactory : SourceDataOverridePluginFactories)
92   Если (PluginFactory->GetDisplayName().Equals(DesiredSourceDataOverridePlugin))
94     Возвращает PluginFactory
98 Возвращает nullptr
```

<a id="sym-1317904"></a>

## AudioPluginUtilities::GetDesiredReverbPlugin

Source/Runtime/Engine/Private/AudioPluginUtilities.cpp, строка 102 · function

```
IAudioReverbFactory * AudioPluginUtilities::GetDesiredReverbPlugin()
```

AST · строки 102–122

```
105 Объявляет — FString DesiredReverbPlugin = GetDesiredPluginName(EAudioPlugin::REVERB);
107 Вызывает IModularFeatures::Get().LockModularFeatureList()
108 Объявляет — TArray<IAudioReverbFactory *> ReverbPluginFactories = IModularFeatures::Get().GetModularFeatureImplementations<IAudioReverbFactory>(IAudioReverbFactory::GetModularFeatureName());
109 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
112 Перебор — for (IAudioReverbFactory* PluginFactory : ReverbPluginFactories)
115   Если (PluginFactory->GetDisplayName().Equals(DesiredReverbPlugin))
117     Возвращает PluginFactory
121 Возвращает nullptr
```

<a id="sym-1317905"></a>

## AudioPluginUtilities::GetDesiredOcclusionPlugin

Source/Runtime/Engine/Private/AudioPluginUtilities.cpp, строка 124 · function

```
IAudioOcclusionFactory * AudioPluginUtilities::GetDesiredOcclusionPlugin()
```

AST · строки 124–143

```
126 Объявляет — FString DesiredOcclusionPlugin = GetDesiredPluginName(EAudioPlugin::OCCLUSION);
128 Вызывает IModularFeatures::Get().LockModularFeatureList()
129 Объявляет — TArray<IAudioOcclusionFactory *> OcclusionPluginFactories = IModularFeatures::Get().GetModularFeatureImplementations<IAudioOcclusionFactory>(IAudioOcclusionFactory::GetModularFeatureName());
130 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
133 Перебор — for (IAudioOcclusionFactory* PluginFactory : OcclusionPluginFactories)
136   Если (PluginFactory->GetDisplayName().Equals(DesiredOcclusionPlugin))
138     Возвращает PluginFactory
142 Возвращает nullptr
```

<a id="sym-1317906"></a>

## AudioPluginUtilities::GetDesiredModulationPlugin

Source/Runtime/Engine/Private/AudioPluginUtilities.cpp, строка 145 · function

```
IAudioModulationFactory * AudioPluginUtilities::GetDesiredModulationPlugin()
```

AST · строки 145–165

```
147 Объявляет — const FName& PlatformPluginName = FName(*GetDesiredPluginName(EAudioPlugin::MODULATION));
148 Объявляет — const FName& PluginName = (PlatformPluginName == NAME_None) ? GetDefaultModulationPluginName() : PlatformPluginName;
149 Объявляет — const FName& FeatureName = IAudioModulationFactory::GetModularFeatureName();
151 Вызывает IModularFeatures::Get().LockModularFeatureList()
152 Объявляет — TArray<IAudioModulationFactory*> Factories = IModularFeatures::Get().GetModularFeatureImplementations<IAudioModulationFactory>(FeatureName);
153 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
155 Перебор — for (IAudioModulationFactory* Factory : Factories)
158   Если (Factory->GetDisplayName() == PluginName)
160     Возвращает Factory
164 Возвращает nullptr
```

<a id="sym-1317907"></a>

## AudioPluginUtilities::GetDesiredPluginName

Source/Runtime/Engine/Private/AudioPluginUtilities.cpp, строка 167 · function

```
FString AudioPluginUtilities::GetDesiredPluginName(EAudioPlugin PluginType)
```

AST · строки 167–172

```
169 Объявляет — FString PluginName;
170 Вызывает GConfig->GetString(FPlatformProperties::GetRuntimeSettingsClassName(), GetPluginConfigName(PluginType), PluginName, GEngineIni)
171 Возвращает PluginName
```

<a id="sym-1317908"></a>

## AudioPluginUtilities::GetDefaultModulationPluginName

Source/Runtime/Engine/Private/AudioPluginUtilities.cpp, строка 174 · function

```
const FName & AudioPluginUtilities::GetDefaultModulationPluginName()
```

Границы Ctags · строки 174–184

```
176 Объявляет — static FName DefaultModulationPluginName("DefaultModulationPlugin");
178 Если (!DefaultModulationPluginCVar.IsEmpty())
180   Записывает в DefaultModulationPluginName значение FName(*DefaultModulationPluginCVar)
183 Возвращает DefaultModulationPluginName
```

<a id="sym-1317909"></a>

## UAudioSettings::UAudioSettings

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 20 · function

```
UAudioSettings::UAudioSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–35

```
21 Инициализирует — : Super(ObjectInitializer)
23 Записывает в SectionName значение TEXT("Audio")
24 Вызывает AddDefaultSettings()
26 Записывает в bAllowPlayWhenSilent значение true
27 Записывает в bParameterInterfacesRegistered значение false
29 Записывает в GlobalMinPitchScale значение 0.4F
30 Записывает в GlobalMaxPitchScale значение 2.0F
32 Записывает в DefaultAudioCompressionType значение EDefaultAudioCompressionType::BinkAudio
34 Вызывает PlatformSettings.Initialize(UAudioPlatformSettings::StaticClass())
```

<a id="sym-1317910"></a>

## UAudioSettings::AddDefaultSettings

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 37 · function

```
void UAudioSettings::AddDefaultSettings()
```

AST · строки 37–46

```
39 Объявляет — FAudioQualitySettings DefaultSettings;
40 Записывает в DefaultSettings.DisplayName значение LOCTEXT("DefaultSettingsName", "Default")
41 Вызывает QualityLevels.Add(DefaultSettings)
42 Записывает в bAllowPlayWhenSilent значение true
43 Записывает в DefaultReverbSendLevel_DEPRECATED значение 0.0f
44 Записывает в VoiPSampleRate значение EVoiceSampleRate::Low16000Hz
45 Записывает в NumStoppingSources значение 8
```

<a id="sym-1317911"></a>

## UAudioSettings::PreEditChange

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 49 · function

```
void UAudioSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 49–58

```
51 Записывает в CachedSoundClass значение DefaultSoundClassName
54 Записывает в CachedMasterSubmix значение MasterSubmix
57 Записывает в CachedQualityLevels значение QualityLevels
```

<a id="sym-1317912"></a>

## UAudioSettings::PostEditChangeChainProperty

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 60 · function

```
void UAudioSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 60–182

```
62 Если (PropertyChangedEvent.Property)
64   Объявляет — bool bReconcileQualityNodes = false;
65   Объявляет — bool bPromptRestartRequired = false;
66   Объявляет — FName PropertyName = PropertyChangedEvent.Property->GetFName();
68   Вызывает LoadDefaultObjects()
70   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAudioSettings, MasterSubmix))
72     Если (USoundSubmix* NewSubmix = Cast<USoundSubmix>(MasterSubmix.TryLoad()))
74       Если (NewSubmix->ParentSubmix)
76         Объявляет — FNotificationInfo Info(LOCTEXT("AudioSettings_InvalidMasterSubmix", "'Master Submix' cannot be set to submix with parent."));
77         Записывает в Info.bFireAndForget значение true
78         Записывает в Info.ExpireDuration значение 2.0f
79         Записывает в Info.bUseThrobber значение true
80         Вызывает FSlateNotificationManager::Get().AddNotification(Info)
82         Записывает в MasterSubmix значение CachedMasterSubmix
86     Записывает в bPromptRestartRequired значение true
88   Иначе
88     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAudioSettings, BaseDefaultSubmix) || PropertyName == GET_MEMBER_NAME_CHECKED(UAudioSettings, EQSubmix) || PropertyName == GET_MEMBER_NAME_CHECKED(UAudioSettings, ReverbSubmix) || PropertyName == GET_MEMBER_NAME_CHECKED(UAudioSettings, PlatformSettings))
93       Записывает в bPromptRestartRequired значение true
95     Иначе
95       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAudioSettings, DefaultAudioCompressionType))
99         Цикл — for (TObjectIterator<USoundWave> It; It; ++It)
101           Объявляет — USoundWave* SoundWave = *It;
102           Если (SoundWave && SoundWave->GetSoundAssetCompressionTypeEnum() == ESoundAssetCompressionType::ProjectDefined)
105             Вызывает SoundWave->SetSoundAssetCompressionType(SoundWave->GetSoundAssetCompressionType(), /*bMarkDirty*/false)
109       Иначе
109         Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAudioSettings, QualityLevels))
111           Если (QualityLevels.Num() == 0)
113             Вызывает QualityLevels.Add(CachedQualityLevels[0])
115           Иначе
115             Если (QualityLevels.Num() > CachedQualityLevels.Num())
117               Перебор — for (FAudioQualitySettings& AQSettings : QualityLevels)
119                 Если (AQSettings.DisplayName.IsEmpty())
121                   Объявляет — bool bFoundDuplicate;
122                   Объявляет — int32 NewQualityLevelIndex = 0;
123                   Объявляет — FText NewLevelName;
124                   Тело цикла — do
126                     Записывает в bFoundDuplicate значение false
127                     Записывает в NewLevelName значение FText::Format(LOCTEXT("NewQualityLevelName","New Level{0}"), (NewQualityLevelIndex > 0 ? FText::FromString(FString::Printf(TEXT(" %d"),NewQualityLevelIndex)) : FText::GetEmpty()))
128                     Перебор — for (const FAudioQualitySettings& QualityLevelSettings : QualityLevels)
130                       Если (QualityLevelSettings.DisplayName.EqualTo(NewLevelName))
132                         Записывает в bFoundDuplicate значение true
133                         Выходит из ближайшего цикла или switch — break;
136                     Операция — NewQualityLevelIndex++
124                   Условие продолжения — (bFoundDuplicate)
138                   Записывает в AQSettings.DisplayName значение NewLevelName
143           Записывает в bReconcileQualityNodes значение true
145         Иначе
145           Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAudioQualitySettings, DisplayName))
147             Записывает в bReconcileQualityNodes значение true
149           Иначе
149             Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAudioSettings, DefaultAudioBuses) || PropertyName == GET_MEMBER_NAME_CHECKED(FDefaultAudioBusSettings, AudioBus))
152               Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
154                 Вызывает DeviceManager->IterateOverAllDevices([this](Audio::FDeviceId, FAudioDevice* InDevice) { UAudioBusSubsystem* AudioBusSubsystem = InDevice->GetSubsystem<UAudioBusSubsystem>(); check(AudioBusSubsystem); AudioBusSubsystem->InitDefaultAudioBuses(); })
163   Если (bReconcileQualityNodes)
165     Цикл — for (TObjectIterator<USoundNodeQualityLevel> It; It; ++It)
167       Вызывает It->ReconcileNode(true)
171   Если (bPromptRestartRequired)
173     Объявляет — FNotificationInfo Info(LOCTEXT("AudioSettings_ChangeRequiresEditorRestart", "Change to Audio Settings requires editor restart in order for changes to take effect."));
174     Записывает в Info.bFireAndForget значение true
175     Записывает в Info.ExpireDuration значение 2.0f
176     Записывает в Info.bUseThrobber значение true
177     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
180   Вызывает AudioSettingsChanged.Broadcast()
```

<a id="sym-1317913"></a>

## UAudioSettings::PostEditChangeChainProperty::__anon3aa63b3b0102

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 155 · function

```
UAudioSettings::PostEditChangeChainProperty::__anon3aa63b3b0102(Audio::FDeviceId, FAudioDevice* InDevice)
```

Лямбда AST · строки 155–159

```
154 Захват лямбды — [this]
156 Объявляет — UAudioBusSubsystem* AudioBusSubsystem = InDevice->GetSubsystem<UAudioBusSubsystem>();
157 Вызывает check(AudioBusSubsystem)
158 Вызывает AudioBusSubsystem->InitDefaultAudioBuses()
```

<a id="sym-1317914"></a>

## UAudioSettings::GetQualityLevelSettings

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 185 · function

```
const FAudioQualitySettings & UAudioSettings::GetQualityLevelSettings(int32 QualityLevel) const
```

Границы Ctags · строки 185–189

```
187 Вызывает check(QualityLevels.Num() > 0)
188 Возвращает QualityLevels[FMath::Clamp(QualityLevel, 0, QualityLevels.Num() - 1)]
```

<a id="sym-1317915"></a>

## UAudioSettings::GetDefaultCompressionQuality

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 191 · function

```
int32 UAudioSettings::GetDefaultCompressionQuality() const
```

Возвращает результат FMath::Clamp с аргументами DefaultCompressionQuality_DEPRECATED,1,100. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает FMath::Clamp(DefaultCompressionQuality_DEPRECATED,1,100)
```

<a id="sym-1317916"></a>

## UAudioSettings::GetQualityLevelSettingsNum

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 196 · function

```
int32 UAudioSettings::GetQualityLevelSettingsNum() const
```

Возвращает результат QualityLevels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает QualityLevels.Num()
```

<a id="sym-1317917"></a>

## UAudioSettings::LoadDefaultObjects

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 201 · function

```
void UAudioSettings::LoadDefaultObjects()
```

AST · строки 201–279

```
203 Вызывает UE_LOGF(LogAudio, Display, "Loading Default Audio Settings Objects...")
206 Объявляет — static const FString EngineSoundsDir = "/Engine/EngineSounds";
208 Если (DefaultSoundClass)
210   Вызывает DefaultSoundClass->RemoveFromRoot()
211   Записывает в DefaultSoundClass значение nullptr
214 Если (UObject* SoundClassObject = DefaultSoundClassName.TryLoad())
216   Записывает в DefaultSoundClass значение CastChecked<USoundClass>(SoundClassObject)
217   Вызывает DefaultSoundClass->AddToRoot()
220 Ветка препроцессора — #if WITH_EDITOR
221   Если (!DefaultSoundClass)
223     Записывает в DefaultSoundClassName значение CachedSoundClass
224     Если (UObject* SoundClassObject = DefaultSoundClassName.TryLoad())
226       Записывает в DefaultSoundClass значение CastChecked<USoundClass>(SoundClassObject)
227       Вызывает DefaultSoundClass->AddToRoot()
232 Если (!DefaultSoundClass)
234   Вызывает UE_LOGF(LogAudio, Warning, "Failed to load Default SoundClassObject from path '%ls'.  Attempting to fall back to engine default.", *DefaultSoundClassName.GetAssetPathString())
235   Вызывает DefaultSoundClassName.SetPath(EngineSoundsDir / TEXT("Master"))
236   Если (UObject* SoundClassObject = DefaultSoundClassName.TryLoad())
238     Записывает в DefaultSoundClass значение CastChecked<USoundClass>(SoundClassObject)
239     Вызывает DefaultSoundClass->AddToRoot()
243 Если (!DefaultSoundClass)
245   Вызывает UE_LOGF(LogAudio, Error, "Failed to load Default SoundClassObject from path '%ls'.", *DefaultSoundClassName.GetAssetPathString())
248 Если (DefaultMediaSoundClass)
250   Вызывает DefaultMediaSoundClass->RemoveFromRoot()
251   Записывает в DefaultMediaSoundClass значение nullptr
254 Если (UObject* MediaSoundClassObject = DefaultMediaSoundClassName.TryLoad())
256   Записывает в DefaultMediaSoundClass значение CastChecked<USoundClass>(MediaSoundClassObject)
257   Вызывает DefaultMediaSoundClass->AddToRoot()
259 Иначе
261   Вызывает UE_LOGF(LogAudio, Display, "No default MediaSoundClassObject specified (or failed to load).")
264 Если (DefaultSoundConcurrency)
266   Вызывает DefaultSoundConcurrency->RemoveFromRoot()
267   Записывает в DefaultSoundConcurrency значение nullptr
270 Если (UObject* SoundConcurrencyObject = DefaultSoundConcurrencyName.TryLoad())
272   Записывает в DefaultSoundConcurrency значение CastChecked<USoundConcurrency>(SoundConcurrencyObject)
273   Вызывает DefaultSoundConcurrency->AddToRoot()
275 Иначе
277   Вызывает UE_LOGF(LogAudio, Display, "No default SoundConcurrencyObject specified (or failed to load).")
```

<a id="sym-1317918"></a>

## UAudioSettings::RegisterParameterInterfaces

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 281 · function

```
void UAudioSettings::RegisterParameterInterfaces()
```

AST · строки 281–297

```
283 Если (!bParameterInterfacesRegistered)
285   Вызывает UE_LOGF(LogAudio, Display, "Registering Engine Module Parameter Interfaces...")
286   Записывает в bParameterInterfacesRegistered значение true
287   Объявляет — Audio::IAudioParameterInterfaceRegistry& InterfaceRegistry = Audio::IAudioParameterInterfaceRegistry::Get();
288   Вызывает InterfaceRegistry.RegisterInterface(Audio::AttenuationInterface::GetInterface())
289   Вызывает InterfaceRegistry.RegisterInterface(Audio::SpatializationInterface::GetInterface())
290   Вызывает InterfaceRegistry.RegisterInterface(Audio::SourceOrientationInterface::GetInterface())
291   Вызывает InterfaceRegistry.RegisterInterface(Audio::ListenerOrientationInterface::GetInterface())
292   Вызывает InterfaceRegistry.RegisterInterface(Audio::SourceLocationInterface::GetInterface())
293   Вызывает InterfaceRegistry.RegisterInterface(Audio::ListenerLocationInterface::GetInterface())
294   Вызывает InterfaceRegistry.RegisterInterface(Audio::SourceOcclusionInterface::GetInterface())
295   Вызывает InterfaceRegistry.RegisterInterface(Audio::WorldTimeInterface::GetInterface())
```

<a id="sym-1317919"></a>

## UAudioSettings::GetDefaultMediaSoundClass

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 299 · function

```
USoundClass * UAudioSettings::GetDefaultMediaSoundClass() const
```

AST · строки 299–302

```
301 Возвращает DefaultMediaSoundClass
```

<a id="sym-1317920"></a>

## UAudioSettings::GetDefaultSoundClass

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 304 · function

```
USoundClass * UAudioSettings::GetDefaultSoundClass() const
```

AST · строки 304–307

```
306 Возвращает DefaultSoundClass
```

<a id="sym-1317921"></a>

## UAudioSettings::GetDefaultSoundConcurrency

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 309 · function

```
USoundConcurrency * UAudioSettings::GetDefaultSoundConcurrency() const
```

AST · строки 309–312

```
311 Возвращает DefaultSoundConcurrency
```

<a id="sym-1317922"></a>

## UAudioSettings::GetHighestMaxChannels

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 314 · function

```
int32 UAudioSettings::GetHighestMaxChannels() const
```

AST · строки 314–325

```
316 Вызывает check(QualityLevels.Num() > 0)
318 Объявляет — int32 HighestMaxChannels = -1;
319 Перебор — for (const FAudioQualitySettings& Settings : QualityLevels)
321   Записывает в HighestMaxChannels значение FMath::Max(Settings.MaxChannels, HighestMaxChannels)
324 Возвращает HighestMaxChannels
```

<a id="sym-1317923"></a>

## UAudioSettings::FindQualityNameByIndex

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 327 · function

```
FString UAudioSettings::FindQualityNameByIndex(int32 Index) const
```

AST · строки 327–332

```
329 Возвращает QualityLevels.IsValidIndex(Index) ? QualityLevels[Index].DisplayName.ToString() : TEXT("")
```

<a id="sym-1317924"></a>

## UAudioSettings::GetDecodeCacheSettings

Source/Runtime/Engine/Private/AudioSettings.cpp, строка 334 · function

```
FDecodeCacheSettings UAudioSettings::GetDecodeCacheSettings() const
```

Границы Ctags · строки 334–341

```
336 Если (UAudioPlatformSettings* Settings = UPlatformSettingsManager::Get().GetSettingsForPlatform<UAudioPlatformSettings>())
338   Возвращает Settings->DecodeCacheSettings
340 Возвращает FDecodeCacheSettings()
```

<a id="sym-1317925"></a>

## FAudioStreamCacheMemoryHandle::FAudioStreamCacheMemoryHandle

Source/Runtime/Engine/Private/AudioStreamCacheMemoryHandle.cpp, строка 6 · function

```
FAudioStreamCacheMemoryHandle::FAudioStreamCacheMemoryHandle(FName InFeatureName,uint64 InMemoryUseInBytes)
```

AST · строки 6–14

```
7 Инициализирует — : FeatureName(InFeatureName) , MemoryUseInBytes(InMemoryUseInBytes)
10 Если (MemoryUseInBytes != 0)
12   Вызывает IStreamingManager::Get().GetAudioStreamingManager().AddMemoryCountedFeature(*this)
```

<a id="sym-1317926"></a>

## FAudioStreamCacheMemoryHandle::~FAudioStreamCacheMemoryHandle

Source/Runtime/Engine/Private/AudioStreamCacheMemoryHandle.cpp, строка 16 · function

```
FAudioStreamCacheMemoryHandle::~FAudioStreamCacheMemoryHandle()
```

AST · строки 16–22

```
18 Если (MemoryUseInBytes != 0)
20   Вызывает IStreamingManager::Get().GetAudioStreamingManager().RemoveMemoryCountedFeature(*this)
```

<a id="sym-1317927"></a>

## FAudioStreamCacheMemoryHandle::ResetMemoryUseInBytes

Source/Runtime/Engine/Private/AudioStreamCacheMemoryHandle.cpp, строка 24 · function

```
void FAudioStreamCacheMemoryHandle::ResetMemoryUseInBytes(uint64 InMemoryUseInBytes)
```

AST · строки 24–37

```
26 Если (MemoryUseInBytes != 0)
28   Вызывает IStreamingManager::Get().GetAudioStreamingManager().RemoveMemoryCountedFeature(*this)
31 Записывает в MemoryUseInBytes значение InMemoryUseInBytes
33 Если (MemoryUseInBytes != 0)
35   Вызывает IStreamingManager::Get().GetAudioStreamingManager().AddMemoryCountedFeature(*this)
```

<a id="sym-1317928"></a>

## FAsyncStreamDerivedChunkWorker::FAsyncStreamDerivedChunkWorker

Source/Runtime/Engine/Private/AudioStreaming.cpp, строка 39 · function

```
FAsyncStreamDerivedChunkWorker::FAsyncStreamDerivedChunkWorker(const FString & InDerivedDataKey,void * InDestChunkData,int32 InChunkSize,FThreadSafeCounter * InThreadSafeCounter,TFunction<void (bool)> InOnLoadCompleted)
```

AST · строки 39–53

```
46 Инициализирует — : DerivedDataKey(InDerivedDataKey) , DestChunkData(InDestChunkData) , ExpectedChunkSize(InChunkSize) , bRequestFailed(false) , ThreadSafeCounter(InThreadSafeCounter) , OnLoadCompleted(InOnLoadCompleted)
52 Пустое тело функции.
```

<a id="sym-1317929"></a>

## FAsyncStreamDerivedChunkWorker::DoWork

Source/Runtime/Engine/Private/AudioStreaming.cpp, строка 56 · function

```
void FAsyncStreamDerivedChunkWorker::DoWork()
```

AST · строки 56–85

```
58 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FAsyncStreamDerivedChunkWorker::DoWork"), STAT_AsyncStreamDerivedChunkWorker_DoWork, STATGROUP_StreamingDetails)
60 Вызывает UE_LOGF(LogAudio, Verbose, "Start of ASync DDC Chunk read for key: %ls", *DerivedDataKey)
62 Объявляет — TArray<uint8> DerivedChunkData;
64 Если (GetDerivedDataCacheRef().GetSynchronous(*DerivedDataKey, DerivedChunkData, TEXTVIEW("Unknown Audio")))
66   Объявляет — FMemoryReader Ar(DerivedChunkData, true);
67   Объявляет — int32 ChunkSize = 0;
68   Объявляет — int32 AudioDataSize = 0;
69   Операция — Ar << ChunkSize
70   Операция — Ar << AudioDataSize
73   Вызывает checkf(AudioDataSize == ExpectedChunkSize || ChunkSize == ExpectedChunkSize, TEXT("Neither the padded chunk size (%d) nor the actual audio data size (%d) was equivalent to the ExpectedSize(%d)"), ChunkSize, AudioDataSize, ExpectedChunkSize)
74   Вызывает Ar.Serialize(DestChunkData, ExpectedChunkSize)
76 Иначе
78   Записывает в bRequestFailed значение true
80 Вызывает FPlatformMisc::MemoryBarrier()
81 Вызывает ThreadSafeCounter->Decrement()
83 Вызывает OnLoadCompleted(bRequestFailed)
84 Вызывает UE_LOGF(LogAudio, Verbose, "End of Async DDC Chunk Load. DDC Key: %ls", *DerivedDataKey)
```

<a id="sym-1317930"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioStreamCaching)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1317931"></a>

## __anona7c614680102

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 182 · function

```
__anona7c614680102()
```

Лямбда AST · строки 182–187

```
181 Захват лямбды — []
183 Объявляет — static constexpr uint64 NumBytesToFree = TNumericLimits<uint64>::Max() / 2;
184 Объявляет — uint64 NumBytesFreed = IStreamingManager::Get().GetAudioStreamingManager().TrimMemory(NumBytesToFree);
186 Вызывает UE_LOGF(LogAudioStreamCaching, Display, "Audio Cache Flushed! %f megabytes free.", NumBytesFreed / (1024.0 * 1024.0))
```

<a id="sym-1317932"></a>

## LexToString

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 191 · function

```
const TCHAR * LexToString(const EAsyncIOPriorityAndFlags In)
```

AST · строки 191–205

```
193 Операция — #define CASE_TO_STRING(X) case X: return TEXT(#X)
194 Выбор ветви — switch (In & AIOP_PRIORITY_MASK)
196   Вызывает CASE_TO_STRING(AIOP_MIN)
197   Вызывает CASE_TO_STRING(AIOP_Low)
198   Вызывает CASE_TO_STRING(AIOP_BelowNormal)
199   Вызывает CASE_TO_STRING(AIOP_Normal)
200   Вызывает CASE_TO_STRING(AIOP_High)
201   Вызывает CASE_TO_STRING(AIOP_CriticalPath)
202   Ветка default
202     Возвращает TEXT("Unknown")
204 Операция — #undef CASE_TO_STRING
```

<a id="sym-1317933"></a>

## ToIoPriority

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 207 · function

```
EAsyncIOPriorityAndFlags ToIoPriority(const int32 InValue)
```

AST · строки 207–219

```
209 Выбор ветви — switch (InValue)
211   Ветка 4
211     Возвращает AIOP_MIN
212   Ветка 3
212     Возвращает AIOP_Low
213   Ветка 2
213     Возвращает AIOP_BelowNormal
214   Ветка 1
214     Возвращает AIOP_Normal
215   Ветка 0
215     Возвращает AIOP_High
216   Ветка default
216     Выходит из ближайшего цикла или switch — break;
218 Возвращает AIOP_High
```

<a id="sym-1317934"></a>

## AddLoadCounters

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 221 · function

```
void AddLoadCounters(const EAsyncIOPriorityAndFlags InPriorityAndFlags,const int32 InValue)
```

AST · строки 221–238

```
223 Объявляет — const EAsyncIOPriorityAndFlags Priority = InPriorityAndFlags & AIOP_PRIORITY_MASK;
224 Объявляет — const EAsyncIOPriorityAndFlags ReadPriority = ToIoPriority(ReadRequestPriorityCVar);
225 Объявляет — const EAsyncIOPriorityAndFlags PlaybackPriority = ToIoPriority(PlaybackRequestPriorityCVar);
227 Если (ReadPriority == Priority)
229   Вызывает TRACE_COUNTER_ADD(AudioStreamCache_Loads_Request, InValue)
232 Если (PlaybackPriority == Priority)
234   Вызывает TRACE_COUNTER_ADD(AudioStreamCache_Loads_Playback, InValue)
237 Вызывает TRACE_COUNTER_ADD(AudioStreamCache_Loads, InValue)
```

<a id="sym-1317935"></a>

## __anona7c614680202

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 245 · function

```
__anona7c614680202(const TArray< FString >& Args)
```

Лямбда AST · строки 245–276

```
244 Захват лямбды — []
246 Если (Args.Num() < 1)
248   Завершает вызов без значения
251 Объявляет — const float InMB = FCString::Atof(*Args[0]);
253 Если (InMB <= 0.0f)
255   Завершает вызов без значения
258 Объявляет — static IConsoleVariable* StreamCacheSizeCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("au.streamcaching.StreamCacheSizeOverrideMB"));
259 Вызывает check(StreamCacheSizeCVar)
261 Объявляет — uint64 NewCacheSizeInBytes = ((uint64)(InMB * 1024)) * 1024;
262 Объявляет — uint64 OldCacheSizeInBytes = ((uint64)(StreamCacheSizeCVar->GetFloat() * 1024)) * 1024;
267 Если (NewCacheSizeInBytes < OldCacheSizeInBytes)
269   Объявляет — uint64 NumBytesToFree = OldCacheSizeInBytes - NewCacheSizeInBytes;
270   Вызывает IStreamingManager::Get().GetAudioStreamingManager().TrimMemory(NumBytesToFree)
273 Вызывает StreamCacheSizeCVar->Set(InMB)
275 Вызывает UE_LOGF(LogAudioStreamCaching, Display, "Audio Cache Shrunk! Now set to be %f MB.", InMB)
```

<a id="sym-1317936"></a>

## __anona7c614680302

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 284 · function

```
__anona7c614680302()
```

Лямбда AST · строки 284–288

```
283 Захват лямбды — []
285 Вызывает IStreamingManager::Get().GetAudioStreamingManager().SetProfilingMode(true)
287 Вызывает UE_LOGF(LogAudioStreamCaching, Display, "Enabled profiling mode on the audio stream cache.")
```

<a id="sym-1317937"></a>

## __anona7c614680402

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 296 · function

```
__anona7c614680402()
```

Лямбда AST · строки 296–300

```
295 Захват лямбды — []
297 Вызывает IStreamingManager::Get().GetAudioStreamingManager().SetProfilingMode(false)
299 Вызывает UE_LOGF(LogAudioStreamCaching, Display, "Disabled profiling mode on the audio stream cache.")
```

<a id="sym-1317938"></a>

## FAudioChunkCache::FChunkKey::FChunkKey

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 303 · function

```
FAudioChunkCache::FChunkKey::FChunkKey(const TSharedRef<const FSoundWaveData> & InSoundWave,uint32 InChunkIndex,uint32 InChunkRevision)
```

Границы Ctags · строки 303–316

```
314 Записывает в SoundWaveName значение InSoundWave->GetFName()
315 Записывает в ObjectKey значение InSoundWave->GetGUID()
```

<a id="sym-1317939"></a>

## FAudioChunkCache::FChunkKey::FChunkKey

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 318 · function

```
FAudioChunkCache::FChunkKey::FChunkKey(const FName & InSoundWaveName,const FGuid & InSoundWaveObjectKey,uint32 InChunkIndex,uint32 InChunkRevision)
```

Границы Ctags · строки 318–330

```
329 Пустое тело функции.
```

<a id="sym-1317940"></a>

## FAudioChunkCache::FChunkKey::operator ==

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 333 · function

```
bool FAudioChunkCache::FChunkKey::operator ==(const FChunkKey & Other) const
```

Границы Ctags · строки 333–340

```
335 Ветка препроцессора — #if WITH_EDITOR
336   Возвращает (SoundWaveName == Other.SoundWaveName) && (ObjectKey == Other.ObjectKey) && (ChunkIndex == Other.ChunkIndex) && (ChunkRevision == Other.ChunkRevision)
337   Ветка препроцессора — #else
338     Возвращает (SoundWaveName == Other.SoundWaveName) && (ObjectKey == Other.ObjectKey) && (ChunkIndex == Other.ChunkIndex)
```

<a id="sym-1317941"></a>

## FAudioChunkCache::FCacheElement::WaitForAsyncLoadCompletion

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 342 · function

```
void FAudioChunkCache::FCacheElement::WaitForAsyncLoadCompletion(bool bCancel)
```

Границы Ctags · строки 342–373

```
344 Ветка препроцессора — #if WITH_EDITORONLY_DATA
345   Если (DDCTask.IsValid() && !DDCTask->IsDone())
347     Если (bCancel)
349       Вызывает DDCTask->Cancel()
352     Вызывает DDCTask->EnsureCompletion(false)
356 Если (Read.IsPending())
358   Если (bCancel)
360     Вызывает Read.Cancel()
362   Иначе
364     Объявляет — static constexpr uint32 WaitTimeMs = 1000;
365     Цикл — for (int32 Attempt = 0; Attempt < 10 && Read.WaitFor(WaitTimeMs); Attempt++)
367       Вызывает UE_CLOGF(Attempt % 5 == 0, LogAudioStreamCaching, Warning, "Still Waiting for Sound: %ls:%i",*Key.SoundWaveName.ToString(), Key.ChunkIndex)
371   Записывает в Read значение {}
```

<a id="sym-1317942"></a>

## FAudioChunkCache::FCacheElement::IsBeingPlayed

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 376 · function

```
bool FAudioChunkCache::FCacheElement::IsBeingPlayed() const
```

Границы Ctags · строки 376–384

```
378 Объявляет — const int32 NumActiveConsumers = NumConsumers.GetValue();
382 Возвращает (NumActiveConsumers > 1) || (NumActiveConsumers && (DebugInfo.LoadingBehavior != ESoundWaveLoadingBehavior::RetainOnLoad))
```

<a id="sym-1317943"></a>

## FAudioChunkCache::FCacheElement::UpdateDebugInfoLoadingBehavior

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 386 · function

```
void FAudioChunkCache::FCacheElement::UpdateDebugInfoLoadingBehavior()
```

Границы Ctags · строки 386–400

```
388 Если (TSharedPtr<const FSoundWaveData> SoundWaveDataPtr = SoundWaveWeakPtr.Pin())
391   Записывает в DebugInfo.LoadingBehavior значение SoundWaveDataPtr->GetLoadingBehavior()
392   Записывает в DebugInfo.bLoadingBehaviorExternallyOverriden значение SoundWaveDataPtr->WasLoadingBehaviorOverridden()
394 Иначе
396   Записывает в DebugInfo.LoadingBehavior значение ESoundWaveLoadingBehavior::Uninitialized
397   Записывает в DebugInfo.bLoadingBehaviorExternallyOverriden значение false
398   Записывает в DebugInfo.bWaveDestroyed значение true
```

<a id="sym-1317944"></a>

## FAudioChunkCache::FCacheElement::GetNumChunks

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 403 · function

```
uint32 FAudioChunkCache::FCacheElement::GetNumChunks() const
```

Границы Ctags · строки 403–411

```
405 Если (TSharedPtr<const FSoundWaveData> SoundWaveDataPtr = SoundWaveWeakPtr.Pin())
407   Возвращает SoundWaveDataPtr->GetNumChunks()
410 Возвращает 0
```

<a id="sym-1317945"></a>

## FAudioChunkCache::FCacheElement::GetChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 413 · function

```
FStreamedAudioChunk * FAudioChunkCache::FCacheElement::GetChunk(uint32 InChunkIndex) const
```

Границы Ctags · строки 413–431

```
415 Объявляет — TSharedPtr<const FSoundWaveData> SoundWaveDataPtr = SoundWaveWeakPtr.Pin();
418 Если (ensure(SoundWaveDataPtr))
421   Вызывает checkf(SoundWaveDataPtr->GetLoadingBehavior() != ESoundWaveLoadingBehavior::ForceInline, TEXT("Calling GetNumChunks on a FSoundWaveProxy that is Force-Inlined is not allowed! SoundWave: %s - %s") , *SoundWaveDataPtr->GetFName().ToString(), EnumToString(SoundWaveDataPtr->GetLoadingBehavior()))
424   Если (ensureMsgf(InChunkIndex < (uint32)SoundWaveDataPtr->GetNumChunks(), TEXT("Attempt retrieve chunk %d when only %d exist on sound wave\"%s\"."), InChunkIndex, SoundWaveDataPtr->GetNumChunks(), *SoundWaveDataPtr->GetFName().ToString()))
426     Возвращает &SoundWaveDataPtr->GetChunk(InChunkIndex)
430 Возвращает nullptr
```

<a id="sym-1317946"></a>

## FAudioChunkCache::FCacheElement::IsChunkStale

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 434 · function

```
bool FAudioChunkCache::FCacheElement::IsChunkStale()
```

Границы Ctags · строки 434–442

```
436 Если (TSharedPtr<const FSoundWaveData> SoundWaveDataPtr = SoundWaveWeakPtr.Pin())
438   Возвращает !SoundWaveDataPtr.IsValid() || (SoundWaveDataPtr->GetCurrentChunkRevision() != Key.ChunkRevision)
441 Возвращает true
```

<a id="sym-1317947"></a>

## FAudioChunkCache::FCacheElement::ReleaseRetainedAudioOnSoundWave

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 445 · function

```
void FAudioChunkCache::FCacheElement::ReleaseRetainedAudioOnSoundWave()
```

Границы Ctags · строки 445–453

```
447 Если (TSharedPtr<const FSoundWaveData> SoundWaveDataPtr = SoundWaveWeakPtr.Pin())
449   Вызывает UE_CLOGF(WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - Release Retained Audio, chunk %d, ObjectKey=%ls", *WriteToString<128>(Key.SoundWaveName), Key.ChunkIndex, *WriteToString<40>(Key.ObjectKey))
450   Вызывает check(SoundWaveDataPtr.IsValid())
451   Вызывает SoundWaveDataPtr->ReleaseCompressedAudio()
```

<a id="sym-1317948"></a>

## FAudioChunkCache::FCacheElement::IsSoundWaveRetainingAudio

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 455 · function

```
bool FAudioChunkCache::FCacheElement::IsSoundWaveRetainingAudio() const
```

Границы Ctags · строки 455–462

```
457 Если (TSharedPtr<const FSoundWaveData> SoundWaveDataPtr = SoundWaveWeakPtr.Pin())
459   Возвращает SoundWaveDataPtr->IsRetainingAudio()
461 Возвращает false
```

<a id="sym-1317949"></a>

## FCachedAudioStreamingManager::FCachedAudioStreamingManager

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 465 · function

```
FCachedAudioStreamingManager::FCachedAudioStreamingManager(const FCachedAudioStreamingManagerParams & InitParams)
```

AST · строки 465–478

```
467 Вызывает LLM_SCOPE(ELLMTag::AudioStreamCache)
468 Вызывает checkf(InitParams.Caches.Num() > 0, TEXT("FCachedAudioStreamingManager should be initialized with dimensions for at least one cache."))
471 Перебор — for (const FCachedAudioStreamingManagerParams::FCacheDimensions& CacheDimensions : InitParams.Caches)
473   Вызывает CacheArray.Emplace(CacheDimensions.MaxChunkSize, CacheDimensions.NumElements, CacheDimensions.MaxMemoryInBytes)
477 Вызывает CacheArray.Sort()
```

<a id="sym-1317950"></a>

## FCachedAudioStreamingManager::~FCachedAudioStreamingManager

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 480 · function

```
FCachedAudioStreamingManager::~FCachedAudioStreamingManager()
```

AST · строки 480–482

```
481 Пустое тело функции.
```

<a id="sym-1317951"></a>

## FCachedAudioStreamingManager::UpdateResourceStreaming

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 484 · function

```
void FCachedAudioStreamingManager::UpdateResourceStreaming(float DeltaTime,bool bProcessEverything)
```

AST · строки 484–487

```
485 Пустое тело функции.
```

<a id="sym-1317952"></a>

## FCachedAudioStreamingManager::BlockTillAllRequestsFinished

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 489 · function

```
int32 FCachedAudioStreamingManager::BlockTillAllRequestsFinished(float TimeLimit,bool bLogResults)
```

AST · строки 489–500

```
491 Вызывает LLM_SCOPE(ELLMTag::AudioStreamCache)
494 Перебор — for (FAudioChunkCache& Cache : CacheArray)
496   Вызывает Cache.CancelAllPendingLoads()
499 Возвращает 0
```

<a id="sym-1317953"></a>

## FCachedAudioStreamingManager::CancelForcedResources

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 502 · function

```
void FCachedAudioStreamingManager::CancelForcedResources()
```

AST · строки 502–505

```
503 Пустое тело функции.
```

<a id="sym-1317954"></a>

## FCachedAudioStreamingManager::NotifyLevelChange

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 507 · function

```
void FCachedAudioStreamingManager::NotifyLevelChange()
```

AST · строки 507–510

```
508 Пустое тело функции.
```

<a id="sym-1317955"></a>

## FCachedAudioStreamingManager::SetDisregardWorldResourcesForFrames

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 512 · function

```
void FCachedAudioStreamingManager::SetDisregardWorldResourcesForFrames(int32 NumFrames)
```

AST · строки 512–515

```
513 Пустое тело функции.
```

<a id="sym-1317956"></a>

## FCachedAudioStreamingManager::AddLevel

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 517 · function

```
void FCachedAudioStreamingManager::AddLevel(class ULevel * Level)
```

AST · строки 517–520

```
518 Пустое тело функции.
```

<a id="sym-1317957"></a>

## FCachedAudioStreamingManager::RemoveLevel

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 522 · function

```
void FCachedAudioStreamingManager::RemoveLevel(class ULevel * Level)
```

AST · строки 522–525

```
523 Пустое тело функции.
```

<a id="sym-1317958"></a>

## FCachedAudioStreamingManager::NotifyLevelOffset

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 527 · function

```
void FCachedAudioStreamingManager::NotifyLevelOffset(class ULevel * Level,const FVector & Offset)
```

AST · строки 527–530

```
528 Пустое тело функции.
```

<a id="sym-1317959"></a>

## FCachedAudioStreamingManager::AddForceInlineSoundWave

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 532 · function

```
void FCachedAudioStreamingManager::AddForceInlineSoundWave(const TSharedRef<const FSoundWaveData> & SoundWave)
```

AST · строки 532–539

```
535 Если (ensure(CacheArray.Num() > 0))
537   Вызывает CacheArray[0].AddForceInlineSoundWave(SoundWave)
```

<a id="sym-1317960"></a>

## FCachedAudioStreamingManager::RemoveForceInlineSoundWave

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 541 · function

```
void FCachedAudioStreamingManager::RemoveForceInlineSoundWave(const TSharedRef<const FSoundWaveData> & SoundWave)
```

AST · строки 541–548

```
544 Если (ensure(CacheArray.Num() > 0))
546   Вызывает CacheArray[0].RemoveForceInlineSoundWave(SoundWave)
```

<a id="sym-1317961"></a>

## FCachedAudioStreamingManager::AddMemoryCountedFeature

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 550 · function

```
void FCachedAudioStreamingManager::AddMemoryCountedFeature(const FAudioStreamCacheMemoryHandle & Feature)
```

AST · строки 550–557

```
553 Если (ensure(CacheArray.Num() > 0))
555   Вызывает CacheArray[0].AddMemoryCountedFeature(Feature)
```

<a id="sym-1317962"></a>

## FCachedAudioStreamingManager::RemoveMemoryCountedFeature

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 559 · function

```
void FCachedAudioStreamingManager::RemoveMemoryCountedFeature(const FAudioStreamCacheMemoryHandle & Feature)
```

AST · строки 559–566

```
562 Если (ensure(CacheArray.Num() > 0))
564   Вызывает CacheArray[0].RemoveMemoryCountedFeature(Feature)
```

<a id="sym-1317963"></a>

## FCachedAudioStreamingManager::HandleStarvation

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 568 · function

```
void FCachedAudioStreamingManager::HandleStarvation(const TSharedRef<const FSoundWaveData> & SoundWaveData,const uint32 ChunkIndex,const uint32 InBytesProduced,const uint32 InBytesExpected)
```

AST · строки 568–575

```
571 Если (FAudioChunkCache* Cache = GetCacheForWave(SoundWaveData))
573   Вызывает Cache->HandleStarvation(SoundWaveData, ChunkIndex, InBytesProduced, InBytesExpected)
```

<a id="sym-1317964"></a>

## FCachedAudioStreamingManager::GetLoadedChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 577 · function

```
FAudioChunkHandle FCachedAudioStreamingManager::GetLoadedChunk(const TSharedRef<const FSoundWaveData> & SoundWaveData,uint32 ChunkIndex,bool bBlockForLoad,bool bForImmediatePlayback) const
```

AST с фрагментами · строки 577–646

```
579 Вызывает LLM_SCOPE(ELLMTag::AudioStreamCache)
580 Обновляет bBlockForLoad операцией |= с (ForceBlockForLoadCVar != 0)
583 Объявляет — FAudioChunkCache* Cache = GetCacheForWave(SoundWaveData);
584 Если (Cache)
587   Вызывает checkf(ChunkIndex != 0, TEXT("Decoder tried to access the zeroth chunk through the streaming manager. Use USoundWave::GetZerothChunk() instead."))
589   Объявляет — FAudioChunkCache::FChunkKey ChunkKey( SoundWaveData , ChunkIndex #if WITH_EDITOR , (uint32)SoundWaveData->GetCurrentChunkRevision() #endif );
597   Если (!FAudioChunkCache::DoesKeyContainValidChunkIndex(ChunkKey, *SoundWaveData))
599     Вызывает UE_LOGF(LogAudioStreamCaching, Warning, "Invalid Chunk Index %d Requested for Wave %ls!", ChunkIndex, *SoundWaveData->GetFName().ToString())
600     Возвращает FAudioChunkHandle()
604   Объявляет — uint64 LookupIDForChunk = Cache->GetCacheLookupIDForChunk(ChunkKey);
605   Объявляет — TArrayView<uint8> LoadedChunk = Cache->GetChunk(ChunkKey, SoundWaveData, bBlockForLoad, (bForImmediatePlayback || bBlockForLoad), LookupIDForChunk);
608   Вызывает UE_CLOGF(bBlockForLoad && !LoadedChunk.GetData(), LogAudioStreamCaching, Display, "Synchronous load of chunk index %d for SoundWave %ls failed to return any data. Likely because the cache was blown.", ChunkIndex, *SoundWaveData->GetFName().ToString())
611   Вызывает Cache->SetCacheLookupIDForChunk(ChunkKey, LookupIDForChunk)
613   Вызывает UE_CLOGF(!bBlockForLoad && !LoadedChunk.GetData(), LogAudioStreamCaching, Verbose, "GetLoadedChunk called for chunk index %d of SoundWave %ls when audio was not loaded yet. This will result in latency.", ChunkIndex, *SoundWaveData->GetFName().ToString())
616   Объявляет — const int32 NextChunk = GetNextChunkIndex(SoundWaveData, ChunkIndex);
618   Если (NextChunk != INDEX_NONE)
620     Объявляет — FAudioChunkCache::FChunkKey NextChunkKey( SoundWaveData , ((uint32)NextChunk) #if WITH_EDITOR , (uint32)SoundWaveData->GetCurrentChunkRevision() #endif );
628     Объявляет — const uint64 LookupIDForNextChunk = Cache->AddOrTouchChunk(NextChunkKey, SoundWaveData, [](EAudioChunkLoadResult) {}, ENamedThreads::AnyThread, bForImmediatePlayback);
629     Если (LookupIDForNextChunk == InvalidAudioStreamCacheLookupID)
631       Вызывает UE_LOG(LogAudioStreamCaching, Warning, TEXT("Failed to add follow-up chunk for %s. This should not happen with our current TrimMemory() logic"), *SoundWaveData->GetFName().ToString())
633     Иначе
635       Вызывает Cache->SetCacheLookupIDForChunk(NextChunkKey, LookupIDForNextChunk)
639   Возвращает BuildChunkHandle(LoadedChunk.GetData(), LoadedChunk.Num(), SoundWaveData, SoundWaveData->GetFName(), ChunkIndex, LookupIDForChunk)
641 Иначе
643   Вызывает ensureMsgf(false, TEXT("Failed to find cache for wave %s. Are you sure this is a streaming wave?"), *SoundWaveData->GetFName().ToString())
644   Возвращает FAudioChunkHandle()
```

<a id="sym-1317965"></a>

## FCachedAudioStreamingManager::GetLoadedChunk::__anona7c614680502

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 628 · function

```
FCachedAudioStreamingManager::GetLoadedChunk::__anona7c614680502(EAudioChunkLoadResult)
```

Лямбда AST · строки 628–628

```
628 Захват лямбды — []
628 Пустое тело функции.
```

<a id="sym-1317966"></a>

## FCachedAudioStreamingManager::GetCacheForWave

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 648 · function

```
FAudioChunkCache * FCachedAudioStreamingManager::GetCacheForWave(const TSharedRef<const FSoundWaveData> & InSoundWave) const
```

AST · строки 648–662

```
650 Вызывает LLM_SCOPE(ELLMTag::AudioStreamCache)
653 Если (InSoundWave->GetNumChunks() > 1)
655   Объявляет — const int32 SoundWaveChunkSize = InSoundWave->GetChunk(1).AudioDataSize;
656   Возвращает GetCacheForChunkSize(SoundWaveChunkSize)
658 Иначе
660   Возвращает nullptr
```

<a id="sym-1317967"></a>

## FCachedAudioStreamingManager::GetCacheForChunkSize

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 664 · function

```
FAudioChunkCache * FCachedAudioStreamingManager::GetCacheForChunkSize(uint32 InChunkSize) const
```

AST · строки 664–682

```
666 Вызывает LLM_SCOPE(ELLMTag::AudioStreamCache)
668 Цикл — for (int32 CacheIndex = 0; CacheIndex < CacheArray.Num(); CacheIndex++)
670   Вызывает check(CacheArray[CacheIndex].MaxChunkSize >= 0)
671   Если (InChunkSize <= ((uint32)CacheArray[CacheIndex].MaxChunkSize))
673     Возвращает const_cast<FAudioChunkCache*>(&CacheArray[CacheIndex])
680 Вызывает ensureMsgf(false, TEXT("Chunks in SoundWave are too large: %d bytes"), InChunkSize)
681 Возвращает nullptr
```

<a id="sym-1317968"></a>

## FCachedAudioStreamingManager::GetNextChunkIndex

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 684 · function

```
int32 FCachedAudioStreamingManager::GetNextChunkIndex(const TSharedRef<const FSoundWaveData> & InSoundWaveData,uint32 InCurrentChunkIndex)
```

AST · строки 684–708

```
686 Вызывает LLM_SCOPE(ELLMTag::AudioStreamCache)
691 Объявляет — const int32 NumChunksTotal = InSoundWaveData->GetNumChunks();
692 Если (NumChunksTotal <= 2)
696   Возвращает INDEX_NONE
698 Иначе
698   Если (InCurrentChunkIndex == (NumChunksTotal - 1))
701     Возвращает 1
703   Иначе
706     Возвращает InCurrentChunkIndex + 1
```

<a id="sym-1317969"></a>

## FCachedAudioStreamingManager::AddReferenceToChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 710 · function

```
void FCachedAudioStreamingManager::AddReferenceToChunk(const FAudioChunkHandle & InHandle)
```

AST с фрагментами · строки 710–726

```
712 Вызывает LLM_SCOPE(ELLMTag::AudioStreamCache)
713 Объявляет — FAudioChunkCache* Cache = GetCacheForChunkSize(InHandle.CachedDataNumBytes);
714 Вызывает check(Cache)
716 Объявляет — const FAudioChunkCache::FChunkKey ChunkKey( InHandle.CorrespondingWaveName , InHandle.CorrespondingWaveGuid , ((uint32)InHandle.ChunkIndex) #if WITH_EDITOR , InHandle.ChunkRevision #endif );
725 Вызывает Cache->AddNewReferenceToChunk(ChunkKey)
```

<a id="sym-1317970"></a>

## FCachedAudioStreamingManager::RemoveReferenceToChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 728 · function

```
void FCachedAudioStreamingManager::RemoveReferenceToChunk(const FAudioChunkHandle & InHandle)
```

AST с фрагментами · строки 728–744

```
730 Вызывает LLM_SCOPE(ELLMTag::AudioStreamCache)
731 Объявляет — FAudioChunkCache* Cache = GetCacheForChunkSize(InHandle.CachedDataNumBytes);
732 Вызывает check(Cache)
734 Объявляет — const FAudioChunkCache::FChunkKey ChunkKey( InHandle.CorrespondingWaveName , InHandle.CorrespondingWaveGuid , ((uint32)InHandle.ChunkIndex) #if WITH_EDITOR , InHandle.ChunkRevision #endif );
743 Вызывает Cache->RemoveReferenceToChunk(ChunkKey)
```

<a id="sym-1317971"></a>

## FCachedAudioStreamingManager::RequestChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 746 · function

```
bool FCachedAudioStreamingManager::RequestChunk(const TSharedRef<const FSoundWaveData> & SoundWaveData,uint32 ChunkIndex,TFunction<void (EAudioChunkLoadResult)> OnLoadCompleted,ENamedThreads::Type ThreadToCallOnLoadCompletedOn,bool bForImmediatePlayback)
```

AST с фрагментами · строки 746–775

```
748 Вызывает LLM_SCOPE(ELLMTag::AudioStreamCache)
749 Объявляет — FAudioChunkCache* Cache = GetCacheForWave(SoundWaveData);
751 Если (Cache)
753   Объявляет — FAudioChunkCache::FChunkKey ChunkKey( SoundWaveData , ChunkIndex #if WITH_EDITOR , (uint32)SoundWaveData->GetCurrentChunkRevision() #endif );
761   Объявляет — uint64 LookupIDForChunk = Cache->AddOrTouchChunk(ChunkKey, SoundWaveData, OnLoadCompleted, ThreadToCallOnLoadCompletedOn, bForImmediatePlayback);
764   Вызывает Cache->SetCacheLookupIDForChunk(ChunkKey, LookupIDForChunk)
765   Возвращает LookupIDForChunk != InvalidAudioStreamCacheLookupID
767 Иначе
773   Возвращает false
```

<a id="sym-1317972"></a>

## FAudioChunkCache::FAudioChunkCache

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 777 · function

```
FAudioChunkCache::FAudioChunkCache(uint32 InMaxChunkSize,uint32 NumChunks,uint64 InMemoryLimitInBytes)
```

AST · строки 777–800

```
778 Инициализирует — : MaxChunkSize(InMaxChunkSize) , MostRecentElement(nullptr) , LeastRecentElement(nullptr) , ChunksInUse(0) , MemoryCounterBytes(0) , MemoryLimitBytes(InMemoryLimitInBytes) , ForceInlineMemoryCounterBytes(0) , FeatureMemoryCounterBytes(0) , bLogCacheMisses(false)
788 Вызывает check(NumChunks > 0)
789 Вызывает CachePool.Reset(NumChunks)
790 Цикл — for (uint32 Index = 0; Index < NumChunks; Index++)
792   Вызывает CachePool.Emplace(Index)
794 Вызывает CacheOverflowCount.Set(0)
796 Если (MemoryLimitBytes == 0)
798   Вызывает UE_LOGF(LogAudioStreamCaching, Display, "Audio stream cache size is 0 bytes. Audio will not play. To resolve this issue, set \'CacheSizeKB\' to a non-zero value.")
```

<a id="sym-1317973"></a>

## FAudioChunkCache::~FAudioChunkCache

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 802 · function

```
FAudioChunkCache::~FAudioChunkCache()
```

AST · строки 802–811

```
804 Вызывает LLM_SCOPE(ELLMTag::AudioStreamCache)
806 Вызывает CancelAllPendingLoads()
809 Вызывает CachePool.Reset()
810 Вызывает check(NumberOfLoadsInFlight.GetValue() == 0)
```

<a id="sym-1317974"></a>

## FAudioChunkCache::AddOrTouchChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 813 · function

```
uint64 FAudioChunkCache::AddOrTouchChunk(const FChunkKey & InKey,const TSharedPtr<FSoundWaveData> & InSoundWaveData,TFunction<void (EAudioChunkLoadResult)> OnLoadCompleted,ENamedThreads::Type CallbackThread,bool bNeededForPlayback)
```

AST · строки 813–824

```
815 Если (!InSoundWaveData.IsValid())
817   Вызывает ExecuteOnLoadCompleteCallback(EAudioChunkLoadResult::ChunkOutOfBounds, OnLoadCompleted, CallbackThread)
818   Возвращает InvalidAudioStreamCacheLookupID
821 Объявляет — TSharedRef<const FSoundWaveData> SoundWaveDataRef = InSoundWaveData.ToSharedRef();
823 Возвращает AddOrTouchChunk(InKey, SoundWaveDataRef, OnLoadCompleted, CallbackThread, bNeededForPlayback)
```

<a id="sym-1317975"></a>

## FAudioChunkCache::AddOrTouchChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 826 · function

```
uint64 FAudioChunkCache::AddOrTouchChunk(const FChunkKey & InKey,const TSharedRef<const FSoundWaveData> & InSoundWaveData,TFunction<void (EAudioChunkLoadResult)> OnLoadCompleted,ENamedThreads::Type CallbackThread,bool bNeededForPlayback)
```

AST · строки 826–925

```
829 Если (!FMath::IsNearlyZero(StreamCacheSizeOverrideMBCVar) && StreamCacheSizeOverrideMBCVar > 0.0f)
831   Записывает в MemoryLimitBytes значение ((uint64)(StreamCacheSizeOverrideMBCVar * 1024)) * 1024
834 Если (!DoesKeyContainValidChunkIndex(InKey, *InSoundWaveData))
836   Вызывает ensure(false)
837   Вызывает ExecuteOnLoadCompleteCallback(EAudioChunkLoadResult::ChunkOutOfBounds, OnLoadCompleted, CallbackThread)
838   Возвращает InvalidAudioStreamCacheLookupID
841 Объявляет — FScopeLock ScopeLock(&CacheMutationCriticalSection.Get());
843 Объявляет — FCacheElement* FoundElement = FindElementForKey(InKey);
844 Если (FoundElement)
846   Вызывает TouchElement(FoundElement)
847   Если (FoundElement->Read.IsPending())
850     Объявляет — const EAsyncIOPriorityAndFlags Priority = GetAsyncPriorityForChunk(InKey, bNeededForPlayback);
851     Если (FoundElement->Priority < Priority)
853       Вызывает UE_CLOGF(FoundElement->WantsFilteredLogging(), LogAudioStreamCaching, Verbose, "[%ls] - Bumping priority of existing read, now we're in playback), chunk %d, ObjectKey=%ls", *WriteToString<128>(FoundElement->Key.SoundWaveName), FoundElement->Key.ChunkIndex, *WriteToString<40>(FoundElement->Key.ObjectKey))
857       Вызывает FoundElement->Read.UpdatePriority(Priority)
858       Записывает в FoundElement->Priority значение Priority
862   Если (FoundElement->bIsLoaded)
864     Вызывает ExecuteOnLoadCompleteCallback(EAudioChunkLoadResult::AlreadyLoaded, OnLoadCompleted, CallbackThread)
867   Вызывает UE_CLOGF(FoundElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - AddOrTouchChunk(found), chunk %d, ObjectKey=%ls", *WriteToString<128>(FoundElement->Key.SoundWaveName), FoundElement->Key.ChunkIndex, *WriteToString<40>(FoundElement->Key.ObjectKey))
869   Ветка препроцессора — #if DEBUG_STREAM_CACHE
870     Операция — FoundElement->DebugInfo.NumTimesTouched++
872     Вызывает FoundElement->UpdateDebugInfoLoadingBehavior()
875   Возвращает FoundElement->CacheLookupID
877 Иначе
879   Объявляет — FCacheElement* CacheElement = InsertChunk(InKey, InSoundWaveData);
881   Если (!CacheElement)
883     Вызывает ExecuteOnLoadCompleteCallback(EAudioChunkLoadResult::CacheBlown, OnLoadCompleted, CallbackThread)
884     Возвращает InvalidAudioStreamCacheLookupID
887   Ветка препроцессора — #if DEBUG_STREAM_CACHE
888     Записывает в CacheElement->DebugInfo.bWasCacheMiss значение bNeededForPlayback
889     Вызывает CacheElement->UpdateDebugInfoLoadingBehavior()
891   Если (const FStreamedAudioChunk* Chunk = CacheElement->GetChunk(InKey.ChunkIndex))
893     Объявляет — int32 ChunkDataSize = Chunk->AudioDataSize;
895     Объявляет — const uint64 MemoryUsageBytes = GetCurrentMemoryUsageBytes() + ChunkDataSize;
896     Если (TrimCacheWhenOverBudgetCVar != 0 && MemoryUsageBytes > MemoryLimitBytes)
898       Объявляет — uint64 MemoryToTrim = 0;
899       Если (MemoryLimitTrimPercentageCVar > 0.0f)
901         Записывает в MemoryToTrim значение MemoryLimitBytes * FMath::Min(MemoryLimitTrimPercentageCVar, 1.0f)
903       Иначе
905         Записывает в MemoryToTrim значение MemoryUsageBytes - MemoryLimitBytes
908       Вызывает TrimMemory(MemoryToTrim, true)
912   Вызывает KickOffAsyncLoad(CacheElement, InKey, OnLoadCompleted, CallbackThread, bNeededForPlayback)
914   Если (bNeededForPlayback && (bLogCacheMisses || AlwaysLogCacheMissesCVar))
917     Объявляет — const uint32 TotalNumChunksInWave = CacheElement->GetNumChunks();
919     Объявляет — FCacheMissInfo CacheMissInfo = { InKey.SoundWaveName, InKey.ChunkIndex, TotalNumChunksInWave, false };
920     Вызывает CacheMissQueue->Enqueue(MoveTemp(CacheMissInfo))
923   Возвращает CacheElement->CacheLookupID
```

<a id="sym-1317976"></a>

## FAudioChunkCache::GetChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 927 · function

```
TArrayView<uint8> FAudioChunkCache::GetChunk(const FChunkKey & InKey,const TSharedPtr<FSoundWaveData> & InSoundWavePtr,bool bBlockForLoadCompletion,bool bNeededForPlayback,uint64 & OutCacheOffset)
```

AST · строки 927–936

```
929 Если (ensure(InSoundWavePtr.IsValid()))
931   Объявляет — TSharedRef<const FSoundWaveData> SoundWaveDataRef = InSoundWavePtr.ToSharedRef();
932   Возвращает GetChunk(InKey, SoundWaveDataRef, bBlockForLoadCompletion, bNeededForPlayback, OutCacheOffset)
935 Возвращает {}
```

<a id="sym-1317977"></a>

## FAudioChunkCache::GetChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 938 · function

```
TArrayView<uint8> FAudioChunkCache::GetChunk(const FChunkKey & InKey,const TSharedRef<const FSoundWaveData> & InSoundWavePtr,bool bBlockForLoadCompletion,bool bNeededForPlayback,uint64 & OutCacheOffset)
```

AST · строки 938–1060

```
940 Объявляет — FScopeLock ScopeLock(&CacheMutationCriticalSection.Get());
941 Объявляет — FCacheElement* FoundElement = FindElementForKey(InKey);
942 Если (FoundElement)
944   Вызывает UE_CLOGF(FoundElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - GetChunk(found), chunk %d, ObjectKey=%ls", *WriteToString<128>(FoundElement->Key.SoundWaveName), FoundElement->Key.ChunkIndex, *WriteToString<40>(FoundElement->Key.ObjectKey))
945   Записывает в OutCacheOffset значение FoundElement->CacheLookupID
946   Вызывает TouchElement(FoundElement)
947   Если (FoundElement->IsLoadInProgress())
949     Если (bBlockForLoadCompletion)
951       Вызывает FoundElement->WaitForAsyncLoadCompletion(false)
953     Иначе
955       Возвращает TArrayView<uint8>()
961   Вызывает check(FoundElement->NumConsumers.GetValue() >= 0)
962   Вызывает FoundElement->NumConsumers.Increment()
963   Возвращает TArrayView<uint8>(FoundElement->ChunkData, FoundElement->ChunkDataSize)
965 Иначе
968   Записывает в FoundElement значение InsertChunk(InKey, InSoundWavePtr)
969   Если (!FoundElement)
971     Записывает в OutCacheOffset значение InvalidAudioStreamCacheLookupID
972     Вызывает UE_LOGF(LogAudioStreamCaching, Display, "GetChunk failed to find an available chunk slot in the cache, likely because the cache is blown.")
973     Возвращает TArrayView<uint8>()
976   Записывает в OutCacheOffset значение FoundElement->CacheLookupID
982   Ветка препроцессора — #if WITH_EDITORONLY_DATA
983     Записывает в bBlockForLoadCompletion значение false
986   Если (bBlockForLoadCompletion)
988     Если (FStreamedAudioChunk* Chunk = FoundElement->GetChunk(InKey.ChunkIndex))
990       Вызывает UE_CLOGF(FoundElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - GetChunk(blocking, hit), chunk %d, ObjectKey=%ls", *WriteToString<128>(FoundElement->Key.SoundWaveName), FoundElement->Key.ChunkIndex, *WriteToString<40>(FoundElement->Key.ObjectKey))
992       Объявляет — int32 ChunkAudioDataSize = Chunk->AudioDataSize;
993       Ветка препроцессора — #if DEBUG_STREAM_CACHE
994         Объявляет — const float SampleRate = InSoundWavePtr->GetSampleRate();
995         Объявляет — const int32 NumChunks = FoundElement->GetNumChunks();
996         Объявляет — const uint32 OffsetInFrames = Chunk->SeekOffsetInAudioFrames;
997         Записывает в FoundElement->DebugInfo.OffsetInSeconds значение OffsetInFrames != INDEX_NONE ? OffsetInFrames / SampleRate : -1.f
998         Записывает в FoundElement->DebugInfo.NumTotalChunks значение NumChunks - 1
999         Записывает в FoundElement->DebugInfo.TimeLoadStartedCycles значение FPlatformTime::Cycles64()
1000         Записывает в FoundElement->DebugInfo.TimeLoadEndedCycles значение FoundElement->DebugInfo.TimeLoadStartedCycles
1001         Записывает в FoundElement->DebugInfo.TimeToLoadMs значение 0
1003       Обновляет *MemoryCounterBytes операцией -= с FoundElement->ChunkDataSize
1006       Вызывает LLM_SCOPE(ELLMTag::AudioStreamCacheCompressedData)
1009       Записывает в FoundElement->ChunkData значение (uint8*)FMemory::Realloc(FoundElement->ChunkData, ChunkAudioDataSize)
1010       Объявляет — void* DataDestPtr = FoundElement->ChunkData;
1011       Объявляет — const bool Result = Chunk->GetCopy(&DataDestPtr);
1013       Если (!Result)
1015         Вызывает UE_LOGF(LogAudioStreamCaching, Warning, "Failed to retrieve chunk data from Bulk Data for soundwave: %ls", *InKey.SoundWaveName.ToString())
1016         Возвращает TArrayView<uint8>()
1020       Обновляет *MemoryCounterBytes операцией += с ChunkAudioDataSize
1023       Записывает в FoundElement->Key значение InKey
1024       Записывает в FoundElement->ChunkDataSize значение ChunkAudioDataSize
1025       Записывает в FoundElement->bIsLoaded значение true
1028       Если (ensureMsgf(FoundElement->NumConsumers.GetValue() >= 0, TEXT("NumConsumers was negative for FoundElement. Reseting to 1")))
1030         Вызывает FoundElement->NumConsumers.Increment()
1032       Иначе
1034         Вызывает FoundElement->NumConsumers.Set(1)
1037       Возвращает TArrayView<uint8>(FoundElement->ChunkData, ChunkAudioDataSize)
1039     Иначе
1041       Вызывает UE_LOGF(LogAudioStreamCaching, Error, "Failed to get chunk %d from soundwave: %ls", InKey.ChunkIndex, *InKey.SoundWaveName.ToString())
1044   Иначе
1046     Вызывает KickOffAsyncLoad(FoundElement, InKey, [](EAudioChunkLoadResult InResult) {}, ENamedThreads::AnyThread, bNeededForPlayback)
1049   Если (bLogCacheMisses && !bBlockForLoadCompletion)
1052     Объявляет — const uint32 TotalNumChunksInWave = FoundElement->GetNumChunks();
1053     Объявляет — FCacheMissInfo CacheMissInfo = { InKey.SoundWaveName, InKey.ChunkIndex, TotalNumChunksInWave, false };
1054     Вызывает CacheMissQueue->Enqueue(MoveTemp(CacheMissInfo))
1058   Возвращает TArrayView<uint8>()
```

<a id="sym-1317978"></a>

## FAudioChunkCache::GetChunk::__anona7c614680602

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1046 · function

```
FAudioChunkCache::GetChunk::__anona7c614680602(EAudioChunkLoadResult InResult)
```

Лямбда AST · строки 1046–1046

```
1046 Захват лямбды — []
1046 Пустое тело функции.
```

<a id="sym-1317979"></a>

## FAudioChunkCache::AddNewReferenceToChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1062 · function

```
void FAudioChunkCache::AddNewReferenceToChunk(const FChunkKey & InKey)
```

AST · строки 1062–1072

```
1064 Объявляет — FScopeLock ScopeLock(&CacheMutationCriticalSection.Get());
1065 Объявляет — FCacheElement* FoundElement = FindElementForKey(InKey);
1066 Если (ensure(FoundElement))
1069   Вызывает check(FoundElement->NumConsumers.GetValue() >= 0)
1070   Вызывает FoundElement->NumConsumers.Increment()
```

<a id="sym-1317980"></a>

## FAudioChunkCache::RemoveReferenceToChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1074 · function

```
void FAudioChunkCache::RemoveReferenceToChunk(const FChunkKey & InKey)
```

AST · строки 1074–1084

```
1076 Объявляет — FScopeLock ScopeLock(&CacheMutationCriticalSection.Get());
1077 Объявляет — FCacheElement* FoundElement = FindElementForKey(InKey);
1078 Если (ensure(FoundElement))
1081   Вызывает check(FoundElement->NumConsumers.GetValue() >= 1)
1082   Вызывает FoundElement->NumConsumers.Decrement()
```

<a id="sym-1317981"></a>

## FAudioChunkCache::ClearCache

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1086 · function

```
void FAudioChunkCache::ClearCache()
```

AST · строки 1086–1104

```
1088 Объявляет — FScopeLock ScopeLock(&CacheMutationCriticalSection.Get());
1089 Объявляет — const uint32 NumChunks = CachePool.Num();
1091 Вызывает UE_LOGF(LogAudioStreamCaching, Verbose, "Clearing Cache")
1093 Вызывает CachePool.Reset(NumChunks)
1094 Вызывает check(NumberOfLoadsInFlight.GetValue() == 0)
1096 Цикл — for (uint32 Index = 0; Index < NumChunks; Index++)
1098   Вызывает CachePool.Emplace(Index)
1101 Записывает в MostRecentElement значение nullptr
1102 Записывает в LeastRecentElement значение nullptr
1103 Записывает в ChunksInUse значение 0
```

<a id="sym-1317982"></a>

## FAudioChunkCache::AddForceInlineSoundWave

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1106 · function

```
void FAudioChunkCache::AddForceInlineSoundWave(const TSharedRef<const FSoundWaveData> & InSoundWaveData)
```

AST · строки 1106–1157

```
1108 Вызывает ensureMsgf(InSoundWaveData->GetLoadingBehavior() == ESoundWaveLoadingBehavior::ForceInline, TEXT("AudioStreamingCache::AddForceInlineSoundWave: Attempted to add SoundWave not set to ForceInline: %s"), *InSoundWaveData->GetFName().ToString())
1111 Если (InSoundWaveData->GetLoadingBehavior() != ESoundWaveLoadingBehavior::ForceInline)
1113   Завершает вызов без значения
1116 Объявляет — FName Format = InSoundWaveData->GetRuntimeFormat();
1117 Объявляет — FByteBulkData* Data = InSoundWaveData->GetCompressedData(Format);
1118 Объявляет — int64 MemoryCount = Data ? Data->GetBulkDataSize() : 0;
1119 Объявляет — int32 RefCount = 0;
1121 Объявляет — FScopeLock Lock(&SoundWaveMemoryTrackerCritSec.Get());
1122 Объявляет — FSoundWaveMemoryTracker& Tracker = SoundWaveTracker.FindOrAdd(&InSoundWaveData.Get());
1123 Вызывает checkf(Tracker.RefCount >= 0, TEXT("AudioStreamCache::AddForceInlineSoundWave: ref count for Added sound wave is negative!: %s"), *InSoundWaveData->GetFName().ToString())
1124 Записывает в RefCount значение ++Tracker.RefCount
1125 Если (RefCount == 1)
1128   Записывает в Tracker.MemoryCount значение MemoryCount
1130 Иначе
1133   Записывает в MemoryCount значение Tracker.MemoryCount
1138 Если (RefCount == 1)
1140   Обновляет *ForceInlineMemoryCounterBytes операцией += с MemoryCount
1141   Объявляет — const uint64 MemoryUsageBytes = GetCurrentMemoryUsageBytes();
1142   Если (TrimCacheWhenOverBudgetCVar != 0 && MemoryUsageBytes > MemoryLimitBytes)
1144     Объявляет — uint64 MemoryToTrim = 0;
1145     Если (MemoryLimitTrimPercentageCVar > 0.0f)
1147       Записывает в MemoryToTrim значение MemoryLimitBytes * FMath::Min(MemoryLimitTrimPercentageCVar, 1.0f)
1149     Иначе
1151       Записывает в MemoryToTrim значение MemoryUsageBytes - MemoryLimitBytes
1154     Вызывает TrimMemory(MemoryToTrim, true)
```

<a id="sym-1317983"></a>

## FAudioChunkCache::RemoveForceInlineSoundWave

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1159 · function

```
void FAudioChunkCache::RemoveForceInlineSoundWave(const TSharedRef<const FSoundWaveData> & InSoundWaveData)
```

AST · строки 1159–1192

```
1161 Вызывает ensureMsgf(InSoundWaveData->GetLoadingBehavior() == ESoundWaveLoadingBehavior::ForceInline, TEXT("AudioStreamingCache::RemoveForceInlineSoundWave: Attempted to remove SoundWave not set to ForceInline: %s"), *InSoundWaveData->GetFName().ToString())
1164 Если (InSoundWaveData->GetLoadingBehavior() != ESoundWaveLoadingBehavior::ForceInline)
1166   Завершает вызов без значения
1169 Объявляет — int64 MemoryCount = 0;
1170 Объявляет — int32 RefCount = 0;
1174 Объявляет — FScopeLock Lock(&SoundWaveMemoryTrackerCritSec.Get());
1176 Объявляет — FSoundWaveMemoryTracker* Tracker = SoundWaveTracker.Find(&InSoundWaveData.Get());
1177 Вызывает checkf(Tracker != nullptr, TEXT("AudioStreamCache::RemoveForceInlineSoundWave: Attempted to remove SoundWave that was never added, or has already been removed: %s"), *InSoundWaveData->GetFName().ToString())
1178 Вызывает checkf(Tracker->RefCount > 0, TEXT("AudioStreamCache::RemoveForceInlineSoundWve: Attempted to remove SoundWave that has a ref count of zero or less. Something has gone horribly wrong: %s"), *InSoundWaveData->GetFName().ToString())
1179 Записывает в MemoryCount значение Tracker->MemoryCount
1180 Записывает в RefCount значение --Tracker->RefCount
1182 Если (RefCount == 0)
1184   Вызывает SoundWaveTracker.Remove(&InSoundWaveData.Get())
1188 Если (RefCount == 0)
1190   Обновляет *ForceInlineMemoryCounterBytes операцией -= с MemoryCount
```

<a id="sym-1317984"></a>

## FAudioChunkCache::AddMemoryCountedFeature

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1194 · function

```
void FAudioChunkCache::AddMemoryCountedFeature(const FAudioStreamCacheMemoryHandle & Feature)
```

AST · строки 1194–1214

```
1196 Вызывает UE_LOGF(LogAudioStreamCaching, Log, "Adding Memory Counted Feature (%ls) Memory Usage: %d bytes", *Feature.GetFeatureName().ToString(), (int32)Feature.GetMemoryUseInBytes())
1197 Объявляет — const uint64 OldMemoryCount = FeatureMemoryCounterBytes->AddExchange(Feature.GetMemoryUseInBytes());
1198 Вызывает UE_LOGF(LogAudioStreamCaching, Log, "Total Memory Usage for all features: %d -> %d bytes", (int32)OldMemoryCount, (int32)FeatureMemoryCounterBytes->Load())
1199 Объявляет — const uint64 MemoryUsageBytes = GetCurrentMemoryUsageBytes();
1200 Если (TrimCacheWhenOverBudgetCVar != 0 && MemoryUsageBytes > MemoryLimitBytes)
1202   Объявляет — uint64 MemoryToTrim = 0;
1203   Если (MemoryLimitTrimPercentageCVar > 0.0f)
1205     Записывает в MemoryToTrim значение MemoryLimitBytes * FMath::Min(MemoryLimitTrimPercentageCVar, 1.0f)
1207   Иначе
1209     Записывает в MemoryToTrim значение MemoryUsageBytes - MemoryLimitBytes
1212   Вызывает TrimMemory(MemoryToTrim, true)
```

<a id="sym-1317985"></a>

## FAudioChunkCache::RemoveMemoryCountedFeature

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1216 · function

```
void FAudioChunkCache::RemoveMemoryCountedFeature(const FAudioStreamCacheMemoryHandle & Feature)
```

AST · строки 1216–1222

```
1218 Вызывает UE_LOGF(LogAudioStreamCaching, Log, "Removing Memory Counted Feature (%ls) Memory Usage: %d", *Feature.GetFeatureName().ToString(), (int32)Feature.GetMemoryUseInBytes())
1219 Вызывает checkf(FeatureMemoryCounterBytes->Load() >= Feature.GetMemoryUseInBytes(), TEXT("Count (%llu) < Remove (%llu)"), FeatureMemoryCounterBytes->Load(), Feature.GetMemoryUseInBytes())
1220 Объявляет — const uint32 OldMemoryCount = FeatureMemoryCounterBytes->SubExchange(Feature.GetMemoryUseInBytes());
1221 Вызывает UE_LOGF(LogAudioStreamCaching, Log, "Total Memory Usage for all features: %d -> %d", (int32)OldMemoryCount, (int32)FeatureMemoryCounterBytes->Load())
```

<a id="sym-1317986"></a>

## FAudioChunkCache::TrimMemory

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1224 · function

```
uint64 FAudioChunkCache::TrimMemory(uint64 BytesToFree,bool bInAllowRetainedChunkTrimming)
```

AST с фрагментами · строки 1224–1323

```
1226 Объявляет — FScopeLock ScopeLock(&CacheMutationCriticalSection.Get());
1228 Если (!MostRecentElement || MostRecentElement->LessRecentElement == nullptr)
1230   Возвращает 0
1233 Объявляет — FCacheElement* CurrentElement = LeastRecentElement;
1236 Объявляет — const FCacheElement* ElementToStopAt = MostRecentElement->LessRecentElement;
1238 Объявляет — int32 NumElementsEvicted = 0;
1239 Объявляет — uint64 BytesFreed = 0;
1240 Цикл с условием — while (CurrentElement != ElementToStopAt && BytesFreed < BytesToFree)
1242   Если (CurrentElement->CanEvictChunk() && CurrentElement->ChunkDataSize != 0)
1244     Вызывает UE_CLOGF(CurrentElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - Evicting for trim, chunk %d, ObjectKey=%ls", *WriteToString<128>(CurrentElement->Key.SoundWaveName), CurrentElement->Key.ChunkIndex, *WriteToString<40>(CurrentElement->Key.ObjectKey))
1246     Объявляет — uint32 ChunkSize = CurrentElement->ChunkDataSize;
1247     Обновляет BytesFreed операцией += с ChunkSize
1248     Обновляет *MemoryCounterBytes операцией -= с ChunkSize
1251     Вызывает check(CurrentElement->ChunkData)
1252     Вызывает LLM_SCOPE(ELLMTag::AudioStreamCacheCompressedData)
1253     Вызывает FMemory::Free(CurrentElement->ChunkData)
1255     Записывает в CurrentElement->ChunkData значение nullptr
1256     Записывает в CurrentElement->ChunkDataSize значение 0
1257     Вызывает CacheLookupIdMap.Remove(CurrentElement->Key)
1258     Записывает в CurrentElement->Key значение FChunkKey()
1260     Ветка препроцессора — #if DEBUG_STREAM_CACHE
1262       Вызывает CurrentElement->DebugInfo.Reset()
1264     Операция — NumElementsEvicted++
1269   Записывает в CurrentElement значение CurrentElement->MoreRecentElement
1272 Объявляет — uint64 RetainedBytesFreed = 0;
1273 Объявляет — uint32 NumRetainedElementsEvicted = 0;
1275 Если (bInAllowRetainedChunkTrimming && EnableTrimmingRetainedAudioCVar > 0 && BytesFreed < BytesToFree)
1277   Вызывает UE_LOG(LogAudioStreamCaching, Verbose, TEXT("TrimMemory: Num Non-Retained Elements Evicted: %d. Non-Retained Bytes Freed: %" UINT64_FMT), NumElementsEvicted, BytesFreed)
1279   Записывает в CurrentElement значение LeastRecentElement
1280   Записывает в ElementToStopAt значение MostRecentElement->LessRecentElement
1281   Цикл с условием — while (CurrentElement != ElementToStopAt && BytesFreed < BytesToFree)
1283     Если (CurrentElement->ChunkDataSize != 0 && CurrentElement->IsSoundWaveRetainingAudio())
1286       Вызывает CurrentElement->ReleaseRetainedAudioOnSoundWave()
1287       Если (CurrentElement->CanEvictChunk())
1289         Вызывает UE_CLOGF(CurrentElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - Evicting for trim, chunk %d, ObjectKey=%ls", *WriteToString<128>(CurrentElement->Key.SoundWaveName), CurrentElement->Key.ChunkIndex, *WriteToString<40>(CurrentElement->Key.ObjectKey))
1290         Объявляет — uint32 ChunkSize = CurrentElement->ChunkDataSize;
1291         Обновляет BytesFreed операцией += с ChunkSize
1292         Обновляет RetainedBytesFreed операцией += с ChunkSize
1293         Обновляет *MemoryCounterBytes операцией -= с ChunkSize
1296         Вызывает check(CurrentElement->ChunkData)
1298         Вызывает LLM_SCOPE(ELLMTag::AudioStreamCacheCompressedData)
1299         Вызывает FMemory::Free(CurrentElement->ChunkData)
1300         Записывает в CurrentElement->ChunkData значение nullptr
1301         Записывает в CurrentElement->ChunkDataSize значение 0
1302         Вызывает CacheLookupIdMap.Remove(CurrentElement->Key)
1303         Записывает в CurrentElement->Key значение FChunkKey()
1305         Ветка препроцессора — #if DEBUG_STREAM_CACHE
1307           Вызывает CurrentElement->DebugInfo.Reset()
1309         Операция — NumElementsEvicted++
1310         Операция — NumRetainedElementsEvicted++
1314     Записывает в CurrentElement значение CurrentElement->MoreRecentElement
1317   Вызывает UE_LOG(LogAudioStreamCaching, Verbose, TEXT("TrimMemory: Num Retained Elements Evicted: %d. Retained Bytes Freed: %" UINT64_FMT), NumRetainedElementsEvicted, RetainedBytesFreed)
1320 Вызывает UE_LOG(LogAudioStreamCaching, Verbose, TEXT("TrimMemory: Total Num Elements Evicted: %d. Total Bytes Freed: %" UINT64_FMT), NumElementsEvicted, BytesFreed)
1322 Возвращает BytesFreed
```

<a id="sym-1317987"></a>

## FAudioChunkCache::BlockForAllPendingLoads

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1325 · function

```
void FAudioChunkCache::BlockForAllPendingLoads() const
```

AST · строки 1325–1354

```
1327 Объявляет — bool bLoadInProgress = false;
1329 Объявляет — float TimeStarted = FPlatformTime::Seconds();
1331 Тело цикла — do
1335   Если (bLoadInProgress)
1337     Объявляет — float TimeSinceStarted = FPlatformTime::Seconds() - TimeStarted;
1338     Вызывает UE_LOGF(LogAudioStreamCaching, Log, "Waited %f seconds for async audio chunk loads.", TimeSinceStarted)
1339     Вызывает FPlatformProcess::Sleep(0.0f)
1343   Объявляет — FScopeLock ScopeLock(&CacheMutationCriticalSection.Get());
1346   Объявляет — const FCacheElement* CurrentElement = MostRecentElement;
1347   Цикл с условием — while (CurrentElement != nullptr)
1349     Обновляет bLoadInProgress операцией |= с CurrentElement->IsLoadInProgress()
1350     Записывает в CurrentElement значение CurrentElement->LessRecentElement
1331 Условие продолжения — (bLoadInProgress)
```

<a id="sym-1317988"></a>

## FAudioChunkCache::CancelAllPendingLoads

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1356 · function

```
void FAudioChunkCache::CancelAllPendingLoads()
```

AST · строки 1356–1375

```
1358 Объявляет — TArray<FCacheElement*> ToCancel;
1361 Объявляет — FScopeLock ScopeLock(&CacheMutationCriticalSection.Get());
1362 Объявляет — FCacheElement* Current = MostRecentElement;
1363 Цикл с условием — while (Current != nullptr)
1365   Вызывает ToCancel.Add(Current)
1366   Записывает в Current значение Current->LessRecentElement
1371 Перебор — for (FCacheElement* Elem : ToCancel)
1373   Вызывает Elem->WaitForAsyncLoadCompletion(/*bCancel=*/true)
```

<a id="sym-1317989"></a>

## FAudioChunkCache::ReportCacheSize

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1377 · function

```
uint64 FAudioChunkCache::ReportCacheSize()
```

AST · строки 1377–1382

```
1379 Объявляет — const uint32 NumChunks = CachePool.Num();
1381 Возвращает MaxChunkSize * NumChunks
```

<a id="sym-1317990"></a>

## FAudioChunkCache::BeginLoggingCacheMisses

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1384 · function

```
void FAudioChunkCache::BeginLoggingCacheMisses()
```

Выполняет присваивание bLogCacheMisses из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1384–1387

```
1386 Записывает в bLogCacheMisses значение true
```

<a id="sym-1317991"></a>

## FAudioChunkCache::StopLoggingCacheMisses

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1389 · function

```
void FAudioChunkCache::StopLoggingCacheMisses()
```

Выполняет присваивание bLogCacheMisses из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1389–1392

```
1391 Записывает в bLogCacheMisses значение false
```

<a id="sym-1317992"></a>

## FAudioChunkCache::FlushCacheMissLog

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1394 · function

```
FString FAudioChunkCache::FlushCacheMissLog()
```

AST с фрагментами · строки 1394–1477

```
1396 Объявляет — FString ConcatenatedCacheMisses;
1397 Вызывает ConcatenatedCacheMisses.Append(TEXT("All Cache Misses:\nSoundWave:\t, ChunkIndex\n"))
1399 Операция — struct FMissedChunk { FName SoundWaveName; uint32 ChunkIndex; int32 MissCount; }
1406 Операция — struct FCacheMissSortPredicate { FORCEINLINE bool operator()(const FMissedChunk& A, const FMissedChunk& B) const { // Sort from highest miss count to lowest. return A.MissCount > B.MissCount; } }
1415 Объявляет — TMap<FCacheMissEntry, int32> CacheMissCount;
1417 Объявляет — TQueue<FCacheMissInfo> BackupQueue;
1419 Объявляет — FCacheMissInfo CacheMissInfo;
1420 Цикл с условием — while (CacheMissQueue->Dequeue(CacheMissInfo))
1422   Вызывает ConcatenatedCacheMisses.Append(CacheMissInfo.SoundWaveName.ToString())
1423   Вызывает ConcatenatedCacheMisses.Append(TEXT("\t, "))
1424   Вызывает ConcatenatedCacheMisses.AppendInt(CacheMissInfo.ChunkIndex)
1425   Вызывает ConcatenatedCacheMisses.Append(TEXT("\n"))
1427   Объявляет — FCacheMissEntry CacheMissEntry(CacheMissInfo.SoundWaveName, CacheMissInfo.ChunkIndex);
1429   Объявляет — int32& MissCount = CacheMissCount.FindOrAdd(CacheMissEntry);
1430   Операция — MissCount++
1432   Если (KeepCacheMissBufferOnFlushCVar)
1434     Вызывает BackupQueue.Enqueue(CacheMissInfo)
1439 Объявляет — TArray<FMissedChunk> ChunkMissArray;
1440 Перебор — for (auto& CacheMiss : CacheMissCount)
1442   Объявляет — FMissedChunk MissedChunk = { CacheMiss.Key.SoundWaveName, CacheMiss.Key.ChunkIndex, CacheMiss.Value };
1449   Вызывает ChunkMissArray.Add(MissedChunk)
1452 Вызывает ChunkMissArray.Sort(FCacheMissSortPredicate())
1454 Объявляет — FString TopChunkMissesLog = "Most Missed Chunks:\n";
1455 Обновляет TopChunkMissesLog операцией += с TEXT("Name:\t, Index:\t, Miss Count:\n")
1456 Перебор — for (FMissedChunk& MissedChunk : ChunkMissArray)
1458   Вызывает TopChunkMissesLog.Append(MissedChunk.SoundWaveName.ToString())
1459   Вызывает TopChunkMissesLog.Append(TEXT("\t, "))
1460   Вызывает TopChunkMissesLog.AppendInt(MissedChunk.ChunkIndex)
1461   Вызывает TopChunkMissesLog.Append(TEXT("\t, "))
1462   Вызывает TopChunkMissesLog.AppendInt(MissedChunk.MissCount)
1463   Вызывает TopChunkMissesLog.Append(TEXT("\n"))
1468 Если (KeepCacheMissBufferOnFlushCVar)
1470   Цикл с условием — while (BackupQueue.Dequeue(CacheMissInfo))
1472     Вызывает CacheMissQueue->Enqueue(CacheMissInfo)
1476 Возвращает TopChunkMissesLog + TEXT("\n") + ConcatenatedCacheMisses
```

<a id="sym-1317993"></a>

## FAudioChunkCache::FlushCacheMissLog::FCacheMissSortPredicate::operator ()

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1408 · function

```
bool FAudioChunkCache::FlushCacheMissLog::FCacheMissSortPredicate::operator ()(const FMissedChunk & A,const FMissedChunk & B) const
```

Результат определяет оператор > для левого операнда A.MissCount и правого операнда B.MissCount.

AST · строки 1408–1412

```
1411 Возвращает A.MissCount > B.MissCount
```

<a id="sym-1317994"></a>

## FAudioChunkCache::FindElementForKey

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1479 · function

```
FAudioChunkCache::FCacheElement * FAudioChunkCache::FindElementForKey(const FChunkKey & InKey)
```

AST с фрагментами · строки 1479–1512

```
1481 Объявляет — FScopeLock ScopeLock(&CacheMutationCriticalSection.Get());
1483 Объявляет — const uint64 CacheOffset = GetCacheLookupIDForChunk(InKey);
1486 Если (CacheOffset != InvalidAudioStreamCacheLookupID)
1488   Вызывает check(CacheOffset < CachePool.Num())
1491   Если (CachePool[CacheOffset].Key == InKey)
1493     Возвращает &CachePool[CacheOffset]
1496   Вызывает UE_LOG(LogAudioStreamCaching, Verbose, TEXT("Cache Miss for soundwave: %s. (Cache Lookup ID [%" UINT64_FMT "] currently stores chunk for Soundwave: %s"), *InKey.SoundWaveName.ToString(), CacheOffset, *CachePool[CacheOffset].Key.SoundWaveName.ToString())
1500 Если (EnableExhaustiveCacheSearchesCVar)
1503   Если (SearchUsingChunkArrayCVar)
1505     Возвращает LinearSearchChunkArrayForElement(InKey)
1508   Возвращает LinearSearchCacheForElement(InKey)
1511 Возвращает nullptr
```

<a id="sym-1317995"></a>

## FAudioChunkCache::LinearSearchCacheForElement

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1514 · function

```
FAudioChunkCache::FCacheElement * FAudioChunkCache::LinearSearchCacheForElement(const FChunkKey & InKey)
```

AST · строки 1514–1549

```
1517 Объявляет — FCacheElement* CurrentElement = MostRecentElement;
1520 Объявляет — int32 ElementPosition = 0;
1522 Цикл с условием — while (CurrentElement != nullptr)
1524   Если (InKey == CurrentElement->Key)
1527     Ветка препроцессора — #if DEBUG_STREAM_CACHE
1528       Объявляет — float& CMA = CurrentElement->DebugInfo.AverageLocationInCacheWhenNeeded;
1529       Обновляет CMA операцией += с ((ElementPosition - CMA) / (CurrentElement->DebugInfo.NumTimesTouched + 1))
1531     Вызывает UE_LOGF(LogAudioStreamCaching, Display, "Found element in cache using linear search (LRU)")
1532     Возвращает CurrentElement
1534   Иначе
1536     Записывает в CurrentElement значение CurrentElement->LessRecentElement
1538     Операция — ElementPosition++
1540     Если (CurrentElement && ElementPosition >= ChunksInUse)
1542       Вызывает UE_LOGF(LogAudioStreamCaching, Warning, "Possible cycle in our LRU cache list. Please check to ensure any place FCacheElement::MoreRecentElement or FCacheElement::LessRecentElement is changed is locked by CacheMutationCriticalSection.")
1543       Возвращает nullptr
1548 Возвращает CurrentElement
```

<a id="sym-1317996"></a>

## FAudioChunkCache::LinearSearchChunkArrayForElement

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1551 · function

```
FAudioChunkCache::FCacheElement * FAudioChunkCache::LinearSearchChunkArrayForElement(const FChunkKey & InKey)
```

AST · строки 1551–1563

```
1553 Цикл — for (int i = 0; i < ChunksInUse; ++i)
1555   Если (InKey == CachePool[i].Key)
1557     Вызывает UE_LOGF(LogAudioStreamCaching, Display, "Found element in cache using linear search (Chunk Array)")
1558     Возвращает &CachePool[i]
1562 Возвращает nullptr
```

<a id="sym-1317997"></a>

## FAudioChunkCache::TouchElement

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1565 · function

```
void FAudioChunkCache::TouchElement(FCacheElement * InElement)
```

AST · строки 1565–1621

```
1567 Вызывает checkSlow(InElement)
1571 Вызывает check(MostRecentElement == nullptr || MostRecentElement != LeastRecentElement)
1572 Вызывает check(InElement->LessRecentElement != InElement)
1574 Объявляет — FScopeLock ScopeLock(&CacheMutationCriticalSection.Get());
1577 Если (InElement == MostRecentElement)
1579   Завершает вызов без значения
1583 Если (LeastRecentElement == InElement)
1585   Записывает в LeastRecentElement значение InElement->MoreRecentElement
1588 Объявляет — FCacheElement* PreviousLessRecent = InElement->LessRecentElement;
1589 Объявляет — FCacheElement* PreviousMoreRecent = InElement->MoreRecentElement;
1590 Объявляет — FCacheElement* PreviousMostRecent = MostRecentElement;
1592 Вызывает check(PreviousMostRecent != InElement)
1595 Записывает в MostRecentElement значение InElement
1596 Записывает в InElement->MoreRecentElement значение nullptr
1597 Записывает в InElement->LessRecentElement значение PreviousMostRecent
1599 Если (PreviousMostRecent != nullptr)
1601   Записывает в PreviousMostRecent->MoreRecentElement значение InElement
1604 Если (PreviousLessRecent == PreviousMoreRecent)
1606   Завершает вызов без значения
1608 Иначе
1611   Если (PreviousLessRecent != nullptr)
1613     Записывает в PreviousLessRecent->MoreRecentElement значение PreviousMoreRecent
1616   Если (PreviousMoreRecent != nullptr)
1618     Записывает в PreviousMoreRecent->LessRecentElement значение PreviousLessRecent
```

<a id="sym-1317998"></a>

## FAudioChunkCache::ShouldAddNewChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1623 · function

```
bool FAudioChunkCache::ShouldAddNewChunk() const
```

AST · строки 1623–1626

```
1625 Возвращает (ChunksInUse < CachePool.Num()) && (GetCurrentMemoryUsageBytes() < MemoryLimitBytes)
```

<a id="sym-1317999"></a>

## FAudioChunkCache::InsertChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1628 · function

```
FAudioChunkCache::FCacheElement * FAudioChunkCache::InsertChunk(const FChunkKey & InKey,const TSharedRef<const FSoundWaveData> & InSoundWavePtr)
```

AST · строки 1628–1695

```
1630 Объявляет — FCacheElement* CacheElement = nullptr;
1633 Объявляет — FScopeLock ScopeLock(&CacheMutationCriticalSection.Get());
1635 Если (ShouldAddNewChunk())
1638   Записывает в CacheElement значение &CachePool[ChunksInUse]
1639   Записывает в CacheElement->CacheLookupID значение ChunksInUse
1640   Операция — ChunksInUse++
1642 Иначе
1644   Объявляет — static bool bLoggedCacheSaturated = false;
1645   Если (!bLoggedCacheSaturated)
1647     Вызывает UE_LOGF(LogAudioStreamCaching, Display, "Audio Stream Cache: Using %d of %d chunks..", ChunksInUse, CachePool.Num())
1648     Записывает в bLoggedCacheSaturated значение true
1652   Записывает в CacheElement значение EvictLeastRecentChunk()
1655   Если (BlockForPendingLoadOnCacheOverflowCVar && !CacheElement)
1657     Вызывает UE_LOGF(LogAudioStreamCaching, Warning, "Failed to find an available chunk slot in the audio streaming manager. Finding a load in flight for an unreferenced chunk and cancelling it.")
1658     Записывает в CacheElement значение EvictLeastRecentChunk(true)
1661   Если (!CacheElement)
1663     Вызывает UE_LOGF(LogAudioStreamCaching, Display, "Failed to find an available chunk slot in the audio streaming manager, likely because the cache was blown.")
1664     Возвращает nullptr
1668 Вызывает UE_CLOGF(CacheElement->WantsFilteredLogging(), LogAudioTiming, Verbose, "[%ls] - Inserting chunk index %d, ObjectKey=%ls", *InSoundWavePtr->GetFName().ToString(), InKey.ChunkIndex, *WriteToString<40>(InKey.ObjectKey))
1671 Записывает в CacheElement->bIsLoaded значение false
1672 Записывает в CacheElement->Key значение InKey
1673 Записывает в CacheElement->SoundWaveWeakPtr значение InSoundWavePtr
1674 Вызывает TouchElement(CacheElement)
1675 Ветка препроцессора — #if DEBUG_STREAM_CACHE
1676   Записывает в CacheElement->DebugInfo.Format значение InSoundWavePtr->GetRuntimeFormat()
1677   Объявляет — const FStreamedAudioChunk& Chunk=InSoundWavePtr->GetChunk(InKey.ChunkIndex);
1678   Объявляет — const float SampleRate = InSoundWavePtr->GetSampleRate();
1679   Объявляет — const int32 NumChunks = InSoundWavePtr->GetNumChunks();
1680   Объявляет — const uint32 OffsetInFrames = Chunk.SeekOffsetInAudioFrames;
1681   Записывает в CacheElement->DebugInfo.OffsetInSeconds значение OffsetInFrames != INDEX_NONE ? OffsetInFrames / SampleRate : -1.f
1682   Записывает в CacheElement->DebugInfo.NumTotalChunks значение NumChunks - 1
1687 Если (LeastRecentElement == nullptr && ChunksInUse > 1)
1689   Вызывает SetUpLeastRecentChunk()
1693 Вызывает SetCacheLookupIDForChunk(InKey, CacheElement->CacheLookupID)
1694 Возвращает CacheElement
```

<a id="sym-1318000"></a>

## FAudioChunkCache::SetUpLeastRecentChunk

Source/Runtime/Engine/Private/AudioStreamingCache.cpp, строка 1697 · function

```
void FAudioChunkCache::SetUpLeastRecentChunk()
```

AST · строки 1697–1708

```
1699 Объявляет — FScopeLock ScopeLock(&CacheMutationCriticalSection.Get());
1701 Объявляет — FCacheElement* CacheElement = MostRecentElement;
1702 Цикл с условием — while (CacheElement->LessRecentElement != nullptr)
1704   Записывает в CacheElement значение CacheElement->LessRecentElement
1707 Записывает в LeastRecentElement значение CacheElement
```

