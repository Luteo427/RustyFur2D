# AvalancheMedia

[Все модули](README.md)

## `` AvaBroadcastComponent:StartBroadcasting ``

Начать трансляцию всех каналов.
Возвращает значение true при частичном успехе, т. е. будет иметь значение true, даже если некоторые каналы не запущены.
Выводит сообщение об ошибках, связанных с проблемным выводом.

`` /Script/AvalancheMedia.AvaBroadcastComponent:StartBroadcasting ``

## `` AvaBroadcastComponent:StopBroadcasting ``

Остановить трансляцию всех каналов.

`` /Script/AvalancheMedia.AvaBroadcastComponent:StopBroadcasting ``

## `` AvaBroadcastLibrary:GetChannelName ``

Возвращает название текущего канала. Возвращает "Нет", если не выполняется в составе инфраструктуры широковещательной трансляции.

`` /Script/AvalancheMedia.AvaBroadcastLibrary:GetChannelName ``

## `` AvaBroadcastLibrary:GetChannelStatus ``

Возвращает статус канала.

`` /Script/AvalancheMedia.AvaBroadcastLibrary:GetChannelStatus ``

## `` AvaBroadcastLibrary:GetChannelType ``

Возвращает тип канала.

`` /Script/AvalancheMedia.AvaBroadcastLibrary:GetChannelType ``

## `` AvaBroadcastLibrary:GetChannelViewportSize ``

Возвращает размер окна просмотра текущего канала.

`` /Script/AvalancheMedia.AvaBroadcastLibrary:GetChannelViewportSize ``

## `` AvaPlayableLibrary:IsPlayableHidden ``

Возвращает текущее скрытое состояние этого воспроизводимого элемента.
@remark Это работает, только если текущим уровнем управляет воспроизводимый объект (т. е. в плане действий или графе воспроизведения).
@return Возвращает true, если задано скрытое состояние, иначе false (также false, если не управляется воспроизводимым объектом).

`` /Script/AvalancheMedia.AvaPlayableLibrary:IsPlayableHidden ``

## `` AvaPlayableLibrary:PlayableSyncEventLatent ``

Отправить воспроизводимое событие синхронизации с заданной подписью на кластере.
Это действие завершается, когда событие произойдёт на всех узлах кластера.
Сигнатура события также включает воспроизводимый идентификатор. Поэтому указанная подпись должна всего лишь быть
уникальной с точки зрения любой последовательности синхронизированных событий для заданного воспроизводимого элемента.

@param InEventSignature Подпись события, должна быть уникальной с точки зрения любой последовательности синхронизированных событий для заданного воспроизводимого элемента.
@param bInSuccess Если true после завершения, это событие успешно синхронизировано.

`` /Script/AvalancheMedia.AvaPlayableLibrary:PlayableSyncEventLatent ``

## `` AvaPlayableLibrary:SetPlayableHidden ``

Задаёт скрытое состояние всем примитивам в этом воспроизводимом объекте. Отрисовка скрытых примитивов выполняться не будет.
@remark Это работает, только если текущим уровнем управляет воспроизводимый объект (т. е. в плане действий или графе воспроизведения).
@return Возвращает true, если задано значение, в противном случае false (также false, если не управляется воспроизводимым объектом).

`` /Script/AvalancheMedia.AvaPlayableLibrary:SetPlayableHidden ``

## `` AvaPlayableLibrary:UpdatePlayableRemoteControlValues ``

Вставляет значения дистанционного управления из текущего перехода для текущего воспроизводимого элемента.
@remark Эта функция ничего не делает, если текущий воспроизводимый элемент входит в состав текущего перехода, или если
             текущий воспроизводимый элемент не управляет уровнем.
@return Возвращает true, если значения вставлены, иначе — false.

`` /Script/AvalancheMedia.AvaPlayableLibrary:UpdatePlayableRemoteControlValues ``

## `` AvaPlaybackGraph:UnloadInstances ``

Выгрузить все миры экземпляра игры из этого воспроизведения.

`` /Script/AvalancheMedia.AvaPlaybackGraph:UnloadInstances ``

