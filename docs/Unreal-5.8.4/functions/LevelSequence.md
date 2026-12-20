# LevelSequence

[Все модули](README.md)

## `` LevelSequence:CopyMetaData ``

Копировать указанные метаданные в этот видеоряд, перезаписывая любые существующие метаданные того же типа.
Метаданные могут реализовать интерфейс ILevelSequenceMetaData для взаимодействия с функциональностью по умолчанию объекта ULevelSequence.
@param InMetaData — Существующий объект метаданных, который вы хотите скопировать в этот видеоряд.
@return Новый скопированный экземпляр метаданных, который теперь существует в этой последовательности.

Результат — `` UObject* ``.

Категория — Level Sequence.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InMetaData `` | `` UObject* `` | — | — |

`` /Script/LevelSequence.LevelSequence:CopyMetaData ``

## `` LevelSequence:FindMetaDataByClass ``

Найти метаданные определённого типа для данного экземпляра видеоряда.
@param InClass — Класс, для которого следует найти объект метаданных.
@return Экземпляр этого класса, если он уже существует как метаданные в этом видеоряде, в противном случае — null.

Результат — `` UObject* ``.

Категория — Level Sequence.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InClass `` | `` TSubclassOf<UObject> `` | — | — |

`` /Script/LevelSequence.LevelSequence:FindMetaDataByClass ``

## `` LevelSequence:FindOrAddMetaDataByClass ``

Найти метаданные определённого типа для данного экземпляра видеоряда и добавить, если они ещё не существуют.
@param InClass — Класс, для которого следует найти или создать объект метаданных.
@return Экземпляр этого класса как метаданные в этом видеоряде.

Результат — `` UObject* ``.

Категория — Level Sequence.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InClass `` | `` TSubclassOf<UObject> `` | — | — |

`` /Script/LevelSequence.LevelSequence:FindOrAddMetaDataByClass ``

## `` LevelSequence:RemoveMetaDataByClass ``

Удалить метаданные определённого типа для этого экземпляра видеоряда, если они существуют
@param InClass — Тип класса, для которого вы хотите удалить метаданные

Результат — `` void ``.

Категория — Level Sequence.

Флаги — Final, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InClass `` | `` TSubclassOf<UObject> `` | — | — |

`` /Script/LevelSequence.LevelSequence:RemoveMetaDataByClass ``

## `` LevelSequenceActor:AddBinding ``

Добавляет указанный актор в переопределённые привязки для указанного идентификатора привязки, при этом допускается сохранение привязок, определённых в ресурсе порядка воспроизведения уровня.

@param Binding Изменяемая привязка
@param Actor Актор для привязки
@param bAllowBindingsFromAsset При значении false новые привязки, предоставляемые здесь, заменят привязки, установленные в ресурсе порядка воспроизведения уровня. Это значит, что исходный объект, анимированный с помощью
                                                               Sequencer, больше не будет анимирован. Привязки, установленные на временные акторы, не будут создаваться при значении false. Если true, новые привязки будут добавлены
                                                               к установленным в пользовательском интерфейсе Sequencer. Эта функция не изменяет исходный ресурс.

Результат — `` void ``.

Категория — Sequencer|Player|Bindings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Binding `` | `` FMovieSceneObjectBindingID `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |
| `` bAllowBindingsFromAsset `` | `` bool `` | — | `` false `` |

`` /Script/LevelSequence.LevelSequenceActor:AddBinding ``

## `` LevelSequenceActor:AddBindingByTag ``

Привязывает актор ко всем привязкам с указанным названием в этой последовательности. Не удаляет существующие привязки, которые были установлены через этот API. Привязки объектов могут быть помечены в пользовательском интерфейсе последовательности с помощью правой кнопки мыши -> Метки… на привязке объекта в дереве.

@param BindingTag  Уникальное название тега для поиска привязок
@param Actor        Актор для назначения всех привязок с заданным тегом
@param bAllowBindingsFromAsset При значении false новые привязки, предоставляемые здесь, заменят привязки, установленные в ресурсе видеоряда уровня. Это значит, что исходный объект, анимированный с помощью
                                                               Sequencer, больше не будет анимирован. Привязки, установленные на создаваемые объекты, не будут создаваться при значении false. Если true, новые привязки будут добавлены
                                                               к установленным в интерфейсе Sequencer. Эта функция не изменяет исходный ресурс.

Результат — `` void ``.

Категория — Sequencer|Player|Bindings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BindingTag `` | `` FName `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |
| `` bAllowBindingsFromAsset `` | `` bool `` | — | `` false `` |

