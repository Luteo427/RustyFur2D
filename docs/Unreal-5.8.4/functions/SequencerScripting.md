# SequencerScripting

[Все модули](README.md)

## `` MovieSceneBindingExtensions:AddTrack ``

Добавить новую дорожку в указанную привязку

@param InBinding     Привязка, в которую добавляется дорожка
@param TrackType     Тип класса UMovieSceneTrack, определяющий тип создаваемой дорожки
@return Вновь созданная дорожка, если создание прошло успешно

Результат — `` UMovieSceneTrack* ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` TrackType `` | `` TSubclassOf<UMovieSceneTrack> `` | — | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:AddTrack ``

## `` MovieSceneBindingExtensions:EqualEqual_MovieSceneBindingProxy ``

Возвращает "true", если значения равны (А==В)

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FMovieSceneBindingProxy `` | — | — |
| `` B `` | `` FMovieSceneBindingProxy `` | — | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:EqualEqual_MovieSceneBindingProxy ``

## `` MovieSceneBindingExtensions:FindTracksByExactType ``

Найти все дорожки в пределах данной привязки указанного типа, не допускающие использования типов с делением на подклассы

@param InBinding     Привязка, в которой выполняется поиск дорожек
@param TrackType     Тип класса UMovieSceneTrack, задающий конкретные типы возвращаемых дорожек
@return Массив, содержащий дорожки, строго соответствующие указанному типу

Результат — `` TArray<UMovieSceneTrack*> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` TrackType `` | `` TSubclassOf<UMovieSceneTrack> `` | — | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:FindTracksByExactType ``

## `` MovieSceneBindingExtensions:FindTracksByType ``

Найти все дорожки в пределах данной привязки указанного типа

@param InBinding     Привязка, в которой выполняется поиск дорожек
@param TrackType     Тип класса UMovieSceneTrack, задающий типы возвращаемых дорожек
@return Массив, содержащий дорожки, соответствующие указанному типу

Результат — `` TArray<UMovieSceneTrack*> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` TrackType `` | `` TSubclassOf<UMovieSceneTrack> `` | — | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:FindTracksByType ``

## `` MovieSceneBindingExtensions:GetChildPossessables ``

Получить все дочерние объекты этой привязки

@param InBinding     Привязка для получения дочерних объектов
@return Массив, который содержит все дочерние объекты привязки

Результат — `` TArray<FMovieSceneBindingProxy> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:GetChildPossessables ``

## `` MovieSceneBindingExtensions:GetDisplayName ``

Получить название этой привязки.

@param InBinding Привязка, название которой нужно получить
@return Отображаемое название привязки

Результат — `` FText ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:GetDisplayName ``

## `` MovieSceneBindingExtensions:GetId ``

Получить идентификатор этой привязки.

@param InBinding     Привязка, идентификатор которой нужно получить.
@return ГУИД уникального представления этой привязки

Результат — `` FGuid ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:GetId ``

## `` MovieSceneBindingExtensions:GetName ``

Получить неотображаемое название объекта для этой привязки.

@param InBinding     Привязка, для которой нужно получить имя.
@return Название привязки

Результат — `` FString ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:GetName ``

## `` MovieSceneBindingExtensions:GetObjectTemplate ``

Получить шаблон объекта этой привязки

@param InBinding     Привязка, для которой нужно получить шаблон объекта
@return Шаблон объекта этой привязки

Результат — `` UObject* ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:GetObjectTemplate ``

## `` MovieSceneBindingExtensions:GetParent ``

Получить родительский элемент этой привязки

@param InBinding     Привязка, родительский элемент которой нужно получить
@return Родительский элемент привязки

Результат — `` FMovieSceneBindingProxy ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:GetParent ``

## `` MovieSceneBindingExtensions:GetPossessedObjectClass ``

Получить класс объекта, которым управляет данная привязка

@param InBinding     Привязка, для которой нужно получить класс управляемого объекта
@return Класс управляемого объекта для этой привязки

Результат — `` UClass* ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:GetPossessedObjectClass ``

## `` MovieSceneBindingExtensions:GetSortingOrder ``

Получить порядок сортировки для этой привязки

@param InBinding        Привязка, с которой необходимо получить порядок сортировки
@return Возвращает порядок сортировки запрашиваемой привязки

Результат — `` int32 ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:GetSortingOrder ``

## `` MovieSceneBindingExtensions:GetTracks ``

Получает все дорожки, которые хранятся в пределах этой привязки

@param InBinding     Привязка для поиска дорожек
@return Массив, который содержит все дорожки привязки

Результат — `` TArray<UMovieSceneTrack*> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:GetTracks ``

## `` MovieSceneBindingExtensions:IsValid ``

Проверить, действительна ли указанная привязка

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:IsValid ``

## `` MovieSceneBindingExtensions:MoveBindingContents ``

Перемещение всего содержимого указанного идентификатора привязки (дорожки, дочерние привязки) на другой

@param SourceBindingId Идентификатор привязки, от которого выполняется перемещение всех дорожек и дочерних элементов
@param DestinationBindingId Идентификатор привязки, на который выполняется перемещение содержимого

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` SourceBindingId `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` DestinationBindingId `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:MoveBindingContents ``

## `` MovieSceneBindingExtensions:NotEqual_MovieSceneBindingProxy ``

Возвращает "true", если значения не равны (А != B)

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` A `` | `` FMovieSceneBindingProxy `` | — | — |
| `` B `` | `` FMovieSceneBindingProxy `` | — | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:NotEqual_MovieSceneBindingProxy ``

## `` MovieSceneBindingExtensions:Remove ``

Удаление указанной привязки

@param InBinding     Привязка, от которой выполняется удаление дорожки

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:Remove ``

## `` MovieSceneBindingExtensions:RemoveTrack ``

Удаление указанной дорожки из этой привязки

@param InBinding     Привязка, от которой выполняется удаление дорожки
@param TrackToRemove Дорожка для удаления

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` TrackToRemove `` | `` UMovieSceneTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:RemoveTrack ``

## `` MovieSceneBindingExtensions:SetDisplayName ``

Установить название этой привязки

@param InBinding     Привязка, название которой нужно получить.
@param InName Отображаемое название привязки

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` InDisplayName `` | `` FText `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:SetDisplayName ``

## `` MovieSceneBindingExtensions:SetName ``

Установить неотображаемое название объекта для этой привязки.

@param InBinding     Привязка, для которой нужно получить имя.
@param InName Название привязки

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` InName `` | `` FString `` | — | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:SetName ``

## `` MovieSceneBindingExtensions:SetParent ``

Установить родительский элемент для этой привязки.

@param InBinding     Привязка для установки
@param InParentBinding     Родительский элемент, который нужно установить для InBinding

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` InParentBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:SetParent ``

## `` MovieSceneBindingExtensions:SetSortingOrder ``

Задать порядок сортировки для этой привязки

@param InBinding        Привязка, с которой необходимо получить порядок сортировки
@param SortingOrder Порядок сортировки, который необходимо задать

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` SortingOrder `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:SetSortingOrder ``

## `` MovieSceneBindingExtensions:SetSpawnableBindingID ``

Установить временный идентификатор, которым должна обладать размещённая привязка

@param InBinding     Привязка для установки
@param SpawnableBindingID Идентификатор привязки временного объекта

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` SpawnableBindingID `` | `` FMovieSceneObjectBindingID `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingExtensions:SetSpawnableBindingID ``

## `` MovieSceneBindingTagExtensions:GetAllBindingTags ``

Получить имя каждого тега, зарегистрированного в MovieScene последовательности.

Результат — `` TArray<FName> ``.

Категория — Sequencer|Tags.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneBindingTagExtensions:GetAllBindingTags ``

## `` MovieSceneBindingTagExtensions:GetBindingTags ``

Получить каждый тег, который в настоящее время прикреплён к этой конкретной привязке.

Результат — `` TArray<FName> ``.

Категория — Sequencer|Tags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Binding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneBindingTagExtensions:GetBindingTags ``

## `` MovieSceneBindingTagExtensions:RemoveBindingTag ``

Полностью удалить тег из последовательности. Удаляет тег из каждой
привязки, в которой он присутствовал, и удаляет регистрацию.

Результат — `` void ``.

Категория — Sequencer|Tags.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` TagName `` | `` FName `` | — | — |

`` /Script/SequencerScripting.MovieSceneBindingTagExtensions:RemoveBindingTag ``

## `` MovieSceneBindingTagExtensions:TagBinding ``

Прикрепить тег к заданной привязке. Если имя тега не встречалось
ранее, оно автоматически регистрируется в списке тегов MovieScene.

Результат — `` void ``.

Категория — Sequencer|Tags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Binding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` TagName `` | `` FName `` | — | — |

`` /Script/SequencerScripting.MovieSceneBindingTagExtensions:TagBinding ``

## `` MovieSceneBindingTagExtensions:UntagBinding ``

Удалить тег из указанной привязки. Ничего не делает, если привязка не имеет тега.

Результат — `` void ``.

Категория — Sequencer|Tags.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Binding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` TagName `` | `` FName `` | — | — |

`` /Script/SequencerScripting.MovieSceneBindingTagExtensions:UntagBinding ``

## `` MovieSceneConditionExtensions:ClearSectionCondition ``

Удалить условие из этой секции

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneConditionExtensions:ClearSectionCondition ``

## `` MovieSceneConditionExtensions:ClearTrackCondition ``

Удалить условие уровня дорожки

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneConditionExtensions:ClearTrackCondition ``

## `` MovieSceneConditionExtensions:ClearTrackRowCondition ``

Удалить условие из определённой строки дорожки

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |
| `` RowIndex `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneConditionExtensions:ClearTrackRowCondition ``

## `` MovieSceneConditionExtensions:GetSectionCondition ``

Получить условие в этом разделе или nullptr, если ничего не установлено

Результат — `` UMovieSceneCondition* ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneConditionExtensions:GetSectionCondition ``

## `` MovieSceneConditionExtensions:GetTrackCondition ``

Получить условие уровня дорожки или nullptr, если ничего не задано

Результат — `` UMovieSceneCondition* ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneConditionExtensions:GetTrackCondition ``

## `` MovieSceneConditionExtensions:GetTrackRowCondition ``

Получить условие в определённой строке дорожки или nullptr, если ничего не установлено

Результат — `` UMovieSceneCondition* ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |
| `` RowIndex `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneConditionExtensions:GetTrackRowCondition ``

## `` MovieSceneConditionExtensions:SetSectionCondition ``

Задать условие для этого раздела, создав новый экземпляр указанного класса.
Передать nullptr для очистки условия.

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |
| `` ConditionClass `` | `` TSubclassOf<UMovieSceneCondition> `` | — | — |

`` /Script/SequencerScripting.MovieSceneConditionExtensions:SetSectionCondition ``

## `` MovieSceneConditionExtensions:SetTrackCondition ``

Установить условие на уровне дорожки путём создания нового экземпляра указанного класса.
Передать nullptr для очистки условия.

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |
| `` ConditionClass `` | `` TSubclassOf<UMovieSceneCondition> `` | — | — |

`` /Script/SequencerScripting.MovieSceneConditionExtensions:SetTrackCondition ``

## `` MovieSceneConditionExtensions:SetTrackRowCondition ``

Установить условие на определённой строке дорожки, создав новый экземпляр указанного класса.
Передать nullptr для очистки условия строки.

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |
| `` RowIndex `` | `` int32 `` | — | — |
| `` ConditionClass `` | `` TSubclassOf<UMovieSceneCondition> `` | — | — |

`` /Script/SequencerScripting.MovieSceneConditionExtensions:SetTrackRowCondition ``

## `` MovieSceneDoubleVectorTrackExtensions:GetNumChannelsUsed ``

Получить количество каналов, используемых для этой дорожки

@param Track        Дорожка для запроса количества используемых каналов
@return Количество каналов, используемых для этой дорожки

Результат — `` int32 ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneDoubleVectorTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneDoubleVectorTrackExtensions:GetNumChannelsUsed ``

## `` MovieSceneDoubleVectorTrackExtensions:SetNumChannelsUsed ``

Установить количество каналов, используемых для этой дорожки

@param Track        Устанавливаемая дорожка
@return Количество каналов, используемых для этой дорожки

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneDoubleVectorTrack* `` | — | — |
| `` InNumChannelsUsed `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneDoubleVectorTrackExtensions:SetNumChannelsUsed ``

## `` MovieSceneEventTrackExtensions:AddEventRepeaterSection ``

Создать новый фрагмент повторителя события для заданной дорожки

@param Track        Дорожка события, к которой добавляется новый фрагмент повторителя события
@return Вновь созданный фрагмент повторителя события

Результат — `` UMovieSceneEventRepeaterSection* ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTrack `` | `` UMovieSceneEventTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneEventTrackExtensions:AddEventRepeaterSection ``

## `` MovieSceneEventTrackExtensions:AddEventTriggerSection ``

Создать новый фрагмент триггера события для заданной дорожки

@param Track        Дорожка события, к которой добавляется новый фрагмент триггера события
@return Вновь созданный фрагмент триггера события

Результат — `` UMovieSceneEventTriggerSection* ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTrack `` | `` UMovieSceneEventTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneEventTrackExtensions:AddEventTriggerSection ``

## `` MovieSceneEventTrackExtensions:GetBoundObjectPropertyClass ``

Вернуть класс свойства связанного объекта

@param EventKey    Опорный кадр события, из которого следует получать свойства связанного объекта
@return Класс свойства связанного объекта

Результат — `` UClass* ``.

Категория — Sequencer|Event.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` EventKey `` | `` FMovieSceneEvent `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneEventTrackExtensions:GetBoundObjectPropertyClass ``

## `` MovieSceneFloatVectorTrackExtensions:GetNumChannelsUsed ``

Получить количество каналов, используемых для этой дорожки

@param Track        Дорожка для запроса количества используемых каналов
@return Количество каналов, используемых для этой дорожки

Результат — `` int32 ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneFloatVectorTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneFloatVectorTrackExtensions:GetNumChannelsUsed ``

## `` MovieSceneFloatVectorTrackExtensions:SetNumChannelsUsed ``

Установить количество каналов, используемых для этой дорожки

@param Track        Устанавливаемая дорожка
@return Количество каналов, используемых для этой дорожки

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneFloatVectorTrack* `` | — | — |
| `` InNumChannelsUsed `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneFloatVectorTrackExtensions:SetNumChannelsUsed ``

## `` MovieSceneFolderExtensions:AddChildFolder ``

Добавить дочернюю папку в целевую папку

@param TargetFolder  Папка для добавления вложенной папки
@param FolderToAdd   Добавляемая вложенная папка
@return True, если успешно добавлена

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetFolder `` | `` UMovieSceneFolder* `` | — | — |
| `` FolderToAdd `` | `` UMovieSceneFolder* `` | — | — |

`` /Script/SequencerScripting.MovieSceneFolderExtensions:AddChildFolder ``

## `` MovieSceneFolderExtensions:AddChildObjectBinding ``

Добавить ГУИД для объекта с привязкой к этой папке

@param Folder                        Папка, в которую нужно добавить дочерний объект
@param InTrack         Привязка для добавления в папку
@return True, если добавление прошло успешно

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Folder `` | `` UMovieSceneFolder* `` | — | — |
| `` InObjectBinding `` | `` FMovieSceneBindingProxy `` | — | — |

`` /Script/SequencerScripting.MovieSceneFolderExtensions:AddChildObjectBinding ``

## `` MovieSceneFolderExtensions:AddChildTrack ``

Добавить дорожку в эту папку

@param Folder                        Папка, в которую нужно добавить дочернюю дорожку
@param InTrack         Дорожка для добавления в папку
@return True, если добавление прошло успешно

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Folder `` | `` UMovieSceneFolder* `` | — | — |
| `` InTrack `` | `` UMovieSceneTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneFolderExtensions:AddChildTrack ``

## `` MovieSceneFolderExtensions:GetChildFolders ``

Получить дочерние папки для заданной папки

@param Folder        Папка, для которой нужно получить дочерние папки
@return Дочерние папки, связанные с заданной папкой

Результат — `` TArray<UMovieSceneFolder*> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Folder `` | `` UMovieSceneFolder* `` | — | — |

`` /Script/SequencerScripting.MovieSceneFolderExtensions:GetChildFolders ``

## `` MovieSceneFolderExtensions:GetChildObjectBindings ``

Получить привязки объектов, содержащиеся в этой папке

@param Folder        Папка, из которой следует получить привязки объектов
@return Возвращает привязки объектов в заданной папке

Результат — `` TArray<FMovieSceneBindingProxy> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Folder `` | `` UMovieSceneFolder* `` | — | — |

`` /Script/SequencerScripting.MovieSceneFolderExtensions:GetChildObjectBindings ``

## `` MovieSceneFolderExtensions:GetChildTracks ``

Получить дорожки, содержащиеся в этой папке

@param Folder        Папка, из которой следует получить дорожки
@return Возвращает дорожки в указанной папке

Результат — `` TArray<UMovieSceneTrack*> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Folder `` | `` UMovieSceneFolder* `` | — | — |

`` /Script/SequencerScripting.MovieSceneFolderExtensions:GetChildTracks ``

## `` MovieSceneFolderExtensions:GetFolderColor ``

Получить цвет отображения заданной папки

@param Folder                        Папка, для которой нужно получить цвет отображения
@return Возвращает true при успешной установке цвета отображения папки

Результат — `` FColor ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Folder `` | `` UMovieSceneFolder* `` | — | — |

`` /Script/SequencerScripting.MovieSceneFolderExtensions:GetFolderColor ``

## `` MovieSceneFolderExtensions:GetFolderName ``

Получить отображаемое название заданной папки

@param Folder        Используемая папка
@return Возвращает название целевой папки

Результат — `` FName ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Folder `` | `` UMovieSceneFolder* `` | — | — |

`` /Script/SequencerScripting.MovieSceneFolderExtensions:GetFolderName ``

## `` MovieSceneFolderExtensions:RemoveChildFolder ``

Удалить из заданной папки дочернюю папку

@param TargetFolder          Папка, из которой нужно удалить дочернюю папку
@param FolderToRemove        Дочерняя папка, которую нужно удалить
@return "true" при успешном выполнении операции

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TargetFolder `` | `` UMovieSceneFolder* `` | — | — |
| `` FolderToRemove `` | `` UMovieSceneFolder* `` | — | — |

`` /Script/SequencerScripting.MovieSceneFolderExtensions:RemoveChildFolder ``

## `` MovieSceneFolderExtensions:RemoveChildObjectBinding ``

Удалить из заданной папки привязку объекта

@param Folder          Папка, из которой нужно удалить привязку объекта
@param InObjectBinding        Привязка объекта, которую нужно удалить
@return "true" при успешном выполнении операции

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Folder `` | `` UMovieSceneFolder* `` | — | — |
| `` InObjectBinding `` | `` FMovieSceneBindingProxy `` | const | — |

`` /Script/SequencerScripting.MovieSceneFolderExtensions:RemoveChildObjectBinding ``

## `` MovieSceneFolderExtensions:RemoveChildTrack ``

Удалить из данной папки дорожку

