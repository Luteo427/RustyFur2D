# AudioInsightsRuntime

[Все модули](README.md)

## `` AudioInsightsBlueprintLibrary:LogAudioInsightsEvent ``

Отправить сообщение о событии в журнал событий Audio Insights.
Категория фильтра события, которую можно добавить в настройки редактора Audio Insights
Требует, чтобы плагин Audio Insights был включён.
@param EventName — название этого события, отображаемое в журнале событий.
@param SoundAsset (опционально) — звуковой ресурс, связанный с этим событием.
@param Actor (опционально) — актор, связанный с этим событием.

Результат — `` void ``.

Категория — Audio|AudioInsights.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` EventName `` | `` FString `` | — | — |
| `` SoundAsset `` | `` USoundBase* `` | const | `` None `` |
| `` Actor `` | `` AActor* `` | const | `` None `` |

`` /Script/AudioInsightsRuntime.AudioInsightsBlueprintLibrary:LogAudioInsightsEvent ``

## `` AudioInsightsBlueprintLibrary:LogAudioInsightsEventForAudioComponent ``

Отправить сообщение о событии в журнал событий Audio Insights для заданного AudioComponent.
Категория фильтра события, которую можно добавить в настройки редактора Audio Insights
Требует, чтобы плагин Audio Insights был включён.
@param EventName — название этого события, отображаемое в журнале событий
@param AudioComponent — компонент AudioComponent, связанный с этим событием

Результат — `` void ``.

Категория — Audio|AudioInsights.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | const | — |
| `` EventName `` | `` FString `` | — | — |
| `` AudioComponent `` | `` UAudioComponent* `` | const | — |

`` /Script/AudioInsightsRuntime.AudioInsightsBlueprintLibrary:LogAudioInsightsEventForAudioComponent ``