`` /Script/LevelSequence.LevelSequenceActor:AddBindingByTag ``

## `` LevelSequenceActor:FindNamedBinding ``

Получить первую привязку объекта, которая была помечена указанным названием

Результат — `` FMovieSceneObjectBindingID ``.

Категория — Sequencer|Player|Bindings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Tag `` | `` FName `` | — | — |

`` /Script/LevelSequence.LevelSequenceActor:FindNamedBinding ``

## `` LevelSequenceActor:FindNamedBindings ``

Получить все привязки, которые помечены заданным названием

@param Tag  Уникальное название тега для поиска привязок. Привязки объектов могут быть помечены в интерфейсе последовательности путём "ПКМ -> Метки..." на привязке объекта в дереве.
@return Массив, содержащий все привязки с этим названием тега, в том числе пустые.

Результат — `` TArray<FMovieSceneObjectBindingID> ``.

Категория — Sequencer|Player|Bindings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Tag `` | `` FName `` | — | — |

`` /Script/LevelSequence.LevelSequenceActor:FindNamedBindings ``

## `` LevelSequenceActor:GetSequence ``

Получить видеоряд, который воспроизводит этот актор.

@return Возвращает видеоряд или nullptr, если он не назначен или не может быть загружен.
@see См. SetSequence

Результат — `` ULevelSequence* ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/LevelSequence.LevelSequenceActor:GetSequence ``

## `` LevelSequenceActor:GetSequencePlayer ``

Доступ к проигрывателю последовательности этого актора или значение None, если он ещё не инициализирован

Результат — `` ULevelSequencePlayer* ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/LevelSequence.LevelSequenceActor:GetSequencePlayer ``

## `` LevelSequenceActor:HideBurnin ``

Скрыть текст

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelSequence.LevelSequenceActor:HideBurnin ``

## `` LevelSequenceActor:OnLevelSequenceLoaded__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Public, Delegate.

`` /Script/LevelSequence.LevelSequenceActor:OnLevelSequenceLoaded__DelegateSignature ``

## `` LevelSequenceActor:RemoveBinding ``

Удаляет указанного актора из массива акторов указанной привязки

Результат — `` void ``.