@param Folder                        Папка, из которой нужно удалить дорожку
@param InTrack                   Дорожка, которую нужно удалить
@return Возвращает значение "true" при успешном выполнении операции

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Folder `` | `` UMovieSceneFolder* `` | — | — |
| `` InTrack `` | `` UMovieSceneTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneFolderExtensions:RemoveChildTrack ``

## `` MovieSceneFolderExtensions:SetFolderColor ``

Установить цвет отображения заданной папки

@param Folder                        Папка, для которой нужно установить цвет отображения
@param InFolderColor         Новый цвет отображения папки
@return "true" при успешной установке цвета отображения папки

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Folder `` | `` UMovieSceneFolder* `` | — | — |
| `` InFolderColor `` | `` FColor `` | — | — |

`` /Script/SequencerScripting.MovieSceneFolderExtensions:SetFolderColor ``

## `` MovieSceneFolderExtensions:SetFolderName ``

Установить имя для заданной папке

@param Folder                        Папка, для которой нужно установить имя
@param InFolderColor         Новое имя папки
@return "true" при успешной установке имени папки

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Folder `` | `` UMovieSceneFolder* `` | — | — |
| `` InFolderName `` | `` FName `` | — | — |

`` /Script/SequencerScripting.MovieSceneFolderExtensions:SetFolderName ``

## `` MovieSceneMaterialTrackExtensions:GetMaterialIndex ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Sequencer|Track.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneComponentMaterialTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneMaterialTrackExtensions:GetMaterialIndex ``

## `` MovieSceneMaterialTrackExtensions:GetMaterialInfo ``

Получить информацию о материале компонента, который анимируется этой дорожкой материала.
@param Track Используемая дорожка
@return Информация о материале.

Результат — `` FComponentMaterialInfo ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneComponentMaterialTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneMaterialTrackExtensions:GetMaterialInfo ``

## `` MovieSceneMaterialTrackExtensions:SetMaterialIndex ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneComponentMaterialTrack* `` | — | — |
| `` MaterialIndex `` | `` int32 `` | const | — |

`` /Script/SequencerScripting.MovieSceneMaterialTrackExtensions:SetMaterialIndex ``

## `` MovieSceneMaterialTrackExtensions:SetMaterialInfo ``

Задать информацию о материале компонента, который анимируется этой дорожкой материала.
@param Track Используемая дорожка
@param MaterialInfo Необходимая информация об анимируемом материале.

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneComponentMaterialTrack* `` | — | — |
| `` MaterialInfo `` | `` FComponentMaterialInfo `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneMaterialTrackExtensions:SetMaterialInfo ``

## `` MovieScenePrimitiveMaterialTrackExtensions:GetMaterialIndex ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Sequencer|Track.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieScenePrimitiveMaterialTrack* `` | — | — |

`` /Script/SequencerScripting.MovieScenePrimitiveMaterialTrackExtensions:GetMaterialIndex ``

## `` MovieScenePrimitiveMaterialTrackExtensions:GetMaterialInfo ``

Получить информацию о материале компонента, который анимируется этой дорожкой материала.
@param Track Используемая дорожка
@return Информация о материале.

Результат — `` FComponentMaterialInfo ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieScenePrimitiveMaterialTrack* `` | — | — |

`` /Script/SequencerScripting.MovieScenePrimitiveMaterialTrackExtensions:GetMaterialInfo ``

## `` MovieScenePrimitiveMaterialTrackExtensions:SetMaterialIndex ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieScenePrimitiveMaterialTrack* `` | — | — |
| `` MaterialIndex `` | `` int32 `` | const | — |

`` /Script/SequencerScripting.MovieScenePrimitiveMaterialTrackExtensions:SetMaterialIndex ``

## `` MovieScenePrimitiveMaterialTrackExtensions:SetMaterialInfo ``

Задать информацию о материале компонента, который анимируется этой дорожкой материала.
@param Track Используемая дорожка
@param MaterialInfo Необходимая информация об анимируемом материале.

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieScenePrimitiveMaterialTrack* `` | — | — |
| `` MaterialInfo `` | `` FComponentMaterialInfo `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieScenePrimitiveMaterialTrackExtensions:SetMaterialInfo ``

## `` MovieScenePropertyTrackExtensions:GetByteTrackEnum ``

Получить enum этой дорожки байтов

@param Track        Используемая дорожка
@return Enum для этой дорожки байтов

Результат — `` UEnum* ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneByteTrack* `` | — | — |

`` /Script/SequencerScripting.MovieScenePropertyTrackExtensions:GetByteTrackEnum ``

## `` MovieScenePropertyTrackExtensions:GetObjectPropertyClass ``

Получить класс свойства этой дорожки свойства объекта

@param Track      Используемая дорожка
@return Класс свойства этой дорожки свойства объекта

Результат — `` UClass* ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneObjectPropertyTrack* `` | — | — |

`` /Script/SequencerScripting.MovieScenePropertyTrackExtensions:GetObjectPropertyClass ``

## `` MovieScenePropertyTrackExtensions:GetPropertyName ``

Получить название свойства этой дорожки

@param Track        Дорожка для использования
@return Название свойства этой дорожки

Результат — `` FName ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieScenePropertyTrack* `` | — | — |

`` /Script/SequencerScripting.MovieScenePropertyTrackExtensions:GetPropertyName ``

## `` MovieScenePropertyTrackExtensions:GetPropertyPath ``

Получить путь к свойству этой дорожки

@param Track        Дорожка для использования
@return Путь к свойству этой дорожки

Результат — `` FString ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieScenePropertyTrack* `` | — | — |

`` /Script/SequencerScripting.MovieScenePropertyTrackExtensions:GetPropertyPath ``

## `` MovieScenePropertyTrackExtensions:GetUniqueTrackName ``

Получить уникальное название этой дорожки

@param Track        Дорожка для использования
@return Уникальное название этой дорожки

Результат — `` FName ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieScenePropertyTrack* `` | — | — |

`` /Script/SequencerScripting.MovieScenePropertyTrackExtensions:GetUniqueTrackName ``

## `` MovieScenePropertyTrackExtensions:SetByteTrackEnum ``

Установить enum этой дорожки байтов.

@param Track        Используемая дорожка
@return Enum для установки

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneByteTrack* `` | — | — |
| `` InEnum `` | `` UEnum* `` | — | — |

`` /Script/SequencerScripting.MovieScenePropertyTrackExtensions:SetByteTrackEnum ``

## `` MovieScenePropertyTrackExtensions:SetObjectPropertyClass ``

Установить класс свойства этой дорожки свойства объекта

@param Track      Используемая дорожка
@param PropertyClass Устанавливаемый класс свойства
@param bInClassProperty Определяет, является ли класс свойства свойством класса или нет, и с учётом этого определяет, следует ли использовать инструмент выбора свойства класса вместо инструмента выбора свойства объекта

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneObjectPropertyTrack* `` | — | — |
| `` PropertyClass `` | `` UClass* `` | — | — |
| `` bInClassProperty `` | `` bool `` | — | `` false `` |

`` /Script/SequencerScripting.MovieScenePropertyTrackExtensions:SetObjectPropertyClass ``

## `` MovieScenePropertyTrackExtensions:SetPropertyNameAndPath ``

Задать имя свойства этой дорожки и путь

@param Track        Дорожка для использования
@param InPropertyName Название свойства
@param InPropertyPath Путь к свойству

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieScenePropertyTrack* `` | — | — |
| `` InPropertyName `` | `` FName `` | out, reference, const | — |
| `` InPropertyPath `` | `` FString `` | — | — |

`` /Script/SequencerScripting.MovieScenePropertyTrackExtensions:SetPropertyNameAndPath ``

## `` MovieSceneScriptingActorReferenceChannel:AddKey ``

Добавить ключ к этому каналу. Этот параметр инициирует новый ключ и возвращает ссылку на него.
@param        InTime                  Кадр, на который должен перейти этот ключ. Учитывает TimeUnit, определяя этот параметр как частоту отображения кадров или тактовое разрешение кадров.
@param        NewValue                Значение, с которым должен быть создан этот ключ.
@param        SubFrame                Дополнительный [0–1) ограниченный промежуточный кадр, которому будет присвоен этот ключ. Игнорируется, если в TimeUnit установлено значение «Тактовое разрешение».
@param        TimeUnit                 Единица измерения InTime для частоты отображения кадров или тактового разрешения кадров.
@return       Возвращает ключ, который был создан с заданными значениями в заданное время.

Результат — `` UMovieSceneScriptingActorReferenceKey* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTime `` | `` FFrameNumber `` | const | — |
| `` NewValue `` | `` FMovieSceneObjectBindingID `` | — | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingActorReferenceChannel:AddKey ``

## `` MovieSceneScriptingActorReferenceChannel:GetDefault ``

Получить значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей. Только действительное
значение, если HasDefault() возвращает значение true.

Результат — `` FMovieSceneObjectBindingID ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingActorReferenceChannel:GetDefault ``

## `` MovieSceneScriptingActorReferenceChannel:GetKeys ``

Получает все ключи в этом канале.
@return       Возвращает массив UMovieSceneScriptingActorReferenceKeys, которые хранятся в этом канале.
                      Возвращает все ключи, даже если они обрезаны границами владеющей секции или находятся за пределами текущего диапазона воспроизведения последовательности.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingActorReferenceChannel:GetKeys ``

## `` MovieSceneScriptingActorReferenceChannel:GetKeysByIndex ``

Получает опорные кадры в этом канале, указанные определённым индексом.
@Indices  Индексы для получения опорных кадров
@return       Массив UMovieSceneScriptingKey, содержащийся в этом канале.
                      Возвращает все опорные точки, указанные индексами, даже вне диапазона.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneScriptingActorReferenceChannel:GetKeysByIndex ``

## `` MovieSceneScriptingActorReferenceChannel:HasDefault ``

@return Возвращает: "Для этого канала установлено значение по умолчанию?"

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingActorReferenceChannel:HasDefault ``

## `` MovieSceneScriptingActorReferenceChannel:RemoveDefault ``

Удалить значение этого канала по умолчанию, из-за которого канал не имеет никакой силы при отсутствии ключей

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/SequencerScripting.MovieSceneScriptingActorReferenceChannel:RemoveDefault ``

## `` MovieSceneScriptingActorReferenceChannel:RemoveKey ``

Удаляет указанный опорный кадр. Ничего не происходит, если опорный кадр не указан или принадлежит другому каналу.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` UMovieSceneScriptingKey* `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingActorReferenceChannel:RemoveKey ``

## `` MovieSceneScriptingActorReferenceChannel:SetDefault ``

Задать значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей.
Автоматически задаёт для bHasDefaultValue значение true.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultValue `` | `` FMovieSceneObjectBindingID `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingActorReferenceChannel:SetDefault ``

## `` MovieSceneScriptingActorReferenceChannel:Transform ``

Преобразует ключи времени канала по смещению, масштабу и центральной точке
@param       OffsetFrame         Величина смещения ключей
@param       Scale           Величина изменения масштаба ключей
@param       PivotFrame          Центральный кадр при изменении масштаба ключей
@param   ScriptingRange  Временной диапазон преобразуемых ключей
@param       TimeUnit                Единица измерения OffsetFrame, PivotFrame или ScriptingRange - кадры частоты отображения или тактовое разрешение.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OffsetFrame `` | `` FFrameNumber `` | — | — |
| `` Scale `` | `` double `` | — | — |
| `` PivotFrame `` | `` FFrameNumber `` | — | — |
| `` ScriptingRange `` | `` FSequencerScriptingRange `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingActorReferenceChannel:Transform ``

## `` MovieSceneScriptingActorReferenceKey:GetTime ``

Получает время для этого ключа от канала-владельца.
@param TimeUnit       Возвращать время в величинах частоты отображения кадров (возможно, со значением промежуточных кадров) или тактового разрешения без значений промежуточных кадров?
@return                       Возвращает время этого ключа, который объединяет номер кадра и промежуточный кадр, на котором он находится. Значение промежуточного кадра будет равно нулю, если запросить тактовое разрешение.

Результат — `` FFrameTime ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingActorReferenceKey:GetTime ``

## `` MovieSceneScriptingActorReferenceKey:GetValue ``

Получает значение для этого ключа от канала-владельца.
@return       Возвращает привязку объектов для этого ключа.

Результат — `` FMovieSceneObjectBindingID ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingActorReferenceKey:GetValue ``

## `` MovieSceneScriptingActorReferenceKey:SetTime ``

Задаёт время этого опорного кадра в канале-владельце. Заменяет любой существующий опорный кадр в соответствующем кадре в этом канале.
@param NewFrameNumber В какой кадр будет перемещён опорный кадр? Единица измерения времени задаётся в TimeUnit.
@param SubFrame               К какому субкадру нужно перейти, если в качестве величины времени используется частота отображения? Ограничено диапазоном [0–1), игнорируется, если в TimeUnit установлено значение Tick Resolution ("Тактовое разрешение").
@param TimeUnit               Нужно ли интерпретировать NewFrameNumber в величинах частоты отображения кадров или тактового разрешения?

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrameNumber `` | `` FFrameNumber `` | out, reference, const | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingActorReferenceKey:SetTime ``

## `` MovieSceneScriptingActorReferenceKey:SetValue ``

Задаёт значение для этого ключа, отражая его в канале-владельце.
@param InNewValue     Новая привязка объектов для этого ключа.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` FMovieSceneObjectBindingID `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneScriptingActorReferenceKey:SetValue ``

## `` MovieSceneScriptingBoolChannel:AddKey ``

Добавить ключ к этому каналу. Этот параметр инициирует новый ключ и возвращает ссылку на него.
@param        InTime                  Кадр, на который должен перейти этот ключ. Учитывает TimeUnit, определяя этот параметр как частоту отображения кадров или тактовое разрешение кадров.
@param        NewValue                Значение, с которым должен быть создан этот ключ.
@param        SubFrame                Дополнительный [0–1) ограниченный промежуточный кадр, которому будет присвоен этот ключ. Игнорируется, если в TimeUnit установлено значение «Тактовое разрешение».
@param        TimeUnit                 Единица измерения InTime для частоты отображения кадров или тактового разрешения кадров.
@return       Возвращает ключ, который был создан с заданными значениями в заданное время.

Результат — `` UMovieSceneScriptingBoolKey* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTime `` | `` FFrameNumber `` | out, reference, const | — |
| `` NewValue `` | `` bool `` | — | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingBoolChannel:AddKey ``

## `` MovieSceneScriptingBoolChannel:ComputeEffectiveRange ``

Вычислить эффективный диапазон этого канала, например, границы для времени опорных кадров

@return Возвращает диапазон, представляющий наибольший диапазон времени, занимаемого этим каналом, в разрешении кадра последовательности

Результат — `` FSequencerScriptingRange ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingBoolChannel:ComputeEffectiveRange ``

## `` MovieSceneScriptingBoolChannel:EvaluateKeys ``

Получает прописанные ключи в этом канале.
@return       Возвращает массив значений, которые хранятся в этом канале.
                      Возвращает прописанные ключи в указанном диапазоне.

Результат — `` TArray<bool> ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | — | — |
| `` FrameRate `` | `` FFrameRate `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingBoolChannel:EvaluateKeys ``

## `` MovieSceneScriptingBoolChannel:GetDefault ``

Получить значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей. Только действительное
значение, если HasDefault() возвращает значение true.

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingBoolChannel:GetDefault ``

## `` MovieSceneScriptingBoolChannel:GetKeys ``

Получает все ключи в этом канале.
@return       Возвращает массив UMovieSceneScriptingBoolKeys, которые хранятся в этом канале.
                      Возвращает все ключи, даже если они обрезаны границами владеющей секции или находятся за пределами текущего диапазона воспроизведения последовательности.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingBoolChannel:GetKeys ``

## `` MovieSceneScriptingBoolChannel:GetKeysByIndex ``

Получает опорные кадры в этом канале, указанные определённым индексом.
@Indices  Индексы для получения опорных кадров
@return       Массив UMovieSceneScriptingKey, содержащийся в этом канале.
                      Возвращает все опорные точки, указанные индексами, даже вне диапазона.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneScriptingBoolChannel:GetKeysByIndex ``

## `` MovieSceneScriptingBoolChannel:GetNumKeys ``

Возвращает количество ключей в этом канале.

Результат — `` int32 ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingBoolChannel:GetNumKeys ``

## `` MovieSceneScriptingBoolChannel:HasDefault ``

@return Возвращает: "Для этого канала установлено значение по умолчанию?"

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingBoolChannel:HasDefault ``

## `` MovieSceneScriptingBoolChannel:RemoveDefault ``

Удалить значение этого канала по умолчанию, из-за которого канал не имеет никакой силы при отсутствии ключей

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/SequencerScripting.MovieSceneScriptingBoolChannel:RemoveDefault ``

## `` MovieSceneScriptingBoolChannel:RemoveKey ``

Удаляет указанный опорный кадр. Ничего не происходит, если опорный кадр не указан или принадлежит другому каналу.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` UMovieSceneScriptingKey* `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingBoolChannel:RemoveKey ``

## `` MovieSceneScriptingBoolChannel:SetDefault ``

Задать значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей.
Автоматически задаёт для bHasDefaultValue значение true.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultValue `` | `` bool `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingBoolChannel:SetDefault ``

## `` MovieSceneScriptingBoolChannel:Transform ``

