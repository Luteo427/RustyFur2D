# NetcodeUnitTest

[Все модули](README.md)

## `` NUTActor:Admin ``

Выполняет консольную команду на сервере

@param Command       Выполняемая команда

`` /Script/NetcodeUnitTest.NUTActor:Admin ``

## `` NUTActor:NetFlush ``

Сбрасывает все ожидающие пакеты сетевых подключений

`` /Script/NetcodeUnitTest.NUTActor:NetFlush ``

## `` NUTActor:NetMulticastPing ``

Получается всеми клиентами и отправляет сигнал в журнал
        // @todo #JohnBRefactor: после завершения помощника отражения виртуальной машины удалить из него NETCODEUNITTEST_API и вместо этого использовать отражение

`` /Script/NetcodeUnitTest.NUTActor:NetMulticastPing ``

## `` NUTActor:ServerClientPing ``

Отправить RPC "ping" всем клиентам, чтобы они зарегистрировали ping, который затем используется в модульных тестах для проверки наличия клиентского процесса

`` /Script/NetcodeUnitTest.NUTActor:ServerClientPing ``

## `` NUTActor:ServerClientStillAlive ``

Сообщает серверу о присутствии клиента

`` /Script/NetcodeUnitTest.NUTActor:ServerClientStillAlive ``

## `` NUTActor:ServerExecute ``

Берёт строку, представляющую делегат (не может копировать параметры делегата), и выполняет этот делегат на сервере.

@param InDelegate    Строка, представляющая выполняемый делегат

`` /Script/NetcodeUnitTest.NUTActor:ServerExecute ``

## `` NUTActor:ServerReceiveText ``

Функция журнала тестирования

@param InText        Текст FText, переданный клиентом

`` /Script/NetcodeUnitTest.NUTActor:ServerReceiveText ``

## `` NUTActor:UnitSeamlessTravel ``

Инициирует плавное перемещение

@param Dest  Место назначения перемещения

`` /Script/NetcodeUnitTest.NUTActor:UnitSeamlessTravel ``

## `` NUTActor:UnitTravel ``

Инициирует нормальное перемещение

@param Dest  Место назначения перемещения

`` /Script/NetcodeUnitTest.NUTActor:UnitTravel ``

## `` NUTActor:Wait ``

Заставляет игровой поток ждать указанное количество секунд

`` /Script/NetcodeUnitTest.NUTActor:Wait ``

