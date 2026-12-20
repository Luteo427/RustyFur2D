# DaySequence

[Все модули](README.md)

## `` DaySequenceActor:ContainsDaySequence ``

Возвращает значение true, если на заданную InDaySequence даётся ссылка любой записью в свойстве карты DaySequences.

@param InDaySequence Искомая последовательность
@return Принимает значение true, если InDaySequence существует в карте DaySequences.

`` /Script/DaySequence.DaySequenceActor:ContainsDaySequence ``

## `` DaySequenceActor:GetApparentTimeOfDay ``

Получить текущее время суток по солнцу в часах.
Оно отличается от фактического времени суток тем, что на него влияют статичное время и кривая интерполяции дневного интервала.

@return Возвращает значение с плавающей запятой, время в часах

`` /Script/DaySequence.DaySequenceActor:GetApparentTimeOfDay ``

## `` DaySequenceActor:GetDayLength ``

Получить длительность каждого дня в часах.

@return число с плавающей запятой, время в часах.

`` /Script/DaySequence.DaySequenceActor:GetDayLength ``

## `` DaySequenceActor:GetInitialTimeOfDay ``

Получить начальное время суток в часах.

@return число с плавающей запятой, время в часах

`` /Script/DaySequence.DaySequenceActor:GetInitialTimeOfDay ``

## `` DaySequenceActor:GetPlayRate ``

Получает скорость воспроизведения дневного цикла в среде выполнения. Всегда равна 1 в мирах редактора.

@return Возвращает текущую скорость воспроизведения.

`` /Script/DaySequence.DaySequenceActor:GetPlayRate ``

## `` DaySequenceActor:GetStaticTimeOfDay ``

Получить статичное (фиксированное) время суток этого актора смены времени суток или GetTimeOfDay(), если у него его нет

`` /Script/DaySequence.DaySequenceActor:GetStaticTimeOfDay ``

## `` DaySequenceActor:GetTimeOfDay ``

Получить текущее время суток в часах.

@return число с плавающей запятой, время в часах

`` /Script/DaySequence.DaySequenceActor:GetTimeOfDay ``

## `` DaySequenceActor:GetTimeOfDayPreview ``

@return время предпросмотра в часах.

`` /Script/DaySequence.DaySequenceActor:GetTimeOfDayPreview ``

## `` DaySequenceActor:GetTimePerCycle ``

Получить продолжительность каждого дневного цикла в часах, предполагая, что PlayRate равна 1,0

@return Возвращает время в часах в виде числа с плавающей запятой

`` /Script/DaySequence.DaySequenceActor:GetTimePerCycle ``

## `` DaySequenceActor:HasStaticTimeOfDay ``

Проверить, имеет ли этот актор последовательности дней статичное (фиксированное) время суток

`` /Script/DaySequence.DaySequenceActor:HasStaticTimeOfDay ``

## `` DaySequenceActor:IsPaused ``

@return true, если последовательность приостановлена.

`` /Script/DaySequence.DaySequenceActor:IsPaused ``

## `` DaySequenceActor:IsPlaying ``

@return true, если последовательность воспроизводится.

`` /Script/DaySequence.DaySequenceActor:IsPlaying ``

## `` DaySequenceActor:Pause ``

Приостановить воспроизведение последовательности.

`` /Script/DaySequence.DaySequenceActor:Pause ``

## `` DaySequenceActor:Play ``

Возобновить воспроизведение последовательности.

`` /Script/DaySequence.DaySequenceActor:Play ``

## `` DaySequenceActor:SetPlayRate ``

Задаёт скорость воспроизведения дневного цикла в среде выполнения.
При значении 2,0 скорость дневного цикла будет вдвое меньше значения времени на цикл.

@param NewRate Новая скорость воспроизведения.

`` /Script/DaySequence.DaySequenceActor:SetPlayRate ``

## `` DaySequenceActor:SetReplicatePlayback ``

Устанавливает, копировать или нет воспроизведение для этого актора

`` /Script/DaySequence.DaySequenceActor:SetReplicatePlayback ``

## `` DaySequenceActor:SetTimeOfDay ``

Задать текущее время суток в часах (только на сервере).

@param InHours Время суток в часах

`` /Script/DaySequence.DaySequenceActor:SetTimeOfDay ``