Преобразует ключи времени канала по смещению, масштабу и центральной точке
@param       OffsetFrame         Величина смещения ключей
@param       Scale           Величина изменения масштаба ключей
@param       PivotFrame          Центральный кадр при изменении масштаба ключей
@param   ScriptingRange  Временной диапазон преобразуемых ключей
@param       TimeUnit                Единица измерения OffsetFrame, PivotFrame или ScriptingRange - кадры частоты отображения или тактовое разрешение.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OffsetFrame `` | `` FFrameNumber `` | — | — |
| `` Scale `` | `` double `` | — | — |
| `` PivotFrame `` | `` FFrameNumber `` | — | — |
| `` ScriptingRange `` | `` FSequencerScriptingRange `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingBoolChannel:Transform ``

## `` MovieSceneScriptingBoolKey:GetTime ``

Получает время для этого ключа от канала-владельца.
@param TimeUnit       Возвращать время в величинах частоты отображения кадров (возможно, со значением промежуточных кадров) или тактового разрешения без значений промежуточных кадров?
@return                       Возвращает время этого ключа, который объединяет номер кадра и промежуточный кадр, на котором он находится. Значение промежуточного кадра будет равно нулю, если запросить тактовое разрешение.

Результат — `` FFrameTime ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingBoolKey:GetTime ``

## `` MovieSceneScriptingBoolKey:GetValue ``

Получает значение для этого ключа от канала-владельца.
@return       Возвращает значение для этого ключа.

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingBoolKey:GetValue ``

## `` MovieSceneScriptingBoolKey:SetTime ``

Задаёт время этого опорного кадра в канале-владельце. Заменяет любой существующий опорный кадр в соответствующем кадре в этом канале.
@param NewFrameNumber В какой кадр будет перемещён опорный кадр? Единица измерения времени задаётся в TimeUnit.
@param SubFrame               К какому субкадру нужно перейти, если в качестве величины времени используется частота отображения? Ограничено диапазоном [0–1), игнорируется, если в TimeUnit установлено значение Tick Resolution ("Тактовое разрешение").
@param TimeUnit               Нужно ли интерпретировать NewFrameNumber в величинах частоты отображения кадров или тактового разрешения?

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrameNumber `` | `` FFrameNumber `` | out, reference, const | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingBoolKey:SetTime ``

## `` MovieSceneScriptingBoolKey:SetValue ``

Задаёт значение для этого ключа, отражая его в канале-владельце.
@param InNewValue     Новое значение для этого ключа.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` bool `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingBoolKey:SetValue ``

## `` MovieSceneScriptingByteChannel:AddKey ``

Добавить ключ к этому каналу. Этот параметр инициирует новый ключ и возвращает ссылку на него.
@param        InTime                  Кадр, на который должен перейти этот ключ. Учитывает TimeUnit, определяя этот параметр как частоту отображения кадров или тактовое разрешение кадров.
@param        NewValue                Значение, с которым должен быть создан этот ключ.
@param        SubFrame                Дополнительный [0–1) ограниченный промежуточный кадр, которому будет присвоен этот ключ. Игнорируется, если в TimeUnit установлено значение «Тактовое разрешение».
@param        TimeUnit                 Единица измерения InTime для частоты отображения кадров или тактового разрешения кадров.
@param        InInterpolation Метод интерполяции, который должен использовать ключ.
@return       Возвращает ключ, который был создан с заданными значениями в заданное время.

Результат — `` UMovieSceneScriptingByteKey* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTime `` | `` FFrameNumber `` | out, reference, const | — |
| `` NewValue `` | `` uint8 `` | — | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` InInterpolation `` | `` EMovieSceneKeyInterpolation `` | — | `` Auto `` |

`` /Script/SequencerScripting.MovieSceneScriptingByteChannel:AddKey ``

## `` MovieSceneScriptingByteChannel:GetDefault ``

Получить значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей. Только действительное
значение, если HasDefault() возвращает значение true.

Результат — `` uint8 ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingByteChannel:GetDefault ``

## `` MovieSceneScriptingByteChannel:GetKeys ``

Получает все ключи в этом канале.
@return       Возвращает массив UMovieSceneScriptingByteKeys, которые хранятся в этом канале.
                      Возвращает все ключи, даже если они обрезаны границами владеющей секции или находятся за пределами текущего диапазона воспроизведения последовательности.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingByteChannel:GetKeys ``

## `` MovieSceneScriptingByteChannel:GetKeysByIndex ``

Получает опорные кадры в этом канале, указанные определённым индексом.
@Indices  Индексы для получения опорных кадров
@return       Массив UMovieSceneScriptingKey, содержащийся в этом канале.
                      Возвращает все опорные точки, указанные индексами, даже вне диапазона.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneScriptingByteChannel:GetKeysByIndex ``

## `` MovieSceneScriptingByteChannel:HasDefault ``

@return Возвращает: "Для этого канала установлено значение по умолчанию?"

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingByteChannel:HasDefault ``

## `` MovieSceneScriptingByteChannel:RemoveDefault ``

Удалить значение этого канала по умолчанию, из-за которого канал не имеет никакой силы при отсутствии ключей

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/SequencerScripting.MovieSceneScriptingByteChannel:RemoveDefault ``

## `` MovieSceneScriptingByteChannel:RemoveKey ``

Удаляет указанный опорный кадр. Ничего не происходит, если опорный кадр не указан или принадлежит другому каналу.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` UMovieSceneScriptingKey* `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingByteChannel:RemoveKey ``

## `` MovieSceneScriptingByteChannel:SetDefault ``

Задать значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей.
Автоматически задаёт для bHasDefaultValue значение true.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultValue `` | `` uint8 `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingByteChannel:SetDefault ``

## `` MovieSceneScriptingByteChannel:Transform ``

Преобразует ключи времени канала по смещению, масштабу и центральной точке
@param       OffsetFrame         Величина смещения ключей
@param       Scale           Величина изменения масштаба ключей
@param       PivotFrame          Центральный кадр при изменении масштаба ключей
@param   ScriptingRange  Временной диапазон преобразуемых ключей
@param       TimeUnit                Единица измерения OffsetFrame, PivotFrame или ScriptingRange - кадры частоты отображения или тактовое разрешение.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OffsetFrame `` | `` FFrameNumber `` | — | — |
| `` Scale `` | `` double `` | — | — |
| `` PivotFrame `` | `` FFrameNumber `` | — | — |
| `` ScriptingRange `` | `` FSequencerScriptingRange `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingByteChannel:Transform ``

## `` MovieSceneScriptingByteKey:GetTime ``

Получает время для этого ключа от канала-владельца.
@param TimeUnit       Возвращать время в величинах частоты отображения кадров (возможно, со значением промежуточных кадров) или тактового разрешения без значений промежуточных кадров?
@return                       Возвращает время этого ключа, который объединяет номер кадра и промежуточный кадр, на котором он находится. Значение промежуточного кадра будет равно нулю, если запросить тактовое разрешение.

Результат — `` FFrameTime ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingByteKey:GetTime ``

## `` MovieSceneScriptingByteKey:GetValue ``

Получает значение для этого ключа от канала-владельца.
@return       Возвращает значение для этого ключа.

Результат — `` uint8 ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingByteKey:GetValue ``

## `` MovieSceneScriptingByteKey:SetTime ``

Задаёт время этого опорного кадра в канале-владельце. Заменяет любой существующий опорный кадр в соответствующем кадре в этом канале.
@param NewFrameNumber В какой кадр будет перемещён опорный кадр? Единица измерения времени задаётся в TimeUnit.
@param SubFrame               К какому субкадру нужно перейти, если в качестве величины времени используется частота отображения? Ограничено диапазоном [0–1), игнорируется, если в TimeUnit установлено значение Tick Resolution ("Тактовое разрешение").
@param TimeUnit               Нужно ли интерпретировать NewFrameNumber в величинах частоты отображения кадров или тактового разрешения?

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrameNumber `` | `` FFrameNumber `` | out, reference, const | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingByteKey:SetTime ``

## `` MovieSceneScriptingByteKey:SetValue ``

Задаёт значение для этого ключа, отражая его в канале-владельце.
@param InNewValue     Новое значение для этого ключа.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` uint8 `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingByteKey:SetValue ``

## `` MovieSceneScriptingDoubleChannel:AddKey ``

Добавить ключ к этому каналу. Этот параметр инициирует новый ключ и возвращает ссылку на него.
@param        InTime                  Кадр, на который должен перейти этот ключ. Учитывает TimeUnit, определяя этот параметр как частоту отображения кадров или тактовое разрешение кадров.
@param        NewValue                Значение, с которым должен быть создан этот ключ.
@param        SubFrame                Дополнительный [0–1) ограниченный промежуточный кадр, которому будет присвоен этот ключ. Игнорируется, если в TimeUnit установлено значение «Тактовое разрешение».
@param        TimeUnit                 Единица измерения InTime для частоты отображения кадров или тактового разрешения кадров.
@param        InInterpolation Метод интерполяции, который должен использовать ключ.
@return       Возвращает ключ, который был создан с заданными значениями в заданное время.

Результат — `` UMovieSceneScriptingDoubleKey* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTime `` | `` FFrameNumber `` | out, reference, const | — |
| `` NewValue `` | `` double `` | — | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` InInterpolation `` | `` EMovieSceneKeyInterpolation `` | — | `` Auto `` |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:AddKey ``

## `` MovieSceneScriptingDoubleChannel:ComputeEffectiveRange ``

Вычислить эффективный диапазон этого канала, например, границы для времени опорных кадров

@return Возвращает диапазон, представляющий наибольший диапазон времени, занимаемого этим каналом, в разрешении кадра последовательности

Результат — `` FSequencerScriptingRange ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:ComputeEffectiveRange ``

## `` MovieSceneScriptingDoubleChannel:EvaluateKeys ``

Получает прописанные ключи в этом канале.
@return       Массив значений двойной точности, которые хранятся в этом канале.
                      Возвращает прописанные ключи в указанном диапазоне.

Результат — `` TArray<double> ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | — | — |
| `` FrameRate `` | `` FFrameRate `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:EvaluateKeys ``

## `` MovieSceneScriptingDoubleChannel:GetDefault ``

Получить значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей. Только действительное
значение, если HasDefault() возвращает значение true.

Результат — `` double ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:GetDefault ``

## `` MovieSceneScriptingDoubleChannel:GetKeys ``

Получает все ключи в этом канале.
@return       Возвращает массив UMovieSceneScriptingDoubleKeys, которые хранятся в этом канале.
                      Возвращает все ключи, даже если они обрезаны границами владеющей секции или находятся за пределами текущего диапазона воспроизведения последовательности.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:GetKeys ``

## `` MovieSceneScriptingDoubleChannel:GetKeysByIndex ``

Получает опорные кадры в этом канале, указанные определённым индексом.
@Indices  Индексы для получения опорных кадров
@return       Массив UMovieSceneScriptingKey, содержащийся в этом канале.
                      Возвращает все опорные точки, указанные индексами, даже вне диапазона.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:GetKeysByIndex ``

## `` MovieSceneScriptingDoubleChannel:GetNumKeys ``

Возвращает количество ключей в этом канале.

Результат — `` int32 ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:GetNumKeys ``

## `` MovieSceneScriptingDoubleChannel:GetPostInfinityExtrapolation ``

@return Возвращает полученное состояние экстраполяции после окончания анимации. Подробнее см. ERichCurveExtrapolation.

Результат — `` TEnumAsByte<ERichCurveExtrapolation> ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:GetPostInfinityExtrapolation ``

## `` MovieSceneScriptingDoubleChannel:GetPreInfinityExtrapolation ``

@return Возвращает полученное состояние экстраполяции перед началом анимации. Подробнее см. ERichCurveExtrapolation.

Результат — `` TEnumAsByte<ERichCurveExtrapolation> ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:GetPreInfinityExtrapolation ``

## `` MovieSceneScriptingDoubleChannel:HasDefault ``

@return Возвращает: "Для этого канала установлено значение по умолчанию?"

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:HasDefault ``

## `` MovieSceneScriptingDoubleChannel:RemoveDefault ``

Удалить значение этого канала по умолчанию, из-за которого канал не имеет никакой силы при отсутствии ключей

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:RemoveDefault ``

## `` MovieSceneScriptingDoubleChannel:RemoveKey ``

Удаляет указанный опорный кадр. Ничего не происходит, если опорный кадр не указан или принадлежит другому каналу.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` UMovieSceneScriptingKey* `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:RemoveKey ``

## `` MovieSceneScriptingDoubleChannel:SetDefault ``

Задать значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей.
Автоматически задаёт для bHasDefaultValue значение true.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultValue `` | `` double `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:SetDefault ``

## `` MovieSceneScriptingDoubleChannel:SetPostInfinityExtrapolation ``

Задаёт состояние экстраполяции после окончания анимации. Подробнее см. ERichCurveExtrapolation.
@param InExtrapolation Новый режим экстраполяции, который должен использовать этот опорный кадр для оценки значений после этого опорного кадра.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InExtrapolation `` | `` TEnumAsByte<ERichCurveExtrapolation> `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:SetPostInfinityExtrapolation ``

## `` MovieSceneScriptingDoubleChannel:SetPreInfinityExtrapolation ``

Задаёт состояние экстраполяции перед началом анимации. Подробнее см. ERichCurveExtrapolation.
@param InExtrapolation Новый режим экстраполяции, который должен использовать этот опорный кадр для оценки значений перед этим опорным кадром.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InExtrapolation `` | `` TEnumAsByte<ERichCurveExtrapolation> `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:SetPreInfinityExtrapolation ``

## `` MovieSceneScriptingDoubleChannel:Transform ``

Преобразует ключи времени канала по смещению, масштабу и центральной точке
@param       OffsetFrame         Величина смещения ключей
@param       Scale           Величина изменения масштаба ключей
@param       PivotFrame          Центральный кадр при изменении масштаба ключей
@param   ScriptingRange  Временной диапазон преобразуемых ключей
@param       TimeUnit                Единица измерения OffsetFrame, PivotFrame или ScriptingRange - кадры частоты отображения или тактовое разрешение.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OffsetFrame `` | `` FFrameNumber `` | — | — |
| `` Scale `` | `` double `` | — | — |
| `` PivotFrame `` | `` FFrameNumber `` | — | — |
| `` ScriptingRange `` | `` FSequencerScriptingRange `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleChannel:Transform ``

## `` MovieSceneScriptingDoubleKey:GetArriveTangent ``

Если задан режим интерполяции RCIM_Cubic, то входящая касательная в этом опорном кадре
@return Значение входящей касательной. Представляет собой геометрические касательные в форме «tan(y/x)», где y — значение опорного кадра, а x — время в секундах (оба значения относятся к опорному кадру)

Результат — `` float ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:GetArriveTangent ``

## `` MovieSceneScriptingDoubleKey:GetArriveTangentWeight ``

Если задан режим веса касательных RCTWM_WeightedArrive или RCTWM_WeightedBoth, то вес входящей касательной с левой стороны.
@return Вес касательной. Представляет гипотенузу в формате «sqrt(x*x+y*y)», используя те же величины x и y, что и для касательных.

Результат — `` float ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:GetArriveTangentWeight ``

## `` MovieSceneScriptingDoubleKey:GetInterpolationMode ``

Получает режим интерполяции для этого ключа от канала-владельца.
@return       Режим интерполяции, который этот ключ использует для интерполяции между этим ключом и следующим.

Результат — `` TEnumAsByte<ERichCurveInterpMode> ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:GetInterpolationMode ``

## `` MovieSceneScriptingDoubleKey:GetLeaveTangent ``

Если задан режим интерполяции RCIM_Cubic, то исходящая касательная в этом опорном кадре
@return Значение исходящей касательной. Представляет собой геометрические касательные в форме «tan(y/x)», где y — значение опорного кадра, а x — время в секундах (оба значения относятся к опорному кадру)

Результат — `` float ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:GetLeaveTangent ``

## `` MovieSceneScriptingDoubleKey:GetLeaveTangentWeight ``

Если задан режим веса касательных RCTWM_WeightedLeave или RCTWM_WeightedBoth, то вес исходящей касательной с правой стороны.
@return Вес касательной. Представляет гипотенузу в формате «sqrt(x*x+y*y)», используя те же величины x и y, что и для касательных.

Результат — `` float ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:GetLeaveTangentWeight ``

## `` MovieSceneScriptingDoubleKey:GetTangentMode ``

Получает режим касательной для этого ключа от канала-владельца.
@return       Возвращает режим касательной, используемый этим ключом, который указывает, какие значения касательной учитываются при оценке.

Результат — `` TEnumAsByte<ERichCurveTangentMode> ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:GetTangentMode ``

## `` MovieSceneScriptingDoubleKey:GetTangentWeightMode ``

Если задан режим интерполяции RCIM_Cubic, то режим веса касательной в этом ключе
@return возвращает режим веса касательной. См. ERichCurveTangentWeightMode для подробной информации о том, что делает каждый режим.

Результат — `` TEnumAsByte<ERichCurveTangentWeightMode> ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:GetTangentWeightMode ``

## `` MovieSceneScriptingDoubleKey:GetTime ``

Получает время для этого ключа от канала-владельца.
@param TimeUnit       Возвращать время в величинах частоты отображения кадров (возможно, со значением промежуточных кадров) или тактового разрешения без значений промежуточных кадров?
@return                       Возвращает время этого ключа, который объединяет номер кадра и промежуточный кадр, на котором он находится. Значение промежуточного кадра будет равно нулю, если запросить тактовое разрешение.

Результат — `` FFrameTime ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:GetTime ``

## `` MovieSceneScriptingDoubleKey:GetValue ``

Получает значение для этого ключа от канала-владельца.
@return       Возвращает двойное значение этого ключа.

Результат — `` double ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:GetValue ``

## `` MovieSceneScriptingDoubleKey:SetArriveTangent ``

Если задан режим интерполяции RCIM_Cubic, то входящая касательная в этом опорном кадре.
@param InNewValue     Представляет собой геометрические касательные в форме «tan(y/x)», где y — значение опорного кадра, а x — время в секундах (оба значения относятся к опорному кадру)

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:SetArriveTangent ``

## `` MovieSceneScriptingDoubleKey:SetArriveTangentWeight ``

Если задан режим веса касательных RCTWM_WeightedArrive или RCTWM_WeightedBoth, то вес входящей касательной с левой стороны.
@param InNewValue     Указывает вес новой входящей касательной. Представляет гипотенузу в формате «sqrt(x*x+y*y)», используя те же величины x и y, что и для касательных.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:SetArriveTangentWeight ``

## `` MovieSceneScriptingDoubleKey:SetInterpolationMode ``

Задаёт режим интерполяции для этого опорного кадра, отражая это в канале-владельце.
@param InNewValue     Режим интерполяции, который этот опорный кадр должен использовать для интерполяции между этим опорным кадром и следующим.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` TEnumAsByte<ERichCurveInterpMode> `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:SetInterpolationMode ``

## `` MovieSceneScriptingDoubleKey:SetLeaveTangent ``

Если задан режим интерполяции RCIM_Cubic, то исходящая касательная в этом опорном кадре.
@param InNewValue     Представляет собой геометрические касательные в форме «tan(y/x)», где y — значение опорного кадра, а x — время в секундах (оба значения относятся к опорному кадру)

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:SetLeaveTangent ``

## `` MovieSceneScriptingDoubleKey:SetLeaveTangentWeight ``

Если задан режим веса касательных RCTWM_WeightedLeave или RCTWM_WeightedBoth, то вес исходящей касательной с правой стороны.
@param InNewValue     Указывает вес новой исходящей касательной. Представляет гипотенузу в формате «sqrt(x*x+y*y)», используя те же величины x и y, что и для касательных.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:SetLeaveTangentWeight ``

## `` MovieSceneScriptingDoubleKey:SetTangentMode ``

Задаёт режим касательной для этого ключа, отражая это в канале-владельце.
@param InNewValue     Режим касательной, используемый этим ключом, который указывает, какие значения касательной учитываются при оценке. См. ERichCurveTangentMode для подробной информации.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` TEnumAsByte<ERichCurveTangentMode> `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:SetTangentMode ``

## `` MovieSceneScriptingDoubleKey:SetTangentWeightMode ``

Если задан режим интерполяции RCIM_Cubic, режим веса касательной в этом ключе.
@param InNewValue     Указывает, какие значения веса касательной следует учитывать при оценке ключа.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` TEnumAsByte<ERichCurveTangentWeightMode> `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:SetTangentWeightMode ``

## `` MovieSceneScriptingDoubleKey:SetTime ``

