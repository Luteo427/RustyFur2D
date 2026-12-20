# AudioMixer

[Все модули](README.md)

## `` AudioMixerBlueprintLibrary:AddMasterSubmixEffect ``

Добавляет готовые настройки эффектов субмикса в главный субмикс.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SubmixEffectPreset `` | `` USoundEffectSubmixPreset* `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:AddMasterSubmixEffect ``

## `` AudioMixerBlueprintLibrary:AddSourceEffectToPresetChain ``

Добавляет запись эффекта источника в цепочку готовых настроек. Влияет только на экземпляр цепочки готовых настроек

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` PresetChain `` | `` USoundEffectSourcePresetChain* `` | — | — |
| `` Entry `` | `` FSourceEffectChainEntry `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:AddSourceEffectToPresetChain ``

## `` AudioMixerBlueprintLibrary:AddSubmixEffect ``

Добавляет заготовки эффектов субмикса в данный субмикс в конце цепочки эффектов субмикса. Возвращает количество эффектов в субмиксе.

Результат — `` int32 ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SoundSubmix `` | `` USoundSubmix* `` | — | — |
| `` SubmixEffectPreset `` | `` USoundEffectSubmixPreset* `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:AddSubmixEffect ``

## `` AudioMixerBlueprintLibrary:ClearMasterSubmixEffects ``

Очищает все эффекты главного субмикса.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:ClearMasterSubmixEffects ``

## `` AudioMixerBlueprintLibrary:ClearSubmixEffectChainOverride ``

Очищает все переопределения эффектов в данном субмиксе и возвращает его в цепочку эффектов по умолчанию.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SoundSubmix `` | `` USoundSubmix* `` | — | — |
| `` FadeTimeSec `` | `` float `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:ClearSubmixEffectChainOverride ``

## `` AudioMixerBlueprintLibrary:ClearSubmixEffects ``

Очищает все эффекты в данном субмиксе.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SoundSubmix `` | `` USoundSubmix* `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:ClearSubmixEffects ``

## `` AudioMixerBlueprintLibrary:Conv_AudioOutputDeviceInfoToString ``

Возвращает информацию об устройстве в удобочитаемом формате
@param info — информация об аудиоустройстве для распечатки
@return Возвращает данные в формате строки

Результат — `` FString ``.

Категория — Audio.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Info `` | `` FAudioOutputDeviceInfo `` | out, reference, const | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:Conv_AudioOutputDeviceInfoToString ``

## `` AudioMixerBlueprintLibrary:GetAvailableAudioOutputDevices ``

Получает информацию о всех доступных в системе устройствах вывода звука
@param OnObtainDevicesEvent — событие, происходящее, когда извлекается информация о конечных аудиоустройствах

Результат — `` void ``.

Категория — Audio.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` OnObtainDevicesEvent `` | `` FOnAudioOutputDevicesObtained `` | out, reference, const | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:GetAvailableAudioOutputDevices ``

## `` AudioMixerBlueprintLibrary:GetCurrentAudioOutputDeviceName ``

Получает информацию об используемом сейчас устройстве вывода звука
@param OnObtainCurrentDeviceEvent — событие, происходящее, когда извлекается информация о конечных аудиоустройствах

Результат — `` void ``.

Категория — Audio.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` OnObtainCurrentDeviceEvent `` | `` FOnMainAudioOutputDeviceObtained `` | out, reference, const | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:GetCurrentAudioOutputDeviceName ``

## `` AudioMixerBlueprintLibrary:GetMagnitudeForFrequencies ``

Получает сведения о величине заданных частот.

Результат — `` void ``.

Категория — Audio|Analysis.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Frequencies `` | `` TArray<float> `` | out, reference, const | — |
| `` Magnitudes `` | `` TArray<float> `` | out | — |
| `` SubmixToAnalyze `` | `` USoundSubmix* `` | — | `` None `` |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:GetMagnitudeForFrequencies ``

## `` AudioMixerBlueprintLibrary:GetNumberOfEntriesInSourceEffectChain ``

Возвращает количество записей цепочки эффектов в данной исходной цепочке эффектов.

Результат — `` int32 ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` PresetChain `` | `` USoundEffectSourcePresetChain* `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:GetNumberOfEntriesInSourceEffectChain ``

## `` AudioMixerBlueprintLibrary:GetPhaseForFrequencies ``

Извлекает фазы заданных частот.

Результат — `` void ``.

