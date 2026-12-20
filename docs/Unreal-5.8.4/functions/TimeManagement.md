# TimeManagement

[Все модули](README.md)

## `` MusicalTimeFunctionLibrary:BarAndBeat ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Utilities|Musical Time.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMusicalTime `` | `` FMusicalTime `` | out, reference, const | — |
| `` Bar `` | `` int32 `` | out | — |
| `` Beat `` | `` float `` | out | — |

`` /Script/TimeManagement.MusicalTimeFunctionLibrary:BarAndBeat ``

## `` MusicalTimeFunctionLibrary:FractionalBars ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Utilities|Musical Time.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMusicalTime `` | `` FMusicalTime `` | out, reference, const | — |

`` /Script/TimeManagement.MusicalTimeFunctionLibrary:FractionalBars ``

## `` MusicalTimeFunctionLibrary:FractionalBeatsInBar ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Utilities|Musical Time.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMusicalTime `` | `` FMusicalTime `` | out, reference, const | — |

`` /Script/TimeManagement.MusicalTimeFunctionLibrary:FractionalBeatsInBar ``

## `` MusicalTimeFunctionLibrary:IsValid ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Utilities|Musical Time.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMusicalTime `` | `` FMusicalTime `` | out, reference, const | — |

`` /Script/TimeManagement.MusicalTimeFunctionLibrary:IsValid ``

## `` TimeManagementBlueprintLibrary:Add_FrameNumberFrameNumber ``

Сложение (FrameNumber A + FrameNumber B)

Результат — `` FFrameNumber ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FFrameNumber `` | — | — |
| `` B `` | `` FFrameNumber `` | — | — |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:Add_FrameNumberFrameNumber ``

## `` TimeManagementBlueprintLibrary:Add_FrameNumberInteger ``

Сложение (FrameNumber A + int B)

Результат — `` FFrameNumber ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FFrameNumber `` | — | — |
| `` B `` | `` int32 `` | — | — |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:Add_FrameNumberInteger ``

## `` TimeManagementBlueprintLibrary:Conv_FrameNumberToInteger ``

Конвертирует FrameNumber в int32 для использования в функциях, которые для удобства применяют значений счётчика кадров int32.

Результат — `` int32 ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFrameNumber `` | `` FFrameNumber `` | out, reference, const | — |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:Conv_FrameNumberToInteger ``

## `` TimeManagementBlueprintLibrary:Conv_FrameRateToInterval ``

Преобразует частоту кадров в интервал (значение с плавающей запятой), представляющий время кадра в секундах, например: 1/30 возвращает 0,0333333

Результат — `` float ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFrameRate `` | `` FFrameRate `` | const | — |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:Conv_FrameRateToInterval ``

## `` TimeManagementBlueprintLibrary:Conv_FrameRateToSeconds ``

В метаданных движка назначение этой функции не описано.

Результат — `` float ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFrameRate `` | `` FFrameRate `` | out, reference, const | — |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:Conv_FrameRateToSeconds ``

## `` TimeManagementBlueprintLibrary:Conv_QualifiedFrameTimeToSeconds ``

Конвертирует QualifiedFrameTime в секунды.

Результат — `` float ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFrameTime `` | `` FQualifiedFrameTime `` | out, reference, const | — |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:Conv_QualifiedFrameTimeToSeconds ``

## `` TimeManagementBlueprintLibrary:Conv_TimecodeToString ``

Преобразует временной код в строку (чч:мм:сс:кк). Если задано значение bForceSignDisplay, знак числа будет всегда добавляться к началу, а не только при обозначении отрицательного времени.

Результат — `` FString ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTimecode `` | `` FTimecode `` | out, reference, const | — |
| `` bForceSignDisplay `` | `` bool `` | — | `` false `` |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:Conv_TimecodeToString ``

## `` TimeManagementBlueprintLibrary:Divide_FrameNumberInteger ``

Разделить (FrameNumber A / B)

Результат — `` FFrameNumber ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FFrameNumber `` | — | — |
| `` B `` | `` int32 `` | — | — |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:Divide_FrameNumberInteger ``

## `` TimeManagementBlueprintLibrary:GetCustomTimeStepFrameRate ``