Категория — Sequencer|Player|Bindings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Binding `` | `` FMovieSceneObjectBindingID `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/LevelSequence.LevelSequenceActor:RemoveBinding ``

## `` LevelSequenceActor:RemoveBindingByTag ``

Удаляет указанного актора из массива акторов указанной привязки

Результат — `` void ``.

Категория — Sequencer|Player|Bindings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Tag `` | `` FName `` | — | — |
| `` Actor `` | `` AActor* `` | — | — |

`` /Script/LevelSequence.LevelSequenceActor:RemoveBindingByTag ``

## `` LevelSequenceActor:ResetBinding ``

Сбрасывает указанную привязку на значение по умолчанию, заданное ресурсом видеоряда

Результат — `` void ``.

Категория — Sequencer|Player|Bindings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Binding `` | `` FMovieSceneObjectBindingID `` | — | — |

`` /Script/LevelSequence.LevelSequenceActor:ResetBinding ``

## `` LevelSequenceActor:ResetBindings ``

Сбрасывает все переопределённые привязки на значения по умолчанию, заданные ресурсом видеоряда

Результат — `` void ``.

Категория — Sequencer|Player|Bindings.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelSequence.LevelSequenceActor:ResetBindings ``

## `` LevelSequenceActor:SetBinding ``

Переопределяет указанную привязку на указанные акторы, при этом допускается сохранение привязок, определённых в ресурсе порядка воспроизведения уровня.

@param Binding Изменяемая привязка
@param Actors Акторы для привязки
@param bAllowBindingsFromAsset При значении false новые привязки, предоставляемые здесь, заменят привязки, установленные в ресурсе порядка воспроизведения уровня. Это значит, что исходный объект, анимированный с помощью
                                                               Sequencer, больше не будет анимирован. Привязки, установленные на временные акторы, не будут создаваться при значении false. При значении true новые привязки будут добавлены
                                                               к установленным в пользовательском интерфейсе Sequencer. Эта функция не изменяет исходный ресурс.

Результат — `` void ``.

Категория — Sequencer|Player|Bindings.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` Binding `` | `` FMovieSceneObjectBindingID `` | — | — |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` bAllowBindingsFromAsset `` | `` bool `` | — | `` false `` |

`` /Script/LevelSequence.LevelSequenceActor:SetBinding ``

## `` LevelSequenceActor:SetBindingByTag ``

Назначает набор акторов всем привязкам с указанным названием в этой последовательности. Привязки объектов могут быть помечены в интерфейсе последовательности путём "ПКМ -> Метки..." на привязке объекта в дереве.

@param BindingTag  Уникальное название тега для поиска привязок
@param Actors        Акторы для назначения всем привязкам с заданным тегом
@param bAllowBindingsFromAsset Если false, новые привязки, предоставляемые здесь, заменят привязки, установленные в ресурсе последовательности воспроизведения уровня. Это значит, что исходный объект, анимированный с помощью
                                                               Sequencer, больше не будет анимирован. Привязки, установленные на временные акторы, не будут создаваться при значении false. Если true, новые привязки будут добавлены
                                                               к установленным в интерфейсе Sequencer. Эта функция не изменяет исходный ресурс.

Результат — `` void ``.

Категория — Sequencer|Player|Bindings.

Флаги — Final, RequiredAPI, Native, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` BindingTag `` | `` FName `` | — | — |
| `` Actors `` | `` TArray<AActor*> `` | out, reference, const | — |
| `` bAllowBindingsFromAsset `` | `` bool `` | — | `` false `` |

`` /Script/LevelSequence.LevelSequenceActor:SetBindingByTag ``

## `` LevelSequenceActor:SetReplicatePlayback ``

Устанавливает, копировать или нет воспроизведение для этого актора

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ReplicatePlayback `` | `` bool `` | — | — |

`` /Script/LevelSequence.LevelSequenceActor:SetReplicatePlayback ``

## `` LevelSequenceActor:SetSequence ``

Установить видеоряд, который воспроизводит этот актор.

@param InSequence Объект последовательности для установки.
@see См. GetSequence

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSequence `` | `` ULevelSequence* `` | — | — |

`` /Script/LevelSequence.LevelSequenceActor:SetSequence ``

## `` LevelSequenceActor:ShowBurnin ``

Показывать текст

Результат — `` void ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelSequence.LevelSequenceActor:ShowBurnin ``

## `` LevelSequenceBurnIn:GetSettingsClass ``

Получить класс настроек для использования в этом вшитом элементе

Результат — `` TSubclassOf<ULevelSequenceBurnInInitSettings> ``.

Категория — Burn In.

Флаги — RequiredAPI, Native, Event, Public, BlueprintEvent, Const.

`` /Script/LevelSequence.LevelSequenceBurnIn:GetSettingsClass ``

## `` LevelSequenceBurnIn:SetSettings ``

Вызывается, когда этот текст получает свои настройки

Результат — `` void ``.

Категория — Burn In.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InSettings `` | `` UObject* `` | — | — |

`` /Script/LevelSequence.LevelSequenceBurnIn:SetSettings ``

## `` LevelSequenceBurnInOptions:SetBurnIn ``

Загружает путь к указанному классу и инициализирует экземпляр, а затем сохраняет его в настройках.

Результат — `` void ``.

Категория — General.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InBurnInClass `` | `` FSoftClassPath `` | — | — |

`` /Script/LevelSequence.LevelSequenceBurnInOptions:SetBurnIn ``

## `` LevelSequenceDirector:GetBoundActor ``

Разрешает первую допустимую привязку актора внутри этой подпоследовательности, которая относится к указанному идентификатору.
@note: ObjectBinding создаётся из той же последовательности, что и владеющая последовательность этого Sequence Director (см. узел GetSequenceBinding).

@param ObjectBinding Идентификатор привязки объекта внутри этой подпоследовательности или одного из её дочерних элементов для разрешения

