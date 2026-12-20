# ChaosMover

[Все модули](README.md)

## `` ChaosCharacterMoverComponent:CancelMovementSettingsOverrides ``

Кэшированные переопределения настроек режима
движения; если название не задано, будет применяться к текущему режиму

`` /Script/ChaosMover.ChaosCharacterMoverComponent:CancelMovementSettingsOverrides ``

## `` ChaosCharacterMoverComponent:Launch ``

Запустить персонажа с помощью импульса или скорости
Примечание: при этом запуск будет активирован, только если переход запуска реализован в текущем режиме перемещения

`` /Script/ChaosMover.ChaosCharacterMoverComponent:Launch ``

## `` ChaosCharacterMoverComponent:OverrideMovementSettings ``

Переопределить настройки режима движения в режиме
Если название не задано, будет применяться к текущему режиму

`` /Script/ChaosMover.ChaosCharacterMoverComponent:OverrideMovementSettings ``

## `` ChaosGroundMovementUtils:ComputeLocalGroundVelocity_Internal ``

Вычисляет локальную скорость в указанном положении объекта попадания относительно пола

`` /Script/ChaosMover.ChaosGroundMovementUtils:ComputeLocalGroundVelocity_Internal ``

## `` ChaosGroundMovementUtils:ComputeRequestedMove ``

Вычисляет локальную скорость в указанном положении объекта попадания относительно пола

`` /Script/ChaosMover.ChaosGroundMovementUtils:ComputeRequestedMove ``

## `` ChaosMoverBlueprintLibrary:IsNetworkingInstantMovementEffectsWithSimActions ``

Возвращает true, если эффекты мгновенного движения, поставленные в очередь через QueueInstantMovementEffect, передаются по сети через
систему действий симуляции (предлагаемый стиль: все роли независимо обнаруживают их из GetLastInputCmd() в PostSim;
сервер авторитетен, защита от читов).
Возвращает false, если они встроены в команду ввода (обнаружение PreSim; клиент авторитетен, путь для кооператива).
ВАЖНО: если true, BP должен обнаруживать условия из GetLastInputCmd() в PostSim, а НЕ из ввода PreSim.

`` /Script/ChaosMover.ChaosMoverBlueprintLibrary:IsNetworkingInstantMovementEffectsWithSimActions ``

## `` ChaosMoverBlueprintLibrary:IsNetworkingMovesWithSimActions ``

Возвращает true, если многослойные движения и активации экземпляров движения, поставленные в очередь через QueueLayeredMove/QueueLayeredMoveInstance,
передаются по сети через систему действий симуляции (предлагаемый стиль: все роли независимо обнаруживают их из
GetLastInputCmd() в PostSim; сервер авторитетен, защита от читов).
Возвращает false, если они встроены в команду ввода (обнаружение PreSim; клиент авторитетен, путь для кооператива).
ВАЖНО: если true, BP должен обнаруживать условия из GetLastInputCmd() в PostSim, а НЕ из ввода PreSim.

`` /Script/ChaosMover.ChaosMoverBlueprintLibrary:IsNetworkingMovesWithSimActions ``

## `` ChaosMoverBlueprintLibrary:K2_QueueInstantMovementEffect_Authority ``

Только для сервера. Ставит эффект мгновенного движения в очередь как авторитетное действие симуляции и реплицирует его
клиентам без предсказания на стороне клиента. Используйте для эффектов, инициируемых сервером (например, принудительных телепортаций).
Требуется бэкенд ChaosMover (UNetworkPhysicsComponent у владельца); в сборках не для выпуска вызывает assert,
если это требование не выполнено. Без полномочий ничего не делает и не выводит сообщений.
Структура эффекта должна быть производной от FInstantMovementEffect.

`` /Script/ChaosMover.ChaosMoverBlueprintLibrary:K2_QueueInstantMovementEffect_Authority ``

## `` ChaosMoverBlueprintLibrary:K2_QueueLayeredMove_Authority ``

Только для сервера. Ставит многослойное движение в очередь как авторитетное действие симуляции и реплицирует его клиентам
без предсказания на стороне клиента. Используйте для перемещений, инициируемых сервером (например, принудительных запусков, отбрасываний).
Требуется бэкенд ChaosMover (UNetworkPhysicsComponent у владельца); в сборках не для выпуска вызывает assert,
если это требование не выполнено. Без полномочий ничего не делает и не выводит сообщений.
Структура движения должна быть производной от FLayeredMoveBase.

`` /Script/ChaosMover.ChaosMoverBlueprintLibrary:K2_QueueLayeredMove_Authority ``

## `` ChaosMoverBlueprintLibrary:K2_ScheduleInstantMovementEffect_Authority ``

Только для сервера. Планирует эффект мгновенного движения как авторитетное действие симуляции достаточно далеко
в будущем, чтобы все конечные точки применили его на одном и том же физическом кадре (без коррекции). Предпочитайте
это QueueInstantMovementEffect_Authority, когда важна синхронизация кадров (например, при принудительных
телепортациях, которые не должны вызывать клиентские корректировки). Требуется бэкенд ChaosMover
(UNetworkPhysicsComponent у владельца); в сборках не для выпуска вызывает assert, если это требование
не выполнено. Без полномочий ничего не делает и не выводит сообщений.
Структура эффекта должна быть производной от FInstantMovementEffect.