Возвращает частоту кадров активного пользовательского шага времени. Требует UFixedFrameRateCustomTimeStep; в противном случае возвращает FFrameRate().

Результат — `` FFrameRate ``.

Категория — Utilities|Engine Time.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:GetCustomTimeStepFrameRate ``

## `` TimeManagementBlueprintLibrary:GetEngineCustomTimeStep ``

Возвращает активный пользовательский шаг времени. Требует UFixedFrameRateCustomTimeStep; в противном случае возвращает null.

Результат — `` UEngineCustomTimeStep* ``.

Категория — Utilities|Engine Time.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:GetEngineCustomTimeStep ``

## `` TimeManagementBlueprintLibrary:GetTimecode ``

Получить текущий временной код движка.

Результат — `` FTimecode ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:GetTimecode ``

## `` TimeManagementBlueprintLibrary:GetTimecodeFrameRate ``

Получает частоту кадров текущего временного кода.

Результат — `` FFrameRate ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:GetTimecodeFrameRate ``

## `` TimeManagementBlueprintLibrary:IsValid_Framerate ``

Проверяет, является ли это верной частотой кадров с ненулевым знаменателем.

Результат — `` bool ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFrameRate `` | `` FFrameRate `` | out, reference, const | — |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:IsValid_Framerate ``

## `` TimeManagementBlueprintLibrary:IsValid_MultipleOf ``

Проверяет кратность этого значения частоты кадров другому значению частоты кадров, т. е. 60 кратно 30, а 59,94 — нет.

Результат — `` bool ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InFrameRate `` | `` FFrameRate `` | out, reference, const | — |
| `` OtherFramerate `` | `` FFrameRate `` | out, reference, const | — |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:IsValid_MultipleOf ``

## `` TimeManagementBlueprintLibrary:Multiply_FrameNumberInteger ``

Умножение (FrameNumber A * B)

Результат — `` FFrameNumber ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FFrameNumber `` | — | — |
| `` B `` | `` int32 `` | — | — |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:Multiply_FrameNumberInteger ``

## `` TimeManagementBlueprintLibrary:Multiply_SecondsFrameRate ``

Умножает значение в секундах на FrameRate, чтобы получить новое значение FrameTime.

Результат — `` FFrameTime ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeInSeconds `` | `` float `` | — | — |
| `` FrameRate `` | `` FFrameRate `` | out, reference, const | — |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:Multiply_SecondsFrameRate ``

## `` TimeManagementBlueprintLibrary:SnapFrameTimeToRate ``

Переключает SourceTime на ближайший кадр для указанного значения итоговой частоты кадров. Используется для определения ближайшего кадра для другого значения разрешения. Возвращает время кадра для целевого значения частоты кадров.

Результат — `` FFrameTime ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceTime `` | `` FFrameTime `` | out, reference, const | — |
| `` SourceRate `` | `` FFrameRate `` | out, reference, const | — |
| `` SnapToRate `` | `` FFrameRate `` | out, reference, const | — |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:SnapFrameTimeToRate ``

## `` TimeManagementBlueprintLibrary:Subtract_FrameNumberFrameNumber ``

Вычитание (FrameNumber A – FrameNumber B)

Результат — `` FFrameNumber ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FFrameNumber `` | — | — |
| `` B `` | `` FFrameNumber `` | — | — |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:Subtract_FrameNumberFrameNumber ``

## `` TimeManagementBlueprintLibrary:Subtract_FrameNumberInteger ``

Вычитание (FrameNumber A – int B)

Результат — `` FFrameNumber ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FFrameNumber `` | — | — |
| `` B `` | `` int32 `` | — | — |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:Subtract_FrameNumberInteger ``

## `` TimeManagementBlueprintLibrary:TransformTime ``

Преобразует указанное время из одной частоты кадров в другую. Полезно для преобразования между разрешением тактов и частотой отображения.

Результат — `` FFrameTime ``.

Категория — Utilities|Time Management.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceTime `` | `` FFrameTime `` | out, reference, const | — |
| `` SourceRate `` | `` FFrameRate `` | out, reference, const | — |
| `` DestinationRate `` | `` FFrameRate `` | out, reference, const | — |

`` /Script/TimeManagement.TimeManagementBlueprintLibrary:TransformTime ``