Результат — `` AActor* ``.

Категория — Sequencer|Director.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneObjectBindingID `` | — | — |

`` /Script/LevelSequence.LevelSequenceDirector:GetBoundActor ``

## `` LevelSequenceDirector:GetBoundActors ``

Устраняет проблемы привязки актора внутри подпоследовательности, связанные с указанным идентификатором.
@note: ObjectBinding создаётся из той же последовательности, что и владеющая последовательность этого Sequence Director (см. узел GetSequenceBinding).

@param ObjectBinding Идентификатор привязки объекта внутри этой подпоследовательности или её дочерних элементов, в которых устраняются проблемы

Результат — `` TArray<AActor*> ``.

Категория — Sequencer|Director.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneObjectBindingID `` | — | — |

`` /Script/LevelSequence.LevelSequenceDirector:GetBoundActors ``

## `` LevelSequenceDirector:GetBoundObject ``

Разрешает первую допустимую привязку внутри этой подпоследовательности, которая относится к указанному идентификатору.
@note: ObjectBinding создаётся из той же последовательности, что и владеющая последовательность этого Sequence Director (см. узел GetSequenceBinding).

@param ObjectBinding Идентификатор привязки объекта внутри этой подпоследовательности или одного из её дочерних элементов для разрешения

Результат — `` UObject* ``.

Категория — Sequencer|Director.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneObjectBindingID `` | — | — |

`` /Script/LevelSequence.LevelSequenceDirector:GetBoundObject ``

## `` LevelSequenceDirector:GetBoundObjects ``

Разрешает привязки внутри этой подпоследовательности, которые относятся к указанному идентификатору.
@note: ObjectBinding создаётся из той же последовательности, что и владеющая последовательность этого Sequence Director (см. узел GetSequenceBinding).

@param ObjectBinding Идентификатор привязки объекта внутри этой подпоследовательности или одного из её дочерних элементов для разрешения

Результат — `` TArray<UObject*> ``.

Категория — Sequencer|Director.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` ObjectBinding `` | `` FMovieSceneObjectBindingID `` | — | — |

`` /Script/LevelSequence.LevelSequenceDirector:GetBoundObjects ``

## `` LevelSequenceDirector:GetCurrentTime ``

Получить текущее время для дочерней последовательности этого директора (или корневой последовательности, если это директор корневой последовательности)
@return Текущее положение воспроизведения последовательности этого директора

Результат — `` FQualifiedFrameTime ``.

Категория — Sequencer|Director.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/LevelSequence.LevelSequenceDirector:GetCurrentTime ``

## `` LevelSequenceDirector:GetRootSequenceCustomClock ``

@return Возвращает настраиваемые часы крайней внешней (корневой) последовательности

Результат — `` UMovieSceneClock* ``.

Категория — Sequencer|Director.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/LevelSequence.LevelSequenceDirector:GetRootSequenceCustomClock ``

## `` LevelSequenceDirector:GetRootSequenceTime ``

Получить текущее время для крайней внешней (корневой) последовательности
@return Текущее положение воспроизведения крайней внешней (корневой) последовательности

Результат — `` FQualifiedFrameTime ``.

Категория — Sequencer|Director.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/LevelSequence.LevelSequenceDirector:GetRootSequenceTime ``

## `` LevelSequenceDirector:GetSequence ``

Получить текущую последовательность, в которой воспроизводится эта схема режиссёра

Результат — `` UMovieSceneSequence* ``.

Категория — Sequencer|Director.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelSequence.LevelSequenceDirector:GetSequence ``

## `` LevelSequenceDirector:GetSequenceCustomClock ``

@return Возвращает настраиваемые часы этой последовательности схемы режиссёра

Результат — `` UMovieSceneClock* ``.

Категория — Sequencer|Director.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/LevelSequence.LevelSequenceDirector:GetSequenceCustomClock ``

## `` LevelSequenceDirector:OnCreated ``

Вызывается при создании данного директора

Результат — `` void ``.

Категория — Sequencer.

Флаги — RequiredAPI, Event, Public, BlueprintEvent.

`` /Script/LevelSequence.LevelSequenceDirector:OnCreated ``

## `` LevelSequenceMediaController:GetMediaComponent ``

Доступ к медиа-компоненту этого актора

Результат — `` UMediaComponent* ``.

Категория — Synchronization.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/LevelSequence.LevelSequenceMediaController:GetMediaComponent ``

## `` LevelSequenceMediaController:GetSequence ``

Доступ к актору видеоряда этого актора

Результат — `` ALevelSequenceActor* ``.

Категория — Synchronization.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/LevelSequence.LevelSequenceMediaController:GetSequence ``

## `` LevelSequenceMediaController:OnRep_ServerStartTimeSeconds ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — Final, RequiredAPI, Native, Private.

`` /Script/LevelSequence.LevelSequenceMediaController:OnRep_ServerStartTimeSeconds ``

## `` LevelSequenceMediaController:Play ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Категория — Synchronization.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

`` /Script/LevelSequence.LevelSequenceMediaController:Play ``

## `` LevelSequenceMediaController:SynchronizeToServer ``

Синхронизация последовательности и положения сервера при расхождении больше чем на указанное предельное значение

Результат — `` void ``.

Категория — Synchronization.

Флаги — Final, RequiredAPI, Native, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` DesyncThresholdSeconds `` | `` float `` | — | `` 2.000000 `` |