## `` DaySequenceActor:SetTimeOfDayPreview ``

Задать TimeOfDayPreview и транслировать событие.
@param InHours Время предпросмотра задаётся в часах.

`` /Script/DaySequence.DaySequenceActor:SetTimeOfDayPreview ``

## `` DaySequenceActor:StartDaySequenceUpdateTimer ``

Запускает таймер, транслирующий OnDaySequenceUpdate при приостановке проигрывателя последовательностей.

`` /Script/DaySequence.DaySequenceActor:StartDaySequenceUpdateTimer ``

## `` DaySequenceActor:StopDaySequenceUpdateTimer ``

Останавливает таймер, запущенный DaySequenceUpdateTimerHandle.

`` /Script/DaySequence.DaySequenceActor:StopDaySequenceUpdateTimer ``

## `` DaySequenceConditionTag:BroadcastOnConditionValueChanged ``

Производные классы должны вызывать эту функцию, чтобы уведомить средства прослушивания о том, что основное условие могло измениться.
Это вызовет трансляцию только в том случае, если функция Evaluate() вернёт значение, отличное от того, которое было получено при последнем вызове этой функции.

`` /Script/DaySequence.DaySequenceConditionTag:BroadcastOnConditionValueChanged ``

## `` DaySequenceConditionTag:Evaluate ``

Рассчитывает предварительно сконфигурированное логическое условие.

`` /Script/DaySequence.DaySequenceConditionTag:Evaluate ``

## `` DaySequenceConditionTag:SetupOnConditionValueChanged ``

Производные классы должны переопределять эту функцию, если рассчитываемое условие
связано с внешними делегатами, транслируемыми во время возможного изменения условия.
Это нужно для привязки BroadcastOnConditionValueChanged ко всем актуальным внешним делегатам, чтобы
распространять трансляции, уведомляя пользователей о необходимости перерасчёта этого условия.

`` /Script/DaySequence.DaySequenceConditionTag:SetupOnConditionValueChanged ``

## `` DaySequenceDirector:GetBoundActor ``

Разрешает первую допустимую привязку актора внутри этой подпоследовательности, которая относится к указанному идентификатору.
@note: ObjectBinding создаётся из той же последовательности, что и владеющая последовательность этого Sequence Director (см. узел GetSequenceBinding).

@param ObjectBinding Идентификатор привязки объекта внутри этой подпоследовательности или одного из её дочерних элементов для разрешения

`` /Script/DaySequence.DaySequenceDirector:GetBoundActor ``

## `` DaySequenceDirector:GetBoundActors ``

Устраняет проблемы привязки актора внутри подпоследовательности, связанные с указанным идентификатором.
@note: ObjectBinding создаётся из той же последовательности, что и владеющая последовательность этого Sequence Director (см. узел GetSequenceBinding).

@param ObjectBinding Идентификатор привязки объекта внутри этой подпоследовательности или её дочерних элементов, в которых устраняются проблемы

`` /Script/DaySequence.DaySequenceDirector:GetBoundActors ``

## `` DaySequenceDirector:GetBoundObject ``

Разрешает первую допустимую привязку внутри этой подпоследовательности, которая относится к указанному идентификатору.
@note: ObjectBinding создаётся из той же последовательности, что и владеющая последовательность этого Sequence Director (см. узел GetSequenceBinding).

@param ObjectBinding Идентификатор привязки объекта внутри этой подпоследовательности или одного из её дочерних элементов для разрешения

`` /Script/DaySequence.DaySequenceDirector:GetBoundObject ``

## `` DaySequenceDirector:GetBoundObjects ``

Разрешает привязки внутри этой подпоследовательности, которые относятся к указанному идентификатору.
@note: ObjectBinding создаётся из той же последовательности, что и владеющая последовательность этого Sequence Director (см. узел GetSequenceBinding).

@param ObjectBinding Идентификатор привязки объекта внутри этой подпоследовательности или одного из её дочерних элементов для разрешения

`` /Script/DaySequence.DaySequenceDirector:GetBoundObjects ``

## `` DaySequenceDirector:GetCurrentTime ``

Получить текущее время для дочерней последовательности этого директора (или корневой последовательности, если это директор корневой последовательности)
@return Текущее положение воспроизведения последовательности этого директора