`` /Script/ChaosMover.ChaosMoverBlueprintLibrary:K2_ScheduleInstantMovementEffect_Authority ``

## `` ChaosMoverBlueprintLibrary:K2_ScheduleLayeredMove_Authority ``

Только для сервера. Планирует многослойное движение как авторитетное действие симуляции достаточно далеко в будущем,
чтобы все конечные точки применили его на одном и том же физическом кадре (без коррекции). Предпочитайте это
QueueLayeredMove_Authority, когда важна синхронизация кадров (например, при принудительных запусках, отбрасываниях,
которые не должны вызывать клиентские корректировки). Задержка берётся из
UNetworkPhysicsSettingsComponent::EventSchedulingMinDelaySeconds, повторяя
собственный API планирования UMoverComponent. Требуется бэкенд ChaosMover (UNetworkPhysicsComponent у владельца); в сборках не для выпуска вызывает assert, если это требование
не выполнено. Без полномочий ничего не делает и не выводит сообщений.
Структура движения должна быть производной от FLayeredMoveBase.

`` /Script/ChaosMover.ChaosMoverBlueprintLibrary:K2_ScheduleLayeredMove_Authority ``

## `` ChaosMoverBlueprintLibrary:QueueLayeredMoveInstance_Authority ``

Только для сервера. Ставит активацию экземпляра многослойного движения в очередь как авторитетное действие симуляции,
реплицируя её клиентам без предсказания на стороне клиента. Используйте для активаций, инициируемых сервером.
Требуется бэкенд ChaosMover (UNetworkPhysicsComponent у владельца); в сборках не для выпуска вызывает assert,
если это требование не выполнено. Без полномочий ничего не делает и не выводит сообщений.

`` /Script/ChaosMover.ChaosMoverBlueprintLibrary:QueueLayeredMoveInstance_Authority ``

## `` ChaosMoverBlueprintLibrary:ScheduleLayeredMoveInstance_Authority ``

Только для сервера. Планирует активацию экземпляра многослойного движения как авторитетное действие симуляции
достаточно далеко в будущем, чтобы все конечные точки применили её на одном и том же физическом кадре (без коррекции).
Предпочитайте это QueueLayeredMoveInstance_Authority, когда важна синхронизация кадров.
Требуется бэкенд ChaosMover (UNetworkPhysicsComponent у владельца); в сборках не для выпуска вызывает assert,
если это требование не выполнено. Без полномочий ничего не делает и не выводит сообщений.

`` /Script/ChaosMover.ChaosMoverBlueprintLibrary:ScheduleLayeredMoveInstance_Authority ``

## `` ChaosMoverSimulation:GetDebugSimData ``

Коллекция дополнительных отладочных данных, отправляемых в визуальный отладчик Chaos

`` /Script/ChaosMover.ChaosMoverSimulation:GetDebugSimData ``

## `` ChaosMoverSimulation:GetLocalSimInput ``

Возвращает локальные входные данные симуляции MoverDataCollection для чтения локальных несетевых данных, передаваемых в симуляцию из игрового потока

`` /Script/ChaosMover.ChaosMoverSimulation:GetLocalSimInput ``

## `` ChaosMoverSimulation:GetLocalSimInput_Mutable ``

Возвращает локальные входные данные симуляции MoverDataCollection для передачи локальных несетевых данных в симуляцию
Доступно только из игрового потока

`` /Script/ChaosMover.ChaosMoverSimulation:GetLocalSimInput_Mutable ``

## `` ChaosPathedMovementControllerComponent:IsLoopingPlayback ``

Зацикливается ли воспроизведение

`` /Script/ChaosMover.ChaosPathedMovementControllerComponent:IsLoopingPlayback ``

## `` ChaosPathedMovementControllerComponent:IsOneWayPlayback ``

Воспроизведение в одну сторону или по кругу

`` /Script/ChaosMover.ChaosPathedMovementControllerComponent:IsOneWayPlayback ``

## `` ChaosPathedMovementControllerComponent:IsPlayingPath ``

Воспроизведение в процессе (а не просто запрошено) или приостановлено?

`` /Script/ChaosMover.ChaosPathedMovementControllerComponent:IsPlayingPath ``

## `` ChaosPathedMovementControllerComponent:IsReversePlayback ``

Воспроизведение осуществляется в обратную сторону?

`` /Script/ChaosMover.ChaosPathedMovementControllerComponent:IsReversePlayback ``

## `` ChaosPathedMovementControllerComponent:OnPostSimEventReceived ``

Обрабатывает выходные события, полученные в результате симуляции, и соответствующим образом передаёт делегатов

`` /Script/ChaosMover.ChaosPathedMovementControllerComponent:OnPostSimEventReceived ``

