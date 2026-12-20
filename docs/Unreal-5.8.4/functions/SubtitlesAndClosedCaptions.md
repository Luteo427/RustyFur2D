# SubtitlesAndClosedCaptions

[Все модули](README.md)

## `` SubtitlesBlueprintFunctionLibrary:QueueSingleSubtitle ``

Помещает отдельный субтитр в очередь.
Параметры формируют FSubtitleAssetData (см. SubtitlesAndClosedCaptionsDelegates.h), но тип Duration удаляется, так как он не подходит для постановки в очередь таким способом.

`` /Script/SubtitlesAndClosedCaptions.SubtitlesBlueprintFunctionLibrary:QueueSingleSubtitle ``

## `` SubtitlesBlueprintFunctionLibrary:QueueSubtitlesFromAsset ``

Добавляет в очередь все субтитры из ресурса субтитров с учётом заданных для них задержек начала воспроизведения. Субтитры, добавленные в очередь через эту функцию, синхронизируются автоматически.

`` /Script/SubtitlesAndClosedCaptions.SubtitlesBlueprintFunctionLibrary:QueueSubtitlesFromAsset ``

## `` SubtitlesBlueprintFunctionLibrary:StopSubtitlesInAsset ``

Останавливает все субтитры в ресурсе субтитров, независимо от того, добавлены ли они в очередь или имеют отложенный запуск.

`` /Script/SubtitlesAndClosedCaptions.SubtitlesBlueprintFunctionLibrary:StopSubtitlesInAsset ``

## `` SubtitlesSubsystem:MakeDelayedSubtitleActive ``

Это должны быть функции UFUNCTION для привязок делегата таймера.

`` /Script/SubtitlesAndClosedCaptions.SubtitlesSubsystem:MakeDelayedSubtitleActive ``

