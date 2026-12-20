# LevelSequenceEditor

[Все модули](README.md)

## `` LevelSequenceEditorBlueprintLibrary:CloseLevelSequence ``

Закрыть

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:CloseLevelSequence ``

## `` LevelSequenceEditorBlueprintLibrary:DeleteColorForChannels ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` UClass* `` | — | — |
| `` Identifier `` | `` FString `` | out | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:DeleteColorForChannels ``

## `` LevelSequenceEditorBlueprintLibrary:DeselectBindings ``

Снять выделение с привязки

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBindings `` | `` TArray<FMovieSceneBindingProxy> `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:DeselectBindings ``

## `` LevelSequenceEditorBlueprintLibrary:EmptySelection ``

Очищает текущий выбор.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:EmptySelection ``

## `` LevelSequenceEditorBlueprintLibrary:FocusLevelSequence ``

Фокусировка/просмотр последовательности, связанной с заданным разделом подпоследовательности.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SubSection `` | `` UMovieSceneSubSection* `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:FocusLevelSequence ``

## `` LevelSequenceEditorBlueprintLibrary:FocusParentSequence ``

Фокусировка/просмотр родительской последовательности из текущего раздела подпоследовательности.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:FocusParentSequence ``

## `` LevelSequenceEditorBlueprintLibrary:ForceUpdate ``

Немедленно начать расчёт для секвенсора и обновить интерфейс

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:ForceUpdate ``

## `` LevelSequenceEditorBlueprintLibrary:GetBoundObjects ``

Получить объект, связанный с заданным идентификатором привязки, с редактором порядка воспроизведения текущего уровня

Результат — `` TArray<UObject*> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneObjectBindingID `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetBoundObjects ``

## `` LevelSequenceEditorBlueprintLibrary:GetChannelsWithSelectedKeys ``

Получает канал с выбранными опорными кадрами.

Результат — `` TArray<FSequencerChannelProxy> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetChannelsWithSelectedKeys ``

## `` LevelSequenceEditorBlueprintLibrary:GetCurrentLevelSequence ``

Получить открытый в данный момент корневой ресурс видеоряда

Результат — `` ULevelSequence* ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetCurrentLevelSequence ``

## `` LevelSequenceEditorBlueprintLibrary:GetCurrentLocalTime ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetCurrentLocalTime ``

## `` LevelSequenceEditorBlueprintLibrary:GetCurrentTime ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetCurrentTime ``

## `` LevelSequenceEditorBlueprintLibrary:GetCustomColorForChannel ``

В метаданных движка назначение этой функции не описано.

Результат — `` FLinearColor ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` UClass* `` | — | — |
| `` Identifier `` | `` FString `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetCustomColorForChannel ``

## `` LevelSequenceEditorBlueprintLibrary:GetFocusedLevelSequence ``

Получить текущий сфокусированный/просматриваемый ресурс порядка воспроизведения уровня, если имеется иерархия порядков.

Результат — `` ULevelSequence* ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetFocusedLevelSequence ``

## `` LevelSequenceEditorBlueprintLibrary:GetGlobalPosition ``

Получить текущую глобальную позицию указателя воспроизведения

Результат — `` FMovieSceneSequencePlaybackParams ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetGlobalPosition ``

## `` LevelSequenceEditorBlueprintLibrary:GetLocalPosition ``

Получить текущую локальную позицию указателя воспроизведения

Результат — `` FMovieSceneSequencePlaybackParams ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetLocalPosition ``

## `` LevelSequenceEditorBlueprintLibrary:GetLoopMode ``

Получить режим цикла (в соответствии с предпочтениями пользователя)

Результат — `` TEnumAsByte<ESequencerLoopMode> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetLoopMode ``

## `` LevelSequenceEditorBlueprintLibrary:GetPlaybackEndPosition ``

Вернуть конец диапазона воспроизведения в интерфейсе Sequencer, который учитывает эксклюзивную верхнюю границу

Результат — `` FMovieSceneSequencePlaybackParams ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetPlaybackEndPosition ``

## `` LevelSequenceEditorBlueprintLibrary:GetPlaybackSpeed ``

Получить скорость воспроизведения текущего видеоряда

Результат — `` float ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetPlaybackSpeed ``

## `` LevelSequenceEditorBlueprintLibrary:GetPlaybackStartPosition ``

Вернуть начальную позицию воспроизведения.

Результат — `` FMovieSceneSequencePlaybackParams ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetPlaybackStartPosition ``

## `` LevelSequenceEditorBlueprintLibrary:GetSelectedBindings ``

Получает текущие выбранные привязки к объектам

Результат — `` TArray<FMovieSceneBindingProxy> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetSelectedBindings ``

## `` LevelSequenceEditorBlueprintLibrary:GetSelectedChannels ``

Получает текущие выбранные каналы.

Результат — `` TArray<FSequencerChannelProxy> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetSelectedChannels ``

## `` LevelSequenceEditorBlueprintLibrary:GetSelectedFolders ``

Получает текущие выбранные папки.

Результат — `` TArray<UMovieSceneFolder*> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetSelectedFolders ``

## `` LevelSequenceEditorBlueprintLibrary:GetSelectedKeys ``

Получает выбранные индексы ключей для этого канала

Результат — `` TArray<int32> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ChannelProxy `` | `` FSequencerChannelProxy `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetSelectedKeys ``