Категория — Audio|Analysis.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` Frequencies `` | `` TArray<float> `` | out, reference, const | — |
| `` Phases `` | `` TArray<float> `` | out | — |
| `` SubmixToAnalyze `` | `` USoundSubmix* `` | — | `` None `` |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:GetPhaseForFrequencies ``

## `` AudioMixerBlueprintLibrary:IsAudioBusActive ``

Запрашивает статус активности заданной аудиошины (и возможность микшировать аудио на ней).

Результат — `` bool ``.

Категория — Audio|Bus.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` AudioBus `` | `` UAudioBus* `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:IsAudioBusActive ``

## `` AudioMixerBlueprintLibrary:MakeFullSpectrumSpectralAnalysisBandSettings ``

Создать массив логарифмически разнесённых полос.

@param InNumBands — количество полос, используемых для представления спектра.
@param InMaximumFrequency — центральная частота первой полосы.
@param InMaximumFrequency — центральная частота последней полосы.
@param InAttackTimeMsec — Время нарастания (в миллисекундах), применяемое к трекеру конверта каждой полосы.
@param InReleaseTimeMsec — Время затухания (в миллисекундах), применяемое к трекеру конверта каждой полосы.

Результат — `` TArray<FSoundSubmixSpectralAnalysisBandSettings> ``.

Категория — Audio|Analysis.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNumBands `` | `` int32 `` | — | `` 30 `` |
| `` InMinimumFrequency `` | `` float `` | — | `` 40.000000 `` |
| `` InMaximumFrequency `` | `` float `` | — | `` 16000.000000 `` |
| `` InAttackTimeMsec `` | `` int32 `` | — | `` 10 `` |
| `` InReleaseTimeMsec `` | `` int32 `` | — | `` 10 `` |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:MakeFullSpectrumSpectralAnalysisBandSettings ``

## `` AudioMixerBlueprintLibrary:MakeMusicalSpectralAnalysisBandSettings ``

Создать массив полос музыкальных интервалов с расположением по убыванию высоты.

@param InNumSemitones — Количество представляемых полутонов.
@param InStartingMuiscalNote – Название первой ноты в массиве.
@param InStartingOctave — Октава первой ноты в массиве.
@param InAttackTimeMsec — Время нарастания (в миллисекундах), применяемое к трекеру конверта каждой полосы.
@param InReleaseTimeMsec — Время затухания (в миллисекундах), применяемое к трекеру конверта каждой полосы.

Результат — `` TArray<FSoundSubmixSpectralAnalysisBandSettings> ``.

Категория — Audio|Analysis.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNumSemitones `` | `` int32 `` | — | `` 60 `` |
| `` InStartingMusicalNote `` | `` EMusicalNoteName `` | — | `` C `` |
| `` InStartingOctave `` | `` int32 `` | — | `` 2 `` |
| `` InAttackTimeMsec `` | `` int32 `` | — | `` 10 `` |
| `` InReleaseTimeMsec `` | `` int32 `` | — | `` 10 `` |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:MakeMusicalSpectralAnalysisBandSettings ``

## `` AudioMixerBlueprintLibrary:MakePresetSpectralAnalysisBandSettings ``

Создать массив полос в диапазоне частот данного типа (EAudioSpectrumBandPresetType).

@param InBandPresetType — Тип аудиоконтента, на который рассчитаны полосы.
@param InNumBands — Количество полос, используемых для представления спектра.
@param InAttackTimeMsec — Время нарастания (в миллисекундах), применяемое к трекеру конверта каждой полосы.
@param InReleaseTimeMsec — Время затухания (в миллисекундах), применяемое к трекеру конверта каждой полосы.

Результат — `` TArray<FSoundSubmixSpectralAnalysisBandSettings> ``.

Категория — Audio|Analysis.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBandPresetType `` | `` EAudioSpectrumBandPresetType `` | — | — |
| `` InNumBands `` | `` int32 `` | — | `` 10 `` |
| `` InAttackTimeMsec `` | `` int32 `` | — | `` 10 `` |
| `` InReleaseTimeMsec `` | `` int32 `` | — | `` 10 `` |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:MakePresetSpectralAnalysisBandSettings ``

## `` AudioMixerBlueprintLibrary:PauseRecordingOutput ``

Поставить запись аудио на паузу, не выполняя окончательную запись на диск. Оставив поле "Записываемый субмикс" пустым, можно записать мастер-фонограмму игры.

Результат — `` void ``.

Категория — Audio|Recording.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SubmixToPause `` | `` USoundSubmix* `` | — | `` None `` |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:PauseRecordingOutput ``

## `` AudioMixerBlueprintLibrary:PrimeSoundCueForPlayback ``

Начать загрузку в кэш всех звуков, на которые ссылаются звуковые схемы, для возможности быстрого воспроизведения.

Результат — `` void ``.

Категория — Audio|Cache.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SoundCue `` | `` USoundCue* `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:PrimeSoundCueForPlayback ``

## `` AudioMixerBlueprintLibrary:PrimeSoundForPlayback ``

Начать загрузку в кэш звука для возможности быстрого воспроизведения.

Результат — `` void ``.

Категория — Audio|Cache.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SoundWave `` | `` USoundWave* `` | — | — |
| `` OnLoadCompletion `` | `` FOnSoundLoadComplete `` | const | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:PrimeSoundForPlayback ``

## `` AudioMixerBlueprintLibrary:RegisterAudioBusToSubmix ``

Регистрирует аудиошину для субмикса, чтобы выход субмикса направлялся на указанную аудиошину.

Результат — `` void ``.

Категория — Audio|Bus.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SoundSubmix `` | `` USoundSubmix* `` | — | — |
| `` AudioBus `` | `` UAudioBus* `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:RegisterAudioBusToSubmix ``

## `` AudioMixerBlueprintLibrary:RemoveMasterSubmixEffect ``

Удаляет заготовки эффектов субмикса из главного субмикса.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SubmixEffectPreset `` | `` USoundEffectSubmixPreset* `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:RemoveMasterSubmixEffect ``

## `` AudioMixerBlueprintLibrary:RemoveSourceEffectFromPresetChain ``

Удаляет запись эффекта источника из цепочки готовых настроек. Влияет только на экземпляр цепочки готовых настроек.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` PresetChain `` | `` USoundEffectSourcePresetChain* `` | — | — |
| `` EntryIndex `` | `` int32 `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:RemoveSourceEffectFromPresetChain ``

## `` AudioMixerBlueprintLibrary:RemoveSubmixEffect ``

Удаляет все экземпляры заготовок эффектов субмикса из заданного субмикса.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SoundSubmix `` | `` USoundSubmix* `` | — | — |
| `` SubmixEffectPreset `` | `` USoundEffectSubmixPreset* `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:RemoveSubmixEffect ``

## `` AudioMixerBlueprintLibrary:RemoveSubmixEffectAtIndex ``

Удаляет эффект субмикса из заданного индекса цепочки субмикса, если в этом индексе имеется эффект субмикса.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SoundSubmix `` | `` USoundSubmix* `` | — | — |
| `` SubmixChainIndex `` | `` int32 `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:RemoveSubmixEffectAtIndex ``

## `` AudioMixerBlueprintLibrary:RemoveSubmixEffectPreset ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SoundSubmix `` | `` USoundSubmix* `` | — | — |
| `` SubmixEffectPreset `` | `` USoundEffectSubmixPreset* `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:RemoveSubmixEffectPreset ``

## `` AudioMixerBlueprintLibrary:RemoveSubmixEffectPresetAtIndex ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SoundSubmix `` | `` USoundSubmix* `` | — | — |
| `` SubmixChainIndex `` | `` int32 `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:RemoveSubmixEffectPresetAtIndex ``