Задаёт время этого опорного кадра в канале-владельце. Заменяет любой существующий опорный кадр в соответствующем кадре в этом канале.
@param NewFrameNumber В какой кадр будет перемещён опорный кадр? Единица измерения времени задаётся в TimeUnit.
@param SubFrame               К какому субкадру нужно перейти, если в качестве величины времени используется частота отображения? Ограничено диапазоном [0–1), игнорируется, если в TimeUnit установлено значение Tick Resolution ("Тактовое разрешение").
@param TimeUnit               Нужно ли интерпретировать NewFrameNumber в величинах частоты отображения кадров или тактового разрешения?

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrameNumber `` | `` FFrameNumber `` | out, reference, const | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:SetTime ``

## `` MovieSceneScriptingDoubleKey:SetValue ``

Задаёт значение для этого ключа, отражая его в канале-владельце.
@param InNewValue     Двойное значение для этого ключа.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` double `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingDoubleKey:SetValue ``

## `` MovieSceneScriptingEventChannel:AddKey ``

Добавить ключ к этому каналу. Этот параметр инициирует новый ключ и возвращает ссылку на него.
@param        InTime                  Кадр, на который должен перейти этот ключ. Учитывает TimeUnit, определяя этот параметр как частоту отображения кадров или тактовое разрешение кадров.
@param        NewValue                Значение, с которым должен быть создан этот ключ.
@param        SubFrame                Дополнительный [0–1) ограниченный промежуточный кадр, которому будет присвоен этот ключ. Игнорируется, если в TimeUnit установлено значение «Тактовое разрешение».
@param        TimeUnit                 Единица измерения InTime для частоты отображения кадров или тактового разрешения кадров.
@return       Возвращает ключ, который был создан с заданными значениями в заданное время.

Результат — `` UMovieSceneScriptingEventKey* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTime `` | `` FFrameNumber `` | out, reference, const | — |
| `` NewValue `` | `` FMovieSceneEvent `` | — | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingEventChannel:AddKey ``

## `` MovieSceneScriptingEventChannel:GetKeys ``

Получает все ключи в этом канале.
@return       Возвращает массив UMovieSceneScriptingEventKeys, которые хранятся в этом канале.
                      Возвращает все ключи, даже если они обрезаны границами владеющей секции или находятся за пределами текущего диапазона воспроизведения последовательности.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingEventChannel:GetKeys ``

## `` MovieSceneScriptingEventChannel:GetKeysByIndex ``

Получает опорные кадры в этом канале, указанные определённым индексом.
@Indices  Индексы для получения опорных кадров
@return       Массив UMovieSceneScriptingKey, содержащийся в этом канале.
                      Возвращает все опорные точки, указанные индексами, даже вне диапазона.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneScriptingEventChannel:GetKeysByIndex ``

## `` MovieSceneScriptingEventChannel:RemoveKey ``

Удаляет указанный опорный кадр. Ничего не происходит, если опорный кадр не указан или принадлежит другому каналу.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` UMovieSceneScriptingKey* `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingEventChannel:RemoveKey ``

## `` MovieSceneScriptingEventChannel:Transform ``

Преобразует ключи времени канала по смещению, масштабу и центральной точке
@param       OffsetFrame         Величина смещения ключей
@param       Scale           Величина изменения масштаба ключей
@param       PivotFrame          Центральный кадр при изменении масштаба ключей
@param   ScriptingRange  Временной диапазон преобразуемых ключей
@param       TimeUnit                Единица измерения OffsetFrame, PivotFrame или ScriptingRange - кадры частоты отображения или тактовое разрешение.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OffsetFrame `` | `` FFrameNumber `` | — | — |
| `` Scale `` | `` double `` | — | — |
| `` PivotFrame `` | `` FFrameNumber `` | — | — |
| `` ScriptingRange `` | `` FSequencerScriptingRange `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingEventChannel:Transform ``

## `` MovieSceneScriptingEventKey:GetTime ``

Получает время для этого ключа от канала-владельца.
@param TimeUnit       Возвращать время в величинах частоты отображения кадров (возможно, со значением промежуточных кадров) или тактового разрешения без значений промежуточных кадров?
@return                       Возвращает время этого ключа, который объединяет номер кадра и промежуточный кадр, на котором он находится. Значение промежуточного кадра будет равно нулю, если запросить тактовое разрешение.

Результат — `` FFrameTime ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingEventKey:GetTime ``

## `` MovieSceneScriptingEventKey:GetValue ``

Получает значение для этого ключа от канала-владельца.
@return       Возвращает полезные данные события для этого ключа, которые включают название и дату события.

Результат — `` FMovieSceneEvent ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingEventKey:GetValue ``

## `` MovieSceneScriptingEventKey:SetTime ``

Задаёт время этого опорного кадра в канале-владельце. Заменяет любой существующий опорный кадр в соответствующем кадре в этом канале.
@param NewFrameNumber В какой кадр будет перемещён опорный кадр? Единица измерения времени задаётся в TimeUnit.
@param SubFrame               К какому субкадру нужно перейти, если в качестве величины времени используется частота отображения? Ограничено диапазоном [0–1), игнорируется, если в TimeUnit установлено значение Tick Resolution ("Тактовое разрешение").
@param TimeUnit               Нужно ли интерпретировать NewFrameNumber в величинах частоты отображения кадров или тактового разрешения?

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrameNumber `` | `` FFrameNumber `` | out, reference, const | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingEventKey:SetTime ``

## `` MovieSceneScriptingEventKey:SetValue ``

Задаёт значение для этого ключа, отражая его в канале-владельце.
@param InNewValue     Новые полезные данные события для этого ключа.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` FMovieSceneEvent `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneScriptingEventKey:SetValue ``

## `` MovieSceneScriptingFloatChannel:AddKey ``

Добавить ключ к этому каналу. Этот параметр инициирует новый ключ и возвращает ссылку на него.
@param        InTime                  Кадр, на который должен перейти этот ключ. Учитывает TimeUnit, определяя этот параметр как частоту отображения кадров или тактовое разрешение кадров.
@param        NewValue                Значение, с которым должен быть создан этот ключ.
@param        SubFrame                Дополнительный [0–1) ограниченный промежуточный кадр, которому будет присвоен этот ключ. Игнорируется, если в TimeUnit установлено значение «Тактовое разрешение».
@param        TimeUnit                 Единица измерения InTime для частоты отображения кадров или тактового разрешения кадров.
@param        InInterpolation Метод интерполяции, который должен использовать ключ.
@return       Возвращает ключ, который был создан с заданными значениями в заданное время.

Результат — `` UMovieSceneScriptingFloatKey* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTime `` | `` FFrameNumber `` | out, reference, const | — |
| `` NewValue `` | `` float `` | — | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |
| `` InInterpolation `` | `` EMovieSceneKeyInterpolation `` | — | `` Auto `` |

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:AddKey ``

## `` MovieSceneScriptingFloatChannel:ComputeEffectiveRange ``

Вычислить эффективный диапазон этого канала, например, границы для времени опорных кадров

@return Возвращает диапазон, представляющий наибольший диапазон времени, занимаемого этим каналом, в разрешении кадра последовательности

Результат — `` FSequencerScriptingRange ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:ComputeEffectiveRange ``

## `` MovieSceneScriptingFloatChannel:EvaluateKeys ``

Получает прописанные ключи в этом канале.
@return       Массив значений с плавающей запятой, которые хранятся в этом канале.
                      Возвращает прописанные ключи в указанном диапазоне.

Результат — `` TArray<float> ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | — | — |
| `` FrameRate `` | `` FFrameRate `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:EvaluateKeys ``

## `` MovieSceneScriptingFloatChannel:GetDefault ``

Получить значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей. Только действительное
значение, если HasDefault() возвращает значение true.

Результат — `` float ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:GetDefault ``

## `` MovieSceneScriptingFloatChannel:GetKeys ``

Получает все ключи в этом канале.
@return       Возвращает массив UMovieSceneScriptingFloatKeys, которые хранятся в этом канале.
                      Возвращает все ключи, даже если они обрезаны границами владеющей секции или находятся за пределами текущего диапазона воспроизведения последовательности.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:GetKeys ``

## `` MovieSceneScriptingFloatChannel:GetKeysByIndex ``

Получает опорные кадры в этом канале, указанные определённым индексом.
@Indices  Индексы для получения опорных кадров
@return       Массив UMovieSceneScriptingKey, содержащийся в этом канале.
                      Возвращает все опорные точки, указанные индексами, даже вне диапазона.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:GetKeysByIndex ``

## `` MovieSceneScriptingFloatChannel:GetNumKeys ``

Возвращает количество ключей в этом канале.

Результат — `` int32 ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:GetNumKeys ``

## `` MovieSceneScriptingFloatChannel:GetPostInfinityExtrapolation ``

@return Возвращает полученное состояние экстраполяции после окончания анимации. Подробнее см. ERichCurveExtrapolation.

Результат — `` TEnumAsByte<ERichCurveExtrapolation> ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:GetPostInfinityExtrapolation ``

## `` MovieSceneScriptingFloatChannel:GetPreInfinityExtrapolation ``

@return Возвращает полученное состояние экстраполяции перед началом анимации. Подробнее см. ERichCurveExtrapolation.

Результат — `` TEnumAsByte<ERichCurveExtrapolation> ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:GetPreInfinityExtrapolation ``

## `` MovieSceneScriptingFloatChannel:HasDefault ``

@return Возвращает: "Для этого канала установлено значение по умолчанию?"

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:HasDefault ``

## `` MovieSceneScriptingFloatChannel:RemoveDefault ``

Удалить значение этого канала по умолчанию, из-за которого канал не имеет никакой силы при отсутствии ключей

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:RemoveDefault ``

## `` MovieSceneScriptingFloatChannel:RemoveKey ``

Удаляет указанный опорный кадр. Ничего не происходит, если опорный кадр не указан или принадлежит другому каналу.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` UMovieSceneScriptingKey* `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:RemoveKey ``

## `` MovieSceneScriptingFloatChannel:SetDefault ``

Задать значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей.
Автоматически задаёт для bHasDefaultValue значение true.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultValue `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:SetDefault ``

## `` MovieSceneScriptingFloatChannel:SetPostInfinityExtrapolation ``

Задаёт состояние экстраполяции после окончания анимации. Подробнее см. ERichCurveExtrapolation.
@param InExtrapolation Новый режим экстраполяции, который должен использовать этот опорный кадр для оценки значений после этого опорного кадра.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InExtrapolation `` | `` TEnumAsByte<ERichCurveExtrapolation> `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:SetPostInfinityExtrapolation ``

## `` MovieSceneScriptingFloatChannel:SetPreInfinityExtrapolation ``

Задаёт состояние экстраполяции перед началом анимации. Подробнее см. ERichCurveExtrapolation.
@param InExtrapolation Новый режим экстраполяции, который должен использовать этот опорный кадр для оценки значений перед этим опорным кадром.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InExtrapolation `` | `` TEnumAsByte<ERichCurveExtrapolation> `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:SetPreInfinityExtrapolation ``

## `` MovieSceneScriptingFloatChannel:Transform ``

Преобразует ключи времени канала по смещению, масштабу и центральной точке
@param       OffsetFrame         Величина смещения ключей
@param       Scale           Величина изменения масштаба ключей
@param       PivotFrame          Центральный кадр при изменении масштаба ключей
@param   ScriptingRange  Временной диапазон преобразуемых ключей
@param       TimeUnit                Единица измерения OffsetFrame, PivotFrame или ScriptingRange - кадры частоты отображения или тактовое разрешение.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OffsetFrame `` | `` FFrameNumber `` | — | — |
| `` Scale `` | `` double `` | — | — |
| `` PivotFrame `` | `` FFrameNumber `` | — | — |
| `` ScriptingRange `` | `` FSequencerScriptingRange `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingFloatChannel:Transform ``

## `` MovieSceneScriptingFloatKey:GetArriveTangent ``

Если задан режим интерполяции RCIM_Cubic, то входящая касательная в этом опорном кадре
@return Значение входящей касательной. Представляет собой геометрические касательные в форме «tan(y/x)», где y — значение опорного кадра, а x — время в секундах (оба значения относятся к опорному кадру)

Результат — `` float ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:GetArriveTangent ``

## `` MovieSceneScriptingFloatKey:GetArriveTangentWeight ``

Если задан режим веса касательных RCTWM_WeightedArrive или RCTWM_WeightedBoth, то вес входящей касательной с левой стороны.
@return Вес касательной. Представляет гипотенузу в формате «sqrt(x*x+y*y)», используя те же величины x и y, что и для касательных.

Результат — `` float ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:GetArriveTangentWeight ``

## `` MovieSceneScriptingFloatKey:GetInterpolationMode ``

Получает режим интерполяции для этого ключа от канала-владельца.
@return       Режим интерполяции, который этот ключ использует для интерполяции между этим ключом и следующим.

Результат — `` TEnumAsByte<ERichCurveInterpMode> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:GetInterpolationMode ``

## `` MovieSceneScriptingFloatKey:GetLeaveTangent ``

Если задан режим интерполяции RCIM_Cubic, то исходящая касательная в этом опорном кадре
@return Значение исходящей касательной. Представляет собой геометрические касательные в форме «tan(y/x)», где y — значение опорного кадра, а x — время в секундах (оба значения относятся к опорному кадру)

Результат — `` float ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:GetLeaveTangent ``

## `` MovieSceneScriptingFloatKey:GetLeaveTangentWeight ``

Если задан режим веса касательных RCTWM_WeightedLeave или RCTWM_WeightedBoth, то вес исходящей касательной с правой стороны.
@return Вес касательной. Представляет гипотенузу в формате «sqrt(x*x+y*y)», используя те же величины x и y, что и для касательных.

Результат — `` float ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:GetLeaveTangentWeight ``

## `` MovieSceneScriptingFloatKey:GetTangentMode ``

Получает режим касательной для этого ключа от канала-владельца.
@return       Возвращает режим касательной, используемый этим ключом, который указывает, какие значения касательной учитываются при оценке.

Результат — `` TEnumAsByte<ERichCurveTangentMode> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:GetTangentMode ``

## `` MovieSceneScriptingFloatKey:GetTangentWeightMode ``

Если задан режим интерполяции RCIM_Cubic, то режим веса касательной в этом ключе
@return возвращает режим веса касательной. См. ERichCurveTangentWeightMode для подробной информации о том, что делает каждый режим.

Результат — `` TEnumAsByte<ERichCurveTangentWeightMode> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:GetTangentWeightMode ``

## `` MovieSceneScriptingFloatKey:GetTime ``

Получает время для этого ключа от канала-владельца.
@param TimeUnit       Возвращать время в величинах частоты отображения кадров (возможно, со значением промежуточных кадров) или тактового разрешения без значений промежуточных кадров?
@return                       Возвращает время этого ключа, который объединяет номер кадра и промежуточный кадр, на котором он находится. Значение промежуточного кадра будет равно нулю, если запросить тактовое разрешение.

Результат — `` FFrameTime ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:GetTime ``

## `` MovieSceneScriptingFloatKey:GetValue ``

Получает значение для этого ключа от канала-владельца.
@return       Возвращает значение с плавающей запятой для этого ключа.

Результат — `` float ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:GetValue ``

## `` MovieSceneScriptingFloatKey:SetArriveTangent ``

Если задан режим интерполяции RCIM_Cubic, то входящая касательная в этом опорном кадре.
@param InNewValue     Представляет собой геометрические касательные в форме «tan(y/x)», где y — значение опорного кадра, а x — время в секундах (оба значения относятся к опорному кадру)

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:SetArriveTangent ``

## `` MovieSceneScriptingFloatKey:SetArriveTangentWeight ``

Если задан режим веса касательных RCTWM_WeightedArrive или RCTWM_WeightedBoth, то вес входящей касательной с левой стороны.
@param InNewValue     Указывает вес новой входящей касательной. Представляет гипотенузу в формате «sqrt(x*x+y*y)», используя те же величины x и y, что и для касательных.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:SetArriveTangentWeight ``

## `` MovieSceneScriptingFloatKey:SetInterpolationMode ``

Задаёт режим интерполяции для этого опорного кадра, отражая это в канале-владельце.
@param InNewValue     Режим интерполяции, который этот опорный кадр должен использовать для интерполяции между этим опорным кадром и следующим.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` TEnumAsByte<ERichCurveInterpMode> `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:SetInterpolationMode ``

## `` MovieSceneScriptingFloatKey:SetLeaveTangent ``

Если задан режим интерполяции RCIM_Cubic, то исходящая касательная в этом опорном кадре.
@param InNewValue     Представляет собой геометрические касательные в форме «tan(y/x)», где y — значение опорного кадра, а x — время в секундах (оба значения относятся к опорному кадру)

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:SetLeaveTangent ``

## `` MovieSceneScriptingFloatKey:SetLeaveTangentWeight ``

Если задан режим веса касательных RCTWM_WeightedLeave или RCTWM_WeightedBoth, то вес исходящей касательной с правой стороны.
@param InNewValue     Указывает вес новой исходящей касательной. Представляет гипотенузу в формате «sqrt(x*x+y*y)», используя те же величины x и y, что и для касательных.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:SetLeaveTangentWeight ``

## `` MovieSceneScriptingFloatKey:SetTangentMode ``

Задаёт режим касательной для этого ключа, отражая это в канале-владельце.
@param InNewValue     Режим касательной, используемый этим ключом, который указывает, какие значения касательной учитываются при оценке. См. ERichCurveTangentMode для подробной информации.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` TEnumAsByte<ERichCurveTangentMode> `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:SetTangentMode ``

## `` MovieSceneScriptingFloatKey:SetTangentWeightMode ``

Если задан режим интерполяции RCIM_Cubic, режим веса касательной в этом ключе.
@param InNewValue     Указывает, какие значения веса касательной следует учитывать при оценке ключа.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` TEnumAsByte<ERichCurveTangentWeightMode> `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:SetTangentWeightMode ``

## `` MovieSceneScriptingFloatKey:SetTime ``

Задаёт время этого опорного кадра в канале-владельце. Заменяет любой существующий опорный кадр в соответствующем кадре в этом канале.
@param NewFrameNumber В какой кадр будет перемещён опорный кадр? Единица измерения времени задаётся в TimeUnit.
@param SubFrame               К какому субкадру нужно перейти, если в качестве величины времени используется частота отображения? Ограничено диапазоном [0–1), игнорируется, если в TimeUnit установлено значение Tick Resolution ("Тактовое разрешение").
@param TimeUnit               Нужно ли интерпретировать NewFrameNumber в величинах частоты отображения кадров или тактового разрешения?

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrameNumber `` | `` FFrameNumber `` | out, reference, const | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:SetTime ``

## `` MovieSceneScriptingFloatKey:SetValue ``

Задаёт значение для этого ключа, отражая его в канале-владельце.
@param InNewValue     Новое значение с плавающей запятой для этого ключа.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingFloatKey:SetValue ``

## `` MovieSceneScriptingIntegerChannel:AddKey ``

