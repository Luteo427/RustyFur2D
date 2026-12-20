# MultiUserClientLibrary

[Все модули](README.md)

## `` ChangeClientAsyncAction:ChangeClient ``

Позволяет изменять поток и полномочия клиента.

Поток представляет собой сопоставление объектов их свойствам, т. е. зарегистрированным объектам.
Клиент должен запросить получение полномочий по управлению объектами, которые он зарегистрировал ранее.
Если конфликтов с другими клиентами нет, сервер одобряет запрос, и клиент автоматически начинает копирование.

@param ClientId Клиент, для которого должен быть отправлен этот запрос; может быть локальным или удалённым.
@param Request Запрос, описывающий изменения в потоке и/или полномочиях.

`` /Script/MultiUserClientLibrary.ChangeClientAsyncAction:ChangeClient ``

## `` MultiUserClientStatics:ConfigureMultiUserClient ``

Настроить многопользовательский клиент.

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:ConfigureMultiUserClient ``

## `` MultiUserClientStatics:GatherSessionChanges ``

Получить список пакетов, которые изменились с момента последнего сохранения, кроме тех случаев, когда параметр игнорирования сохранённых пакетов имеет значение false

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:GatherSessionChanges ``

## `` MultiUserClientStatics:GetConcertSyncDatabase ``

Получить объект прокси для базы данных синхронизации.

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:GetConcertSyncDatabase ``

## `` MultiUserClientStatics:GetLastMultiUserConnectionError ``

Получить ошибку последнего многопользовательского подключения, если таковая имеется

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:GetLastMultiUserConnectionError ``

## `` MultiUserClientStatics:GetLocalMultiUserClientInfo ``

Получить локальную версию ClientInfo. Работает без подключения к сеансу.

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:GetLocalMultiUserClientInfo ``

## `` MultiUserClientStatics:GetMultiUserClientInfoByName ``

Получить ClientInfo для какого-либо многопользовательского участника по имени. Локальный пользователь обнаруживается даже если не подключен к сеансу. Возвращает false, если клиент не найден.

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:GetMultiUserClientInfoByName ``

## `` MultiUserClientStatics:GetMultiUserConnectionStatus ``

Получить статус многопользовательского подключения.

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:GetMultiUserConnectionStatus ``

## `` MultiUserClientStatics:GetMultiUserConnectionStatusDetail ``

Получить статус многопользовательского подключения.

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:GetMultiUserConnectionStatusDetail ``

## `` MultiUserClientStatics:GetMultiUserPresenceTransform ``

Получить преобразование актора присутствия для указанного идентификатора или удостоверения конечной точки клиента, если клиент не найден

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:GetMultiUserPresenceTransform ``

## `` MultiUserClientStatics:GetMultiUserSessionInfo ``

Получить текущую SessionInfo. Работает без подключения к сеансу, но возвращает пустую информацию о сеансе.

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:GetMultiUserSessionInfo ``

## `` MultiUserClientStatics:GetRemoteMultiUserClientInfos ``

Получить ClientInfos текущих многопользовательских участников, за исключением локального пользователя. Возвращает false, если удалённые клиенты не найдены.

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:GetRemoteMultiUserClientInfos ``

## `` MultiUserClientStatics:JumpToMultiUserPresence ``

Телепортироваться к другому многопользовательскому присутствию.

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:JumpToMultiUserPresence ``

## `` MultiUserClientStatics:PersistMultiUserSessionChanges ``

Сохранить изменения сеанса и подготовить файлы для отправки в систему контроля исходного кода.

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:PersistMultiUserSessionChanges ``

## `` MultiUserClientStatics:PersistSpecifiedPackages ``

Сохранять указанные изменения сеансов с использованием контроля версий.

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:PersistSpecifiedPackages ``

## `` MultiUserClientStatics:SetMultiUserPresenceEnabled ``

Указать, включено или нет сейчас присутствие и должно ли оно отображаться (если не скрыто другими настройками)

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:SetMultiUserPresenceEnabled ``

## `` MultiUserClientStatics:SetMultiUserPresenceVisibility ``

Установить видимость актора присутствия по отображаемому названию

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:SetMultiUserPresenceVisibility ``

## `` MultiUserClientStatics:SetMultiUserPresenceVisibilityById ``

Установить видимость актора присутствия по идентификатору клиента

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:SetMultiUserPresenceVisibilityById ``

## `` MultiUserClientStatics:StartMultiUserDefaultConnection ``