## `` AudioMixerBlueprintLibrary:ReplaceSoundEffectSubmix ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` InSoundSubmix `` | `` USoundSubmix* `` | — | — |
| `` SubmixChainIndex `` | `` int32 `` | — | — |
| `` SubmixEffectPreset `` | `` USoundEffectSubmixPreset* `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:ReplaceSoundEffectSubmix ``

## `` AudioMixerBlueprintLibrary:ReplaceSubmixEffect ``

Заменяет эффект субмикса в заданном индексе цепочки субмикса или добавляет его, если он отсутствует в этом индексе.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` InSoundSubmix `` | `` USoundSubmix* `` | — | — |
| `` SubmixChainIndex `` | `` int32 `` | — | — |
| `` SubmixEffectPreset `` | `` USoundEffectSubmixPreset* `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:ReplaceSubmixEffect ``

## `` AudioMixerBlueprintLibrary:ResumeRecordingOutput ``

Возобновить запись звука после паузы. Оставив поле "Субмикс на паузе" пустым, можно записать мастер-фонограмму игры.

Результат — `` void ``.

Категория — Audio|Recording.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SubmixToPause `` | `` USoundSubmix* `` | — | `` None `` |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:ResumeRecordingOutput ``

## `` AudioMixerBlueprintLibrary:SetBypassSourceEffectChainEntry ``

Задать, будет или нет выполняться обход эффекта по исходному индексу цепочки эффектов.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` PresetChain `` | `` USoundEffectSourcePresetChain* `` | — | — |
| `` EntryIndex `` | `` int32 `` | — | — |
| `` bBypassed `` | `` bool `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:SetBypassSourceEffectChainEntry ``

## `` AudioMixerBlueprintLibrary:SetSubmixEffectChainOverride ``

Задаёт переопределение цепочки эффектов в данном субмиксе. Будет выполнен плавный переход от базовой цепочки эффектов или текущего переопределения к новому переопределению.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SoundSubmix `` | `` USoundSubmix* `` | — | — |
| `` SubmixEffectPresetChain `` | `` TArray<USoundEffectSubmixPreset*> `` | — | — |
| `` FadeTimeSec `` | `` float `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:SetSubmixEffectChainOverride ``

## `` AudioMixerBlueprintLibrary:StartAnalyzingOutput ``

Запустить анализ спектра аудиовыхода. Оставив поле "Субмикс для анализа" пустым, можно проанализировать мастер-фонограмму игры.

Результат — `` void ``.

Категория — Audio|Analysis.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SubmixToAnalyze `` | `` USoundSubmix* `` | — | `` None `` |
| `` FFTSize `` | `` EFFTSize `` | — | `` DefaultSize `` |
| `` InterpolationMethod `` | `` EFFTPeakInterpolationMethod `` | — | `` Linear `` |
| `` WindowType `` | `` EFFTWindowType `` | — | `` Hann `` |
| `` HopSize `` | `` float `` | — | `` 0.000000 `` |
| `` SpectrumType `` | `` EAudioSpectrumType `` | — | `` MagnitudeSpectrum `` |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:StartAnalyzingOutput ``

## `` AudioMixerBlueprintLibrary:StartAudioBus ``

Запускает данную аудиошину.

Результат — `` void ``.

Категория — Audio|Bus.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` AudioBus `` | `` UAudioBus* `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:StartAudioBus ``

## `` AudioMixerBlueprintLibrary:StartRecordingOutput ``

Начать запись звука. Оставив поле \'Записываемый субмикс\' пустым, можно записать мастер-фонограмму игры.

Результат — `` void ``.

Категория — Audio|Recording.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` ExpectedDuration `` | `` float `` | — | — |
| `` SubmixToRecord `` | `` USoundSubmix* `` | — | `` None `` |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:StartRecordingOutput ``

## `` AudioMixerBlueprintLibrary:StopAnalyzingOutput ``

Остановить анализ спектра

Результат — `` void ``.

Категория — Audio|Analysis.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SubmixToStopAnalyzing `` | `` USoundSubmix* `` | — | `` None `` |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:StopAnalyzingOutput ``

## `` AudioMixerBlueprintLibrary:StopAudioBus ``

Останавливает данную аудиошину.

Результат — `` void ``.

Категория — Audio|Bus.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` AudioBus `` | `` UAudioBus* `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:StopAudioBus ``

## `` AudioMixerBlueprintLibrary:StopRecordingOutput ``

Остановить запись аудио. Путь (к папке /Saved/BouncedWavFiles) может быть абсолютным или относительным. Оставив поле "Записываемый субмикс" пустым, можно записать мастер-фонограмму игры.

Результат — `` USoundWave* ``.

Категория — Audio|Recording.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` ExportType `` | `` EAudioRecordingExportType `` | — | — |
| `` Name `` | `` FString `` | — | — |
| `` Path `` | `` FString `` | — | — |
| `` SubmixToRecord `` | `` USoundSubmix* `` | — | `` None `` |
| `` ExistingSoundWaveToOverwrite `` | `` USoundWave* `` | — | `` None `` |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:StopRecordingOutput ``

## `` AudioMixerBlueprintLibrary:SwapAudioOutputDevice ``

Выполняет горячее переключение на запрошенное устройство вывода звука
@param NewDeviceId — Идентификатор устройства, на которое выполняется переключение
@param OnCompletedDeviceSwap — событие, происходящее, когда извлекается информация о конечных аудиоустройствах

Результат — `` void ``.

Категория — Audio.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` NewDeviceId `` | `` FString `` | — | — |
| `` OnCompletedDeviceSwap `` | `` FOnCompletedDeviceSwap `` | out, reference, const | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:SwapAudioOutputDevice ``

## `` AudioMixerBlueprintLibrary:TrimAudioCache ``

Сократить объём памяти, используемый звуковым кэшем. Возвращает количество освобождённых мегабайт.

Результат — `` float ``.

Категория — Audio|Cache.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMegabytesToFree `` | `` float `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:TrimAudioCache ``

## `` AudioMixerBlueprintLibrary:UnregisterAudioBusFromSubmix ``

Отменяет регистрацию аудиошины, которая могла быть зарегистрирована в субмиксе.

Результат — `` void ``.

