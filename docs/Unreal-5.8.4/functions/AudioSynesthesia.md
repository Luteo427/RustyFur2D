# AudioSynesthesia

[Все модули](README.md)

## `` ConstantQAnalyzer:GetCenterFrequencies ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OutCenterFrequencies `` | `` TArray<float> `` | out | — |

`` /Script/AudioSynesthesia.ConstantQAnalyzer:GetCenterFrequencies ``

## `` ConstantQAnalyzer:GetNumCenterFrequencies ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AudioSynesthesia.ConstantQAnalyzer:GetNumCenterFrequencies ``

## `` ConstantQNRT:GetChannelConstantQAtTime ``

Получить значение CQT для указанного канала для анализируемого звука в заданное время.

Результат — `` void ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSeconds `` | `` float `` | const | — |
| `` InChannel `` | `` int32 `` | const | — |
| `` OutConstantQ `` | `` TArray<float> `` | out | — |

`` /Script/AudioSynesthesia.ConstantQNRT:GetChannelConstantQAtTime ``

## `` ConstantQNRT:GetNormalizedChannelConstantQAtTime ``

Получить значение CQT для указанного канала для анализируемого звука в заданное время.

Результат — `` void ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSeconds `` | `` float `` | const | — |
| `` InChannel `` | `` int32 `` | const | — |
| `` OutConstantQ `` | `` TArray<float> `` | out | — |

`` /Script/AudioSynesthesia.ConstantQNRT:GetNormalizedChannelConstantQAtTime ``

## `` LKFSNRT:GetChannelLoudnessAtTime ``

Получить значение громкости для указанного канала для анализируемого звука в заданное время.

Результат — `` void ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSeconds `` | `` float `` | const | — |
| `` InChannel `` | `` int32 `` | const | — |
| `` OutLoudness `` | `` float `` | out | — |

`` /Script/AudioSynesthesia.LKFSNRT:GetChannelLoudnessAtTime ``

## `` LKFSNRT:GetGatedLoudness ``

Вернуть ограниченную громкость для комбинации всех аудиоканалов.

Результат — `` float ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AudioSynesthesia.LKFSNRT:GetGatedLoudness ``

## `` LKFSNRT:GetGatedLoudnessForChannel ``

Вернуть ограниченную громкость для конкретного аудиоканала.

Результат — `` float ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChannel `` | `` int32 `` | — | — |

`` /Script/AudioSynesthesia.LKFSNRT:GetGatedLoudnessForChannel ``

## `` LKFSNRT:GetIntegratedLoudness ``

Вернуть интегрированную (среднюю) громкость для комбинации всех аудиоканалов.

Результат — `` float ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AudioSynesthesia.LKFSNRT:GetIntegratedLoudness ``

## `` LKFSNRT:GetIntegratedLoudnessForChannel ``

Вернуть интегрированную (среднюю) громкость для конкретного аудиоканала.

Результат — `` float ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChannel `` | `` int32 `` | — | — |

`` /Script/AudioSynesthesia.LKFSNRT:GetIntegratedLoudnessForChannel ``

## `` LKFSNRT:GetLoudnessAtTime ``

Получить общее значение громкости для анализируемого звука в заданное время.

Результат — `` void ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSeconds `` | `` float `` | const | — |
| `` OutLoudness `` | `` float `` | out | — |

`` /Script/AudioSynesthesia.LKFSNRT:GetLoudnessAtTime ``

## `` LKFSNRT:GetLoudnessData ``

Вернуть весь массив данных громкости для комбинации всех аудиоканалов.

Результат — `` TArray<FLKFSNRTResults> ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AudioSynesthesia.LKFSNRT:GetLoudnessData ``

## `` LKFSNRT:GetLoudnessDataAtTime ``

Вернуть данные текущей громкости для комбинации всех аудиоканалов в конкретное время.

Результат — `` FLKFSNRTResults ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSeconds `` | `` float `` | const | — |

`` /Script/AudioSynesthesia.LKFSNRT:GetLoudnessDataAtTime ``

## `` LKFSNRT:GetLoudnessDataForChannel ``

Вернуть весь массив данных громкости для конкретного аудиоканала.

Результат — `` TArray<FLKFSNRTResults> ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InChannel `` | `` int32 `` | — | — |

`` /Script/AudioSynesthesia.LKFSNRT:GetLoudnessDataForChannel ``

## `` LKFSNRT:GetLoudnessDataForChannelAtTime ``

Вернуть данные текущей громкости для конкретного времени и аудиоканала.

