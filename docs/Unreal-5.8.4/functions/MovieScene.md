# MovieScene

[Все модули](README.md)

## `` BuiltInDynamicBindingResolverLibrary:ResolveToPlayerPawn ``

Преобразовать привязанный объект в пешку игрока

Результат — `` FMovieSceneDynamicBindingResolveResult ``.

Категория — Sequencer|Dynamic Binding.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` PlayerControllerIndex `` | `` int32 `` | — | `` 0 `` |

`` /Script/MovieScene.BuiltInDynamicBindingResolverLibrary:ResolveToPlayerPawn ``

## `` MovieSceneBindingEventReceiverInterface:OnObjectBoundBySequencer ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Player `` | `` UMovieSceneSequencePlayer* `` | — | — |
| `` BindingID `` | `` FMovieSceneObjectBindingID `` | — | — |

`` /Script/MovieScene.MovieSceneBindingEventReceiverInterface:OnObjectBoundBySequencer ``

## `` MovieSceneBindingEventReceiverInterface:OnObjectUnboundBySequencer ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Native, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Player `` | `` UMovieSceneSequencePlayer* `` | — | — |
| `` BindingID `` | `` FMovieSceneObjectBindingID `` | — | — |

`` /Script/MovieScene.MovieSceneBindingEventReceiverInterface:OnObjectUnboundBySequencer ``

## `` MovieSceneBoundObjectProxy:BP_GetBoundObjectForSequencer ``

Получить связанный объект, предназначенный для анимации в этом интерфейсе. Может быть именно таким или переходным дочерним объектом.

@return Возвращает указатель на объект, который нужно анимировать, или nullptr, если он недействителен.

Результат — `` UObject* ``.

Категория — Sequencer.

Флаги — RequiredAPI, Event, Public, BlueprintCallable, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ResolvedObject `` | `` UObject* `` | — | — |

`` /Script/MovieScene.MovieSceneBoundObjectProxy:BP_GetBoundObjectForSequencer ``

## `` MovieSceneCondition:BP_EvaluateCondition ``

Переопределить для реализации вашего условия.

Результат — `` bool ``.

Флаги — RequiredAPI, Event, Protected, HasOutParms, BlueprintEvent, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ConditionContext `` | `` FMovieSceneConditionContext `` | out, reference, const | — |

`` /Script/MovieScene.MovieSceneCondition:BP_EvaluateCondition ``

## `` MovieSceneCondition:BP_GetCheckFrequency ``

Возвращает частоту проверки условия, которая определяет, может или нет результат условия измениться во время воспроизведения, а также требуется или нет его повторный расчёт.

Результат — `` EMovieSceneConditionCheckFrequency ``.

Флаги — RequiredAPI, Native, Event, Protected, BlueprintEvent, Const.

`` /Script/MovieScene.MovieSceneCondition:BP_GetCheckFrequency ``

## `` MovieSceneCondition:BP_GetScope ``

Возвращает область видимости условия, которая определяет, нужно или нет выполнять его повторный расчёт для разных привязок или сущностей в последовательности.

Результат — `` EMovieSceneConditionScope ``.

Флаги — RequiredAPI, Native, Event, Protected, BlueprintEvent, Const.

`` /Script/MovieScene.MovieSceneCondition:BP_GetScope ``

## `` MovieSceneCustomBinding:GetBaseCustomPriority ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Sequencer|Binding.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/MovieScene.MovieSceneCustomBinding:GetBaseCustomPriority ``

## `` MovieSceneCustomBinding:GetBaseEnginePriority ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Sequencer|Binding.

Флаги — Final, Native, Static, Public, BlueprintCallable.

`` /Script/MovieScene.MovieSceneCustomBinding:GetBaseEnginePriority ``

## `` MovieSceneCustomClockSource:OnRequestCurrentTime ``

В метаданных движка назначение этой функции не описано.

Результат — `` FFrameTime ``.

Флаги — Native, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCurrentTime `` | `` FQualifiedFrameTime `` | out, reference, const | — |
| `` InPlayRate `` | `` float `` | — | — |

`` /Script/MovieScene.MovieSceneCustomClockSource:OnRequestCurrentTime ``

## `` MovieSceneCustomClockSource:OnStartPlaying ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Native, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStartTime `` | `` FQualifiedFrameTime `` | out, reference, const | — |

`` /Script/MovieScene.MovieSceneCustomClockSource:OnStartPlaying ``

## `` MovieSceneCustomClockSource:OnStopPlaying ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Native, Public, HasOutParms.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InStopTime `` | `` FQualifiedFrameTime `` | out, reference, const | — |

`` /Script/MovieScene.MovieSceneCustomClockSource:OnStopPlaying ``

## `` MovieSceneCustomClockSource:OnTick ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Native, Public.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DeltaSeconds `` | `` float `` | — | — |
| `` InPlayRate `` | `` float `` | — | — |

`` /Script/MovieScene.MovieSceneCustomClockSource:OnTick ``

## `` MovieSceneEasingFunction:OnEvaluate ``

Расчёт замедления со значением интерполяции между 0 и 1

Результат — `` float ``.

Категория — Sequencer|Section.

Флаги — RequiredAPI, Event, Protected, BlueprintCallable, BlueprintEvent, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Interp `` | `` float `` | — | — |

`` /Script/MovieScene.MovieSceneEasingFunction:OnEvaluate ``

## `` MovieSceneMetaData:GetAuthor ``

@return Возвращает автора этих метаданных

Результат — `` FString ``.

Категория — Meta Data.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneMetaData:GetAuthor ``

## `` MovieSceneMetaData:GetCreated ``

@return Возвращает дату создания этих метаданных

Результат — `` FDateTime ``.

Категория — Meta Data.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneMetaData:GetCreated ``

## `` MovieSceneMetaData:GetNotes ``

@return Возвращает примечания к этим метаданным

Результат — `` FString ``.

Категория — Meta Data.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneMetaData:GetNotes ``

## `` MovieSceneMetaData:SetAuthor ``

Установить автора этих метаданных

Результат — `` void ``.

Категория — Meta Data.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAuthor `` | `` FString `` | — | — |

`` /Script/MovieScene.MovieSceneMetaData:SetAuthor ``

## `` MovieSceneMetaData:SetCreated ``

Установить дату создания этих метаданных

Результат — `` void ``.

Категория — Meta Data.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCreated `` | `` FDateTime `` | — | — |

`` /Script/MovieScene.MovieSceneMetaData:SetCreated ``

## `` MovieSceneMetaData:SetNotes ``

Установить примечания к этим метаданным

Результат — `` void ``.

Категория — Meta Data.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNotes `` | `` FString `` | — | — |

`` /Script/MovieScene.MovieSceneMetaData:SetNotes ``

## `` MovieSceneSection:GetBlendType ``

Получает тип смешивания этой секции

Результат — `` FOptionalMovieSceneBlendType ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSection:GetBlendType ``

## `` MovieSceneSection:GetColorTint ``

Получить оттенок цвета этой секции.

Результат — `` FColor ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, HasDefaults, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSection:GetColorTint ``

## `` MovieSceneSection:GetCompletionMode ``

Получает режим завершения этой секции

Результат — `` EMovieSceneCompletionMode ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSection:GetCompletionMode ``

## `` MovieSceneSection:GetOverlapPriority ``

Получает приоритет этой секции над накладывающимися секциями (чем выше, тем приоритетнее)

Результат — `` int32 ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSection:GetOverlapPriority ``

## `` MovieSceneSection:GetPostRollFrames ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSection:GetPostRollFrames ``

## `` MovieSceneSection:GetPreRollFrames ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSection:GetPreRollFrames ``

## `` MovieSceneSection:GetRowIndex ``

Получает индекс строки для этой секции

Результат — `` int32 ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSection:GetRowIndex ``

## `` MovieSceneSection:IsActive ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSection:IsActive ``

## `` MovieSceneSection:IsLocked ``

В метаданных движка назначение этой функции не описано.

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSection:IsLocked ``

## `` MovieSceneSection:SetBlendType ``

Задаёт тип смешивания этой секции

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBlendType `` | `` EMovieSceneBlendType `` | — | — |

`` /Script/MovieScene.MovieSceneSection:SetBlendType ``

## `` MovieSceneSection:SetColorTint ``

Установить оттенок цвета этой секции.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InColorTint `` | `` FColor `` | out, reference, const | — |

`` /Script/MovieScene.MovieSceneSection:SetColorTint ``

## `` MovieSceneSection:SetCompletionMode ``

Задаёт режим завершения этого раздела

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InCompletionMode `` | `` EMovieSceneCompletionMode `` | — | — |

`` /Script/MovieScene.MovieSceneSection:SetCompletionMode ``

## `` MovieSceneSection:SetIsActive ``

Определяет статус активности этой секции.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInIsActive `` | `` bool `` | — | — |

`` /Script/MovieScene.MovieSceneSection:SetIsActive ``

## `` MovieSceneSection:SetIsLocked ``

Определяет, заблокирована эта секция или нет.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInIsLocked `` | `` bool `` | — | — |

`` /Script/MovieScene.MovieSceneSection:SetIsLocked ``

## `` MovieSceneSection:SetOverlapPriority ``

Устанавливает приоритет этой секции над накладывающимися секциями (побеждает более высокий)

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewPriority `` | `` int32 `` | — | — |

`` /Script/MovieScene.MovieSceneSection:SetOverlapPriority ``

## `` MovieSceneSection:SetPostRollFrames ``

Получает/устанавливает количество кадров для продолжения "прогона" этого фрагмента дальше после завершения расчёта.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPostRollFrames `` | `` int32 `` | — | — |

`` /Script/MovieScene.MovieSceneSection:SetPostRollFrames ``

## `` MovieSceneSection:SetPreRollFrames ``

Получает количество кадров для подготовки этой секции до начала расчёта.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InPreRollFrames `` | `` int32 `` | — | — |

`` /Script/MovieScene.MovieSceneSection:SetPreRollFrames ``

## `` MovieSceneSection:SetRowIndex ``

Устанавливает новый индекс строки этой секции

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewRowIndex `` | `` int32 `` | — | — |

`` /Script/MovieScene.MovieSceneSection:SetRowIndex ``

## `` MovieSceneSequence:FindBindingByTag ``

Найти идентификатор привязки первого объекта, связанный с указанным именем тега (настроить через GRМ->Предоставить на привязках объекта в Sequencer)

Результат — `` FMovieSceneObjectBindingID ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBindingName `` | `` FName `` | — | — |

`` /Script/MovieScene.MovieSceneSequence:FindBindingByTag ``

## `` MovieSceneSequence:FindBindingsByTag ``

Найти все идентификаторы привязки объектов, связанные с указанным именем тега (настроить через ПКМ->Предоставить на привязках объекта в Sequencer)

Результат — `` TArray<FMovieSceneObjectBindingID> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBindingName `` | `` FName `` | — | — |

`` /Script/MovieScene.MovieSceneSequence:FindBindingsByTag ``

## `` MovieSceneSequence:GetEarliestTimecodeSource ``

Получает источник самого раннего временного кода из всех секций сцены в видеоролике, содержащихся в пределах сцены видеоролика этой последовательности.

Результат — `` FMovieSceneTimecodeSource ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSequence:GetEarliestTimecodeSource ``

## `` MovieSceneSequencePlayer:ChangePlaybackDirection ``

Изменяет направление воспроизведения (воспроизведение в обратном порядке или наоборот)

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MovieScene.MovieSceneSequencePlayer:ChangePlaybackDirection ``

## `` MovieSceneSequencePlayer:GetBoundObjects ``

Получить все объекты, привязанные в настоящее время к указанному идентификатору привязки

Результат — `` TArray<UObject*> ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneObjectBindingID `` | — | — |

`` /Script/MovieScene.MovieSceneSequencePlayer:GetBoundObjects ``

## `` MovieSceneSequencePlayer:GetCompletionModeOverride ``

Получить состояние переопределения режима завершения

Результат — `` EMovieSceneCompletionModeOverride ``.

Категория — Game|Cinematic.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSequencePlayer:GetCompletionModeOverride ``

## `` MovieSceneSequencePlayer:GetCurrentTime ``

Получить текущую позицию воспроизведения
@return Текущая позиция воспроизведения

Результат — `` FQualifiedFrameTime ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSequencePlayer:GetCurrentTime ``

## `` MovieSceneSequencePlayer:GetDisableCameraCuts ``

Включает или отключает переключения камеры

Результат — `` bool ``.

Категория — Sequencer|Player.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/MovieScene.MovieSceneSequencePlayer:GetDisableCameraCuts ``

## `` MovieSceneSequencePlayer:GetDuration ``

Получить общую длительность последовательности

Результат — `` FQualifiedFrameTime ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSequencePlayer:GetDuration ``

## `` MovieSceneSequencePlayer:GetEndTime ``

Получить смещение в пределах порядка воспроизведения уровня для завершения воспроизведения

Результат — `` FQualifiedFrameTime ``.

Категория — Sequencer|Player.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSequencePlayer:GetEndTime ``

## `` MovieSceneSequencePlayer:GetFrameDuration ``

Получить длительность этой последовательности в кадрах

Результат — `` int32 ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSequencePlayer:GetFrameDuration ``

## `` MovieSceneSequencePlayer:GetFrameRate ``

Получить частоту отображения этой последовательности.

Результат — `` FFrameRate ``.

Категория — Sequencer|Player.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSequencePlayer:GetFrameRate ``

## `` MovieSceneSequencePlayer:GetHideHud ``

Получить, если HUD-интерфейс скрыт во время игры.

Результат — `` bool ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSequencePlayer:GetHideHud ``

## `` MovieSceneSequencePlayer:GetObjectBindings ``

Получить привязки объекта для запрошенного объекта

Результат — `` TArray<FMovieSceneObjectBindingID> ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InObject `` | `` UObject* `` | — | — |

`` /Script/MovieScene.MovieSceneSequencePlayer:GetObjectBindings ``

## `` MovieSceneSequencePlayer:GetPlayRate ``

Получить скорость воспроизведения этого проигрывателя.

Результат — `` float ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSequencePlayer:GetPlayRate ``

## `` MovieSceneSequencePlayer:GetSequence ``

Получить доступ к последовательности, воспроизводимой этим игроком
@return последовательность, назначенная в данный момент этому игроку

Результат — `` UMovieSceneSequence* ``.

Категория — Sequencer|Player.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSequencePlayer:GetSequence ``

## `` MovieSceneSequencePlayer:GetSequenceName ``

Получить название последовательности, которую воспроизводит этот проигрыватель
@param bAddClientInfo  Если true, добавить индекс клиента при работе в качестве клиента
@return название последовательности или None, если последовательность не задана

Результат — `` FString ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bAddClientInfo `` | `` bool `` | — | `` false `` |

`` /Script/MovieScene.MovieSceneSequencePlayer:GetSequenceName ``

## `` MovieSceneSequencePlayer:GetStartTime ``

Получить смещение в пределах порядка воспроизведения уровня для запуска воспроизведения

Результат — `` FQualifiedFrameTime ``.

Категория — Sequencer|Player.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSequencePlayer:GetStartTime ``

## `` MovieSceneSequencePlayer:GoToEndAndStop ``

Перейти в конец последовательности и остановиться. Соответствует правилам секции \'По завершении\'.

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MovieScene.MovieSceneSequencePlayer:GoToEndAndStop ``

## `` MovieSceneSequencePlayer:IsPaused ``

Проверяет, приостановлена последовательность или нет.

Результат — `` bool ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSequencePlayer:IsPaused ``

## `` MovieSceneSequencePlayer:IsPlaying ``

Проверить активность воспроизведения последовательности.

Результат — `` bool ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSequencePlayer:IsPlaying ``

## `` MovieSceneSequencePlayer:IsReversed ``

Проверить воспроизведение последовательности в обратном порядке.

Результат — `` bool ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSequencePlayer:IsReversed ``

## `` MovieSceneSequencePlayer:Pause ``

Приостановить воспроизведение

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MovieScene.MovieSceneSequencePlayer:Pause ``

## `` MovieSceneSequencePlayer:Play ``

Запускает воспроизведение вперёд с текущего положения указателя времени, используя текущую скорость воспроизведения.

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MovieScene.MovieSceneSequencePlayer:Play ``

## `` MovieSceneSequencePlayer:PlayLooping ``

Начать воспроизведение с текущей позиции указателя времени, зацикливая указанное количество раз.
@param NumLoops — количество воспроизводимых циклов. –1 — бесконечное зацикливание.

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NumLoops `` | `` int32 `` | — | `` -1 `` |

`` /Script/MovieScene.MovieSceneSequencePlayer:PlayLooping ``

## `` MovieSceneSequencePlayer:PlayReverse ``

Обратное воспроизведение.

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MovieScene.MovieSceneSequencePlayer:PlayReverse ``

## `` MovieSceneSequencePlayer:PlayTo ``

Воспроизвести с текущего до заданного момента и остановить. Если заданный момент находится раньше текущего,
воспроизведение начнётся в обратном порядке. Воспроизведение до заданного момента будет отменено, если во время такого
воспроизведения

 вызывается Stop() или Pause().@param PlaybackParams Параметры момента (например, момента, с которого нужно начать воспроизведение)

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlaybackParams `` | `` FMovieSceneSequencePlaybackParams `` | — | — |
| `` PlayToParams `` | `` FMovieSceneSequencePlayToParams `` | — | — |

`` /Script/MovieScene.MovieSceneSequencePlayer:PlayTo ``

## `` MovieSceneSequencePlayer:RPC_ExplicitServerUpdateEvent ``

Вызывается на сервере при явном изменении времени одним из методов (Play|Jump|Scrub)To

Результат — `` void ``.

Флаги — Final, RequiredAPI, Net, NetReliable, Native, Event, NetMulticast, Private.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Method `` | `` EUpdatePositionMethod `` | — | — |
| `` RelevantTime `` | `` FFrameTime `` | — | — |
| `` NewSerialNumber `` | `` int32 `` | — | — |

`` /Script/MovieScene.MovieSceneSequencePlayer:RPC_ExplicitServerUpdateEvent ``

## `` MovieSceneSequencePlayer:RPC_OnFinishPlaybackEvent ``

Вызывается на сервере по завершении воспроизведения. Может привести к остановке или приостановке.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Net, NetReliable, Native, Event, NetMulticast, Private.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StoppedTime `` | `` FFrameTime `` | — | — |
| `` NewSerialNumber `` | `` int32 `` | — | — |

`` /Script/MovieScene.MovieSceneSequencePlayer:RPC_OnFinishPlaybackEvent ``

## `` MovieSceneSequencePlayer:RPC_OnStopEvent ``

Вызывается на сервере при вызове Stop(), с тем чтобы отличать остановки от пауз.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Net, NetReliable, Native, Event, NetMulticast, Private.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StoppedTime `` | `` FFrameTime `` | — | — |
| `` NewSerialNumber `` | `` int32 `` | — | — |

`` /Script/MovieScene.MovieSceneSequencePlayer:RPC_OnStopEvent ``

## `` MovieSceneSequencePlayer:RemoveWeight ``

Удаляет назначенный ранее вес

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MovieScene.MovieSceneSequencePlayer:RemoveWeight ``

## `` MovieSceneSequencePlayer:RequestInvalidateBinding ``

Делает недействительной заданную привязку, вызывая её повторную доставку. Это может быть полезно, если требуется повторно вызвать код разрешения некоторых настраиваемых привязок.

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneObjectBindingID `` | — | — |

`` /Script/MovieScene.MovieSceneSequencePlayer:RequestInvalidateBinding ``

## `` MovieSceneSequencePlayer:RestoreState ``

Отменить все изменения, сделанные этим проигрывателем

Результат — `` void ``.

Категория — Game|Cinematic.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MovieScene.MovieSceneSequencePlayer:RestoreState ``

## `` MovieSceneSequencePlayer:Scrub ``

Прокрутка воспроизведения

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MovieScene.MovieSceneSequencePlayer:Scrub ``

## `` MovieSceneSequencePlayer:SetCompletionModeOverride ``

Задать состояние переопределения режима завершения. Обратите внимание, что установка состояния принудительного восстановления вступит в силу, только если воспроизведение последовательности ещё не началось

Результат — `` void ``.

Категория — Game|Cinematic.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CompletionModeOverride `` | `` EMovieSceneCompletionModeOverride `` | — | — |

`` /Script/MovieScene.MovieSceneSequencePlayer:SetCompletionModeOverride ``

## `` MovieSceneSequencePlayer:SetDisableCameraCuts ``

Включает или отключает переключения камеры

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInDisableCameraCuts `` | `` bool `` | — | — |

`` /Script/MovieScene.MovieSceneSequencePlayer:SetDisableCameraCuts ``

## `` MovieSceneSequencePlayer:SetFrameRange ``

Установить допустимый диапазон воспроизведения для этой последовательности, определяемый номером начального кадра (в кадре воспроизведения плеера этой последовательности) и длительностью количества кадров

@param StartFrame      Номер кадра, с которого начинается воспроизведение последовательности
@param Duration        Количество кадров для воспроизведения

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StartFrame `` | `` int32 `` | — | — |
| `` Duration `` | `` int32 `` | — | — |
| `` SubFrames `` | `` float `` | — | `` 0.000000 `` |

`` /Script/MovieScene.MovieSceneSequencePlayer:SetFrameRange ``

## `` MovieSceneSequencePlayer:SetFrameRate ``

Задаёт частоту кадров, с которой должно выполняться воспроизведение в этом плеере, при этом все номера кадров будут находиться в указанном пространстве времени

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FrameRate `` | `` FFrameRate `` | — | — |

`` /Script/MovieScene.MovieSceneSequencePlayer:SetFrameRate ``

## `` MovieSceneSequencePlayer:SetHideHud ``

Задать, будет отображаться HUD-интерфейс во время игры или нет.
@param HideHud — Новое значение для "Скрыть HUD во время игры".

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` HideHud `` | `` bool `` | — | — |

