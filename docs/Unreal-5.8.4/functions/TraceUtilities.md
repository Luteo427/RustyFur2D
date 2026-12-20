# TraceUtilities

[Все модули](README.md)

## `` TraceUtilLibrary:GetAllChannels ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Категория — Perf | Insights Trace.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/TraceUtilities.TraceUtilLibrary:GetAllChannels ``

## `` TraceUtilLibrary:GetEnabledChannels ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FString> ``.

Категория — Perf | Insights Trace.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/TraceUtilities.TraceUtilLibrary:GetEnabledChannels ``

## `` TraceUtilLibrary:IsChannelEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Perf | Insights Trace.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChannelName `` | `` FString `` | — | — |

`` /Script/TraceUtilities.TraceUtilLibrary:IsChannelEnabled ``

## `` TraceUtilLibrary:IsTracing ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Perf | Insights Trace.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/TraceUtilities.TraceUtilLibrary:IsTracing ``

## `` TraceUtilLibrary:PauseTracing ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Perf | Insights Trace.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/TraceUtilities.TraceUtilLibrary:PauseTracing ``

## `` TraceUtilLibrary:ResumeTracing ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Perf | Insights Trace.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/TraceUtilities.TraceUtilLibrary:ResumeTracing ``

## `` TraceUtilLibrary:StartTraceSendTo ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Perf | Insights Trace.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Target `` | `` FString `` | — | — |
| `` Channels `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/TraceUtilities.TraceUtilLibrary:StartTraceSendTo ``

## `` TraceUtilLibrary:StartTraceToFile ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Perf | Insights Trace.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FileName `` | `` FString `` | — | — |
| `` Channels `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/TraceUtilities.TraceUtilLibrary:StartTraceToFile ``

## `` TraceUtilLibrary:StopTracing ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Perf | Insights Trace.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/TraceUtilities.TraceUtilLibrary:StopTracing ``

## `` TraceUtilLibrary:ToggleChannel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Perf | Insights Trace.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChannelName `` | `` FString `` | — | — |
| `` enabled `` | `` bool `` | — | — |

`` /Script/TraceUtilities.TraceUtilLibrary:ToggleChannel ``

## `` TraceUtilLibrary:TraceBookmark ``

Отслеживает закладку с указанным названием.

Результат — `` void ``.

Категория — Perf | Insights Trace.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FString `` | — | — |

`` /Script/TraceUtilities.TraceUtilLibrary:TraceBookmark ``

## `` TraceUtilLibrary:TraceMarkRegionEnd ``

Отслеживает конечное событие для региона с указанным названием.

Результат — `` void ``.

Категория — Perf | Insights Trace.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FString `` | — | — |

`` /Script/TraceUtilities.TraceUtilLibrary:TraceMarkRegionEnd ``

## `` TraceUtilLibrary:TraceMarkRegionStart ``

Отслеживает начальное событие для региона с указанным названием.

Результат — `` void ``.

Категория — Perf | Insights Trace.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FString `` | — | — |

`` /Script/TraceUtilities.TraceUtilLibrary:TraceMarkRegionStart ``

## `` TraceUtilLibrary:TraceScreenshot ``

Делает снимок экрана Unreal Insights

Результат — `` void ``.

Категория — Perf | Insights Trace.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Name `` | `` FString `` | — | — |
| `` bShowUI `` | `` bool `` | — | — |

`` /Script/TraceUtilities.TraceUtilLibrary:TraceScreenshot ``