## `` LevelSequenceEditorBlueprintLibrary:GetSelectedSections ``

Получает текущие выбранные секции.

Результат — `` TArray<UMovieSceneSection*> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetSelectedSections ``

## `` LevelSequenceEditorBlueprintLibrary:GetSelectedTracks ``

Получает текущие выбранные дорожки.

Результат — `` TArray<UMovieSceneTrack*> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetSelectedTracks ``

## `` LevelSequenceEditorBlueprintLibrary:GetSelectionRangeEnd ``

Получить конечный кадр диапазона выделения.

Результат — `` int32 ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetSelectionRangeEnd ``

## `` LevelSequenceEditorBlueprintLibrary:GetSelectionRangeStart ``

Получить начальный кадр диапазона выделения.

Результат — `` int32 ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetSelectionRangeStart ``

## `` LevelSequenceEditorBlueprintLibrary:GetSubSequenceHierarchy ``

Получить текущую иерархию подсекций от текущей последовательности до секции, связанной с последовательностью в фокусе.

Результат — `` TArray<UMovieSceneSubSection*> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetSubSequenceHierarchy ``

## `` LevelSequenceEditorBlueprintLibrary:GetTrackFilterNames ``

Получает все доступные названия дорожки фильтра

Результат — `` TArray<FText> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:GetTrackFilterNames ``

## `` LevelSequenceEditorBlueprintLibrary:HasCustomColorForChannel ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` UClass* `` | — | — |
| `` Identifier `` | `` FString `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:HasCustomColorForChannel ``

## `` LevelSequenceEditorBlueprintLibrary:IsCameraCutLockedToViewport ``

Проверяет статус фиксации окна просмотра на быстрых переключениях камеры.

Результат — `` bool ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:IsCameraCutLockedToViewport ``

## `` LevelSequenceEditorBlueprintLibrary:IsLevelSequenceLocked ``

Проверяет статус блокировки редактирования для текущего видеоряда и его потомков.

Результат — `` bool ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:IsLevelSequenceLocked ``

## `` LevelSequenceEditorBlueprintLibrary:IsPlaying ``

Проверить активность воспроизведения последовательности.

Результат — `` bool ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:IsPlaying ``

## `` LevelSequenceEditorBlueprintLibrary:IsTrackFilterActive ``

Получает данные о том, включён или выключен фильтр указанной дорожки

Результат — `` bool ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackFilterName `` | `` FText `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:IsTrackFilterActive ``

## `` LevelSequenceEditorBlueprintLibrary:IsTrackFilterEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackFilterName `` | `` FText `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:IsTrackFilterEnabled ``

## `` LevelSequenceEditorBlueprintLibrary:OpenLevelSequence ``

Открыть ресурс видеоряда

Результат — `` bool ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:OpenLevelSequence ``

## `` LevelSequenceEditorBlueprintLibrary:Pause ``

Приостановить текущий видеоряд

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:Pause ``

## `` LevelSequenceEditorBlueprintLibrary:Play ``

Воспроизвести текущий видеоряд

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:Play ``

## `` LevelSequenceEditorBlueprintLibrary:PlayTo ``

