# AsyncMessageSystem

[Все модули](README.md)

## `` AsyncAction_ListenForAsyncMessage:StartListeningForAsyncMessage ``

Начинает прослушивать асинхронно сообщение с заданным идентификатором во время заданной группы тактов.

@param MessageId Идентификатор асинхронного сообщения, которое необходимо прослушать
@param DesiredEndpoint Конечная точка, к которой должен быть привязан этот слушатель. Если ничего не указано, будет использоваться конечная точка мира по умолчанию.
@param TickGroup Группа тактов, для которой требуется получить сообщение. По умолчанию имеет значение TG_PostUpdateWork.

`` /Script/AsyncMessageSystem.AsyncAction_ListenForAsyncMessage:StartListeningForAsyncMessage ``

## `` AsyncAction_ListenForAsyncMessage:StopListeningForAsyncMessage ``

Прекращает приём сообщений для данного дескриптора сообщений.

`` /Script/AsyncMessageSystem.AsyncAction_ListenForAsyncMessage:StopListeningForAsyncMessage ``

## `` AsyncMessageSystemBlueprintLibrary:Conv_AsyncMessageIdToString ``

Получает строковое представление указанного идентификатора асинхронного сообщения.

@param MessageId Идентификатор сообщения для получения строкового представления
@return Возвращает строковое представление идентификатора асинхронного сообщения

`` /Script/AsyncMessageSystem.AsyncMessageSystemBlueprintLibrary:Conv_AsyncMessageIdToString ``

## `` AsyncMessageSystemBlueprintLibrary:GetMessageBlueprintScriptCallstack ``

Получает стек вызовов указанного сообщения, отражающий момент и место его постановки в очередь в схемах Blueprint или сценарии

Примечание: для получения точных данных необходимо включить параметр bShouldRecordQueueCallstackOnMessages в настройках проекта

@param Message Асинхронное сообщение, стек вызовов которого нужно получить для определения момента и места его постановки в очередь.
@return Возвращает стек вызовов сценария, откуда сообщение было поставлено в очередь

`` /Script/AsyncMessageSystem.AsyncMessageSystemBlueprintLibrary:GetMessageBlueprintScriptCallstack ``

## `` AsyncMessageSystemBlueprintLibrary:GetMessageNativeQueueCallstack ``

Получает стек вызовов указанного сообщения, отражающий момент и место его постановки в очередь из исходного кода C++.

Примечание: для получения точных данных необходимо включить параметр bShouldRecordQueueCallstackOnMessages в настройках проекта

@param Message Асинхронное сообщение, стек вызовов которого нужно получить для определения момента и места его постановки в очередь.
@return Возвращает стек вызовов, откуда сообщение было поставлено в очередь

`` /Script/AsyncMessageSystem.AsyncMessageSystemBlueprintLibrary:GetMessageNativeQueueCallstack ``

## `` AsyncMessageSystemBlueprintLibrary:QueueAsyncMessageForBroadcast ``

Ставит указанное асинхронное сообщение в очередь для трансляции в следующий раз,
когда данная система обработки сообщений будет обрабатывать свою очередь сообщений.

@param MessageId             Сообщение, которое нужно поставить в очередь для трансляции
@param Payload               Полезные данные в этом сообщении. Эти полезные данные КОПИРУЮТСЯ в очередь сообщений,
                                             чтобы сделать их безопасными для прослушивателей в других потоках.
@param DesiredEndpoint Конечная точка, к которой должен быть привязан этот слушатель. Если ничего не указано, будет использоваться конечная точка мира по умолчанию.

@return True, если к этому сообщению были привязаны прослушиватели и оно было успешно поставлено в очередь

`` /Script/AsyncMessageSystem.AsyncMessageSystemBlueprintLibrary:QueueAsyncMessageForBroadcast ``