Категория — Audio|Bus.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` SoundSubmix `` | `` USoundSubmix* `` | — | — |
| `` AudioBus `` | `` UAudioBus* `` | — | — |

`` /Script/AudioMixer.AudioMixerBlueprintLibrary:UnregisterAudioBusFromSubmix ``

## `` OnAudioDefaultDeviceChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AudioDeviceRole `` | `` EAudioDeviceChangedRole `` | — | — |
| `` DeviceId `` | `` FString `` | — | — |

`` /Script/AudioMixer.OnAudioDefaultDeviceChanged__DelegateSignature ``

## `` OnAudioDeviceChange__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeviceId `` | `` FString `` | — | — |

`` /Script/AudioMixer.OnAudioDeviceChange__DelegateSignature ``

## `` OnAudioDeviceStateChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeviceId `` | `` FString `` | — | — |
| `` NewState `` | `` EAudioDeviceChangedState `` | — | — |

`` /Script/AudioMixer.OnAudioDeviceStateChanged__DelegateSignature ``

## `` OnAudioOutputDevicesObtained__DelegateSignature ``

Called when a list of all available audio devices is retrieved

Результат — `` void ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AvailableDevices `` | `` TArray<FAudioOutputDeviceInfo> `` | out, reference, const | — |

`` /Script/AudioMixer.OnAudioOutputDevicesObtained__DelegateSignature ``

## `` OnCompletedDeviceSwap__DelegateSignature ``

Called when the system has swapped to another audio output device

Результат — `` void ``.

Флаги — Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SwapResult `` | `` FSwapAudioOutputResult `` | out, reference, const | — |

`` /Script/AudioMixer.OnCompletedDeviceSwap__DelegateSignature ``

## `` OnMainAudioOutputDeviceObtained__DelegateSignature ``

Called when a list of all available audio devices is retrieved

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CurrentDevice `` | `` FString `` | — | — |

`` /Script/AudioMixer.OnMainAudioOutputDeviceObtained__DelegateSignature ``

## `` OnSoundLoadComplete__DelegateSignature ``

Called when a load request for a sound has completed.

Результат — `` void ``.

Флаги — Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LoadedSoundWave `` | `` USoundWave* `` | const | — |
| `` WasCancelled `` | `` bool `` | const | — |

`` /Script/AudioMixer.OnSoundLoadComplete__DelegateSignature ``

## `` OnSynthEnvelopeValue__DelegateSignature ``

Called by a synth component and returns the sound's envelope value (using an envelope follower in the audio renderer).
This only works in the audio mixer.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EnvelopeValue `` | `` float `` | const | — |

`` /Script/AudioMixer.OnSynthEnvelopeValue__DelegateSignature ``

## `` QuartzClockHandle:GetBeatProgressPercent ``

Возвращает текущий ход выполнения до следующего возникновения предоставленной длительности музыки в виде значения с плавающей запятой от 0 (предыдущая доля) до 1 (следующая доля).
Функция полезна для индексации кривых для анимации параметров в соответствии с музыкальным временем.
Для смещений в мс и фазы используется внутреннее комбинирование.

Результат — `` float ``.

Категория — Quantization.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` QuantizationBoundary `` | `` EQuartzCommandQuantization `` | — | `` Beat `` |
| `` PhaseOffset `` | `` float `` | — | `` 0.000000 `` |
| `` MsOffset `` | `` float `` | — | `` 0.000000 `` |

`` /Script/AudioMixer.QuartzClockHandle:GetBeatProgressPercent ``

## `` QuartzClockHandle:GetBeatsPerMinute ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Quantization.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |

`` /Script/AudioMixer.QuartzClockHandle:GetBeatsPerMinute ``

## `` QuartzClockHandle:GetCurrentTimestamp ``

Получает временную метку для часов

Результат — `` FQuartzTransportTimeStamp ``.

Категория — Quartz Clock Handle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |

`` /Script/AudioMixer.QuartzClockHandle:GetCurrentTimestamp ``

## `` QuartzClockHandle:GetDurationOfQuantizationTypeInSeconds ``

Возвращает длительность в секундах для заданного типа квантования.

@param Тип квантования для измерения
@param Величина типа квантования для расчёта времени
@return Возвращает длительность в секундах для множителя типа квантования или значение -1, если часы недействительны

Результат — `` float ``.

Категория — Quartz Clock.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` QuantizationType `` | `` EQuartzCommandQuantization `` | out, reference, const | — |
| `` Multiplier `` | `` float `` | — | `` 1.000000 `` |

`` /Script/AudioMixer.QuartzClockHandle:GetDurationOfQuantizationTypeInSeconds ``

## `` QuartzClockHandle:GetEstimatedRunTime ``

Возвращает время в секундах, отсчитанное часами. Внимание! Из-за задержки значение будет не совсем точным

Результат — `` float ``.

Категория — Quartz Clock Handle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |

`` /Script/AudioMixer.QuartzClockHandle:GetEstimatedRunTime ``

## `` QuartzClockHandle:GetMillisecondsPerTick ``

Блоки получения значения метронома

Результат — `` float ``.

Категория — Quantization.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |

`` /Script/AudioMixer.QuartzClockHandle:GetMillisecondsPerTick ``

## `` QuartzClockHandle:GetSecondsPerTick ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Quantization.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |

`` /Script/AudioMixer.QuartzClockHandle:GetSecondsPerTick ``

## `` QuartzClockHandle:GetThirtySecondNotesPerMinute ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Quantization.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |

`` /Script/AudioMixer.QuartzClockHandle:GetThirtySecondNotesPerMinute ``

## `` QuartzClockHandle:GetTicksPerSecond ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Quantization.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |

`` /Script/AudioMixer.QuartzClockHandle:GetTicksPerSecond ``

## `` QuartzClockHandle:IsClockRunning ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Quartz Clock.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |

`` /Script/AudioMixer.QuartzClockHandle:IsClockRunning ``

## `` QuartzClockHandle:NotifyOnQuantizationBoundary ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Quartz Clock.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` InQuantizationBoundary `` | `` FQuartzQuantizationBoundary `` | — | — |
| `` InDelegate `` | `` FOnQuartzCommandEventBP `` | out, reference, const | — |
| `` InMsOffset `` | `` float `` | — | `` 0.000000 `` |

`` /Script/AudioMixer.QuartzClockHandle:NotifyOnQuantizationBoundary ``

## `` QuartzClockHandle:PauseClock ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Quartz Subsystem.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` ClockHandle `` | `` UQuartzClockHandle* `` | out | — |