`` /Script/LevelSequence.LevelSequenceMediaController:SynchronizeToServer ``

## `` LevelSequencePlayer:CreateLevelSequencePlayer ``

Создать новый проигрыватель видеоряда.

@param WorldContextObject Объект контекста, из которого можно извлечь объект UWorld.
@param LevelSequence Видеоряд для воспроизведения.
@param Settings Желаемые настройки воспроизведения
@param OutActor Для воспроизведения этой последовательности создаётся актор видеоряда.

Результат — `` ULevelSequencePlayer* ``.

Категория — Sequencer|Player.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` WorldContextObject `` | `` UObject* `` | — | — |
| `` LevelSequence `` | `` ULevelSequence* `` | — | — |
| `` Settings `` | `` FMovieSceneSequencePlaybackSettings `` | — | — |
| `` OutActor `` | `` ALevelSequenceActor* `` | out | — |

`` /Script/LevelSequence.LevelSequencePlayer:CreateLevelSequencePlayer ``

## `` LevelSequencePlayer:GetActiveCameraComponent ``

Получить срез активной камеры

Результат — `` UCameraComponent* ``.

Категория — Sequencer|Player.

Флаги — Final, Native, Public, BlueprintCallable, BlueprintPure, Const.

`` /Script/LevelSequence.LevelSequencePlayer:GetActiveCameraComponent ``

## `` LevelSequenceShotMetaDataLibrary:ClearFavoriteRating ``

Очищает рейтинг избранного.

Результат — `` void ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | — | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:ClearFavoriteRating ``

## `` LevelSequenceShotMetaDataLibrary:ClearIsFlagged ``

Очищает флаг IsFlagged.

Результат — `` void ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | — | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:ClearIsFlagged ``

## `` LevelSequenceShotMetaDataLibrary:ClearIsNoGood ``

Очищает флаг IsNoGood.

Результат — `` void ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | — | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:ClearIsNoGood ``

## `` LevelSequenceShotMetaDataLibrary:ClearIsRecorded ``

Снять флаг IsRecorded.

Результат — `` void ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | — | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:ClearIsRecorded ``

## `` LevelSequenceShotMetaDataLibrary:ClearIsSubSequence ``

Снять флаг IsSubSequence.

Результат — `` void ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | — | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:ClearIsSubSequence ``

## `` LevelSequenceShotMetaDataLibrary:GetFavoriteRating ``

Получает рейтинг избранного. Рейтинг избранного отображается в виде количества звёзд, обычно от 1 до 3, если оценка выставлена.
@return Возвращает информацию том, было или нет значение задано пользователем.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | const | — |
| `` OutFavoriteRating `` | `` int32 `` | out | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:GetFavoriteRating ``

## `` LevelSequenceShotMetaDataLibrary:GetFavoriteRatingAssetTag ``

@return Возвращает тег ресурса для значения FavoriteRating.

Результат — `` FName ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:GetFavoriteRatingAssetTag ``

## `` LevelSequenceShotMetaDataLibrary:GetFavoriteRatingByAssetData ``

Получает рейтинг избранного. Рейтинг избранного отображается в виде количества звёзд, обычно от 1 до 3, если оценка выставлена.
@return Возвращает информацию том, было или нет значение задано пользователем.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |
| `` OutFavoriteRating `` | `` int32 `` | out | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:GetFavoriteRatingByAssetData ``

## `` LevelSequenceShotMetaDataLibrary:GetIsFlagged ``

Получает информацию о том, было это отмечено пользователем или нет.
@return Возвращает информацию том, было или нет значение задано пользователем.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | const | — |
| `` bOutIsFlagged `` | `` bool `` | out | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:GetIsFlagged ``

## `` LevelSequenceShotMetaDataLibrary:GetIsFlaggedAssetTag ``

@return Возвращает тег ресурса для значения IsFlagged.

Результат — `` FName ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:GetIsFlaggedAssetTag ``

## `` LevelSequenceShotMetaDataLibrary:GetIsFlaggedByAssetData ``

Получает информацию о том, было это отмечено пользователем или нет.
@return Возвращает информацию том, было или нет значение задано пользователем.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |
| `` bOutIsFlagged `` | `` bool `` | out | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:GetIsFlaggedByAssetData ``

## `` LevelSequenceShotMetaDataLibrary:GetIsNoGood ``

Получает информацию о том, отметил или нет пользователь этот эпизод как неудачный.
@return Возвращает информацию том, было или нет значение задано пользователем.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | const | — |
| `` bOutNoGood `` | `` bool `` | out | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:GetIsNoGood ``

## `` LevelSequenceShotMetaDataLibrary:GetIsNoGoodAssetTag ``

@return Возвращает тег ресурса для значения IsNoGood.

Результат — `` FName ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:GetIsNoGoodAssetTag ``

## `` LevelSequenceShotMetaDataLibrary:GetIsNoGoodByAssetData ``

Получает информацию о том, отметил или нет пользователь этот эпизод как неудачный.
@return Возвращает информацию том, было или нет значение задано пользователем.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |
| `` bOutNoGood `` | `` bool `` | out | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:GetIsNoGoodByAssetData ``

## `` LevelSequenceShotMetaDataLibrary:GetIsRecorded ``

Получает значение, указывающее, выполнена запись или нет.
@return Задано значение или нет.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | const | — |
| `` bOutIsRecorded `` | `` bool `` | out | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:GetIsRecorded ``

## `` LevelSequenceShotMetaDataLibrary:GetIsRecordedAssetTag ``

@return Тег ресурса для значения IsRecorded.

Результат — `` FName ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:GetIsRecordedAssetTag ``

## `` LevelSequenceShotMetaDataLibrary:GetIsRecordedByAssetData ``

Получает значение, указывающее, выполнена запись или нет.
@return Задано значение пользователем или нет.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |
| `` bOutIsRecorded `` | `` bool `` | out | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:GetIsRecordedByAssetData ``

## `` LevelSequenceShotMetaDataLibrary:GetIsSubSequence ``

Получает значение, указывающее, записана эта последовательность как подчинённая или нет.
@return Задано значение или нет.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | const | — |
| `` bOutIsSubSequence `` | `` bool `` | out | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:GetIsSubSequence ``

## `` LevelSequenceShotMetaDataLibrary:GetIsSubSequenceAssetTag ``

@return Тег ресурса для значения IsSubSequence.

Результат — `` FName ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:GetIsSubSequenceAssetTag ``

## `` LevelSequenceShotMetaDataLibrary:GetIsSubSequenceByAssetData ``

Получает значение, указывающее, записана эта последовательность как подчинённая или нет.
@return Задано значение пользователем или нет.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |
| `` bOutIsSubSequence `` | `` bool `` | out | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:GetIsSubSequenceByAssetData ``

## `` LevelSequenceShotMetaDataLibrary:HasFavoriteRating ``

@return Возвращает информацию о том, указывал пользователь когда-либо значение для этого свойства или нет.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | const | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:HasFavoriteRating ``

## `` LevelSequenceShotMetaDataLibrary:HasFavoriteRatingByAssetData ``

@return Возвращает информацию о том, указывал пользователь когда-либо значение для этого свойства или нет.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:HasFavoriteRatingByAssetData ``

## `` LevelSequenceShotMetaDataLibrary:HasIsFlagged ``

@return Возвращает информацию о том, указывал пользователь когда-либо значение для этого свойства или нет.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | const | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:HasIsFlagged ``

## `` LevelSequenceShotMetaDataLibrary:HasIsFlaggedByAssetData ``

@return Возвращает информацию о том, указывал пользователь когда-либо значение для этого свойства или нет.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:HasIsFlaggedByAssetData ``

## `` LevelSequenceShotMetaDataLibrary:HasIsNoGood ``

@return Возвращает информацию о том, указывал пользователь когда-либо значение для этого свойства или нет.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | const | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:HasIsNoGood ``

## `` LevelSequenceShotMetaDataLibrary:HasIsNoGoodByAssetData ``

@return Возвращает информацию о том, указывал пользователь когда-либо значение для этого свойства или нет.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:HasIsNoGoodByAssetData ``

## `` LevelSequenceShotMetaDataLibrary:HasIsRecorded ``

@return Задано или нет значение IsRecorded.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | const | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:HasIsRecorded ``

## `` LevelSequenceShotMetaDataLibrary:HasIsRecordedByAssetData ``

@return Указывал пользователь когда-либо значение для этого свойства или нет.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:HasIsRecordedByAssetData ``

## `` LevelSequenceShotMetaDataLibrary:HasIsSubSequence ``

@return Задано или нет значение IsSubSequence.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | const | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:HasIsSubSequence ``

## `` LevelSequenceShotMetaDataLibrary:HasIsSubSequenceByAssetData ``

@return Указывал пользователь когда-либо значение для этого свойства или нет.

Результат — `` bool ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, HasOutParms, BlueprintCallable, BlueprintPure.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InAssetData `` | `` FAssetData `` | out, reference, const | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:HasIsSubSequenceByAssetData ``

## `` LevelSequenceShotMetaDataLibrary:SetFavoriteRating ``

Задаёт рейтинг избранного. Рейтинг избранного отображается в виде количества звёзд, обычно от 1 до 3, если оценка выставлена.

Результат — `` void ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | — | — |
| `` InFavoriteRating `` | `` int32 `` | — | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:SetFavoriteRating ``

## `` LevelSequenceShotMetaDataLibrary:SetIsFlagged ``

Указывает, было или нет это отмечено пользователем.

Результат — `` void ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | — | — |
| `` bInIsFlagged `` | `` bool `` | — | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:SetIsFlagged ``

## `` LevelSequenceShotMetaDataLibrary:SetIsNoGood ``

Указывает, отметил или нет пользователь этот эпизод как неудачный.

Результат — `` void ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | — | — |
| `` bInIsNoGood `` | `` bool `` | — | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:SetIsNoGood ``

## `` LevelSequenceShotMetaDataLibrary:SetIsRecorded ``

Указывает, записана эта последовательность или нет.

Результат — `` void ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | — | — |
| `` bInIsRecorded `` | `` bool `` | — | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:SetIsRecorded ``

## `` LevelSequenceShotMetaDataLibrary:SetIsSubSequence ``

Указывает, является это последовательность подчинённой или нет.

Результат — `` void ``.

Категория — Level Sequence.

Флаги — Final, RequiredAPI, Native, Static, Public, BlueprintCallable.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` InLevelSequence `` | `` ULevelSequence* `` | — | — |
| `` bInIsSubSequence `` | `` bool `` | — | — |

`` /Script/LevelSequence.LevelSequenceShotMetaDataLibrary:SetIsSubSequence ``

## `` OnLevelSequencePlayerCameraCutEvent__DelegateSignature ``

В метаданных движка назначение этой функции не описано.

Результат — `` void ``.

Флаги — MulticastDelegate, Public, Delegate.

| Параметр | Тип отражения | Флаги параметра | Умолчание в метаданных |
| --- | --- | --- | --- |
| `` CameraComponent `` | `` UCameraComponent* `` | — | — |

`` /Script/LevelSequence.OnLevelSequencePlayerCameraCutEvent__DelegateSignature ``