## `` ChaosPathedMovementControllerComponent:RequestLoopingPlayback ``

Запросить зацикливание (True) или отсутствие (False) воспроизведения

`` /Script/ChaosMover.ChaosPathedMovementControllerComponent:RequestLoopingPlayback ``

## `` ChaosPathedMovementControllerComponent:RequestOneWayPlayback ``

Запросить воспроизведение в одну сторону (0->1) или по кругу (туда и обратно, 0->1->0)

`` /Script/ChaosMover.ChaosPathedMovementControllerComponent:RequestOneWayPlayback ``

## `` ChaosPathedMovementControllerComponent:RequestReversePlayback ``

Запросить воспроизведение в обратную сторону (bWantsReversePlayback = True) или вперёд (False)

`` /Script/ChaosMover.ChaosPathedMovementControllerComponent:RequestReversePlayback ``

## `` ChaosPathedMovementControllerComponent:RequestStartPlayingPath ``

Запросить начало или возобновление движения по заданному пути. Если предыдущее воспроизведение без зацикливания завершилось без проблем, воспроизведение будет возобновлено.
 @param ExecutionType Тип выполнения этого действия @see EChaosPathedMovementExecutionType
 @param bIsScheduled Если true, выполнение будет отложено, чтобы осталось достаточно времени, чтобы все конечные точки получили запрос и начали с одного и того же кадра во избежание корректировки. @see UChaosMoverSettings::PathedMovementSchedulingDelaySeconds

`` /Script/ChaosMover.ChaosPathedMovementControllerComponent:RequestStartPlayingPath ``

## `` ChaosPathedMovementControllerComponent:RequestStopPlayingPath ``

Запросить прекращение воспроизведения.

`` /Script/ChaosMover.ChaosPathedMovementControllerComponent:RequestStopPlayingPath ``

## `` ChaosPathedMovementControllerComponent:WantsLoopingPlayback ``

Нужно ли воспроизводить циклично или только вперёд?

`` /Script/ChaosMover.ChaosPathedMovementControllerComponent:WantsLoopingPlayback ``

## `` ChaosPathedMovementControllerComponent:WantsOneWayPlayback ``

Нужно ли воспроизводить в одну сторону или по кругу?

`` /Script/ChaosMover.ChaosPathedMovementControllerComponent:WantsOneWayPlayback ``

## `` ChaosPathedMovementControllerComponent:WantsPlayingPath ``

Нужно начать или возобновить воспроизведение?

`` /Script/ChaosMover.ChaosPathedMovementControllerComponent:WantsPlayingPath ``

## `` ChaosPathedMovementControllerComponent:WantsReversePlayback ``

Нужно ли воспроизводить в обратную сторону?

`` /Script/ChaosMover.ChaosPathedMovementControllerComponent:WantsReversePlayback ``

## `` ChaosPathedMovementDebugDrawInterface:GetPreviewMeshOverallPathProgress ``

Насколько далеко по пути будет выполняться предпросмотр контролируемой сетки

`` /Script/ChaosMover.ChaosPathedMovementDebugDrawInterface:GetPreviewMeshOverallPathProgress ``

## `` ChaosPathedMovementDebugDrawInterface:GetProgressPreviewMeshMaterial ``

Материал, применяемый к предпросмотру сетки, отображаемой на пути PreviewMeshProgress (оставить пустым для использования точной копии)

`` /Script/ChaosMover.ChaosPathedMovementDebugDrawInterface:GetProgressPreviewMeshMaterial ``

## `` ChaosPathedMovementDebugDrawInterface:ShouldDisplayProgressPreviewMesh ``

Следует ли во время отладочного рисования движения по заданному пути отображать сетку предпросмотра с учётом установленного общего прогресса прохождения объединённого пути

`` /Script/ChaosMover.ChaosPathedMovementDebugDrawInterface:ShouldDisplayProgressPreviewMesh ``

## `` ChaosPathedMovementMode:BP_FindPattern ``

Находит первый шаблон пути в этом режиме заданного типа, если таковой имеется

`` /Script/ChaosMover.ChaosPathedMovementMode:BP_FindPattern ``

## `` ChaosPathedMovementMode:SetOneWayTripDuration_BeginPlayOnly ``

Задаёт время, которое требуется для перехода по этому пути в одну сторону от начала до конца.
Допускается вызов только в BeginPlay или сценария конструирования, остальные вызовы игнорируются.
После запуска воспроизведения длительность пути можно косвенно изменить через SetMovementTimeDilation компонента-владельца PathedMoverComponent

`` /Script/ChaosMover.ChaosPathedMovementMode:SetOneWayTripDuration_BeginPlayOnly ``

## `` ChaosSimpleWalkingMode:GenerateWalkMove ``

Переопределить этот параметр для реализации варианта простой ходьбы Chaos.
- DesiredVelocity находится в пространстве мира, обычно ограничено плоскостью перемещения.
- DesiredFacing — это целевая ориентация в пространстве мира.

`` /Script/ChaosMover.ChaosSimpleWalkingMode:GenerateWalkMove ``