`` /Script/MovieScene.MovieSceneSequencePlayer:SetHideHud ``

## `` MovieSceneSequencePlayer:SetPlayRate ``

Задать скорость воспроизведения данного плеера. При отрицательных значениях анимация будет воспроизводиться в обратном порядке.
@param PlayRate — Новая скорость воспроизведения анимации.

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlayRate `` | `` float `` | — | — |

`` /Script/MovieScene.MovieSceneSequencePlayer:SetPlayRate ``

## `` MovieSceneSequencePlayer:SetPlaybackPosition ``

Задать текущее время плеера, выполнив оценку от текущего времени до заданного, как если бы воспроизводилась последовательность.
Вызывает события в пределах оцениваемого диапазона. Не изменять постоянный статус воспроизведения в плеере (IsPlaying).

@param PlaybackParams Параметры момента (например, момента, с которого нужно начать воспроизведение)

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` PlaybackParams `` | `` FMovieSceneSequencePlaybackParams `` | — | — |

`` /Script/MovieScene.MovieSceneSequencePlayer:SetPlaybackPosition ``

## `` MovieSceneSequencePlayer:SetTimeRange ``

Установить допустимый диапазон воспроизведения для этой последовательности, определяемый временем начала и длительностью (в секундах)

@param StartTime       Время начала воспроизведения последовательности в секундах
@param Duration        Длительность воспроизведения

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` StartTime `` | `` float `` | — | — |
| `` Duration `` | `` float `` | — | — |