Добавить ключ к этому каналу. Этот параметр инициирует новый ключ и возвращает ссылку на него.
@param        InTime                  Кадр, на который должен перейти этот ключ. Учитывает TimeUnit, определяя этот параметр как частоту отображения кадров или тактовое разрешение кадров.
@param        NewValue                Значение, с которым должен быть создан этот ключ.
@param        SubFrame                Дополнительный [0–1) ограниченный промежуточный кадр, которому будет присвоен этот ключ. Игнорируется, если в TimeUnit установлено значение «Тактовое разрешение».
@param        TimeUnit                 Единица измерения InTime для частоты отображения кадров или тактового разрешения кадров.
@return       Возвращает ключ, который был создан с заданными значениями в заданное время.

Результат — `` UMovieSceneScriptingIntegerKey* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTime `` | `` FFrameNumber `` | out, reference, const | — |
| `` NewValue `` | `` int32 `` | — | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingIntegerChannel:AddKey ``

## `` MovieSceneScriptingIntegerChannel:EvaluateKeys ``

Получает прописанные ключи в этом канале.
@return       Возвращает массив значений, которые хранятся в этом канале.
                      Возвращает прописанные ключи в указанном диапазоне.

Результат — `` TArray<int32> ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | — | — |
| `` FrameRate `` | `` FFrameRate `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingIntegerChannel:EvaluateKeys ``

## `` MovieSceneScriptingIntegerChannel:GetDefault ``

Получить значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей. Только действительное
значение, если HasDefault() возвращает значение true.

Результат — `` int32 ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingIntegerChannel:GetDefault ``

## `` MovieSceneScriptingIntegerChannel:GetInterpolateLinearKeys ``

Получает информацию о расчёте этим каналом линейных опорных кадров с интерполяцией.

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingIntegerChannel:GetInterpolateLinearKeys ``

## `` MovieSceneScriptingIntegerChannel:GetKeys ``

Получает все ключи в этом канале.
@return       Массив UMovieSceneScriptingIntegerKeys, которые хранятся в этом канале.
                      Возвращает все ключи, даже если они обрезаны границами владеющей секции или находятся за пределами текущего диапазона воспроизведения последовательности.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingIntegerChannel:GetKeys ``

## `` MovieSceneScriptingIntegerChannel:GetKeysByIndex ``

Получает опорные кадры в этом канале, указанные определённым индексом.
@Indices  Индексы для получения опорных кадров
@return       Массив UMovieSceneScriptingKey, содержащийся в этом канале.
                      Возвращает все опорные точки, указанные индексами, даже вне диапазона.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneScriptingIntegerChannel:GetKeysByIndex ``

## `` MovieSceneScriptingIntegerChannel:GetNumKeys ``

Возвращает количество ключей в этом канале.

Результат — `` int32 ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingIntegerChannel:GetNumKeys ``

## `` MovieSceneScriptingIntegerChannel:HasDefault ``

@return Возвращает: "Для этого канала установлено значение по умолчанию?"

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingIntegerChannel:HasDefault ``

## `` MovieSceneScriptingIntegerChannel:RemoveDefault ``

Удалить значение этого канала по умолчанию, из-за которого канал не имеет никакой силы при отсутствии ключей

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/SequencerScripting.MovieSceneScriptingIntegerChannel:RemoveDefault ``

## `` MovieSceneScriptingIntegerChannel:RemoveKey ``

Удаляет указанный опорный кадр. Ничего не происходит, если опорный кадр не указан или принадлежит другому каналу.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` UMovieSceneScriptingKey* `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingIntegerChannel:RemoveKey ``

## `` MovieSceneScriptingIntegerChannel:SetDefault ``

Задать значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей.
Автоматически задаёт для bHasDefaultValue значение true.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultValue `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingIntegerChannel:SetDefault ``

## `` MovieSceneScriptingIntegerChannel:SetInterpolateLinearKeys ``

Установить этот канал для расчёта линейной интерполяции опорных кадров.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` bInInterpolateLinearKeys `` | `` bool `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingIntegerChannel:SetInterpolateLinearKeys ``

## `` MovieSceneScriptingIntegerChannel:Transform ``

Преобразует ключи времени канала по смещению, масштабу и центральной точке
@param       OffsetFrame         Величина смещения ключей
@param       Scale           Величина изменения масштаба ключей
@param       PivotFrame          Центральный кадр при изменении масштаба ключей
@param   ScriptingRange  Временной диапазон преобразуемых ключей
@param       TimeUnit                Единица измерения OffsetFrame, PivotFrame или ScriptingRange - кадры частоты отображения или тактовое разрешение.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OffsetFrame `` | `` FFrameNumber `` | — | — |
| `` Scale `` | `` double `` | — | — |
| `` PivotFrame `` | `` FFrameNumber `` | — | — |
| `` ScriptingRange `` | `` FSequencerScriptingRange `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingIntegerChannel:Transform ``

## `` MovieSceneScriptingIntegerKey:GetTime ``

Получает время для этого ключа от канала-владельца.
@param TimeUnit       Возвращать время в величинах частоты отображения кадров (возможно, со значением промежуточных кадров) или тактового разрешения без значений промежуточных кадров?
@return                       Возвращает время этого ключа, который объединяет номер кадра и промежуточный кадр, на котором он находится. Значение промежуточного кадра будет равно нулю, если запросить тактовое разрешение.

Результат — `` FFrameTime ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingIntegerKey:GetTime ``

## `` MovieSceneScriptingIntegerKey:GetValue ``

Получает значение для этого ключа от канала-владельца.
@return       Возвращает значение для этого ключа.

Результат — `` int32 ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingIntegerKey:GetValue ``

## `` MovieSceneScriptingIntegerKey:SetTime ``

Задаёт время этого опорного кадра в канале-владельце. Заменяет любой существующий опорный кадр в соответствующем кадре в этом канале.
@param NewFrameNumber В какой кадр будет перемещён опорный кадр? Единица измерения времени задаётся в TimeUnit.
@param SubFrame               К какому субкадру нужно перейти, если в качестве величины времени используется частота отображения? Ограничено диапазоном [0–1), игнорируется, если в TimeUnit установлено значение Tick Resolution ("Тактовое разрешение").
@param TimeUnit               Нужно ли интерпретировать NewFrameNumber в величинах частоты отображения кадров или тактового разрешения?

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrameNumber `` | `` FFrameNumber `` | out, reference, const | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingIntegerKey:SetTime ``

## `` MovieSceneScriptingIntegerKey:SetValue ``

Задаёт значение для этого ключа, отражая его в канале-владельце.
@param InNewValue     Новое значение для этого ключа.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingIntegerKey:SetValue ``

## `` MovieSceneScriptingObjectPathChannel:AddKey ``

Добавить ключ к этому каналу. Этот параметр инициирует новый ключ и возвращает ссылку на него.
@param       InTime                  Кадр, на который должен перейти этот ключ. Учитывает TimeUnit, определяя этот параметр как частоту отображения кадров или тактовое разрешение кадров.
@param        NewValue                Значение, с которым должен быть создан этот ключ.
@param        SubFrame                Дополнительный [0-1) ограниченный промежуточный кадр, которому будет присвоен этот ключ. Игнорируется, если в TimeUnit установлено значение «Тактовое разрешение».
@param        TimeUnit                 Единица измерения InTime для частоты отображения кадров или тактового разрешения кадров.
@return       Возвращает ключ, который был создан с заданными значениями в заданное время.

Результат — `` UMovieSceneScriptingObjectPathKey* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTime `` | `` FFrameNumber `` | const | — |
| `` NewValue `` | `` UObject* `` | — | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingObjectPathChannel:AddKey ``

## `` MovieSceneScriptingObjectPathChannel:GetDefault ``

Получить значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей. Только действительное
значение, если HasDefault() возвращает значение true.

Результат — `` UObject* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingObjectPathChannel:GetDefault ``

## `` MovieSceneScriptingObjectPathChannel:GetKeys ``

Получает все ключи в этом канале.
@return       Возвращает массив UMovieSceneScriptingObjectPathKey, который хранится в этом канале.
                     Возвращает все ключи, даже если они обрезаны границами владеющей секции или находятся за пределами текущего диапазона воспроизведения последовательности.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingObjectPathChannel:GetKeys ``

## `` MovieSceneScriptingObjectPathChannel:GetKeysByIndex ``

Получает опорные кадры в этом канале, указанные определённым индексом.
@Indices  Индексы для получения опорных кадров
@return       Массив UMovieSceneScriptingKey, содержащийся в этом канале.
                      Возвращает все опорные точки, указанные индексами, даже вне диапазона.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneScriptingObjectPathChannel:GetKeysByIndex ``

## `` MovieSceneScriptingObjectPathChannel:HasDefault ``

@return Возвращает: "Для этого канала установлено значение по умолчанию?"

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingObjectPathChannel:HasDefault ``

## `` MovieSceneScriptingObjectPathChannel:RemoveDefault ``

Удалить значение этого канала по умолчанию, из-за которого канал не имеет никакой силы при отсутствии ключей

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/SequencerScripting.MovieSceneScriptingObjectPathChannel:RemoveDefault ``

## `` MovieSceneScriptingObjectPathChannel:RemoveKey ``

Удаляет указанный опорный кадр. Ничего не происходит, если опорный кадр не указан или принадлежит другому каналу.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` UMovieSceneScriptingKey* `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingObjectPathChannel:RemoveKey ``

## `` MovieSceneScriptingObjectPathChannel:SetDefault ``

Задать значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей.
Автоматически задаёт для bHasDefaultValue значение true.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultValue `` | `` UObject* `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingObjectPathChannel:SetDefault ``

## `` MovieSceneScriptingObjectPathChannel:Transform ``

Преобразует ключи времени канала по смещению, масштабу и центральной точке
@param       OffsetFrame         Величина смещения ключей
@param       Scale           Величина изменения масштаба ключей
@param       PivotFrame          Центральный кадр при изменении масштаба ключей
@param   ScriptingRange  Временной диапазон преобразуемых ключей
@param       TimeUnit                Единица измерения OffsetFrame, PivotFrame или ScriptingRange - кадры частоты отображения или тактовое разрешение.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OffsetFrame `` | `` FFrameNumber `` | — | — |
| `` Scale `` | `` double `` | — | — |
| `` PivotFrame `` | `` FFrameNumber `` | — | — |
| `` ScriptingRange `` | `` FSequencerScriptingRange `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingObjectPathChannel:Transform ``

## `` MovieSceneScriptingObjectPathKey:GetTime ``

Получает время для этого ключа от канала-владельца.
@param TimeUnit               Определяет необходимость возвращать время в величинах частоты отображения кадров (возможно, со значением промежуточных кадров) или в величинах тактового разрешения без значений промежуточных кадров.
@return                       Возвращает время этого ключа, который объединяет номер кадра и промежуточный кадр, на котором он находится. Значение промежуточного кадра будет равно нулю, если запросить тактовое разрешение.

Результат — `` FFrameTime ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingObjectPathKey:GetTime ``

## `` MovieSceneScriptingObjectPathKey:GetValue ``

Получает значение для этого ключа от канала-владельца.
@return       Возвращает объект для этого ключа.

Результат — `` UObject* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingObjectPathKey:GetValue ``

## `` MovieSceneScriptingObjectPathKey:SetTime ``

Задаёт время этого опорного кадра в канале-владельце. Заменяет любой существующий опорный кадр в соответствующем кадре в этом канале.
@param NewFrameNumber        В какой кадр будет перемещён этот опорный кадр? Единица измерения времени задаётся в TimeUnit.
@param SubFrame               К какому субкадру нужно перейти, если в качестве величины времени используется частота отображения? Ограничено диапазоном [0–1), игнорируется, если в TimeUnit установлено значение Tick Resolution ("Тактовое разрешение").
@param TimeUnit               Нужно ли интерпретировать NewFrameNumber в величинах частоты отображения кадров или тактового разрешения?

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrameNumber `` | `` FFrameNumber `` | out, reference, const | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingObjectPathKey:SetTime ``

## `` MovieSceneScriptingObjectPathKey:SetValue ``

Задаёт значение для этого ключа, отражая его в канале-владельце.
@param InNewValue     Новый объект для этого ключа.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` UObject* `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingObjectPathKey:SetValue ``

## `` MovieSceneScriptingParticleChannel:AddKey ``

Добавить ключ к этому каналу. Этот параметр инициирует новый ключ и возвращает ссылку на него.
@param        InTime                  Кадр, на который должен перейти этот ключ. Учитывает TimeUnit, определяя этот параметр как частоту отображения кадров или тактовое разрешение кадров.
@param        NewValue                Значение, с которым должен быть создан этот ключ.
@param        SubFrame                Необязательный [0–1) ограниченный промежуточный кадр, которому будет присвоен этот ключ. Игнорируется, если в TimeUnit установлено значение «Тактовое разрешение».
@param        TimeUnit                 Единица измерения InTime для частоты отображения кадров или тактового разрешения кадров.
@return       Возвращает ключ, который был создан с заданными значениями в заданное время.

Результат — `` UMovieSceneScriptingParticleKey* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTime `` | `` FFrameNumber `` | out, reference, const | — |
| `` NewParticleValue `` | `` EParticleKey `` | — | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingParticleChannel:AddKey ``

## `` MovieSceneScriptingParticleChannel:ComputeEffectiveRange ``

Вычислить эффективный диапазон этого канала, например, границы для времени опорных кадров

@return Возвращает диапазон, представляющий наибольший диапазон времени этого канала в разрешении кадра последовательности

Результат — `` FSequencerScriptingRange ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingParticleChannel:ComputeEffectiveRange ``

## `` MovieSceneScriptingParticleChannel:EvaluateKeys ``

Получает прописанные ключи в этом канале.
@return       Возвращает массив значений, которые хранятся в этом канале.
                      Возвращает прописанные ключи в указанном диапазоне.

Результат — `` TArray<EParticleKey> ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | — | — |
| `` FrameRate `` | `` FFrameRate `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingParticleChannel:EvaluateKeys ``

## `` MovieSceneScriptingParticleChannel:GetDefault ``

Получить значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей. Только действительное
значение, если HasDefault() возвращает значение true.

Результат — `` EParticleKey ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingParticleChannel:GetDefault ``

## `` MovieSceneScriptingParticleChannel:GetKeys ``

Получает все ключи в этом канале.
@return       Возвращает массив UMovieSceneScriptingParticleKey, которые хранятся в этом канале.
                      Возвращает все ключи, даже если они обрезаны границами владеющего фрагмента или находятся за пределами текущего диапазона воспроизведения последовательности.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingParticleChannel:GetKeys ``

## `` MovieSceneScriptingParticleChannel:GetKeysByIndex ``

Получает опорные кадры в этом канале, указанные определённым индексом.
@Indices  Индексы для получения опорных кадров
@return       Массив UMovieSceneScriptingKey, содержащийся в этом канале.
                      Возвращает все опорные точки, указанные индексами, даже вне диапазона.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneScriptingParticleChannel:GetKeysByIndex ``

## `` MovieSceneScriptingParticleChannel:GetNumKeys ``

Возвращает количество ключей в этом канале.

Результат — `` int32 ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingParticleChannel:GetNumKeys ``

## `` MovieSceneScriptingParticleChannel:HasDefault ``

@return Возвращает: "Для этого канала установлено значение по умолчанию?"

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingParticleChannel:HasDefault ``

## `` MovieSceneScriptingParticleChannel:RemoveDefault ``

Удалить значение этого канала по умолчанию, из-за которого канал не имеет никакой силы при отсутствии ключей

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/SequencerScripting.MovieSceneScriptingParticleChannel:RemoveDefault ``

## `` MovieSceneScriptingParticleChannel:RemoveKey ``

Удаляет указанный опорный кадр. Ничего не происходит, если опорный кадр не указан или принадлежит другому каналу.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` UMovieSceneScriptingKey* `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingParticleChannel:RemoveKey ``

## `` MovieSceneScriptingParticleChannel:SetDefault ``

Задать значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей.
Автоматически задаёт для bHasDefaultValue значение true.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultValue `` | `` EParticleKey `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingParticleChannel:SetDefault ``

## `` MovieSceneScriptingParticleChannel:Transform ``

Преобразует ключи времени канала по смещению, масштабу и центральной точке
@param       OffsetFrame         Величина смещения ключей
@param       Scale           Величина изменения масштаба ключей
@param       PivotFrame          Центральный кадр при изменении масштаба ключей
@param   ScriptingRange  Временной диапазон преобразуемых ключей
@param       TimeUnit                Единица измерения OffsetFrame, PivotFrame или ScriptingRange - кадры частоты отображения или тактовое разрешение.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OffsetFrame `` | `` FFrameNumber `` | — | — |
| `` Scale `` | `` double `` | — | — |
| `` PivotFrame `` | `` FFrameNumber `` | — | — |
| `` ScriptingRange `` | `` FSequencerScriptingRange `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingParticleChannel:Transform ``

## `` MovieSceneScriptingParticleKey:GetTime ``

Получает время для этого ключа от канала-владельца.
@param TimeUnit       Возвращать время в величинах частоты отображения кадров (возможно, со значением промежуточных кадров) или тактового разрешения без значений промежуточных кадров?
@return                       Возвращает время этого ключа, который объединяет номер кадра и промежуточный кадр, на котором он находится. Значение промежуточного кадра будет равно нулю, если запросить тактовое разрешение.

Результат — `` FFrameTime ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingParticleKey:GetTime ``

## `` MovieSceneScriptingParticleKey:GetValue ``

Получает значение для этого ключа от канала-владельца.
@return       Возвращает значение для этого ключа.

Результат — `` EParticleKey ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingParticleKey:GetValue ``

## `` MovieSceneScriptingParticleKey:SetTime ``

Задаёт время этого опорного кадра в канале-владельце. Заменяет любой существующий опорный кадр с соответствующей меткой времени в этом канале.
@param NewFrameNumber В какой кадр будет перемещён опорный кадр? Единица измерения времени задаётся в TimeUnit.
@param SubFrame               К какому субкадру нужно перейти, если в качестве величины времени используется частота отображения? Ограничено диапазоном (0–1), игнорируется, если в TimeUnit установлено значение Tick Resolution ("Тактовое разрешение").
@param TimeUnit               Нужно ли интерпретировать NewFrameNumber в величинах частоты отображения кадров или тактового разрешения?

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrameNumber `` | `` FFrameNumber `` | out, reference, const | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingParticleKey:SetTime ``

## `` MovieSceneScriptingParticleKey:SetValue ``

Задаёт значение для этого ключа, отражая его в канале-владельце.
@param InNewValue     Новое значение для этого ключа.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` EParticleKey `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingParticleKey:SetValue ``

## `` MovieSceneScriptingStringChannel:AddKey ``

Добавить ключ к этому каналу. Этот параметр инициирует новый ключ и возвращает ссылку на него.
@param        InTime                  Кадр, на который должен перейти этот ключ. Учитывает TimeUnit, определяя этот параметр как частоту отображения кадров или тактовое разрешение кадров.
@param        NewValue                Значение, с которым должен быть создан этот ключ.
@param        SubFrame                Дополнительный [0–1) ограниченный промежуточный кадр, которому будет присвоен этот ключ. Игнорируется, если в TimeUnit установлено значение «Тактовое разрешение».
@param        TimeUnit                 Единица измерения InTime для частоты отображения кадров или тактового разрешения кадров.
@param        InInterpolation Метод интерполяции, который должен использовать ключ.
@return       Возвращает ключ, который был создан с заданными значениями в заданное время.