`` /Script/DaySequence.DaySequenceDirector:GetCurrentTime ``

## `` DaySequenceDirector:GetRootSequenceTime ``

Получить текущее время для крайней внешней (корневой) последовательности
@return Текущее положение воспроизведения корневой последовательности

`` /Script/DaySequence.DaySequenceDirector:GetRootSequenceTime ``

## `` DaySequenceDirector:GetSequence ``

Получить текущую последовательность, в которой воспроизводится эта схема режиссёра

`` /Script/DaySequence.DaySequenceDirector:GetSequence ``

## `` DaySequenceDirector:OnCreated ``

Вызывается при создании данного директора

`` /Script/DaySequence.DaySequenceDirector:OnCreated ``

## `` DaySequenceModifierComponent:BindToDaySequenceActor ``

Привязать этот компонент к указанному актору смены дня и ночи.
Не будет добавлять наши переопределения во вложенную последовательность до вызова EnableModifier.

`` /Script/DaySequence.DaySequenceModifierComponent:BindToDaySequenceActor ``

## `` DaySequenceModifierComponent:DisableComponent ``

Отключить компонент.
Удаляет подчинённую последовательность из корневой последовательности (если настроена).

`` /Script/DaySequence.DaySequenceModifierComponent:DisableComponent ``

## `` DaySequenceModifierComponent:EnableComponent ``

Включить этот компонент

`` /Script/DaySequence.DaySequenceModifierComponent:EnableComponent ``

## `` DaySequenceModifierComponent:GetBlendWeight ``

Получить текущий вес смешивания.

`` /Script/DaySequence.DaySequenceModifierComponent:GetBlendWeight ``

## `` DaySequenceModifierComponent:ReinitializeSubSequences ``

Перестраивает подразделы этого компонента в корневой последовательности из текущих UserDaySequence/DaySequenceCollections.
Вызвать после обмена ресурсами коллекции в среде выполнения.

`` /Script/DaySequence.DaySequenceModifierComponent:ReinitializeSubSequences ``

## `` DaySequenceModifierComponent:SetBlendTarget ``

Задаёт целевое значение смешивания, которое будет использоваться в режиме области.

`` /Script/DaySequence.DaySequenceModifierComponent:SetBlendTarget ``

## `` DaySequenceModifierComponent:UnbindFromDaySequenceActor ``

Отвязать этот компонент от актора смены дня и ночи, если допустимо.
Удаляет подчинённую последовательность из корневой последовательности (если настроена).

`` /Script/DaySequence.DaySequenceModifierComponent:UnbindFromDaySequenceActor ``

## `` DaySequencePlayer:GetBoundObjects ``

Получить все объекты, привязанные в настоящее время к указанному идентификатору привязки

`` /Script/DaySequence.DaySequencePlayer:GetBoundObjects ``

## `` DaySequencePlayer:GetCompletionModeOverride ``

Получить состояние переопределения режима завершения

`` /Script/DaySequence.DaySequencePlayer:GetCompletionModeOverride ``

## `` DaySequencePlayer:GetCurrentNumLoops ``

Возвращает количество раз, когда эта последовательность была зациклена

`` /Script/DaySequence.DaySequencePlayer:GetCurrentNumLoops ``

## `` DaySequencePlayer:GetDisableCameraCuts ``

Включает или отключает переключения камеры

`` /Script/DaySequence.DaySequencePlayer:GetDisableCameraCuts ``

## `` DaySequencePlayer:GetEndTime ``

Получить смещение в пределах порядка воспроизведения уровня для завершения воспроизведения

`` /Script/DaySequence.DaySequencePlayer:GetEndTime ``

## `` DaySequencePlayer:GetFrameDuration ``

Получить длительность этой последовательности в кадрах

`` /Script/DaySequence.DaySequencePlayer:GetFrameDuration ``

## `` DaySequencePlayer:GetFrameRate ``

Получить частоту отображения этой последовательности.

`` /Script/DaySequence.DaySequencePlayer:GetFrameRate ``

## `` DaySequencePlayer:GetObjectBindings ``

Получить привязки объекта для запрошенного объекта

`` /Script/DaySequence.DaySequencePlayer:GetObjectBindings ``