Результат — `` FLKFSNRTResults ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSeconds `` | `` float `` | const | — |
| `` InChannel `` | `` int32 `` | — | — |

`` /Script/AudioSynesthesia.LKFSNRT:GetLoudnessDataForChannelAtTime ``

## `` LoudnessNRT:GetChannelLoudnessAtTime ``

Получить значение громкости для указанного канала для анализируемого звука в заданное время.

Результат — `` void ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSeconds `` | `` float `` | const | — |
| `` InChannel `` | `` int32 `` | const | — |
| `` OutLoudness `` | `` float `` | out | — |

`` /Script/AudioSynesthesia.LoudnessNRT:GetChannelLoudnessAtTime ``

## `` LoudnessNRT:GetLoudnessAtTime ``

Получить общее значение громкости для анализируемого звука в заданное время.

Результат — `` void ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSeconds `` | `` float `` | const | — |
| `` OutLoudness `` | `` float `` | out | — |

`` /Script/AudioSynesthesia.LoudnessNRT:GetLoudnessAtTime ``

## `` LoudnessNRT:GetNormalizedChannelLoudnessAtTime ``

Получить нормализованное значение громкости для указанного канала для анализируемого звука в заданное время. Нормализованное
значение громкости всегда находится в диапазоне между 0,0 и 1,0. Значение 0,0 относится к минимальному уровню шума,
а 1,0 — к максимальной громкости звука.

Результат — `` void ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSeconds `` | `` float `` | const | — |
| `` InChannel `` | `` int32 `` | const | — |
| `` OutLoudness `` | `` float `` | out | — |

`` /Script/AudioSynesthesia.LoudnessNRT:GetNormalizedChannelLoudnessAtTime ``

## `` LoudnessNRT:GetNormalizedLoudnessAtTime ``

Получить нормализованное общее значение громкости для анализируемого звука в заданное время. Нормализованное значение
громкости всегда находится в диапазоне между 0,0 и 1,0. Значение 0,0 относится к минимальному уровню шума, а 1,0 —
к максимальной громкости звука.

Результат — `` void ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSeconds `` | `` float `` | const | — |
| `` OutLoudness `` | `` float `` | out | — |

`` /Script/AudioSynesthesia.LoudnessNRT:GetNormalizedLoudnessAtTime ``

## `` OnConstantQResults__DelegateSignature ``

Delegate to receive all ConstantQ results per channel (time-stamped in an array) since last delegate call. If bDownmixToMono setting is true, results will be in channel index 0.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChannelIndex `` | `` int32 `` | — | — |
| `` ConstantQResults `` | `` TArray<FConstantQResults> `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnConstantQResults__DelegateSignature ``

## `` OnLatestConstantQResults__DelegateSignature ``

Delegate to receive only the most recent overall ConstantQ result per channel. If bDownmixToMono setting is true, results will be in channel index 0.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChannelIndex `` | `` int32 `` | — | — |
| `` LatestConstantQResults `` | `` FConstantQResults `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnLatestConstantQResults__DelegateSignature ``

## `` OnLatestOverallLKFSResults__DelegateSignature ``

Delegate to receive only the most recent overall meter results.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LatestOverallLKFSResults `` | `` FLKFSResults `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnLatestOverallLKFSResults__DelegateSignature ``

## `` OnLatestOverallLoudnessResults__DelegateSignature ``

Delegate to receive only the most recent overall loudness result.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LatestOverallLoudnessResults `` | `` FLoudnessResults `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnLatestOverallLoudnessResults__DelegateSignature ``

## `` OnLatestOverallMeterResults__DelegateSignature ``

Delegate to receive only the most recent overall meter results.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LatestOverallMeterResults `` | `` FMeterResults `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnLatestOverallMeterResults__DelegateSignature ``

## `` OnLatestPerChannelLKFSResults__DelegateSignature ``

Delegate to receive only the most recent overall meter result per channel.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChannelIndex `` | `` int32 `` | — | — |
| `` LatestLKFSResults `` | `` FLKFSResults `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnLatestPerChannelLKFSResults__DelegateSignature ``

## `` OnLatestPerChannelLoudnessResults__DelegateSignature ``

Delegate to receive only the most recent overall loudness result per channel.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChannelIndex `` | `` int32 `` | — | — |
| `` LatestLoudnessResults `` | `` FLoudnessResults `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnLatestPerChannelLoudnessResults__DelegateSignature ``

## `` OnLatestPerChannelMeterResults__DelegateSignature ``

Delegate to receive only the most recent overall meter result per channel.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChannelIndex `` | `` int32 `` | — | — |
| `` LatestMeterResults `` | `` FMeterResults `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnLatestPerChannelMeterResults__DelegateSignature ``

