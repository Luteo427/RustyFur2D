# ConcertTakeRecorder

[Все модули](README.md)

## `` MultiUserTakesFunctionLibrary:GetRecordOnClient ``

Получает значение флажка в столбце "Запись на клиент" в настройках в нижней части вкладки "Регистратор дублей".
Эта функция запрашивает состояние любых подключённых клиентов. В случае локального клиента вы также можете использовать GetRecordOnClientLocal.

@param ClientEndpointId Идентификатор клиента. Получить можно, например, с помощью UMultiUserSubsystem::GetRemoteClientIds или UMultiUserSubsystem::GetLocalClientId.

`` /Script/ConcertTakeRecorder.MultiUserTakesFunctionLibrary:GetRecordOnClient ``

## `` MultiUserTakesFunctionLibrary:GetRecordOnClientLocal ``

Получает значение флажка в столбце "Запись на клиент" в настройках в нижней части вкладки "Регистратор дублей".
Это утилита для получения значения локального клиента; также можно использовать GetRecordOnClient.

`` /Script/ConcertTakeRecorder.MultiUserTakesFunctionLibrary:GetRecordOnClientLocal ``

## `` MultiUserTakesFunctionLibrary:GetSynchronizeTakeRecorderTransactions ``

Получает значение флажка SynchronizeTakeRecorderTransactions в настройках в нижней части вкладки "Регистратор дублей".
Эта функция запрашивает состояние любых подключённых клиентов. Для локального клиента вы также можете использовать GetSynchronizeTakeRecorderTransactionsLocal.

@param ClientEndpointId Идентификатор клиента. Получить можно, например, с помощью UMultiUserSubsystem::GetRemoteClientIds или UMultiUserSubsystem::GetLocalClientId.

`` /Script/ConcertTakeRecorder.MultiUserTakesFunctionLibrary:GetSynchronizeTakeRecorderTransactions ``

## `` MultiUserTakesFunctionLibrary:GetSynchronizeTakeRecorderTransactionsLocal ``

Получает значение флажка SynchronizeTakeRecorderTransactions в настройках в нижней части вкладки "Регистратор дублей".
Это утилита для получения значения локального клиента; также можно использовать GetSynchronizeTakeRecorderTransactions.

`` /Script/ConcertTakeRecorder.MultiUserTakesFunctionLibrary:GetSynchronizeTakeRecorderTransactionsLocal ``

## `` MultiUserTakesFunctionLibrary:SetRecordOnClient ``

Устанавливает значение флажка в столбце "Запись на клиент" в настройках в нижней части вкладки "Регистратор дублей".
Эта функция запрашивает состояние любых подключённых клиентов. Применительно к локальному клиенту вы также можете использовать SetRecordOnClientLocal.

@param ClientEndpointId Идентификатор клиента. Получить можно, например, с помощью UMultiUserSubsystem::GetRemoteClientIds или UMultiUserSubsystem::GetLocalClientId.
@param bNewValue Новое задаваемое значение.

`` /Script/ConcertTakeRecorder.MultiUserTakesFunctionLibrary:SetRecordOnClient ``

## `` MultiUserTakesFunctionLibrary:SetRecordOnClientLocal ``

Устанавливает значение флажка в столбце "Запись на клиент" в настройках в нижней части вкладки "Регистратор дублей".
Это утилита для задания значения локального клиента; также можно использовать SetRecordOnClient.

`` /Script/ConcertTakeRecorder.MultiUserTakesFunctionLibrary:SetRecordOnClientLocal ``

## `` MultiUserTakesFunctionLibrary:SetSynchronizeTakeRecorderTransactionsLocal ``

Задаёт значение флажка SynchronizeTakeRecorderTransactions в настройках в нижней части вкладки "Регистратор дублей".
@note Можно задавать только значение локального клиента. Выполнение настроек на удалённых клиентах не реализовано (технических сложностей нет, просто в этом никогда не возникала необходимость).

`` /Script/ConcertTakeRecorder.MultiUserTakesFunctionLibrary:SetSynchronizeTakeRecorderTransactionsLocal ``