Результат — `` UMovieSceneScriptingStringKey* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTime `` | `` FFrameNumber `` | out, reference, const | — |
| `` NewValue `` | `` FString `` | — | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingStringChannel:AddKey ``

## `` MovieSceneScriptingStringChannel:GetDefault ``

Получить значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей. Только действительное
значение, если HasDefault() возвращает значение true.

Результат — `` FString ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingStringChannel:GetDefault ``

## `` MovieSceneScriptingStringChannel:GetKeys ``

Получает все ключи в этом канале.
@return       Возвращает массив UMovieSceneScriptingStringKeys, которые хранятся в этом канале.
                      Возвращает все ключи, даже если они обрезаны границами владеющей секции или находятся за пределами текущего диапазона воспроизведения последовательности.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingStringChannel:GetKeys ``

## `` MovieSceneScriptingStringChannel:GetKeysByIndex ``

Получает опорные кадры в этом канале, указанные определённым индексом.
@Indices  Индексы для получения опорных кадров
@return       Массив UMovieSceneScriptingKey, содержащийся в этом канале.
                      Возвращает все опорные точки, указанные индексами, даже вне диапазона.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneScriptingStringChannel:GetKeysByIndex ``

## `` MovieSceneScriptingStringChannel:HasDefault ``

@return Возвращает: "Для этого канала установлено значение по умолчанию?"

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingStringChannel:HasDefault ``

## `` MovieSceneScriptingStringChannel:RemoveDefault ``

Удалить значение этого канала по умолчанию, из-за которого канал не имеет никакой силы при отсутствии ключей

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/SequencerScripting.MovieSceneScriptingStringChannel:RemoveDefault ``

## `` MovieSceneScriptingStringChannel:RemoveKey ``

Удаляет указанный опорный кадр. Ничего не происходит, если опорный кадр не указан или принадлежит другому каналу.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` UMovieSceneScriptingKey* `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingStringChannel:RemoveKey ``

## `` MovieSceneScriptingStringChannel:SetDefault ``

Задать значение по умолчанию для этого канала, которое будет использоваться при отсутствии ключей.
Автоматически задаёт для bHasDefaultValue значение true.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultValue `` | `` FString `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingStringChannel:SetDefault ``

## `` MovieSceneScriptingStringChannel:Transform ``

Преобразует OffsetFrame времени канала по смещению, масштабу и центральной точке
@param       DeltaFrame          Величина смещения ключей
@param       Scale           Величина изменения масштаба ключей
@param       PivotFrame          Центральный кадр при изменении масштаба ключей
@param   ScriptingRange  Временной диапазон преобразуемых ключей
@param       TimeUnit                Единица измерения OffsetFrame, PivotFrame или ScriptingRange - кадры частоты отображения или тактовое разрешение.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OffsetFrame `` | `` FFrameNumber `` | — | — |
| `` Scale `` | `` double `` | — | — |
| `` PivotFrame `` | `` FFrameNumber `` | — | — |
| `` ScriptingRange `` | `` FSequencerScriptingRange `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingStringChannel:Transform ``

## `` MovieSceneScriptingStringKey:GetTime ``

Получает время для этого ключа от канала-владельца.
@param TimeUnit       Возвращать время в величинах частоты отображения кадров (возможно, со значением промежуточных кадров) или тактового разрешения без значений промежуточных кадров?
@return                       Возвращает время этого ключа, который объединяет номер кадра и промежуточный кадр, на котором он находится. Значение промежуточного кадра будет равно нулю, если запросить тактовое разрешение.

Результат — `` FFrameTime ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingStringKey:GetTime ``

## `` MovieSceneScriptingStringKey:GetValue ``

Получает значение для этого ключа от канала-владельца.
@return       Возвращает значение для этого ключа.

Результат — `` FString ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingStringKey:GetValue ``

## `` MovieSceneScriptingStringKey:SetTime ``

Задаёт время этого опорного кадра в канале-владельце. Заменяет любой существующий опорный кадр в соответствующем кадре в этом канале.
@param NewFrameNumber В какой кадр будет перемещён опорный кадр? Единица измерения времени задаётся в TimeUnit.
@param SubFrame               К какому субкадру нужно перейти, если в качестве величины времени используется частота отображения? Ограничено диапазоном [0–1), игнорируется, если в TimeUnit установлено значение Tick Resolution ("Тактовое разрешение").
@param TimeUnit               Нужно ли интерпретировать NewFrameNumber в величинах частоты отображения кадров или тактового разрешения?

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrameNumber `` | `` FFrameNumber `` | out, reference, const | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingStringKey:SetTime ``

## `` MovieSceneScriptingStringKey:SetValue ``

Задаёт значение для этого ключа, отражая его в канале-владельце.
@param InNewValue     Новое значение для этого ключа.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` FString `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingStringKey:SetValue ``

## `` MovieSceneScriptingTextChannel:AddKey ``

Добавить опорный кадр в этот канал. Этот параметр инициирует новый опорный кадр и возвращает ссылку на него.
@param       InTime                  Кадр, на который должен перейти этот опорный кадр. Учитывает TimeUnit, определяя этот параметр как частоту отображения кадров или тактовое разрешение кадров.
@param        NewValue                Значение, с которым должен быть создан этот опорный кадр.
@param        SubFrame                Дополнительный (0–1) ограниченный промежуточный кадр, на который будет помещён этот опорный кадр. Игнорируется, если в TimeUnit установлено значение "Тактовое разрешение".
@param        TimeUnit                 Единица измерения InTime для частоты отображения кадров или тактового разрешения кадров.
@return       Возвращает опорный кадр, который был создан с заданными значениями в заданное время.

Результат — `` UMovieSceneScriptingTextKey* ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InTime `` | `` FFrameNumber `` | out, reference, const | — |
| `` NewValue `` | `` FText `` | — | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingTextChannel:AddKey ``

## `` MovieSceneScriptingTextChannel:GetDefault ``

Получить значение по умолчанию для этого канала, которое будет использоваться при отсутствии опорных кадров. Только действительное
значение, если HasDefault() возвращает значение true.

Результат — `` FText ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingTextChannel:GetDefault ``

## `` MovieSceneScriptingTextChannel:GetKeys ``

Получает все опорные кадры в этом канале.
@return       Возвращает массив UMovieSceneScriptingTextKey, которые хранятся в этом канале.
                     Возвращает все опорные кадры, даже если они обрезаны границами секции-владельца или находятся за пределами текущего диапазона воспроизведения последовательности.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingTextChannel:GetKeys ``

## `` MovieSceneScriptingTextChannel:GetKeysByIndex ``

Получает опорные кадры в этом канале, указанные определённым индексом.
@Indices  Индексы для получения опорных кадров
@return       Массив UMovieSceneScriptingKey, содержащийся в этом канале.
                     Возвращает все опорные кадры, указанные индексами, даже если они выходят за пределы диапазона.

Результат — `` TArray<UMovieSceneScriptingKey*> ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, HasOutParms, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Indices `` | `` TArray<int32> `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneScriptingTextChannel:GetKeysByIndex ``

## `` MovieSceneScriptingTextChannel:HasDefault ``

@return Возвращает: "Для этого канала установлено значение по умолчанию?"

Результат — `` bool ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingTextChannel:HasDefault ``

## `` MovieSceneScriptingTextChannel:RemoveDefault ``

Удалить значение этого канала по умолчанию, из-за которого канал ни на что не влияет при отсутствии опорных кадров

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

`` /Script/SequencerScripting.MovieSceneScriptingTextChannel:RemoveDefault ``

## `` MovieSceneScriptingTextChannel:RemoveKey ``

Удаляет указанный опорный кадр. Ничего не происходит, если опорный кадр не указан или принадлежит другому каналу.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Key `` | `` UMovieSceneScriptingKey* `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingTextChannel:RemoveKey ``

## `` MovieSceneScriptingTextChannel:SetDefault ``

Задать значение по умолчанию для этого канала, которое будет использоваться при отсутствии опорных кадров.
Автоматически задаёт для bHasDefaultValue значение true.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InDefaultValue `` | `` FText `` | — | — |

`` /Script/SequencerScripting.MovieSceneScriptingTextChannel:SetDefault ``

## `` MovieSceneScriptingTextChannel:Transform ``

Преобразует OffsetFrame времени канала по смещению, масштабу и центральной точке
@param       OffsetFrame         Величина смещения опорных кадров
@param       Scale           Величина изменения масштаба опорных кадров
@param       PivotFrame          Центральный кадр при изменении масштаба опорных кадров
@param   ScriptingRange  Временной диапазон преобразуемых опорных кадров
@param       TimeUnit                Единица измерения OffsetFrame, PivotFrame или ScriptingRange в кадрах частоты отображения или тактовом разрешении.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` OffsetFrame `` | `` FFrameNumber `` | — | — |
| `` Scale `` | `` double `` | — | — |
| `` PivotFrame `` | `` FFrameNumber `` | — | — |
| `` ScriptingRange `` | `` FSequencerScriptingRange `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingTextChannel:Transform ``

## `` MovieSceneScriptingTextKey:GetTime ``

Получает время для этого опорного кадра из канала-владельца.
@param TimeUnit       Возвращать время в величинах частоты отображения кадров (возможно, со значением промежуточных кадров) или тактового разрешения без значений промежуточных кадров?
@return                       Возвращает время этого опорный кадр, который объединяет номер кадра и промежуточный кадр, на котором он находится. Значение промежуточного кадра будет равно нулю, если запросить тактовое разрешение.

Результат — `` FFrameTime ``.

Категория — Sequencer|Keys.

Флаги — Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingTextKey:GetTime ``

## `` MovieSceneScriptingTextKey:GetValue ``

Получает значение для этого опорного кадра из канала-владельца.
@return       Возвращает значение для этого опорного кадра.

Результат — `` FText ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/SequencerScripting.MovieSceneScriptingTextKey:GetValue ``

## `` MovieSceneScriptingTextKey:SetTime ``

Задаёт время этого опорного кадра в канале-владельце. Заменяет любой существующий опорный кадр в соответствующем кадре в этом канале.
@param NewFrameNumber В какой кадр будет перемещён опорный кадр? Единица измерения времени задаётся в TimeUnit.
@param SubFrame               К какому субкадру нужно перейти, если в качестве величины времени используется частота отображения? Ограничено диапазоном [0–1]. Игнорируется, если в TimeUnit установлено значение Tick Resolution ("Тактовое разрешение").
@param TimeUnit               Нужно ли интерпретировать NewFrameNumber в величинах частоты отображения кадров или тактового разрешения?

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` NewFrameNumber `` | `` FFrameNumber `` | out, reference, const | — |
| `` SubFrame `` | `` float `` | — | `` 0.000000 `` |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneScriptingTextKey:SetTime ``

## `` MovieSceneScriptingTextKey:SetValue ``

Задаёт значение для этого опорного кадра, отражая его в канале-владельце.
@param InNewValue     Новое значение для этого опорного кадра.

Результат — `` void ``.

Категория — Sequencer|Keys.

Флаги — Final, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InNewValue `` | `` FText `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneScriptingTextKey:SetValue ``

## `` MovieSceneSectionEasingExtensions:GetEaseInDuration ``

Получить эффективную длительность плавного начала в кадрах с учётом ручного переопределения

Результат — `` int32 ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionEasingExtensions:GetEaseInDuration ``

## `` MovieSceneSectionEasingExtensions:GetEaseOutDuration ``

Получить эффективную длительность плавного завершения в кадрах с учётом ручного переопределения

Результат — `` int32 ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionEasingExtensions:GetEaseOutDuration ``

## `` MovieSceneSectionEasingExtensions:SetEaseInDuration ``

Задать длительность замедления в начале вручную в кадрах, включив ручную отмену

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |
| `` InDuration `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionEasingExtensions:SetEaseInDuration ``

## `` MovieSceneSectionEasingExtensions:SetEaseOutDuration ``

Задать длительность замедления в конце вручную в кадрах, включив ручное переопределение

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |
| `` InDuration `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionEasingExtensions:SetEaseOutDuration ``

## `` MovieSceneSectionExtensions:GetAllChannels ``

Найти все каналы, относящиеся к указанной секции UMovieSceneSection. Некоторые секции содержат множество каналов (например,
преобразования содержат 9 каналов двойной точности для представления переноса, поворота или масштабирования), хотя секция может иметь смешанные
типы каналов.

@param Section        Используемая секция.
@return Возвращает массив, содержащий каналы опорных кадров, которые соответствует указанному классу

Результат — `` TArray<UMovieSceneScriptingChannel*> ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:GetAllChannels ``

## `` MovieSceneSectionExtensions:GetAutoSizeEndFrame ``

Получить конечный кадр AutoSize. Выдаст исключение, если у секции отсутствует конечный кадр, сначала использовать GetAutoSizeHasEndFrame для проверки.

@param Section        Опрашиваемая секция
@return Конечный кадр данных AutoSize.

Результат — `` int32 ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:GetAutoSizeEndFrame ``

## `` MovieSceneSectionExtensions:GetAutoSizeEndFrameSeconds ``

Получить конечное время AutoSize в секундах. Выдаст исключение, если у секции отсутствует конечный кадр, сначала использовать GetAutoSizeHasEndFrame для проверки.

@param Section        Опрашиваемая секция
@return конечный кадр данных AutoSize в секундах.

Результат — `` float ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:GetAutoSizeEndFrameSeconds ``

## `` MovieSceneSectionExtensions:GetAutoSizeHasEndFrame ``

Проверяет наличие в этом фрагменте реализации AutoSize, и если она есть, проверяет наличие у неё конечного кадра.

@param Section        Опрашиваемый фрагмент
@return Наличие в этом фрагменте действительного диапазона автоматической регулировки размера и действительного конечного кадра

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:GetAutoSizeHasEndFrame ``

## `` MovieSceneSectionExtensions:GetAutoSizeHasStartFrame ``

Проверяет наличие в этом фрагменте реализации AutoSize, и если она есть, проверяет наличие у неё начального кадра.

@param Section        Опрашиваемый фрагмент
@return Наличие в этом фрагменте действительного диапазона автоматической регулировки размера и действительного начального кадра

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:GetAutoSizeHasStartFrame ``

## `` MovieSceneSectionExtensions:GetAutoSizeStartFrame ``

Получить начальный кадр AutoSize. Выдаст исключение, если у секции отсутствует начальный кадр, сначала использовать GetAutoSizeHasStartFrame для проверки.

@param Section        Опрашиваемая секция
@return Начальный кадр данных AutoSize.

Результат — `` int32 ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:GetAutoSizeStartFrame ``

## `` MovieSceneSectionExtensions:GetAutoSizeStartFrameSeconds ``

Получить начальное время AutoSize в секундах. Выдаст исключение, если у секции отсутствует начальный кадр, сначала использовать GetAutoSizeHasStartFrame для проверки.

@param Section        Опрашиваемая секция
@return Начальный кадр данных AutoSize в секундах.

Результат — `` float ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:GetAutoSizeStartFrameSeconds ``

## `` MovieSceneSectionExtensions:GetChannel ``

Получить канал из указанной секции и названия канала

@param Section        Используемая секция.
@param ChannelName    Название канала.
@return Канал, если он существует

Результат — `` UMovieSceneScriptingChannel* ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |
| `` ChannelName `` | `` FName `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:GetChannel ``

## `` MovieSceneSectionExtensions:GetChannelsByType ``

Найти все каналы, относящиеся к указанному фрагменту UMovieSceneSection, который соответствует указанному типу. Отфильтровывает дочерние элементы, которые не наследуют
из указанного типа.

@param Section        Используемый фрагмент.
@param ChannelType    Искомый тип класса.
@return Массив, содержащий каналы опорных кадров, которые соответствует указанному классу

Результат — `` TArray<UMovieSceneScriptingChannel*> ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |
| `` ChannelType `` | `` TSubclassOf<UMovieSceneScriptingChannel> `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:GetChannelsByType ``

## `` MovieSceneSectionExtensions:GetEndFrame ``

Получить конечный кадр. Выдаст исключение, если у секции отсутствует конечный кадр, сначала использовать HasEndFrame для проверки.

@param Section        Секция, в которой следует получить конечный кадр
@return Конечный кадр этой секции

Результат — `` int32 ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:GetEndFrame ``

## `` MovieSceneSectionExtensions:GetEndFrameSeconds ``

Получить конечное время в секундах. Выдаст исключение, если у секции отсутствует конечный кадр, сначала использовать HasEndFrame для проверки.

@param Section        Секция, в которой следует получить конечное время
@return Конечное время этой секции

Результат — `` float ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:GetEndFrameSeconds ``

## `` MovieSceneSectionExtensions:GetParentSequenceFrame ``

Получает кадр в пространстве его родительской последовательности

@param Section        Фрагмент, для которого InFrame является локальным
@param InFrame Требуемый локальный кадр
@param ParentSequence Родительская последовательность, от которой выполняется перемещение
@return Возвращает кадр родительской последовательности

Результат — `` int32 ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSubSection* `` | — | — |
| `` InFrame `` | `` int32 `` | — | — |
| `` ParentSequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:GetParentSequenceFrame ``

## `` MovieSceneSectionExtensions:GetStartFrame ``

Получить начальный кадр. Выдаст исключение, если у секции отсутствует начальный кадр, сначала использовать HasStartFrame для проверки.

@param Section        Секция, в которой следует получить начальный кадр
@return Начальный кадр этой секции

Результат — `` int32 ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:GetStartFrame ``

## `` MovieSceneSectionExtensions:GetStartFrameSeconds ``

Получить начальное время в секундах. Выдаст исключение, если у секции отсутствует начальный кадр, сначала использовать HasStartFrame для проверки.

@param Section        Секция, в которой следует получить начальное время
@return Начальное время этой секции

Результат — `` float ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:GetStartFrameSeconds ``

## `` MovieSceneSectionExtensions:HasEndFrame ``

Имеет конечный кадр

@param Section        Опрашиваемый фрагмент
@return Наличие в этом фрагменте действительного конечного кадра (иначе выполняется бесконечный цикл)

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:HasEndFrame ``

## `` MovieSceneSectionExtensions:HasStartFrame ``

Имеет начальный кадр

@param Section        Опрашиваемый фрагмент
@return Наличие в этом фрагменте действительного начального кадра (иначе выполняется бесконечный цикл)

Результат — `` bool ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:HasStartFrame ``

## `` MovieSceneSectionExtensions:SetEndFrame ``

Установить конечный кадр

@param Section        Секция, в которой следует установить конечный кадр
@param EndFrame Желательный начальный кадр для этой секции

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |
| `` EndFrame `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:SetEndFrame ``

## `` MovieSceneSectionExtensions:SetEndFrameBounded ``

Установить конечный кадр с ограничением

@param Section        Секция, устанавливающая наличие или отсутствие ограничения конечного кадра
@param IsBounded Необходимое состояние ограничения конечного кадра

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |
| `` bIsBounded `` | `` bool `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:SetEndFrameBounded ``

