# AudioAnalyzer

[Все модули](README.md)

## `` AudioAnalyzer:StartAnalyzing ``

Запускает анализ звука с заданной аудиошины. Опционально переопределить желаемую для анализа аудиошину.

Результат — `` void ``.

Категория — AudioAnalyzer.

Флаги — Final, RequiredAPI, BlueprintCosmetic, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` AudioBusToAnalyze `` | `` UAudioBus* `` | — | — |

`` /Script/AudioAnalyzer.AudioAnalyzer:StartAnalyzing ``

## `` AudioAnalyzer:StopAnalyzing ``

Останавливает анализ аудио

Результат — `` void ``.

Категория — AudioAnalyzer.

Флаги — Final, RequiredAPI, BlueprintCosmetic, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | `` None `` |

`` /Script/AudioAnalyzer.AudioAnalyzer:StopAnalyzing ``

## `` AudioAnalyzerNRT:AnalyzeAudio ``

Выполняет анализ аудио

Результат — `` void ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

`` /Script/AudioAnalyzer.AudioAnalyzerNRT:AnalyzeAudio ``

## `` AudioAnalyzerNRT:SetSound ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Audio Analyzer.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, EditorOnly.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSound `` | `` USoundWave* `` | — | — |

`` /Script/AudioAnalyzer.AudioAnalyzerNRT:SetSound ``

## `` OnAudioAnalyzerNRTAnalysisComplete__DelegateSignature ``

Delegate to receive all meter results per channel (time-stamped in an array) since last delegate call.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/AudioAnalyzer.OnAudioAnalyzerNRTAnalysisComplete__DelegateSignature ``