## `` OnLatestSpectrumResults__DelegateSignature ``

Delegate to receive only the most recent overall spectrum result per channel. If bDownmixToMono setting is true, results will be in channel index 0.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChannelIndex `` | `` int32 `` | — | — |
| `` LatestSpectrumResults `` | `` FSynesthesiaSpectrumResults `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnLatestSpectrumResults__DelegateSignature ``

## `` OnOverallLKFSResults__DelegateSignature ``

Delegate to receive all overall loudness results (time-stamped in an array) since last delegate call.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LKFSResults `` | `` TArray<FLKFSResults> `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnOverallLKFSResults__DelegateSignature ``

## `` OnOverallLoudnessResults__DelegateSignature ``

Delegate to receive all overall loudness results (time-stamped in an array) since last delegate call.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OverallLoudnessResults `` | `` TArray<FLoudnessResults> `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnOverallLoudnessResults__DelegateSignature ``

## `` OnOverallMeterResults__DelegateSignature ``

Delegate to receive all overall loudness results (time-stamped in an array) since last delegate call.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` MeterResults `` | `` TArray<FMeterResults> `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnOverallMeterResults__DelegateSignature ``

## `` OnPerChannelLKFSResults__DelegateSignature ``

Delegate to receive all meter results per channel (time-stamped in an array) since last delegate call.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChannelIndex `` | `` int32 `` | — | — |
| `` LKFSResults `` | `` TArray<FLKFSResults> `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnPerChannelLKFSResults__DelegateSignature ``

## `` OnPerChannelLoudnessResults__DelegateSignature ``

Delegate to receive all loudness results per channel (time-stamped in an array) since last delegate call.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChannelIndex `` | `` int32 `` | — | — |
| `` LoudnessResults `` | `` TArray<FLoudnessResults> `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnPerChannelLoudnessResults__DelegateSignature ``

## `` OnPerChannelMeterResults__DelegateSignature ``

Delegate to receive all meter results per channel (time-stamped in an array) since last delegate call.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChannelIndex `` | `` int32 `` | — | — |
| `` MeterResults `` | `` TArray<FMeterResults> `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnPerChannelMeterResults__DelegateSignature ``

## `` OnSpectrumResults__DelegateSignature ``

Delegate to receive all spectrum results per channel (time-stamped in an array) since last delegate call. If bDownmixToMono setting is true, results will be in channel index 0.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChannelIndex `` | `` int32 `` | — | — |
| `` SpectrumResults `` | `` TArray<FSynesthesiaSpectrumResults> `` | out, reference, const | — |

`` /Script/AudioSynesthesia.OnSpectrumResults__DelegateSignature ``

## `` OnsetNRT:GetChannelOnsetsBetweenTimes ``

Возвращает вступления, произошедшие в промежутке между начальной и конечной временными метками.

Результат — `` void ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStartSeconds `` | `` float `` | const | — |
| `` InEndSeconds `` | `` float `` | const | — |
| `` InChannel `` | `` int32 `` | const | — |
| `` OutOnsetTimestamps `` | `` TArray<float> `` | out | — |
| `` OutOnsetStrengths `` | `` TArray<float> `` | out | — |

`` /Script/AudioSynesthesia.OnsetNRT:GetChannelOnsetsBetweenTimes ``

## `` OnsetNRT:GetNormalizedChannelOnsetsBetweenTimes ``

Получить значение CQT для указанного канала для анализируемого звука в заданное время.

Результат — `` void ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStartSeconds `` | `` float `` | const | — |
| `` InEndSeconds `` | `` float `` | const | — |
| `` InChannel `` | `` int32 `` | const | — |
| `` OutOnsetTimestamps `` | `` TArray<float> `` | out | — |
| `` OutOnsetStrengths `` | `` TArray<float> `` | out | — |

`` /Script/AudioSynesthesia.OnsetNRT:GetNormalizedChannelOnsetsBetweenTimes ``

## `` SynesthesiaSpectrumAnalyzer:GetCenterFrequencies ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSampleRate `` | `` float `` | const | — |
| `` OutCenterFrequencies `` | `` TArray<float> `` | out | — |

`` /Script/AudioSynesthesia.SynesthesiaSpectrumAnalyzer:GetCenterFrequencies ``

## `` SynesthesiaSpectrumAnalyzer:GetNumCenterFrequencies ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/AudioSynesthesia.SynesthesiaSpectrumAnalyzer:GetNumCenterFrequencies ``