## `` DaySequencePlayer:GetPlayRate ``

Получить скорость воспроизведения этого проигрывателя.

`` /Script/DaySequence.DaySequencePlayer:GetPlayRate ``

## `` DaySequencePlayer:GetSequence ``

Получить доступ к последовательности, воспроизводимой этим игроком
@return последовательность, назначенная в данный момент этому игроку

`` /Script/DaySequence.DaySequencePlayer:GetSequence ``

## `` DaySequencePlayer:GetSequenceName ``

Получить название последовательности, которую воспроизводит этот проигрыватель
@param bAddClientInfo  Если true, добавить индекс клиента при работе в качестве клиента
@return название последовательности или None, если последовательность не задана

`` /Script/DaySequence.DaySequencePlayer:GetSequenceName ``

## `` DaySequencePlayer:GetStartTime ``

Получить смещение в пределах порядка воспроизведения уровня для запуска воспроизведения

`` /Script/DaySequence.DaySequencePlayer:GetStartTime ``

## `` DaySequencePlayer:GoToEndAndStop ``

Перейти в конец последовательности и остановиться. Соответствует правилам секции \'По завершении\'.

`` /Script/DaySequence.DaySequencePlayer:GoToEndAndStop ``

## `` DaySequencePlayer:IsPaused ``

Проверяет, приостановлена последовательность или нет.

`` /Script/DaySequence.DaySequencePlayer:IsPaused ``

## `` DaySequencePlayer:IsPlaying ``

Проверить активность воспроизведения последовательности.

`` /Script/DaySequence.DaySequencePlayer:IsPlaying ``

## `` DaySequencePlayer:Play ``

Запускает воспроизведение вперёд с текущего положения указателя времени, используя текущую скорость воспроизведения.

`` /Script/DaySequence.DaySequencePlayer:Play ``

## `` DaySequencePlayer:PlayLooping ``

Начать воспроизведение с текущей позиции указателя времени, зацикливая указанное количество раз.
@param NumLoops — количество воспроизводимых циклов. –1 — бесконечное зацикливание.

`` /Script/DaySequence.DaySequencePlayer:PlayLooping ``

## `` DaySequencePlayer:RPC_ExplicitServerUpdateEvent ``

Вызывается на сервере при явном изменении времени одним из методов (Play|Jump|Scrub)To

`` /Script/DaySequence.DaySequencePlayer:RPC_ExplicitServerUpdateEvent ``

## `` DaySequencePlayer:RPC_OnFinishPlaybackEvent ``

Вызывается на сервере по завершении воспроизведения. Может привести к остановке или приостановке.

`` /Script/DaySequence.DaySequencePlayer:RPC_OnFinishPlaybackEvent ``

## `` DaySequencePlayer:RPC_OnPlayRateChanged ``

Вызывается на сервере при изменении PlaybackSettings.PlayRate, после чего клиенты могут сбросить образцы времени сервера.

`` /Script/DaySequence.DaySequencePlayer:RPC_OnPlayRateChanged ``

## `` DaySequencePlayer:RPC_OnStopEvent ``

Вызывается на сервере при вызове Stop(), с тем чтобы отличать остановки от пауз.

`` /Script/DaySequence.DaySequencePlayer:RPC_OnStopEvent ``

## `` DaySequencePlayer:RemoveWeight ``

Удаляет назначенный ранее вес

`` /Script/DaySequence.DaySequencePlayer:RemoveWeight ``

## `` DaySequencePlayer:RequestInvalidateBinding ``

Делает недействительной заданную привязку, вызывая её повторную доставку. Это может быть полезно, если требуется повторно вызвать код разрешения некоторых настраиваемых привязок.

`` /Script/DaySequence.DaySequencePlayer:RequestInvalidateBinding ``

## `` DaySequencePlayer:Scrub ``

Прокрутка воспроизведения

`` /Script/DaySequence.DaySequencePlayer:Scrub ``

## `` DaySequencePlayer:SetCompletionModeOverride ``

Задать состояние переопределения режима завершения. Обратите внимание, что установка состояния принудительного восстановления вступит в силу, только если воспроизведение последовательности ещё не началось

`` /Script/DaySequence.DaySequencePlayer:SetCompletionModeOverride ``