Запустить процесс многопользовательского подключения по умолчанию.

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:StartMultiUserDefaultConnection ``

## `` MultiUserClientStatics:UpdateWorkspaceModifiedPackages ``

Синхронизировать изменённые пакеты многопользовательского рабочего пространства для фиксации в системе контроля версий.

`` /Script/MultiUserClientLibrary.MultiUserClientStatics:UpdateWorkspaceModifiedPackages ``

## `` MultiUserReplicationRegistration:DiscoverReplicationSettings ``

Регистрирует свойства и дополнительные объекты, которые нужно реплицировать.

`` /Script/MultiUserClientLibrary.MultiUserReplicationRegistration:DiscoverReplicationSettings ``

## `` MultiUserReplicationRegistrationContext:AddAdditionalObject ``

Добавляет дополнительный объект.

Свойства объекта также автоматически обнаруживаются.
Если объект реализует IMultiUserReplicationRegistrationContext, то он будет рекурсивно вызван для этого объекта.

@param Object Добавляемый дополнительный объект

`` /Script/MultiUserClientLibrary.MultiUserReplicationRegistrationContext:AddAdditionalObject ``

## `` MultiUserReplicationRegistrationContext:AddPropertiesToObject ``

Расширяет поток данным объектом, если он ещё не добавлен, и добавляет к нему свойства.

Свойства объекта также автоматически обнаруживаются.
Если объект реализует IMultiUserReplicationRegistrationContext, то он будет рекурсивно вызван для этого объекта.

@param Object Объект, который нужно добавить, если он ещё не добавлен, и которому нужно назначить свойство
@param PropertiesToAdd Цепочка свойств, связанных с объектом

`` /Script/MultiUserClientLibrary.MultiUserReplicationRegistrationContext:AddPropertiesToObject ``

## `` MultiUserReplicationSubsystem:GetObjectReplicationFrequency ``

@return Была ли изменена OutFrequency.
@note Объект может быть зарегистрирован, но не реплицирован.
@see UMultiUserSubsystem::GetLocalClientId и UMultiUserSubsystem::GetRemoteClientIds

`` /Script/MultiUserClientLibrary.MultiUserReplicationSubsystem:GetObjectReplicationFrequency ``

## `` MultiUserReplicationSubsystem:GetOfflineClientIds ``

@return Возвращает список отсутствующих в сети клиентов. Каждая запись представляет собой идентификатор конечной точки, который был у пользователя в прошлом.

`` /Script/MultiUserClientLibrary.MultiUserReplicationSubsystem:GetOfflineClientIds ``

## `` MultiUserReplicationSubsystem:GetOwningOfflineClients ``

Список отсутствующих в сети клиентов, которые после повторного присоединения к сеансу попытаются
затребовать ранее зарегистрированные для объекта свойства вне зависимости от способа выхода из сеанса (самостоятельно, в результате сбоя и т. п.).

По умолчанию, когда клиент отключается (самостоятельно или в результате сбоя) и снова подключается к сеансу,
он пытается заново зарегистрировать свойства, которые ранее были зарегистрированы им для объекта.

@return Возвращает список описаний отсутствующих в сети клиентов, которые попытаются затребовать
связанные с объектом свойства при своём повторном входе в сеанс.

`` /Script/MultiUserClientLibrary.MultiUserReplicationSubsystem:GetOwningOfflineClients ``

## `` MultiUserReplicationSubsystem:GetPropertiesRegisteredToObject ``

@return Свойства, которые клиент зарегистрировал для копирования объекта.
@note Объект может быть зарегистрирован, но не реплицирован. Использовать IsReplicatingObject, чтобы узнать, копирует или нет клиент возвращённые свойства.
@see UMultiUserSubsystem::GetLocalClientId и UMultiUserSubsystem::GetRemoteClientIds.

`` /Script/MultiUserClientLibrary.MultiUserReplicationSubsystem:GetPropertiesRegisteredToObject ``

## `` MultiUserReplicationSubsystem:GetRegisteredObjects ``

Получает объекты, которые автономный или включённый клиент зарегистрировал на сервере.

Если этот объект возвращается, это не значит, что объект копируется:
- Если ClientId относится к отсутствующему в сети клиенту, этот клиент не копирует объект.
- Если ClientId относится к находящемуся в сети клиенту, объекты могут регистрироваться только на сервере.

Чтобы определить, какие объекты фактически копируются, следует использовать GetReplicatedObjects(). GetReplicatedObjects() всегда будет содержать GetRegisteredObjects().