`` /Script/MovieScene.MovieSceneSequencePlayer:SetTimeRange ``

## `` MovieSceneSequencePlayer:SetWeight ``

Установить вручную вес, который будет умножаться на все смешиваемые элементы в этой последовательности
@note Рекомендуется указывать вес от 0 до 1, хотя это не является обязательным
@note Рекомендуется, чтобы либо для параметра FMovieSceneSequencePlaybackSettings::DynamicWeighting было установлено значение true для этого плеера, либо ресурс, который воспроизводится, должен быть настроен на включение динамического веса во избежание нежелательного поведения

@param InWeight    Вес для применения ко всем элементам в этой последовательности

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InWeight `` | `` double `` | — | — |

`` /Script/MovieScene.MovieSceneSequencePlayer:SetWeight ``

## `` MovieSceneSequencePlayer:Stop ``

Остановить воспроизведение и переместить курсор в конец (или начало для обратного воспроизведения) последовательности.

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MovieScene.MovieSceneSequencePlayer:Stop ``

## `` MovieSceneSequencePlayer:StopAtCurrentTime ``

Остановить воспроизведение, не перемещая курсор.

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/MovieScene.MovieSceneSequencePlayer:StopAtCurrentTime ``

## `` MovieSceneSubSection:GetSequence ``

Получить последовательность, назначенную этой секции.

@return Последовательность.
@see SetSequence

Результат — `` UMovieSceneSequence* ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/MovieScene.MovieSceneSubSection:GetSequence ``

## `` MovieSceneSubSection:SetSequence ``

Устанавливает последовательность, воспроизводимую этой секцией.

@param Sequence Воспроизводимая последовательность.
@see GetSequence

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/MovieScene.MovieSceneSubSection:SetSequence ``

## `` OnMovieSceneSequencePlayerEvent__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

`` /Script/MovieScene.OnMovieSceneSequencePlayerEvent__DelegateSignature ``

## `` TestMovieSceneArrayPropertiesActor:SetTestSetterFloat ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Test.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InValue `` | `` float `` | — | — |

`` /Script/MovieScene.TestMovieSceneArrayPropertiesActor:SetTestSetterFloat ``