`` /Script/AudioMixer.QuartzClockHandle:PauseClock ``

## `` QuartzClockHandle:ResetTransport ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Quartz Clock.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` InDelegate `` | `` FOnQuartzCommandEventBP `` | out, reference, const | — |

`` /Script/AudioMixer.QuartzClockHandle:ResetTransport ``

## `` QuartzClockHandle:ResetTransportQuantized ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Quartz Clock.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` InQuantizationBoundary `` | `` FQuartzQuantizationBoundary `` | — | — |
| `` InDelegate `` | `` FOnQuartzCommandEventBP `` | out, reference, const | — |
| `` ClockHandle `` | `` UQuartzClockHandle* `` | out | — |

`` /Script/AudioMixer.QuartzClockHandle:ResetTransportQuantized ``

## `` QuartzClockHandle:ResumeClock ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Quartz Clock.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` ClockHandle `` | `` UQuartzClockHandle* `` | out | — |

`` /Script/AudioMixer.QuartzClockHandle:ResumeClock ``

## `` QuartzClockHandle:SetBeatsPerMinute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Quantization.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` QuantizationBoundary `` | `` FQuartzQuantizationBoundary `` | out, reference, const | — |
| `` Delegate `` | `` FOnQuartzCommandEventBP `` | out, reference, const | — |
| `` ClockHandle `` | `` UQuartzClockHandle* `` | out | — |
| `` BeatsPerMinute `` | `` float `` | — | `` 60.000000 `` |

`` /Script/AudioMixer.QuartzClockHandle:SetBeatsPerMinute ``

## `` QuartzClockHandle:SetMillisecondsPerTick ``

Изменение метронома (блоки задания значения)

Результат — `` void ``.

Категория — Quantization.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` QuantizationBoundary `` | `` FQuartzQuantizationBoundary `` | out, reference, const | — |
| `` Delegate `` | `` FOnQuartzCommandEventBP `` | out, reference, const | — |
| `` ClockHandle `` | `` UQuartzClockHandle* `` | out | — |
| `` MillisecondsPerTick `` | `` float `` | — | `` 100.000000 `` |

`` /Script/AudioMixer.QuartzClockHandle:SetMillisecondsPerTick ``

## `` QuartzClockHandle:SetSecondsPerTick ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Quantization.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` QuantizationBoundary `` | `` FQuartzQuantizationBoundary `` | out, reference, const | — |
| `` Delegate `` | `` FOnQuartzCommandEventBP `` | out, reference, const | — |
| `` ClockHandle `` | `` UQuartzClockHandle* `` | out | — |
| `` SecondsPerTick `` | `` float `` | — | `` 0.250000 `` |

`` /Script/AudioMixer.QuartzClockHandle:SetSecondsPerTick ``

## `` QuartzClockHandle:SetThirtySecondNotesPerMinute ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Quantization.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` QuantizationBoundary `` | `` FQuartzQuantizationBoundary `` | out, reference, const | — |
| `` Delegate `` | `` FOnQuartzCommandEventBP `` | out, reference, const | — |
| `` ClockHandle `` | `` UQuartzClockHandle* `` | out | — |
| `` ThirtySecondsNotesPerMinute `` | `` float `` | — | `` 960.000000 `` |

`` /Script/AudioMixer.QuartzClockHandle:SetThirtySecondNotesPerMinute ``

## `` QuartzClockHandle:SetTicksPerSecond ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Quantization.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` QuantizationBoundary `` | `` FQuartzQuantizationBoundary `` | out, reference, const | — |
| `` Delegate `` | `` FOnQuartzCommandEventBP `` | out, reference, const | — |
| `` ClockHandle `` | `` UQuartzClockHandle* `` | out | — |
| `` TicksPerSecond `` | `` float `` | — | `` 10.000000 `` |

`` /Script/AudioMixer.QuartzClockHandle:SetTicksPerSecond ``

## `` QuartzClockHandle:StartClock ``

Работа с часами

Результат — `` void ``.

Категория — Quartz Clock.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` ClockHandle `` | `` UQuartzClockHandle* `` | out | — |

`` /Script/AudioMixer.QuartzClockHandle:StartClock ``

## `` QuartzClockHandle:StartOtherClock ``

работа с "другими" часами

Результат — `` void ``.

Категория — Quartz Clock.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` OtherClockName `` | `` FName `` | — | — |
| `` InQuantizationBoundary `` | `` FQuartzQuantizationBoundary `` | — | — |
| `` InDelegate `` | `` FOnQuartzCommandEventBP `` | out, reference, const | — |

`` /Script/AudioMixer.QuartzClockHandle:StartOtherClock ``

## `` QuartzClockHandle:StopClock ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Quartz Subsystem.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` CancelPendingEvents `` | `` bool `` | — | — |
| `` ClockHandle `` | `` UQuartzClockHandle* `` | out | — |

`` /Script/AudioMixer.QuartzClockHandle:StopClock ``

## `` QuartzClockHandle:SubscribeToAllQuantizationEvents ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Quartz Clock.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` OnQuantizationEvent `` | `` FOnQuartzMetronomeEventBP `` | out, reference, const | — |
| `` ClockHandle `` | `` UQuartzClockHandle* `` | out | — |

`` /Script/AudioMixer.QuartzClockHandle:SubscribeToAllQuantizationEvents ``

## `` QuartzClockHandle:SubscribeToQuantizationEvent ``

Подписка на метроном

Результат — `` void ``.

Категория — Quartz Clock.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` InQuantizationBoundary `` | `` EQuartzCommandQuantization `` | — | — |
| `` OnQuantizationEvent `` | `` FOnQuartzMetronomeEventBP `` | out, reference, const | — |
| `` ClockHandle `` | `` UQuartzClockHandle* `` | out | — |

`` /Script/AudioMixer.QuartzClockHandle:SubscribeToQuantizationEvent ``

## `` QuartzClockHandle:UnsubscribeFromAllTimeDivisions ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Quartz Clock.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` ClockHandle `` | `` UQuartzClockHandle* `` | out | — |

`` /Script/AudioMixer.QuartzClockHandle:UnsubscribeFromAllTimeDivisions ``