Воспроизвести с текущего момента времени до запрошенного времени в кадрах

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlaybackParams `` | `` FMovieSceneSequencePlaybackParams `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:PlayTo ``

## `` LevelSequenceEditorBlueprintLibrary:RefreshCurrentLevelSequence ``

Обновить интерфейс Sequencer на следующем такте

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:RefreshCurrentLevelSequence ``

## `` LevelSequenceEditorBlueprintLibrary:SelectBindings ``

Выбрать привязки

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBindings `` | `` TArray<FMovieSceneBindingProxy> `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SelectBindings ``

## `` LevelSequenceEditorBlueprintLibrary:SelectChannels ``

Выбрать каналы

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Channels `` | `` TArray<FSequencerChannelProxy> `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SelectChannels ``

## `` LevelSequenceEditorBlueprintLibrary:SelectFolders ``

Выбрать папки

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Folders `` | `` TArray<UMovieSceneFolder*> `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SelectFolders ``

## `` LevelSequenceEditorBlueprintLibrary:SelectKeys ``

Выбрать опорные кадры по индексам

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Channel `` | `` FSequencerChannelProxy `` | out, reference, const | — |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SelectKeys ``

## `` LevelSequenceEditorBlueprintLibrary:SelectSections ``

Выбрать секции

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sections `` | `` TArray<UMovieSceneSection*> `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SelectSections ``

## `` LevelSequenceEditorBlueprintLibrary:SelectTracks ``

Выбрать дорожки

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Tracks `` | `` TArray<UMovieSceneTrack*> `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SelectTracks ``

## `` LevelSequenceEditorBlueprintLibrary:SetCurrentLocalTime ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrame `` | `` int32 `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SetCurrentLocalTime ``

## `` LevelSequenceEditorBlueprintLibrary:SetCurrentTime ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrame `` | `` int32 `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SetCurrentTime ``

## `` LevelSequenceEditorBlueprintLibrary:SetCustomColorForChannel ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` UClass* `` | — | — |
| `` Identifier `` | `` FString `` | — | — |
| `` NewColor `` | `` FLinearColor `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SetCustomColorForChannel ``

## `` LevelSequenceEditorBlueprintLibrary:SetCustomColorForChannels ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` UClass* `` | — | — |
| `` Identifiers `` | `` TArray<FString> `` | out, reference, const | — |
| `` NewColors `` | `` TArray<FLinearColor> `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SetCustomColorForChannels ``

## `` LevelSequenceEditorBlueprintLibrary:SetGlobalPosition ``

Задать глобальное положение указателя воспроизведения для текущего видеоряда. Если запрашиваемое время совпадает с текущим, будет произведён расчёт.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlaybackParams `` | `` FMovieSceneSequencePlaybackParams `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SetGlobalPosition ``

## `` LevelSequenceEditorBlueprintLibrary:SetLocalPosition ``

Задать локальное положение указателя воспроизведения для текущего видеоряда. Если запрашиваемое время совпадает с текущим, будет произведён расчёт.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlaybackParams `` | `` FMovieSceneSequencePlaybackParams `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SetLocalPosition ``

## `` LevelSequenceEditorBlueprintLibrary:SetLockCameraCutToViewport ``

Задаёт статус фиксации окна просмотра на быстрых переключениях камеры.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bLock `` | `` bool `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SetLockCameraCutToViewport ``

## `` LevelSequenceEditorBlueprintLibrary:SetLockLevelSequence ``

Блокирует редактирование текущего видеоряда и его потомков.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bLock `` | `` bool `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SetLockLevelSequence ``

## `` LevelSequenceEditorBlueprintLibrary:SetLoopMode ``

Задать режим цикла (в соответствии с предпочтениями пользователя)

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewLoopMode `` | `` TEnumAsByte<ESequencerLoopMode> `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SetLoopMode ``

## `` LevelSequenceEditorBlueprintLibrary:SetPlaybackSpeed ``

Установить скорость воспроизведения текущего видеоряда

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewPlaybackSpeed `` | `` float `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SetPlaybackSpeed ``

## `` LevelSequenceEditorBlueprintLibrary:SetRandomColorForChannels ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Class `` | `` UClass* `` | — | — |
| `` Identifiers `` | `` TArray<FString> `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SetRandomColorForChannels ``

## `` LevelSequenceEditorBlueprintLibrary:SetSelectionRangeEnd ``

