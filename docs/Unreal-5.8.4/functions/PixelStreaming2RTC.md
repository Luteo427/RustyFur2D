# PixelStreaming2RTC

[Все модули](README.md)

## `` PixelStreaming2Peer:Connect ``

Попытка подключения к указанному серверу сигнализации.
@param Url URL-адрес сервера сигнализации. Игнорируется, если у этого компонента есть MediaSource. В таком случае вместо этого будет использоваться URL-адрес источника медиа.
@return Возвращает значение false, если не удаётся выполнить соединение.

`` /Script/PixelStreaming2RTC.PixelStreaming2Peer:Connect ``

## `` PixelStreaming2Peer:Disconnect ``

Отключиться от сервера сигнализации. Нет действий при отсутствии соединения.
@return Возвращает значение false, если не удаётся выполнить разъединение.

`` /Script/PixelStreaming2RTC.PixelStreaming2Peer:Disconnect ``

## `` PixelStreaming2Peer:Subscribe ``

Подписывает этот одноранговый узел на потоки, предоставляемые указанным модулем трансляции.
@param StreamerId Название модуля трансляции, на который выполняется подписка.
@return Возвращает значение false, если не удаётся выполнить подписку.

`` /Script/PixelStreaming2RTC.PixelStreaming2Peer:Subscribe ``