## `` QuartzClockHandle:UnsubscribeFromTimeDivision ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Quartz Clock.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` InQuantizationBoundary `` | `` EQuartzCommandQuantization `` | — | — |
| `` ClockHandle `` | `` UQuartzClockHandle* `` | out | — |

`` /Script/AudioMixer.QuartzClockHandle:UnsubscribeFromTimeDivision ``

## `` QuartzSubsystem:CreateNewClock ``

Создание часов
создать новые часы (или вернуть дескриптор, если они уже существуют)

Результат — `` UQuartzClockHandle* ``.

Категория — Quartz Clock Handle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` ClockName `` | `` FName `` | — | — |
| `` InSettings `` | `` FQuartzClockSettings `` | — | — |
| `` bOverrideSettingsIfClockExists `` | `` bool `` | — | `` false `` |
| `` bUseAudioEngineClockManager `` | `` bool `` | — | `` true `` |

`` /Script/AudioMixer.QuartzSubsystem:CreateNewClock ``

## `` QuartzSubsystem:DeleteClockByHandle ``

удаление существующих часов с указанным дескриптором часов

Результат — `` void ``.

Категория — Quartz Clock Handle.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` InClockHandle `` | `` UQuartzClockHandle* `` | out, reference | — |

`` /Script/AudioMixer.QuartzSubsystem:DeleteClockByHandle ``

## `` QuartzSubsystem:DeleteClockByName ``

удаление существующих часов с указанным названием

Результат — `` void ``.

Категория — Quartz Clock Handle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` ClockName `` | `` FName `` | — | — |

`` /Script/AudioMixer.QuartzSubsystem:DeleteClockByName ``

## `` QuartzSubsystem:DoesClockExist ``

возвращает значение true, если часы существуют

Результат — `` bool ``.

Категория — Quartz Clock Handle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` ClockName `` | `` FName `` | — | — |

`` /Script/AudioMixer.QuartzSubsystem:DoesClockExist ``

## `` QuartzSubsystem:GetAudioRenderThreadToGameThreadAverageLatency ``

данные задержки (Поток вывода звука на динамики -> Поток игры)

Результат — `` float ``.

Категория — Quartz Subsystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AudioMixer.QuartzSubsystem:GetAudioRenderThreadToGameThreadAverageLatency ``

## `` QuartzSubsystem:GetAudioRenderThreadToGameThreadMaxLatency ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Quartz Subsystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AudioMixer.QuartzSubsystem:GetAudioRenderThreadToGameThreadMaxLatency ``

## `` QuartzSubsystem:GetAudioRenderThreadToGameThreadMinLatency ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Quartz Subsystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AudioMixer.QuartzSubsystem:GetAudioRenderThreadToGameThreadMinLatency ``

## `` QuartzSubsystem:GetCurrentClockTimestamp ``

Получает временную метку для часов

Результат — `` FQuartzTransportTimeStamp ``.

Категория — Quartz Clock Handle.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` InClockName `` | `` FName `` | out, reference, const | — |

`` /Script/AudioMixer.QuartzSubsystem:GetCurrentClockTimestamp ``

## `` QuartzSubsystem:GetDurationOfQuantizationTypeInSeconds ``

Возвращает длительность в секундах для заданного типа квантования

Результат — `` float ``.

Категория — Quartz Clock Handle.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` ClockName `` | `` FName `` | — | — |
| `` QuantizationType `` | `` EQuartzCommandQuantization `` | out, reference, const | — |
| `` Multiplier `` | `` float `` | — | `` 1.000000 `` |

`` /Script/AudioMixer.QuartzSubsystem:GetDurationOfQuantizationTypeInSeconds ``

## `` QuartzSubsystem:GetEstimatedClockRunTime ``

Возвращает время в секундах, отсчитанное часами. Внимание! Из-за задержки значение будет не совсем точным

Результат — `` float ``.

Категория — Quartz Clock Handle.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` InClockName `` | `` FName `` | out, reference, const | — |

`` /Script/AudioMixer.QuartzSubsystem:GetEstimatedClockRunTime ``

## `` QuartzSubsystem:GetGameThreadToAudioRenderThreadAverageLatency ``

данные задержки (Поток игры -> Поток вывода звука на динамики)

Результат — `` float ``.

Категория — Quartz Subsystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |

`` /Script/AudioMixer.QuartzSubsystem:GetGameThreadToAudioRenderThreadAverageLatency ``

## `` QuartzSubsystem:GetGameThreadToAudioRenderThreadMaxLatency ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Quartz Subsystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |

`` /Script/AudioMixer.QuartzSubsystem:GetGameThreadToAudioRenderThreadMaxLatency ``

## `` QuartzSubsystem:GetGameThreadToAudioRenderThreadMinLatency ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Quartz Subsystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |

`` /Script/AudioMixer.QuartzSubsystem:GetGameThreadToAudioRenderThreadMinLatency ``

## `` QuartzSubsystem:GetHandleForClock ``

получить дескриптор для существующих часов

Результат — `` UQuartzClockHandle* ``.

Категория — Quartz Clock Handle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` ClockName `` | `` FName `` | — | — |

`` /Script/AudioMixer.QuartzSubsystem:GetHandleForClock ``

## `` QuartzSubsystem:GetRoundTripAverageLatency ``

данные задержки (Приём-передача)

Результат — `` float ``.

Категория — Quartz Subsystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |

`` /Script/AudioMixer.QuartzSubsystem:GetRoundTripAverageLatency ``

## `` QuartzSubsystem:GetRoundTripMaxLatency ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Quartz Subsystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |

`` /Script/AudioMixer.QuartzSubsystem:GetRoundTripMaxLatency ``

## `` QuartzSubsystem:GetRoundTripMinLatency ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Quartz Subsystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |

`` /Script/AudioMixer.QuartzSubsystem:GetRoundTripMinLatency ``

## `` QuartzSubsystem:IsClockRunning ``

возвращает значение true, если часы работают

Результат — `` bool ``.