Задать конечный кадр диапазона выделения.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrame `` | `` int32 `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SetSelectionRangeEnd ``

## `` LevelSequenceEditorBlueprintLibrary:SetSelectionRangeStart ``

Задать начальный кадр диапазона выделения.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrame `` | `` int32 `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SetSelectionRangeStart ``

## `` LevelSequenceEditorBlueprintLibrary:SetTrackFilterActive ``

Установить включение или выключение указанного фильтра дорожек

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackFilterName `` | `` FText `` | out, reference, const | — |
| `` bActive `` | `` bool `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SetTrackFilterActive ``

## `` LevelSequenceEditorBlueprintLibrary:SetTrackFilterEnabled ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TrackFilterName `` | `` FText `` | out, reference, const | — |
| `` bEnabled `` | `` bool `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorBlueprintLibrary:SetTrackFilterEnabled ``

## `` LevelSequenceEditorSubsystem:AddActors ``

Добавить существующие акторы в Sequencer. Дорожки будут добавляться автоматически на основании настроек дорожек по умолчанию.

Результат — `` TArray<FMovieSceneBindingProxy> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:AddActors ``

## `` LevelSequenceEditorSubsystem:AddActorsToBinding ``

Назначает указанные акторы привязке

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` ObjectBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:AddActorsToBinding ``

## `` LevelSequenceEditorSubsystem:AddSpawnableFromClass ``

Добавить новую привязку к этой последовательности, которая создаст указанный класс.

Результат — `` FMovieSceneBindingProxy ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` ClassToSpawn `` | `` UClass* `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:AddSpawnableFromClass ``

## `` LevelSequenceEditorSubsystem:AddSpawnableFromInstance ``

Добавить новую привязку к этой последовательности, которая создаст указанный объект.

Результат — `` FMovieSceneBindingProxy ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` ObjectToSpawn `` | `` UObject* `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:AddSpawnableFromInstance ``

## `` LevelSequenceEditorSubsystem:BakeTransformWithSettings ``

Прописать преобразование

Результат — `` bool ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBindings `` | `` TArray<FMovieSceneBindingProxy> `` | out, reference, const | — |
| `` InSettings `` | `` FBakingAnimationKeySettings `` | out, reference, const | — |
| `` Params `` | `` FMovieSceneScriptingParams `` | out, reference, const | `` () `` |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:BakeTransformWithSettings ``

## `` LevelSequenceEditorSubsystem:ChangeActorTemplateClass ``

Задаёт класс актора для шаблона с возможностью создания или замены в случае, когда такие типы привязки их поддерживают.

Результат — `` bool ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` ActorClass `` | `` TSubclassOf<AActor> `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:ChangeActorTemplateClass ``

## `` LevelSequenceEditorSubsystem:ConvertToCustomBinding ``

Преобразовать в пользовательскую привязку заданного типа привязки

Результат — `` FMovieSceneBindingProxy ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` BindingType `` | `` TSubclassOf<UMovieSceneCustomBinding> `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:ConvertToCustomBinding ``

## `` LevelSequenceEditorSubsystem:ConvertToPossessable ``

Преобразовать в объект, доступный для владения. При наличии нескольких объектов, назначенных создаваемому объекту.

Результат — `` FMovieSceneBindingProxy ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:ConvertToPossessable ``

## `` LevelSequenceEditorSubsystem:ConvertToSpawnable ``

Преобразовать в создаваемый объект. При наличии нескольких объектов, доступных для владения, будут созданы несколько создаваемых объектов.
Для видеорядов создаваемые привязки становятся пользовательскими привязками типа UMovieSceneSpawnableActorBinding.

Результат — `` TArray<FMovieSceneBindingProxy> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:ConvertToSpawnable ``

## `` LevelSequenceEditorSubsystem:CopyBindings ``

Копировать привязки
Скопированные привязки также будут сохранены в буфер обмена и присвоены строке ExportedText.
Строку ExportedText можно использовать совместно с методом PasteBindings, если, например, необходимо вставить (скопировать/вставить)
несколько привязок без зависимости от одного буфера обмена.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Bindings `` | `` TArray<FMovieSceneBindingProxy> `` | out, reference, const | — |
| `` ExportedText `` | `` FString `` | out | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:CopyBindings ``

## `` LevelSequenceEditorSubsystem:CopyFolders ``

Копировать папки
Скопированные папки также будут сохранены в буфер обмена и присвоены строке ExportedText.
Строку ExportedText можно использовать совместно с методом PasteFolders, если, например, необходимо вставить (скопировать/вставить)
несколько папок без зависимости от одного буфера обмена.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Folders `` | `` TArray<UMovieSceneFolder*> `` | out, reference, const | — |
| `` FoldersExportedText `` | `` FString `` | out | — |
| `` ObjectsExportedText `` | `` FString `` | out | — |
| `` TracksExportedText `` | `` FString `` | out | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:CopyFolders ``

## `` LevelSequenceEditorSubsystem:CopySections ``

Копировать секции
Скопированные секции также будут сохранены в буфер обмена и присвоены строке ExportedText.
Строку ExportedText можно использовать совместно с методом PasteSections, если, например, необходимо вставить (скопировать/вставить)
несколько секций без зависимости от одного буфера обмена.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sections `` | `` TArray<UMovieSceneSection*> `` | out, reference, const | — |
| `` ExportedText `` | `` FString `` | out | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:CopySections ``

## `` LevelSequenceEditorSubsystem:CopyTracks ``

Копировать дорожки
Скопированные дорожки также будут сохранены в буфер обмена и присвоены строке ExportedText.
Строку ExportedText можно использовать совместно с методом PasteTracks, если, например, необходимо вставить (скопировать/вставить)
несколько дорожек без зависимости от одного буфера обмена.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Tracks `` | `` TArray<UMovieSceneTrack*> `` | out, reference, const | — |
| `` ExportedText `` | `` FString `` | out | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:CopyTracks ``

## `` LevelSequenceEditorSubsystem:CreateCamera ``

Создать актор кинокамеры и добавить его в Sequencer

Результат — `` FMovieSceneBindingProxy ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bSpawnable `` | `` bool `` | — | — |
| `` OutActor `` | `` ACineCameraActor* `` | out | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:CreateCamera ``

## `` LevelSequenceEditorSubsystem:FixActorReferences ``

Пытается автоматически исправить разорванные ссылки на актора в текущей сцене

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:FixActorReferences ``

## `` LevelSequenceEditorSubsystem:GetCurveEditor ``

Получить редактор кривых

Результат — `` USequencerCurveEditorObject* ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:GetCurveEditor ``

## `` LevelSequenceEditorSubsystem:GetCustomBindingObjects ``

В случае, если заданный прокси привязки содержит пользовательские привязки, возвращает массив объектов привязки, чтобы можно было получить доступ к свойствам.

Результат — `` TArray<UMovieSceneCustomBinding*> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:GetCustomBindingObjects ``

## `` LevelSequenceEditorSubsystem:GetCustomBindingType ``

Возвращает пользовательский тип привязки для заданной привязки или nullptr для размещённых акторов

Результат — `` TSubclassOf<UMovieSceneCustomBinding> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:GetCustomBindingType ``

## `` LevelSequenceEditorSubsystem:GetCustomBindingsOfType ``

Возвращает все привязки в последовательности заданного пользовательского типа.

Результат — `` TArray<FMovieSceneBindingProxy> ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CustomBindingType `` | `` TSubclassOf<UMovieSceneCustomBinding> `` | — | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:GetCustomBindingsOfType ``

## `` LevelSequenceEditorSubsystem:GetScriptingLayer ``

Получить уровень создания сценариев

Результат — `` USequencerModuleScriptingLayer* ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:GetScriptingLayer ``

## `` LevelSequenceEditorSubsystem:PasteBindings ``

Вставить привязки
Вставить привязки из указанной строки TextToImport (используется совместно с CopyBindings).
Если TextToImport пуст, будет использовано содержимое буфера обмена.

Результат — `` bool ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TextToImport `` | `` FString `` | — | — |
| `` PasteBindingsParams `` | `` FMovieScenePasteBindingsParams `` | — | — |
| `` OutObjectBindings `` | `` TArray<FMovieSceneBindingProxy> `` | out | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:PasteBindings ``

## `` LevelSequenceEditorSubsystem:PasteFolders ``

Вставить папки
Вставить папки из указанной строки TextToImport (используется совместно с CopyFolders).
Если TextToImport пуст, будет использовано содержимое буфера обмена.

Результат — `` bool ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TextToImport `` | `` FString `` | — | — |
| `` PasteFoldersParams `` | `` FMovieScenePasteFoldersParams `` | — | — |
| `` OutFolders `` | `` TArray<UMovieSceneFolder*> `` | out | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:PasteFolders ``

## `` LevelSequenceEditorSubsystem:PasteSections ``

Вставить секции
Вставить секции из указанной строки TextToImport (используется совместно с CopySections).
Если TextToImport пуст, будет использовано содержимое буфера обмена.

Результат — `` bool ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TextToImport `` | `` FString `` | — | — |
| `` PasteSectionsParams `` | `` FMovieScenePasteSectionsParams `` | — | — |
| `` OutSections `` | `` TArray<UMovieSceneSection*> `` | out | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:PasteSections ``

## `` LevelSequenceEditorSubsystem:PasteTracks ``

Вставить дорожки
Вставить дорожки из указанной строки TextToImport (используется совместно с CopyTracks).
Если TextToImport пуст, будет использовано содержимое буфера обмена.

Результат — `` bool ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TextToImport `` | `` FString `` | — | — |
| `` PasteTracksParams `` | `` FMovieScenePasteTracksParams `` | — | — |
| `` OutTracks `` | `` TArray<UMovieSceneTrack*> `` | out | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:PasteTracks ``

## `` LevelSequenceEditorSubsystem:RebindComponent ``

Повторно привязать компонент к запрошенному компоненту

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ComponentBindings `` | `` TArray<FMovieSceneBindingProxy> `` | out, reference, const | — |
| `` ComponentName `` | `` FName `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:RebindComponent ``

