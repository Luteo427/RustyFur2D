# Lobby

[Все модули](README.md)

## `` LobbyBeaconClient:ClientJoinGame ``

Сообщить клиенту присоединиться к игре

`` /Script/Lobby.LobbyBeaconClient:ClientJoinGame ``

## `` LobbyBeaconClient:ClientLoginComplete ``

Результат уведомления клиента при однократной попытке входа

@param InUniqueId Идентификатор вовлечённого игрока
@param bWasSuccessful Результат попытки входа

`` /Script/Lobby.LobbyBeaconClient:ClientLoginComplete ``

## `` LobbyBeaconClient:ClientPlayerJoined ``

Уведомление клиента о том, что в лобби появился новый игрок

@param NewPlayerName Отображаемое имя нового игрока
@param InUniqueId Уникальный идентификатор нового игрока

`` /Script/Lobby.LobbyBeaconClient:ClientPlayerJoined ``

## `` LobbyBeaconClient:ClientPlayerLeft ``

Уведомление клиента о том, что новый игрок покинул лобби

@param InUniqueId Уникальный идентификатор нового игрока

`` /Script/Lobby.LobbyBeaconClient:ClientPlayerLeft ``

## `` LobbyBeaconClient:ClientSetInviteFlags ``

Отправить обновлённые настройки сеанса клиенту

`` /Script/Lobby.LobbyBeaconClient:ClientSetInviteFlags ``

## `` LobbyBeaconClient:ClientWasKicked ``

Клиент был исключён сервером

@param KickReason Причина исключения локального игрока сервером

`` /Script/Lobby.LobbyBeaconClient:ClientWasKicked ``

## `` LobbyBeaconClient:ServerCheat ``

Запустить чит-команду на сервере

`` /Script/Lobby.LobbyBeaconClient:ServerCheat ``

## `` LobbyBeaconClient:ServerDisconnectFromLobby ``

Выполнить нормальное отключение от сервера

`` /Script/Lobby.LobbyBeaconClient:ServerDisconnectFromLobby ``

## `` LobbyBeaconClient:ServerKickPlayer ``

Создать запрос для удаления заданного игрока

@param PlayerToKick Запрос на удаление игрока
@param Причина удаления, сообщаемая клиенту в случае успешного удаления

`` /Script/Lobby.LobbyBeaconClient:ServerKickPlayer ``

## `` LobbyBeaconClient:ServerLoginPlayer ``

Попытка войти в систему одного локального игрока через маяк лобби

@param InSessionId Идентификатор сеанса, с которым клиент ожидает подключения
@param InUniqueId Уникальный идентификатор нового игрока
@param UrlString URL-адрес, содержащий параметры игрока (имя и т. д.)

`` /Script/Lobby.LobbyBeaconClient:ServerLoginPlayer ``

## `` LobbyBeaconClient:ServerNotifyJoiningServer ``

Создать нормальный запрос для фактического присоединения к серверу

`` /Script/Lobby.LobbyBeaconClient:ServerNotifyJoiningServer ``

## `` LobbyBeaconClient:ServerSetPartyOwner ``

Подать запрос на назначение владельца группы для заданного игрока

@param InUniqueId Идентификатор запрашивающего игрока
@param PartyOwnerUniqueId Идентификатор владельца группы

`` /Script/Lobby.LobbyBeaconClient:ServerSetPartyOwner ``

## `` LobbyBeaconPlayerState:OnRep_InLobby ``

Игрок вошёл в лобби или покинул его

`` /Script/Lobby.LobbyBeaconPlayerState:OnRep_InLobby ``

## `` LobbyBeaconPlayerState:OnRep_PartyOwner ``

Владелец группы изменился

`` /Script/Lobby.LobbyBeaconPlayerState:OnRep_PartyOwner ``

## `` LobbyBeaconPlayerState:OnRep_UniqueId ``

Уникальный идентификатор реплицирован

`` /Script/Lobby.LobbyBeaconPlayerState:OnRep_UniqueId ``

## `` LobbyBeaconState:OnRep_LobbyStarted ``

Обработка запуска лобби

`` /Script/Lobby.LobbyBeaconState:OnRep_LobbyStarted ``

## `` LobbyBeaconState:OnRep_WaitForPlayersTimeRemaining ``

Обработка уведомления об оставшемся времени ожидания запуска лобби

`` /Script/Lobby.LobbyBeaconState:OnRep_WaitForPlayersTimeRemaining ``