Категория — Quartz Clock Handle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` ClockName `` | `` FName `` | — | — |

`` /Script/AudioMixer.QuartzSubsystem:IsClockRunning ``

## `` QuartzSubsystem:IsQuartzEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Quartz Clock Handle.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AudioMixer.QuartzSubsystem:IsQuartzEnabled ``

## `` QuartzSubsystem:SetQuartzSubsystemTickableWhenPaused ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Quartz Subsystem.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInTickableWhenPaused `` | `` bool `` | const | — |

`` /Script/AudioMixer.QuartzSubsystem:SetQuartzSubsystemTickableWhenPaused ``

## `` ScrubbedSound:GetPlayheadTime ``

Возвращает текущее значение указателя воспроизведения

Результат — `` float ``.

Категория — Scrubbing.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AudioMixer.ScrubbedSound:GetPlayheadTime ``

## `` ScrubbedSound:SetGrainDurationRange ``

Задаёт диапазон длительности грануляции для прокрутки.

Результат — `` void ``.

Категория — Scrubbing.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InGrainDurationRangeSeconds `` | `` FVector2D `` | out, reference, const | — |

`` /Script/AudioMixer.ScrubbedSound:SetGrainDurationRange ``

## `` ScrubbedSound:SetIsScrubbing ``

Указывает, выполняется ли в данный момент перемотка

Результат — `` void ``.

Категория — Scrubbing.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInIsScrubbing `` | `` bool `` | — | — |

`` /Script/AudioMixer.ScrubbedSound:SetIsScrubbing ``

## `` ScrubbedSound:SetIsScrubbingWhileStationary ``

Указывает, должна ли выполняться перемотка, когда указатель воспроизведения неподвижен (после достижения указателя цели)

Результат — `` void ``.

Категория — Scrubbing.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInScrubWhileStationary `` | `` bool `` | — | — |

`` /Script/AudioMixer.ScrubbedSound:SetIsScrubbingWhileStationary ``

## `` ScrubbedSound:SetPlayheadTime ``

Задаёт время прокрутки в секундах

Результат — `` void ``.

Категория — Scrubbing.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPlayheadTimeSeconds `` | `` float `` | — | — |

`` /Script/AudioMixer.ScrubbedSound:SetPlayheadTime ``

## `` ScrubbedSound:SetSoundWave ``

Задаёт звуковой файл для прокрутки

Результат — `` void ``.

Категория — Scrubbing.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSoundWave `` | `` USoundWave* `` | — | — |

`` /Script/AudioMixer.ScrubbedSound:SetSoundWave ``

## `` SubmixEffectDynamicsProcessorPreset:ResetKey ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AudioMixer.SubmixEffectDynamicsProcessorPreset:ResetKey ``

## `` SubmixEffectDynamicsProcessorPreset:SetAudioBus ``

Устанавливает ввод исходной опорной точки в качестве предоставленного вывода AudioBus.  При отсутствии объекта опорная точка устанавливается
на вводе эффекта.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AudioBus `` | `` UAudioBus* `` | — | — |

`` /Script/AudioMixer.SubmixEffectDynamicsProcessorPreset:SetAudioBus ``

## `` SubmixEffectDynamicsProcessorPreset:SetExternalSubmix ``

Устанавливает ввод исходной опорной точки в качестве предоставленного вывода субмикса.  При отсутствии объекта опорная точка устанавливается
на вводе эффекта.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Submix `` | `` USoundSubmix* `` | — | — |

`` /Script/AudioMixer.SubmixEffectDynamicsProcessorPreset:SetExternalSubmix ``

## `` SubmixEffectDynamicsProcessorPreset:SetSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Settings `` | `` FSubmixEffectDynamicsProcessorSettings `` | out, reference, const | — |

`` /Script/AudioMixer.SubmixEffectDynamicsProcessorPreset:SetSettings ``

## `` SubmixEffectReverbPreset:SetSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FSubmixEffectReverbSettings `` | out, reference, const | — |

`` /Script/AudioMixer.SubmixEffectReverbPreset:SetSettings ``

## `` SubmixEffectReverbPreset:SetSettingsWithReverbEffect ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InReverbEffect `` | `` UReverbEffect* `` | const | — |
| `` WetLevel `` | `` float `` | const | — |
| `` DryLevel `` | `` float `` | const | `` 0.000000 `` |

`` /Script/AudioMixer.SubmixEffectReverbPreset:SetSettingsWithReverbEffect ``

## `` SubmixEffectSubmixEQPreset:SetSettings ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio|Effects.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` FSubmixEffectSubmixEQSettings `` | out, reference, const | — |

`` /Script/AudioMixer.SubmixEffectSubmixEQPreset:SetSettings ``

## `` SynthComponent:AdjustVolume ``

Эта функция позволяет разработчикам запускать регулировку громкости воспроизведения экземпляра звука с возможностью плавного применения кривой во времени.
@param AdjustVolumeDuration Длительность интерполяции между исходной и новой громкостью.
@param AdjustVolumeLevel Новая громкость, устанавливаемая для звукового компонента.
@param FadeCurve Кривая, используемая для интерполяции между прежней и новой громкостью.

Результат — `` void ``.

Категория — Audio|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AdjustVolumeDuration `` | `` float `` | — | — |
| `` AdjustVolumeLevel `` | `` float `` | — | — |
| `` FadeCurve `` | `` EAudioFaderCurve `` | const | `` Linear `` |

`` /Script/AudioMixer.SynthComponent:AdjustVolume ``

## `` SynthComponent:FadeIn ``

Эта функция позволяет разработчикам вызвать воспроизведение экземпляра звукового компонента с применением кривой громкости во времени.
Параметры позволяют разработчикам задать продолжительность перехода, форму кривой и время начала при поиске в звуковом ресурсе.

@param FadeInDuration За какое время достигается уровень FadeVolumeLevel
@param FadeVolumeLevel Процент от вычисленного уровня громкости AudioComponent, до которого происходит переход
@param FadeCurve Кривая, которую следует использовать при интерполяции между старым и новым уровнем громкости

Результат — `` void ``.

Категория — Audio|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FadeInDuration `` | `` float `` | — | — |
| `` FadeVolumeLevel `` | `` float `` | — | `` 1.000000 `` |
| `` StartTime `` | `` float `` | — | `` 0.000000 `` |
| `` FadeCurve `` | `` EAudioFaderCurve `` | const | `` Linear `` |

`` /Script/AudioMixer.SynthComponent:FadeIn ``