## `` LevelSequenceEditorSubsystem:RemoveActorsFromBinding ``

Удаляет указанные акторы из привязки

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` ObjectBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:RemoveActorsFromBinding ``

## `` LevelSequenceEditorSubsystem:RemoveAllBindings ``

Удалить все привязанны субъекты с этой дорожки

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:RemoveAllBindings ``

## `` LevelSequenceEditorSubsystem:RemoveInvalidBindings ``

Удалить отсутствующие объекты, привязанные к этой дорожке

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:RemoveInvalidBindings ``

## `` LevelSequenceEditorSubsystem:ReplaceBindingWithActors ``

Заменяет привязку с заданными акторами

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` ObjectBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:ReplaceBindingWithActors ``

## `` LevelSequenceEditorSubsystem:SaveDefaultSpawnableState ``

Сохранить состояние временного актора по умолчанию.

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:SaveDefaultSpawnableState ``

## `` LevelSequenceEditorSubsystem:SnapSectionsToTimelineUsingSourceTimecode ``

Привязать секции к шкале времени, используя временной код источника

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sections `` | `` TArray<UMovieSceneSection*> `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:SnapSectionsToTimelineUsingSourceTimecode ``

## `` LevelSequenceEditorSubsystem:SyncSectionsUsingSourceTimecode ``

Синхронизировать секцию, используя временной код источника

Результат — `` void ``.

Категория — Level Sequence Editor.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sections `` | `` TArray<UMovieSceneSection*> `` | out, reference, const | — |

`` /Script/LevelSequenceEditor.LevelSequenceEditorSubsystem:SyncSectionsUsingSourceTimecode ``

## `` OnLevelSequenceBeginScrubbingEvent__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/LevelSequenceEditor.OnLevelSequenceBeginScrubbingEvent__DelegateSignature ``

## `` OnLevelSequenceEndScrubbingEvent__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/LevelSequenceEditor.OnLevelSequenceEndScrubbingEvent__DelegateSignature ``

## `` OnLevelSequenceGlobalTimeChanged__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/LevelSequenceEditor.OnLevelSequenceGlobalTimeChanged__DelegateSignature ``

## `` OnLevelSequencePlayEvent__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/LevelSequenceEditor.OnLevelSequencePlayEvent__DelegateSignature ``

## `` OnLevelSequenceRecordEvent__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/LevelSequenceEditor.OnLevelSequenceRecordEvent__DelegateSignature ``

## `` OnLevelSequenceStopEvent__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/LevelSequenceEditor.OnLevelSequenceStopEvent__DelegateSignature ``