## `` MovieSceneSectionExtensions:SetEndFrameSeconds ``

Установить конечное время в секундах

@param Section        Секция, в которой следует установить конечное время
@param EndTime Желательное конечное время для этой секции

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |
| `` EndTime `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:SetEndFrameSeconds ``

## `` MovieSceneSectionExtensions:SetRange ``

Установить диапазон

@param Section        Секция, в которой следует установить диапазон
@param StartFrame Желательный начальный кадр для этой секции
@param EndFrame Желательный конечный кадр для этой секции

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |
| `` StartFrame `` | `` int32 `` | — | — |
| `` EndFrame `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:SetRange ``

## `` MovieSceneSectionExtensions:SetRangeSeconds ``

Установить диапазон в секундах

@param Section        Секция, в которой следует установить диапазон
@param StartTime Желательный начальный кадр для этой секции
@param EndTime Желательный конечный кадр для этой секции

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |
| `` StartTime `` | `` float `` | — | — |
| `` EndTime `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:SetRangeSeconds ``

## `` MovieSceneSectionExtensions:SetStartFrame ``

Установить начальный кадр

@param Section        Секция, в которой следует установить начальный кадр
@param StartFrame Желательный начальный кадр для этой секции

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |
| `` StartFrame `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:SetStartFrame ``

## `` MovieSceneSectionExtensions:SetStartFrameBounded ``

Установить начальный кадр с ограничением

@param Section        Секция, устанавливающая наличие или отсутствие ограничения начального кадра
@param IsBounded IsBounded Необходимое состояние ограничения начального кадра

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |
| `` bIsBounded `` | `` bool `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:SetStartFrameBounded ``

## `` MovieSceneSectionExtensions:SetStartFrameSeconds ``

Установить начальное время в секундах

@param Section        Секция, в которой следует установить начальное время
@param StartTime Желательное начальное время для этой секции

Результат — `` void ``.

Категория — Sequencer|Section.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Section `` | `` UMovieSceneSection* `` | — | — |
| `` StartTime `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneSectionExtensions:SetStartFrameSeconds ``

## `` MovieSceneSequenceExtensions:AddMarkedFrame ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Sequencer|Sequence.

Флаги — Final, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InMarkedFrame `` | `` FMovieSceneMarkedFrame `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:AddMarkedFrame ``

## `` MovieSceneSequenceExtensions:AddMarkedFrameToSequence ``

Добавить заданный кадр, помеченный пользователем.
Если метка помеченного кадра пуста, то генерируется уникальная метка

@InMarkedFrame Заданный помеченный пользователем кадр, который нужно добавить
@return Индекс нового добавляемого помеченного кадра

Результат — `` int32 ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InMarkedFrame `` | `` FMovieSceneMarkedFrame `` | out, reference, const | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:AddMarkedFrameToSequence ``

## `` MovieSceneSequenceExtensions:AddPossessable ``

Добавить новую привязку к этой последовательности, которая будет владеть указанным объектом

@param Sequence        Последовательность, к которой добавляется принадлежащий объект
@param ObjectToPossess Объект, который будет принадлежать этой последовательности при проведении оценки
@return Уникальный идентификатор новой привязки

Результат — `` FMovieSceneBindingProxy ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` ObjectToPossess `` | `` UObject* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:AddPossessable ``

## `` MovieSceneSequenceExtensions:AddRootFolderToSequence ``

Добавить корневую папку в заданную последовательность

@param Sequence                      Последовательность, в которую добавляется папка
@param NewFolderName         Имя добавляемой папки
@return Вновь созданная папка

Результат — `` UMovieSceneFolder* ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` NewFolderName `` | `` FString `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:AddRootFolderToSequence ``

## `` MovieSceneSequenceExtensions:AddSpawnableFromClass ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMovieSceneBindingProxy ``.

Категория — Sequencer|Sequence.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` ClassToSpawn `` | `` UClass* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:AddSpawnableFromClass ``

## `` MovieSceneSequenceExtensions:AddSpawnableFromInstance ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMovieSceneBindingProxy ``.

Категория — Sequencer|Sequence.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` ObjectToSpawn `` | `` UObject* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:AddSpawnableFromInstance ``

## `` MovieSceneSequenceExtensions:AddTrack ``

Добавить новую дорожку соответствующего типа

@param Sequence     Используемая последовательность
@param TrackType     Создаваемый тип класса UMovieSceneTrack
@return Вновь созданная дорожка, если создание прошло успешно

Результат — `` UMovieSceneTrack* ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` TrackType `` | `` TSubclassOf<UMovieSceneTrack> `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:AddTrack ``

## `` MovieSceneSequenceExtensions:AreMarkedFramesLocked ``

Отмеченные кадры заблокированы или нет

@return Статус блокировки отмеченных кадров сцены видеоролика

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:AreMarkedFramesLocked ``

## `` MovieSceneSequenceExtensions:DeleteMarkedFrame ``

Удалить отмеченный пользователем кадр по индексу.

@DeleteIndex Индекс кадра, помеченного пользователем для удаления

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` DeleteIndex `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:DeleteMarkedFrame ``

## `` MovieSceneSequenceExtensions:DeleteMarkedFrames ``

Удалить все помеченные пользователем кадры

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:DeleteMarkedFrames ``

## `` MovieSceneSequenceExtensions:FindBindingById ``

Попытка определить местоположение привязки в этой последовательности по идентификатору

@param Sequence        Последовательность, в которой выполняется поиск привязки
@param BindingId       Идентификатор искомой привязки
@return Уникальный идентификатор привязки или недействительное значение

Результат — `` FMovieSceneBindingProxy ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` BindingId `` | `` FGuid `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:FindBindingById ``

## `` MovieSceneSequenceExtensions:FindBindingByName ``

Попытка определить местоположение привязки в этой последовательности по имени

@param Sequence        Последовательность, в которой выполняется поиск привязки
@param Name            Отображаемое имя искомой привязки
@return Уникальный идентификатор привязки или недействительное значение

Результат — `` FMovieSceneBindingProxy ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` Name `` | `` FString `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:FindBindingByName ``

## `` MovieSceneSequenceExtensions:FindMarkedFrameByFrameNumber ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Sequencer|Sequence.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InFrameNumber `` | `` FFrameNumber `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:FindMarkedFrameByFrameNumber ``

## `` MovieSceneSequenceExtensions:FindMarkedFrameByFrameNumberInSequence ``

Найти кадр, отмеченный пользователем, по номеру кадра

@InFrameNumber Номер кадра, отмеченного пользователем, который необходимо найти

Результат — `` int32 ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InFrameNumber `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:FindMarkedFrameByFrameNumberInSequence ``

## `` MovieSceneSequenceExtensions:FindMarkedFrameByLabel ``

Найти кадр, отмеченный пользователем, по метке

@InLabel Метка кадра, отмеченного пользователем, который необходимо найти

Результат — `` int32 ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InLabel `` | `` FString `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:FindMarkedFrameByLabel ``

## `` MovieSceneSequenceExtensions:FindNextMarkedFrame ``

В метаданных движка назначение этой функции не описано.

Результат — `` int32 ``.

Категория — Sequencer|Sequence.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InFrameNumber `` | `` FFrameNumber `` | — | — |
| `` bForward `` | `` bool `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:FindNextMarkedFrame ``

## `` MovieSceneSequenceExtensions:FindNextMarkedFrameInSequence ``

Найти кадр, отмеченный следующим/предыдущим пользователем, по заданному номеру кадра

@InFrameNumber Номер кадра, от которого следует выполнить поиск следующего/предыдущего кадра, отмеченного пользователем
@bForward Искать вперёд, начиная с заданного номера кадра.

Результат — `` int32 ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InFrameNumber `` | `` FFrameNumber `` | — | — |
| `` bForward `` | `` bool `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:FindNextMarkedFrameInSequence ``

## `` MovieSceneSequenceExtensions:FindTracksByExactType ``

Найти все дорожки указанного типа, не допускающие использования типов с делением на подклассы

@param Sequence        Используемая последовательность
@param TrackType     Тип класса UMovieSceneTrack, задающий конкретные типы возвращаемых дорожек
@return Массив, содержащий дорожки, строго соответствующие указанному типу

Результат — `` TArray<UMovieSceneTrack*> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` TrackType `` | `` TSubclassOf<UMovieSceneTrack> `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:FindTracksByExactType ``

## `` MovieSceneSequenceExtensions:FindTracksByType ``

Найти все дорожки указанного типа

@param Sequence        Используемая последовательность
@param TrackType     Тип класса UMovieSceneTrack, задающий конкретные типы возвращаемых дорожек
@return Массив, содержащий соответствующие указанному типу дорожки

Результат — `` TArray<UMovieSceneTrack*> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` TrackType `` | `` TSubclassOf<UMovieSceneTrack> `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:FindTracksByType ``

## `` MovieSceneSequenceExtensions:GetBindingID ``

Получить идентификатор привязки в пределах последовательности.
@note: Результирующая привязка действительна только в том случае, если применяется к свойствам в той же последовательности, что и эта привязка. Использовать GetPortableBindingID для привязок, находящихся в разных дочерних последовательностях.

@param Binding Прокси привязки, источник идентификатора привязки
@return Идентификатор привязки

Результат — `` FMovieSceneObjectBindingID ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetBindingID ``

## `` MovieSceneSequenceExtensions:GetBindings ``

Получить все привязки в этой последовательности

@param Sequence        Последовательность, для которой нужно получить привязки
@return Массив уникальных идентификаторов для всех привязок в этой последовательности

Результат — `` TArray<FMovieSceneBindingProxy> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetBindings ``

## `` MovieSceneSequenceExtensions:GetClockSource ``

Получить источник синхронизации для этой последовательности

@param Sequence Последовательность, в пределах которой следует получить источник синхронизации
@return Источник синхронизации для этой последовательности

Результат — `` EUpdateClockSource ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetClockSource ``

## `` MovieSceneSequenceExtensions:GetCustomClock ``

Получить настраиваемые часы для этой последовательности

@param Sequence Последовательность, в которой получаются настраиваемые часы
@return Возвращает MovieSceneClock для этой последовательности

Результат — `` UMovieSceneClock* ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetCustomClock ``

## `` MovieSceneSequenceExtensions:GetDisplayRate ``

Получает частоту отображения этой последовательности

@param Sequence        Последовательность для использования
@return Частота, с которой эта последовательность отображается

Результат — `` FFrameRate ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetDisplayRate ``

## `` MovieSceneSequenceExtensions:GetEvaluationType ``

Получить тип оценки для этой последовательности

@param Sequence Последовательность, в пределах которой следует получить тип оценки
@return Тип оценки для этой последовательности

Результат — `` EMovieSceneEvaluationType ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetEvaluationType ``

## `` MovieSceneSequenceExtensions:GetMarkedFrames ``

В метаданных движка назначение этой функции не описано.

Результат — `` TArray<FMovieSceneMarkedFrame> ``.

Категория — Sequencer|Sequence.

Флаги — Final, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetMarkedFrames ``

## `` MovieSceneSequenceExtensions:GetMarkedFramesFromSequence ``

Получить помеченные кадры для этой последовательности

@return Возвращает помеченные пользователем кадры

Результат — `` TArray<FMovieSceneMarkedFrame> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetMarkedFramesFromSequence ``

## `` MovieSceneSequenceExtensions:GetMovieScene ``

Получить данные сцены в видеоролике для этой последовательности

@param Sequence        Последовательность для использования
@return Возвращает объект данных сцены в видеоролике для этой последовательности

Результат — `` UMovieScene* ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetMovieScene ``

## `` MovieSceneSequenceExtensions:GetPlaybackEnd ``

Получить конец воспроизведения этой последовательности в разрешении частоты отображения

@param Sequence        Последовательность, в пределах которой следует получить конец воспроизведения
@return Конец воспроизведения этой последовательности

Результат — `` int32 ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetPlaybackEnd ``

## `` MovieSceneSequenceExtensions:GetPlaybackEndSeconds ``

Получить конец воспроизведения этой последовательности в секундах

@param Sequence        Последовательность, в пределах которой следует получить конец воспроизведения
@return Конец воспроизведения этой последовательности

Результат — `` float ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetPlaybackEndSeconds ``

## `` MovieSceneSequenceExtensions:GetPlaybackRange ``

Получить диапазон воспроизведения этой последовательности в разрешении частоты отображения

@param Sequence        Последовательность, в пределах которой следует получить диапазон воспроизведения
@return Диапазон воспроизведения этой последовательности

Результат — `` FSequencerScriptingRange ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetPlaybackRange ``

## `` MovieSceneSequenceExtensions:GetPlaybackStart ``

Получить начало воспроизведения этой последовательности в разрешении частоты отображения

@param Sequence        Последовательность, в пределах которой следует получить начало воспроизведения
@return Начало воспроизведения этой последовательности

Результат — `` int32 ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetPlaybackStart ``

## `` MovieSceneSequenceExtensions:GetPlaybackStartSeconds ``

Получить начало воспроизведения этой последовательности в секундах

@param Sequence        Последовательность, в пределах которой следует получить начало воспроизведения
@return Начало воспроизведения этой последовательности

Результат — `` float ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetPlaybackStartSeconds ``

## `` MovieSceneSequenceExtensions:GetPortableBindingID ``

Получить идентификатор портируемой привязки, которая находится в другой последовательности, а не в той, в которой разрешается эта привязка.
@note: эта функция должна использоваться вмести GetBindingID, если целевая привязка находится в других сценах или дочерних последовательностях.
@note: поддерживаются только уникальные экземпляры последовательностей в рамках корневой последовательности

@param RootSequence Корневая последовательность, которая содержит последовательность назначения (разрешающую идентификаторы привязки) и целевую последовательность, содержащую фактические привязки
@param DestinationSequence Последовательность, к которой принадлежит идентификатор результирующей привязки и которая разрешает его. К примеру, если идентификатор привязки применяется к секции быстрого переключения камеры, выдать последовательность, которая содержит дорожку быстрого переключения камеры до этого параметра.
@param Binding Целевая привязка, из которой создаётся идентификатор
@return Идентификатор привязки

Результат — `` FMovieSceneObjectBindingID ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RootSequence `` | `` UMovieSceneSequence* `` | — | — |
| `` DestinationSequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetPortableBindingID ``

## `` MovieSceneSequenceExtensions:GetPossessables ``

Получить все размещённые акторы в этой последовательности. В рамках данной функции подразумевается, что привязки не являются пользовательскими.

@param Sequence        Последовательность, для которой будут получены размещённые акторы
@return Размещённые акторы в этой последовательности

Результат — `` TArray<FMovieSceneBindingProxy> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetPossessables ``

## `` MovieSceneSequenceExtensions:GetRootFoldersInSequence ``

Получить корневые папки в предоставленной последовательности

@param Sequence      Последовательность, из которой извлекаются папки
@return Папки, содержащиеся в данной последовательности

Результат — `` TArray<UMovieSceneFolder*> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetRootFoldersInSequence ``

## `` MovieSceneSequenceExtensions:GetSpawnables ``

Получить все временные акторы в этой последовательности. В контексте видеоряда сюда входят привязки с типом привязки UMovieSceneSpawnableActorBinding.

@param Sequence        Последовательность, для которой нужно получить временные акторы
@return Временные акторы в этой последовательности

Результат — `` TArray<FMovieSceneBindingProxy> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetSpawnables ``

## `` MovieSceneSequenceExtensions:GetTickResolution ``

Получает тактовое разрешение этой последовательности

@param Sequence        Используемая последовательность
@return Тактовое разрешение последовательности, определяющее наименьшую единицу времени, которую можно представить на этой последовательности

Результат — `` FFrameRate ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetTickResolution ``

## `` MovieSceneSequenceExtensions:GetTracks ``

Получить все дорожки

@param Sequence        Используемая последовательность
@return Массив, содержащий все дорожки в этой последовательности

Результат — `` TArray<UMovieSceneTrack*> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetTracks ``

## `` MovieSceneSequenceExtensions:GetViewRangeEnd ``

Получить конец диапазона просмотра последовательности в секундах

@param Sequence Последовательность, в пределах которой следует получить конец диапазона просмотра
@return Время конца диапазона просмотра в секундах для этой последовательности

Результат — `` double ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetViewRangeEnd ``

## `` MovieSceneSequenceExtensions:GetViewRangeStart ``

Получить начало диапазона просмотра последовательности в секундах

@param Sequence Последовательность, в пределах которой следует получить начало диапазона просмотра
@return Время начала диапазона просмотра в секундах для этой последовательности

Результат — `` double ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetViewRangeStart ``

## `` MovieSceneSequenceExtensions:GetWorkRangeEnd ``

Получить конец рабочего диапазона последовательности в секундах

@param Sequence Последовательность, в пределах которой следует получить конец рабочего диапазона
@return Время конца рабочего диапазона в секундах для этой последовательности

Результат — `` double ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetWorkRangeEnd ``

## `` MovieSceneSequenceExtensions:GetWorkRangeStart ``

Получить начало рабочего диапазона последовательности в секундах

@param Sequence Последовательность, в пределах которой следует получить начало рабочего диапазона
@return Время начала рабочего диапазона в секундах для этой последовательности

Результат — `` double ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:GetWorkRangeStart ``

## `` MovieSceneSequenceExtensions:IsPlaybackRangeLocked ``

Диапазон воспроизведения заблокирован

@return Возвращает статус блокировки диапазона воспроизведения сцены видеоролика

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:IsPlaybackRangeLocked ``

## `` MovieSceneSequenceExtensions:IsReadOnly ``

Только для чтения

@return Статус сцены видеоролика — только для чтения или нет

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:IsReadOnly ``

## `` MovieSceneSequenceExtensions:LocateBoundObjects ``

Найти все объекты, соответствующие указанному идентификатору объекта, используя указанный контекст

@param Sequence   последовательность, для которой требуется найти связанные объекты
@param InBinding Привязка объекта
@param Context    Дополнительный контекст, используемый для поиска необходимого объекта
@return Массив всех связанных объектов

Результат — `` TArray<UObject*> ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InBinding `` | `` FMovieSceneBindingProxy `` | out, reference, const | — |
| `` Context `` | `` UObject* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:LocateBoundObjects ``

## `` MovieSceneSequenceExtensions:MakeRange ``

Создать новый диапазон для этой последовательности в её частоте отображения

@param Sequence        Последовательность, в пределах которой следует найти привязку
@param StartFrame      Кадр, с которого следует начать диапазон
@param Duration        Длина диапазона
@return Заданный диапазон в Sequencer

Результат — `` FSequencerScriptingRange ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` StartFrame `` | `` int32 `` | — | — |
| `` Duration `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:MakeRange ``

## `` MovieSceneSequenceExtensions:MakeRangeSeconds ``

Создать новый диапазон для этой последовательности в секундах

@param Sequence        Последовательность, в пределах которой следует найти привязку
@param StartFrame      Время в секундах, с которого следует начать диапазон
@param Duration        Длина диапазона в секундах
@return Заданный диапазон в Sequencer

Результат — `` FSequencerScriptingRange ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` StartTime `` | `` float `` | — | — |
| `` Duration `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:MakeRangeSeconds ``