## `` DaySequencePlayer:SetDisableCameraCuts ``

Включает или отключает переключения камеры

`` /Script/DaySequence.DaySequencePlayer:SetDisableCameraCuts ``

## `` DaySequencePlayer:SetFrameRange ``

Установить допустимый диапазон воспроизведения для этой последовательности, определяемый номером начального кадра (в кадре воспроизведения плеера этой последовательности) и длительностью количества кадров

@param StartFrame      Номер кадра, с которого начинается воспроизведение последовательности
@param Duration        Количество кадров для воспроизведения

`` /Script/DaySequence.DaySequencePlayer:SetFrameRange ``

## `` DaySequencePlayer:SetFrameRate ``

Задаёт частоту кадров, с которой должно выполняться воспроизведение в этом плеере, при этом все номера кадров будут находиться в указанном пространстве времени

`` /Script/DaySequence.DaySequencePlayer:SetFrameRate ``

## `` DaySequencePlayer:SetPlayRate ``

Задать скорость воспроизведения данного плеера. При отрицательных значениях анимация будет воспроизводиться в обратном порядке.
@param PlayRate — Новая скорость воспроизведения анимации.

`` /Script/DaySequence.DaySequencePlayer:SetPlayRate ``

## `` DaySequencePlayer:SetWeight ``

Установить вручную вес, который будет умножаться на все смешиваемые элементы в этой последовательности
@note Рекомендуется указывать вес от 0 до 1, хотя это не является обязательным
@note Рекомендуется, чтобы либо для параметра FMovieSceneSequencePlaybackSettings::DynamicWeighting было установлено значение true для этого плеера, либо ресурс, который воспроизводится, должен быть настроен на включение динамического веса во избежание нежелательного поведения

@param InWeight    Вес для применения ко всем элементам в этой последовательности

`` /Script/DaySequence.DaySequencePlayer:SetWeight ``

## `` DaySequencePlayer:Stop ``

Остановить воспроизведение и переместить курсор в конец (или начало для обратного воспроизведения) последовательности.

`` /Script/DaySequence.DaySequencePlayer:Stop ``

## `` DaySequencePlayer:StopAtCurrentTime ``

Остановить воспроизведение, не перемещая курсор.

`` /Script/DaySequence.DaySequencePlayer:StopAtCurrentTime ``

## `` DaySequenceStaticTimeContributor:BindToDaySequenceActor ``

Начать вносить статическое время в указанный актор.

`` /Script/DaySequence.DaySequenceStaticTimeContributor:BindToDaySequenceActor ``

## `` DaySequenceStaticTimeContributor:UnbindFromDaySequenceActor ``

Перестать использовать статическое время.

`` /Script/DaySequence.DaySequenceStaticTimeContributor:UnbindFromDaySequenceActor ``

## `` ProceduralDaySequenceBuilder:AddBoolOverride ``

Создание опорного кадра:

`` /Script/DaySequence.ProceduralDaySequenceBuilder:AddBoolOverride ``

## `` ProceduralDaySequenceBuilder:ClearKeys ``

Удаление опорного кадра:

`` /Script/DaySequence.ProceduralDaySequenceBuilder:ClearKeys ``

## `` ProceduralDaySequenceBuilder:Initialize ``

Инициализировать процедурную последовательность и задать TargetActor для этого конструктора.

@param InActor Целевой DaySequenceActor, который будет анимирован при помощи сгенерированной последовательности.
@param InitialSequence Необязательная последовательность, с которой этот конструктор может работать вместо выделения новой последовательности.
@param bClearInitialSequence Если true, вызывает ClearKeys().
@return Последовательность, которая будет изменена при вызове функций SetActiveBoundObject и Add*Key(s).

`` /Script/DaySequence.ProceduralDaySequenceBuilder:Initialize ``

## `` ProceduralDaySequenceBuilder:IsInitialized ``

Возвращает true, если инициализация была вызвана с допустимым актором.

`` /Script/DaySequence.ProceduralDaySequenceBuilder:IsInitialized ``

## `` ProceduralDaySequenceBuilder:SetActiveBoundObject ``

Подготовить конструктор к добавлению свойств анимации ключей в InObject.

`` /Script/DaySequence.ProceduralDaySequenceBuilder:SetActiveBoundObject ``