@param ClientId Клиент, для которого нужно получить зарегистрированные объекты.
@return Объекты клиента

@see UMultiUserSubsystem::GetLocalClientId и UMultiUserSubsystem::GetRemoteClientIds

`` /Script/MultiUserClientLibrary.MultiUserReplicationSubsystem:GetRegisteredObjects ``

## `` MultiUserReplicationSubsystem:GetReplicatedObjects ``

Получает объекты, копируемые в данный момент клиентом.

@note Между зарегистрированными и копируемыми объектами есть разница! Сначала объекты регистрируются на сервере, а затем клиент может
попытаться начать их копирование. GetReplicatedObjects() всегда будет содержать GetRegisteredObjects().

@param ClientId Клиент, для которого нужно получить реплицированные объекты.
@return Объекты, копируемые клиентом

@see UMultiUserSubsystem::GetLocalClientId и UMultiUserSubsystem::GetRemoteClientIds

`` /Script/MultiUserClientLibrary.MultiUserReplicationSubsystem:GetReplicatedObjects ``

## `` MultiUserReplicationSubsystem:IsOwnedByOfflineClient ``

@return Возвращает информацию о том, пытаются автономные клиенты зарегистрировать свойства ObjectPath при подключении или нет.

`` /Script/MultiUserClientLibrary.MultiUserReplicationSubsystem:IsOwnedByOfflineClient ``

## `` MultiUserReplicationSubsystem:IsReplicatingObject ``

@return Копирует клиент объект или нет.
@note Объект может быть зарегистрирован, но не реплицирован.
@see UMultiUserSubsystem::GetLocalClientId и UMultiUserSubsystem::GetRemoteClientIds

`` /Script/MultiUserClientLibrary.MultiUserReplicationSubsystem:IsReplicatingObject ``

## `` MultiUserSubsystem:GetLocalClientId ``

Если имеется подключение к сеансу, получает идентификаторы конечной точки клиента, соответствующие локальному экземпляру редактора.
@return Содержит или нет OutClientId действительные идентификаторы.

`` /Script/MultiUserClientLibrary.MultiUserSubsystem:GetLocalClientId ``

## `` MultiUserSubsystem:GetRemoteClientIds ``

При подключении к сессии получает идентификаторы конечных точек всех удалённых клиентов.
@return Содержит или нет OutRemoteClientIds идентификаторы конечных точек удалённых клиентов.

`` /Script/MultiUserClientLibrary.MultiUserSubsystem:GetRemoteClientIds ``

## `` MultiUserSubsystem:IsConnectedToSession ``

Возвращает значение true, если мы в данный момент находимся в сеансе.

`` /Script/MultiUserClientLibrary.MultiUserSubsystem:IsConnectedToSession ``

## `` MultiUserSubsystem:K2_ExtractEventData ``

Извлечь данные сообщения о событии. С учётом MultiUserBlueprintEventData извлечь содержимое сообщения и поместить его в нужную
структуру.  Структура должна соответствовать целевому типу.

@param StructOut        Ссылка на структуру, которая будет получать данные.

`` /Script/MultiUserClientLibrary.MultiUserSubsystem:K2_ExtractEventData ``

## `` MultiUserSubsystem:K2_SendCustomEvent ``

Отправить пользовательское сообщение о событии в многопользовательском режиме.  Если вы не находитесь в активном сеансе, эта функция ничего не
делает, а лишь сообщает и предупреждает в журнале выходных данных.

@param EventData                     Данные события для отправки. Это должен быть тот же тип UScriptStruct, который ожидают получатели зарегистрированного обработчика.

`` /Script/MultiUserClientLibrary.MultiUserSubsystem:K2_SendCustomEvent ``

## `` MultiUserSubsystem:RegisterCustomEventHandler ``

Зарегистрировать обработчик событий заданного типа. Разрешён только один обработчик каждого типа. Следует зарегистрировать свой обработчик
при подключённом сеансе и удалить обработчик при отключении сеанса.

@param EventType   Тип структуры, обработка которого поддерживается.

@return true если обработчик типа был принят.

`` /Script/MultiUserClientLibrary.MultiUserSubsystem:RegisterCustomEventHandler ``

## `` MultiUserSubsystem:UnregisterCustomEventHandler ``

Отменить регистрацию обработчика событий заданного типа.

@param EventType   Тип структуры, обработка которого поддерживается.

@return True, если регистрация обработчика типа успешно отменена.

`` /Script/MultiUserClientLibrary.MultiUserSubsystem:UnregisterCustomEventHandler ``

