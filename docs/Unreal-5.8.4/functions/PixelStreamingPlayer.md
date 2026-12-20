# PixelStreamingPlayer

[Все модули](README.md)

## `` PixelStreamingPeerComponent:CreateAnswer ``

Создаёт ответ на предоставленный объект предложения.
@param Offer Строка SDP предложения, на которое создаётся ответ. Должна быть получена с сигнализирующего сервера по событию получения предложения.
@return Сгенерированный объект ответа. Отправить на сигнализирующий сервер для завершения обмена данными.

`` /Script/PixelStreamingPlayer.PixelStreamingPeerComponent:CreateAnswer ``

## `` PixelStreamingPeerComponent:CreateOffer ``

Создаёт предложение
@return Сгенерированный объект предложения. Отправить на сигнализирующий сервер для запуска обмена данными.

`` /Script/PixelStreamingPlayer.PixelStreamingPeerComponent:CreateOffer ``

## `` PixelStreamingPeerComponent:ReceiveAnswer ``

Получает ответ от модуля загрузки после отправки предложения на получение.
@param Offer Ответ SDP. Должен быть получен с сервера передачи сигнала по событию ответа.

`` /Script/PixelStreamingPlayer.PixelStreamingPeerComponent:ReceiveAnswer ``

## `` PixelStreamingPeerComponent:ReceiveIceCandidate ``

Уведомить подключение узла партнёра кандидата ICE, отправленное сигнализирующим подключением.
@param Candidate Предоставлен сигнализирующим подключением.

`` /Script/PixelStreamingPlayer.PixelStreamingPeerComponent:ReceiveIceCandidate ``

## `` PixelStreamingPeerComponent:SetConfig ``

Устанавливает конфигурацию RTC для этого подключения узла партнёра.
@param Config Конфигурация RTC для этого подключения узла партнёра. Получается с сервера передачи сигнала по событию, связанному с конфигурацией.

`` /Script/PixelStreamingPlayer.PixelStreamingPeerComponent:SetConfig ``

## `` PixelStreamingSignallingComponent:Connect ``

Попытка подключения к указанному серверу передачи сигнала.
@param Url URL-адрес сервера передачи сигнала. Игнорируется, если у этого компонента есть MediaSource. В таком случае вместо этого будет использоваться URL-адрес источника медиа.

`` /Script/PixelStreamingPlayer.PixelStreamingSignallingComponent:Connect ``

## `` PixelStreamingSignallingComponent:Disconnect ``

Отключиться от сервера передачи сигнала. Нет действий, если соединение отсутствует.

`` /Script/PixelStreamingPlayer.PixelStreamingSignallingComponent:Disconnect ``

## `` PixelStreamingSignallingComponent:SendAnswer ``

Отправить ответ, созданный на основе подключения узла партнёра к серверу передачи сигнала.
@param Answer Объект ответа, созданный при вызове CreateAnswer для подключения узла партнёра.

`` /Script/PixelStreamingPlayer.PixelStreamingSignallingComponent:SendAnswer ``

## `` PixelStreamingSignallingComponent:SendIceCandidate ``

Отправить кандидата ICE на сервер передачи сигнала, созданный на основе подключения узла партнёра.
@param Candidate Объект кандидата ICE, созданный на основе подключения узла партнёра.

`` /Script/PixelStreamingPlayer.PixelStreamingSignallingComponent:SendIceCandidate ``

## `` PixelStreamingSignallingComponent:SendOffer ``

Отправить предложение, созданное на основе подключения узла партнёра, на сервер передачи сигнала.
@param Offer Объект ответа, созданный при вызове CreateAnswer для подключения узла партнёра.

`` /Script/PixelStreamingPlayer.PixelStreamingSignallingComponent:SendOffer ``

## `` PixelStreamingSignallingComponent:Subscribe ``

Отправить сообщение о подписке на сервер передачи сигнала, чтобы подписаться на конкретный модуль загрузки.
@param StreamerId Название модуля подгрузки, на который выполняется подписка.

`` /Script/PixelStreamingPlayer.PixelStreamingSignallingComponent:Subscribe ``

## `` PixelStreamingSignallingComponent:Unsubscribe ``

Отправить сообщение об отписке на сервер передачи сигнала, чтобы прекратить получать данные от модуля загрузки.

`` /Script/PixelStreamingPlayer.PixelStreamingSignallingComponent:Unsubscribe ``