## `` SynthComponent:FadeOut ``

Эта функция позволяет разработчикам вызвать отложенную остановку воспроизведения экземпляра аудиокомпонента с применением
кривой громкости во времени. Параметры позволяют разработчикам задать продолжительность затухания и форму кривой.

@param FadeOutDuration за какое время достигается уровень FadeVolumeLevel
@param FadeVolumeLevel процент от вычисленного уровня громкости AudioComponent, до которого происходит затухание
@param FadeCurve Кривая, которую следует использовать при интерполяции между старым и новым уровнем громкости

Результат — `` void ``.

Категория — Audio|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FadeOutDuration `` | `` float `` | — | — |
| `` FadeVolumeLevel `` | `` float `` | — | — |
| `` FadeCurve `` | `` EAudioFaderCurve `` | const | `` Linear `` |

`` /Script/AudioMixer.SynthComponent:FadeOut ``

## `` SynthComponent:GetModulators ``

Получает набор активных в настоящий момент модуляторов для данной точки назначения модуляции.
@param Destination Точка назначения, из которой извлекают модуляторы.
@return Возвращает набор модуляторов, применённых к компоненту в данной точке назначения.

Результат — `` TSet<USoundModulatorBase*> ``.

Категория — Audio|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Destination `` | `` EModulationDestination `` | const | — |

`` /Script/AudioMixer.SynthComponent:GetModulators ``

## `` SynthComponent:IsPlaying ``

Возвращает значение true, если этот компонент воспроизводится в настоящее время.

Результат — `` bool ``.

Категория — Synth|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AudioMixer.SynthComponent:IsPlaying ``

## `` SynthComponent:SetAudioBusSendPostEffect ``

Задаёт объём звука, передаваемого на данный AudioBus (после применения эффекта).

Результат — `` void ``.

Категория — Audio|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AudioBus `` | `` UAudioBus* `` | — | — |
| `` AudioBusSendLevel `` | `` float `` | — | — |

`` /Script/AudioMixer.SynthComponent:SetAudioBusSendPostEffect ``

## `` SynthComponent:SetAudioBusSendPreEffect ``

Задаёт объём звука, передаваемого на данный AudioBus (до применения эффекта).

Результат — `` void ``.

Категория — Audio|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` AudioBus `` | `` UAudioBus* `` | — | — |
| `` AudioBusSendLevel `` | `` float `` | — | — |

`` /Script/AudioMixer.SynthComponent:SetAudioBusSendPreEffect ``

## `` SynthComponent:SetLowPassFilterEnabled ``

Указывает, включён или нет фильтр низких частот на аудиокомпоненте.

Результат — `` void ``.

Категория — Audio|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLowPassFilterEnabled `` | `` bool `` | — | — |

`` /Script/AudioMixer.SynthComponent:SetLowPassFilterEnabled ``

## `` SynthComponent:SetLowPassFilterFrequency ``

Устанавливает частоту фильтра низких частот аудиокомпонента.

Результат — `` void ``.

Категория — Audio|Components|Audio.

Флаги — RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLowPassFilterFrequency `` | `` float `` | — | — |

`` /Script/AudioMixer.SynthComponent:SetLowPassFilterFrequency ``

## `` SynthComponent:SetModulationRouting ``

Задаёт маршрутизацию для одной из данных точек назначения модуляции компонентов синтезатора.
@param Modulators Набор модуляторов, применяемых к данной точке назначения компонента.
@param Destination Точка назначения, для которой назначаются модуляторы.
@param RoutingMethod Метод маршрутизации, используемый с данным модулятором.

Результат — `` void ``.

Категория — Audio|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Modulators `` | `` TSet<USoundModulatorBase*> `` | out, reference, const | — |
| `` Destination `` | `` EModulationDestination `` | const | — |
| `` RoutingMethod `` | `` EModulationRouting `` | const | `` Inherit `` |

`` /Script/AudioMixer.SynthComponent:SetModulationRouting ``

## `` SynthComponent:SetOutputToBusOnly ``

Указывает, выводит или нет компонент синтезатора свой звук на какой-либо источник или аудиошины.

Результат — `` void ``.

Категория — Audio|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInOutputToBusOnly `` | `` bool `` | — | — |

`` /Script/AudioMixer.SynthComponent:SetOutputToBusOnly ``

## `` SynthComponent:SetSourceBusSendPostEffect ``

Задаёт объём звука, передаваемого на данный SourceBus (после применения эффекта).

Результат — `` void ``.

Категория — Audio|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SoundSourceBus `` | `` USoundSourceBus* `` | — | — |
| `` SourceBusSendLevel `` | `` float `` | — | — |

`` /Script/AudioMixer.SynthComponent:SetSourceBusSendPostEffect ``

## `` SynthComponent:SetSourceBusSendPreEffect ``

Задаёт объём звука, передаваемого на данный SourceBus (до применения эффекта).

Результат — `` void ``.

Категория — Audio|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SoundSourceBus `` | `` USoundSourceBus* `` | — | — |
| `` SourceBusSendLevel `` | `` float `` | — | — |

`` /Script/AudioMixer.SynthComponent:SetSourceBusSendPreEffect ``

## `` SynthComponent:SetSubmixSend ``

Задаёт объём звука, передаваемого на данный субмикс.

Результат — `` void ``.

Категория — Audio|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Submix `` | `` USoundSubmixBase* `` | — | — |
| `` SendLevel `` | `` float `` | — | — |

`` /Script/AudioMixer.SynthComponent:SetSubmixSend ``

## `` SynthComponent:SetVolumeMultiplier ``

Задать новый множитель уровня громкости

Результат — `` void ``.

Категория — Audio|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` VolumeMultiplier `` | `` float `` | — | — |

`` /Script/AudioMixer.SynthComponent:SetVolumeMultiplier ``

## `` SynthComponent:Start ``

Запускает синтезатор, создающий звук.

Результат — `` void ``.

Категория — Synth|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AudioMixer.SynthComponent:Start ``

## `` SynthComponent:Stop ``

Останавливает синтезатор, создающий звук.

Результат — `` void ``.

Категория — Synth|Components|Audio.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/AudioMixer.SynthComponent:Stop ``