## `` MovieSceneSequenceExtensions:RemoveRootFolderFromSequence ``

Удалить корневую папку из заданной последовательности. Выдаёт исключение, если указанная папка недействительна или не является корневой.

@param Sequence                      Последовательность, которой принадлежит папка
@param Folder                        Удаляемая папка

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` Folder `` | `` UMovieSceneFolder* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:RemoveRootFolderFromSequence ``

## `` MovieSceneSequenceExtensions:RemoveTrack ``

Удаляет дорожку

@param Sequence        Используемая последовательность
@param Track           Удаляемая дорожка
@return Была или нет дорожка успешно удалена

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:RemoveTrack ``

## `` MovieSceneSequenceExtensions:ResolveBindingID ``

Создать привязку для данного идентификатора

@param RootSequence  Корневая последовательность, которая содержит эту последовательность
@param ObjectBindingID Идентификатор привязки объекта, содержащий ГУИД и идентификатор последовательности
@return Новый прокси привязки

Результат — `` FMovieSceneBindingProxy ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` RootSequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InObjectBindingID `` | `` FMovieSceneObjectBindingID `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:ResolveBindingID ``

## `` MovieSceneSequenceExtensions:SetClockSource ``

Установить источник синхронизации для этой последовательности

@param Sequence Последовательность, в пределах которой следует установить источник синхронизации
@param InClockSource Источник синхронизации, который следует установить для этой последовательности

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InClockSource `` | `` EUpdateClockSource `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetClockSource ``

## `` MovieSceneSequenceExtensions:SetDisplayRate ``

Задаёт частоту отображения этой последовательности

@param Sequence        Последовательность для использования
@return DisplayRate Частота, с которой эта последовательность отображается

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` DisplayRate `` | `` FFrameRate `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetDisplayRate ``

## `` MovieSceneSequenceExtensions:SetEvaluationType ``

Задать тип оценки для этой последовательности

@param Sequence Последовательность, в пределах которой следует задать тип оценки
@param InEvaluationType Тип оценки для задания этой последовательности

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InEvaluationType `` | `` EMovieSceneEvaluationType `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetEvaluationType ``

## `` MovieSceneSequenceExtensions:SetMarkedFrame ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InMarkIndex `` | `` int32 `` | — | — |
| `` InFrameNumber `` | `` FFrameNumber `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetMarkedFrame ``

## `` MovieSceneSequenceExtensions:SetMarkedFrameInSequence ``

Устанавливает количество кадров для указанного индекса отмеченного кадра. Не сохраняет сортировку. Вызывает SortMarkedFrames

@InMarkIndex Указанный пользовательский индекс отмеченного кадра для редактирования
@InFrameNumber Количество кадров для установки

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` InMarkIndex `` | `` int32 `` | — | — |
| `` InFrameNumber `` | `` FFrameNumber `` | — | — |
| `` TimeUnit `` | `` EMovieSceneTimeUnit `` | — | `` DisplayRate `` |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetMarkedFrameInSequence ``

## `` MovieSceneSequenceExtensions:SetMarkedFramesLocked ``

Определить отмеченные кадры как заблокированные

@bInLocked Отмеченные кадры сцены видеоролика должны быть заблокированы

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` bInLocked `` | `` bool `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetMarkedFramesLocked ``

## `` MovieSceneSequenceExtensions:SetPlaybackEnd ``

Установить конец воспроизведения этой последовательности

@param Sequence        Последовательность, в пределах которой следует установить конец воспроизведения
@param EndFrame        Желательный конечный кадр для этой последовательности

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` EndFrame `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetPlaybackEnd ``

## `` MovieSceneSequenceExtensions:SetPlaybackEndSeconds ``

Установить конец воспроизведения этой последовательности в секундах

@param Sequence        Последовательность, в пределах которой следует установить конец воспроизведения
@param EndTime        Желательное конечное время в секундах для этой последовательности

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` EndTime `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetPlaybackEndSeconds ``

## `` MovieSceneSequenceExtensions:SetPlaybackRangeLocked ``

Определить диапазон воспроизведения как заблокированный

@bInLocked Диапазон воспроизведения сцены видеоролика должен быть заблокирован

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` bInLocked `` | `` bool `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetPlaybackRangeLocked ``

## `` MovieSceneSequenceExtensions:SetPlaybackStart ``

Установить начало воспроизведения этой последовательности

@param Sequence        Последовательность, в пределах которой следует установить начало воспроизведения
@param StartFrame        Желательный начальный кадр для этой последовательности

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` StartFrame `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetPlaybackStart ``

## `` MovieSceneSequenceExtensions:SetPlaybackStartSeconds ``

Установить начало воспроизведения этой последовательности в секундах

@param Sequence        Последовательность, в пределах которой следует установить начало воспроизведения
@param StartTime        Желательное начальное время в секундах для этой последовательности

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` StartTime `` | `` float `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetPlaybackStartSeconds ``

## `` MovieSceneSequenceExtensions:SetReadOnly ``

Установить только для чтения

@bInReadOnly Задаваемый статус сцены видеоролика — только для чтения или нет

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` bInReadOnly `` | `` bool `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetReadOnly ``

## `` MovieSceneSequenceExtensions:SetTickResolution ``

Устанавливает тактовое разрешение этой последовательности и переносит значения времени кадров

@param Sequence        Используемая последовательность
@param TickResolution Тактовое разрешение последовательности, определяющее наименьшую единицу времени, которую можно представить на этой последовательности

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` TickResolution `` | `` FFrameRate `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetTickResolution ``

## `` MovieSceneSequenceExtensions:SetTickResolutionDirectly ``

Устанавливает тактовое разрешение этой последовательности напрямую без миграции значений времени кадров

@param Sequence        Последовательность для использования
@param TickResolution Тактовое разрешение последовательности, определяющее наименьшую единицу времени, которую можно представить на этой последовательности

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |
| `` TickResolution `` | `` FFrameRate `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetTickResolutionDirectly ``

## `` MovieSceneSequenceExtensions:SetViewRangeEnd ``

Установить конец диапазона просмотра последовательности в секундах

@param Sequence Последовательность, в пределах которой следует установить конец диапазона просмотра
param StartTimeInSeconds Желательное время конца диапазона просмотра в секундах для этой последовательности

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |
| `` EndTimeInSeconds `` | `` double `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetViewRangeEnd ``

## `` MovieSceneSequenceExtensions:SetViewRangeStart ``

Установить начало диапазона просмотра последовательности в секундах

@param Sequence Последовательность, в пределах которой следует установить начало диапазона просмотра
param StartTimeInSeconds Желательное время начала диапазона просмотра в секундах для этой последовательности

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |
| `` StartTimeInSeconds `` | `` double `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetViewRangeStart ``

## `` MovieSceneSequenceExtensions:SetWorkRangeEnd ``

Установить конец рабочего диапазона последовательности в секундах

@param Sequence Последовательность, в пределах которой следует установить конец рабочего диапазона
param StartTimeInSeconds Желательное время конца рабочего диапазона в секундах для этой последовательности

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |
| `` EndTimeInSeconds `` | `` double `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetWorkRangeEnd ``

## `` MovieSceneSequenceExtensions:SetWorkRangeStart ``

Установить начало рабочего диапазона последовательности в секундах

@param Sequence Последовательность, в пределах которой следует установить начало рабочего диапазона
param StartTimeInSeconds Желательное время начала рабочего диапазона в секундах для этой последовательности

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` UMovieSceneSequence* `` | — | — |
| `` StartTimeInSeconds `` | `` double `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SetWorkRangeStart ``

## `` MovieSceneSequenceExtensions:SortMarkedFrames ``

Сортировать помеченные кадры в хронологическом порядке

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Sequence `` | `` UMovieSceneSequence* `` | — | — |

`` /Script/SequencerScripting.MovieSceneSequenceExtensions:SortMarkedFrames ``

## `` MovieSceneTimeWarpExtensions:BreakTimeWarp ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Sequencer|TimeWarp.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeWarp `` | `` FMovieSceneTimeWarpVariant `` | out, reference, const | — |
| `` FixedPlayRate `` | `` double `` | out | — |

`` /Script/SequencerScripting.MovieSceneTimeWarpExtensions:BreakTimeWarp ``

## `` MovieSceneTimeWarpExtensions:Conv_PlayRateToTimeWarpVariant ``

Преобразует постоянную скорость воспроизведения в вариант искажения времени

Результат — `` FMovieSceneTimeWarpVariant ``.

Категория — Sequencer|TimeWarp.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ConstantPlayRate `` | `` double `` | — | — |

`` /Script/SequencerScripting.MovieSceneTimeWarpExtensions:Conv_PlayRateToTimeWarpVariant ``

## `` MovieSceneTimeWarpExtensions:Conv_TimeWarpVariantToPlayRate ``

Преобразует вариант искажения времени в постоянную скорость воспроизведения

Результат — `` double ``.

Категория — Sequencer|TimeWarp.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeWarp `` | `` FMovieSceneTimeWarpVariant `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneTimeWarpExtensions:Conv_TimeWarpVariantToPlayRate ``

## `` MovieSceneTimeWarpExtensions:MakeTimeWarp ``

В метаданных движка назначение этой функции не описано.

Результат — `` FMovieSceneTimeWarpVariant ``.

Категория — Sequencer|TimeWarp.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` FixedPlayRate `` | `` double `` | — | — |

`` /Script/SequencerScripting.MovieSceneTimeWarpExtensions:MakeTimeWarp ``

## `` MovieSceneTimeWarpExtensions:SetFixedPlayRate ``

Назначить постоянную скорость воспроизведения для этого искажения времени, заменяя все существующие реализации искажения времени.

Результат — `` void ``.

Категория — Sequencer|TimeWarp.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeWarp `` | `` FMovieSceneTimeWarpVariant `` | out, reference | — |
| `` FixedPlayRate `` | `` double `` | — | — |

`` /Script/SequencerScripting.MovieSceneTimeWarpExtensions:SetFixedPlayRate ``

## `` MovieSceneTimeWarpExtensions:ToFixedPlayRate ``

Извлечь постоянную скорость воспроизведения этого искажения времени. Выдаст ошибку, если искажение времени не является постоянной скоростью воспроизведения.

Результат — `` double ``.

Категория — Sequencer|TimeWarp.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` TimeWarp `` | `` FMovieSceneTimeWarpVariant `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneTimeWarpExtensions:ToFixedPlayRate ``

## `` MovieSceneTrackExtensions:AddSection ``

Добавить новую секцию к этой дорожке

@param Track        Дорожка для использования
@return Вновь созданная секция при удачном выполнении

Результат — `` UMovieSceneSection* ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneTrackExtensions:AddSection ``

## `` MovieSceneTrackExtensions:GetColorTint ``

Получить оттенок для этой дорожки

@param Track        Дорожка, с которой необходимо получить оттенок
@return Оттенок запрашиваемой дорожки

Результат — `` FColor ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneTrackExtensions:GetColorTint ``

## `` MovieSceneTrackExtensions:GetDisplayName ``

Получить отображаемое название этой дорожки

@param Track        Дорожка для использования
@return Отображаемое название этой дорожки

Результат — `` FText ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneTrackExtensions:GetDisplayName ``

## `` MovieSceneTrackExtensions:GetSectionToKey ``

Получить секцию для опорного кадра этой дорожки

@param Track        Дорожка для получения секции для опорного кадра
@return Секция для опорного кадра запрашиваемой дорожки

Результат — `` UMovieSceneSection* ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneTrackExtensions:GetSectionToKey ``

## `` MovieSceneTrackExtensions:GetSections ``

Получить доступ ко всем секциям этой дорожки

@param Track        Дорожка для использования
@return Массив секций этой дорожки

Результат — `` TArray<UMovieSceneSection*> ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneTrackExtensions:GetSections ``

## `` MovieSceneTrackExtensions:GetSortingOrder ``

Получить порядок сортировки для этой дорожки

@param Track        Дорожка, с которой необходимо получить порядок сортировки
@return Порядок сортировки запрашиваемой дорожки

Результат — `` int32 ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |

`` /Script/SequencerScripting.MovieSceneTrackExtensions:GetSortingOrder ``

## `` MovieSceneTrackExtensions:GetTrackRowDisplayName ``

Получить отображаемое имя строки этой дорожки

@param Track        Дорожка для использования
@param RowIndex Индекс строки для дорожки
@return Отображаемое имя этой дорожки

Результат — `` FText ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |
| `` RowIndex `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneTrackExtensions:GetTrackRowDisplayName ``

## `` MovieSceneTrackExtensions:RemoveSection ``

Удаление указанной секции

@param Track        Дорожка, из которой удаляется фрагмент (при наличии)
@param Section      Удаляемый фрагмент

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneTrackExtensions:RemoveSection ``

## `` MovieSceneTrackExtensions:SetColorTint ``

Задать оттенок для этой дорожки

@param Track        Дорожка, для которой необходимо задать оттенок
@param ColorTint Оттенок, который необходимо задать

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, HasDefaults, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |
| `` ColorTint `` | `` FColor `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneTrackExtensions:SetColorTint ``

## `` MovieSceneTrackExtensions:SetDisplayName ``

Задать отображаемое название этой дорожки

@param Track        Дорожка для использования
@param InName Название этой дорожки

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |
| `` InName `` | `` FText `` | out, reference, const | — |

`` /Script/SequencerScripting.MovieSceneTrackExtensions:SetDisplayName ``

## `` MovieSceneTrackExtensions:SetSectionToKey ``

Задать фрагмент для опорного кадра этой дорожки. Если свойства этого фрагмента меняются извне,
то эта секция принимает изменения и действует соответствующим образом (добавление/обновление опорных кадров). Это
особенно полезно, если есть несколько накладывающихся фрагментов.

@param Track        Дорожка для задания фрагмента для опорного кадра
@param Section      Фрагмент для опорного кадра данной дорожки

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |
| `` Section `` | `` UMovieSceneSection* `` | — | — |

`` /Script/SequencerScripting.MovieSceneTrackExtensions:SetSectionToKey ``

## `` MovieSceneTrackExtensions:SetSortingOrder ``

Задать порядок сортировки для этой дорожки

@param Track        Дорожка, с которой необходимо получить порядок сортировки
@param SortingOrder Порядок сортировки, который необходимо задать

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |
| `` SortingOrder `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneTrackExtensions:SetSortingOrder ``

## `` MovieSceneTrackExtensions:SetTrackRowDisplayName ``

Установить отображаемое имя строки этой дорожки

@param Track        Дорожка для использования
@param InName Имя для этой дорожки
@param RowIndex Индекс строки для дорожки

Результат — `` void ``.

Категория — Sequencer|Track.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Track `` | `` UMovieSceneTrack* `` | — | — |
| `` InName `` | `` FText `` | out, reference, const | — |
| `` RowIndex `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.MovieSceneTrackExtensions:SetTrackRowDisplayName ``

## `` SequencerScriptingRangeExtensions:GetEndFrame ``

Получить кадр окончания для указанного диапазона, если таковой в нём имеется. Определяется как первый кадр в последовательности за пределами диапазона.

@param Range       Диапазон для получения концовки

Результат — `` int32 ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | out, reference, const | — |

`` /Script/SequencerScripting.SequencerScriptingRangeExtensions:GetEndFrame ``

## `` SequencerScriptingRangeExtensions:GetEndSeconds ``

Получить время окончания для указанного диапазона в секундах, если таковое в нём имеется. Определяется как первое время за пределами диапазона.

@param Range       Диапазон для получения конца

Результат — `` float ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | out, reference, const | — |

`` /Script/SequencerScripting.SequencerScriptingRangeExtensions:GetEndSeconds ``

## `` SequencerScriptingRangeExtensions:GetStartFrame ``

Получить начальный кадр указанного диапазона (при наличии). Определяется как первый допустимый кадр в пределах диапазона.

@param Range       Диапазон для получения начального элемента

Результат — `` int32 ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | out, reference, const | — |

`` /Script/SequencerScripting.SequencerScriptingRangeExtensions:GetStartFrame ``

## `` SequencerScriptingRangeExtensions:GetStartSeconds ``

Получить начальное время для указанного диапазона в секундах (при наличии). Определяется как первое допустимое время в пределах диапазона.

@param Range       Диапазон для получения начального элемента

Результат — `` float ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | out, reference, const | — |

`` /Script/SequencerScripting.SequencerScriptingRangeExtensions:GetStartSeconds ``

## `` SequencerScriptingRangeExtensions:HasEnd ``

Проверить, есть у этого диапазона конец или нет

@param Range       Проверяемый диапазон

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | out, reference, const | — |

`` /Script/SequencerScripting.SequencerScriptingRangeExtensions:HasEnd ``

## `` SequencerScriptingRangeExtensions:HasStart ``

Проверить, есть у этого диапазона начало или нет

@param Range       Проверяемый диапазон

Результат — `` bool ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | out, reference, const | — |

`` /Script/SequencerScripting.SequencerScriptingRangeExtensions:HasStart ``

## `` SequencerScriptingRangeExtensions:RemoveEnd ``

Удалить окончание диапазона, сделав его бесконечным

@param Range       Диапазон для удаления окончания

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | out, reference | — |

`` /Script/SequencerScripting.SequencerScriptingRangeExtensions:RemoveEnd ``

## `` SequencerScriptingRangeExtensions:RemoveStart ``

Удалить начало диапазона, сделав его бесконечным

@param Range       Диапазон для удаления начала

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | out, reference | — |

`` /Script/SequencerScripting.SequencerScriptingRangeExtensions:RemoveStart ``

## `` SequencerScriptingRangeExtensions:SetEndFrame ``

Задать кадр окончания для указанного диапазона. Истолковывается как первый кадр в последовательности за пределами диапазона.

@param Range       Диапазон для задания концовки

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | out, reference | — |
| `` End `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.SequencerScriptingRangeExtensions:SetEndFrame ``

## `` SequencerScriptingRangeExtensions:SetEndSeconds ``

Установить время окончания для указанного диапазона в секундах. Истолковывается как первое время за пределами диапазона.

@param Range       Диапазон для установления конца

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | out, reference | — |
| `` End `` | `` float `` | — | — |

`` /Script/SequencerScripting.SequencerScriptingRangeExtensions:SetEndSeconds ``

## `` SequencerScriptingRangeExtensions:SetStartFrame ``

Установить начальный кадр для указанного диапазона. Интерпретируется как первый допустимый кадр в пределах диапазона.

@param Range       Диапазон для установки начального элемента

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | out, reference | — |
| `` Start `` | `` int32 `` | — | — |

`` /Script/SequencerScripting.SequencerScriptingRangeExtensions:SetStartFrame ``

## `` SequencerScriptingRangeExtensions:SetStartSeconds ``

Установить начальное время для указанного диапазона в секундах. Интерпретируется как первое допустимое время в пределах диапазона.

@param Range       Диапазон для установки начального элемента

Результат — `` void ``.

Категория — Sequencer|Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Range `` | `` FSequencerScriptingRange `` | out, reference | — |
| `` Start `` | `` float `` | — | — |

`` /Script/SequencerScripting.SequencerScriptingRangeExtensions:SetStartSeconds ``

